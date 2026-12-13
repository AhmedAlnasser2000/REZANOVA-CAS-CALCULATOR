// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lecerf 2007's Algorithm 1, the certified fallback for several variables (W2c, `docs/architecture/equation/
//! w2-spec.md` §6.2.4, decision 26; Lecerf, *J. Symbolic Comput.* 42 (2007)), run modulo one word prime as Lecerf
//! 2010 is (`lecerf.rs`).
//!
//! F ∈ ℤ[z₁…z_{n−1}, y] (y = xₙ), square-free and primitive in each variable, of total degree d.
//! 1. **Hypothesis (H):** zᵢ ↦ zᵢ + βᵢ·y with F_d(β, 1) ≠ 0 (F_d the top homogeneous part), so that deg_y = d and
//!    lc_y = κ = F_d(β, 1) is an integer; then zᵢ ↦ zᵢ + γᵢ with F(γ, y) square-free. Both are automorphisms of
//!    ℤ[z, y] with integer inverses, so they keep the factors, their number, and primitivity.
//! 2. **The fibre** F(0, y) over ℚ (W2a). One factor proves F irreducible (lc_y is a constant, so every factor keeps
//!    its y-degree).
//! 3. **Lifting** modulo a word prime p ∤ κ, with F(0, y) square-free mod p, in F_p[[z]][y] to total degree σ = 2d
//!    (linear lifting, one homogeneous degree at a time).
//! 4. **The system D_σ:** for a true factor G = ∏_S Fᵢ (monic), F̂·∂_yG/G = Σ_S F̂ᵢ·∂_yFᵢ has total degree ≤ d − 1 and
//!    F̂·θG/G = Σ_S F̂ᵢ·θFᵢ total degree ≤ d (θ the Euler operator in z). Their coefficients above those degrees, within
//!    the precision, are linear equations every true 0/1 vector satisfies, modulo p as over ℚ. So the kernel's
//!    dimension t is at least the number r of factors, and t = 1 proves F irreducible.
//! 5. **The recovery:** a 0/1 basis whose supports partition the fibre's factors is rebuilt by multivariate lifting
//!    (`mv_hensel`) with κ imposed as every leading coefficient (F times κ^(t − 1)) and proven by exact division. t
//!    factors with product F prove t = r and every factor irreducible (as in Lecerf 2010's Proposition 6). Anything
//!    else is a bad prime, and the next prime is tried.
//! 6. **The change undone:** zᵢ ↦ zᵢ − γᵢ − βᵢ·y.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::bivariate_series::{ModP, u_inverse_mod};
use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_square_free_z;
use crate::core::algebra::finite_field::{Fp, fp_from_big, fp_is_square_free, fp_monic, fp_mul, fp_rem};
use crate::core::algebra::integer::{iadd, imul};
use crate::core::algebra::lecerf::{kernel_rref, partition};
use crate::core::algebra::modular::{add_mod, inv_mod, mul_mod, sub_mod, word_prime};
use crate::core::algebra::multivariate::{
    Point, coeff_var, constant_value, degree_in, divide_or_none, eval_point, from_uni, points, present, product,
    to_uni, total_degree,
};
use crate::core::algebra::mv_recombine::{choose_prime, lc_n, lift_and_prove, zeros};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::primitive_part;
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebra::recursive::{RPoly, add, canonical, constant, multiply, power, scale, terms, variable, zero};
use crate::core::algebra::wang_eez::shift_all;
use crate::core::execution::{Code, Ctx, EqError, Res, demand};

/// Primes tried for the kernel before giving up (bad primes are finitely many; this bounds a bug, not the theory).
const PRIME_ATTEMPTS: usize = 16;

/// Candidate points scanned for β and for γ.
const POINT_CANDIDATES: usize = 4096;

/// A homogeneous component: (packed z-exponent, y-degree) ↦ coefficient mod p.
type Comp = BTreeMap<(u128, usize), u64>;

/// A truncated element of F_p[[z]][y]: its homogeneous components in z, of degrees 0 … σ − 1.
type Ser = Vec<Comp>;

