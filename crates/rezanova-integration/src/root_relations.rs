// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (9A G1): multiplicative independence of roots of one polynomial over Q, by the fully exact generic branch of
//! Zheng's FastBasis (T. Zheng, "Computing multiplicative relations between roots of a polynomial", arXiv:1912.07202,
//! 2019, Algorithm 6.1, p. 16). It proves independence or says nothing; it never claims a dependence from evidence.
//!
//! **The steps,** for f ∈ Q[x]:
//! 1. f is factored over Q; it must be c·g^k for one monic irreducible g of degree n ≥ 2 with g ≠ x (step 1–2;
//!    otherwise no verdict).
//! 2. No root of g is a root of a rational (step 3). Zheng–Xia's RootOfRationalTest is replaced here by an exact
//!    test of ours: if β^m = r ∈ Q then every conjugate is β·ζ with ζ^m = 1, so γ = β^n / N(β) is a root of unity
//!    (N(β) = (−1)^n·g(0) the product of the roots); conversely γ^t = 1 gives β^{nt} = N(β)^t ∈ Q. A root of unity
//!    in a field of degree n has an order t with φ(t) ≤ n, and φ(t) ≥ √(t/2), so t ≤ 2n²: γ^t ≠ 1 for t ≤ 2n², computed
//!    in Q[x]/(g), proves the test. (For irreducible g one root is a root of a rational exactly when all are.)
//!    The branch where they are roots of rationals needs interval arithmetic in Zheng's paper; it is no verdict here,
//!    left to G7.
//! 3. g_[2] = Π_{i<j} (x − βᵢβⱼ) is irreducible over Q (steps 6–7; Cor. 4.2, p. 12: with step 2, the Galois group
//!    is 2-homogeneous exactly then, so R_g is trivial by Thm 3.2). Zheng takes g_[2] from a resultant; it is
//!    computed here from power sums, the same polynomial: the products' power sums are (p_k² − p_{2k})/2 from g's
//!    power sums p_k, and Newton's identities give the coefficients. Its irreducibility is the certified factoring
//!    over Q.
//! 4. The constant term (step 8; Prop. 3.3, p. 11): the relation lattice R_g of all n roots is {0} if g(0) ∉ {±1},
//!    Z·(1, …, 1) if (−1)^n·g(0) = 1 and 2Z·(1, …, 1) if (−1)^n·g(0) = −1.
//!
//! **Consequences** ([`ZhengCertificate::independent`]): a proper subset of the roots is multiplicatively independent
//! (every nonzero vector of R_g has all coordinates nonzero), and so is the whole set when R_g = {0}.
//! Multiplicative independence gives linear independence over Q of their logarithms, on any branches (Σ mᵢ·log βᵢ = 0
//! with integers mᵢ exponentiates to Π βᵢ^{mᵢ} = 1), so Baker's Thm 2.1 applies to them.
//!
//! **The certificate** ([`ZhengCertificate`]) carries both factorizations' evidence; [`verify_zheng`] checks them,
//! recomputes the power test and g_[2] (deterministic arithmetic, no search) and calls no producer.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::mv_factor::{RationalFactorEvidence, factor_rational_evidence, verify_rational_factorization};
use crate::poly::{Poly, PolyRing, divide};
use crate::rational::Rational;

/// R_g, the multiplicative relations among all the roots of g.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lattice {
    /// No relation.
    Zero,
    /// Z·(1, …, 1): the roots' product is 1.
    Ones,
    /// 2Z·(1, …, 1): the roots' product is −1.
    Twos,
}

/// The generic branch's evidence for f.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZhengCertificate {
    /// g, monic irreducible of degree n ≥ 2, f = c·g^k.
    pub minimal: Poly<Rational>,
    /// f's certified factorization over Q.
    pub factors: RationalFactorEvidence,
    /// The bound 2n² below which γ = β^n / N(β) has no power equal to 1.
    pub order_bound: u64,
    /// g_[2] = Π_{i<j} (x − βᵢβⱼ), monic of degree n(n − 1)/2.
    pub pairs: Poly<Rational>,
    /// g_[2]'s certified factorization over Q (one factor, itself).
    pub pairs_factors: RationalFactorEvidence,
    /// R_g.
    pub lattice: Lattice,
}

