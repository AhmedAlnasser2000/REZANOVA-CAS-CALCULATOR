// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G11's vectors (`tests/vectors/port4-g11.jsonl` and `port4-g11r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g11.mjs` from G0's capture, the G11 referee and TypeScript's recorded solves of
//! G0's 47 saved problems): the differential and its pole coverage, the connection and Hermite's reduction, infinity,
//! the reduction to simple poles with its residues, exactness, direct, covered and split residues and their relations,
//! trace-log primitives and their derivatives, the genus-zero route and exactness on rational presentations.
//!
//! Parity compares results (owner, 2026-12-12): Rust's answer is encoded in the tool's results-only form and compared
//! with TypeScript's as text, except that a field part is compared up to a constant (the derivative of the difference
//! must vanish) and then shown as TypeScript's. A failure matches a failure of the same code (the reasons are each
//! implementation's). Where TypeScript found no genus-zero parameter, a Rust parameter (G11's smaller-field search) is
//! counted as a gain. Each vector runs without TypeScript's work limits (a different method spends differently).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::alg_base_change::base_change;
use crate::alg_basis::Scope;
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_diff_residue::{DifferentialResidues, covered_residues, differential_residues};
use crate::alg_differential::{certify_differential, integration_sources, pole_coverage};
use crate::alg_genus_zero::{ParameterKind, View, genus_zero_candidate, genus_zero_view, rational_curve_exact};
use crate::alg_geometry::{CurveGeometry, curve_geometry};
use crate::alg_hermite::{derivative, reduce_hermite};
use crate::alg_ideal::Orders;
use crate::alg_infinity::{
    InfinityOutcome, Reducer, exact_differential, reduce_differential, reduce_infinity, reducer,
};
use crate::alg_place::Place;
use crate::alg_primitive::{
    Extension, TraceLogInput, assemble_primitive, primitive, primitive_derivative, trace_log_term,
};
use crate::alg_residue_split::{residue_relations, split_residues};
use crate::algebraic::Alg;
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Limits, Res, fail};
use crate::field::Ring;
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g8::{Tally, condition_list, obj, same_answer, text, tower};
use crate::harness::port4_g9::codec::{
    enc_cpoly, enc_native, enc_number, enc_numbers, enc_scalar, native, number, q_tower,
};
use crate::harness::port4_g9::{Cache, field, image, with_curve};
use crate::harness::port4_g10::codec::{enc_divisor, enc_spec};
use crate::nf_relative::relative_field;
use crate::tower::Element;

/// G9's curves, and per curve its geometry and reducer.
#[derive(Default)]
struct Caches {
    curves: Cache,
    rest: BTreeMap<String, Box<(CurveGeometry, Reducer)>>,
    /// The adopted checks passed since the last vector.
    checked: usize,
    /// Whether the adopted checks are skipped (timing).
    skip: bool,
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g11(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut caches = Caches::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally, &mut caches)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Replays every vector, collecting each disagreement (diagnosis).
pub fn replay_report(text: &str) -> (Tally, Vec<String>) {
    let mut tally = Tally::default();
    let mut caches = Caches::default();
    let mut errors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let Ok(v) = json::parse(line, BOUNDS) else {
            errors.push(format!("vector {}: unreadable", number + 1));
            continue;
        };
        if let Err(e) = one(&v, &mut tally, &mut caches) {
            errors.push(format!(
                "vector {} ({}): {e}",
                number + 1,
                text_of(&v, "k").unwrap_or("?")
            ));
        }
    }
    (tally, errors)
}

/// Rust's answer to one vector, as text (diagnosis).
pub fn answer_text(line: &str) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut caches = Caches::default();
    match run(&v, &mut caches) {
        Ok(Some(a)) => Ok(text(&a)),
        Ok(None) => Ok(String::from("gain")),
        Err(e) => Ok(format!("failure {}: {}", e.code.name(), e.reason)),
    }
}

fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

fn one(v: &Value, tally: &mut Tally, caches: &mut Caches) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "verifier" {
        tally.verifiers += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    if out.get("rich").is_some() {
        return Err(String::from("a rich answer cannot be compared"));
    }
    let err = out.get("err").and_then(Value::as_array).map(|e| {
        let t = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        (t(0), t(1))
    });
    let outcome = run(v, caches);
    tally.checked += core::mem::take(&mut caches.checked);
    match (outcome, out.get("ok"), err) {
        // A Rust-only answer where TypeScript had none (a genus-zero parameter found by the smaller-field search).
        (Ok(None), _, _) => {
            tally.better += 1;
            Ok(())
        }
        (Ok(Some(a)), Some(ok), None) => {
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
        (Ok(Some(_)), _, Some((code, _))) if code == "resource-limit" => {
            tally.better += 1;
            Ok(())
        }
        (Ok(Some(_)), _, Some((code, reason))) => {
            Err(format!("Rust answers where TypeScript fails with {code}: {reason}"))
        }
        (Err(e), _, Some((code, _))) if matches!(e.code, Code::Resource(_)) && code == "resource-limit" => {
            tally.both_stop += 1;
            Ok(())
        }
        (Err(e), _, Some((code, _))) if e.code.name() == code => {
            tally.identical += 1;
            Ok(())
        }
        (Err(e), _, _) => Err(format!(
            "Rust fails ({e}) where TypeScript {}",
            if out.get("ok").is_some() {
                "answers"
            } else {
                "fails differently"
            }
        )),
        (Ok(Some(_)), None, None) => Err(String::from("malformed outcome")),
    }
}

fn invalid(reason: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

fn curve_key(v: &Value) -> String {
    match v.get("change") {
        Some(c) => format!("change:{}", text(c)),
        None => format!("tower:{}", v.get("tower").map(text).unwrap_or_default()),
    }
}

/// Rust's encoded answer, or `None` for a Rust-only gain.
fn run(v: &Value, caches: &mut Caches) -> Res<Option<Value>> {
    let key = curve_key(v);
    let Caches {
        curves,
        rest,
        checked,
        skip,
    } = caches;
    let checks = !*skip;
    let kind = v.get("k").and_then(Value::as_str).unwrap_or("").to_string();
    let changes = v.clone();
    with_curve(&changes, Scope::Outside, curves, &mut |s, curve, orders| {
        if !rest.contains_key(&key) {
            let c = &mut limits();
            let geometry = curve_geometry(c, s, curve)?;
            let r = reducer(c, s, curve, &geometry)?;
            rest.insert(key.clone(), Box::new((geometry, r)));
        }
        let (geometry, r) = &**rest.get(&key).ok_or_else(|| invalid("curve cache"))?;
        let answer = on_curve(v, &kind, s, curve, orders, geometry, r, checks)?;
        if checks && kind == "reduction" && answer.as_ref().is_some_and(|a| a.get("residues").is_some()) {
            *checked += 2;
        }
        Ok(answer)
    })
}

/// A term's constant extension from its base-change spec, over the vector's curve.
fn extension_from(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, spec: &Value) -> Res<Extension> {
    let constants = q_tower(field(spec, "constants")?).map_err(|e| invalid(&e))?;
    let img = image(c, s, &constants, field(spec, "embedding")?)?;
    let change = base_change(c, s, curve, &constants, &img)?;
    let relative = relative_field(c, &s.c, &change.constants.top(), &change.embedding)?;
    Ok(Extension {
        embedding: change.embedding.clone(),
        relative,
        change,
    })
}

/// The vector's trace-log terms rebuilt (TypeScript's inputs: extension, weight, unit, factors).
fn terms_of(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, v: &Value) -> Res<Vec<TraceLogInput>> {
    let mut out = Vec::new();
    for t in v
        .get("terms")
        .and_then(Value::as_array)
        .map(<[Value]>::to_vec)
        .unwrap_or_default()
    {
        let ext = Rc::new(extension_from(c, s, curve, field(&t, "change")?)?);
        let k = ext.change.constants.top();
        let weight = number(c, &k, field(&t, "weight")?)?;
        let unit = number(c, &k, field(&t, "unit")?)?;
        let target = ext.change.setting(s.rules.scope)?;
        let mut factors = Vec::new();
        for f in field(&t, "factors")?
            .as_array()
            .map(<[Value]>::to_vec)
            .unwrap_or_default()
        {
            let value = native(c, &target.owner, field(&f, "value")?)?;
            let exponent = field(&f, "exponent")?
                .as_str()
                .and_then(|x| x.parse::<i64>().ok())
                .ok_or_else(|| invalid("exponent"))?;
            factors.push((value, exponent));
        }
        drop(target);
        out.push(TraceLogInput {
            extension: ext,
            weight,
            unit,
            factors,
        });
    }
    Ok(out)
}

fn enc_primitive(c: &mut Ctx, s: &CurveSetting<'_>, v: &Value, p: &crate::alg_primitive::Primitive) -> Res<Value> {
    let specs: Vec<Value> = v
        .get("terms")
        .and_then(Value::as_array)
        .map(|ts| {
            ts.iter()
                .map(|t| t.get("change").cloned().unwrap_or(Value::Null))
                .collect()
        })
        .unwrap_or_default();
    let mut terms = Vec::with_capacity(p.terms.len());
    for (t, spec) in p.terms.iter().zip(specs) {
        let k = t.extension.change.constants.top();
        let target = t.extension.change.setting(s.rules.scope)?;
        let mut factors = Vec::with_capacity(t.factors.len());
        for f in &t.factors {
            factors.push(obj(alloc::vec![
                ("value", enc_native(c, &target.owner, &f.value)?),
                ("exponent", str_value(f.exponent)),
                ("norm", enc_native(c, &s.owner, &f.norm)?),
            ]));
        }
        terms.push(obj(alloc::vec![
            ("change", spec),
            ("weight", enc_number(c, &k, &t.weight)?),
            ("unit", enc_number(c, &k, &t.unit)?),
            ("factors", Value::Array(factors)),
        ]));
    }
    Ok(obj(alloc::vec![
        ("field", enc_native(c, &s.owner, &p.field_part)?),
        ("terms", Value::Array(terms)),
        ("conditions", conditions(c, s, &p.conditions)?),
    ]))
}

/// The up-to-a-constant comparison: TypeScript's value when d(Rust − TypeScript) = 0, Rust's otherwise.
fn up_to_constant(c: &mut Ctx, s: &CurveSetting<'_>, ours: &Alg<Element>, theirs: Option<&Value>) -> Res<Value> {
    if let Some(t) = theirs
        && let Ok(other) = native(c, &s.owner, t)
    {
        let diff = s.owner.sub(c, ours, &other)?;
        if s.owner.is_zero(&derivative(c, s, &diff)?) {
            return Ok(t.clone());
        }
    }
    enc_native(c, &s.owner, ours)
}

fn ok_field<'v>(v: &'v Value, key: &str) -> Option<&'v Value> {
    v.get("out").and_then(|o| o.get("ok")).and_then(|o| o.get(key))
}