/// The irreducible factors of `g` (canonical, square-free, primitive in each present variable, main variable xₙ
/// present, ≥ 2 present).
pub fn factor(ctx: &mut Ctx, g: &RPoly, n: usize) -> Res<Vec<RPoly>> {
    ctx.tick(1)?;
    let zs: Vec<usize> = present(g, n).into_iter().filter(|&j| j != n).collect();
    let d = total_degree(g, n);
    // Hypothesis (H): β with F_d(β, 1) ≠ 0, then γ with F(γ, y) square-free.
    let top: Vec<(Vec<usize>, BigInt)> = terms(g, n)
        .into_iter()
        .filter(|(e, _)| e.iter().sum::<usize>() == d)
        .collect();
    let mut beta: Option<Point> = None;
    for pt in points(&zs, POINT_CANDIDATES) {
        ctx.tick(1)?;
        let mut v = BigInt::ZERO;
        for (e, c) in &top {
            let mut t = c.clone();
            for (j, b) in &pt {
                for _ in 0..e[*j - 1] {
                    t = imul(ctx, &t, b)?;
                }
            }
            v = iadd(ctx, &v, &t)?;
        }
        if !v.is_zero() {
            beta = Some(pt);
            break;
        }
    }
    let beta = beta.ok_or(EqError {
        code: Code::VerificationFailed,
        reason: "Lecerf 2007: no direction reaches Hypothesis (H)",
    })?;
    let sheared = shear(ctx, g, n, &beta, None, false)?;
    demand(
        degree_in(&sheared, n, n) == d as isize,
        Code::VerificationFailed,
        "Lecerf 2007: the shear",
    )?;
    let mut chosen: Option<(Point, Vec<BigInt>)> = None;
    for pt in points(&zs, POINT_CANDIDATES) {
        ctx.tick(1)?;
        let u = to_uni(&eval_point(ctx, &sheared, n, &pt)?, n, n);
        let du = poly::derivative::<ZZ>(ctx, &u)?;
        if poly::degree(&gcd_z(ctx, &u, &du)?) == 0 {
            chosen = Some((pt, u));
            break;
        }
    }
    let (gamma, f0) = chosen.ok_or(EqError {
        code: Code::VerificationFailed,
        reason: "Lecerf 2007: no point makes the fibre square-free",
    })?;
    let ft = shift_all(ctx, &sheared, n, &gamma)?;
    let pp = primitive_part(ctx, &f0)?;
    let fibre = factor_square_free_z(ctx, &pp)?;
    if fibre.len() == 1 {
        return Ok(vec![g.clone()]);
    }
    let kappa = f0[f0.len() - 1].clone();
    let mut idx = 0usize;
    let mut tried = 0usize;
    while tried < PRIME_ATTEMPTS {
        let Some(p) = word_prime(ctx, idx)? else {
            break;
        };
        idx += 1;
        if kappa.rem_euclid_u64(p) == Some(0) {
            continue;
        }
        let f0p = fp_from_big(ctx, &f0, p)?;
        if f0p.len() != d + 1 || !fp_is_square_free(ctx, &f0p, p)? {
            continue;
        }
        tried += 1;
        let Some(groups) = kernel_groups(ctx, &ft, n, &fibre, d, p)? else {
            continue;
        };
        if groups.len() == 1 {
            return Ok(vec![g.clone()]);
        }
        if let Some(found) = rebuild(ctx, &ft, n, &zs, &fibre, &groups, &kappa, &f0)? {
            let mut out = Vec::with_capacity(found.len());
            for h in found {
                let back = shear(ctx, &h, n, &beta, Some(&gamma), true)?;
                out.push(canonical(ctx, &back, n)?);
            }
            return Ok(out);
        }
    }
    Err(EqError {
        code: Code::VerificationFailed,
        reason: "Lecerf 2007: no good prime",
    })
}

