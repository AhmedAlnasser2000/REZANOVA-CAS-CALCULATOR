// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G7): registered Cantor and balanced domains over finite fields, and the bounded Pell entry over them
//! (ports of `core/positive-cantor.ts`, `core/positive-balanced-cantor.ts` and `core/positive-pell.ts`).
//!
//! A domain is y² = h over F_q of odd characteristic: h of odd degree 2g + 1 for Cantor's ramified model, of even
//! degree 2g + 2 with a supplied root of its leading coefficient for the balanced split model, admitted with its
//! square-free Bézout identity with h′ (TypeScript's `positiveBezout`, GCD one). The field itself carries its
//! construction evidence ([`crate::fq`] admits an extension only on Rabin's evidence). Every operation checks its
//! domain first and its operands' coefficients, then runs the generic arithmetic of [`crate::cantor`] and
//! [`crate::balanced`], as the domains over number fields do ([`crate::hyper_domain`]); TypeScript keeps these owners
//! separate from characteristic zero, and so does Rust, with TypeScript's wording.
//!
//! The bounded Pell entry checks the same coefficients, then a monic h of even degree, and runs [`crate::pell`] with
//! the finite division check.

#[cfg(test)]
pub(crate) mod tests;

use rezanova_bigint::BigInt;

use crate::balanced::{self, BalancedDivisor, BalancedModel, Infinity, Normalization};
use crate::cantor::{self, CantorPair};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::fq::{Fq, FqE};
use crate::fq_poly::{positive_bezout, verify_positive_bezout};
use crate::pell::{self, DivisionCheck};
use crate::poly::{Bezout, Poly, PolyRing};

/// Polynomials over a finite field.
pub type FqRing = PolyRing<Fq>;

/// A registered ramified model y² = h over F_q, deg h = 2g + 1 (TypeScript's `PositiveCantorDomain`).
#[derive(Clone, Debug)]
pub struct FiniteCantorDomain {
    ring: FqRing,
    polynomial: Poly<FqE>,
    square_free: Bezout<FqE>,
    genus: usize,
}

/// A registered split model y² = h over F_q, deg h = 2g + 2 (TypeScript's `PositiveBalancedDomain`).
#[derive(Clone, Debug)]
pub struct FiniteBalancedDomain {
    ring: FqRing,
    model: BalancedModel<FqE>,
    infinity_remainder: Poly<FqE>,
    square_free: Bezout<FqE>,
}

/// Checks a polynomial's coefficients against the ring's field (TypeScript's `ring.assert`).
pub(crate) fn assert_polynomial(r: &FqRing, p: &Poly<FqE>) -> Res<()> {
    for c in p.coefficients() {
        r.base.check(c)?;
    }
    Ok(())
}

/// The odd characteristic, h's coefficients, and h's degree (TypeScript's `source` checks, in its order).
fn source(r: &FqRing, h: &Poly<FqE>, owner: &'static str) -> Res<isize> {
    demand(r.base.characteristic() > 2, Code::DomainMismatch, owner)?;
    assert_polynomial(r, h)?;
    Ok(h.degree())
}

fn cantor_genus(r: &FqRing, h: &Poly<FqE>) -> Res<usize> {
    let degree = source(r, h, "odd-characteristic Cantor coefficient owner")?;
    demand(
        degree >= 1 && degree % 2 == 1,
        Code::InvalidInput,
        "finite ramified Cantor model",
    )?;
    Ok(((degree - 1) / 2) as usize)
}

fn balanced_genus(r: &FqRing, h: &Poly<FqE>) -> Res<usize> {
    let degree = source(r, h, "odd-characteristic balanced owner")?;
    demand(
        degree >= 2 && degree % 2 == 0,
        Code::InvalidInput,
        "finite even-degree balanced model",
    )?;
    Ok((degree / 2 - 1) as usize)
}

