// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Dense polynomials over F_p for a word prime p (port of `algebra/finite-field.ts`): ascending residue vectors
//! without trailing zeros. The equal-degree splitting uses TypeScript's seeded generator bit for bit (including
//! its one IEEE double multiplication, which is correctly rounded everywhere), so splits and factor order match.

use rezanova_bigint::BigInt;

use crate::core::algebra::modular::{inv_mod, mul_mod};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A polynomial over F_p.
pub type Fp = Vec<u64>;

/// Removes trailing zeros.
pub fn fp_trim(mut a: Fp) -> Fp {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

/// Integer coefficients reduced modulo p.
pub fn fp_from_big(ctx: &mut Ctx, coefficients: &[BigInt], p: u64) -> Res<Fp> {
    ctx.allocate(coefficients.len() as u64)?;
    let mut out = Vec::with_capacity(coefficients.len());
    for c in coefficients {
        ctx.tick(1)?;
        out.push(c.rem_euclid_u64(p).unwrap_or(0));
    }
    Ok(fp_trim(out))
}

/// `a + b`.
pub fn fp_add(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Fp> {
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    ctx.tick(n as u64)?;
    let out = (0..n)
        .map(|i| {
            let s = a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0);
            if s >= p { s - p } else { s }
        })
        .collect();
    Ok(fp_trim(out))
}

/// `a − b`.
pub fn fp_sub(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Fp> {
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    ctx.tick(n as u64)?;
    let out = (0..n)
        .map(|i| {
            let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
            if x >= y { x - y } else { x + p - y }
        })
        .collect();
    Ok(fp_trim(out))
}

/// `a · c`.
pub fn fp_scale(ctx: &mut Ctx, a: &[u64], c: u64, p: u64) -> Res<Fp> {
    ctx.allocate(a.len() as u64)?;
    ctx.tick(a.len() as u64)?;
    Ok(fp_trim(a.iter().map(|&v| mul_mod(v, c, p)).collect()))
}

/// `a · b`.
pub fn fp_mul(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Fp> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    ctx.allocate(out.len() as u64)?;
    ctx.tick((a.len() * b.len()) as u64)?;
    for i in 0..a.len() {
        if a[i] == 0 {
            continue;
        }
        for j in 0..b.len() {
            out[i + j] = (out[i + j] + mul_mod(a[i], b[j], p)) % p;
        }
    }
    Ok(fp_trim(out))
}

/// `(q, r)` with `a = q·b + r`, `deg r < deg b`.
pub fn fp_div_rem(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<(Fp, Fp)> {
    demand(!b.is_empty(), Code::DivisionByZero, "F_p polynomial division")?;
    let mut r = a.to_vec();
    let db = b.len() - 1;
    let inv = inv_mod(b[db], p)?;
    let mut q = vec![0u64; r.len().saturating_sub(db)];
    ctx.allocate((q.len() + r.len()) as u64)?;
    if r.len() > db {
        for k in (db..r.len()).rev() {
            ctx.tick(db as u64 + 1)?;
            if r[k] == 0 {
                continue;
            }
            let c = mul_mod(r[k], inv, p);
            q[k - db] = c;
            for j in 0..=db {
                let m = mul_mod(c, b[j], p);
                let v = r[k - db + j];
                r[k - db + j] = if v >= m { v - m } else { v + p - m };
            }
        }
    }
    r.truncate(db);
    Ok((fp_trim(q), fp_trim(r)))
}

/// `a mod b`.
pub fn fp_rem(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Fp> {
    Ok(fp_div_rem(ctx, a, b, p)?.1)
}

/// The monic associate.
pub fn fp_monic(ctx: &mut Ctx, a: &[u64], p: u64) -> Res<Fp> {
    if a.is_empty() {
        return Ok(Vec::new());
    }
    let inv = inv_mod(a[a.len() - 1], p)?;
    fp_scale(ctx, a, inv, p)
}

/// The monic gcd.
pub fn fp_gcd(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Fp> {
    let mut r0 = fp_trim(a.to_vec());
    let mut r1 = fp_trim(b.to_vec());
    while !r1.is_empty() {
        ctx.tick(1)?;
        let r = fp_rem(ctx, &r0, &r1, p)?;
        r0 = r1;
        r1 = r;
    }
    fp_monic(ctx, &r0, p)
}

/// `(g, s, t)` with `s·a + t·b = g` monic, checked.
pub fn fp_ext_gcd(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<(Fp, Fp, Fp)> {
    let (mut r0, mut r1) = (fp_trim(a.to_vec()), fp_trim(b.to_vec()));
    let (mut s0, mut s1, mut t0, mut t1): (Fp, Fp, Fp, Fp) = (vec![1], vec![], vec![], vec![1]);
    while !r1.is_empty() {
        let (q, r) = fp_div_rem(ctx, &r0, &r1, p)?;
        r0 = std::mem::replace(&mut r1, r);
        let qs = fp_mul(ctx, &q, &s1, p)?;
        let s2 = fp_sub(ctx, &s0, &qs, p)?;
        s0 = std::mem::replace(&mut s1, s2);
        let qt = fp_mul(ctx, &q, &t1, p)?;
        let t2 = fp_sub(ctx, &t0, &qt, p)?;
        t0 = std::mem::replace(&mut t1, t2);
    }
    demand(!r0.is_empty(), Code::InvalidInput, "extended gcd of zeros")?;
    let inv = inv_mod(r0[r0.len() - 1], p)?;
    let g = fp_scale(ctx, &r0, inv, p)?;
    let s = fp_scale(ctx, &s0, inv, p)?;
    let t = fp_scale(ctx, &t0, inv, p)?;
    let sa = fp_mul(ctx, &s, a, p)?;
    let tb = fp_mul(ctx, &t, b, p)?;
    let check = fp_add(ctx, &sa, &tb, p)?;
    demand(check == g, Code::VerificationFailed, "F_p Bezout identity")?;
    Ok((g, s, t))
}

/// The derivative.
pub fn fp_derivative(ctx: &mut Ctx, a: &[u64], p: u64) -> Res<Fp> {
    ctx.allocate(a.len() as u64)?;
    Ok(fp_trim(
        a.iter()
            .enumerate()
            .skip(1)
            .map(|(i, &c)| mul_mod(c, (i as u64) % p, p))
            .collect(),
    ))
}

/// `base^e mod m` over F_p.
pub fn fp_pow_mod(ctx: &mut Ctx, base: &[u64], e: &BigInt, m: &[u64], p: u64) -> Res<Fp> {
    let mut result: Fp = vec![1];
    let mut b = fp_rem(ctx, base, m, p)?;
    let bits = e.bit_len();
    let (_, bytes) = e.to_le_bytes();
    let bit = |k: u64| (bytes[(k / 8) as usize] >> (k % 8)) & 1 == 1;
    for k in 0..bits {
        ctx.tick(1)?;
        if bit(k) {
            let prod = fp_mul(ctx, &result, &b, p)?;
            result = fp_rem(ctx, &prod, m, p)?;
        }
        if k + 1 < bits {
            let sq = fp_mul(ctx, &b, &b, p)?;
            b = fp_rem(ctx, &sq, m, p)?;
        }
    }
    fp_rem(ctx, &result, m, p)
}

/// Whether `a` is square-free.
pub fn fp_is_square_free(ctx: &mut Ctx, a: &[u64], p: u64) -> Res<bool> {
    let d = fp_derivative(ctx, a, p)?;
    Ok(fp_gcd(ctx, a, &d, p)?.len() == 1)
}

/// Distinct-degree factorization of a monic square-free `f`: pairs (product of all irreducible factors of
/// degree d, d).
pub fn fp_distinct_degree(ctx: &mut Ctx, f: &[u64], p: u64) -> Res<Vec<(Fp, usize)>> {
    let mut out = Vec::new();
    let mut rest = f.to_vec();
    let mut h: Fp = vec![0, 1];
    let x: Fp = vec![0, 1];
    let pe = BigInt::from(p);
    let mut d = 1;
    while 2 * d < rest.len() {
        h = fp_pow_mod(ctx, &h, &pe, &rest, p)?;
        let hx = fp_sub(ctx, &h, &x, p)?;
        let g = fp_gcd(ctx, &rest, &hx, p)?;
        if g.len() > 1 {
            rest = fp_div_rem(ctx, &rest, &g, p)?.0;
            out.push((g, d));
            h = fp_rem(ctx, &h, &rest, p)?;
        }
        d += 1;
    }
    if rest.len() > 1 {
        let deg = rest.len() - 1;
        out.push((rest, deg));
    }
    Ok(out)
}

/// TypeScript's seeded generator (`finite-field.ts`, a mulberry32 variant), reproduced bit for bit.
struct Generator(u32);

impl Generator {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        let r = t ^ (t >> 14);
        ((f64::from(r) / 4_294_967_296.0) * bound as f64).floor() as u64
    }
}

/// Cantor–Zassenhaus equal-degree splitting of `g` (monic, a product of irreducibles of degree `d`), p odd.
pub fn fp_equal_degree(ctx: &mut Ctx, g: &[u64], d: usize, p: u64) -> Res<Vec<Fp>> {
    let n = g.len() - 1;
    if n == d {
        return Ok(vec![g.to_vec()]);
    }
    demand(
        p % 2 == 1,
        Code::InvalidInput,
        "equal-degree splitting needs an odd prime",
    )?;
    let seed = (n as u64 * 7919 + d as u64 * 104_729 + p) as u32;
    let mut random = Generator(seed);
    let exponent = (&BigInt::from(p).pow(d as u64) - &BigInt::ONE).shr_floor(1);
    loop {
        ctx.tick(1)?;
        let a = fp_trim((0..n).map(|_| random.next(p)).collect());
        if a.len() < 2 {
            continue;
        }
        let b = fp_pow_mod(ctx, &a, &exponent, g, p)?;
        let b1 = fp_sub(ctx, &b, &[1], p)?;
        let candidate = fp_gcd(ctx, g, &b1, p)?;
        if candidate.len() > 1 && candidate.len() < g.len() {
            let other = fp_div_rem(ctx, g, &candidate, p)?.0;
            let other = fp_monic(ctx, &other, p)?;
            let mut out = fp_equal_degree(ctx, &candidate, d, p)?;
            out.extend(fp_equal_degree(ctx, &other, d, p)?);
            return Ok(out);
        }
    }
}

/// The complete factorization of a monic square-free `f` into monic irreducibles.
pub fn fp_factor_square_free(ctx: &mut Ctx, f: &[u64], p: u64) -> Res<Vec<Fp>> {
    let mut out = Vec::new();
    for (poly, degree) in fp_distinct_degree(ctx, f, p)? {
        out.extend(fp_equal_degree(ctx, &poly, degree, p)?);
    }
    Ok(out)
}