/// zᵢ ↦ zᵢ + βᵢ·y (and + γᵢ), or with `inverse` zᵢ ↦ zᵢ − γᵢ − βᵢ·y.
fn shear(
    ctx: &mut Ctx,
    a: &RPoly,
    n: usize,
    beta: &[(usize, BigInt)],
    gamma: Option<&[(usize, BigInt)]>,
    inverse: bool,
) -> Res<RPoly> {
    let y = variable(n, n);
    let mut out = a.clone();
    for (j, b) in beta {
        let c = gamma
            .and_then(|gs| gs.iter().find(|(k, _)| k == j))
            .map(|(_, c)| c.clone())
            .unwrap_or(BigInt::ZERO);
        let (b, c) = if inverse { (-b.clone(), -c) } else { (b.clone(), c) };
        let by = scale(ctx, &y, &b, n)?;
        let zj = variable(*j, n);
        let lin = add(ctx, &zj, &by, n)?;
        let lin = add(ctx, &lin, &constant(c, n), n)?;
        out = compose_var(ctx, &out, n, *j, &lin)?;
    }
    Ok(out)
}

/// `a` with xⱼ replaced by `lin` (Horner in xⱼ).
fn compose_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, lin: &RPoly) -> Res<RPoly> {
    let d = degree_in(a, n, j);
    if d <= 0 {
        return Ok(a.clone());
    }
    let mut acc = zero(n);
    for k in (0..=d as usize).rev() {
        acc = multiply(ctx, &acc, lin, n)?;
        let c = coeff_var(ctx, a, n, j, k)?;
        acc = add(ctx, &acc, &c, n)?;
    }
    Ok(acc)
}

/// The radix packing of z-exponents (each below σ).
struct Pack {
    radix: Vec<u128>,
}

impl Pack {
    fn new(n: usize, sigma: usize) -> Res<Pack> {
        let mut radix = Vec::with_capacity(n);
        let mut r: u128 = 1;
        for _ in 0..n.saturating_sub(1) {
            radix.push(r);
            r = r.checked_mul(sigma as u128).ok_or(EqError {
                code: Code::InvalidInput,
                reason: "Lecerf 2007: the degree is too large for the series",
            })?;
        }
        Ok(Pack { radix })
    }

    fn key(&self, e: &[usize]) -> u128 {
        e.iter().zip(&self.radix).map(|(x, r)| *x as u128 * r).sum()
    }
}

/// F mod p as a truncated series, made monic in y.
fn to_ser(ctx: &mut Ctx, f: &RPoly, n: usize, pack: &Pack, sigma: usize, p: u64, inv_lc: u64) -> Res<Ser> {
    let mut out: Ser = vec![Comp::new(); sigma];
    for (e, c) in terms(f, n) {
        let zdeg: usize = e[..n - 1].iter().sum();
        if zdeg >= sigma {
            continue;
        }
        let r = c.rem_euclid_u64(p).expect("a nonzero modulus");
        let v = mul_mod(r, inv_lc, p);
        if v != 0 {
            ctx.tick(1)?;
            out[zdeg].insert((pack.key(&e[..n - 1]), e[n - 1]), v);
        }
    }
    Ok(out)
}

/// Component `delta` of a·b.
fn mul_comp(ctx: &mut Ctx, a: &Ser, b: &Ser, delta: usize, p: u64) -> Res<Comp> {
    let mut out = Comp::new();
    for da in 0..=delta {
        let (ca, cb) = (&a[da], &b[delta - da]);
        if ca.is_empty() || cb.is_empty() {
            continue;
        }
        ctx.tick((ca.len() * cb.len()) as u64)?;
        for ((ka, ya), va) in ca {
            for ((kb, yb), vb) in cb {
                let e = out.entry((ka + kb, ya + yb)).or_insert(0);
                *e = add_mod(*e, mul_mod(*va, *vb, p), p);
            }
        }
    }
    out.retain(|_, v| *v != 0);
    Ok(out)
}

/// a·b truncated below total degree σ.
fn mul_ser(ctx: &mut Ctx, a: &Ser, b: &Ser, sigma: usize, p: u64) -> Res<Ser> {
    let mut out = Vec::with_capacity(sigma);
    for delta in 0..sigma {
        out.push(mul_comp(ctx, a, b, delta, p)?);
    }
    Ok(out)
}

