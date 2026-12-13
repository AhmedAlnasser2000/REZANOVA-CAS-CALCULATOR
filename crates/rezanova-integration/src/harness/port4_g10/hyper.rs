// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The hyperelliptic class records of `tools/integration-port/vectors-port4-g10.mjs`, written: Cantor and balanced
//! transports, classes and principality, the balanced curve model, Pell units and the infinity principality, with
//! Mumford pairs, balanced divisors and Pell decisions in G5's shapes ([`crate::harness::hyper_shape`]).

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::alg_curve::{Constants, CurveConstant, CurveSetting};
use crate::alg_hyper_class::{
    BalancedCurveModel, BalancedDivisorClass, BalancedPlaceKind, BalancedPlaceTransport, CantorDivisorClass,
    CantorPlaceKind, CantorPlaceTransport, ClassPrincipality, InfinityPrincipality, InfinityReason, PellUnit,
    WitnessFactor,
};
use crate::alg_place::Place;
use crate::algebraic::Alg;
use crate::contract::json::Value;
use crate::execution::{Code, Ctx, Error, Res};
use crate::harness::R;
use crate::harness::hyper_shape::Shape;
use crate::harness::port4_g8::{condition_list, obj};
use crate::harness::port4_g9::codec::{enc_native, enc_number};
use crate::rational::Rational;

use super::codec::{enc_divisor, enc_spec};

/// G5's shape writer over C, its failures as invalid input.
fn shaped<T>(k: &Constants<'_>, f: impl FnOnce(&Shape<'_, CurveConstant>) -> R<T>) -> Res<T> {
    let value = |x: &CurveConstant| enc_number(&mut crate::harness::ctx(), k, x).map_err(|e| e.reason);
    let shape = Shape { value: &value };
    f(&shape).map_err(|reason| Error {
        code: Code::InvalidInput,
        reason,
    })
}

fn spec(c: &mut Ctx, k: &Constants<'_>, p: &Place) -> Res<Value> {
    Ok(obj(enc_spec(c, k, p)?))
}

fn residue(c: &mut Ctx, p: &Place, x: Option<&Alg<Rational>>) -> Res<Value> {
    match x {
        Some(x) => enc_number(c, &p.residue.top(), x),
        None => Ok(Value::Null),
    }
}

fn native_or_null(c: &mut Ctx, s: &CurveSetting<'_>, x: Option<&Alg<crate::tower::Element>>) -> Res<Value> {
    match x {
        Some(x) => enc_native(c, &s.owner, x),
        None => Ok(Value::Null),
    }
}

fn witness(c: &mut Ctx, s: &CurveSetting<'_>, fs: &[WitnessFactor]) -> Res<Value> {
    let mut out = Vec::with_capacity(fs.len());
    for (value, exponent) in fs {
        out.push(Value::Array(alloc::vec![
            enc_native(c, &s.owner, value)?,
            Value::Str(exponent.to_string_decimal()),
        ]));
    }
    Ok(Value::Array(out))
}

fn conditions(
    c: &mut Ctx,
    s: &CurveSetting<'_>,
    cs: &[crate::alg_conditions::Condition<crate::tower::Element>],
) -> Res<Value> {
    condition_list(c, s.owner.tower, s.owner.h, cs)
}

pub(crate) fn enc_cantor_transport(c: &mut Ctx, s: &CurveSetting<'_>, t: &CantorPlaceTransport) -> Res<Value> {
    let k = &s.c;
    let kind = match t.kind {
        CantorPlaceKind::Infinity => "infinity",
        CantorPlaceKind::Inert => "inert",
        CantorPlaceKind::Split => "split",
    };
    let (initial, reductions, pair) = shaped(k, |sh| {
        let mut rs = Vec::with_capacity(t.reductions.len());
        for r in &t.reductions {
            rs.push(obj(alloc::vec![
                ("input", sh.pair(&r.input)?),
                ("result", sh.pair(&r.result)?)
            ]));
        }
        Ok((sh.pair(&t.initial)?, Value::Array(rs), sh.pair(&t.pair)?))
    })?;
    Ok(obj(alloc::vec![
        ("place", spec(c, k, &t.place)?),
        ("kind", Value::Str(kind.into())),
        ("yResidue", residue(c, &t.place, t.y_residue.as_ref())?),
        ("initial", initial),
        ("reductions", reductions),
        ("pair", pair),
        ("principalFactor", native_or_null(c, s, t.principal_factor.as_ref())?),
    ]))
}

pub(crate) fn enc_cantor_class(c: &mut Ctx, s: &CurveSetting<'_>, x: &CantorDivisorClass) -> Res<Value> {
    let k = &s.c;
    let mut terms = Vec::with_capacity(x.terms.len());
    for (transport, multiple) in &x.terms {
        terms.push(obj(alloc::vec![
            ("transport", enc_cantor_transport(c, s, transport)?),
            ("multiple", shaped(k, |sh| sh.cantor_multiple(multiple))?),
        ]));
    }
    let additions = shaped(k, |sh| {
        Ok(Value::Array(
            x.additions
                .iter()
                .map(|a| sh.cantor_addition(a))
                .collect::<R<Vec<_>>>()?,
        ))
    })?;
    Ok(obj(alloc::vec![
        ("divisor", enc_divisor(c, k, &x.divisor)?),
        ("terms", Value::Array(terms)),
        ("additions", additions),
        ("pair", shaped(k, |sh| sh.pair(&x.pair))?),
        ("factors", witness(c, s, &x.factors)?),
        ("conditions", conditions(c, s, &x.conditions)?),
    ]))
}

