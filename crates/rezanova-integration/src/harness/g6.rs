// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G6's canonical answer records of tower integrals (`tools/integration-port/records-tower.ts`; PORT-DESIGN1 §5;
//! owner decisions 2026-12-09: tower problems stay in the tests). For each case of the tower corpus, Rust forms the
//! integrand, decides it and verifies the decision under the product's limits (`contract::DEFAULT_LIMITS`), and writes
//! the record TypeScript wrote, byte for byte: the verdict (`elementary`, `non-elementary`, `refused` with the refused
//! level's height, or `error` with the code), then for a decision the integrand, the stage, the obstruction, each
//! level's kind and obstruction from the top, the antiderivative and the conditions with their categories and paths.
//!
//! Where TypeScript stopped (its app limits, its 3-minute ceiling, or a crash), Rust's answer is kept as better; Rust
//! may never stop where TypeScript answered. Every answer is also exported as a proof (kind 5 or 6) and replayed.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::g4a::by_route;
use super::{R, ctx, err, q};
use crate::contract::DEFAULT_LIMITS;
use crate::execution::{Code, Ctx, Res, fail};
use crate::poly::Poly;
use crate::proof::tower::{TowerAnswer, TowerProblem, TowerProof, constructions, export_tower, replay_tower};
use crate::proof::tree::TREE_BOUNDS;
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_admission::CertifiedTower;
use crate::tower_conditions::listed;
use crate::tower_decision::{DecisionKind, Stage, TranscendentalDecision, integrate_transcendental};
use crate::tower_decision_check::{compact_elementary, compact_negative, verify_transcendental_decision};
use crate::tower_field::{from_level, level_field};

/// TypeScript prints at most this many conditions, then `many`.
const MANY: usize = 5000;
const HEAD: &str = "{\"contract\":\"rezanova-integration/tower-result\",\"version\":1";

/// A JSON string (the record's strings hold no quote or backslash).
fn s(x: &str) -> R<String> {
    if x.contains(['"', '\\']) {
        return Err(format!("a quote or backslash in {x}"));
    }
    Ok(format!("\"{x}\""))
}
fn list(xs: Vec<String>) -> String {
    format!("[{}]", xs.join(","))
}
fn strings(xs: &[String]) -> R<String> {
    Ok(list(xs.iter().map(|x| s(x)).collect::<R<Vec<_>>>()?))
}
fn rationals(p: &Poly<Rational>) -> R<String> {
    strings(&p.coefficients().iter().map(q).collect::<Vec<_>>())
}

/// The integrand: flat text, or `d:y` / `d:y&u&c` for y′ / y′ + c·u′/u.
fn integrand(c: &mut Ctx, t: &Tower, h: usize, text: &str) -> Res<Element> {
    let Some(spec) = text.strip_prefix("d:") else {
        return t.parse(c, h, text);
    };
    let parts: Vec<&str> = spec.split('&').collect();
    let y = t.parse(c, h, parts[0])?;
    let dy = t.derive(c, h, &y)?;
    if parts.len() == 1 {
        return Ok(dy);
    }
    let u = t.parse(c, h, parts[1])?;
    let du = t.derive(c, h, &u)?;
    let weight = parts.get(2).copied().unwrap_or("1");
    let number = |x: &str| -> Res<BigInt> {
        x.parse::<BigInt>()
            .or_else(|_| fail(Code::InvalidInput, "integrand weight"))
    };
    let v = match weight.split_once('/') {
        None => Rational::integer(number(weight)?),
        Some((n, d)) => Rational::new(c, &number(n)?, &number(d)?)?,
    };
    let cv = t.rational(c, h, &v)?;
    let log = t.div(c, h, &du, &u)?;
    let scaled = t.mul(c, h, &cv, &log)?;
    t.add(c, h, &dy, &scaled)
}

