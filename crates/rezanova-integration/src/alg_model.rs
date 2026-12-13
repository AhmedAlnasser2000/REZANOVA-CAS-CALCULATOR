// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L10 (PORT4 G8): integral models of a function field over Q(x) (port of `core/algebraic-integral-model.ts`).
//!
//! A function field F = Q(x)(θ) is given by a level one over Q(x) (an earlier gate's primitive presentation), θ's
//! monic relation m(T) = Σ mᵢTⁱ of degree n. Its integral model on a chart moves the relation by the chart's map of the
//! base (the identity on the finite chart; x → 1/u at infinity, coefficients reversed), takes d, the LCM of the moved
//! coefficients' monic denominators (one Bézout step per denominator, TypeScript's chain), and scales the generator:
//! dθ has the monic relation Σ σ(mᵢ)·dⁿ⁻ⁱ·Tⁱ with polynomial coefficients, so dθ is integral over Q\[x\] (resp. Q\[u\]).
//!
//! TypeScript holds a Q(x) value as a numerator and a monic denominator over Q; Rust's base value is PORT3's
//! [`Element`] (coprime integer polynomials). [`qx_parts`] and [`qx_value`] convert, so every record here is
//! TypeScript's. The model's field is admitted by transport ([`crate::algebraic::Transported`], owner decision
//! 2026-12-11): the scaled moved relation is irreducible exactly when the presentation's is, so nothing is factored
//! over Q(x), where TypeScript factors it again.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_factor::check_level;
use crate::algebraic::{Alg, AlgebraicBase, AlgebraicTower, RationalFunctions, Transported};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{igcd, imul, iquot};
use crate::multivariate::Term;
use crate::poly::{Bezout, Poly, PolyRing, exact_divide, extended_gcd};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::tower::Element;
use crate::zmv::ZPoly;

/// The generator's name in a model (TypeScript's `beta`).
pub const MODEL_VARIABLE: &str = "beta";

/// Q\[x\], the ring of TypeScript's numerators and denominators.
pub fn qx_ring() -> Res<PolyRing<RationalField>> {
    PolyRing::new(RationalField, "x")
}

/// A Q(x) value as TypeScript holds it: the numerator and the monic denominator over Q.
pub fn qx_parts(ctx: &mut Ctx, qx: &RationalFunctions, v: &Element) -> Res<(Poly<Rational>, Poly<Rational>)> {
    qx.tower().check(ctx, 1, v)?;
    let r = qx.tower().ring(1);
    let lead = v.den.leading();
    let convert = |ctx: &mut Ctx, p: &ZPoly| -> Res<Poly<Rational>> {
        let mut out = Vec::new();
        for c in r.coefficients(ctx, p)? {
            out.push(Rational::new(ctx, &c.leading(), &lead)?);
        }
        qx_ring()?.make(ctx, out)
    };
    if v.num.is_zero() {
        return Ok((qx_ring()?.zero(), qx_ring()?.one()));
    }
    Ok((convert(ctx, &v.num)?, convert(ctx, &v.den)?))
}

/// The polynomial p over Q as an integer polynomial c·p, with c the LCM of p's coefficient denominators.
fn cleared(ctx: &mut Ctx, p: &Poly<Rational>, lcm: &BigInt) -> Res<ZPoly> {
    let r = crate::zmv::ZRing::new(1);
    let mut terms = Vec::new();
    for (i, c) in p.coefficients().iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let q = iquot(ctx, lcm, c.denominator())?;
        terms.push(Term {
            powers: alloc::vec![i as u64],
            coefficient: imul(ctx, c.numerator(), &q)?,
        });
    }
    r.make(ctx, terms)
}

/// The Q(x) value n/d (d nonzero).
pub fn qx_value(ctx: &mut Ctx, qx: &RationalFunctions, n: &Poly<Rational>, d: &Poly<Rational>) -> Res<Element> {
    demand(!d.is_zero(), Code::DivisionByZero, "rational function denominator")?;
    let mut lcm = BigInt::from(1u64);
    for c in n.coefficients().iter().chain(d.coefficients()) {
        let g = igcd(ctx, &lcm, c.denominator())?;
        let q = iquot(ctx, &lcm, &g)?;
        lcm = imul(ctx, &q, c.denominator())?;
    }
    let (zn, zd) = (cleared(ctx, n, &lcm)?, cleared(ctx, d, &lcm)?);
    qx.tower().make(ctx, 1, zn, zd)
}

/// The polynomial p as a Q(x) value.
pub fn qx_poly(ctx: &mut Ctx, qx: &RationalFunctions, p: &Poly<Rational>) -> Res<Element> {
    qx_value(ctx, qx, p, &qx_ring()?.one())
}

