// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The normalized JSON of `tools/integration-port/vectors-port4-g9.mjs`, read and written: values over Q, C, C(x),
//! C(u), K and residue fields, and G9's records in the tool's key order.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::alg_base_change::BaseChange;
use crate::alg_curve::{
    AlgebraicCurve, Constants, CurveConstant, CurveField, CurveOrder, CurveScalar, CurveSetting, coordinate_matrix,
};
use crate::alg_factor::Factorization;
use crate::alg_hess::HessSpace;
use crate::alg_ideal::CurveIdeal;
use crate::alg_lattice::{Denominators, Lattice};
use crate::alg_matrix::{Matrix, transpose};
use crate::alg_models::{
    EllipticModel, Parametrization, ParametrizationKind, QuadraticBasis, QuadraticEquation, QuadraticModel,
};
use crate::alg_quotient::ValueConversion;
use crate::alg_residue::{CoefficientSystem, ResidueAlgebra};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, RationalFunctions};
use crate::contract::json::Value;
use crate::execution::{Code, Ctx, Res, fail};
use crate::field::RationalField;
use crate::harness::R;
use crate::harness::port4_g2a::{build, function, rational, value};
use crate::harness::port4_g8::{alg, algs, hermite, obj, route, tower};
use crate::poly::{Bezout, Poly, PolyRing};
use crate::poly_module::PolyMatrix;
use crate::quotient::UnitAnalysis;
use crate::tower::Element;

// ---- Reading. ----

/// A tower over Q (a number field or a residue field over one).
pub(crate) fn q_tower(v: &Value) -> R<AlgebraicTower<RationalField>> {
    build(RationalField, v, &rational)?.ok_or_else(|| String::from("a tower that needs a later gate"))
}

/// A tower over Q(x).
pub(crate) fn qx_tower(v: &Value) -> R<AlgebraicTower<RationalFunctions>> {
    let qx = RationalFunctions::new(&mut crate::harness::ctx()).map_err(|e| e.reason)?;
    let decode = |c: &mut Ctx, x: &Value| function(c, &qx, x);
    build(qx.clone(), v, &decode)?.ok_or_else(|| String::from("a tower that needs a later gate"))
}

/// A value of the top field of a tower over Q.
pub(crate) fn number(c: &mut Ctx, k: &Constants<'_>, v: &Value) -> Res<CurveConstant> {
    value(c, k.tower, k.h, v, &rational)
}

/// A polynomial over C.
pub(crate) fn cpoly(c: &mut Ctx, ring: &PolyRing<Constants<'_>>, v: &Value) -> Res<Poly<CurveConstant>> {
    let Some(cs) = v.as_array() else {
        return fail(Code::InvalidInput, "polynomial");
    };
    let mut out = Vec::with_capacity(cs.len());
    for x in cs {
        out.push(number(c, &ring.base, x)?);
    }
    ring.make(c, out)
}

/// A value of C(x) or C(u).
pub(crate) fn scalar(c: &mut Ctx, f: &CurveField<'_>, v: &Value) -> Res<CurveScalar> {
    let (Some(n), Some(d)) = (v.get("n"), v.get("d")) else {
        return fail(Code::InvalidInput, "rational function part");
    };
    let n = cpoly(c, &f.ring, n)?;
    let d = cpoly(c, &f.ring, d)?;
    f.make(c, &n, &d)
}

/// A list of C(x) or C(u) values.
pub(crate) fn scalars(c: &mut Ctx, f: &CurveField<'_>, v: &Value) -> Res<Vec<CurveScalar>> {
    let Some(xs) = v.as_array() else {
        return fail(Code::InvalidInput, "values");
    };
    xs.iter().map(|x| scalar(c, f, x)).collect()
}

/// Rows of C(x) or C(u) values.
pub(crate) fn rows(c: &mut Ctx, f: &CurveField<'_>, v: &Value) -> Res<Matrix<CurveScalar>> {
    let Some(rs) = v.as_array() else {
        return fail(Code::InvalidInput, "rows");
    };
    rs.iter().map(|r| scalars(c, f, r)).collect()
}