fn spec_of(c: &mut Ctx, s: &CurveSetting<'_>, p: &Place) -> Res<Value> {
    Ok(obj(enc_spec(c, &s.c, p)?))
}

fn sorted(mut xs: Vec<Value>) -> Value {
    xs.sort_by_key(text);
    Value::Array(xs)
}

fn conditions(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[crate::alg_conditions::Condition<Element>]) -> Res<Value> {
    condition_list(c, s.owner.tower, s.owner.h, cs)
}

fn residue_data(c: &mut Ctx, s: &CurveSetting<'_>, r: &DifferentialResidues) -> Res<Value> {
    let mut entries = Vec::new();
    for e in &r.entries {
        let Some(m) = &e.minimal else { continue };
        let k = e.place.residue.top();
        entries.push(obj(alloc::vec![
            ("place", spec_of(c, s, &e.place)?),
            ("value", enc_number(c, &k, &e.value)?),
            ("minimal", enc_numbers(c, &s.c, m.coefficients())?),
        ]));
    }
    Ok(obj(alloc::vec![
        ("entries", sorted(entries)),
        ("polynomial", enc_cpoly(c, &s.c, &r.polynomial)?),
    ]))
}

fn str_value(n: impl ToString) -> Value {
    Value::Str(n.to_string())
}

