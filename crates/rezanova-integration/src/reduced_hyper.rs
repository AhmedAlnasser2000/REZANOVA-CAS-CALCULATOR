// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (PORT4 G7): class orders of divisors on reduced hyperelliptic curves through Cantor's and the balanced
//! arithmetic (ports of `core/reduced-cantor-order.ts`, `core/reduced-balanced-model.ts` and
//! `core/reduced-balanced-order.ts`).
//!
//! A proper reduced curve whose original basis is y² + b·y + c gives y′ = y + b/2 with y′² = h = b²/4 − c, a
//! polynomial: of odd degree 2g + 1 (one ramified place at infinity, Cantor's model) or of even degree 2g + 2, monic
//! (two rational places at infinity, the balanced model). Each place of a degree-zero divisor is carried to the
//! model's group: a split or ramified finite place of degree d over the prime p to the pair (p, v), v the
//! y′-residue read back as a polynomial (then reduced to degree at most g); an inert place to the class of p itself
//! (the zero class, with p as its function); the places at infinity to the zero class (Cantor) or to the balanced
//! weights of ∞⁺ and ∞⁻. The divisor's class is the sum of the multiples, its order is [`crate::fq_order`]'s, and
//! every step's function is kept, so (order · divisor) = div(Π f^e) is a checked principal witness.
//!
//! The verifiers rebuild the model, check each place, each transport, multiple and sum, and the order's evidence,
//! without any search.

#[cfg(test)]
pub(crate) mod tests;

use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::balanced::{self, BalancedDivisor, Normalization};
use crate::cantor::{self, CantorPair, FactorKind, FunctionFactor};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, Ring};
use crate::fq::FqE;
use crate::fq_hyper::{FiniteBalancedDomain, FiniteCantorDomain};
use crate::fq_lattice::FqFraction;
use crate::fq_order::{
    BalancedOrder, CantorOrder, balanced_order, cantor_order, verify_balanced_order, verify_cantor_order,
};
use crate::integer::{iadd, imul};
use crate::poly::Poly;
use crate::reduced_class::FactoredValue;
use crate::reduced_curve::{CurveAlgebra, CurveValue};
use crate::reduced_divisor::{Divisor, verify_divisor};
use crate::reduced_model::{CurveModel, verify_model};
use crate::reduced_place::{Place, evaluate_integral, verify_place};

/// y′ = y + b/2 with y′² = h, from the original basis y² + b·y + c (TypeScript's `equation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// b.
    pub b: FqFraction,
    /// c.
    pub c: FqFraction,
    /// h = b²/4 − c, a polynomial.
    pub polynomial: Poly<FqE>,
    /// y′ as a value of the curve's algebra.
    pub y: CurveValue,
}

/// Which of TypeScript's presentations: Cantor's (odd degree), the balanced one (even degree, monic) or the Pell
/// order's (the balanced one's checks in its own words, odd characteristic first).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Odd,
    Even,
    Pell,
}

pub(crate) fn presentation(ctx: &mut Ctx, model: &CurveModel, shape: Shape) -> Res<Presentation> {
    verify_model(ctx, model)?;
    let a = &model.view.algebra;
    let f = &a.scalar;
    let cs = a.relation.coefficients();
    let basis = match shape {
        Shape::Odd => "reduced quadratic original basis",
        Shape::Even => "reduced balanced quadratic original basis",
        Shape::Pell => "finite quadratic odd-characteristic Pell presentation",
    };
    let characteristic = shape != Shape::Pell || a.characteristic() > 2;
    demand(
        a.dimension == 2 && cs.len() == 3 && cs[2] == f.one() && characteristic,
        Code::DomainMismatch,
        basis,
    )?;
    let (b, c) = (cs[1].clone(), cs[0].clone());
    let four = f.of_integer(ctx, &BigInt::from(4))?;
    let bb = f.mul(ctx, &b, &b)?;
    let quarter = f.exact_divide(ctx, &bb, &four)?;
    let square = f.sub(ctx, &quarter, &c)?;
    let degree = square.numerator().degree();
    let constant = square.denominator().degree() == 0;
    match shape {
        Shape::Odd => demand(
            constant && degree >= 1 && degree % 2 == 1 && model.view.genus == ((degree - 1) / 2) as u64,
            Code::VerificationFailed,
            "complete reduced odd-degree model/genus",
        )?,
        Shape::Even | Shape::Pell => demand(
            constant
                && degree >= 2
                && degree % 2 == 0
                && model.view.genus == (degree / 2 - 1) as u64
                && f.ring.leading(square.numerator())? == f.ring.base.one(),
            Code::VerificationFailed,
            if shape == Shape::Even {
                "complete monic reduced split-even genus"
            } else {
                "split finite Pell model and complete genus"
            },
        )?,
    }
    let two = f.of_integer(ctx, &BigInt::from(2))?;
    let half = f.exact_divide(ctx, &b, &two)?;
    let shift = a.from_scalar(ctx, half)?;
    let y = a.add(ctx, &a.unit(1), &shift)?;
    let yy = a.mul(ctx, &y, &y)?;
    let expected = a.from_scalar(ctx, square.clone())?;
    let root = match shape {
        Shape::Odd => "reduced native root correspondence",
        Shape::Even | Shape::Pell => "reduced balanced native root",
    };
    demand(yy == expected, Code::VerificationFailed, root)?;
    ctx.allocate(4)?;
    Ok(Presentation {
        b,
        c,
        polynomial: square.numerator().clone(),
        y,
    })
}