/// A value of K.
pub(crate) fn native(c: &mut Ctx, k: &AlgebraicField<'_, RationalFunctions>, v: &Value) -> Res<Alg<Element>> {
    let qx = k.tower.base();
    let decode = |c: &mut Ctx, x: &Value| function(c, qx, x);
    value(c, k.tower, k.h, v, &decode)
}

/// A list of K values.
pub(crate) fn natives(c: &mut Ctx, k: &AlgebraicField<'_, RationalFunctions>, v: &Value) -> Res<Vec<Alg<Element>>> {
    let Some(xs) = v.as_array() else {
        return fail(Code::InvalidInput, "values");
    };
    xs.iter().map(|x| native(c, k, x)).collect()
}

/// C(var) over a tower over Q.
pub(crate) fn chart<'a>(k: &'a AlgebraicTower<RationalField>, var: &str) -> R<CurveField<'a>> {
    crate::alg_curve::curve_field(&k.top(), var).map_err(|e| e.reason)
}

// ---- Writing. ----

/// A value of C (or of a residue field: any top field of a tower over Q).
pub(crate) fn enc_number(c: &mut Ctx, k: &Constants<'_>, a: &CurveConstant) -> Res<Value> {
    alg(c, k.tower, k.h, a)
}

pub(crate) fn enc_numbers(c: &mut Ctx, k: &Constants<'_>, xs: &[CurveConstant]) -> Res<Value> {
    Ok(Value::Array(
        xs.iter().map(|a| enc_number(c, k, a)).collect::<Res<Vec<_>>>()?,
    ))
}

pub(crate) fn enc_cpoly(c: &mut Ctx, k: &Constants<'_>, p: &Poly<CurveConstant>) -> Res<Value> {
    enc_numbers(c, k, p.coefficients())
}

pub(crate) fn enc_scalar(c: &mut Ctx, k: &Constants<'_>, v: &CurveScalar) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("n", enc_cpoly(c, k, v.numerator())?),
        ("d", enc_cpoly(c, k, v.denominator())?)
    ]))
}

pub(crate) fn enc_scalars(c: &mut Ctx, k: &Constants<'_>, xs: &[CurveScalar]) -> Res<Value> {
    Ok(Value::Array(
        xs.iter().map(|v| enc_scalar(c, k, v)).collect::<Res<Vec<_>>>()?,
    ))
}

pub(crate) fn enc_rows(c: &mut Ctx, k: &Constants<'_>, m: &[Vec<CurveScalar>]) -> Res<Value> {
    Ok(Value::Array(
        m.iter().map(|r| enc_scalars(c, k, r)).collect::<Res<Vec<_>>>()?,
    ))
}

fn enc_poly_rows(c: &mut Ctx, k: &Constants<'_>, m: &[Vec<Poly<CurveConstant>>]) -> Res<Value> {
    let mut out = Vec::with_capacity(m.len());
    for r in m {
        out.push(Value::Array(
            r.iter().map(|p| enc_cpoly(c, k, p)).collect::<Res<Vec<_>>>()?,
        ));
    }
    Ok(Value::Array(out))
}

pub(crate) fn enc_native(c: &mut Ctx, k: &AlgebraicField<'_, RationalFunctions>, a: &Alg<Element>) -> Res<Value> {
    alg(c, k.tower, k.h, a)
}

pub(crate) fn enc_natives(c: &mut Ctx, k: &AlgebraicField<'_, RationalFunctions>, xs: &[Alg<Element>]) -> Res<Value> {
    algs(c, k.tower, k.h, xs)
}

pub(crate) fn enc_bezout(c: &mut Ctx, k: &Constants<'_>, b: &Bezout<CurveConstant>) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("gcd", enc_cpoly(c, k, &b.gcd)?),
        ("s", enc_cpoly(c, k, &b.s)?),
        ("t", enc_cpoly(c, k, &b.t)?),
    ]))
}