#[allow(clippy::too_many_arguments)]
fn on_curve(
    v: &Value,
    kind: &str,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    _orders: Orders<'_>,
    geometry: &CurveGeometry,
    r: &Reducer,
    checks: bool,
) -> Res<Option<Value>> {
    let c = &mut limits();
    let input = |c: &mut Ctx| native(c, &s.owner, field(v, "input")?);
    let answer = match kind {
        "sources" => {
            let x = input(c)?;
            let mut returned = Vec::new();
            for r in v
                .get("returned")
                .and_then(Value::as_array)
                .map(<[Value]>::to_vec)
                .unwrap_or_default()
            {
                returned.push(native(c, &s.owner, &r)?);
            }
            let list = integration_sources(c, s, &x, &returned)?;
            let mut out = Vec::with_capacity(list.len());
            for src in &list {
                let f = s.owner.tower.field(src.level)?;
                out.push(obj(alloc::vec![
                    ("path", Value::Str(src.path.clone())),
                    ("nonzero", Value::Bool(src.nonzero)),
                    ("value", enc_native(c, &f, &src.value)?),
                ]));
            }
            Value::Array(out)
        }
        "differential" => {
            let x = input(c)?;
            let d = certify_differential(c, s, curve, geometry, &x)?;
            let divisor = match &d.divisor {
                Some(d) => enc_divisor(c, &s.c, d)?,
                None => Value::Null,
            };
            obj(alloc::vec![
                ("divisor", divisor),
                ("conditions", conditions(c, s, &d.conditions)?)
            ])
        }
        "coverage" => {
            let x = input(c)?;
            let p = pole_coverage(c, s, curve, &geometry.canonical, &x)?;
            let mut entries = Vec::with_capacity(p.entries.len());
            for e in &p.entries {
                entries.push(obj(alloc::vec![
                    ("place", spec_of(c, s, &e.place)?),
                    ("order", e.order.map(str_value).unwrap_or(Value::Null)),
                ]));
            }
            obj(alloc::vec![
                ("entries", Value::Array(entries)),
                ("conditions", conditions(c, s, &p.conditions)?)
            ])
        }
        "connection" => {
            let m = &r.connection;
            let mut rows = Vec::with_capacity(m.matrix.len());
            for row in &m.matrix {
                let mut out = Vec::with_capacity(row.len());
                for p in row {
                    out.push(enc_cpoly(c, &s.c, p)?);
                }
                rows.push(Value::Array(out));
            }
            obj(alloc::vec![
                ("e", enc_cpoly(c, &s.c, &m.denominator)?),
                ("matrix", Value::Array(rows))
            ])
        }
        "hermite" => {
            let x = input(c)?;
            let h = reduce_hermite(c, s, curve, &r.connection, &x)?;
            let mut steps = Vec::with_capacity(h.steps.len());
            for st in &h.steps {
                steps.push(obj(alloc::vec![
                    ("v", enc_cpoly(c, &s.c, &st.v)?),
                    ("m", str_value(st.multiplicity))
                ]));
            }
            obj(alloc::vec![
                ("steps", Value::Array(steps)),
                ("field", enc_native(c, &s.owner, &h.field_part)?),
                ("remainder", enc_native(c, &s.owner, &h.remainder)?),
                ("conditions", conditions(c, s, &h.conditions)?),
            ])
        }
        "infinity" => {
            let x = input(c)?;
            let p = reduce_infinity(c, s, curve, &r.normal, &x)?;
            match &p.outcome {
                InfinityOutcome::Reduced {
                    primitive, remainder, ..
                } => obj(alloc::vec![
                    ("kind", Value::Str("reduced".into())),
                    ("primitive", up_to_constant(c, s, primitive, ok_field(v, "primitive"))?),
                    ("remainder", enc_native(c, &s.owner, remainder)?),
                ]),
                InfinityOutcome::Obstructed { .. } => {
                    obj(alloc::vec![("kind", Value::Str("no-simple-pole-reduction".into()))])
                }
            }
        }
        "reduction" => {
            let x = input(c)?;
            let red = reduce_differential(c, s, curve, r, &x)?;
            match (&red.field_part, &red.remainder) {
                (Some(g), Some(h)) => {
                    let res = differential_residues(c, s, curve, &geometry.canonical.infinity, h)?;
                    // The adopted checks: residues vanish where f is regular; g's poles are exactly the bound.
                    if checks {
                        crate::alg_diff_residue::check_regular_input(c, s, curve, &x, &res)?;
                        crate::alg_infinity::check_pole_bound(&mut limits(), s, curve, geometry, &red)?;
                    }
                    obj(alloc::vec![
                        ("kind", Value::Str("simple-poles".into())),
                        ("field", up_to_constant(c, s, g, ok_field(v, "field"))?),
                        ("remainder", enc_native(c, &s.owner, h)?),
                        ("residues", residue_data(c, s, &res)?),
                    ])
                }
                _ => obj(alloc::vec![
                    ("kind", Value::Str("infinity-unsolved".into())),
                    ("field", enc_native(c, &s.owner, &red.hermite.field_part)?),
                ]),
            }
        }
        "exact" => {
            let x = input(c)?;
            let e = exact_differential(c, s, curve, r, &x)?;
            match &e.primitive {
                Some(g) => obj(alloc::vec![
                    ("kind", Value::Str("primitive".into())),
                    ("primitive", up_to_constant(c, s, g, ok_field(v, "primitive"))?),
                ]),
                None => obj(alloc::vec![
                    ("kind", Value::Str("no-field-primitive".into())),
                    ("primitive", Value::Null)
                ]),
            }
        }
        "residues" => {
            let x = input(c)?;
            let res = differential_residues(c, s, curve, &geometry.canonical.infinity, &x)?;
            residue_data(c, s, &res)?
        }
        "covered" => {
            let x = input(c)?;
            let p = pole_coverage(c, s, curve, &geometry.canonical, &x)?;
            let res = covered_residues(c, s, curve, &p)?;
            residue_data(c, s, &res)?
        }
        "split" | "relations" => {
            let x = input(c)?;
            let original = differential_residues(c, s, curve, &geometry.canonical.infinity, &x)?;
            let split = split_residues(c, s, curve, s.rules.scope, &original)?;
            let target = split.splitting.target.top();
            split.with_active(s, curve, s.rules.scope, &mut |t, _| {
                if kind == "split" {
                    let mut entries = Vec::new();
                    for (e, i) in split.residues.entries.iter().zip(&split.indices) {
                        let Some(i) = i else { continue };
                        let k = e.place.residue.top();
                        entries.push(obj(alloc::vec![
                            ("place", obj(enc_spec(c, &t.c, &e.place)?)),
                            ("value", enc_number(c, &k, &e.value)?),
                            ("index", Value::Int(*i as i64)),
                        ]));
                    }
                    Ok(obj(alloc::vec![
                        ("identity", Value::Bool(split.change.is_none())),
                        ("constants", tower(c, &split.splitting.target)?),
                        ("roots", enc_numbers(c, &target, &split.splitting.roots)?),
                        ("entries", sorted(entries)),
                    ]))
                } else {
                    let rel = residue_relations(c, t, &split)?;
                    let basis: Vec<_> = rel.basis_indices.iter().map(|&i| split.values[i].clone()).collect();
                    let mut divisors = Vec::with_capacity(rel.divisors.len());
                    for d in &rel.divisors {
                        let mut es = Vec::with_capacity(d.entries.len());
                        for e in &d.entries {
                            es.push(obj(alloc::vec![
                                ("place", obj(enc_spec(c, &t.c, &e.place)?)),
                                ("coefficient", str_value(e.coefficient)),
                            ]));
                        }
                        divisors.push(sorted(es));
                    }
                    Ok(obj(alloc::vec![
                        ("rank", Value::Int(rel.basis_indices.len() as i64)),
                        ("basis", enc_numbers(c, &target, &basis)?),
                        ("denominator", Value::Str(crate::integer::itext(c, &rel.denominator)?)),
                        ("divisors", Value::Array(divisors)),
                    ]))
                }
            })?
        }
        "parameter" => {
            let view = genus_zero_view(c, s, curve, &geometry.canonical)?;
            let theirs = v.get("out").and_then(|o| o.get("ok"));
            match (view, theirs) {
                (None, _) => Value::Null,
                (Some(View::Native(p)), Some(t)) if !matches!(t, Value::Null) && p.kind == ParameterKind::DegreeOne => {
                    let place = p
                        .divisor
                        .entries
                        .first()
                        .map(|e| e.place.clone())
                        .ok_or_else(|| invalid("parameter place"))?;
                    let mut basis = Vec::with_capacity(p.basis_images.len());
                    for b in &p.basis_images {
                        basis.push(enc_scalar(c, &s.c, b)?);
                    }
                    obj(alloc::vec![
                        ("place", spec_of(c, s, &place)?),
                        ("parameter", enc_native(c, &s.owner, &p.parameter)?),
                        ("x", enc_scalar(c, &s.c, &p.x_image)?),
                        ("basis", Value::Array(basis)),
                    ])
                }
                (Some(_), Some(Value::Null)) => return Ok(None),
                (Some(_), _) => {
                    return fail(
                        Code::VerificationFailed,
                        "genus-zero parameter differs from TypeScript's",
                    );
                }
            }
        }
        "constant-parameter" => {
            let view = genus_zero_view(c, s, curve, &geometry.canonical)?;
            let theirs = v
                .get("out")
                .and_then(|o| o.get("ok"))
                .and_then(|o| o.get("kind"))
                .and_then(Value::as_str);
            match (view, theirs) {
                (None, _) => Value::Null,
                (Some(View::Native(_)), Some("native")) => obj(alloc::vec![("kind", Value::Str("native".into()))]),
                (Some(View::Extended { .. }), Some("constant-extension")) => {
                    obj(alloc::vec![("kind", Value::Str("constant-extension".into()))])
                }
                (Some(View::Native(_)), Some("constant-extension")) => return Ok(None),
                (Some(_), _) => obj(alloc::vec![("kind", Value::Str("constant-extension".into()))]),
            }
        }
        "candidate" => {
            let x = input(c)?;
            match genus_zero_candidate(c, s, curve, &geometry.canonical, r, &x)? {
                None => Value::Null,
                Some(e) => obj(alloc::vec![
                    ("kind", Value::Str("elementary".into())),
                    (
                        "field",
                        up_to_constant(c, s, &e.primitive.field_part, ok_field(v, "field"))?
                    ),
                ]),
            }
        }
        "rational-exact" => {
            let x = input(c)?;
            match rational_curve_exact(c, s, curve, &x)? {
                None => Value::Null,
                Some(e) => match &e.primitive {
                    Some(g) => obj(alloc::vec![
                        ("kind", Value::Str("primitive".into())),
                        ("primitive", enc_native(c, &s.owner, g)?),
                    ]),
                    None => obj(alloc::vec![
                        ("kind", Value::Str("no-field-primitive".into())),
                        ("primitive", Value::Null)
                    ]),
                },
            }
        }
        "primitive" | "assemble" | "derivative" => {
            let g = native(c, &s.owner, field(v, "field")?)?;
            let inputs = terms_of(c, s, curve, v)?;
            let p = if kind == "primitive" {
                primitive(c, s, curve, &g, &inputs)?
            } else {
                let mut terms = Vec::with_capacity(inputs.len());
                for (i, t) in inputs.iter().enumerate() {
                    terms.push(trace_log_term(c, s, curve, t, i)?);
                }
                assemble_primitive(c, s, &g, terms)?
            };
            if kind == "derivative" {
                let d = primitive_derivative(c, s, curve, &p)?;
                obj(alloc::vec![("derivative", enc_native(c, &s.owner, &d)?)])
            } else {
                enc_primitive(c, s, v, &p)?
            }
        }
        other => return fail(Code::InvalidInput, &format!("unknown G11 kind {other}")),
    };
    Ok(Some(answer))
}