/// h's Bézout identity with h′ checked, and whether its GCD is one.
fn square_free_identity(ctx: &mut Ctx, r: &FqRing, h: &Poly<FqE>, proof: &Bezout<FqE>) -> Res<bool> {
    let derivative = r.derivative(ctx, h)?;
    verify_positive_bezout(ctx, r, h, &derivative, proof)?;
    Ok(proof.gcd == r.one())
}

fn square_free_of(ctx: &mut Ctx, r: &FqRing, h: &Poly<FqE>) -> Res<Bezout<FqE>> {
    let derivative = r.derivative(ctx, h)?;
    positive_bezout(ctx, r, h, &derivative)
}

impl FiniteCantorDomain {
    /// The ring.
    pub fn ring(&self) -> &FqRing {
        &self.ring
    }

    /// h.
    pub fn polynomial(&self) -> &Poly<FqE> {
        &self.polynomial
    }

    /// h's Bézout identity with h′.
    pub fn square_free(&self) -> &Bezout<FqE> {
        &self.square_free
    }

    /// The genus.
    pub fn genus(&self) -> usize {
        self.genus
    }

    /// The domain of h (TypeScript's `constructPositiveCantorDomain`).
    pub fn construct(ctx: &mut Ctx, ring: FqRing, h: Poly<FqE>) -> Res<FiniteCantorDomain> {
        cantor_genus(&ring, &h)?;
        let square_free = square_free_of(ctx, &ring, &h)?;
        FiniteCantorDomain::reconstruct(ctx, ring, h, square_free)
    }

    /// The domain of h from its square-free evidence (TypeScript's `reconstructPositiveCantorDomainWithin`).
    pub fn reconstruct(ctx: &mut Ctx, ring: FqRing, h: Poly<FqE>, square_free: Bezout<FqE>) -> Res<FiniteCantorDomain> {
        ctx.allocate(3)?;
        let genus = cantor_genus(&ring, &h)?;
        let unit = square_free_identity(ctx, &ring, &h, &square_free)?;
        demand(unit, Code::InvalidInput, "square-free finite Cantor polynomial")?;
        ctx.allocate(5)?;
        let domain = FiniteCantorDomain {
            ring,
            polynomial: h,
            square_free,
            genus,
        };
        domain.verify(ctx)?;
        Ok(domain)
    }

