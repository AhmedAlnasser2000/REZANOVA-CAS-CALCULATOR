// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L32 (PORT4 G12): whether N·D is principal on a curve over C, by doubling with reduction (owner decision 2,
//! 2026-12-12; Rust only: TypeScript scales D by N and solves one Riemann–Roch space of size ~N·deg D).
//!
//! Hess's reduction along an anchor (Hess, *Computing Riemann–Roch spaces in algebraic function fields and related
//! topics*, J. Symbolic Comput. 33 (2002), the arithmetic of the class group; Combot's JacobianReduce applies it to
//! torsion): A = g·B for a degree-one place B at infinity when one exists, else ⌈g/n⌉·(x)_∞ (the fibre of x at
//! infinity), so deg A ≥ g and A lies at infinity. The class of jD is held as an effective E_j ~ A + jD:
//!
//! - E_j's finite part as the ideal J = Π P^(−e_P) of the finite chart, and its coefficients at the places at infinity;
//! - E_1 = A + D + div f₀ for the first basis element f₀ of L(A + D);
//! - E_a + E_b − A has degree deg A ≥ g, so L(E_a + E_b − A) ≠ 0 (Riemann–Roch); its first basis element f gives
//!   E_{a+b} = E_a + E_b − A + div f: J_{a+b} = J_a·J_b·f⁻¹, and at infinity e_a + e_b − e_A + v_P(f);
//! - N·D is principal iff E_N ~ A iff L(E_N − A) ≠ 0; then E_N − A + div h = 0 for its basis element h.
//!
//! Each step is one Riemann–Roch space of degree deg A, so the test takes ~2·log₂ N spaces of bounded degree instead
//! of one of degree ~N. Only valuations at the places at infinity are computed; nothing is factored over C.
//!
//! The witness (owner decision 5): with E_j = A + jD + div G_j, G_1 = f₀ and G_{a+b} = G_a·G_b·f, so
//! N·D = div(h⁻¹·G_N⁻¹), kept factored as Π gₖ^{eₖ} over the step functions (Miller's straight-line form).

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveScalar, CurveSetting};
use crate::alg_divisor::Divisor;
use crate::alg_hess::solve_hess;
use crate::alg_ideal::{self, CurveIdeal, Orders};
use crate::alg_lattice;
use crate::alg_place::{Place, decompose_places};
use crate::alg_valuation::valuation;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq_poly::exponent_bits;
use crate::integer::{iadd, imul, ineg};
use crate::tower::Element;

/// The anchor A = Σ c_P·P over the places at infinity.
#[derive(Clone, Debug)]
pub struct Anchor {
    /// The places at infinity, in their decomposition's order.
    pub places: Vec<Rc<Place>>,
    /// A's coefficient at each.
    pub coefficients: Vec<i64>,
}

/// E ~ A + jD: its finite part's ideal Π P^(−e_P) and its coefficients at the places at infinity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Representative {
    /// J = Π P^(−e_P) on the finite chart.
    pub finite: CurveIdeal,
    /// e_P at the anchor's places.
    pub infinity: Vec<i64>,
}

/// One reduction: E = E_left + E_right − A + div f, or the start E_1 = A + D + div f.
#[derive(Clone, Debug)]
pub struct Step {
    /// Whether this sum adds E_1 (else it doubles); the start has neither.
    pub adds_one: bool,
    /// f.
    pub function: Alg<Element>,
    /// v_P(f) at the anchor's places.
    pub valuations: Vec<i64>,
    /// The result.
    pub result: Representative,
}

/// The decision for N·D (module docs).
#[derive(Clone, Debug)]
pub struct MultipleClass {
    /// N.
    pub multiple: BigInt,
    /// The anchor.
    pub anchor: Anchor,
    /// E_1, then the binary chain from N's leading bit down: a doubling, then an addition of E_1 for each set bit.
    pub steps: Vec<Step>,
    /// h with E_N − A + div h = 0, when N·D is principal.
    pub trivialization: Option<Alg<Element>>,
    /// Π gₖ^{eₖ} with divisor N·D, when principal: h⁻¹ and the step functions.
    pub witness: Option<Vec<(Alg<Element>, BigInt)>>,
}

impl MultipleClass {
    /// Whether N·D is principal.
    pub fn principal(&self) -> bool {
        self.trivialization.is_some()
    }
}