/// A decision's record.
fn decided(c: &mut Ctx, t: &Tower, h: usize, input: &Element, d: &TranscendentalDecision) -> R<String> {
    let top = d.top().map_err(err)?;
    let kind = |k: DecisionKind| match k {
        DecisionKind::Elementary => "elementary",
        DecisionKind::NonElementary => "non-elementary",
    };
    let stage = match top.stage {
        Stage::Rational => "rational",
        Stage::Logarithmic => "logarithmic",
        Stage::Exponential => "exponential",
    };
    let obstruction = top.obstruction.as_ref().map_or(String::from("null"), |o| {
        let index = o.index.map_or(String::from("null"), |i| i.to_string());
        format!(
            "{{\"kind\":\"{}\",\"index\":{index},\"level\":{}}}",
            o.kind.name(),
            o.level
        )
    });
    let levels = d
        .levels
        .iter()
        .map(|l| {
            let o = l
                .obstruction
                .as_ref()
                .map_or(String::from("null"), |o| format!("\"{}\"", o.kind.name()));
            format!("{{\"kind\":\"{}\",\"obstruction\":{o}}}", kind(l.kind))
        })
        .collect();
    let field = level_field(t, h).map_err(err)?;
    let antiderivative = match &top.primitive {
        None => String::from("null"),
        Some(p) => {
            let v = from_level(c, &field, &p.field_part).map_err(err)?;
            let mut logs = Vec::with_capacity(p.terms.len());
            for term in &p.terms {
                let mut argument = Vec::with_capacity(term.argument.coefficients().len());
                for a in term.argument.coefficients() {
                    let e = from_level(c, &field, a).map_err(err)?;
                    argument.push(t.text(c, &e).map_err(err)?);
                }
                let norm = from_level(c, &field, &term.norm).map_err(err)?;
                logs.push(format!(
                    "{{\"modulus\":{},\"weight\":{},\"argument\":{},\"norm\":{}}}",
                    rationals(&term.modulus)?,
                    rationals(&term.weight)?,
                    strings(&argument)?,
                    s(&t.text(c, &norm).map_err(err)?)?
                ));
            }
            format!(
                "{{\"field\":{},\"logs\":{}}}",
                s(&t.text(c, &v).map_err(err)?)?,
                list(logs)
            )
        }
    };
    let conditions = match listed(c, &top.conditions, MANY) {
        Err(_) => String::from("\"many\""),
        Ok(entries) => {
            let mut out = Vec::with_capacity(entries.len());
            for e in entries {
                out.push(format!(
                    "{{\"category\":{},\"path\":{},\"value\":{}}}",
                    s(e.category.name())?,
                    s(&e.path)?,
                    s(&t.text(c, &e.value).map_err(err)?)?
                ));
            }
            list(out)
        }
    };
    Ok(format!(
        "{HEAD},\"outcome\":\"{}\",\"integrand\":{},\"stage\":\"{stage}\",\"obstruction\":{obstruction},\"levels\":{},\"antiderivative\":{antiderivative},\"conditions\":{conditions}}}",
        kind(top.kind),
        s(&t.text(c, input).map_err(err)?)?,
        list(levels)
    ))
}

/// How a case compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The records are identical.
    Same,
    /// TypeScript stopped (its limits, its ceiling or a crash) and Rust answered.
    Better,
    /// Both stopped.
    BothStopped,
}

/// One case's measurements: the name, how it compares, Rust's time (the clock's units), Rust's work and allocation,
/// and its proof's size and replay time (zero without one).
#[derive(Clone, Debug)]
pub struct CaseStat {
    /// The case.
    pub name: String,
    /// How it compares.
    pub class: Class,
    /// Rust's record.
    pub record: String,
    /// Forming, deciding and verifying.
    pub time: u64,
    /// Work used.
    pub work: u64,
    /// Allocation used.
    pub allocation: u64,
    /// The proof's bytes.
    pub proof: usize,
    /// The proof's replay time.
    pub replay: u64,
}

/// Whether a TypeScript record is a stop rather than an answer or a typed refusal of the input.
fn stopped(record: &str) -> bool {
    record == "stop:ceiling"
        || record.contains("\"outcome\":\"error\",\"code\":\"resource-limit\"")
        || record.contains("\"outcome\":\"error\",\"code\":\"crash\"")
}