/// The polynomial v(x) of a residue in a degree-one residue field over F_q[ρ]/(p) (TypeScript's `residuePolynomial`).
pub(crate) fn residue_polynomial(
    ctx: &mut Ctx,
    model: &CurveModel,
    place: &Place,
    value: &FqE,
    wording: [&'static str; 3],
) -> Res<Poly<FqE>> {
    let constants = &model.view.algebra.constants;
    let (base, field) = (&place.algebra.base, &place.residue);
    let modulus_degree = field.modulus().map_or(-1, Poly::degree);
    demand(
        base.parent() == Some(constants) && field.parent() == Some(base) && modulus_degree == 1,
        Code::VerificationFailed,
        wording[0],
    )?;
    field.check(value)?;
    let over_base = field.to_parent_poly(ctx, value)?;
    demand(
        over_base.coefficients().len() <= 1,
        Code::VerificationFailed,
        wording[1],
    )?;
    let coefficient = over_base.coefficient(0).cloned().unwrap_or_else(|| base.zero());
    let embedded = field.embed(ctx, &coefficient)?;
    demand(embedded == *value, Code::VerificationFailed, wording[2])?;
    let over_constants = base.to_parent_poly(ctx, &coefficient)?;
    model
        .view
        .algebra
        .scalar
        .ring
        .make(ctx, over_constants.coefficients().to_vec())
}

const CANTOR_RESIDUE: [&str; 3] = [
    "reduced residue degree-one field chain",
    "reduced residue coefficient coverage",
    "reduced residue inverse reconstruction",
];
const BALANCED_RESIDUE: [&str; 3] = [
    "reduced balanced residue degree-one chain",
    "reduced balanced residue coverage",
    "reduced balanced residue inverse reconstruction",
];

/// p(x) as a value of the curve's algebra.
pub(crate) fn native_poly(ctx: &mut Ctx, a: &CurveAlgebra, p: &Poly<FqE>) -> Res<CurveValue> {
    let one = a.scalar.ring.one();
    let v = a.scalar.make(ctx, p, &one)?;
    a.from_scalar(ctx, v)
}

/// Appends f^e unless e = 0 or f = 1; f must be nonzero (TypeScript's `append`).
pub(crate) fn append(
    ctx: &mut Ctx,
    a: &CurveAlgebra,
    factors: &mut Vec<FactoredValue>,
    value: CurveValue,
    exponent: BigInt,
    nonzero: &'static str,
) -> Res<()> {
    demand(!a.is_zero(&value), Code::VerificationFailed, nonzero)?;
    let one = a.from_integer(ctx, 1)?;
    if !exponent.is_zero() && value != one {
        ctx.allocate(3)?;
        factors.push(FactoredValue { value, exponent });
    }
    Ok(())
}

/// Appends Cantor's formal factors p and y′ − p, each exponent scaled (TypeScript's `appendFunctions`).
pub(crate) fn append_functions(
    ctx: &mut Ctx,
    a: &CurveAlgebra,
    y: &CurveValue,
    factors: &mut Vec<FactoredValue>,
    functions: &[FunctionFactor<FqE>],
    scale: &BigInt,
    nonzero: &'static str,
) -> Res<()> {
    for f in functions {
        let p = native_poly(ctx, a, &f.polynomial)?;
        let value = match f.kind {
            FactorKind::Polynomial => p,
            FactorKind::YMinusPolynomial => a.sub(ctx, y, &p)?,
        };
        let exponent = imul(ctx, &f.exponent, scale)?;
        append(ctx, a, factors, value, exponent, nonzero)?;
    }
    Ok(())
}

/// The witness of order · divisor: every step's function to its exponent times the order, then the order
/// multiple's own functions.
fn witness(
    ctx: &mut Ctx,
    a: &CurveAlgebra,
    y: &CurveValue,
    functions: &[FactoredValue],
    order: &BigInt,
    multiple: &[FunctionFactor<FqE>],
    nonzero: &'static str,
) -> Res<Vec<FactoredValue>> {
    ctx.allocate(3 * functions.len() as u64)?;
    let mut out = Vec::with_capacity(functions.len() + multiple.len());
    for f in functions {
        out.push(FactoredValue {
            value: f.value.clone(),
            exponent: imul(ctx, &f.exponent, order)?,
        });
    }
    append_functions(ctx, a, y, &mut out, multiple, &BigInt::from(1), nonzero)?;
    Ok(out)
}

// ---- Cantor's ramified model. ----

/// The presentation and its registered Cantor domain (TypeScript's `ReducedCantorModel`).
#[derive(Clone, Debug)]
pub struct CantorModel {
    /// y′² = h.
    pub presentation: Presentation,
    /// The domain of h.
    pub domain: FiniteCantorDomain,
}

fn cantor_model(ctx: &mut Ctx, model: &CurveModel) -> Res<CantorModel> {
    let presentation = presentation(ctx, model, Shape::Odd)?;
    let ring = model.view.algebra.scalar.ring.clone();
    let domain = FiniteCantorDomain::construct(ctx, ring, presentation.polynomial.clone())?;
    Ok(CantorModel { presentation, domain })
}

fn verify_cantor_model(ctx: &mut Ctx, model: &CurveModel, proof: &CantorModel) -> Res<()> {
    let p = presentation(ctx, model, Shape::Odd)?;
    proof.domain.verify(ctx)?;
    demand(
        p == proof.presentation && *proof.domain.polynomial() == p.polynomial,
        Code::VerificationFailed,
        "exact reduced Cantor presentation binding",
    )
}

/// How a place reaches Cantor's group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CantorKind {
    /// The ramified place at infinity: the zero class.
    Infinity,
    /// An inert place (residue degree two): the zero class, its function the prime.
    Inert,
    /// A split or ramified finite place: (p, v), reduced.
    Split,
}