// ---- Decision 11's measurement: the genus-zero route on given inputs. ----

/// The route's figures: seconds (first run, best of three more), log terms, the largest constant extension degree,
/// the answer's encoded size in bytes.
#[derive(Clone, Debug)]
pub struct RouteFigures {
    /// The first run's seconds.
    pub cold: f64,
    /// The best of three further runs.
    pub best: f64,
    /// The number of trace-log terms.
    pub terms: usize,
    /// The largest \[C′ : C\] among them.
    pub degree: usize,
    /// The answer's encoded size.
    pub bytes: usize,
}

fn element_of(c: &mut Ctx, s: &CurveSetting<'_>, v: &Value) -> Res<Alg<Element>> {
    let coefficients = v.as_array().ok_or_else(|| invalid("element"))?;
    let y = s.owner.generator(c)?;
    let mut out = s.owner.zero();
    for coefficient in coefficients.iter().rev() {
        out = s.owner.mul(c, &out, &y)?;
        let k = native(c, &s.owner, &Value::Array(alloc::vec![coefficient.clone()]))?;
        out = s.owner.add(c, &out, &k)?;
    }
    Ok(out)
}

fn figures_of(
    c: &mut Ctx,
    s: &CurveSetting<'_>,
    p: &crate::alg_primitive::Primitive,
    cold: f64,
    best: f64,
) -> Res<RouteFigures> {
    let mut bytes = text(&enc_native(c, &s.owner, &p.field_part)?).len();
    let mut degree = 1;
    for t in &p.terms {
        degree = degree.max(t.extension.degree());
        let k = t.extension.change.constants.top();
        bytes += text(&enc_number(c, &k, &t.weight)?).len();
        let target = t.extension.change.setting(s.rules.scope)?;
        for f in &t.factors {
            bytes += text(&enc_native(c, &target.owner, &f.value)?).len();
        }
    }
    Ok(RouteFigures {
        cold,
        best,
        terms: p.terms.len(),
        degree,
        bytes,
    })
}