/// One case: Rust's record and measurements.
fn run(f: &[&str], clock: &dyn Fn() -> u64) -> R<(String, u64, crate::execution::Usage, usize, u64)> {
    let (h, tags, args, text) = (f[0].parse::<usize>().map_err(|_| "height")?, f[1], f[2], f[3]);
    let built = &mut ctx();
    let certified: CertifiedTower = match by_route(built, tags, args)? {
        Ok(t) => t,
        Err(level) => {
            let record = format!("{HEAD},\"outcome\":\"refused\",\"level\":{level}}}");
            return Ok((record, 0, crate::execution::Usage::default(), 0, 0));
        }
    };
    let t = certified.tower().clone();
    let c = &mut Ctx::new(DEFAULT_LIMITS);
    let start = clock();
    let outcome = (|| -> Res<(Element, TranscendentalDecision)> {
        let input = integrand(c, &t, h, text)?;
        let d = integrate_transcendental(c, &certified, &input)?;
        verify_transcendental_decision(c, &certified, &input, &d)?;
        Ok((input, d))
    })();
    let time = clock() - start;
    let usage = c.usage();
    let (input, d) = match outcome {
        Ok(x) => x,
        Err(e) => {
            return Ok((
                format!("{HEAD},\"outcome\":\"error\",\"code\":\"{}\"}}", e.code.name()),
                time,
                usage,
                0,
                0,
            ));
        }
    };
    let record = decided(&mut ctx(), &t, h, &input, &d)?;
    // The proof: exported, then replayed in a fresh context against the problem stated apart.
    let p = &mut ctx();
    let answer = if d.top().map_err(err)?.kind == DecisionKind::Elementary {
        TowerAnswer::Elementary(Box::new(compact_elementary(p, &certified, &d).map_err(err)?))
    } else {
        TowerAnswer::NonElementary(compact_negative(p, &certified, &d).map_err(err)?)
    };
    let problem = TowerProblem {
        constructions: constructions(p, &certified).map_err(err)?,
        input: input.clone(),
    };
    let proof = TowerProof {
        tower: certified.clone(),
        input,
        answer,
    };
    let bytes = export_tower(p, &problem, &proof).map_err(err)?;
    let start = clock();
    let back = replay_tower(&mut ctx(), &problem, &bytes, TREE_BOUNDS).map_err(|e| format!("replay: {}", err(e)))?;
    let replay = clock() - start;
    if back != proof {
        return Err(String::from("the replayed proof differs"));
    }
    Ok((record, time, usage, bytes.len(), replay))
}

/// Replays `records-tower.tsv`: each case's measurements, or the first case where Rust differs from TypeScript or
/// stops where TypeScript answered.
pub fn records_tower(text: &str, clock: &dyn Fn() -> u64) -> R<Vec<CaseStat>> {
    let mut out = Vec::new();
    for (number, line) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(arrow) = fields.iter().position(|f| *f == "=>") else {
            return Err(format!("record {}: no =>", number + 1));
        };
        let (name, expected) = (fields[0], fields[arrow + 1..].join("\t"));
        let (record, time, usage, proof, replay) =
            run(&fields[1..arrow], clock).map_err(|e| format!("record {} ({name}): {e}", number + 1))?;
        let rust_stopped = stopped(&record);
        let class = if record == expected {
            Class::Same
        } else if stopped(&expected) && rust_stopped {
            Class::BothStopped
        } else if stopped(&expected)
            && (record.contains("\"outcome\":\"elementary\"") || record.contains("\"outcome\":\"non-elementary\""))
        {
            Class::Better
        } else if rust_stopped {
            return Err(format!(
                "record {} ({name}): Rust stops where TypeScript answered: {record}",
                number + 1
            ));
        } else {
            let at = record
                .bytes()
                .zip(expected.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(0);
            let from = at.saturating_sub(80);
            return Err(format!(
                "record {} ({name}) differs at byte {at}:\n got …{}\nwant …{}",
                number + 1,
                record.get(from..(at + 120).min(record.len())).unwrap_or(""),
                expected.get(from..(at + 120).min(expected.len())).unwrap_or("")
            ));
        };
        out.push(CaseStat {
            name: String::from(name),
            class,
            record,
            time,
            work: usage.work,
            allocation: usage.allocation,
            proof,
            replay,
        });
    }
    Ok(out)
}