fn orders(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

/// The anchor (module docs).
pub fn anchor(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, genus: u64) -> Res<Anchor> {
    let u = s.chart.ring.x(ctx)?;
    let places = decompose_places(ctx, s, orders(curve), &u, true)?.places;
    let g = i64::try_from(genus).map_err(|_| crate::execution::Error {
        code: Code::InvalidInput,
        reason: "genus size".into(),
    })?;
    let coefficients = if let Some(i) = places.iter().position(|p| p.degree == 1) {
        (0..places.len()).map(|j| if j == i { g } else { 0 }).collect()
    } else {
        let n = curve.coordinates.degree as i64;
        let multiple = (g + n - 1) / n;
        places.iter().map(|p| multiple * p.ramification as i64).collect()
    };
    Ok(Anchor { places, coefficients })
}

fn checked(v: Option<i64>) -> Res<i64> {
    v.ok_or_else(|| crate::execution::Error {
        code: Code::InvalidInput,
        reason: "divisor coefficient size".into(),
    })
}

/// Π P^(−c_P) on the infinity chart.
fn infinity_ideal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    anchor: &Anchor,
    c: &[i64],
) -> Res<CurveIdeal> {
    let o = orders(curve);
    let mut ideal = alg_ideal::unit_ideal(ctx, s, o, true)?;
    for (place, &v) in anchor.places.iter().zip(c) {
        if v == 0 {
            continue;
        }
        let power = alg_ideal::power_ideal(ctx, s, o, &place.ideal, checked(v.checked_neg())?)?;
        ideal = alg_ideal::multiply_ideals(ctx, s, o, &ideal, &power.result)?.result;
    }
    Ok(ideal)
}

/// The first basis element of the space with finite ideal `finite` and infinity coefficients `c` (Hess's reduction).
fn first_function(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    anchor: &Anchor,
    finite: &CurveIdeal,
    c: &[i64],
) -> Res<Option<Alg<Element>>> {
    let o = orders(curve);
    let n = curve.coordinates.degree;
    let infinity = infinity_ideal(ctx, s, curve, anchor, c)?;
    let rows = alg_ideal::power_basis(ctx, s, o, finite)?;
    let fl = alg_lattice::lattice(ctx, &s.rules, &s.scalar, &rows, n)?;
    let rows = alg_ideal::power_basis(ctx, s, o, &infinity)?;
    let il = alg_lattice::lattice(ctx, &s.rules, &s.chart, &rows, n)?;
    let hess = solve_hess(ctx, &s.rules, &s.scalar, &fl, &s.chart, &il)?;
    match hess.basis.first() {
        None => Ok(None),
        Some(v) => Ok(Some(s.native(ctx, &curve.coordinates, v)?)),
    }
}

fn valuations(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    anchor: &Anchor,
    f: &Alg<Element>,
) -> Res<Vec<i64>> {
    let mut out = Vec::with_capacity(anchor.places.len());
    for place in &anchor.places {
        out.push(valuation(ctx, s, curve, place, f)?.value);
    }
    Ok(out)
}

/// J·f⁻¹.
fn divide_ideal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    j: &CurveIdeal,
    f: &Alg<Element>,
) -> Res<CurveIdeal> {
    let o = orders(curve);
    let inverse = s.owner.inverse(ctx, f)?;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, &inverse)?;
    let mut rows: Vec<Vec<CurveScalar>> = Vec::with_capacity(j.lattice.basis.len());
    for row in &j.lattice.basis {
        rows.push(alg_ideal::multiply_vectors(
            ctx,
            &s.scalar,
            &curve.finite,
            row,
            &coordinates,
        )?);
    }
    alg_ideal::construct_ideal(ctx, s, o, false, &rows)
}

fn sum(a: &[i64], b: &[i64], minus: &[i64]) -> Res<Vec<i64>> {
    a.iter()
        .zip(b)
        .zip(minus)
        .map(|((x, y), z)| checked(x.checked_add(*y).and_then(|v| v.checked_sub(*z))))
        .collect()
}

/// E_1 = A + D + div f₀.
fn start(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, anchor: &Anchor, d: &Divisor) -> Res<Step> {
    let o = orders(curve);
    let mut finite = alg_ideal::unit_ideal(ctx, s, o, false)?;
    let mut c = anchor.coefficients.clone();
    for e in &d.entries {
        if e.place.infinity {
            let Some(i) = anchor
                .places
                .iter()
                .position(|p| Rc::ptr_eq(p, &e.place) || p.ideal == e.place.ideal)
            else {
                return fail(Code::DomainMismatch, "divisor place at infinity");
            };
            c[i] = checked(c[i].checked_add(e.coefficient))?;
        } else {
            let power = alg_ideal::power_ideal(ctx, s, o, &e.place.ideal, checked(e.coefficient.checked_neg())?)?;
            finite = alg_ideal::multiply_ideals(ctx, s, o, &finite, &power.result)?.result;
        }
    }
    let Some(f) = first_function(ctx, s, curve, anchor, &finite, &c)? else {
        return fail(Code::VerificationFailed, "Riemann-Roch class representative existence");
    };
    let v = valuations(ctx, s, curve, anchor, &f)?;
    let result = Representative {
        finite: divide_ideal(ctx, s, curve, &finite, &f)?,
        infinity: sum(&c, &v, &alloc::vec![0; c.len()])?,
    };
    Ok(Step {
        adds_one: false,
        function: f,
        valuations: v,
        result,
    })
}

