// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT4 G5b): the bounded polynomial Pell equation over any field (port of
//! `core/polynomial-pell-arithmetic.ts`).
//!
//! For a monic square-free h of degree 2m, the least unit p − q√h (p² − h·q² a nonzero constant) is the first
//! convergent of the continued fraction of √h whose norm is constant (Platonov 2014, Theorem 8.2; Merkert 2017,
//! Theorem 6.3). The expansion starts from the polynomial part a₀ of √h; a complete quotient is (a₀ + tₙ)/sₙ, its
//! partial quotient aₙ = ⌊(a₀ + tₙ)/sₙ⌋, then tₙ₊₁ = aₙsₙ − tₙ and sₙ₊₁ = (h − tₙ₊₁²)/sₙ, and the convergents
//! pₙ/qₙ follow the usual recurrences with pₙ² − h·qₙ² = (−1)ⁿ⁺¹sₙ₊₁. The search stops at the first constant norm
//! (`Unit`) or as soon as a convergent's degree would pass the requested bound (`BoundedEmpty`, which proves only
//! that no unit has degree up to the bound). Every step is kept, and the verifier checks each transition, each
//! convergent and each norm identity coefficient by coefficient, without the producer.
//!
//! This carries no coefficient authority: the registered entry ([`crate::hyper_domain`] over number fields, G6 over
//! finite fields) certifies the field and the request first.

#[cfg(test)]
mod tests;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Bezout, Division, Poly, PolyRing, divide, extended_gcd, verify_division};
use crate::quotient::verify_bezout;

/// How a step's division is checked: TypeScript's two registered entries word it differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivisionCheck {
    /// Over Q and number fields (`verifyDivision`: "polynomial divisor", "remainder degree", "division
    /// reconstruction").
    Polynomial,
    /// Over finite fields (G6: "finite Pell exact quotient and remainder").
    Finite,
}

/// One step of the expansion (TypeScript's `PellArithmeticStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step<E> {
    /// tₙ.
    pub offset: Poly<E>,
    /// sₙ.
    pub denominator: Poly<E>,
    /// (a₀ + tₙ) divided by sₙ; the quotient is aₙ.
    pub division: Division<E>,
    /// tₙ₊₁ = aₙsₙ − tₙ.
    pub next_offset: Poly<E>,
    /// sₙ₊₁ = (h − tₙ₊₁²)/sₙ.
    pub next_denominator: Poly<E>,
    /// pₙ, absent on the step that passes the bound.
    pub numerator: Option<Poly<E>>,
    /// qₙ, absent on the step that passes the bound.
    pub convergent_denominator: Option<Poly<E>>,
    /// pₙ² − h·qₙ² = (−1)ⁿ⁺¹sₙ₊₁, absent on the step that passes the bound.
    pub norm: Option<Poly<E>>,
}

/// The outcome's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The least unit was found within the bound.
    Unit,
    /// No unit has degree at most the bound.
    BoundedEmpty,
}

/// A bounded Pell decision (TypeScript's `PellArithmeticDecision`, rule `polynomial-pell-bounded-cf-v1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision<E> {
    /// h.
    pub input: Poly<E>,
    /// The requested bound on the unit's degree.
    pub maximum_degree: BigInt,
    /// gcd(h, h′) = 1 with its Bézout identity.
    pub square_free: Bezout<E>,
    /// a₀, the polynomial part of √h.
    pub polynomial_part: Poly<E>,
    /// Every step, in order.
    pub steps: Vec<Step<E>>,
    /// The outcome.
    pub kind: Kind,
    /// p of the least unit.
    pub numerator: Option<Poly<E>>,
    /// q of the least unit.
    pub denominator: Option<Poly<E>>,
    /// The constant p² − h·q².
    pub norm: Option<E>,
    /// deg p.
    pub least_degree: Option<BigInt>,
}

