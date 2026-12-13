// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The normalized JSON of `tools/integration-port/vectors-port4-g10.mjs`, written: G10's records in the tool's key
//! order (G9's values and records reused). A place is written by its name `{infinity, prime, index}` except inside its
//! decomposition; a divisor by its entries.

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::alg_curve::{Constants, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_divisor::{Divisor, DivisorEntry, PrincipalDivisor};
use crate::alg_geometry::{CanonicalGeometry, CurveGeometry};
use crate::alg_ideal::{IdealInverse, IdealPower, IdealProduct};
use crate::alg_local::{LocalExpansion, LocalParameter, Slot};
use crate::alg_place::{Place, PlaceDecomposition};
use crate::alg_reduction::{GoodReduction, PlaceIntegralModel};
use crate::alg_rr::{ConstantProjection, DivisorLattice, RiemannRoch, RrPrincipality};
use crate::alg_valuation::{PolynomialOrder, Valuation};
use crate::contract::json::Value;
use crate::execution::{Code, Ctx, Error, Res};
use crate::fq::FqE;
use crate::fq_lattice::FqFraction;
use crate::harness::port4_g4::fp_poly;
use crate::harness::port4_g8::{condition_list, obj, solution, tower};
use crate::harness::port4_g9::codec::{
    enc_bezout, enc_cpoly, enc_denominators, enc_factorization, enc_ideal, enc_inverse, enc_lattice, enc_native,
    enc_natives, enc_number, enc_numbers, enc_residue_algebra, enc_scalars, enc_space,
};
use crate::linear::LinearSolution;
use crate::nf_reduce::NumberReduction;
use crate::poly::Poly;

fn text(n: impl ToString) -> Value {
    Value::Str(n.to_string())
}

fn int(n: usize) -> Value {
    Value::Int(n as i64)
}

fn list<T>(c: &mut Ctx, xs: &[T], f: &mut dyn FnMut(&mut Ctx, &T) -> Res<Value>) -> Res<Value> {
    let mut out = Vec::with_capacity(xs.len());
    for x in xs {
        out.push(f(c, x)?);
    }
    Ok(Value::Array(out))
}

fn optional<T>(c: &mut Ctx, x: Option<&T>, f: &mut dyn FnMut(&mut Ctx, &T) -> Res<Value>) -> Res<Value> {
    match x {
        Some(x) => f(c, x),
        None => Ok(Value::Null),
    }
}

/// A linear solution over a top field of a tower over Q, by its unique results.
pub(crate) fn enc_solution(c: &mut Ctx, k: &Constants<'_>, s: &LinearSolution<CurveConstant>) -> Res<Value> {
    solution(c, s, &|c, x| enc_number(c, k, x))
}

fn enc_scalar_inverse(
    c: &mut Ctx,
    k: &Constants<'_>,
    matrix: &[Vec<CurveScalar>],
    inverse: &[Vec<CurveScalar>],
) -> Res<Value> {
    enc_inverse(c, matrix, inverse, &|c, x| {
        crate::harness::port4_g9::codec::enc_scalar(c, k, x)
    })
}

pub(crate) fn enc_product(c: &mut Ctx, k: &Constants<'_>, p: &IdealProduct) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("left", enc_ideal(c, k, &p.left)?),
        ("right", enc_ideal(c, k, &p.right)?),
        ("result", enc_ideal(c, k, &p.result)?),
    ]))
}

fn enc_ideal_inverse(c: &mut Ctx, k: &Constants<'_>, r: &IdealInverse) -> Res<Value> {
    Ok(obj(alloc::vec![
        (
            "preimage",
            obj(alloc::vec![
                ("rows", enc_lattice(c, k, &r.preimage.rows)?),
                ("result", enc_lattice(c, k, &r.preimage.result)?),
            ])
        ),
        ("result", enc_ideal(c, k, &r.result)?),
        ("product", enc_product(c, k, &r.product)?),
    ]))
}