pub(crate) fn enc_inverse<E>(
    c: &mut Ctx,
    matrix: &[Vec<E>],
    inverse: &[Vec<E>],
    enc: &dyn Fn(&mut Ctx, &E) -> Res<Value>,
) -> Res<Value> {
    let m = |c: &mut Ctx, rows: &[Vec<E>]| -> Res<Value> {
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(Value::Array(r.iter().map(|x| enc(c, x)).collect::<Res<Vec<_>>>()?));
        }
        Ok(Value::Array(out))
    };
    Ok(obj(alloc::vec![("matrix", m(c, matrix)?), ("inverse", m(c, inverse)?)]))
}

pub(crate) fn enc_denominators(c: &mut Ctx, k: &Constants<'_>, d: &Denominators<CurveConstant>) -> Res<Value> {
    let mut steps = Vec::with_capacity(d.steps.len());
    for s in &d.steps {
        steps.push(obj(alloc::vec![
            ("gcd", enc_bezout(c, k, &s.gcd)?),
            ("left", enc_cpoly(c, k, &s.left)?),
            ("right", enc_cpoly(c, k, &s.right)?),
            ("next", enc_cpoly(c, k, &s.next)?),
        ]));
    }
    Ok(obj(alloc::vec![
        (
            "input",
            Value::Array(d.input.iter().map(|p| enc_cpoly(c, k, p)).collect::<Res<Vec<_>>>()?)
        ),
        ("steps", Value::Array(steps)),
        ("common", enc_cpoly(c, k, &d.common)?),
    ]))
}

pub(crate) fn enc_lattice(c: &mut Ctx, k: &Constants<'_>, l: &Lattice<CurveConstant>) -> Res<Value> {
    let transposed = transpose(c, &l.basis, l.dimension)?;
    let enc = |c: &mut Ctx, x: &CurveConstant| enc_number(c, k, x);
    let encs = |c: &mut Ctx, x: &CurveScalar| enc_scalar(c, k, x);
    Ok(obj(alloc::vec![
        ("dimension", Value::Int(l.dimension as i64)),
        ("input", enc_rows(c, k, &l.input)?),
        ("denominators", enc_denominators(c, k, &l.denominators)?),
        ("hermite", hermite(c, &l.hermite, &enc)?),
        ("basis", enc_rows(c, k, &l.basis)?),
        ("inverse", enc_inverse(c, &transposed, &l.inverse, &encs)?),
    ]))
}

pub(crate) fn enc_ideal(c: &mut Ctx, k: &Constants<'_>, i: &CurveIdeal) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("infinity", Value::Bool(i.infinity)),
        ("lattice", enc_lattice(c, k, &i.lattice)?)
    ]))
}

pub(crate) fn enc_order(c: &mut Ctx, k: &Constants<'_>, o: &CurveOrder) -> Res<Value> {
    let encs = |c: &mut Ctx, x: &CurveScalar| enc_scalar(c, k, x);
    let mut tables = Vec::with_capacity(o.multiplication.len());
    for m in &o.multiplication {
        tables.push(enc_poly_rows(c, k, m)?);
    }
    Ok(obj(alloc::vec![
        ("infinity", Value::Bool(o.infinity)),
        ("lattice", enc_lattice(c, k, &o.lattice)?),
        ("multiplication", Value::Array(tables)),
        (
            "traces",
            Value::Array(o.traces.iter().map(|p| enc_cpoly(c, k, p)).collect::<Res<Vec<_>>>()?)
        ),
        ("gram", enc_rows(c, k, &o.gram)?),
        ("traceInverse", enc_inverse(c, &o.gram, &o.trace_inverse, &encs)?),
        ("discriminant", enc_cpoly(c, k, &o.discriminant)?),
    ]))
}