/// a₀ with a₀² agreeing with h in its top m + 1 coefficients, from the top down (h monic of degree 2m).
fn polynomial_part<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, h: &Poly<F::E>, m: usize) -> Res<Poly<F::E>> {
    let f = &r.base;
    ctx.allocate(m as u64 + 1)?;
    let two = f.of_integer(ctx, &BigInt::from(2))?;
    let mut cs = vec![f.zero(); m + 1];
    cs[m] = f.one();
    for k in (0..m).rev() {
        let mut sum = f.zero();
        for i in k..=m {
            ctx.tick(1)?;
            let product = f.mul(ctx, &cs[i], &cs[m + k - i])?;
            sum = f.add(ctx, &sum, &product)?;
        }
        let top = h.coefficients().get(m + k).cloned().unwrap_or_else(|| f.zero());
        let difference = f.sub(ctx, &top, &sum)?;
        cs[k] = f.exact_divide(ctx, &difference, &two)?;
    }
    r.make(ctx, cs)
}

/// Checks p² − h·q² = norm coefficient by coefficient, never forming a polynomial of twice the unit's degree.
fn verify_norm<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    p: &Poly<F::E>,
    q: &Poly<F::E>,
    norm: &Poly<F::E>,
) -> Res<()> {
    let f = &r.base;
    let (pc, qc, hc, nc) = (
        p.coefficients(),
        q.coefficients(),
        h.coefficients(),
        norm.coefficients(),
    );
    let size = nc
        .len()
        .max((2 * pc.len()).saturating_sub(1))
        .max((hc.len() + 2 * qc.len()).saturating_sub(2));
    for k in 0..size {
        ctx.tick(1)?;
        let mut value = f.zero();
        if !pc.is_empty() {
            for i in (k + 1).saturating_sub(pc.len())..=k.min(pc.len() - 1) {
                let t = f.mul(ctx, &pc[i], &pc[k - i])?;
                value = f.add(ctx, &value, &t)?;
            }
        }
        for (j, hj) in hc.iter().enumerate().take(k + 1) {
            let power = k - j;
            let mut coefficient = f.zero();
            if !qc.is_empty() {
                for i in (power + 1).saturating_sub(qc.len())..=power.min(qc.len() - 1) {
                    let t = f.mul(ctx, &qc[i], &qc[power - i])?;
                    coefficient = f.add(ctx, &coefficient, &t)?;
                }
            }
            let t = f.mul(ctx, hj, &coefficient)?;
            value = f.sub(ctx, &value, &t)?;
        }
        let expected = nc.get(k).cloned().unwrap_or_else(|| f.zero());
        demand(
            value == expected,
            Code::VerificationFailed,
            "complete independent Pell norm identity",
        )?;
    }
    Ok(())
}

fn check_division<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    check: DivisionCheck,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    d: &Division<F::E>,
) -> Res<()> {
    match check {
        DivisionCheck::Polynomial => verify_division(ctx, r, a, b, d),
        DivisionCheck::Finite => {
            let ok = !b.is_zero() && d.remainder.degree() < b.degree() && {
                let product = r.mul(ctx, b, &d.quotient)?;
                r.add(ctx, &product, &d.remainder)? == *a
            };
            demand(ok, Code::VerificationFailed, "finite Pell exact quotient and remainder")
        }
    }
}

/// The running convergents: (pₙ₋₁, pₙ₋₂, qₙ₋₁, qₙ₋₂).
struct Convergents<E> {
    p: Poly<E>,
    p2: Poly<E>,
    q: Poly<E>,
    q2: Poly<E>,
}

impl<E: Clone> Convergents<E> {
    fn start<F: Field<E = E>>(r: &PolyRing<F>) -> Self {
        Convergents {
            p: r.one(),
            p2: r.zero(),
            q: r.zero(),
            q2: r.one(),
        }
    }

