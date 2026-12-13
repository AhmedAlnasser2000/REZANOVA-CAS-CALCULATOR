//! W2e step 2 (spec §8.6 items 1, 2 and 4; decisions 66 and 79): the exact checks of a rational univariate
//! representation, run by the solver on what it rebuilt from primes and again by the verifier on the solver's claim.
//!
//! With D the dimension of the quotient (an upper bound on the number of solutions, from the certified basis):
//! 1. deg f = D and gcd(f, g₁) = 1;
//! 2. Σ cᵥ·gᵥ ≡ T·g₁ (mod f), so distinct roots of f give distinct points;
//! 3. g₁^δ·e(g/g₁) ≡ 0 (mod f) for every generator e of total degree δ (Parisse 2021, Theorem 2).
//!
//! Then the D points (gᵥ(τ)/g₁(τ)) at the roots τ of f are D distinct solutions: all of them, each simple. Real
//! solutions are the real roots' points. An eliminant χ is proven by membership: χ(xᵥ) reduces to 0 modulo the
//! certified basis, so every solution's coordinate is a root of χ.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::integer::{iadd, idivmod, iexact, igcd, imul, isub};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::divide_with_remainder;
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Ctx, Res, measured};
use crate::core::representation::transform::RurClaim;
use crate::core::systems::groebner::Poly;
use crate::core::systems::modular_rur::NormalColumns;

/// p mod f.
pub fn modulo(ctx: &mut Ctx, p: &[Rational], f: &[Rational]) -> Res<Vec<Rational>> {
    Ok(divide_with_remainder::<QQ>(ctx, p, f)?.1)
}

/// The substitution g₁^δ·e(g/g₁) ≡ 0 (mod f) for every equation e of total degree δ, in integers: the expression is
/// homogeneous of degree δ in (g, g₁), so all of them are scaled by one common denominator, and each equation by its
/// own; f becomes its primitive integer multiple F. The terms are multiplied out in full (Kronecker products), the
/// powers kept across equations, and the sum P is tested once: F | P in ℚ[T] exactly when F | P in ℤ[T] (Gauss's
/// lemma, F primitive), which exact division decides.
pub struct Substitution {
    g: Vec<Vec<BigInt>>,
    g1: Vec<BigInt>,
    f: Vec<BigInt>,
    powers: Vec<Vec<Vec<BigInt>>>,
    g1_powers: Vec<Vec<BigInt>>,
    monomials: std::collections::BTreeMap<(Vec<u64>, usize), Vec<BigInt>>,
}

impl Substitution {
    /// The scaled representation.
    pub fn new(ctx: &mut Ctx, g: &[Vec<Rational>], g1: &[Rational], f: &[Rational]) -> Res<Substitution> {
        let mut common = BigInt::ONE;
        for c in g.iter().flatten().chain(g1) {
            common = lcm(ctx, &common, &c.den)?;
        }
        let mut scaled = Vec::with_capacity(g.len());
        for gv in g {
            scaled.push(times(ctx, gv, &common)?);
        }
        let g1 = times(ctx, g1, &common)?;
        let f = primitive(ctx, f)?;
        let one = vec![BigInt::ONE];
        Ok(Substitution {
            powers: scaled.iter().map(|gv| vec![one.clone(), gv.clone()]).collect(),
            g: scaled,
            g1_powers: vec![one],
            monomials: std::collections::BTreeMap::new(),
            g1,
            f,
        })
    }

    /// Whether g₁^δ·e(g/g₁) ≡ 0 (mod f).
    pub fn vanishes(&mut self, ctx: &mut Ctx, e: &Poly) -> Res<bool> {
        let delta = e.iter().map(|t| t.e.iter().sum::<u64>()).max().unwrap_or(0) as usize;
        let mut den = BigInt::ONE;
        for t in e {
            den = lcm(ctx, &den, &t.c.den)?;
        }
        let mut terms = Vec::with_capacity(e.len());
        for t in e {
            let q = iexact(ctx, &den, &t.c.den)?;
            terms.push((t.e.clone(), imul(ctx, &t.c.num, &q)?));
        }
        let sum = self.horner(ctx, terms, delta)?;
        measured!("rur_remainder", ctx, divides(ctx, &sum, &self.f))
    }

