// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G13's vectors (`tests/vectors/port4-g13.jsonl` and `port4-g13r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g13.mjs` from G0's capture, the G13 referee and TypeScript's recorded solves of
//! G0's 47 saved problems): the algebraic decision through TypeScript's three entry points (legacy, geometric, lazy),
//! each compared with Rust's one decision (owner decision 1, 2026-12-12).
//!
//! Parity compares results (owner, 2026-12-12): the kind, the reason, and an elementary answer's field part up to a
//! constant (the derivative of the difference must vanish; it is then shown as TypeScript's). With both answers
//! differentiating back to the integrand (Rust's checked here by its verifier, TypeScript's by its own), the whole
//! antiderivatives agree up to a constant. Every Rust answer is checked by Rust's verifier. A failure matches a
//! failure of the same code; a TypeScript stop on a limit where Rust answers counts as better.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};

use crate::alg_basis::Scope;
use crate::alg_decision::{AlgebraicDecision, decide, summary, verify_decision};
use crate::alg_geometry::{CurveGeometry, curve_geometry};
use crate::alg_hermite::derivative;
use crate::alg_infinity::{Reducer, reducer};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Limits, Res};
use crate::field::Ring;
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g8::{Tally, obj, same_answer, text};
use crate::harness::port4_g9::codec::{enc_native, native};
use crate::harness::port4_g9::{Cache, field, with_curve};

/// G9's curves, and per curve its geometry and reducer.
#[derive(Default)]
struct Caches {
    curves: Cache,
    rest: BTreeMap<String, Box<(CurveGeometry, Reducer)>>,
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g13(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut caches = Caches::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally, &mut caches)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Rust's answer to one vector, as text (diagnosis and timing).
pub fn answer_text(line: &str) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let mut caches = Caches::default();
    match run(&v, &mut caches) {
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

fn one(v: &Value, tally: &mut Tally, caches: &mut Caches) -> R<()> {
    let out = v.get("out").ok_or("no out")?;
    if out.get("rich").is_some() {
        return Err(String::from("a rich answer cannot be compared"));
    }
    let err = out.get("err").and_then(Value::as_array).map(|e| {
        let t = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        (t(0), t(1))
    });
    let outcome = run(v, caches);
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
        (Err(e), _, Some((code, _))) if matches!(e.code, Code::Resource(_)) && code == "resource-limit" => {
            tally.both_stop += 1;
            Ok(())
        }
        (Err(e), _, Some((code, _))) if e.code.name() == code => {
            tally.identical += 1;
            Ok(())
        }
        (Err(e), _, _) => Err(format!("Rust fails ({e})")),
        (Ok(_), None, None) => Err(String::from("malformed outcome")),
    }
}

fn str_or_null(s: Option<&str>) -> Value {
    s.map_or(Value::Null, |x| Value::Str(x.into()))
}

/// Rust's decision, verified and encoded; the field part shown as TypeScript's when they differ by a constant.
fn run(v: &Value, caches: &mut Caches) -> Res<Value> {
    let key = text(field(v, "tower")?);
    let Caches { curves, rest } = caches;
    with_curve(v, Scope::Outside, curves, &mut |s, curve, _| {
        let c = &mut limits();
        if !rest.contains_key(&key) {
            let geometry = curve_geometry(c, s, curve)?;
            let r = reducer(c, s, curve, &geometry)?;
            rest.insert(key.clone(), Box::new((geometry, r)));
        }
        let (geometry, r) = &**rest.get(&key).ok_or_else(|| crate::execution::Error {
            code: Code::InvalidInput,
            reason: "curve cache".into(),
        })?;
        let input = native(c, &s.owner, field(v, "input")?)?;
        let proof: AlgebraicDecision = decide(c, s, curve, geometry, r, &input)?;
        verify_decision(c, s, curve, geometry, r, &input, &proof)?;
        let (kind, reason) = proof.kind();
        let theirs = v.get("out").and_then(|o| o.get("ok")).and_then(|o| o.get("field"));
        let shown = match summary(&proof) {
            Some((g, _)) => {
                let mut shown = enc_native(c, &s.owner, &g)?;
                if let Some(t) = theirs
                    && !matches!(t, Value::Null)
                    && let Ok(other) = native(c, &s.owner, t)
                {
                    let diff = s.owner.sub(c, &g, &other)?;
                    if s.owner.is_zero(&derivative(c, s, &diff)?) {
                        shown = t.clone();
                    }
                }
                shown
            }
            None => Value::Null,
        };
        Ok(obj(alloc::vec![
            ("kind", Value::Str(kind.into())),
            ("reason", str_or_null(reason)),
            ("field", shown),
        ]))
    })
}
