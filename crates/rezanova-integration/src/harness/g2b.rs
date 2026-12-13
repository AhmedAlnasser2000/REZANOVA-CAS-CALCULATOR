// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G2b's differential vectors (`tools/integration-port/vectors-g2b.ts`): the logarithmic admission and the
//! one-level logarithmic decision, replayed in Rust and printed as the TypeScript exporter prints them. Where
//! TypeScript reached the owner's 3-minute ceiling (`stop:ceiling`), Rust decides the case and its checker must accept
//! the candidate.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::exp::{element, joined, logs, pqx, qxt, sfq};
use super::{R, ctx, err, mismatch, px, q, show};
use crate::admission::QxElement;
use crate::differential::Rule;
use crate::execution::Ctx;
use crate::log_admission::{LogarithmicField, build_logarithm};
use crate::log_decision::{LogCandidate, check_log_candidate, log_candidate};
use crate::primitive::FormalDomain;

/// The argument a, as an element of Q(x).
pub(super) fn argument(c: &mut Ctx, o: &FormalDomain, text: &str) -> R<QxElement> {
    super::fraction(c, o, text)
}

fn admission(log: &LogarithmicField) -> Vec<String> {
    let a = &log.admission;
    let rule = match &log.field.rule {
        Rule::Logarithmic(eta) => show(eta),
        Rule::Exponential(_) => String::from("exponential"),
    };
    alloc::vec![
        format!("A:{}:{}", a.side.name(), a.residue.to_string_decimal()),
        format!("D:{}", show(&a.derivative)),
        format!("U:{}", sfq(&a.numerator)),
        format!("W:{}", sfq(&a.denominator)),
        format!("C:{}", a.conditions.iter().map(px).collect::<Vec<_>>().join(";")),
        format!("T:{rule}"),
    ]
}

fn decision(candidate: &LogCandidate) -> Vec<String> {
    let h = &candidate.hermite;
    let mut out = alloc::vec![
        format!("G:{}", qxt(&h.field_part)),
        format!("L:{}", qxt(&h.laurent)),
        format!("R:{}", qxt(&h.residual)),
    ];
    match &candidate.residue {
        None => out.push(String::from("residue:none")),
        Some(r) => out.extend([
            format!("M:{}", pqx(&r.monic)),
            format!("N:{}", r.nonconstant.map_or(String::from("-"), |i| i.to_string())),
            format!("Q:{}", r.decomposition.as_ref().map_or(String::from("-"), sfq)),
            format!("T:{}", logs(&r.terms)),
        ]),
    }
    out.push(format!("K:{}", candidate.kind.name()));
    match &candidate.remainder {
        None => out.push(String::from("remainder:none")),
        Some(r) => {
            let steps = r.reduction.steps.iter().map(|s| {
                let limited = match &s.limited.family {
                    Some((p, _)) => format!("{}|{}", q(&p.coefficients[0]), show(&p.primitive)),
                    None => String::from("none"),
                };
                let correction = s.correction.as_ref().map_or(String::from("-"), qxt);
                format!("{}:{}:{limited}:{correction}", s.degree, show(&s.leading))
            });
            out.extend([
                format!("D:{}", qxt(&r.derivative)),
                format!("V:{}", qxt(&r.polynomial)),
                format!("S:{}", joined(steps.collect(), ";")),
                format!("B:{}", r.reduction.remainder.as_ref().map_or(String::from("-"), show)),
            ]);
        }
    }
    match &candidate.primitive {
        None => out.push(String::from("primitive:none")),
        Some(p) => out.extend([format!("F:{}", qxt(&p.field_part)), format!("X:{}", logs(&p.terms))]),
    }
    let conditions = candidate
        .conditions
        .iter()
        .map(|z| format!("{}@{}={}", z.category.name(), z.path, qxt(&z.value)));
    out.push(format!("Z:{}", joined(conditions.collect(), ";")));
    out
}

/// Runs one case: its output fields (a kernel stop is `error:<code>`).
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let o = FormalDomain::new("x").map_err(err)?;
    let k = &o.fractions;
    let a = argument(c, &o, f.first().ok_or("no argument")?)?;
    let stop = |e: crate::execution::Error| alloc::vec![format!("error:{}", e.code.name())];
    let log = match build_logarithm(c, k, "t", &a) {
        Err(e) => return Ok(stop(e)),
        Ok(Err(refused)) => return Ok(alloc::vec![format!("refused:{}", refused.name())]),
        Ok(Ok(log)) => log,
    };
    match op {
        "logadmit" => Ok(admission(&log)),
        "logdecide" => {
            let input = element(c, &o, &log.field, f.get(1).ok_or("no integrand")?)?;
            let candidate = match log_candidate(c, &o, &log, &input) {
                Ok(candidate) => candidate,
                Err(e) => return Ok(stop(e)),
            };
            if let Err(e) = check_log_candidate(c, &log, &input, &candidate) {
                return Ok(stop(e));
            }
            Ok(decision(&candidate))
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g2b.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g2b(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields
            .iter()
            .position(|f| *f == "=>")
            .ok_or_else(|| format!("vector {} has no =>", number + 1))?;
        let expected = &fields[arrow + 1..];
        let got = run(&mut ctx(), fields[0], &fields[1..arrow])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        let ceiling = expected == ["stop:ceiling"];
        if ceiling && got.first().is_some_and(|g| g.starts_with("error:")) {
            return Err(format!(
                "vector {}: Rust stops where TypeScript reached the ceiling: {got:?}",
                number + 1
            ));
        }
        if !ceiling && got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}