pub(crate) fn enc_curve(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<Value> {
    let k = &s.c;
    let o = &s.owner;
    let cc = &curve.coordinates;
    let matrix = coordinate_matrix(c, s, &cc.expanded)?;
    let qx = o.tower.base();
    let encq = |c: &mut Ctx, e: &Element| alg(c, o.tower, 0, &Alg::Base(e.clone()));
    let _ = qx;
    Ok(obj(alloc::vec![
        (
            "coordinates",
            obj(alloc::vec![
                ("basis", enc_natives(c, o, &cc.basis)?),
                ("expanded", enc_natives(c, o, &cc.expanded)?),
                ("inverse", enc_inverse(c, &matrix, &cc.inverse, &encq)?),
                ("relation", enc_scalars(c, k, &cc.relation)?),
            ])
        ),
        ("finite", enc_order(c, k, &curve.finite)?),
        ("infinity", enc_order(c, k, &curve.infinity)?),
    ]))
}

pub(crate) fn enc_space(c: &mut Ctx, k: &Constants<'_>, h: &HessSpace<CurveConstant>) -> Res<Value> {
    let mut steps = Vec::with_capacity(h.steps.len());
    for s in &h.steps {
        steps.push(obj(alloc::vec![
            ("target", Value::Int(s.target as i64)),
            ("relation", enc_numbers(c, k, &s.relation)?),
            (
                "factors",
                Value::Array(s.factors.iter().map(|p| enc_cpoly(c, k, p)).collect::<Res<Vec<_>>>()?)
            ),
        ]));
    }
    let enc = |c: &mut Ctx, x: &CurveConstant| enc_number(c, k, x);
    let indices = h
        .indices
        .iter()
        .map(|(r, p)| Value::Array(alloc::vec![Value::Int(*r as i64), Value::Int(*p as i64)]))
        .collect();
    Ok(obj(alloc::vec![
        ("steps", Value::Array(steps)),
        ("reduced", enc_rows(c, k, &h.reduced)?),
        ("transformation", enc_poly_rows(c, k, &h.transformation)?),
        (
            "weights",
            Value::Array(h.weights.iter().map(|w| Value::Int(*w)).collect())
        ),
        ("leadingInverse", enc_inverse(c, &h.leading, &h.leading_inverse, &enc)?),
        ("indices", Value::Array(indices)),
        ("basis", enc_rows(c, k, &h.basis)?),
    ]))
}

pub(crate) fn enc_factorization(c: &mut Ctx, k: &Constants<'_>, f: &Factorization<RationalField>) -> Res<Value> {
    let mut factors = Vec::with_capacity(f.factors.len());
    for (p, m) in &f.factors {
        factors.push(Value::Array(alloc::vec![
            enc_cpoly(c, k, p)?,
            Value::Str(m.to_string())
        ]));
    }
    Ok(obj(alloc::vec![
        ("kind", Value::Str("factorization".into())),
        ("route", Value::Str(route(f.route).into())),
        ("unit", enc_number(c, k, &f.unit)?),
        ("factors", Value::Array(factors)),
    ]))
}

pub(crate) fn enc_residue_algebra(c: &mut Ctx, r: &ResidueAlgebra) -> Res<Value> {
    let k = r.base.field(2)?;
    let n = r.powers.len();
    let mut tables = Vec::with_capacity(n);
    for m in &r.multiplication {
        let mut rows_out = Vec::with_capacity(m.len());
        for row in m {
            rows_out.push(enc_numbers(c, &k, row)?);
        }
        tables.push(Value::Array(rows_out));
    }
    let mut powers = Vec::with_capacity(n);
    for p in &r.powers {
        powers.push(enc_numbers(c, &k, p)?);
    }
    let matrix = transpose(c, &r.powers, n)?;
    let enc = |c: &mut Ctx, x: &CurveConstant| enc_number(c, &k, x);
    Ok(obj(alloc::vec![
        ("base", tower(c, &r.base)?),
        ("multiplication", Value::Array(tables)),
        ("seed", Value::Str(r.seed.to_string())),
        ("primitive", enc_numbers(c, &k, &r.primitive)?),
        ("powers", Value::Array(powers)),
        ("inverse", enc_inverse(c, &matrix, &r.inverse, &enc)?),
        ("relation", enc_cpoly(c, &k, &r.relation)?),
        ("factorization", enc_factorization(c, &k, &r.factorization)?),
    ]))
}

pub(crate) fn enc_system(c: &mut Ctx, k: &Constants<'_>, s: &CoefficientSystem) -> Res<Value> {
    let mut matrix = Vec::with_capacity(s.system.matrix.len());
    for row in &s.system.matrix {
        matrix.push(enc_numbers(c, k, row)?);
    }
    Ok(obj(alloc::vec![
        ("denominators", enc_denominators(c, k, &s.denominators)?),
        ("degree", Value::Int(s.degree)),
        (
            "system",
            obj(alloc::vec![
                ("rows", Value::Int(s.system.matrix.len() as i64)),
                ("columns", Value::Int(s.system.columns as i64)),
                ("matrix", Value::Array(matrix)),
                ("rhs", enc_numbers(c, k, &s.system.rhs)?),
            ])
        ),
    ]))
}

pub(crate) fn enc_quadratic(c: &mut Ctx, s: &CurveSetting<'_>, e: &QuadraticEquation) -> Res<Value> {
    let k = &s.c;
    Ok(obj(alloc::vec![
        ("b", enc_scalar(c, k, &e.b)?),
        ("c", enc_scalar(c, k, &e.c)?),
        ("square", enc_scalar(c, k, &e.square)?),
    ]))
}

pub(crate) fn enc_basis(c: &mut Ctx, s: &CurveSetting<'_>, b: &QuadraticBasis) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("x", enc_native(c, &s.owner, &b.x)?),
        ("y", enc_native(c, &s.owner, &b.y)?),
        ("inverseGenerator", enc_native(c, &s.owner, &b.inverse_generator)?),
    ]))
}