    fn next<F: Field<E = E>>(&self, ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<E>) -> Res<(Poly<E>, Poly<E>)> {
        let ap = r.mul(ctx, a, &self.p)?;
        let aq = r.mul(ctx, a, &self.q)?;
        Ok((r.add(ctx, &ap, &self.p2)?, r.add(ctx, &aq, &self.q2)?))
    }

    fn shift(&mut self, p: Poly<E>, q: Poly<E>) {
        self.p2 = core::mem::replace(&mut self.p, p);
        self.q2 = core::mem::replace(&mut self.q, q);
    }
}

fn bound_exceeds(degree: isize, maximum: &BigInt) -> bool {
    BigInt::from(degree as i64) > *maximum
}

/// Checks a decision against (h, the bound) without the producer (TypeScript's `verifyPellArithmetic`, every check
/// of it); `m` is half of deg h, which the registered entry has checked.
pub fn verify<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    check: DivisionCheck,
    h: &Poly<F::E>,
    maximum_degree: &BigInt,
    proof: &Decision<F::E>,
    m: usize,
) -> Res<()> {
    checked(ctx, r, check, h, maximum_degree, proof, m, Norms::Every)
}

/// Which steps' norm identities pₙ² − h·qₙ² = Nₙ are checked coefficient by coefficient.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Norms {
    /// Every step's (TypeScript's verifier).
    Every,
    /// The unit's only (the producer's own check). The other steps' identities follow from what is checked at every
    /// step (sₙ ≠ 0, tₙ₊₁ = aₙsₙ − tₙ, sₙsₙ₊₁ = h − tₙ₊₁² and the convergent recurrences), by induction on n
    /// together with pₙpₙ₋₁ − h·qₙqₙ₋₁ = (−1)ⁿtₙ₊₁, from s₋₁ = h: the step gives pₙ² − h·qₙ² =
    /// (−1)ⁿ⁺¹(sₙ₋₁ + aₙ(tₙ − tₙ₊₁)), and sₙ(sₙ₋₁ + aₙ(tₙ − tₙ₊₁)) = (h − tₙ²) + (tₙ + tₙ₊₁)(tₙ − tₙ₊₁) = sₙsₙ₊₁,
    /// so pₙ² − h·qₙ² = (−1)ⁿ⁺¹sₙ₊₁ in the domain K[x] (the identity of Merkert 2017, (6.10)–(6.11)).
    Unit,
}