pub(crate) fn enc_power(c: &mut Ctx, k: &Constants<'_>, p: &IdealPower) -> Res<Value> {
    let inverse = optional(c, p.inverse.as_ref(), &mut |c, r| enc_ideal_inverse(c, k, r))?;
    let steps = list(c, &p.steps, &mut |c, s| {
        Ok(obj(alloc::vec![
            (
                "multiply",
                optional(c, s.multiply.as_ref(), &mut |c, x| enc_product(c, k, x))?
            ),
            (
                "square",
                optional(c, s.square.as_ref(), &mut |c, x| enc_product(c, k, x))?
            ),
        ]))
    })?;
    Ok(obj(alloc::vec![
        ("input", enc_ideal(c, k, &p.input)?),
        ("exponent", text(p.exponent)),
        ("unit", enc_ideal(c, k, &p.unit)?),
        ("inverse", inverse),
        ("steps", steps),
        ("result", enc_ideal(c, k, &p.result)?),
    ]))
}

fn enc_cpolys(c: &mut Ctx, k: &Constants<'_>, ps: &[Poly<CurveConstant>]) -> Res<Value> {
    list(c, ps, &mut |c, p| enc_cpoly(c, k, p))
}

pub(crate) fn enc_polynomial_order(c: &mut Ctx, k: &Constants<'_>, o: &PolynomialOrder) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("input", enc_cpoly(c, k, &o.input)?),
        ("prime", enc_cpoly(c, k, &o.prime)?),
        ("quotients", enc_cpolys(c, k, &o.quotients)?),
        ("final", enc_cpoly(c, k, &o.last)?),
        ("coprime", enc_bezout(c, k, &o.coprime)?),
    ]))
}

/// A place by its name.
pub(crate) fn enc_spec(c: &mut Ctx, k: &Constants<'_>, p: &Place) -> Res<Vec<(&'static str, Value)>> {
    Ok(alloc::vec![
        ("infinity", Value::Bool(p.infinity)),
        ("prime", enc_cpoly(c, k, &p.prime)?),
        ("index", int(p.index)),
    ])
}

fn spec_value(c: &mut Ctx, k: &Constants<'_>, p: &Place) -> Res<Value> {
    Ok(obj(enc_spec(c, k, p)?))
}

/// A place in full.
pub(crate) fn enc_place(c: &mut Ctx, k: &Constants<'_>, p: &Place) -> Res<Value> {
    let residue_base = p.algebra.base.field(2)?;
    let mut fields = enc_spec(c, k, p)?;
    fields.push(("algebra", enc_residue_algebra(c, &p.algebra)?));
    fields.push(("residue", tower(c, &p.residue)?));
    fields.push(("kernel", enc_solution(c, &residue_base, &p.kernel)?));
    fields.push(("ideal", enc_ideal(c, k, &p.ideal)?));
    fields.push(("ramification", text(p.ramification)));
    fields.push(("residueDegree", text(p.residue_degree)));
    fields.push(("degree", text(p.degree)));
    Ok(obj(fields))
}

pub(crate) fn enc_decomposition(c: &mut Ctx, k: &Constants<'_>, d: &PlaceDecomposition) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("infinity", Value::Bool(d.infinity)),
        ("input", enc_cpoly(c, k, &d.input)?),
        ("normalization", enc_number(c, k, &d.normalization)?),
        ("prime", enc_cpoly(c, k, &d.prime)?),
        ("algebra", enc_residue_algebra(c, &d.algebra)?),
        ("places", list(c, &d.places, &mut |c, p| enc_place(c, k, p))?),
        ("unit", enc_ideal(c, k, &d.unit)?),
        ("products", list(c, &d.products, &mut |c, p| enc_product(c, k, p))?),
        ("principal", enc_ideal(c, k, &d.principal)?),
    ]))
}

pub(crate) fn enc_valuation(c: &mut Ctx, s: &CurveSetting<'_>, v: &Valuation) -> Res<Value> {
    let k = &s.c;
    Ok(obj(alloc::vec![
        ("place", spec_value(c, k, &v.place)?),
        ("input", enc_native(c, &s.owner, &v.input)?),
        ("coordinates", enc_scalars(c, k, &v.coordinates)?),
        ("denominators", enc_denominators(c, k, &v.denominators)?),
        ("integral", enc_scalars(c, k, &v.integral)?),
        ("norm", enc_scalar_inverse(c, k, &v.norm_matrix, &v.norm_inverse)?),
        ("normOrder", enc_polynomial_order(c, k, &v.norm_order)?),
        ("denominatorOrder", enc_polynomial_order(c, k, &v.denominator_order)?),
        ("unit", enc_ideal(c, k, &v.unit)?),
        ("powers", list(c, &v.powers, &mut |c, p| enc_product(c, k, p))?),
        ("integralOrder", text(v.integral_order)),
        ("value", text(v.value)),
    ]))
}