/// The tool's `quadratic(m)`: b, c, polynomial, square-free Bézout, x, y and θ.
pub(crate) fn enc_model(c: &mut Ctx, s: &CurveSetting<'_>, m: &QuadraticModel) -> Res<Vec<(&'static str, Value)>> {
    let k = &s.c;
    Ok(alloc::vec![
        ("b", enc_scalar(c, k, &m.b)?),
        ("c", enc_scalar(c, k, &m.c)?),
        ("polynomial", enc_cpoly(c, k, &m.polynomial)?),
        ("squareFree", enc_bezout(c, k, &m.square_free)?),
        ("x", enc_native(c, &s.owner, &m.basis.x)?),
        ("y", enc_native(c, &s.owner, &m.basis.y)?),
        ("inverseGenerator", enc_native(c, &s.owner, &m.basis.inverse_generator)?),
    ])
}

pub(crate) fn enc_elliptic(c: &mut Ctx, s: &CurveSetting<'_>, m: &EllipticModel) -> Res<Value> {
    let k = &s.c;
    // The Weierstrass polynomial is over C in X (the tool's `polynomial`).
    Ok(obj(alloc::vec![
        ("b", enc_scalar(c, k, &m.b)?),
        ("c", enc_scalar(c, k, &m.c)?),
        ("polynomial", enc_cpoly(c, k, &m.polynomial)?),
        ("squareFree", enc_bezout(c, k, &m.square_free)?),
        ("x", enc_native(c, &s.owner, &m.x)?),
        ("y", enc_native(c, &s.owner, &m.y)?),
        ("inverseGenerator", enc_native(c, &s.owner, &m.inverse_generator)?),
        ("square", enc_scalar(c, k, &m.square)?),
        ("leading", enc_number(c, k, &m.leading)?),
    ]))
}

