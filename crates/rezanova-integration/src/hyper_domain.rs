// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L9 (PORT4 G5a): registered Cantor and balanced domains over number fields (ports of `core/hyperelliptic-cantor.ts`
//! and `core/hyperelliptic-balanced.ts`), and Mazur's list (`core/elliptic-rational-orders.ts`).
//!
//! A domain is y² = h over a tower of number fields over Q: h of odd degree 2g + 1 for Cantor's ramified model, of even
//! degree 2g + 2 with a supplied root of its leading coefficient for the balanced split model, admitted with its
//! square-free Bézout identity with h′ (GCD one) and the tower's whole evidence (Trager's included). The domains'
//! fields are private, so a domain exists only through its constructors (TypeScript's registry); every operation
//! checks its domain first and its operands' coefficients, then runs the generic arithmetic of [`crate::cantor`] and
//! [`crate::balanced`]. Characteristic two never arises here (G6's finite-field owners refuse it).
//!
//! The bounded Pell entry (G5b, `core/polynomial-pell.ts`) checks the same coefficients and tower, then a monic h of
//! even degree, and runs [`crate::pell`].

#[cfg(test)]
mod tests;

use rezanova_bigint::BigInt;

use crate::alg_factor::check_level;
use crate::algebraic::{Alg, AlgebraicField};
use crate::balanced::{self, BalancedDivisor, BalancedModel, Infinity, Normalization};
use crate::cantor::{self, CantorPair};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::pell::{self, DivisionCheck};
use crate::poly::{Bezout, Poly, PolyRing, extended_gcd};
use crate::quotient::verify_bezout;
use crate::rational::Rational;

/// Mazur's possible orders of a rational torsion point on an elliptic curve over Q (Mazur 1977); valid over Q only,
/// and callers certify rational constants (TypeScript's `rationalEllipticOrders`).
pub const RATIONAL_ELLIPTIC_ORDERS: [u64; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12];

/// A number field: one height of a tower over Q.
pub type NumberField<'a> = AlgebraicField<'a, RationalField>;
/// An element of a number field.
pub type Number = Alg<Rational>;
/// Polynomials over a number field.
pub type NumberRing<'a> = PolyRing<NumberField<'a>>;

/// A registered ramified model y² = h, deg h = 2g + 1 (TypeScript's `CantorDomain`).
#[derive(Clone, Debug)]
pub struct CantorDomain<'a> {
    ring: NumberRing<'a>,
    polynomial: Poly<Number>,
    square_free: Bezout<Number>,
    genus: usize,
}

/// A registered split model y² = h, deg h = 2g + 2 (TypeScript's `BalancedDomain`).
#[derive(Clone, Debug)]
pub struct BalancedDomain<'a> {
    ring: NumberRing<'a>,
    model: BalancedModel<Number>,
    infinity_remainder: Poly<Number>,
    square_free: Bezout<Number>,
}

/// Checks a polynomial's coefficients against the ring's field (TypeScript's `ring.assert`).
fn assert_polynomial(r: &NumberRing<'_>, p: &Poly<Number>) -> Res<()> {
    for c in p.coefficients() {
        r.base.check(c)?;
    }
    Ok(())
}

/// The ring's tower with its whole evidence, h's coefficients, and h's degree (TypeScript's `source`).
fn source(ctx: &mut Ctx, ring: &NumberRing<'_>, h: &Poly<Number>) -> Res<isize> {
    assert_polynomial(ring, h)?;
    ring.base.tower.verify_with(ctx, &mut check_level)?;
    Ok(h.degree())
}

/// Half the degree of a bounded Pell request: h monic of even degree 2m > 0 and a bound D ≥ 0 (TypeScript's
/// `source` in `polynomial-pell.ts`).
fn pell_half_degree(ctx: &mut Ctx, ring: &NumberRing<'_>, h: &Poly<Number>, maximum_degree: &BigInt) -> Res<usize> {
    let degree = source(ctx, ring, h)?;
    demand(
        !maximum_degree.is_negative() && degree > 0 && degree % 2 == 0 && h.leading() == Some(&ring.base.one()),
        Code::InvalidInput,
        "monic even-degree bounded Pell input",
    )?;
    Ok((degree / 2) as usize)
}

