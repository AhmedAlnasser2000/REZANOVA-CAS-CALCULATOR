// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G17: the canonical records of Rust's algebraic decisions (`tests/vectors/records-alg.jsonl`; owner decisions
//! G17-1 to G17-4 of 2026-12-15). Rust's answers are frozen here; correctness rests on the proofs replay checks and on
//! this canon (TypeScript's recorded answers were compared gate by gate).
//!
//! **The problems:** every algebraic decision on record: the distinct problems of G13's vector files (G0's capture,
//! the G13 referee and TypeScript's recorded solves), G13's named test integrals, and G16's six review vectors.
//!
//! **A record** (one line, one problem): its case and source, its curve (`tower`) and integrand (`input`), Rust's
//! decision (kind, reason, the answer's field part and its number of log terms) and its proof (kind 11 or 12, the
//! length and FNV-1a 64 digest of its bytes). The proof bytes are rebuilt, exported, replayed with every producer
//! refused and re-encoded to themselves, not stored.
//!
//! [`canon_port4_g17`] writes the records from problem lines (duplicates of a problem dropped, by its proof's problem:
//! the tower's relations and the integrand); [`replay_port4_g17`] recomputes every record and requires it unchanged.
//! Its summary (problems, elementary, not elementary, and the digest of every line) is pinned in
//! `records-digest.txt` (`port4-g17`), natively and from both WebAssembly builds (`rint_vectors` kind 53).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_certificate::{AlgebraicProblem, problem, prove};
use crate::alg_decision::{decide, summary, verify_decision};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Limits, Res, demand};
use crate::harness::R;
use crate::harness::port4_g2a::BOUNDS;
use crate::harness::port4_g8::{obj, text};
use crate::harness::port4_g9::codec::{enc_native, native};
use crate::harness::port4_g9::{Cache, field, with_curve};
use crate::proof::DEFAULT_BOUNDS;
use crate::proof::algebraic::{encode_algebraic, export_algebraic, replay_algebraic};

/// 2⁴⁰ work and allocation units (owner decision G17-5: G16's two linked S₄ factors use about 7.9·10¹⁰, four times
/// the referee's 2·10¹⁰; the app's own budget is set at wiring).
fn limits() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// FNV-1a over 64 bits.
fn fnv(state: u64, bytes: &[u8]) -> u64 {
    let mut h = state;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;

fn hex(h: u64) -> String {
    format!("{h:016x}")
}

/// One problem's record fields (decision and proof) and its problem, recomputed.
fn record(v: &Value, cache: &mut Cache) -> Res<(Value, AlgebraicProblem)> {
    with_curve(v, Scope::Outside, cache, &mut |s, curve, _| {
        let c = &mut limits();
        let geometry = curve_geometry(c, s, curve)?;
        let r = reducer(c, s, curve, &geometry)?;
        let input = native(c, &s.owner, field(v, "input")?)?;
        let decision = decide(c, s, curve, &geometry, &r, &input)?;
        verify_decision(c, s, curve, &geometry, &r, &input, &decision)?;
        let (kind, reason) = decision.kind();
        let (field_part, terms) = match summary(&decision) {
            Some((g, n)) => (enc_native(c, &s.owner, &g)?, n),
            None => (Value::Null, 0),
        };
        let proof = prove(c, s, curve, &geometry, &r, &input, &decision.decision)?;
        let question = problem(&proof);
        let bytes = export_algebraic(c, &question, &proof)?;
        let back = replay_algebraic(&mut limits(), &question, &bytes, DEFAULT_BOUNDS)?;
        demand(
            encode_algebraic(c, &back)? == bytes,
            Code::VerificationFailed,
            "a replayed proof re-encodes to its bytes",
        )?;
        let proof_kind = if kind == "elementary" { 11 } else { 12 };
        let fields = obj(alloc::vec![
            ("kind", Value::Str(kind.into())),
            ("reason", reason.map_or(Value::Null, |x| Value::Str(x.into()))),
            ("field", field_part),
            ("terms", Value::Int(terms as i64)),
            (
                "proof",
                obj(alloc::vec![
                    ("kind", Value::Int(proof_kind)),
                    ("bytes", Value::Int(bytes.len() as i64)),
                    ("fnv1a64", Value::Str(hex(fnv(FNV_START, &bytes)))),
                ]),
            ),
        ]);
        Ok((fields, question))
    })
}

fn line_of(case: &str, source: &str, v: &Value, fields: &Value) -> R<String> {
    let mut entries = alloc::vec![
        ("case", Value::Str(case.into())),
        ("source", Value::Str(source.into())),
        ("tower", field(v, "tower").map_err(|e| e.reason)?.clone()),
        ("input", field(v, "input").map_err(|e| e.reason)?.clone()),
    ];
    for key in ["kind", "reason", "field", "terms", "proof"] {
        entries.push((key, fields.get(key).cloned().unwrap_or(Value::Null)));
    }
    Ok(text(&obj(entries)))
}

/// The canonical records of problem lines (each with `tower` and `input`; `case` and `source` kept when present, else
/// `source` given here and the line number), one per distinct problem, in first-appearance order.
pub fn canon_port4_g17(problems: &[(&str, &str)]) -> R<String> {
    let mut out = String::new();
    let mut seen: Vec<AlgebraicProblem> = Vec::new();
    let mut cache = Cache::default();
    for (source, lines) in problems {
        for (number, line) in lines.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let v = json::parse(line, BOUNDS).map_err(|e| format!("{source} {}: {e}", number + 1))?;
            if v.get("k").and_then(Value::as_str) == Some("verifier") {
                continue;
            }
            let (fields, question) =
                record(&v, &mut cache).map_err(|e| format!("{source} {}: {}", number + 1, e.reason))?;
            if seen.contains(&question) {
                continue;
            }
            seen.push(question);
            let case = v
                .get("case")
                .and_then(Value::as_str)
                .map_or_else(|| format!("{source}:{}", number + 1), String::from);
            let src = v.get("source").and_then(Value::as_str).unwrap_or(source);
            out.push_str(&line_of(&case, src, &v, &fields)?);
            out.push('\n');
        }
    }
    Ok(out)
}