/// TypeScript's `polynomialScalar`: a Q(x) value whose denominator is constant, as its numerator.
pub fn polynomial_scalar(ctx: &mut Ctx, qx: &RationalFunctions, v: &Element) -> Res<Poly<Rational>> {
    let (n, d) = qx_parts(ctx, qx, v)?;
    demand(
        d.degree() == 0,
        Code::VerificationFailed,
        "order requires polynomial coordinates",
    )?;
    Ok(n)
}

/// x → 1/u with exact reversed polynomials (TypeScript's `reciprocalScalar`).
pub fn reciprocal(ctx: &mut Ctx, qx: &RationalFunctions, v: &Element) -> Res<Element> {
    qx.reciprocal(ctx, v)
}

/// One step of the LCM chain: the GCD of the running LCM and the next denominator, both quotients, and the new LCM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DenominatorStep {
    /// The Bézout identity of the running LCM and the denominator.
    pub gcd: Bezout<Rational>,
    /// The running LCM over the GCD.
    pub previous_quotient: Poly<Rational>,
    /// The denominator over the GCD.
    pub denominator_quotient: Poly<Rational>,
    /// previous_quotient · denominator.
    pub next: Poly<Rational>,
}

/// The LCM of monic denominators with every step (TypeScript's `PolynomialDenominatorEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denominators {
    /// The denominators, in order.
    pub denominators: Vec<Poly<Rational>>,
    /// One step per denominator.
    pub steps: Vec<DenominatorStep>,
    /// The LCM (monic).
    pub common: Poly<Rational>,
}

/// The LCM of monic denominators, one Bézout step each (TypeScript's `polynomialDenominators`), checked.
pub fn denominators(ctx: &mut Ctx, denominators: &[Poly<Rational>]) -> Res<Denominators> {
    let r = qx_ring()?;
    ctx.allocate(denominators.len() as u64 * 2 + 3)?;
    let mut common = r.one();
    let mut steps = Vec::with_capacity(denominators.len());
    for d in denominators {
        let gcd = extended_gcd(ctx, &r, &common, d)?;
        let previous_quotient = exact_divide(ctx, &r, &common, &gcd.gcd)?;
        let denominator_quotient = exact_divide(ctx, &r, d, &gcd.gcd)?;
        let next = r.mul(ctx, &previous_quotient, d)?;
        common = next.clone();
        steps.push(DenominatorStep {
            gcd,
            previous_quotient,
            denominator_quotient,
            next,
        });
    }
    let proof = Denominators {
        denominators: denominators.to_vec(),
        steps,
        common,
    };
    verify_denominators(ctx, denominators, &proof)?;
    Ok(proof)
}

/// Checks an LCM chain (TypeScript's `verifyPolynomialDenominators`).
pub fn verify_denominators(ctx: &mut Ctx, denominators: &[Poly<Rational>], proof: &Denominators) -> Res<()> {
    let r = qx_ring()?;
    demand(
        proof.denominators.len() == denominators.len() && proof.steps.len() == denominators.len(),
        Code::VerificationFailed,
        "denominator coverage",
    )?;
    let mut common = r.one();
    for ((d, s), recorded) in denominators.iter().zip(&proof.steps).zip(&proof.denominators) {
        demand(
            !d.is_zero() && d.leading().is_some_and(|c| *c == Rational::one()) && d == recorded,
            Code::VerificationFailed,
            "monic denominator",
        )?;
        verify_bezout(ctx, &r, &common, d, &s.gcd)?;
        let a = r.mul(ctx, &s.gcd.gcd, &s.previous_quotient)?;
        let b = r.mul(ctx, &s.gcd.gcd, &s.denominator_quotient)?;
        let c = r.mul(ctx, &s.previous_quotient, d)?;
        demand(
            a == common && b == *d && c == s.next,
            Code::VerificationFailed,
            "LCM reconstruction",
        )?;
        common = s.next.clone();
    }
    demand(proof.common == common, Code::VerificationFailed, "common denominator")
}

/// The integral model of a chart (TypeScript's `AlgebraicIntegralModel`).
#[derive(Clone, Debug)]
pub struct IntegralModel {
    /// Whether this is the infinity chart (base Q(u), x = 1/u).
    pub infinity: bool,
    /// The model's field: base\[β\]/(M), M monic with polynomial coefficients, admitted by transport.
    pub field: AlgebraicTower<RationalFunctions>,
    /// The presentation's monic relation moved to the chart, coefficients lowest first (TypeScript's `transformed`).
    pub transformed: Vec<Element>,
    /// The LCM d of the moved coefficients' denominators.
    pub denominators: Denominators,
}