/// The least unit p − q√h of degree at most the bound, or a bounded absence (TypeScript's `solvePolynomialPellWithin`).
pub fn solve_pell(
    ctx: &mut Ctx,
    ring: &NumberRing<'_>,
    h: &Poly<Number>,
    maximum_degree: &BigInt,
) -> Res<pell::Decision<Number>> {
    let m = pell_half_degree(ctx, ring, h, maximum_degree)?;
    ctx.allocate(17)?;
    pell::solve(ctx, ring, DivisionCheck::Polynomial, h, maximum_degree, m)
}

/// Checks a bounded Pell decision without the producer (TypeScript's `verifyPolynomialPellWithin`).
pub fn verify_pell(
    ctx: &mut Ctx,
    ring: &NumberRing<'_>,
    h: &Poly<Number>,
    maximum_degree: &BigInt,
    proof: &pell::Decision<Number>,
) -> Res<()> {
    let m = pell_half_degree(ctx, ring, h, maximum_degree)?;
    demand(
        proof.maximum_degree == *maximum_degree,
        Code::VerificationFailed,
        "Pell exact requested degree bound",
    )?;
    pell::verify(ctx, ring, DivisionCheck::Polynomial, h, maximum_degree, proof, m)
}

fn cantor_genus(ctx: &mut Ctx, ring: &NumberRing<'_>, h: &Poly<Number>) -> Res<usize> {
    let degree = source(ctx, ring, h)?;
    demand(
        degree >= 1 && degree % 2 == 1,
        Code::InvalidInput,
        "odd-degree Cantor model",
    )?;
    Ok(((degree - 1) / 2) as usize)
}

fn balanced_genus(ctx: &mut Ctx, ring: &NumberRing<'_>, h: &Poly<Number>) -> Res<usize> {
    let degree = source(ctx, ring, h)?;
    demand(
        degree >= 2 && degree % 2 == 0,
        Code::InvalidInput,
        "even-degree balanced model",
    )?;
    Ok((degree / 2 - 1) as usize)
}

fn square_free_identity(ctx: &mut Ctx, ring: &NumberRing<'_>, h: &Poly<Number>, proof: &Bezout<Number>) -> Res<bool> {
    let derivative = ring.derivative(ctx, h)?;
    verify_bezout(ctx, ring, h, &derivative, proof)?;
    Ok(proof.gcd == ring.one())
}