    /// Checks the domain (TypeScript's `verifyPositiveCantorDomainWithin`).
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        ctx.tick(1)?;
        let genus = cantor_genus(&self.ring, &self.polynomial)?;
        demand(
            self.genus == genus,
            Code::VerificationFailed,
            "complete finite Cantor genus",
        )?;
        let unit = square_free_identity(ctx, &self.ring, &self.polynomial, &self.square_free)?;
        demand(unit, Code::VerificationFailed, "smooth finite Cantor model")
    }

    fn operands(&self, ctx: &mut Ctx, pairs: &[&CantorPair<FqE>]) -> Res<()> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        for p in pairs {
            for q in [&p.u, &p.v, &p.norm_quotient] {
                assert_polynomial(&self.ring, q)?;
            }
        }
        Ok(())
    }

    /// The checked pair (u, v) (TypeScript's `constructPositiveMumfordPairWithin`).
    pub fn pair(&self, ctx: &mut Ctx, u: Poly<FqE>, v: Poly<FqE>) -> Res<CantorPair<FqE>> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        assert_polynomial(&self.ring, &u)?;
        assert_polynomial(&self.ring, &v)?;
        cantor::construct_pair(ctx, &self.ring, &self.polynomial, u, v)
    }

    /// Checks a pair (TypeScript's `verifyPositiveMumfordPairWithin`).
    pub fn verify_pair(&self, ctx: &mut Ctx, pair: &CantorPair<FqE>) -> Res<()> {
        self.operands(ctx, &[pair])?;
        cantor::verify_pair(ctx, &self.ring, &self.polynomial, pair)
    }

    /// The reduced sum (TypeScript's `addPositiveMumfordPairsWithin`).
    pub fn add(&self, ctx: &mut Ctx, left: &CantorPair<FqE>, right: &CantorPair<FqE>) -> Res<cantor::Addition<FqE>> {
        self.operands(ctx, &[left, right])?;
        cantor::add(ctx, &self.ring, &self.polynomial, self.genus, left, right)
    }

    /// Checks a sum (TypeScript's `verifyPositiveMumfordAdditionWithin`).
    pub fn verify_addition(
        &self,
        ctx: &mut Ctx,
        left: &CantorPair<FqE>,
        right: &CantorPair<FqE>,
        proof: &cantor::Addition<FqE>,
    ) -> Res<()> {
        self.operands(ctx, &[left, right])?;
        cantor::verify_addition(ctx, &self.ring, &self.polynomial, self.genus, left, right, proof)
    }

    /// The signed multiple (TypeScript's `multiplyPositiveMumfordPairWithin`).
    pub fn multiply(&self, ctx: &mut Ctx, input: &CantorPair<FqE>, coefficient: &BigInt) -> Res<cantor::Multiple<FqE>> {
        self.operands(ctx, &[input])?;
        cantor::multiply(ctx, &self.ring, &self.polynomial, self.genus, input, coefficient)
    }

    /// Checks a multiple (TypeScript's `verifyPositiveMumfordMultipleWithin`).
    pub fn verify_multiple(
        &self,
        ctx: &mut Ctx,
        input: &CantorPair<FqE>,
        coefficient: &BigInt,
        proof: &cantor::Multiple<FqE>,
    ) -> Res<()> {
        self.operands(ctx, &[input])?;
        cantor::verify_multiple(ctx, &self.ring, &self.polynomial, self.genus, input, coefficient, proof)
    }

    /// The zero class (u, v) = (1, 0).
    pub fn neutral(&self) -> CantorPair<FqE> {
        cantor::neutral(&self.ring, &self.polynomial)
    }
}

impl FiniteBalancedDomain {
    /// The ring.
    pub fn ring(&self) -> &FqRing {
        &self.ring
    }

    /// h, V±, and the genus.
    pub fn model(&self) -> &BalancedModel<FqE> {
        &self.model
    }

    /// h − V⁺².
    pub fn infinity_remainder(&self) -> &Poly<FqE> {
        &self.infinity_remainder
    }

    /// h's Bézout identity with h′.
    pub fn square_free(&self) -> &Bezout<FqE> {
        &self.square_free
    }

    /// The genus.
    pub fn genus(&self) -> usize {
        self.model.genus
    }

    /// The domain of h with the root of its leading coefficient that names ∞⁺ (TypeScript's
    /// `constructPositiveBalancedDomain`: the Bézout identity, then the parts at infinity, then the reconstruction).
    pub fn construct(ctx: &mut Ctx, ring: FqRing, h: Poly<FqE>, root: &FqE) -> Res<FiniteBalancedDomain> {
        balanced_genus(&ring, &h)?;
        ring.base.check(root)?;
        ctx.allocate(14)?;
        let square_free = square_free_of(ctx, &ring, &h)?;
        let infinity = balanced::construct_infinity(ctx, &ring, &h, root)?;
        FiniteBalancedDomain::reconstruct(ctx, ring, h, square_free, infinity)
    }