pub(crate) fn enc_entries(c: &mut Ctx, k: &Constants<'_>, es: &[DivisorEntry]) -> Res<Value> {
    list(c, es, &mut |c, e| {
        Ok(obj(alloc::vec![
            ("place", spec_value(c, k, &e.place)?),
            ("coefficient", text(e.coefficient)),
        ]))
    })
}

pub(crate) fn enc_divisor(c: &mut Ctx, k: &Constants<'_>, d: &Divisor) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("input", enc_entries(c, k, &d.input)?),
        ("entries", enc_entries(c, k, &d.entries)?),
        ("degree", text(d.degree)),
    ]))
}

fn conditions(
    c: &mut Ctx,
    s: &CurveSetting<'_>,
    cs: &[crate::alg_conditions::Condition<crate::tower::Element>],
) -> Res<Value> {
    condition_list(c, s.owner.tower, s.owner.h, cs)
}

pub(crate) fn enc_principal(c: &mut Ctx, s: &CurveSetting<'_>, p: &PrincipalDivisor) -> Res<Value> {
    let k = &s.c;
    let n = &p.normalization;
    Ok(obj(alloc::vec![
        ("input", enc_native(c, &s.owner, &p.input)?),
        (
            "normalization",
            obj(alloc::vec![
                ("coordinates", enc_scalars(c, k, &n.coordinates)?),
                ("denominators", enc_denominators(c, k, &n.denominators)?),
                ("integral", enc_scalars(c, k, &n.integral)?),
                ("norm", enc_scalar_inverse(c, k, &n.norm_matrix, &n.norm_inverse)?),
            ])
        ),
        ("denominatorFactors", enc_factorization(c, k, &p.denominator_factors)?),
        ("normFactors", enc_factorization(c, k, &p.norm_factors)?),
        ("finite", list(c, &p.finite, &mut |c, d| enc_decomposition(c, k, d))?),
        ("infinity", enc_decomposition(c, k, &p.infinity)?),
        (
            "valuations",
            list(c, &p.valuations, &mut |c, v| enc_valuation(c, s, v))?
        ),
        ("divisor", enc_divisor(c, k, &p.divisor)?),
        ("conditions", conditions(c, s, &p.conditions)?),
    ]))
}

fn enc_divisor_lattice(c: &mut Ctx, k: &Constants<'_>, l: &DivisorLattice) -> Res<Value> {
    let components = list(c, &l.components, &mut |c, x| {
        Ok(obj(alloc::vec![
            ("index", int(x.index)),
            ("power", enc_power(c, k, &x.power)?),
            ("product", enc_product(c, k, &x.product)?),
        ]))
    })?;
    Ok(obj(alloc::vec![
        ("infinity", Value::Bool(l.infinity)),
        ("unit", enc_ideal(c, k, &l.unit)?),
        ("components", components),
        ("ideal", enc_ideal(c, k, &l.ideal)?),
        ("lattice", enc_lattice(c, k, &l.lattice)?),
    ]))
}

pub(crate) fn enc_rr(c: &mut Ctx, s: &CurveSetting<'_>, r: &RiemannRoch) -> Res<Value> {
    let k = &s.c;
    let n = r.inverse.len();
    let transposed = crate::alg_matrix::transpose(c, &r.hess.reduced, n)?;
    Ok(obj(alloc::vec![
        ("divisor", enc_divisor(c, k, &r.divisor)?),
        ("finite", enc_divisor_lattice(c, k, &r.finite)?),
        ("infinity", enc_divisor_lattice(c, k, &r.infinity)?),
        ("hess", enc_space(c, k, &r.hess)?),
        ("inverse", enc_scalar_inverse(c, k, &transposed, &r.inverse)?),
        ("basis", enc_natives(c, &s.owner, &r.basis)?),
        ("dimension", int(r.dimension)),
        ("conditions", conditions(c, s, &r.conditions)?),
    ]))
}