/// One place carried to Cantor's group (TypeScript's `ReducedCantorTransport`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorTransport {
    /// The place.
    pub place: Rc<Place>,
    /// How it is carried.
    pub kind: CantorKind,
    /// y′ at a split place.
    pub y_residue: Option<FqE>,
    /// (p, v), or the zero class.
    pub initial: CantorPair<FqE>,
    /// The reductions to degree at most g.
    pub reductions: Vec<cantor::Reduction<FqE>>,
    /// The reduced pair.
    pub pair: CantorPair<FqE>,
}

fn cantor_transport(ctx: &mut Ctx, model: &CurveModel, m: &CantorModel, place: &Rc<Place>) -> Res<CantorTransport> {
    let curve = &model.view;
    verify_place(ctx, curve, place)?;
    let unit = m.domain.neutral();
    let proof = if place.infinity || place.residue_degree == 2 {
        CantorTransport {
            place: place.clone(),
            kind: if place.infinity {
                CantorKind::Infinity
            } else {
                CantorKind::Inert
            },
            y_residue: None,
            initial: unit.clone(),
            reductions: Vec::new(),
            pair: unit,
        }
    } else {
        let y = evaluate_integral(ctx, curve, place, &m.presentation.y)?;
        let v = residue_polynomial(ctx, model, place, &y, CANTOR_RESIDUE)?;
        let initial = m.domain.pair(ctx, place.prime.clone(), v)?;
        let (r, h, genus) = (m.domain.ring(), m.domain.polynomial(), m.domain.genus());
        let mut reductions = Vec::new();
        let mut pair = initial.clone();
        ctx.allocate(14)?;
        while pair.u.degree() > genus as isize {
            let step = cantor::reduce(ctx, r, h, genus, &pair)?;
            pair = step.result.clone();
            ctx.allocate(1)?;
            reductions.push(step);
        }
        CantorTransport {
            place: place.clone(),
            kind: CantorKind::Split,
            y_residue: Some(y),
            initial,
            reductions,
            pair,
        }
    };
    ctx.allocate(6)?;
    verify_cantor_transport(ctx, model, m, place, &proof)?;
    Ok(proof)
}