    /// The homogenized sum of `terms` (each of total degree at most δ), by a multivariate Horner scheme: the variable
    /// that the most terms share is factored out, x·A + B, so a product with gᵥ is paid once for all the terms that
    /// share it. Terms no variable is shared by are monomials, each kept once computed.
    fn horner(&mut self, ctx: &mut Ctx, terms: Vec<(Vec<u64>, BigInt)>, delta: usize) -> Res<Vec<BigInt>> {
        ctx.tick(1)?;
        let width = self.g.len();
        let mut counts = vec![0usize; width];
        for (e, _) in &terms {
            for (v, k) in e.iter().enumerate() {
                counts[v] += usize::from(*k > 0);
            }
        }
        let (best, most) = counts
            .iter()
            .enumerate()
            .fold((0, 0), |(b, m), (v, c)| if *c > m { (v, *c) } else { (b, m) });
        if most <= 1 {
            let mut sum: Vec<BigInt> = Vec::new();
            for (e, c) in terms {
                let degree = e.iter().sum::<u64>() as usize;
                let m = self.monomial(ctx, &e, delta - degree)?;
                let scaled = poly::scale::<ZZ>(ctx, &m, &c)?;
                sum = poly::add::<ZZ>(ctx, &sum, &scaled)?;
            }
            return Ok(sum);
        }
        let (mut with, mut without) = (Vec::new(), Vec::new());
        for (mut e, c) in terms {
            if e[best] > 0 {
                e[best] -= 1;
                with.push((e, c));
            } else {
                without.push((e, c));
            }
        }
        let inner = self.horner(ctx, with, delta - 1)?;
        let factored = poly::mul::<ZZ>(ctx, &self.g[best].clone(), &inner)?;
        let rest = self.horner(ctx, without, delta)?;
        poly::add::<ZZ>(ctx, &factored, &rest)
    }

    /// ∏ gᵥ^eᵥ · g₁^r, computed once.
    fn monomial(&mut self, ctx: &mut Ctx, e: &[u64], r: usize) -> Res<Vec<BigInt>> {
        let key = (e.to_vec(), r);
        if let Some(m) = self.monomials.get(&key) {
            return Ok(m.clone());
        }
        let mut product = vec![BigInt::ONE];
        for (v, k) in e.iter().enumerate() {
            if *k == 0 {
                continue;
            }
            let k = *k as usize;
            while self.powers[v].len() <= k {
                let last = self.powers[v].last().expect("a power").clone();
                let next = poly::mul::<ZZ>(ctx, &last, &self.g[v])?;
                self.powers[v].push(next);
            }
            product = poly::mul::<ZZ>(ctx, &product, &self.powers[v][k])?;
        }
        if r > 0 {
            while self.g1_powers.len() <= r {
                let last = self.g1_powers.last().expect("a power").clone();
                let next = poly::mul::<ZZ>(ctx, &last, &self.g1)?;
                self.g1_powers.push(next);
            }
            product = poly::mul::<ZZ>(ctx, &product, &self.g1_powers[r])?;
        }
        self.monomials.insert(key, product.clone());
        Ok(product)
    }
}