impl ZhengCertificate {
    /// n, the degree of g.
    pub fn degree(&self) -> usize {
        self.minimal.coefficients().len().saturating_sub(1)
    }

    /// Whether `roots` distinct roots of g are proved multiplicatively independent: fewer than n, or all n with
    /// R_g = {0}.
    pub fn independent(&self, roots: usize) -> bool {
        roots < self.degree() || (roots == self.degree() && self.lattice == Lattice::Zero)
    }
}

fn ring() -> Res<PolyRing<RationalField>> {
    PolyRing::new(RationalField, "x")
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// Whether the certified factorization is c·g^k for one monic irreducible g ≠ x of degree at least two; then g.
fn single_factor(e: &RationalFactorEvidence) -> Option<Poly<Rational>> {
    let f = &e.factorization.factors;
    let g = &f.first()?.0;
    let degree = g.coefficients().len().saturating_sub(1);
    let nonzero_root = g.coefficients().first().is_some_and(|c| !c.is_zero());
    (f.len() == 1 && degree >= 2 && nonzero_root).then(|| g.clone())
}

/// Whether γ = β^n / N(β) has a power γ^t = 1 with 1 ≤ t ≤ 2n², computed in Q[x]/(g) (step 2).
fn root_of_rational(ctx: &mut Ctx, g: &Poly<Rational>) -> Res<bool> {
    let r = ring()?;
    let n = g.coefficients().len() - 1;
    let sign = if n.is_multiple_of(2) { q(1) } else { q(-1) };
    let norm = sign.mul(ctx, &g.coefficients()[0])?;
    let scale = norm.inverse(ctx)?;
    let power = r.monomial(ctx, scale, n)?;
    let gamma = divide(ctx, &r, &power, g)?.remainder;
    let one = r.one();
    let mut p = gamma.clone();
    for _ in 0..2 * n * n {
        if p == one {
            return Ok(true);
        }
        let next = r.mul(ctx, &p, &gamma)?;
        p = divide(ctx, &r, &next, g)?.remainder;
    }
    Ok(false)
}

/// g's power sums p_1, …, p_m (index 0 unused) by Newton's identities.
fn power_sums(ctx: &mut Ctx, g: &Poly<Rational>, m: usize) -> Res<Vec<Rational>> {
    let c = g.coefficients();
    let n = c.len() - 1;
    // a(i) = coefficient of x^{n−i}, zero past the constant term.
    let a = |i: usize| if i <= n { c[n - i].clone() } else { Rational::zero() };
    let mut p = vec![Rational::zero(); m + 1];
    for k in 1..=m {
        let mut s = a(k).mul(ctx, &q(k as i64))?;
        for i in 1..k {
            let t = a(i).mul(ctx, &p[k - i])?;
            s = s.add(ctx, &t)?;
        }
        p[k] = s.neg(ctx)?;
    }
    Ok(p)
}

/// g_[2] = Π_{i<j} (x − βᵢβⱼ) from power sums: its own power sums are (p_k² − p_{2k})/2, then Newton's identities.
pub fn pair_products(ctx: &mut Ctx, g: &Poly<Rational>) -> Res<Poly<Rational>> {
    let n = g.coefficients().len().saturating_sub(1);
    demand(
        n >= 2,
        Code::InvalidInput,
        "pair products of a polynomial of degree two or more",
    )?;
    let big = n * (n - 1) / 2;
    let p = power_sums(ctx, g, 2 * big)?;
    let half = Rational::new(ctx, &BigInt::ONE, &BigInt::from(2))?;
    let mut s = vec![Rational::zero(); big + 1];
    for k in 1..=big {
        let square = p[k].mul(ctx, &p[k])?;
        s[k] = square.sub(ctx, &p[2 * k])?.mul(ctx, &half)?;
    }
    // e_k = (1/k)·Σ_{i=1..k} (−1)^{i−1}·e_{k−i}·s_i.
    let mut e = vec![Rational::one()];
    for k in 1..=big {
        let mut sum = Rational::zero();
        for i in 1..=k {
            let t = e[k - i].mul(ctx, &s[i])?;
            sum = if i % 2 == 1 {
                sum.add(ctx, &t)?
            } else {
                sum.sub(ctx, &t)?
            };
        }
        e.push(sum.div(ctx, &q(k as i64))?);
    }
    // The coefficient of x^{N−k} is (−1)^k·e_k.
    let mut c = vec![Rational::zero(); big + 1];
    for (k, ek) in e.iter().enumerate() {
        c[big - k] = if k.is_multiple_of(2) { ek.clone() } else { ek.neg(ctx)? };
    }
    ring()?.make(ctx, c)
}

/// Whether a certified factorization is `p` alone, monic, multiplicity one.
fn irreducible(e: &RationalFactorEvidence, p: &Poly<Rational>) -> bool {
    let f = &e.factorization.factors;
    f.len() == 1 && f[0].1 == 1 && f[0].0 == *p && e.factorization.unit == Rational::one()
}

/// R_g from the constant term of monic g (step 4).
fn lattice(ctx: &mut Ctx, g: &Poly<Rational>) -> Res<Lattice> {
    let n = g.coefficients().len() - 1;
    let c = &g.coefficients()[0];
    let product = if n.is_multiple_of(2) { c.clone() } else { c.neg(ctx)? };
    Ok(if product == q(1) {
        Lattice::Ones
    } else if product == q(-1) {
        Lattice::Twos
    } else {
        Lattice::Zero
    })
}

/// The generic branch for f: its certificate, or `None` (no verdict) outside the generic set. A producer.
pub fn zheng_generic(ctx: &mut Ctx, f: &Poly<Rational>) -> Res<Option<ZhengCertificate>> {
    ctx.producer("zheng_generic")?;
    let r = ring()?;
    let Some(factors) = factor_rational_evidence(ctx, &r, f)? else {
        return Ok(None);
    };
    let Some(g) = single_factor(&factors) else {
        return Ok(None);
    };
    if root_of_rational(ctx, &g)? {
        return Ok(None);
    }
    let pairs = pair_products(ctx, &g)?;
    let Some(pairs_factors) = factor_rational_evidence(ctx, &r, &pairs)? else {
        return Ok(None);
    };
    if !irreducible(&pairs_factors, &pairs) {
        return Ok(None);
    }
    let n = (g.coefficients().len() - 1) as u64;
    let lattice = lattice(ctx, &g)?;
    Ok(Some(ZhengCertificate {
        minimal: g,
        factors,
        order_bound: 2 * n * n,
        pairs,
        pairs_factors,
        lattice,
    }))
}

/// Checks a certificate for f without producers: f's factorization is c·g^k, γ has no power 1 up to 2n², g_[2] is
/// recomputed and certified irreducible, and R_g matches g's constant term.
pub fn verify_zheng(ctx: &mut Ctx, f: &Poly<Rational>, z: &ZhengCertificate) -> Res<()> {
    let r = ring()?;
    verify_rational_factorization(ctx, &r, f, &z.factors)?;
    demand(
        single_factor(&z.factors).as_ref() == Some(&z.minimal),
        Code::VerificationFailed,
        "one irreducible factor, not x, of degree two or more",
    )?;
    let n = (z.degree()) as u64;
    demand(
        z.order_bound == 2 * n * n,
        Code::VerificationFailed,
        "root-of-unity order bound",
    )?;
    demand(
        !root_of_rational(ctx, &z.minimal)?,
        Code::VerificationFailed,
        "no root a root of a rational",
    )?;
    demand(
        pair_products(ctx, &z.minimal)? == z.pairs,
        Code::VerificationFailed,
        "pair products",
    )?;
    verify_rational_factorization(ctx, &r, &z.pairs, &z.pairs_factors)?;
    demand(
        irreducible(&z.pairs_factors, &z.pairs),
        Code::VerificationFailed,
        "pair products irreducible",
    )?;
    demand(
        lattice(ctx, &z.minimal)? == z.lattice,
        Code::VerificationFailed,
        "relation lattice from the constant term",
    )
}

#[cfg(test)]
mod tests;