impl IntegralModel {
    /// The model's base, Q(x) or Q(u) (TypeScript's `modelBase`).
    pub fn base(&self) -> &RationalFunctions {
        self.field.base()
    }

    /// The degree n.
    pub fn degree(&self) -> Res<usize> {
        self.field.top().degree()
    }

    /// The model's monic relation M, coefficients lowest first.
    pub fn modulus(&self) -> Res<Vec<Element>> {
        base_coefficients(&self.field.level(1)?.modulus)
    }
}

/// The monic relation of a level one over Q(x), coefficients lowest first.
pub fn level_one_modulus(tower: &AlgebraicTower<RationalFunctions>) -> Res<Vec<Element>> {
    base_coefficients(&tower.level(1)?.modulus)
}

fn base_coefficients(p: &Poly<Alg<Element>>) -> Res<Vec<Element>> {
    p.coefficients()
        .iter()
        .map(|c| match c {
            Alg::Base(v) => Ok(v.clone()),
            Alg::Ext(_) => fail(Code::DomainMismatch, "model coefficient owner"),
        })
        .collect()
}

/// The moved relation's coefficients' monic denominators, and the moved coefficients.
fn moved(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    infinity: bool,
) -> Res<(Vec<Poly<Rational>>, Vec<Element>)> {
    demand(presentation.height() == 1, Code::DomainMismatch, "model of a level one")?;
    let qx = presentation.base();
    let source = base_coefficients(&presentation.level(1)?.modulus)?;
    let mut transformed = Vec::with_capacity(source.len());
    let mut dens = Vec::with_capacity(source.len());
    for c in &source {
        let t = if infinity { reciprocal(ctx, qx, c)? } else { c.clone() };
        dens.push(qx_parts(ctx, qx, &t)?.1);
        transformed.push(t);
    }
    Ok((dens, transformed))
}

/// Σ transformedᵢ·dⁿ⁻ⁱ·Tⁱ, each coefficient checked polynomial.
fn scaled(ctx: &mut Ctx, qx: &RationalFunctions, transformed: &[Element], scale: &Element) -> Res<Vec<Element>> {
    let n = transformed.len();
    let mut out = alloc::vec![qx.zero(); n];
    let mut power = qx.one();
    for i in (0..n).rev() {
        let c = qx.mul(ctx, &transformed[i], &power)?;
        demand(
            qx_parts(ctx, qx, &c)?.1.degree() == 0,
            Code::VerificationFailed,
            "integral model coefficient",
        )?;
        out[i] = c;
        if i > 0 {
            power = qx.mul(ctx, &power, scale)?;
        }
    }
    Ok(out)
}

/// The integral model of a level one over Q(x) on the finite chart or at infinity (TypeScript's
/// `algebraicIntegralModelWithin`), admitted by transport.
pub fn integral_model(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    infinity: bool,
) -> Res<IntegralModel> {
    let (dens, transformed) = moved(ctx, presentation, infinity)?;
    let denominators = denominators(ctx, &dens)?;
    let base = RationalFunctions::new(ctx)?;
    let scale = qx_poly(ctx, &base, &denominators.common)?;
    let coefficients = scaled(ctx, &base, &transformed, &scale)?;
    let mut field = AlgebraicTower::new(base);
    let ring = field.ring(0, MODEL_VARIABLE)?;
    let relation = ring.make(ctx, coefficients.into_iter().map(Alg::Base).collect())?;
    let transported = Transported {
        source: presentation.level(1)?.clone(),
        reciprocal: infinity,
        scale,
    };
    field.extend_transported(ctx, MODEL_VARIABLE, relation, transported, &mut check_level)?;
    Ok(IntegralModel {
        infinity,
        field,
        transformed,
        denominators,
    })
}

/// Checks an integral model against its presentation (TypeScript's `verifyAlgebraicIntegralModelWithin`).
pub fn verify_integral_model(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    infinity: bool,
    model: &IntegralModel,
) -> Res<()> {
    demand(
        model.infinity == infinity,
        Code::VerificationFailed,
        "integral model scope",
    )?;
    model.field.verify_with(ctx, &mut check_level)?;
    let (dens, transformed) = moved(ctx, presentation, infinity)?;
    let n = presentation.top().degree()?;
    demand(
        model.field.height() == 1 && model.degree()? == n && model.transformed == transformed,
        Code::VerificationFailed,
        "reciprocal model correspondence",
    )?;
    verify_denominators(ctx, &dens, &model.denominators)?;
    let base = model.base();
    let scale = qx_poly(ctx, base, &model.denominators.common)?;
    let expected = scaled(ctx, base, &transformed, &scale)?;
    demand(
        model.modulus()? == expected,
        Code::VerificationFailed,
        "integral generator scaling",
    )
}