/// W2e step 3 (spec §8.6 item 4, without the quotient's columns): once the count is certified, the solutions are
/// exactly the representation's points, so an eliminant χ vanishes at every solution's coordinate xᵥ exactly when
/// g₁^δ·χ(gᵥ/g₁) ≡ 0 (mod f). That is decided by Horner's scheme reduced modulo f at every step, over ℤ: with F = f
/// made primitive (leading coefficient L) and gᵥ, g₁ scaled by one common denominator, the pair
/// (A, P) = s·(Σ_{i≥k} χᵢ·gᵥ^{i−k}·g₁^{δ−i}, g₁^{δ−k+1}) mod f, for one integer s, steps down as
/// A ← prem(A·gᵥ) + χ_{k−1}·L^{D−1}·P and P ← prem(P·g₁), where prem multiplies by exactly L^{D−1}; the pair's common
/// content is divided out at each step. The cost is O(δ·D²) integer products.
pub fn eliminant_substitutes(ctx: &mut Ctx, claim: &RurClaim, v: usize, chi: &[Rational]) -> Res<bool> {
    if chi.len() < 2 || v >= claim.g.len() || claim.f.len() < 2 {
        return Ok(false);
    }
    measured!("rur_eliminant", ctx, {
        (|| -> Res<bool> {
            let f = primitive(ctx, &claim.f)?;
            let d = f.len() - 1;
            let mut common = BigInt::ONE;
            for c in claim.g[v].iter().chain(&claim.g1) {
                common = lcm(ctx, &common, &c.den)?;
            }
            let gv = times(ctx, &claim.g[v], &common)?;
            let g1 = times(ctx, &claim.g1, &common)?;
            let x = primitive(ctx, chi)?;
            let delta = x.len() - 1;
            let mut lift = BigInt::ONE;
            for _ in 1..d {
                lift = imul(ctx, &lift, &f[d])?;
            }
            let mut a = vec![x[delta].clone()];
            let mut p = g1.clone();
            for k in (0..delta).rev() {
                let ag = poly::mul::<ZZ>(ctx, &a, &gv)?;
                let mut next = prem(ctx, &ag, &f)?;
                let xl = imul(ctx, &x[k], &lift)?;
                let term = poly::scale::<ZZ>(ctx, &p, &xl)?;
                next = poly::add::<ZZ>(ctx, &next, &term)?;
                let pg = poly::mul::<ZZ>(ctx, &p, &g1)?;
                p = prem(ctx, &pg, &f)?;
                a = next;
                let mut g = BigInt::ZERO;
                for c in a.iter().chain(&p) {
                    if !c.is_zero() {
                        g = if g.is_zero() { c.abs() } else { igcd(ctx, &g, c)? };
                        if g.is_one() {
                            break;
                        }
                    }
                }
                if !g.is_zero() && !g.is_one() {
                    for c in a.iter_mut().chain(p.iter_mut()) {
                        if !c.is_zero() {
                            *c = iexact(ctx, c, &g)?;
                        }
                    }
                }
            }
            Ok(a.iter().all(BigInt::is_zero))
        })()
    })
}

/// L^{D−1}·q mod F for deg q ≤ 2D − 2 (L = lc F, D = deg F ≥ 1): pseudo-division run from degree 2D − 2 down, so the
/// factor is exactly L^{D−1} whatever q's degree.
fn prem(ctx: &mut Ctx, q: &[BigInt], f: &[BigInt]) -> Res<Vec<BigInt>> {
    let d = f.len() - 1;
    let top = 2 * d - 1;
    let mut r: Vec<BigInt> = q.to_vec();
    r.resize(top.max(d), BigInt::ZERO);
    let lead = &f[d];
    for i in (d..top).rev() {
        ctx.tick(r.len() as u64)?;
        let c = r[i].clone();
        for x in r.iter_mut().take(i + 1) {
            if !x.is_zero() {
                *x = imul(ctx, x, lead)?;
            }
        }
        if !c.is_zero() {
            for (j, fj) in f.iter().enumerate() {
                if !fj.is_zero() {
                    let m = imul(ctx, &c, fj)?;
                    r[i - d + j] = isub(ctx, &r[i - d + j], &m)?;
                }
            }
        }
        r.pop();
    }
    r.truncate(d);
    while r.last().is_some_and(BigInt::is_zero) {
        r.pop();
    }
    Ok(r)
}

/// lcm(a, b) for positive integers.
fn lcm(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    if b.is_one() {
        return Ok(a.clone());
    }
    let g = igcd(ctx, a, b)?;
    let q = iexact(ctx, b, &g)?;
    imul(ctx, a, &q)
}

/// The integer coefficients c·k for a common multiple k of the denominators.
fn times(ctx: &mut Ctx, p: &[Rational], k: &BigInt) -> Res<Vec<BigInt>> {
    let mut out = Vec::with_capacity(p.len());
    for c in p {
        let q = iexact(ctx, k, &c.den)?;
        out.push(imul(ctx, &c.num, &q)?);
    }
    Ok(out)
}