/// The genus-zero route (owner decision 11) on one input `{name, tower, num, den}` (f = num/den), checked by
/// differentiation; `now` is the caller's clock.
pub fn measure_genus_zero(line: &str, now: &dyn Fn() -> f64) -> R<RouteFigures> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut caches = Caches::default();
    let key = curve_key(&v);
    let Caches { curves, rest, .. } = &mut caches;
    with_curve(&v, Scope::Outside, curves, &mut |s, curve, _| {
        let c = &mut limits();
        if !rest.contains_key(&key) {
            let geometry = curve_geometry(c, s, curve)?;
            let r = reducer(c, s, curve, &geometry)?;
            rest.insert(key.clone(), Box::new((geometry, r)));
        }
        let (geometry, r) = &**rest.get(&key).ok_or_else(|| invalid("curve cache"))?;
        let num = element_of(c, s, field(&v, "num")?)?;
        let den = element_of(c, s, field(&v, "den")?)?;
        let f = crate::field::IntegralDomain::exact_divide(&s.owner, c, &num, &den)?;
        let once = |c: &mut Ctx| -> Res<crate::alg_primitive::Primitive> {
            let e = genus_zero_candidate(c, s, curve, &geometry.canonical, r, &f)?;
            e.map(|e| e.primitive).ok_or_else(|| invalid("not genus zero"))
        };
        let start = now();
        let p = once(&mut limits())?;
        let cold = now() - start;
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = now();
            once(&mut limits())?;
            best = best.min(now() - start);
        }
        figures_of(&mut limits(), s, &p, cold, best)
    })
    .map_err(|e| format!("{}: {}", e.code.name(), e.reason))
}