/// E_left + E_right − A + div f.
fn add(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    anchor: &Anchor,
    left: &Representative,
    right: &Representative,
    adds_one: bool,
) -> Res<Step> {
    let finite = alg_ideal::multiply_ideals(ctx, s, orders(curve), &left.finite, &right.finite)?.result;
    let c = sum(&left.infinity, &right.infinity, &anchor.coefficients)?;
    let Some(f) = first_function(ctx, s, curve, anchor, &finite, &c)? else {
        return fail(Code::VerificationFailed, "Riemann-Roch reduced sum existence");
    };
    let v = valuations(ctx, s, curve, anchor, &f)?;
    let result = Representative {
        finite: divide_ideal(ctx, s, curve, &finite, &f)?,
        infinity: sum(&c, &v, &alloc::vec![0; c.len()])?,
    };
    Ok(Step {
        adds_one,
        function: f,
        valuations: v,
        result,
    })
}

/// The coefficients of E − A at infinity.
fn minus_anchor(e: &Representative, anchor: &Anchor) -> Res<Vec<i64>> {
    sum(&e.infinity, &alloc::vec![0; e.infinity.len()], &anchor.coefficients)
}

/// The exponents of G_N over [f₀, step functions…] along the chain.
fn chain_exponents(ctx: &mut Ctx, steps: &[Step]) -> Res<Vec<BigInt>> {
    let mut exponents: Vec<BigInt> = alloc::vec![BigInt::from(1)];
    for step in &steps[1..] {
        if step.adds_one {
            exponents[0] = iadd(ctx, &exponents[0], &BigInt::from(1))?;
        } else {
            for e in exponents.iter_mut() {
                *e = imul(ctx, e, &BigInt::from(2))?;
            }
        }
        exponents.push(BigInt::from(1));
    }
    Ok(exponents)
}

fn witness(ctx: &mut Ctx, steps: &[Step], h: &Alg<Element>) -> Res<Vec<(Alg<Element>, BigInt)>> {
    let exponents = chain_exponents(ctx, steps)?;
    let mut out = alloc::vec![(h.clone(), BigInt::from(-1))];
    for (step, e) in steps.iter().zip(&exponents) {
        out.push((step.function.clone(), ineg(ctx, e)?));
    }
    Ok(out)
}

/// Whether N·D is principal for a degree-zero D, with the factored witness (module docs).
pub fn multiple_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    genus: u64,
    d: &Divisor,
    multiple: &BigInt,
) -> Res<MultipleClass> {
    demand(
        d.degree == 0 && *multiple > BigInt::ZERO,
        Code::InvalidInput,
        "positive multiple of a degree-zero divisor",
    )?;
    let anchor = anchor(ctx, s, curve, genus)?;
    let mut steps = alloc::vec![start(ctx, s, curve, &anchor, d)?];
    let one = steps[0].result.clone();
    let mut current = one.clone();
    let bits = exponent_bits(ctx, multiple)?;
    for bit in bits.iter().rev().skip(1) {
        let doubled = add(ctx, s, curve, &anchor, &current, &current, false)?;
        current = doubled.result.clone();
        steps.push(doubled);
        if *bit {
            let added = add(ctx, s, curve, &anchor, &current, &one, true)?;
            current = added.result.clone();
            steps.push(added);
        }
    }
    let c = minus_anchor(&current, &anchor)?;
    let trivialization = first_function(ctx, s, curve, &anchor, &current.finite, &c)?;
    let witness = match &trivialization {
        Some(h) => Some(witness(ctx, &steps, h)?),
        None => None,
    };
    Ok(MultipleClass {
        multiple: multiple.clone(),
        anchor,
        steps,
        trivialization,
        witness,
    })
}

/// f ∈ L(E) for E given by its finite ideal and infinity coefficients: f ∈ J and v_P(f) ≥ −c_P.
fn in_space(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    finite: &CurveIdeal,
    c: &[i64],
    f: &Alg<Element>,
    v: &[i64],
) -> Res<bool> {
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, f)?;
    Ok(alg_ideal::contains(ctx, s, false, &finite.lattice, &coordinates)?
        && v.iter().zip(c).all(|(x, y)| x.checked_add(*y).is_some_and(|t| t >= 0)))
}