fn verify_cantor_transport(
    ctx: &mut Ctx,
    model: &CurveModel,
    m: &CantorModel,
    place: &Place,
    proof: &CantorTransport,
) -> Res<()> {
    let curve = &model.view;
    verify_place(ctx, curve, place)?;
    demand(
        *proof.place == *place,
        Code::VerificationFailed,
        "reduced Cantor exact owned place",
    )?;
    let unit = m.domain.neutral();
    let x = curve.infinity.field.ring.x(ctx)?;
    if place.infinity {
        return demand(
            proof.kind == CantorKind::Infinity
                && proof.y_residue.is_none()
                && proof.reductions.is_empty()
                && place.ramification == 2
                && place.residue_degree == 1
                && place.degree == 1
                && place.prime == x
                && proof.initial == unit
                && proof.pair == unit,
            Code::VerificationFailed,
            "complete reduced unique infinity",
        );
    }
    if place.residue_degree == 2 {
        return demand(
            proof.kind == CantorKind::Inert
                && place.ramification == 1
                && place.degree == 2 * place.prime.degree() as u64
                && proof.y_residue.is_none()
                && proof.reductions.is_empty()
                && proof.initial == unit
                && proof.pair == unit,
            Code::VerificationFailed,
            "complete reduced inert place",
        );
    }
    let y = evaluate_integral(ctx, curve, place, &m.presentation.y)?;
    demand(
        place.residue_degree == 1
            && (place.ramification == 1 || place.ramification == 2)
            && proof.kind == CantorKind::Split
            && proof.y_residue.as_ref() == Some(&y),
        Code::VerificationFailed,
        "reduced complete split/ramified residue",
    )?;
    m.domain.verify_pair(ctx, &proof.initial)?;
    let v = residue_polynomial(ctx, model, place, &y, CANTOR_RESIDUE)?;
    demand(
        proof.initial.u == place.prime && proof.initial.v == v,
        Code::VerificationFailed,
        "reduced closed-place ideal equality",
    )?;
    let (r, h, genus) = (m.domain.ring(), m.domain.polynomial(), m.domain.genus());
    let mut previous = &proof.initial;
    ctx.allocate(14)?;
    for step in &proof.reductions {
        cantor::verify_reduction(ctx, r, h, genus, previous, step)?;
        previous = &step.result;
    }
    demand(
        previous.u.degree() <= genus as isize && *previous == proof.pair,
        Code::VerificationFailed,
        "reduced closed-place full reduction",
    )
}

const CANTOR_NONZERO: &str = "nonzero reduced Cantor function";

fn append_cantor_transport(
    ctx: &mut Ctx,
    m: &CantorModel,
    a: &CurveAlgebra,
    factors: &mut Vec<FactoredValue>,
    proof: &CantorTransport,
    coefficient: &BigInt,
) -> Res<()> {
    if proof.kind == CantorKind::Inert {
        let p = native_poly(ctx, a, &proof.place.prime)?;
        append(ctx, a, factors, p, coefficient.clone(), CANTOR_NONZERO)?;
    }
    for step in &proof.reductions {
        let v = native_poly(ctx, a, &step.input.v)?;
        let line = a.sub(ctx, &m.presentation.y, &v)?;
        append(ctx, a, factors, line, coefficient.clone(), CANTOR_NONZERO)?;
        let u = native_poly(ctx, a, &step.result.u)?;
        append(ctx, a, factors, u, -coefficient.clone(), CANTOR_NONZERO)?;
    }
    Ok(())
}

/// One divisor entry in Cantor's group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorTerm {
    /// The place's transport.
    pub transport: CantorTransport,
    /// coefficient · its pair.
    pub multiple: cantor::Multiple<FqE>,
}

/// A degree-zero divisor's class order through Cantor's arithmetic (TypeScript's `ReducedCantorOrder`).
#[derive(Clone, Debug)]
pub struct ReducedCantorOrder {
    /// The model.
    pub model: CantorModel,
    /// The divisor.
    pub divisor: Divisor,
    /// Each entry's transport and multiple.
    pub terms: Vec<CantorTerm>,
    /// The running sums.
    pub additions: Vec<cantor::Addition<FqE>>,
    /// The divisor's class.
    pub pair: CantorPair<FqE>,
    /// Every step's function: divisor = class + div(Π f^e).
    pub functions: Vec<FactoredValue>,
    /// The class's order.
    pub order_evidence: CantorOrder,
    /// The order.
    pub order: BigInt,
    /// order · divisor = div(Π f^e).
    pub witness: Vec<FactoredValue>,
}