impl<'a> CantorDomain<'a> {
    /// The ring.
    pub fn ring(&self) -> &NumberRing<'a> {
        &self.ring
    }

    /// h.
    pub fn polynomial(&self) -> &Poly<Number> {
        &self.polynomial
    }

    /// h's Bézout identity with h′.
    pub fn square_free(&self) -> &Bezout<Number> {
        &self.square_free
    }

    /// The genus.
    pub fn genus(&self) -> usize {
        self.genus
    }

    /// The domain of h (TypeScript's `constructCantorDomain`).
    pub fn construct(ctx: &mut Ctx, ring: NumberRing<'a>, h: Poly<Number>) -> Res<CantorDomain<'a>> {
        cantor_genus(ctx, &ring, &h)?;
        let derivative = ring.derivative(ctx, &h)?;
        let square_free = extended_gcd(ctx, &ring, &h, &derivative)?;
        CantorDomain::reconstruct(ctx, ring, h, square_free)
    }

    /// The domain of h from its square-free evidence (TypeScript's `reconstructCantorDomainWithin`).
    pub fn reconstruct(
        ctx: &mut Ctx,
        ring: NumberRing<'a>,
        h: Poly<Number>,
        square_free: Bezout<Number>,
    ) -> Res<CantorDomain<'a>> {
        let genus = cantor_genus(ctx, &ring, &h)?;
        let unit = square_free_identity(ctx, &ring, &h, &square_free)?;
        demand(unit, Code::InvalidInput, "square-free Cantor polynomial")?;
        ctx.allocate(4)?;
        let domain = CantorDomain {
            ring,
            polynomial: h,
            square_free,
            genus,
        };
        domain.verify(ctx)?;
        Ok(domain)
    }

    /// Checks the domain (TypeScript's `verifyCantorDomainWithin`).
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        ctx.tick(1)?;
        let genus = cantor_genus(ctx, &self.ring, &self.polynomial)?;
        let unit = square_free_identity(ctx, &self.ring, &self.polynomial, &self.square_free)?;
        demand(
            self.genus == genus && unit,
            Code::VerificationFailed,
            "smooth complete ramified model",
        )
    }

    fn operands(&self, ctx: &mut Ctx, pairs: &[&CantorPair<Number>]) -> Res<()> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        for p in pairs {
            for q in [&p.u, &p.v, &p.norm_quotient] {
                assert_polynomial(&self.ring, q)?;
            }
        }
        Ok(())
    }

    /// The checked pair (u, v) (TypeScript's `constructMumfordPairWithin`).
    pub fn pair(&self, ctx: &mut Ctx, u: Poly<Number>, v: Poly<Number>) -> Res<CantorPair<Number>> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        assert_polynomial(&self.ring, &u)?;
        assert_polynomial(&self.ring, &v)?;
        cantor::construct_pair(ctx, &self.ring, &self.polynomial, u, v)
    }

    /// Checks a pair (TypeScript's `verifyMumfordPairWithin`).
    pub fn verify_pair(&self, ctx: &mut Ctx, pair: &CantorPair<Number>) -> Res<()> {
        self.operands(ctx, &[pair])?;
        cantor::verify_pair(ctx, &self.ring, &self.polynomial, pair)
    }

    /// The reduced sum (TypeScript's `addMumfordPairsWithin`).
    pub fn add(
        &self,
        ctx: &mut Ctx,
        left: &CantorPair<Number>,
        right: &CantorPair<Number>,
    ) -> Res<cantor::Addition<Number>> {
        self.operands(ctx, &[left, right])?;
        cantor::add(ctx, &self.ring, &self.polynomial, self.genus, left, right)
    }

    /// Checks a sum (TypeScript's `verifyMumfordAdditionWithin`).
    pub fn verify_addition(
        &self,
        ctx: &mut Ctx,
        left: &CantorPair<Number>,
        right: &CantorPair<Number>,
        proof: &cantor::Addition<Number>,
    ) -> Res<()> {
        self.operands(ctx, &[left, right])?;
        cantor::verify_addition(ctx, &self.ring, &self.polynomial, self.genus, left, right, proof)
    }

    /// The signed multiple (TypeScript's `multiplyMumfordPairWithin`).
    pub fn multiply(
        &self,
        ctx: &mut Ctx,
        input: &CantorPair<Number>,
        coefficient: &BigInt,
    ) -> Res<cantor::Multiple<Number>> {
        self.operands(ctx, &[input])?;
        cantor::multiply(ctx, &self.ring, &self.polynomial, self.genus, input, coefficient)
    }

    /// Checks a multiple (TypeScript's `verifyMumfordMultipleWithin`).
    pub fn verify_multiple(
        &self,
        ctx: &mut Ctx,
        input: &CantorPair<Number>,
        coefficient: &BigInt,
        proof: &cantor::Multiple<Number>,
    ) -> Res<()> {
        self.verify(ctx)?;
        demand(
            proof.coefficient == *coefficient,
            Code::VerificationFailed,
            "Mumford exact coefficient",
        )?;
        self.operands(ctx, &[input])?;
        cantor::verify_multiple(ctx, &self.ring, &self.polynomial, self.genus, input, coefficient, proof)
    }
}