/// The fibre's monic factors mod p lifted to F_p[[z]][y] modulo (z)^σ, F̄ = ∏ Fᵢ.
fn lift_series(ctx: &mut Ctx, fbar: &Ser, fib: &[Fp], sigma: usize, p: u64) -> Res<Vec<Ser>> {
    let s = fib.len();
    let kf = ModP(p);
    let mut cof = Vec::with_capacity(s);
    for i in 0..s {
        let mut others: Fp = vec![1];
        for (j, u) in fib.iter().enumerate() {
            if j != i {
                others = fp_mul(ctx, &others, u, p)?;
            }
        }
        cof.push(u_inverse_mod(&kf, ctx, &others, &fib[i])?);
    }
    let mut fs: Vec<Ser> = Vec::with_capacity(s);
    for u in fib {
        let mut c0 = Comp::new();
        for (k, v) in u.iter().enumerate() {
            if *v != 0 {
                c0.insert((0, k), *v);
            }
        }
        let mut ser = vec![Comp::new(); sigma];
        ser[0] = c0;
        fs.push(ser);
    }
    // prefix[i] = F₀⋯Fᵢ, one component at a time.
    let mut prefix: Vec<Ser> = vec![vec![Comp::new(); sigma]; s];
    let prefix_comp = |ctx: &mut Ctx, prefix: &mut [Ser], fs: &[Ser], delta: usize| -> Res<()> {
        prefix[0][delta] = fs[0][delta].clone();
        for i in 1..s {
            let c = mul_comp(ctx, &prefix[i - 1], &fs[i], delta, p)?;
            prefix[i][delta] = c;
        }
        Ok(())
    };
    prefix_comp(ctx, &mut prefix, &fs, 0)?;
    for delta in 1..sigma {
        prefix_comp(ctx, &mut prefix, &fs, delta)?;
        // The error's component, grouped by z-monomial: univariate in y.
        let mut err: BTreeMap<u128, BTreeMap<usize, u64>> = BTreeMap::new();
        for ((k, y), v) in &fbar[delta] {
            *err.entry(*k).or_default().entry(*y).or_insert(0) = *v;
        }
        for ((k, y), v) in &prefix[s - 1][delta] {
            let e = err.entry(*k).or_default().entry(*y).or_insert(0);
            *e = sub_mod(*e, *v, p);
        }
        for (k, ys) in err {
            let deg = ys.keys().max().copied().unwrap_or(0);
            let mut e: Fp = vec![0; deg + 1];
            for (y, v) in ys {
                e[y] = v;
            }
            let e = crate::core::algebra::finite_field::fp_trim(e);
            if e.is_empty() {
                continue;
            }
            for i in 0..s {
                let t = fp_mul(ctx, &e, &cof[i], p)?;
                let r = fp_rem(ctx, &t, &fib[i], p)?;
                for (y, v) in r.iter().enumerate() {
                    if *v != 0 {
                        fs[i][delta].insert((k, y), *v);
                    }
                }
            }
        }
        prefix_comp(ctx, &mut prefix, &fs, delta)?;
    }
    Ok(fs)
}