/// The class order of a degree-zero divisor on an odd-degree model (TypeScript's `decideReducedCantorOrderWithin`).
pub fn reduced_cantor_order(ctx: &mut Ctx, model: &CurveModel, divisor: &Divisor) -> Res<ReducedCantorOrder> {
    let curve = &model.view;
    verify_divisor(ctx, curve, divisor)?;
    demand(
        divisor.degree.is_zero(),
        Code::InvalidInput,
        "reduced degree-zero Cantor order request",
    )?;
    let m = cantor_model(ctx, model)?;
    let a = &curve.algebra;
    let y = m.presentation.y.clone();
    let (mut terms, mut additions, mut functions) = (Vec::new(), Vec::new(), Vec::new());
    let mut pair = m.domain.neutral();
    for entry in &divisor.entries {
        let transport = cantor_transport(ctx, model, &m, &entry.place)?;
        append_cantor_transport(ctx, &m, a, &mut functions, &transport, &entry.coefficient)?;
        let multiple = m.domain.multiply(ctx, &transport.pair, &entry.coefficient)?;
        let fs = cantor::multiple_functions(ctx, &multiple)?;
        append_functions(ctx, a, &y, &mut functions, &fs, &BigInt::from(1), CANTOR_NONZERO)?;
        let addition = m.domain.add(ctx, &pair, &multiple.result)?;
        let fs = cantor::addition_functions(ctx, &addition)?;
        append_functions(ctx, a, &y, &mut functions, &fs, &BigInt::from(1), CANTOR_NONZERO)?;
        pair = addition.result.clone();
        ctx.allocate(4)?;
        terms.push(CantorTerm { transport, multiple });
        additions.push(addition);
    }
    let order_evidence = cantor_order(ctx, &m.domain, &pair)?;
    let order = order_evidence.order.clone();
    let witness = witness(
        ctx,
        a,
        &y,
        &functions,
        &order,
        &order_evidence.functions,
        CANTOR_NONZERO,
    )?;
    ctx.allocate(10)?;
    let proof = ReducedCantorOrder {
        model: m,
        divisor: divisor.clone(),
        terms,
        additions,
        pair,
        functions,
        order_evidence,
        order,
        witness,
    };
    verify_reduced_cantor_order(ctx, model, divisor, &proof)?;
    Ok(proof)
}

/// Checks a Cantor class order without searches (TypeScript's `verifyReducedCantorOrderWithin`).
pub fn verify_reduced_cantor_order(
    ctx: &mut Ctx,
    model: &CurveModel,
    divisor: &Divisor,
    proof: &ReducedCantorOrder,
) -> Res<()> {
    let curve = &model.view;
    verify_cantor_model(ctx, model, &proof.model)?;
    verify_divisor(ctx, curve, divisor)?;
    let n = divisor.entries.len();
    demand(
        proof.divisor == *divisor && divisor.degree.is_zero() && proof.terms.len() == n && proof.additions.len() == n,
        Code::VerificationFailed,
        "complete native reduced Cantor order request",
    )?;
    let (m, a) = (&proof.model, &curve.algebra);
    let y = &m.presentation.y;
    let mut pair = m.domain.neutral();
    let mut factors = Vec::new();
    for ((entry, term), addition) in divisor.entries.iter().zip(&proof.terms).zip(&proof.additions) {
        verify_cantor_transport(ctx, model, m, &entry.place, &term.transport)?;
        append_cantor_transport(ctx, m, a, &mut factors, &term.transport, &entry.coefficient)?;
        m.domain
            .verify_multiple(ctx, &term.transport.pair, &entry.coefficient, &term.multiple)?;
        let fs = cantor::multiple_functions(ctx, &term.multiple)?;
        append_functions(ctx, a, y, &mut factors, &fs, &BigInt::from(1), CANTOR_NONZERO)?;
        m.domain.verify_addition(ctx, &pair, &term.multiple.result, addition)?;
        let fs = cantor::addition_functions(ctx, addition)?;
        append_functions(ctx, a, y, &mut factors, &fs, &BigInt::from(1), CANTOR_NONZERO)?;
        pair = addition.result.clone();
    }
    demand(
        pair == proof.pair && factors == proof.functions,
        Code::VerificationFailed,
        "reduced divisor/class exact function correspondence",
    )?;
    verify_cantor_order(ctx, &m.domain, &pair, &proof.order_evidence)?;
    demand(
        proof.order == proof.order_evidence.order,
        Code::VerificationFailed,
        "reduced complete least class order",
    )?;
    let expected = witness(
        ctx,
        a,
        y,
        &factors,
        &proof.order,
        &proof.order_evidence.functions,
        CANTOR_NONZERO,
    )?;
    demand(
        expected == proof.witness,
        Code::VerificationFailed,
        "native reduced principal-multiple witness",
    )
}

// ---- The balanced split model. ----

/// The presentation, its parts at infinity and its registered balanced domain (TypeScript's
/// `ReducedBalancedModel`).
#[derive(Clone, Debug)]
pub struct BalancedModel {
    /// y′² = h, h monic.
    pub presentation: Presentation,
    /// The domain of h with root 1 naming ∞⁺.
    pub domain: FiniteBalancedDomain,
}

/// The balanced model of a monic even-degree presentation (TypeScript's `constructReducedBalancedModelWithin`).
pub fn balanced_model(ctx: &mut Ctx, model: &CurveModel) -> Res<BalancedModel> {
    let presentation = presentation(ctx, model, Shape::Even)?;
    let ring = model.view.algebra.scalar.ring.clone();
    ctx.allocate(14)?;
    let one = ring.base.one();
    let domain = FiniteBalancedDomain::construct(ctx, ring, presentation.polynomial.clone(), &one)?;
    Ok(BalancedModel { presentation, domain })
}