/// The primitive integer polynomial with the same roots, positive leading coefficient.
fn primitive(ctx: &mut Ctx, p: &[Rational]) -> Res<Vec<BigInt>> {
    let mut l = BigInt::ONE;
    for c in p {
        l = lcm(ctx, &l, &c.den)?;
    }
    let mut ints = times(ctx, p, &l)?;
    let mut g = BigInt::ZERO;
    for c in &ints {
        if !c.is_zero() {
            g = if g.is_zero() { c.abs() } else { igcd(ctx, &g, c)? };
        }
    }
    let sign = ints.last().is_some_and(BigInt::is_negative);
    if !g.is_zero() && !(g.is_one() && !sign) {
        let g = if sign { -g } else { g };
        for c in ints.iter_mut() {
            *c = iexact(ctx, c, &g)?;
        }
    }
    Ok(ints)
}

/// Whether f divides p in ℤ[T] (f nonzero): long division, stopping at the first leading coefficient f's does not
/// divide.
fn divides(ctx: &mut Ctx, p: &[BigInt], f: &[BigInt]) -> Res<bool> {
    let mut r = p.to_vec();
    while r.last().is_some_and(BigInt::is_zero) {
        r.pop();
    }
    let d = f.len() - 1;
    let lead = &f[d];
    while r.len() > d {
        let k = r.len() - 1;
        let (q, rem) = idivmod(ctx, &r[k], lead)?;
        if !rem.is_zero() {
            return Ok(false);
        }
        for (j, c) in f.iter().enumerate().take(d) {
            if !c.is_zero() {
                let m = imul(ctx, &q, c)?;
                r[k - d + j] = isub(ctx, &r[k - d + j], &m)?;
            }
        }
        r.pop();
        while r.last().is_some_and(BigInt::is_zero) {
            r.pop();
        }
    }
    Ok(r.is_empty())
}

/// Whether Σ cᵥ·gᵥ ≡ T·g₁ (mod f).
pub fn separates(ctx: &mut Ctx, cs: &[Rational], g: &[Vec<Rational>], g1: &[Rational], f: &[Rational]) -> Res<bool> {
    let mut t = poly::zero::<QQ>(ctx)?;
    for (v, gv) in g.iter().enumerate() {
        let s = poly::scale::<QQ>(ctx, gv, &cs[v])?;
        t = poly::add::<QQ>(ctx, &t, &s)?;
    }
    let left = modulo(ctx, &t, f)?;
    let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    let o = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let x = poly::make::<QQ>(ctx, vec![z, o])?;
    let xg1 = poly::mul::<QQ>(ctx, &x, g1)?;
    let right = modulo(ctx, &xg1, f)?;
    poly::equal::<QQ>(ctx, &left, &right)
}

/// Checks 1–3 for a claim against a quotient of dimension `d` and the generators `inputs`: `None` when they hold,
/// else the first failure.
pub fn prove_rur(ctx: &mut Ctx, claim: &RurClaim, d: usize, inputs: &[Poly]) -> Res<Option<&'static str>> {
    let width = claim.g.len();
    if claim.cs.len() != width || inputs.iter().flatten().any(|t| t.e.len() != width) {
        return Ok(Some("the representation does not match the system's variables"));
    }
    if poly::degree(&claim.f) != d as isize {
        return Ok(Some("the representation's degree is not the dimension of the quotient"));
    }
    // W2e sections (feature `profile` only).
    let coprime = measured!("rur_gcd", ctx, {
        (|| -> Res<bool> {
            let common = gcd_q(ctx, &claim.g1, &claim.f)?;
            ctx.tick(1)?;
            Ok(poly::degree(&common) == 0)
        })()
    })?;
    if !coprime {
        return Ok(Some("the representation's denominator meets its polynomial"));
    }
    let separating = measured!(
        "rur_separating",
        ctx,
        separates(ctx, &claim.cs, &claim.g, &claim.g1, &claim.f)
    )?;
    if !separating {
        return Ok(Some("the separating element is not reproduced"));
    }
    let satisfied = measured!("rur_substitute", ctx, {
        (|| -> Res<bool> {
            let mut s = Substitution::new(ctx, &claim.g, &claim.g1, &claim.f)?;
            for e in inputs {
                if !s.vanishes(ctx, e)? {
                    return Ok(false);
                }
            }
            Ok(true)
        })()
    })?;
    if !satisfied {
        return Ok(Some("a solution of the representation does not satisfy the system"));
    }
    Ok(None)
}

