// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G12's vectors (`tests/vectors/port4-g12r.jsonl` and `port4-g12.jsonl`, written by
//! `tools/integration-port/vectors-port4-g12.mjs` from TypeScript's recorded solves of G0's 47 saved problems and the G12
//! referee): divisor specialization at a good reduction, and torsion on the general, ramified, balanced, infinity,
//! elliptic and genus-one routes.
//!
//! Parity compares results (owner, 2026-12-12): a specialization by its special divisor; a torsion decision by torsion
//! or not and the order. TypeScript's witness is compared by its divisor (owner decision 5): Rust checks that
//! Σ e·div g over its factors is N·D, and Rust's own witness passes Rust's verifier (its divisor is N·D too), so the two
//! differ by a constant; the answer then shows TypeScript's factors. Every Rust answer is also checked by its verifier.
//! A TypeScript stop under the referee's 180 s ceiling where Rust answers counts as better.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_basis::Scope;
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_divisor::{
    Divisor, DivisorEntry, add_divisors, construct_divisor, equal_divisors, principal_divisor, scale_divisor,
};
use crate::alg_geometry::curve_geometry;
use crate::alg_hyper_torsion::{Model, hyper_torsion, hyperelliptic_model, verify_hyper_torsion};
use crate::alg_ideal::Orders;
use crate::alg_place::{Place, decompose_places};
use crate::alg_reduction::{GoodReduction, construct_good_reduction};
use crate::alg_specialize::{specialize_divisor, verify_divisor_specialization};
use crate::alg_torsion::{decide_torsion, verify_torsion};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Limits, Res, fail};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g8::{Tally, obj, same_answer, text};
use crate::harness::port4_g9::codec::{cpoly, native};
use crate::harness::port4_g9::{Cache, field, flag, missing, with_curve};
use crate::harness::port4_g10::codec::enc_fq;
use crate::integer::iparse;
use crate::nf_reduce::number_reductions;

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g12(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut curves = Cache::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally, &mut curves)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Rust's answer to one vector, as text (diagnosis).
pub fn answer_text(line: &str) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut curves = Cache::default();
    match run(&v, &mut curves) {
        Ok(a) => Ok(text(&a)),
        Err(e) => Ok(format!("failure {}: {}", e.code.name(), e.reason)),
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

fn invalid(reason: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

fn one(v: &Value, tally: &mut Tally, curves: &mut Cache) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "verifier" {
        tally.verifiers += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    let err = out.get("err").and_then(Value::as_array).map(|e| {
        let t = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        (t(0), t(1))
    });
    let outcome = run(v, curves);
    if outcome.is_ok() {
        tally.checked += 1;
    }
    match (outcome, out.get("ok"), err) {
        (Ok(a), Some(ok), None) => {
            if same_answer(&a, ok) {
                tally.identical += 1;
                Ok(())
            } else {
                Err(format!(
                    "Rust's answer differs: {}",
                    &text(&a)[..text(&a).len().min(600)]
                ))
            }
        }
        (Ok(_), _, Some((code, _))) if code == "resource-limit" => {
            tally.better += 1;
            Ok(())
        }
        (Ok(_), _, Some((code, reason))) => Err(format!("Rust answers where TypeScript fails with {code}: {reason}")),
        (Err(e), _, Some((code, _))) if e.code.name() == code => {
            tally.identical += 1;
            Ok(())
        }
        (Err(e), _, _) => Err(format!("Rust fails ({e})")),
        (Ok(_), None, None) => Err(String::from("malformed outcome")),
    }
}

/// Rust's encoded answer (checked by Rust's verifiers).
fn run(v: &Value, curves: &mut Cache) -> Res<Value> {
    let kind = v.get("k").and_then(Value::as_str).unwrap_or("").to_string();
    with_curve(v, Scope::Outside, curves, &mut |s, curve, orders| match kind.as_str() {
        "specialize" => specialization(v, s, curve, orders),
        "torsion" => torsion(v, s, curve, orders),
        _ => fail(Code::InvalidInput, "unknown G12 vector kind"),
    })
}

/// A vector's place: by prime and index, or (a referee plan TypeScript did not finish) the first of degree one.
fn place_of(c: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, spec: &Value) -> Res<Rc<Place>> {
    let infinity = flag(spec, "infinity")?;
    let prime = cpoly(c, &s.chart_of(infinity).ring, field(spec, "prime")?)?;
    let places = decompose_places(c, s, orders, &prime, infinity)?.places;
    let index = field(spec, "index")?;
    let found = match index.as_str() {
        Some("deg1") => places.iter().find(|p| p.degree == 1).cloned(),
        _ => {
            let i = index
                .as_int()
                .and_then(|i| usize::try_from(i).ok())
                .ok_or_else(|| missing("index"))?;
            places.get(i).cloned()
        }
    };
    found.ok_or_else(|| invalid("place index"))
}

fn divisor_of(c: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, v: &Value) -> Res<Divisor> {
    let list = field(v, "divisor")?.as_array().ok_or_else(|| missing("divisor"))?;
    let mut input = Vec::with_capacity(list.len());
    for e in list {
        let coefficient = field(e, "coefficient")?
            .as_str()
            .ok_or_else(|| missing("coefficient"))?;
        let coefficient = coefficient.parse::<i64>().map_err(|_| invalid("coefficient"))?;
        input.push(DivisorEntry {
            place: place_of(c, s, orders, field(e, "place")?)?,
            coefficient,
        });
    }
    construct_divisor(c, s, &input)
}

fn reduction_of(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, v: &Value) -> Res<GoodReduction> {
    let spec = field(v, "reduction")?;
    let p = iparse(c, field(spec, "p")?.as_str().ok_or_else(|| missing("p"))?)?;
    let index = field(spec, "index")?
        .as_int()
        .and_then(|i| usize::try_from(i).ok())
        .ok_or_else(|| missing("index"))?;
    let geometry = curve_geometry(c, s, curve)?;
    let numbers = number_reductions(c, &s.c, &p)?;
    let number = numbers.get(index).ok_or_else(|| invalid("reduction index"))?;
    construct_good_reduction(c, s, curve, &geometry, number)
}

fn specialization(v: &Value, s: &CurveSetting<'_>, curve: &AlgebraicCurve, orders: Orders<'_>) -> Res<Value> {
    let c = &mut limits();
    let reduction = reduction_of(c, s, curve, v)?;
    let d = divisor_of(c, s, orders, v)?;
    let proof = specialize_divisor(c, s, &reduction, &d)?;
    verify_divisor_specialization(c, s, &reduction, &d, &proof)?;
    let number = &reduction.number;
    let mut entries = Vec::with_capacity(proof.divisor.entries.len());
    for e in &proof.divisor.entries {
        let mut prime = Vec::with_capacity(e.place.prime.coefficients().len());
        for x in e.place.prime.coefficients() {
            prime.push(enc_fq(c, number, x)?);
        }
        entries.push(obj(alloc::vec![
            (
                "place",
                obj(alloc::vec![
                    ("infinity", Value::Bool(e.place.infinity)),
                    ("prime", Value::Array(prime)),
                    ("index", Value::Int(e.place.index as i64)),
                ]),
            ),
            ("coefficient", Value::Str(e.coefficient.to_string())),
        ]));
    }
    Ok(obj(alloc::vec![(
        "divisor",
        obj(alloc::vec![
            ("entries", Value::Array(entries)),
            ("degree", Value::Str(proof.divisor.degree.to_string())),
        ]),
    )]))
}

/// Σ e·div g over TypeScript's witness factors equals order·D.
fn witness_divisor(
    c: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    d: &Divisor,
    order: &BigInt,
    factors: &Value,
) -> Res<bool> {
    let list = factors.as_array().ok_or_else(|| missing("witness"))?;
    let mut total = scale_divisor(c, s, d, 0)?;
    for f in list {
        let pair = f.as_array().ok_or_else(|| missing("witness factor"))?;
        let (Some(value), Some(exponent)) = (pair.first(), pair.get(1).and_then(Value::as_str)) else {
            return Err(missing("witness factor"));
        };
        let g = native(c, &s.owner, value)?;
        let e = exponent.parse::<i64>().map_err(|_| invalid("witness exponent"))?;
        let dg = principal_divisor(c, s, curve, &g)?.divisor;
        let scaled = scale_divisor(c, s, &dg, e)?;
        total = add_divisors(c, s, &total, &scaled)?;
    }
    let n = order.to_i64().ok_or_else(|| invalid("order size"))?;
    let expected = scale_divisor(c, s, d, n)?;
    equal_divisors(c, s, &total, &expected)
}

fn torsion(v: &Value, s: &CurveSetting<'_>, curve: &AlgebraicCurve, orders: Orders<'_>) -> Res<Value> {
    let c = &mut limits();
    let d = divisor_of(c, s, orders, v)?;
    let route = field(v, "route")?.as_str().ok_or_else(|| missing("route"))?;
    let order = match route {
        "general" | "elliptic" | "genus-one" => {
            let decision = decide_torsion(c, s, curve, &d)?;
            verify_torsion(c, s, curve, &d, &decision)?;
            decision.order()
        }
        "ramified" | "balanced" | "infinity" => {
            let model = hyperelliptic_model(c, s, curve)?;
            let fits = matches!(
                (&model, route),
                (Some(Model::Ramified(_)), "ramified") | (Some(Model::Balanced(_)), "balanced" | "infinity")
            );
            let Some(model) = model.filter(|_| fits) else {
                return Ok(Value::Null);
            };
            let decision = hyper_torsion(c, s, curve, &model, &d)?;
            verify_hyper_torsion(c, s, curve, &model, &d, &decision)?;
            decision.order()
        }
        _ => return fail(Code::InvalidInput, "unknown torsion route"),
    };
    let theirs = v.get("out").and_then(|o| o.get("ok")).and_then(|ok| ok.get("witness"));
    let witness = match (&order, theirs) {
        (Some(n), Some(w)) if !matches!(w, Value::Null) => {
            if !witness_divisor(c, s, curve, &d, n, w)? {
                return fail(Code::VerificationFailed, "TypeScript's witness has another divisor");
            }
            w.clone()
        }
        _ => Value::Null,
    };
    let kind = if order.is_some() { "torsion" } else { "non-torsion" };
    Ok(obj(alloc::vec![
        ("kind", Value::Str(kind.into())),
        ("order", order.map_or(Value::Null, |n| Value::Str(n.to_string()))),
        ("witness", witness),
    ]))
}