/// Checks a balanced model (TypeScript's `verifyReducedBalancedModelWithin`).
pub fn verify_balanced_model(ctx: &mut Ctx, model: &CurveModel, proof: &BalancedModel) -> Res<()> {
    let p = presentation(ctx, model, Shape::Even)?;
    proof.domain.verify(ctx)?;
    let plus = &proof.domain.model().plus;
    let r = proof.domain.ring();
    demand(
        p == proof.presentation && proof.domain.model().polynomial == p.polynomial && r.leading(plus)? == r.base.one(),
        Code::VerificationFailed,
        "complete reduced balanced presentation and infinity binding",
    )
}

/// How a place reaches the balanced group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BalancedKind {
    /// ∞⁺, where y′/x^{g+1} is 1.
    InfinityPlus,
    /// ∞⁻, where y′/x^{g+1} is −1.
    InfinityMinus,
    /// An inert place: (1, 0) at weight ⌈g/2⌉ − deg p, its function the prime.
    Inert,
    /// A split or ramified finite place: (p, v) at weight ⌈g/2⌉ − deg p.
    Split,
}

/// One place carried to the balanced group (TypeScript's `ReducedBalancedTransport`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedTransport {
    /// The place.
    pub place: Rc<Place>,
    /// How it is carried.
    pub kind: BalancedKind,
    /// The residue of y′ (finite places) or of y′/x^{g+1} (infinite ones).
    pub y_residue: Option<FqE>,
    /// The normalization of the initial divisor.
    pub normalization: Normalization<FqE>,
    /// Its result.
    pub result: BalancedDivisor<FqE>,
}

fn initial_weight(ctx: &mut Ctx, genus: usize, degree: isize) -> Res<BigInt> {
    let half = BigInt::from(genus.div_ceil(2) as u64);
    iadd(ctx, &half, &-BigInt::from(degree as i64))
}

/// y′/x^{g+1} at an infinite place (TypeScript's `infinityResidue`).
fn infinity_residue(ctx: &mut Ctx, model: &CurveModel, m: &BalancedModel, place: &Place) -> Res<FqE> {
    let a = &model.view.algebra;
    let f = &a.scalar;
    let x = f.from_poly(f.ring.x(ctx)?);
    let mut power = f.one();
    for _ in 0..=m.domain.genus() {
        power = f.mul(ctx, &power, &x)?;
    }
    ctx.allocate(m.presentation.y.len() as u64)?;
    let mut scaled = Vec::with_capacity(m.presentation.y.len());
    for c in &m.presentation.y {
        scaled.push(f.exact_divide(ctx, c, &power)?);
    }
    let scaled = a.make(ctx, scaled)?;
    let back = a.from_scalar(ctx, power)?;
    let product = a.mul(ctx, &scaled, &back)?;
    demand(
        product == m.presentation.y,
        Code::VerificationFailed,
        "reduced balanced infinity inverse reconstruction",
    )?;
    evaluate_integral(ctx, &model.view, place, &scaled)
}

/// The initial divisor (u, v, n) of a place.
type Initial = (BalancedKind, Option<FqE>, Poly<FqE>, Poly<FqE>, BigInt);

fn initial(ctx: &mut Ctx, model: &CurveModel, m: &BalancedModel, place: &Place) -> Res<Initial> {
    let (r, genus) = (m.domain.ring(), m.domain.genus());
    if place.infinity {
        let residue = infinity_residue(ctx, model, m, place)?;
        let field = &place.residue;
        let positive = residue == field.one();
        let minus = field.neg(ctx, &field.one())?;
        demand(
            positive || residue == minus,
            Code::VerificationFailed,
            "reduced balanced infinity split",
        )?;
        let kind = if positive {
            BalancedKind::InfinityPlus
        } else {
            BalancedKind::InfinityMinus
        };
        let half = BigInt::from(genus.div_ceil(2) as u64);
        let n = if positive {
            half
        } else {
            iadd(ctx, &half, &BigInt::from(-1))?
        };
        return Ok((kind, Some(residue), r.one(), r.zero(), n));
    }
    if place.residue_degree == 2 {
        let n = initial_weight(ctx, genus, place.prime.degree())?;
        return Ok((BalancedKind::Inert, None, r.one(), r.zero(), n));
    }
    let y = evaluate_integral(ctx, &model.view, place, &m.presentation.y)?;
    let v = residue_polynomial(ctx, model, place, &y, BALANCED_RESIDUE)?;
    let n = initial_weight(ctx, genus, place.prime.degree())?;
    Ok((BalancedKind::Split, Some(y), place.prime.clone(), v, n))
}