/// Whether χ(xᵥ) reduces to 0 modulo the basis: Horner's rule on coordinate vectors, w ← Mᵥ·w + cₖ·1, kept as an
/// integer vector over a common denominator with its content removed at each step.
pub fn eliminant_vanishes(ctx: &mut Ctx, nc: &NormalColumns, v: usize, chi: &[Rational]) -> Res<bool> {
    if chi.is_empty() || v >= nc.cols.len() {
        return Ok(false);
    }
    // W2e sections (feature `profile` only).
    measured!("rur_eliminant", ctx, {
        (|| -> Res<bool> {
            let (a, delta) = integer_columns(ctx, &nc.cols[v])?;
            let c = integer_coefficients(ctx, chi)?;
            let d = a.len();
            let mut num = vec![BigInt::ZERO; d];
            let mut den = BigInt::ONE;
            num[nc.one] = c[c.len() - 1].clone();
            for k in (0..c.len() - 1).rev() {
                let mut next = vec![BigInt::ZERO; d];
                for (j, col) in a.iter().enumerate() {
                    if num[j].is_zero() {
                        continue;
                    }
                    for (i, x) in col {
                        let m = imul(ctx, x, &num[j])?;
                        next[*i] = iadd(ctx, &next[*i], &m)?;
                    }
                }
                den = imul(ctx, &den, &delta)?;
                let added = imul(ctx, &c[k], &den)?;
                next[nc.one] = iadd(ctx, &next[nc.one], &added)?;
                num = next;
                let mut g = den.clone();
                for x in &num {
                    if g.is_one() {
                        break;
                    }
                    if !x.is_zero() {
                        g = igcd(ctx, &g, x)?;
                    }
                }
                if !g.is_one() {
                    for x in num.iter_mut() {
                        if !x.is_zero() {
                            *x = iexact(ctx, x, &g)?;
                        }
                    }
                    den = iexact(ctx, &den, &g)?;
                }
            }
            Ok(num.iter().all(BigInt::is_zero))
        })()
    })
}

/// A rational sparse matrix as integer columns over one positive common denominator.
#[allow(clippy::type_complexity)]
fn integer_columns(ctx: &mut Ctx, cols: &[Vec<(usize, Rational)>]) -> Res<(Vec<Vec<(usize, BigInt)>>, BigInt)> {
    let mut delta = BigInt::ONE;
    for col in cols {
        for (_, x) in col {
            if !x.den.is_one() {
                let g = igcd(ctx, &delta, &x.den)?;
                let q = iexact(ctx, &x.den, &g)?;
                delta = imul(ctx, &delta, &q)?;
            }
        }
    }
    let mut out = Vec::with_capacity(cols.len());
    for col in cols {
        let mut c = Vec::with_capacity(col.len());
        for (i, x) in col {
            let s = iexact(ctx, &delta, &x.den)?;
            c.push((*i, imul(ctx, &x.num, &s)?));
        }
        out.push(c);
    }
    Ok((out, delta))
}

/// A rational polynomial's coefficients times their common denominator.
fn integer_coefficients(ctx: &mut Ctx, p: &[Rational]) -> Res<Vec<BigInt>> {
    let mut l = BigInt::ONE;
    for x in p {
        if !x.den.is_one() {
            let g = igcd(ctx, &l, &x.den)?;
            let q = iexact(ctx, &x.den, &g)?;
            l = imul(ctx, &l, &q)?;
        }
    }
    let mut out = Vec::with_capacity(p.len());
    for x in p {
        let s = iexact(ctx, &l, &x.den)?;
        out.push(imul(ctx, &x.num, &s)?);
    }
    Ok(out)
}