/// The kernel of D_σ modulo p as groups of fibre factors, or `None` when it is not a 0/1 partition.
fn kernel_groups(
    ctx: &mut Ctx,
    ft: &RPoly,
    n: usize,
    fibre: &[Vec<BigInt>],
    d: usize,
    p: u64,
) -> Res<Option<Vec<Vec<usize>>>> {
    let sigma = 2 * d;
    let pack = Pack::new(n, sigma)?;
    let lc = constant_value(&lc_n(ft), n);
    let inv_lc = inv_mod(lc.rem_euclid_u64(p).expect("a nonzero modulus"), p)?;
    let fbar = to_ser(ctx, ft, n, &pack, sigma, p, inv_lc)?;
    let mut fib = Vec::with_capacity(fibre.len());
    for f in fibre {
        let r = fp_from_big(ctx, f, p)?;
        fib.push(fp_monic(ctx, &r, p)?);
    }
    let s = fib.len();
    let fs = lift_series(ctx, &fbar, &fib, sigma, p)?;
    // F̂ᵢ = ∏_{j≠i} Fⱼ by prefix and suffix products.
    let unit: Ser = {
        let mut u = vec![Comp::new(); sigma];
        u[0].insert((0, 0), 1);
        u
    };
    let mut pre = vec![unit.clone()];
    for f in &fs[..s - 1] {
        let last = pre.last().expect("a prefix");
        let next = mul_ser(ctx, last, f, sigma, p)?;
        pre.push(next);
    }
    let mut suf = vec![unit; s];
    for i in (0..s - 1).rev() {
        suf[i] = mul_ser(ctx, &suf[i + 1], &fs[i + 1], sigma, p)?;
    }
    // The equations: rows indexed by (kind, z-degree, z-monomial, y-degree).
    let mut rows: BTreeMap<(u8, usize, u128, usize), Vec<u64>> = BTreeMap::new();
    for i in 0..s {
        let hat = mul_ser(ctx, &pre[i], &suf[i], sigma, p)?;
        // ∂_y Fᵢ and θFᵢ.
        let mut dy: Ser = vec![Comp::new(); sigma];
        let mut th: Ser = vec![Comp::new(); sigma];
        for (delta, comp) in fs[i].iter().enumerate() {
            for ((k, y), v) in comp {
                if *y > 0 {
                    let w = mul_mod(*v, (*y as u64) % p, p);
                    if w != 0 {
                        dy[delta].insert((*k, y - 1), w);
                    }
                }
                let w = mul_mod(*v, (delta as u64) % p, p);
                if w != 0 {
                    th[delta].insert((*k, *y), w);
                }
            }
        }
        let gi = mul_ser(ctx, &hat, &dy, sigma, p)?;
        let hi = mul_ser(ctx, &hat, &th, sigma, p)?;
        for (delta, comp) in gi.iter().enumerate() {
            for ((k, y), v) in comp {
                if *y < d && delta + y >= d && delta + y < sigma {
                    rows.entry((0, delta, *k, *y)).or_insert_with(|| vec![0; s])[i] = *v;
                }
            }
        }
        for (delta, comp) in hi.iter().enumerate() {
            for ((k, y), v) in comp {
                if *y < d && delta + y > d && delta + y <= sigma {
                    rows.entry((1, delta, *k, *y)).or_insert_with(|| vec![0; s])[i] = *v;
                }
            }
        }
    }
    let rows: Vec<Vec<u64>> = rows.into_values().collect();
    let basis = kernel_rref(ctx, &rows, s, p)?;
    demand(
        !basis.is_empty(),
        Code::VerificationFailed,
        "Lecerf 2007: an empty kernel",
    )?;
    Ok(partition(&basis, s))
}

/// The factors of the groups by multivariate lifting with κ imposed, proven by exact division, or `None`.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    ctx: &mut Ctx,
    ft: &RPoly,
    n: usize,
    zs: &[usize],
    fibre: &[Vec<BigInt>],
    groups: &[Vec<usize>],
    kappa: &BigInt,
    f0: &[BigInt],
) -> Res<Option<Vec<RPoly>>> {
    let t = groups.len();
    let kc = constant(kappa.clone(), n);
    let mut images = Vec::with_capacity(t);
    for grp in groups {
        let mut h = vec![BigInt::ONE];
        for j in grp {
            h = poly::mul::<ZZ>(ctx, &h, &fibre[*j])?;
        }
        let hp = from_uni(ctx, &h, n, n)?;
        let lead = constant(h[h.len() - 1].clone(), n);
        let Some(lambda) = divide_or_none(ctx, &kc, &lead, n)? else {
            return Ok(None);
        };
        images.push(multiply(ctx, &hp, &lambda, n)?);
    }
    let kpow = power(ctx, &kc, (t - 1) as u64, n)?;
    let target = multiply(ctx, &kpow, ft, n)?;
    let target0 = eval_point(ctx, &target, n, &zeros(zs))?;
    // Every image has the leading coefficient κ, so the product is κ^(t − 1)·F(0, y) exactly, or the groups fail.
    if product(ctx, &images, n)? != target0 {
        return Ok(None);
    }
    let lcs = vec![kc.clone(); t];
    let bound_of = multiply(ctx, &kc, ft, n)?;
    let p = choose_prime(ctx, f0)?;
    let mut lift_vars = zs.to_vec();
    lift_vars.sort_by_key(|&j| (std::cmp::Reverse(degree_in(ft, n, j)), j));
    lift_and_prove(ctx, &target, n, &images, &lcs, &[], &lift_vars, &bound_of, p, ft)
}
