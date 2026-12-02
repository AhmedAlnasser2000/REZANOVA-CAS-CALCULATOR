//! Polynomial gcds (ports of `algebra/polynomial-gcd.ts` and the gcd half of `algebra/subresultant.ts`): Brown's
//! modular algorithm in ℤ[x] with the subresultant PRS as its complete fallback, and monic gcds in ℚ[x].

use rezanova_bigint::BigInt;

use crate::division::{
    divides, exact_quotient, integer_content, integer_to_rational, monic, primitive_part, pseudo_divide,
    rational_to_primitive,
};
use crate::execution::{Code, Ctx, Res, demand};
use crate::integer::{iexact, igcd, imul, ipow};
use crate::modular::{crt_combine, inv_mod, mul_mod, residue, sub_mod, symmetric, word_prime};
use crate::poly::{self, Domain, QQ, ZZ};
use crate::rational::Rational;

/// Monic gcd of residue vectors modulo a word prime.
fn gcd_mod_p(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Vec<u64>> {
    fn trim(v: &mut Vec<u64>) {
        while v.last() == Some(&0) {
            v.pop();
        }
    }
    let (mut r0, mut r1) = (a.to_vec(), b.to_vec());
    trim(&mut r0);
    trim(&mut r1);
    while !r1.is_empty() {
        let inv = inv_mod(r1[r1.len() - 1], p)?;
        while r0.len() >= r1.len() {
            ctx.tick(r1.len() as u64)?;
            let c = mul_mod(r0[r0.len() - 1], inv, p);
            let shift = r0.len() - r1.len();
            for j in 0..r1.len() {
                r0[shift + j] = sub_mod(r0[shift + j], mul_mod(c, r1[j], p), p);
            }
            trim(&mut r0);
        }
        std::mem::swap(&mut r0, &mut r1);
    }
    if r0.is_empty() {
        return Ok(r0);
    }
    let inv = inv_mod(r0[r0.len() - 1], p)?;
    Ok(r0.iter().map(|&c| mul_mod(c, inv, p)).collect())
}

/// Checks that `g` divides both inputs.
pub fn check_common_divisor<D: Domain>(ctx: &mut Ctx, g: &[D::E], a: &[D::E], b: &[D::E]) -> Res<()> {
    if g.is_empty() {
        return demand(a.is_empty() && b.is_empty(), Code::VerificationFailed, "zero gcd");
    }
    exact_quotient::<D>(ctx, a, g)?;
    exact_quotient::<D>(ctx, b, g)?;
    Ok(())
}

/// `h^(1−δ)·g^δ` for `δ ≥ 0`, exactly in ℤ.
fn next_h(ctx: &mut Ctx, h: &BigInt, g: &BigInt, delta: u64) -> Res<BigInt> {
    match delta {
        0 => Ok(h.clone()),
        1 => Ok(g.clone()),
        _ => {
            let gd = ipow(ctx, g, delta)?;
            let hd = ipow(ctx, h, delta - 1)?;
            iexact(ctx, &gd, &hd)
        }
    }
}

fn gcd_big(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_zero() {
        ctx.tick(1)?;
        let r = &a % &b;
        a = b;
        b = r;
    }
    Ok(a.abs())
}

fn primitive_times_content(ctx: &mut Ctx, a: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() {
        return Ok(Vec::new());
    }
    let pp = primitive_part(ctx, a)?;
    let c = integer_content(ctx, a)?;
    poly::scale::<ZZ>(ctx, &pp, &c)
}

/// The gcd in ℤ[x] by the primitive subresultant PRS (Cohen, Algorithm 3.3.1); positive leading coefficient.
pub fn subresultant_gcd_z(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() {
        return primitive_times_content(ctx, b);
    }
    if b.is_empty() {
        return primitive_times_content(ctx, a);
    }
    let (mut aa, mut bb) = (a.to_vec(), b.to_vec());
    if poly::degree(&aa) < poly::degree(&bb) {
        std::mem::swap(&mut aa, &mut bb);
    }
    let ca = integer_content(ctx, &aa)?;
    let cb = integer_content(ctx, &bb)?;
    let d = gcd_big(ctx, &ca, &cb)?;
    aa = primitive_part(ctx, &aa)?;
    bb = primitive_part(ctx, &bb)?;
    let (mut g, mut h) = (BigInt::ONE, BigInt::ONE);
    loop {
        ctx.tick(1)?;
        let delta = (poly::degree(&aa) - poly::degree(&bb)) as u64;
        let r = pseudo_divide::<ZZ>(ctx, &aa, &bb)?.1;
        if r.is_empty() {
            let pp = primitive_part(ctx, &bb)?;
            return poly::scale::<ZZ>(ctx, &pp, &d);
        }
        if poly::degree(&r) == 0 {
            return poly::make::<ZZ>(ctx, vec![d]);
        }
        aa = bb;
        let hd = ipow(ctx, &h, delta)?;
        let divisor = imul(ctx, &g, &hd)?;
        bb = poly::divide_scalar::<ZZ>(ctx, &r, &divisor)?;
        g = poly::leading(&aa)?;
        h = next_h(ctx, &h, &g, delta)?;
    }
}

/// The gcd in ℤ[x] by Brown's modular algorithm, positive leading coefficient; verified by trial division.
pub fn gcd_z(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() || b.is_empty() {
        return subresultant_gcd_z(ctx, a, b);
    }
    let ca = integer_content(ctx, a)?;
    let cb = integer_content(ctx, b)?;
    let d = igcd(ctx, &ca, &cb)?;
    let pa = primitive_part(ctx, a)?;
    let pb = primitive_part(ctx, b)?;
    if poly::degree(&pa) == 0 || poly::degree(&pb) == 0 {
        return poly::make::<ZZ>(ctx, vec![d]);
    }
    let (lca, lcb) = (poly::leading(&pa)?, poly::leading(&pb)?);
    let gamma = igcd(ctx, &lca, &lcb)?;
    let mut modulus = BigInt::ONE;
    let mut accumulated: Vec<BigInt> = Vec::new();
    let mut best_degree = usize::MAX;
    let mut previous: Option<Vec<BigInt>> = None;
    let mut index = 0;
    while let Some(p) = word_prime(ctx, index)? {
        index += 1;
        if residue(ctx, &lca, p)? == 0 || residue(ctx, &lcb, p)? == 0 {
            continue;
        }
        let mut ra = Vec::with_capacity(pa.len());
        for c in &pa {
            ra.push(residue(ctx, c, p)?);
        }
        let mut rb = Vec::with_capacity(pb.len());
        for c in &pb {
            rb.push(residue(ctx, c, p)?);
        }
        let gp = gcd_mod_p(ctx, &ra, &rb, p)?;
        let e = gp.len() - 1;
        if e == 0 {
            return poly::make::<ZZ>(ctx, vec![d]);
        }
        if e > best_degree {
            continue;
        }
        let gr = residue(ctx, &gamma, p)?;
        let scaled: Vec<u64> = gp.iter().map(|&c| mul_mod(c, gr, p)).collect();
        if e < best_degree {
            best_degree = e;
            modulus = BigInt::from(p);
            accumulated = scaled.iter().map(|&c| BigInt::from(c)).collect();
            previous = None;
        } else {
            let mut next = Vec::with_capacity(accumulated.len());
            for (i, c) in accumulated.iter().enumerate() {
                next.push(crt_combine(ctx, c, &modulus, scaled[i], p)?);
            }
            accumulated = next;
            modulus = &modulus * &BigInt::from(p);
        }
        let mut lifted = Vec::with_capacity(accumulated.len());
        for c in &accumulated {
            lifted.push(symmetric(ctx, c, &modulus)?);
        }
        let stable = previous.as_ref() == Some(&lifted);
        previous = Some(lifted.clone());
        if !stable {
            continue;
        }
        let made = poly::make::<ZZ>(ctx, lifted)?;
        let candidate = primitive_part(ctx, &made)?;
        if divides::<ZZ>(ctx, &candidate, &pa)? && divides::<ZZ>(ctx, &candidate, &pb)? {
            let result = poly::scale::<ZZ>(ctx, &candidate, &d)?;
            check_common_divisor::<ZZ>(ctx, &result, a, b)?;
            return Ok(result);
        }
    }
    subresultant_gcd_z(ctx, a, b)
}

/// The monic gcd in ℚ[x]; `gcd(0, 0) = 0`. Verified as a common divisor.
pub fn gcd_q(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Vec<Rational>> {
    if a.is_empty() && b.is_empty() {
        return Ok(Vec::new());
    }
    if a.is_empty() {
        return monic::<QQ>(ctx, b);
    }
    if b.is_empty() {
        return monic::<QQ>(ctx, a);
    }
    let (_, za) = rational_to_primitive(ctx, a)?;
    let (_, zb) = rational_to_primitive(ctx, b)?;
    let g = gcd_z(ctx, &za, &zb)?;
    let gq = integer_to_rational(ctx, &g)?;
    let result = monic::<QQ>(ctx, &gq)?;
    check_common_divisor::<QQ>(ctx, &result, a, b)?;
    Ok(result)
}