/// Recomputes one record and requires it unchanged; its problem and whether it is elementary.
fn check_record(number: usize, line: &str, cache: &mut Cache) -> R<(AlgebraicProblem, bool)> {
    let v = json::parse(line, BOUNDS).map_err(|e| format!("record {}: {e}", number + 1))?;
    let case = v.get("case").and_then(Value::as_str).unwrap_or("?");
    let source = v.get("source").and_then(Value::as_str).unwrap_or("?");
    let (fields, question) = record(&v, cache).map_err(|e| format!("record {} ({case}): {}", number + 1, e.reason))?;
    let expected = line_of(case, source, &v, &fields)?;
    if expected != line {
        return Err(format!(
            "record {} ({case}) changed: now {}",
            number + 1,
            &expected[..expected.len().min(600)]
        ));
    }
    Ok((
        question,
        fields.get("kind").and_then(Value::as_str) == Some("elementary"),
    ))
}

/// The canon's summary from its text alone (no recomputation): problems, elementary, not elementary, and the FNV-1a
/// 64 digest of every line; each problem (its tower and integrand) appearing once.
pub fn summary_port4_g17(canon: &str) -> R<String> {
    let (mut elementary, mut not_elementary) = (0usize, 0usize);
    let mut digest = FNV_START;
    let mut problems: Vec<String> = Vec::new();
    for (number, line) in canon.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("record {}: {e}", number + 1))?;
        let key = format!(
            "{}|{}",
            text(field(&v, "tower").map_err(|e| e.reason)?),
            text(field(&v, "input").map_err(|e| e.reason)?)
        );
        if problems.contains(&key) {
            return Err(format!("record {}: a repeated problem", number + 1));
        }
        problems.push(key);
        match v.get("kind").and_then(Value::as_str) {
            Some("elementary") => elementary += 1,
            _ => not_elementary += 1,
        }
        digest = fnv(digest, line.as_bytes());
        digest = fnv(digest, b"\n");
    }
    Ok(format!(
        "{} {elementary} {not_elementary} {}",
        problems.len(),
        hex(digest)
    ))
}

/// Recomputes the records numbered `part` modulo `parts` (from zero) and requires them unchanged; their count (the
/// native test runs the parts in parallel threads).
pub fn check_records_port4_g17(canon: &str, part: usize, parts: usize) -> R<usize> {
    let mut cache = Cache::default();
    let mut count = 0;
    for (number, line) in canon.lines().enumerate() {
        if number % parts.max(1) != part {
            continue;
        }
        check_record(number, line, &mut cache)?;
        count += 1;
    }
    Ok(count)
}

/// Recomputes every record of the canon and requires it unchanged, each problem once; the summary (problems,
/// elementary, not elementary, and the FNV-1a 64 digest of every line).
pub fn replay_port4_g17(canon: &str) -> R<String> {
    let mut cache = Cache::default();
    let mut seen: Vec<AlgebraicProblem> = Vec::new();
    for (number, line) in canon.lines().enumerate() {
        let (question, _) = check_record(number, line, &mut cache)?;
        if seen.contains(&question) {
            return Err(format!("record {}: a repeated problem", number + 1));
        }
        seen.push(question);
    }
    summary_port4_g17(canon)
}