/// A place's balanced class (TypeScript's `transportReducedBalancedPlaceWithin`).
pub fn balanced_transport(
    ctx: &mut Ctx,
    model: &CurveModel,
    m: &BalancedModel,
    place: &Rc<Place>,
) -> Res<BalancedTransport> {
    verify_balanced_model(ctx, model, m)?;
    verify_place(ctx, &model.view, place)?;
    let (kind, y_residue, u, v, n) = initial(ctx, model, m, place)?;
    ctx.allocate(14)?;
    let normalization = m.domain.normalization(ctx, u, v, &n)?;
    ctx.allocate(5)?;
    let proof = BalancedTransport {
        place: place.clone(),
        kind,
        y_residue,
        result: normalization.result.clone(),
        normalization,
    };
    verify_balanced_transport(ctx, model, m, place, &proof)?;
    Ok(proof)
}

/// Checks a place's balanced class (TypeScript's `verifyReducedBalancedTransportWithin`).
pub fn verify_balanced_transport(
    ctx: &mut Ctx,
    model: &CurveModel,
    m: &BalancedModel,
    place: &Place,
    proof: &BalancedTransport,
) -> Res<()> {
    verify_balanced_model(ctx, model, m)?;
    verify_place(ctx, &model.view, place)?;
    demand(
        *proof.place == *place,
        Code::VerificationFailed,
        "reduced balanced owned place",
    )?;
    let x = model.view.infinity.field.ring.x(ctx)?;
    let (kind, y_residue, u, v, n) = initial(ctx, model, m, place)?;
    let (shape, reason) = if place.infinity {
        let shape = place.ramification == 1 && place.residue_degree == 1 && place.degree == 1 && place.prime == x;
        (shape, "complete reduced balanced split infinity")
    } else if place.residue_degree == 2 {
        let shape = place.ramification == 1 && place.degree == 2 * place.prime.degree() as u64;
        (shape, "complete reduced balanced inert ideal dimension")
    } else {
        let shape = place.residue_degree == 1 && (place.ramification == 1 || place.ramification == 2);
        (shape, "complete reduced balanced finite branch")
    };
    demand(
        shape && proof.kind == kind && proof.y_residue == y_residue,
        Code::VerificationFailed,
        reason,
    )?;
    ctx.allocate(14)?;
    demand(
        u == proof.normalization.input.u && v == proof.normalization.input.v,
        Code::VerificationFailed,
        "reduced balanced exact initial coordinates",
    )?;
    m.domain.verify_normalization(ctx, &n, &proof.normalization)?;
    demand(
        proof.result == proof.normalization.result,
        Code::VerificationFailed,
        "complete reduced balanced place class",
    )
}

const BALANCED_NONZERO: &str = "nonzero reduced balanced function";

fn append_balanced_transport(
    ctx: &mut Ctx,
    m: &BalancedModel,
    a: &CurveAlgebra,
    factors: &mut Vec<FactoredValue>,
    proof: &BalancedTransport,
    coefficient: &BigInt,
) -> Res<()> {
    if proof.kind == BalancedKind::Inert {
        let p = native_poly(ctx, a, &proof.place.prime)?;
        append(ctx, a, factors, p, coefficient.clone(), BALANCED_NONZERO)?;
    }
    let fs = balanced::normalization_functions(ctx, &proof.normalization)?;
    append_functions(ctx, a, &m.presentation.y, factors, &fs, coefficient, BALANCED_NONZERO)
}

/// One divisor entry in the balanced group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedTerm {
    /// The place's transport.
    pub transport: BalancedTransport,
    /// coefficient · its class.
    pub multiple: balanced::Multiple<FqE>,
}

/// A degree-zero divisor's class order through the balanced arithmetic (TypeScript's `ReducedBalancedOrder`).
#[derive(Clone, Debug)]
pub struct ReducedBalancedOrder {
    /// The model.
    pub model: BalancedModel,
    /// The divisor.
    pub divisor: Divisor,
    /// Each entry's transport and multiple.
    pub terms: Vec<BalancedTerm>,
    /// The running sums.
    pub additions: Vec<balanced::Addition<FqE>>,
    /// The divisor's class.
    pub result: BalancedDivisor<FqE>,
    /// Every step's function.
    pub functions: Vec<FactoredValue>,
    /// The class's order.
    pub order_evidence: BalancedOrder,
    /// The order.
    pub order: BigInt,
    /// order · divisor = div(Π f^e).
    pub witness: Vec<FactoredValue>,
}