impl<'a> BalancedDomain<'a> {
    /// The ring.
    pub fn ring(&self) -> &NumberRing<'a> {
        &self.ring
    }

    /// h, V±, and the genus.
    pub fn model(&self) -> &BalancedModel<Number> {
        &self.model
    }

    /// h − V⁺².
    pub fn infinity_remainder(&self) -> &Poly<Number> {
        &self.infinity_remainder
    }

    /// h's Bézout identity with h′.
    pub fn square_free(&self) -> &Bezout<Number> {
        &self.square_free
    }

    /// The domain of h with the root of its leading coefficient that names ∞⁺ (TypeScript's
    /// `constructBalancedDomainWithin`).
    pub fn construct(ctx: &mut Ctx, ring: NumberRing<'a>, h: Poly<Number>, root: &Number) -> Res<BalancedDomain<'a>> {
        balanced_genus(ctx, &ring, &h)?;
        ring.base.check(root)?;
        ctx.allocate(14)?;
        let derivative = ring.derivative(ctx, &h)?;
        let square_free = extended_gcd(ctx, &ring, &h, &derivative)?;
        let infinity = balanced::construct_infinity(ctx, &ring, &h, root)?;
        BalancedDomain::reconstruct(ctx, ring, h, square_free, infinity)
    }

    /// The domain of h from its evidence (TypeScript's `reconstructBalancedDomainWithin`).
    pub fn reconstruct(
        ctx: &mut Ctx,
        ring: NumberRing<'a>,
        h: Poly<Number>,
        square_free: Bezout<Number>,
        infinity: Infinity<Number>,
    ) -> Res<BalancedDomain<'a>> {
        let genus = balanced_genus(ctx, &ring, &h)?;
        let unit = square_free_identity(ctx, &ring, &h, &square_free)?;
        demand(unit, Code::InvalidInput, "square-free balanced model")?;
        ctx.allocate(21)?;
        balanced::verify_infinity(ctx, &ring, &h, genus, &infinity)?;
        let domain = BalancedDomain {
            ring,
            model: BalancedModel {
                polynomial: h,
                plus: infinity.plus,
                minus: infinity.minus,
                genus,
            },
            infinity_remainder: infinity.infinity_remainder,
            square_free,
        };
        domain.verify(ctx)?;
        Ok(domain)
    }

    /// The parts at infinity.
    pub fn infinity(&self) -> Infinity<Number> {
        Infinity {
            plus: self.model.plus.clone(),
            minus: self.model.minus.clone(),
            infinity_remainder: self.infinity_remainder.clone(),
        }
    }

    /// Checks the domain (TypeScript's `verifyBalancedDomainWithin`).
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        ctx.tick(1)?;
        let genus = balanced_genus(ctx, &self.ring, &self.model.polynomial)?;
        demand(
            self.model.genus == genus,
            Code::VerificationFailed,
            "complete balanced genus",
        )?;
        let unit = square_free_identity(ctx, &self.ring, &self.model.polynomial, &self.square_free)?;
        demand(unit, Code::VerificationFailed, "smooth balanced model")?;
        ctx.allocate(14)?;
        let infinity = self.infinity();
        balanced::verify_infinity(ctx, &self.ring, &self.model.polynomial, genus, &infinity)
    }

    fn operands(&self, ctx: &mut Ctx, divisors: &[&BalancedDivisor<Number>]) -> Res<()> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        for d in divisors {
            for q in [&d.pair.u, &d.pair.v, &d.pair.norm_quotient] {
                assert_polynomial(&self.ring, q)?;
            }
        }
        Ok(())
    }

    /// The canonical divisor of (u, v) with weight n at ∞⁺ (TypeScript's `constructBalancedMumfordWithin`).
    pub fn divisor(&self, ctx: &mut Ctx, u: Poly<Number>, v: Poly<Number>, n: &BigInt) -> Res<Normalization<Number>> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        assert_polynomial(&self.ring, &u)?;
        assert_polynomial(&self.ring, &v)?;
        let pair = balanced::construct_pair(ctx, &self.ring, &self.model, u, v)?;
        balanced::normalize(ctx, &self.ring, &self.model, &pair, n)
    }

    /// Checks a canonical divisor (TypeScript's `verifyBalancedMumfordWithin`).
    pub fn verify_divisor(&self, ctx: &mut Ctx, divisor: &BalancedDivisor<Number>) -> Res<()> {
        self.operands(ctx, &[divisor])?;
        balanced::verify_divisor(ctx, &self.ring, &self.model, divisor)
    }

    /// Checks a normalization of (u, v) at weight n (TypeScript's `verifyBalancedMumfordNormalizationWithin`).
    pub fn verify_normalization(
        &self,
        ctx: &mut Ctx,
        u: &Poly<Number>,
        v: &Poly<Number>,
        n: &BigInt,
        proof: &Normalization<Number>,
    ) -> Res<()> {
        self.verify(ctx)?;
        demand(
            *u == proof.input.u && *v == proof.input.v,
            Code::VerificationFailed,
            "balanced original coordinates",
        )?;
        ctx.allocate(14)?;
        balanced::verify_normalization(ctx, &self.ring, &self.model, &proof.input, n, proof)
    }

    /// The sum (TypeScript's `addBalancedMumfordWithin`).
    pub fn add(
        &self,
        ctx: &mut Ctx,
        left: &BalancedDivisor<Number>,
        right: &BalancedDivisor<Number>,
    ) -> Res<balanced::Addition<Number>> {
        self.operands(ctx, &[left, right])?;
        balanced::add(ctx, &self.ring, &self.model, left, right)
    }

    /// Checks a sum (TypeScript's `verifyBalancedMumfordAdditionWithin`).
    pub fn verify_addition(
        &self,
        ctx: &mut Ctx,
        left: &BalancedDivisor<Number>,
        right: &BalancedDivisor<Number>,
        proof: &balanced::Addition<Number>,
    ) -> Res<()> {
        self.operands(ctx, &[left, right])?;
        balanced::verify_addition(ctx, &self.ring, &self.model, left, right, proof)
    }

    /// The inverse (TypeScript's `inverseBalancedDivisor` on the domain).
    pub fn inverse(&self, ctx: &mut Ctx, input: &BalancedDivisor<Number>) -> Res<balanced::Inverse<Number>> {
        self.operands(ctx, &[input])?;
        balanced::inverse(ctx, &self.ring, &self.model, input)
    }

    /// The signed multiple (TypeScript's `multiplyBalancedMumfordWithin`).
    pub fn multiply(
        &self,
        ctx: &mut Ctx,
        input: &BalancedDivisor<Number>,
        coefficient: &BigInt,
    ) -> Res<balanced::Multiple<Number>> {
        self.operands(ctx, &[input])?;
        balanced::multiply(ctx, &self.ring, &self.model, input, coefficient)
    }

    /// Checks a multiple (TypeScript's `verifyBalancedMumfordMultipleWithin`).
    pub fn verify_multiple(
        &self,
        ctx: &mut Ctx,
        input: &BalancedDivisor<Number>,
        coefficient: &BigInt,
        proof: &balanced::Multiple<Number>,
    ) -> Res<()> {
        self.verify(ctx)?;
        demand(
            proof.coefficient == *coefficient,
            Code::VerificationFailed,
            "balanced explicit coefficient",
        )?;
        self.operands(ctx, &[input])?;
        balanced::verify_multiple(ctx, &self.ring, &self.model, input, coefficient, proof)
    }

    /// The zero class.
    pub fn neutral(&self, ctx: &mut Ctx) -> Res<BalancedDivisor<Number>> {
        balanced::neutral(ctx, &self.ring, &self.model)
    }
}