/// `{kind, reduction}` of a class decision.
pub(crate) fn enc_decision<C>(
    c: &mut Ctx,
    d: &ClassPrincipality<C>,
    f: &dyn Fn(&mut Ctx, &C) -> Res<Value>,
) -> Res<Value> {
    let kind = if d.principal { "principal" } else { "not-principal" };
    let reduction = match &d.reduction {
        Some(r) => f(c, r)?,
        None => Value::Null,
    };
    Ok(obj(alloc::vec![
        ("kind", Value::Str(kind.into())),
        ("reduction", reduction)
    ]))
}

pub(crate) fn enc_balanced_model(k: &Constants<'_>, m: &BalancedCurveModel<'_>) -> Res<Value> {
    let d = &m.domain;
    shaped(k, |sh| {
        Ok(obj(alloc::vec![
            ("genus", Value::Int(d.model().genus as i64)),
            ("plus", sh.p(&d.model().plus)?),
            ("minus", sh.p(&d.model().minus)?),
            ("infinityRemainder", sh.p(d.infinity_remainder())?),
            ("squareFree", sh.bezout(d.square_free())?),
        ]))
    })
}

pub(crate) fn enc_balanced_transport(c: &mut Ctx, s: &CurveSetting<'_>, t: &BalancedPlaceTransport) -> Res<Value> {
    let k = &s.c;
    let kind = match t.kind {
        BalancedPlaceKind::InfinityPlus => "infinity-plus",
        BalancedPlaceKind::InfinityMinus => "infinity-minus",
        BalancedPlaceKind::Inert => "inert",
        BalancedPlaceKind::Split => "split",
    };
    Ok(obj(alloc::vec![
        ("place", spec(c, k, &t.place)?),
        ("kind", Value::Str(kind.into())),
        ("yResidue", residue(c, &t.place, t.y_residue.as_ref())?),
        ("normalization", shaped(k, |sh| sh.normalization(&t.normalization))?),
        ("result", shaped(k, |sh| sh.divisor(&t.result))?),
        ("principalFactor", native_or_null(c, s, t.principal_factor.as_ref())?),
    ]))
}

pub(crate) fn enc_balanced_class(c: &mut Ctx, s: &CurveSetting<'_>, x: &BalancedDivisorClass) -> Res<Value> {
    let k = &s.c;
    let mut terms = Vec::with_capacity(x.terms.len());
    for (transport, multiple) in &x.terms {
        terms.push(obj(alloc::vec![
            ("transport", enc_balanced_transport(c, s, transport)?),
            ("multiple", shaped(k, |sh| sh.balanced_multiple(multiple))?),
        ]));
    }
    let additions = shaped(k, |sh| {
        Ok(Value::Array(
            x.additions
                .iter()
                .map(|a| sh.balanced_addition(a))
                .collect::<R<Vec<_>>>()?,
        ))
    })?;
    Ok(obj(alloc::vec![
        ("divisor", enc_divisor(c, k, &x.divisor)?),
        ("terms", Value::Array(terms)),
        ("additions", additions),
        ("result", shaped(k, |sh| sh.divisor(&x.result))?),
        ("factors", witness(c, s, &x.factors)?),
        ("conditions", conditions(c, s, &x.conditions)?),
    ]))
}

pub(crate) fn enc_pell_unit(c: &mut Ctx, s: &CurveSetting<'_>, u: &PellUnit) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("pell", shaped(&s.c, |sh| sh.pell(&u.pell))?),
        ("argument", enc_native(c, &s.owner, &u.argument)?),
        ("conjugate", enc_native(c, &s.owner, &u.conjugate)?),
        ("inverse", enc_native(c, &s.owner, &u.inverse)?),
        ("norm", enc_native(c, &s.owner, &u.norm)?),
        ("conditions", conditions(c, s, &u.conditions)?),
    ]))
}

pub(crate) fn enc_infinity_principality(c: &mut Ctx, s: &CurveSetting<'_>, p: &InfinityPrincipality) -> Res<Value> {
    let k = &s.c;
    let i = &p.infinity;
    let infinity = obj(alloc::vec![
        ("positive", spec(c, k, &i.positive)?),
        ("negative", spec(c, k, &i.negative)?),
        ("scaledY", enc_native(c, &s.owner, &i.scaled_y)?),
        (
            "positiveResidue",
            enc_number(c, &i.positive.residue.top(), &i.positive_residue)?
        ),
        (
            "negativeResidue",
            enc_number(c, &i.negative.residue.top(), &i.negative_residue)?
        ),
    ]);
    let unit = match &p.unit {
        Some(u) => enc_pell_unit(c, s, u)?,
        None => Value::Null,
    };
    let reason = match p.reason {
        InfinityReason::UnitMultiple => "unit-multiple",
        InfinityReason::BoundedEmpty => "bounded-empty",
        InfinityReason::NondividingUnit => "nondividing-unit",
    };
    let mut factors = Vec::with_capacity(p.factors.len());
    for (value, exponent) in &p.factors {
        factors.push(Value::Array(alloc::vec![
            enc_native(c, &s.owner, value)?,
            Value::Str(exponent.to_string()),
        ]));
    }
    Ok(obj(alloc::vec![
        ("infinity", infinity),
        ("coefficient", Value::Str(p.coefficient.to_string())),
        ("pell", shaped(k, |sh| sh.pell(&p.pell))?),
        ("unit", unit),
        (
            "kind",
            Value::Str(if p.principal { "principal" } else { "not-principal" }.into())
        ),
        ("reason", Value::Str(reason.into())),
        ("factors", Value::Array(factors)),
    ]))
}