pub(crate) fn enc_parametrization(c: &mut Ctx, s: &CurveSetting<'_>, p: &Parametrization) -> Res<Value> {
    let k = &s.c;
    let kind = match p.kind {
        ParametrizationKind::DegreeOne => "degree-one",
        ParametrizationKind::LinearX => "linear-x",
    };
    let polys = |c: &mut Ctx, xs: &[Poly<CurveConstant>]| -> Res<Value> {
        Ok(Value::Array(
            xs.iter().map(|q| enc_cpoly(c, k, q)).collect::<Res<Vec<_>>>()?,
        ))
    };
    Ok(obj(alloc::vec![
        ("kind", Value::Str(kind.into())),
        ("denominator", enc_cpoly(c, k, &p.denominator)?),
        ("quotients", polys(c, &p.quotients)?),
        ("cleared", polys(c, &p.cleared)?),
        ("A", enc_cpoly(c, k, &p.a)?),
        ("B", enc_cpoly(c, k, &p.b)?),
        ("xImage", enc_scalar(c, k, &p.x_image)?),
        ("parameter", enc_native(c, &s.owner, &p.parameter)?),
        ("derivative", enc_native(c, &s.owner, &p.parameter_derivative.value)?),
        ("basisImages", enc_scalars(c, k, &p.basis_images)?),
    ]))
}

pub(crate) fn enc_change(c: &mut Ctx, change: &BaseChange, target: &CurveSetting<'_>) -> Res<Value> {
    let k = &target.c;
    Ok(obj(alloc::vec![
        ("constants", tower(c, &change.constants)?),
        ("field", tower(c, &change.field)?),
        ("relation", enc_scalars(c, k, &change.coordinates.relation)?),
        (
            "originalImages",
            enc_natives(c, &target.owner, &change.original_images)?
        ),
        ("basisImages", enc_natives(c, &target.owner, &change.basis_images)?),
        ("finite", enc_order(c, k, &change.finite)?),
        ("infinity", enc_order(c, k, &change.infinity)?),
    ]))
}

pub(crate) fn enc_conversion(c: &mut Ctx, source: &CurveSetting<'_>, v: &ValueConversion) -> Res<Value> {
    let k = &source.c;
    let polys = |c: &mut Ctx, p: &Poly<CurveScalar>| enc_scalars(c, k, p.coefficients());
    let mut out = Vec::with_capacity(v.scalars.len());
    for x in &v.scalars {
        let inverse = match &x.inverse {
            UnitAnalysis::Unit { inverse, .. } => obj(alloc::vec![
                ("kind", Value::Str("unit".into())),
                ("inverse", polys(c, inverse)?)
            ]),
            UnitAnalysis::Zero => obj(alloc::vec![("kind", Value::Str("zero".into()))]),
            UnitAnalysis::Nonunit { .. } => obj(alloc::vec![("kind", Value::Str("nonunit".into()))]),
        };
        out.push(obj(alloc::vec![
            ("numerator", polys(c, &x.numerator)?),
            ("denominator", polys(c, &x.denominator)?),
            ("inverse", inverse),
            ("coefficients", enc_scalars(c, k, &x.coefficients)?),
        ]));
    }
    Ok(obj(alloc::vec![
        ("scalars", Value::Array(out)),
        (
            "polynomial",
            enc_natives(c, &source.owner, v.polynomial.coefficients())?
        ),
    ]))
}

/// Polynomial rows over C, decoded.
pub(crate) fn poly_rows(c: &mut Ctx, ring: &PolyRing<Constants<'_>>, v: &Value) -> Res<PolyMatrix<CurveConstant>> {
    let Some(rs) = v.as_array() else {
        return fail(Code::InvalidInput, "rows");
    };
    let mut out = Vec::with_capacity(rs.len());
    for r in rs {
        let Some(xs) = r.as_array() else {
            return fail(Code::InvalidInput, "row");
        };
        out.push(xs.iter().map(|x| cpoly(c, ring, x)).collect::<Res<Vec<_>>>()?);
    }
    Ok(out)
}