/// Rust's times for one vector by the caller's clock: the first run (its curve certified on the way) and the best of
/// three more on the certified curve (measurement, outside the checks' counts).
pub fn time_line(line: &str, now: &dyn Fn() -> f64) -> R<(f64, f64)> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut caches = Caches {
        skip: true,
        ..Caches::default()
    };
    let start = now();
    let _ = run(&v, &mut caches);
    let cold = now() - start;
    let mut best = f64::MAX;
    for _ in 0..3 {
        let start = now();
        let _ = run(&v, &mut caches);
        best = best.min(now() - start);
    }
    Ok((cold, best))
}

/// The outside reviews' cases checked in Rust against their exact answers (cases TypeScript is not asked):
/// `{name, tower, num, den, expect, genus_zero}`, f = num/den. The classification: no reduction to simple poles
/// (`unsolved`), f = 0 (`zero`), exact (`exact`), simple poles with a nonzero residue (`logs`), or a nonzero
/// holomorphic remainder (`holomorphic`, not elementary); on genus zero the candidate must be elementary (checked by
/// differentiation inside).
pub fn review_case(line: &str) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut caches = Caches::default();
    let key = curve_key(&v);
    let Caches { curves, rest, .. } = &mut caches;
    with_curve(&v, Scope::Outside, curves, &mut |s, curve, _| {
        let c = &mut limits();
        if !rest.contains_key(&key) {
            let geometry = curve_geometry(c, s, curve)?;
            let r = reducer(c, s, curve, &geometry)?;
            rest.insert(key.clone(), Box::new((geometry, r)));
        }
        let (geometry, r) = &**rest.get(&key).ok_or_else(|| invalid("curve cache"))?;
        let num = element_of(c, s, field(&v, "num")?)?;
        let den = element_of(c, s, field(&v, "den")?)?;
        let f = crate::field::IntegralDomain::exact_divide(&s.owner, c, &num, &den)?;
        let red = reduce_differential(c, s, curve, r, &f)?;
        let class = match &red.remainder {
            None => "unsolved",
            Some(_) if s.owner.is_zero(&f) => "zero",
            Some(h) if s.owner.is_zero(h) => "exact",
            Some(h) => {
                let res = differential_residues(c, s, curve, &geometry.canonical.infinity, h)?;
                crate::alg_diff_residue::check_regular_input(c, s, curve, &f, &res)?;
                crate::alg_infinity::check_pole_bound(&mut limits(), s, curve, geometry, &red)?;
                if res.entries.iter().any(|e| e.minimal.is_some()) {
                    "logs"
                } else {
                    "holomorphic"
                }
            }
        };
        let mut out = String::from(class);
        if v.get("genus_zero") == Some(&Value::Bool(true)) {
            let e = genus_zero_candidate(c, s, curve, &geometry.canonical, r, &f)?;
            out.push_str(if e.is_some() { " elementary" } else { " no-candidate" });
        }
        Ok(out)
    })
    .map_err(|e| format!("{}: {}", e.code.name(), e.reason))
}