    /// The domain of h from its evidence (TypeScript's `reconstructPositiveBalancedDomainWithin`).
    pub fn reconstruct(
        ctx: &mut Ctx,
        ring: FqRing,
        h: Poly<FqE>,
        square_free: Bezout<FqE>,
        infinity: Infinity<FqE>,
    ) -> Res<FiniteBalancedDomain> {
        let genus = balanced_genus(&ring, &h)?;
        ctx.allocate(6)?;
        let unit = square_free_identity(ctx, &ring, &h, &square_free)?;
        demand(unit, Code::InvalidInput, "square-free finite balanced model")?;
        ctx.allocate(22)?;
        balanced::verify_infinity(ctx, &ring, &h, genus, &infinity)?;
        let domain = FiniteBalancedDomain {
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
    pub fn infinity(&self) -> Infinity<FqE> {
        Infinity {
            plus: self.model.plus.clone(),
            minus: self.model.minus.clone(),
            infinity_remainder: self.infinity_remainder.clone(),
        }
    }

    /// Checks the domain (TypeScript's `verifyPositiveBalancedDomainWithin`).
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        ctx.tick(1)?;
        let genus = balanced_genus(&self.ring, &self.model.polynomial)?;
        demand(
            self.model.genus == genus,
            Code::VerificationFailed,
            "complete finite balanced genus",
        )?;
        let unit = square_free_identity(ctx, &self.ring, &self.model.polynomial, &self.square_free)?;
        demand(unit, Code::VerificationFailed, "smooth finite balanced model")?;
        ctx.allocate(14)?;
        let infinity = self.infinity();
        balanced::verify_infinity(ctx, &self.ring, &self.model.polynomial, genus, &infinity)
    }

    fn operands(&self, ctx: &mut Ctx, divisors: &[&BalancedDivisor<FqE>]) -> Res<()> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        for d in divisors {
            for q in [&d.pair.u, &d.pair.v, &d.pair.norm_quotient] {
                assert_polynomial(&self.ring, q)?;
            }
        }
        Ok(())
    }

    /// The normalization of (u, v) at weight n (the evidence behind TypeScript's
    /// `constructPositiveBalancedDivisorWithin`, which returns its result).
    pub fn normalization(&self, ctx: &mut Ctx, u: Poly<FqE>, v: Poly<FqE>, n: &BigInt) -> Res<Normalization<FqE>> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        assert_polynomial(&self.ring, &u)?;
        assert_polynomial(&self.ring, &v)?;
        let pair = balanced::construct_pair(ctx, &self.ring, &self.model, u, v)?;
        balanced::normalize(ctx, &self.ring, &self.model, &pair, n)
    }

    /// The canonical divisor of (u, v) with weight n at ∞⁺ (TypeScript's `constructPositiveBalancedDivisorWithin`).
    pub fn divisor(&self, ctx: &mut Ctx, u: Poly<FqE>, v: Poly<FqE>, n: &BigInt) -> Res<BalancedDivisor<FqE>> {
        Ok(self.normalization(ctx, u, v, n)?.result)
    }

    /// Checks a normalization of its own input at weight n.
    pub fn verify_normalization(&self, ctx: &mut Ctx, n: &BigInt, proof: &Normalization<FqE>) -> Res<()> {
        self.verify(ctx)?;
        ctx.allocate(14)?;
        balanced::verify_normalization(ctx, &self.ring, &self.model, &proof.input, n, proof)
    }

    /// Checks a canonical divisor (TypeScript's `verifyPositiveBalancedDivisorWithin`).
    pub fn verify_divisor(&self, ctx: &mut Ctx, divisor: &BalancedDivisor<FqE>) -> Res<()> {
        self.operands(ctx, &[divisor])?;
        balanced::verify_divisor(ctx, &self.ring, &self.model, divisor)
    }

    /// The sum (TypeScript's `addPositiveBalancedDivisorsWithin`).
    pub fn add(
        &self,
        ctx: &mut Ctx,
        left: &BalancedDivisor<FqE>,
        right: &BalancedDivisor<FqE>,
    ) -> Res<balanced::Addition<FqE>> {
        self.operands(ctx, &[left, right])?;
        balanced::add(ctx, &self.ring, &self.model, left, right)
    }

    /// Checks a sum (TypeScript's `verifyPositiveBalancedAdditionWithin`).
    pub fn verify_addition(
        &self,
        ctx: &mut Ctx,
        left: &BalancedDivisor<FqE>,
        right: &BalancedDivisor<FqE>,
        proof: &balanced::Addition<FqE>,
    ) -> Res<()> {
        self.operands(ctx, &[left, right])?;
        balanced::verify_addition(ctx, &self.ring, &self.model, left, right, proof)
    }

    /// The inverse (the generic `inverseBalancedDivisor` on the domain).
    pub fn inverse(&self, ctx: &mut Ctx, input: &BalancedDivisor<FqE>) -> Res<balanced::Inverse<FqE>> {
        self.operands(ctx, &[input])?;
        balanced::inverse(ctx, &self.ring, &self.model, input)
    }

    /// The signed multiple (TypeScript's `multiplyPositiveBalancedDivisorWithin`).
    pub fn multiply(
        &self,
        ctx: &mut Ctx,
        input: &BalancedDivisor<FqE>,
        coefficient: &BigInt,
    ) -> Res<balanced::Multiple<FqE>> {
        self.operands(ctx, &[input])?;
        balanced::multiply(ctx, &self.ring, &self.model, input, coefficient)
    }

    /// Checks a multiple (TypeScript's `verifyPositiveBalancedMultipleWithin`).
    pub fn verify_multiple(
        &self,
        ctx: &mut Ctx,
        input: &BalancedDivisor<FqE>,
        coefficient: &BigInt,
        proof: &balanced::Multiple<FqE>,
    ) -> Res<()> {
        self.operands(ctx, &[input])?;
        balanced::verify_multiple(ctx, &self.ring, &self.model, input, coefficient, proof)
    }

    /// The zero class (1, 0, ⌈g/2⌉) (TypeScript's `neutralBalancedDivisor`).
    pub fn neutral(&self, ctx: &mut Ctx) -> Res<BalancedDivisor<FqE>> {
        balanced::neutral(ctx, &self.ring, &self.model)
    }
}