fn verify_step(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    anchor: &Anchor,
    finite: &CurveIdeal,
    c: &[i64],
    step: &Step,
) -> Res<()> {
    demand(
        !s.owner.is_zero(&step.function),
        Code::VerificationFailed,
        "nonzero step function",
    )?;
    let v = valuations(ctx, s, curve, anchor, &step.function)?;
    let expected = divide_ideal(ctx, s, curve, finite, &step.function)?;
    demand(
        v == step.valuations
            && in_space(ctx, s, curve, finite, c, &step.function, &v)?
            && alg_ideal::equal_ideals(ctx, s, &expected, &step.result.finite)?
            && step.result.infinity == sum(c, &v, &alloc::vec![0; c.len()])?,
        Code::VerificationFailed,
        "reduction step E = S + div f",
    )
}

/// Checks a [`MultipleClass`]: the anchor, each step's identity E = S + div f with f ∈ L(S), the chain's shape for N,
/// and the end: h ∈ L(E_N − A) (principal), or L(E_N − A) = 0 recomputed (not principal); the witness from the chain.
pub fn verify_multiple_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    genus: u64,
    d: &Divisor,
    proof: &MultipleClass,
) -> Res<()> {
    let anchor = anchor(ctx, s, curve, genus)?;
    demand(
        anchor.coefficients == proof.anchor.coefficients && anchor.places.len() == proof.anchor.places.len(),
        Code::VerificationFailed,
        "class anchor",
    )?;
    let bits = exponent_bits(ctx, &proof.multiple)?;
    let mut shape = alloc::vec![false];
    for bit in bits.iter().rev().skip(1) {
        shape.push(false);
        if *bit {
            shape.push(true);
        }
    }
    demand(
        proof.steps.iter().map(|s| s.adds_one).eq(shape.iter().copied()),
        Code::VerificationFailed,
        "binary chain of N",
    )?;
    let Some(first) = proof.steps.first() else {
        return fail(Code::VerificationFailed, "binary chain of N");
    };
    let o = orders(curve);
    let mut finite = alg_ideal::unit_ideal(ctx, s, o, false)?;
    let mut c = anchor.coefficients.clone();
    for e in &d.entries {
        if e.place.infinity {
            let Some(i) = anchor.places.iter().position(|p| p.ideal == e.place.ideal) else {
                return fail(Code::DomainMismatch, "divisor place at infinity");
            };
            c[i] = checked(c[i].checked_add(e.coefficient))?;
        } else {
            let power = alg_ideal::power_ideal(ctx, s, o, &e.place.ideal, checked(e.coefficient.checked_neg())?)?;
            finite = alg_ideal::multiply_ideals(ctx, s, o, &finite, &power.result)?.result;
        }
    }
    verify_step(ctx, s, curve, &anchor, &finite, &c, first)?;
    let one = &first.result;
    let mut current = one.clone();
    for step in &proof.steps[1..] {
        let right = if step.adds_one { one } else { &current };
        let finite = alg_ideal::multiply_ideals(ctx, s, o, &current.finite, &right.finite)?.result;
        let c = sum(&current.infinity, &right.infinity, &anchor.coefficients)?;
        verify_step(ctx, s, curve, &anchor, &finite, &c, step)?;
        current = step.result.clone();
    }
    let c = minus_anchor(&current, &anchor)?;
    match (&proof.trivialization, &proof.witness) {
        (Some(h), Some(w)) => {
            demand(!s.owner.is_zero(h), Code::VerificationFailed, "nonzero trivialization")?;
            let v = valuations(ctx, s, curve, &anchor, h)?;
            demand(
                in_space(ctx, s, curve, &current.finite, &c, h, &v)?,
                Code::VerificationFailed,
                "E_N − A + div h = 0",
            )?;
            let expected = witness(ctx, &proof.steps, h)?;
            demand(
                expected.len() == w.len() && expected.iter().zip(w).all(|(a, b)| a == b),
                Code::VerificationFailed,
                "factored witness of N·D",
            )
        }
        (None, None) => demand(
            first_function(ctx, s, curve, &anchor, &current.finite, &c)?.is_none(),
            Code::VerificationFailed,
            "L(E_N − A) = 0",
        ),
        _ => fail(Code::VerificationFailed, "complete principality conclusion"),
    }
}

#[cfg(test)]
mod tests;