#[allow(clippy::too_many_arguments)]
fn checked<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    check: DivisionCheck,
    h: &Poly<F::E>,
    maximum_degree: &BigInt,
    proof: &Decision<F::E>,
    m: usize,
    norms: Norms,
) -> Res<()> {
    let f = &r.base;
    demand(
        proof.maximum_degree == *maximum_degree && proof.input == *h,
        Code::VerificationFailed,
        "Pell complete explicit request",
    )?;
    let derivative = r.derivative(ctx, h)?;
    verify_bezout(ctx, r, h, &derivative, &proof.square_free)?;
    demand(
        proof.square_free.gcd == r.one(),
        Code::VerificationFailed,
        "square-free Pell polynomial",
    )?;
    let a0 = &proof.polynomial_part;
    let square = r.mul(ctx, a0, a0)?;
    let rest = r.sub(ctx, h, &square)?;
    demand(
        a0.degree() == m as isize && a0.leading() == Some(&f.one()) && rest.degree() < m as isize,
        Code::VerificationFailed,
        "complete formal square-root polynomial part",
    )?;
    let empty = proof.numerator.is_none()
        && proof.denominator.is_none()
        && proof.norm.is_none()
        && proof.least_degree.is_none();
    if *maximum_degree < BigInt::from(m as u64) {
        return demand(
            proof.kind == Kind::BoundedEmpty && proof.steps.is_empty() && empty,
            Code::VerificationFailed,
            "universal Pell degree lower bound",
        );
    }
    demand(
        !proof.steps.is_empty(),
        Code::VerificationFailed,
        "Pell continued-fraction coverage",
    )?;
    let (mut offset, mut denominator) = (r.zero(), r.one());
    let mut c = Convergents::start(r);
    let (mut cut, mut terminal) = (false, None);
    let last = proof.steps.len() - 1;
    for (i, s) in proof.steps.iter().enumerate() {
        demand(
            s.offset == offset && s.denominator == denominator && !denominator.is_zero(),
            Code::VerificationFailed,
            "ordered Pell complete quotient",
        )?;
        let dividend = r.add(ctx, a0, &offset)?;
        check_division(ctx, r, check, &dividend, &denominator, &s.division)?;
        let a = &s.division.quotient;
        let transition = !a.is_zero()
            && (i == 0 || a.degree() > 0)
            && {
                let ad = r.mul(ctx, a, &denominator)?;
                let product = r.mul(ctx, &denominator, &s.next_denominator)?;
                let square = r.mul(ctx, &s.next_offset, &s.next_offset)?;
                s.next_offset == r.sub(ctx, &ad, &offset)? && product == r.sub(ctx, h, &square)?
            }
            && !s.next_denominator.is_zero()
            && s.next_denominator.degree() < m as isize;
        demand(transition, Code::VerificationFailed, "Pell exact norm transition")?;
        let degree = a.degree() + c.p.degree();
        if bound_exceeds(degree, maximum_degree) {
            demand(
                i == last
                    && s.numerator.is_none()
                    && s.convergent_denominator.is_none()
                    && s.norm.is_none()
                    && proof.kind == Kind::BoundedEmpty,
                Code::VerificationFailed,
                "complete Pell degree cut",
            )?;
            cut = true;
            break;
        }
        let (Some(numerator), Some(convergent), Some(norm)) = (&s.numerator, &s.convergent_denominator, &s.norm) else {
            return demand(false, Code::VerificationFailed, "missing Pell convergent");
        };
        let (p, q) = c.next(ctx, r, a)?;
        demand(
            p == *numerator
                && q == *convergent
                && p.degree() == degree
                && p.degree() > c.p.degree()
                && p.degree() == q.degree() + m as isize
                && !q.is_zero(),
            Code::VerificationFailed,
            "Pell convergent strict progress/reconstruction",
        )?;
        let signed = if i % 2 == 0 {
            r.neg(ctx, &s.next_denominator)?
        } else {
            s.next_denominator.clone()
        };
        demand(signed == *norm, Code::VerificationFailed, "Pell indexed norm sign")?;
        if norms == Norms::Every || signed.degree() == 0 {
            verify_norm(ctx, r, h, &p, &q, &signed)?;
        }
        if signed.degree() == 0 {
            demand(
                i == last && proof.kind == Kind::Unit,
                Code::VerificationFailed,
                "first Pell unit coverage",
            )?;
            terminal = Some(s);
            break;
        }
        c.shift(p, q);
        offset = s.next_offset.clone();
        denominator = s.next_denominator.clone();
    }
    if proof.kind == Kind::Unit {
        let ok = match (
            terminal,
            &proof.numerator,
            &proof.denominator,
            &proof.norm,
            &proof.least_degree,
        ) {
            (Some(t), Some(p), Some(q), Some(norm), Some(least)) => {
                t.numerator.as_ref() == Some(p)
                    && t.convergent_denominator.as_ref() == Some(q)
                    && t.norm.as_ref().and_then(|n| n.coefficients().first()) == Some(norm)
                    && !f.is_zero(norm)
                    && *least == BigInt::from(p.degree() as i64)
            }
            _ => false,
        };
        demand(ok, Code::VerificationFailed, "least-degree constant-norm Pell unit")
    } else {
        demand(cut && empty, Code::VerificationFailed, "complete bounded Pell absence")
    }
}