/// Half the degree of a bounded Pell request: odd characteristic, h monic of even degree 2m > 0, a bound D ≥ 0
/// (TypeScript's `source` in `positive-pell.ts`).
fn pell_half_degree(r: &FqRing, h: &Poly<FqE>, maximum_degree: &BigInt) -> Res<usize> {
    let degree = source(r, h, "owned odd-characteristic finite Pell coefficients")?;
    demand(
        !maximum_degree.is_negative() && degree > 0 && degree % 2 == 0 && h.leading() == Some(&r.base.one()),
        Code::InvalidInput,
        "monic even-degree finite Pell request",
    )?;
    Ok((degree / 2) as usize)
}

/// The least unit p − q√h of degree at most the bound, or a bounded absence (TypeScript's `solvePositivePellWithin`).
pub fn solve_finite_pell(
    ctx: &mut Ctx,
    r: &FqRing,
    h: &Poly<FqE>,
    maximum_degree: &BigInt,
) -> Res<pell::Decision<FqE>> {
    let m = pell_half_degree(r, h, maximum_degree)?;
    ctx.allocate(17)?;
    pell::solve(ctx, r, DivisionCheck::Finite, h, maximum_degree, m)
}

/// Checks a bounded Pell decision without the producer (TypeScript's `verifyPositivePellWithin`).
pub fn verify_finite_pell(
    ctx: &mut Ctx,
    r: &FqRing,
    h: &Poly<FqE>,
    maximum_degree: &BigInt,
    proof: &pell::Decision<FqE>,
) -> Res<()> {
    let m = pell_half_degree(r, h, maximum_degree)?;
    demand(
        proof.maximum_degree == *maximum_degree,
        Code::VerificationFailed,
        "finite Pell exact requested degree bound",
    )?;
    ctx.allocate(17)?;
    pell::verify(ctx, r, DivisionCheck::Finite, h, maximum_degree, proof, m)
}