pub(crate) fn enc_projection(c: &mut Ctx, s: &CurveSetting<'_>, p: &ConstantProjection) -> Res<Value> {
    let k = &s.c;
    Ok(obj(alloc::vec![
        ("primitive", enc_native(c, &s.owner, &p.primitive)?),
        ("coordinates", enc_numbers(c, k, &p.coordinates)?),
        ("constantCoordinates", enc_numbers(c, k, &p.constant_coordinates)?),
        ("projectionIndex", int(p.projection_index)),
    ]))
}

pub(crate) fn enc_rr_principality(c: &mut Ctx, s: &CurveSetting<'_>, p: &RrPrincipality) -> Res<Value> {
    let kind = if p.witness.is_some() {
        "principal"
    } else {
        "not-principal"
    };
    let witness = optional(c, p.witness.as_ref(), &mut |c, w| enc_native(c, &s.owner, w))?;
    Ok(obj(alloc::vec![
        ("kind", Value::Str(kind.into())),
        ("negative", enc_divisor(c, &s.c, &p.negative)?),
        ("space", enc_rr(c, s, &p.space)?),
        ("witness", witness),
    ]))
}

pub(crate) fn enc_local_parameter(c: &mut Ctx, s: &CurveSetting<'_>, p: &LocalParameter) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("index", int(p.index)),
        ("value", enc_native(c, &s.owner, &p.value)?),
        ("valuation", enc_valuation(c, s, &p.valuation)?),
    ]))
}

fn enc_slots(slots: &[Slot]) -> Value {
    Value::Array(
        slots
            .iter()
            .map(|x| Value::Array(alloc::vec![int(x.row), int(x.power)]))
            .collect(),
    )
}

pub(crate) fn enc_expansion(c: &mut Ctx, s: &CurveSetting<'_>, e: &LocalExpansion) -> Res<Value> {
    let k = &s.c;
    let residue = e.place.residue.top();
    let regular = optional(c, e.regular.as_ref(), &mut |c, v| enc_valuation(c, s, v))?;
    let error = optional(c, e.error.as_ref(), &mut |c, v| enc_valuation(c, s, v))?;
    Ok(obj(alloc::vec![
        ("place", spec_value(c, k, &e.place)?),
        ("input", enc_native(c, &s.owner, &e.input)?),
        ("precision", text(e.precision)),
        ("regular", regular),
        ("parameter", enc_local_parameter(c, s, &e.parameter)?),
        ("power", enc_power(c, k, &e.power)?),
        ("slots", enc_slots(&e.slots)),
        ("lifts", enc_natives(c, &s.owner, &e.lifts)?),
        (
            "digitInverse",
            enc_inverse(c, &e.digit_matrix, &e.digit_inverse, &|c, x| enc_number(c, k, x))?
        ),
        ("denominators", enc_denominators(c, k, &e.denominators)?),
        ("denominatorOrder", enc_polynomial_order(c, k, &e.denominator_order)?),
        ("extended", enc_power(c, k, &e.extended)?),
        ("extendedSlots", enc_slots(&e.extended_slots)),
        ("elimination", enc_solution(c, k, &e.elimination)?),
        ("coefficients", enc_numbers(c, k, &e.coefficients)?),
        ("digits", enc_numbers(c, &residue, &e.digits)?),
        ("lift", enc_native(c, &s.owner, &e.lift)?),
        ("error", error),
    ]))
}

fn canonical_fields(c: &mut Ctx, k: &Constants<'_>, g: &CanonicalGeometry) -> Res<Vec<(&'static str, Value)>> {
    Ok(alloc::vec![
        ("finiteFactors", enc_factorization(c, k, &g.finite_factors)?),
        ("finite", list(c, &g.finite, &mut |c, d| enc_decomposition(c, k, d))?),
        ("infinity", enc_decomposition(c, k, &g.infinity)?),
        ("canonical", enc_divisor(c, k, &g.canonical)?),
        ("genus", text(g.genus)),
    ])
}