/// The class order of a degree-zero divisor on a split even model (TypeScript's
/// `decideReducedBalancedOrderWithin`).
pub fn reduced_balanced_order(ctx: &mut Ctx, model: &CurveModel, divisor: &Divisor) -> Res<ReducedBalancedOrder> {
    let curve = &model.view;
    verify_divisor(ctx, curve, divisor)?;
    demand(
        divisor.degree.is_zero(),
        Code::InvalidInput,
        "reduced degree-zero balanced request",
    )?;
    let m = balanced_model(ctx, model)?;
    let a = &curve.algebra;
    let y = m.presentation.y.clone();
    let (mut terms, mut additions, mut functions) = (Vec::new(), Vec::new(), Vec::new());
    ctx.allocate(14)?;
    let mut result = m.domain.neutral(ctx)?;
    for entry in &divisor.entries {
        let transport = balanced_transport(ctx, model, &m, &entry.place)?;
        append_balanced_transport(ctx, &m, a, &mut functions, &transport, &entry.coefficient)?;
        let multiple = m.domain.multiply(ctx, &transport.result, &entry.coefficient)?;
        let fs = balanced::multiple_functions(ctx, &multiple)?;
        append_functions(ctx, a, &y, &mut functions, &fs, &BigInt::from(1), BALANCED_NONZERO)?;
        let addition = m.domain.add(ctx, &result, &multiple.result)?;
        let fs = balanced::addition_functions(ctx, &addition)?;
        append_functions(ctx, a, &y, &mut functions, &fs, &BigInt::from(1), BALANCED_NONZERO)?;
        result = addition.result.clone();
        ctx.allocate(4)?;
        terms.push(BalancedTerm { transport, multiple });
        additions.push(addition);
    }
    let order_evidence = balanced_order(ctx, &m.domain, &result)?;
    let order = order_evidence.order.clone();
    let witness = witness(
        ctx,
        a,
        &y,
        &functions,
        &order,
        &order_evidence.functions,
        BALANCED_NONZERO,
    )?;
    ctx.allocate(10)?;
    let proof = ReducedBalancedOrder {
        model: m,
        divisor: divisor.clone(),
        terms,
        additions,
        result,
        functions,
        order_evidence,
        order,
        witness,
    };
    verify_reduced_balanced_order(ctx, model, divisor, &proof)?;
    Ok(proof)
}

/// Checks a balanced class order without searches (TypeScript's `verifyReducedBalancedOrderWithin`).
pub fn verify_reduced_balanced_order(
    ctx: &mut Ctx,
    model: &CurveModel,
    divisor: &Divisor,
    proof: &ReducedBalancedOrder,
) -> Res<()> {
    let curve = &model.view;
    verify_balanced_model(ctx, model, &proof.model)?;
    verify_divisor(ctx, curve, divisor)?;
    let n = divisor.entries.len();
    demand(
        proof.divisor == *divisor && divisor.degree.is_zero() && proof.terms.len() == n && proof.additions.len() == n,
        Code::VerificationFailed,
        "complete reduced balanced order request",
    )?;
    let (m, a) = (&proof.model, &curve.algebra);
    let y = &m.presentation.y;
    ctx.allocate(14)?;
    let mut result = m.domain.neutral(ctx)?;
    let mut factors = Vec::new();
    for ((entry, term), addition) in divisor.entries.iter().zip(&proof.terms).zip(&proof.additions) {
        verify_balanced_transport(ctx, model, m, &entry.place, &term.transport)?;
        append_balanced_transport(ctx, m, a, &mut factors, &term.transport, &entry.coefficient)?;
        m.domain
            .verify_multiple(ctx, &term.transport.result, &entry.coefficient, &term.multiple)?;
        let fs = balanced::multiple_functions(ctx, &term.multiple)?;
        append_functions(ctx, a, y, &mut factors, &fs, &BigInt::from(1), BALANCED_NONZERO)?;
        m.domain
            .verify_addition(ctx, &result, &term.multiple.result, addition)?;
        let fs = balanced::addition_functions(ctx, addition)?;
        append_functions(ctx, a, y, &mut factors, &fs, &BigInt::from(1), BALANCED_NONZERO)?;
        result = addition.result.clone();
    }
    demand(
        result == proof.result && factors == proof.functions,
        Code::VerificationFailed,
        "reduced balanced divisor/class complete function correspondence",
    )?;
    verify_balanced_order(ctx, &m.domain, &result, &proof.order_evidence)?;
    demand(
        proof.order == proof.order_evidence.order,
        Code::VerificationFailed,
        "reduced balanced exact least order",
    )?;
    let expected = witness(
        ctx,
        a,
        y,
        &factors,
        &proof.order,
        &proof.order_evidence.functions,
        BALANCED_NONZERO,
    )?;
    demand(
        expected == proof.witness,
        Code::VerificationFailed,
        "native reduced balanced principal-multiple witness",
    )
}