/// The bounded decision for a monic square-free h of degree 2m (TypeScript's `solvePellArithmetic`), checked before
/// it is returned: every check of [`verify`], the norm identity coefficient by coefficient at the unit only (the
/// others follow from the checked transitions and recurrences; see `Norms::Unit`).
pub fn solve<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    check: DivisionCheck,
    h: &Poly<F::E>,
    maximum_degree: &BigInt,
    m: usize,
) -> Res<Decision<F::E>> {
    let derivative = r.derivative(ctx, h)?;
    let square_free = extended_gcd(ctx, r, h, &derivative)?;
    demand(
        square_free.gcd == r.one(),
        Code::InvalidInput,
        "square-free Pell input required",
    )?;
    let polynomial_part = polynomial_part(ctx, r, h, m)?;
    let mut proof = Decision {
        input: h.clone(),
        maximum_degree: maximum_degree.clone(),
        square_free,
        polynomial_part,
        steps: Vec::new(),
        kind: Kind::BoundedEmpty,
        numerator: None,
        denominator: None,
        norm: None,
        least_degree: None,
    };
    if *maximum_degree >= BigInt::from(m as u64) {
        expand(ctx, r, h, maximum_degree, m, &mut proof)?;
    }
    checked(ctx, r, check, h, maximum_degree, &proof, m, Norms::Unit)?;
    Ok(proof)
}

/// The expansion until the first constant norm or the bound.
fn expand<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    maximum_degree: &BigInt,
    m: usize,
    proof: &mut Decision<F::E>,
) -> Res<()> {
    let (mut offset, mut denominator) = (r.zero(), r.one());
    let mut c = Convergents::start(r);
    loop {
        let dividend = r.add(ctx, &proof.polynomial_part, &offset)?;
        let division = divide(ctx, r, &dividend, &denominator)?;
        let a = division.quotient.clone();
        let ad = r.mul(ctx, &a, &denominator)?;
        let next_offset = r.sub(ctx, &ad, &offset)?;
        demand(
            !a.is_zero() && (proof.steps.is_empty() || a.degree() > 0),
            Code::VerificationFailed,
            "Pell partial-quotient progress",
        )?;
        let square = r.mul(ctx, &next_offset, &next_offset)?;
        let rest = r.sub(ctx, h, &square)?;
        let next = divide(ctx, r, &rest, &denominator)?;
        demand(
            next.remainder.is_zero(),
            Code::VerificationFailed,
            "exact Pell denominator division",
        )?;
        let next_denominator = next.quotient;
        demand(
            !next_denominator.is_zero() && next_denominator.degree() < m as isize,
            Code::VerificationFailed,
            "Pell complete-quotient degree bound",
        )?;
        ctx.allocate(9)?;
        let degree = a.degree() + c.p.degree();
        if bound_exceeds(degree, maximum_degree) {
            proof.steps.push(Step {
                offset,
                denominator,
                division,
                next_offset,
                next_denominator,
                numerator: None,
                convergent_denominator: None,
                norm: None,
            });
            return Ok(());
        }
        let (p, q) = c.next(ctx, r, &a)?;
        let norm = if proof.steps.len() % 2 == 0 {
            r.neg(ctx, &next_denominator)?
        } else {
            next_denominator.clone()
        };
        let unit = norm.degree() == 0;
        proof.steps.push(Step {
            offset,
            denominator,
            division,
            next_offset: next_offset.clone(),
            next_denominator: next_denominator.clone(),
            numerator: Some(p.clone()),
            convergent_denominator: Some(q.clone()),
            norm: Some(norm.clone()),
        });
        if unit {
            proof.kind = Kind::Unit;
            proof.least_degree = Some(BigInt::from(p.degree() as i64));
            proof.norm = norm.coefficients().first().cloned();
            proof.numerator = Some(p);
            proof.denominator = Some(q);
            return Ok(());
        }
        c.shift(p, q);
        offset = next_offset;
        denominator = next_denominator;
    }
}