pub(crate) fn enc_canonical(c: &mut Ctx, k: &Constants<'_>, g: &CanonicalGeometry) -> Res<Value> {
    Ok(obj(canonical_fields(c, k, g)?))
}

pub(crate) fn enc_geometry(c: &mut Ctx, s: &CurveSetting<'_>, g: &CurveGeometry) -> Res<Value> {
    let mut fields = canonical_fields(c, &s.c, &g.canonical)?;
    fields.push(("zero", enc_divisor(c, &s.c, &g.zero)?));
    fields.push(("globalFunctions", enc_rr(c, s, &g.global_functions)?));
    Ok(obj(fields))
}

// ---- Finite fields. ----

fn strings(c: &mut Ctx, number: &NumberReduction, p: &Poly<FqE>) -> Res<Value> {
    let texts = fp_poly(c, &number.prime, p).map_err(|reason| Error {
        code: Code::InvalidInput,
        reason,
    })?;
    Ok(Value::Array(texts.into_iter().map(Value::Str).collect()))
}

/// An element of F_q as its polynomial's coefficients over F_p.
pub(crate) fn enc_fq(c: &mut Ctx, number: &NumberReduction, e: &FqE) -> Res<Value> {
    let p = number.residue.to_parent_poly(c, e)?;
    strings(c, number, &p)
}

pub(crate) fn enc_fq_fraction(c: &mut Ctx, number: &NumberReduction, v: &FqFraction) -> Res<Value> {
    let n = list(c, v.numerator().coefficients(), &mut |c, e| enc_fq(c, number, e))?;
    let d = list(c, v.denominator().coefficients(), &mut |c, e| enc_fq(c, number, e))?;
    Ok(obj(alloc::vec![("n", n), ("d", d)]))
}

fn enc_fq_rows(c: &mut Ctx, number: &NumberReduction, m: &[Vec<FqFraction>]) -> Res<Value> {
    list(c, m, &mut |c, row| {
        list(c, row, &mut |c, v| enc_fq_fraction(c, number, v))
    })
}

fn enc_number_reduction(c: &mut Ctx, x: &NumberReduction) -> Res<Value> {
    let Some(modulus) = x.residue.modulus() else {
        return crate::execution::fail(Code::InvalidInput, "residue modulus");
    };
    let modulus = modulus.clone();
    Ok(obj(alloc::vec![
        ("p", text(x.prime.characteristic())),
        ("index", int(x.index)),
        ("scale", text(&x.integral.scale)),
        ("integral", Value::Array(x.integral.integral.iter().map(text).collect())),
        ("residue", strings(c, x, &modulus)?),
    ]))
}

pub(crate) fn enc_good_reduction(c: &mut Ctx, s: &CurveSetting<'_>, r: &GoodReduction) -> Res<Value> {
    let view = &r.model.view;
    let number = &r.number;
    Ok(obj(alloc::vec![
        ("geometry", enc_geometry(c, s, &r.geometry)?),
        ("number", enc_number_reduction(c, number)?),
        ("genus", text(view.genus)),
        ("finite", enc_fq_rows(c, number, &view.finite.lattice.basis)?),
        ("infinity", enc_fq_rows(c, number, &view.infinity.lattice.basis)?),
        ("toFinite", enc_fq_rows(c, number, &r.model.to_finite)?),
        ("toInfinity", enc_fq_rows(c, number, &r.model.to_infinity)?),
    ]))
}

pub(crate) fn enc_integral_model(
    c: &mut Ctx,
    k: &Constants<'_>,
    number: &NumberReduction,
    m: &PlaceIntegralModel,
) -> Res<Value> {
    let indices = match &m.indices {
        Some(xs) => Value::Array(xs.iter().map(|i| int(*i)).collect()),
        None => Value::Null,
    };
    Ok(obj(alloc::vec![
        ("indices", indices),
        (
            "correspondence",
            enc_scalar_inverse(c, k, &m.matrix, &m.correspondence)?
        ),
        ("ideal", enc_fq_rows(c, number, &m.ideal.lattice.basis)?),
    ]))
}
