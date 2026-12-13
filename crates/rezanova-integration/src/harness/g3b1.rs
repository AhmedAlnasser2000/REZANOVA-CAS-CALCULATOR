// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b1's differential vectors (`tools/integration-port/vectors-g3b1.ts`): the compact rational solver, normal
//! pole resonances, constant extraction, conditions, recursive logarithmic relations, membership and the
//! hyperexponential resonance, replayed on the flat tower and printed in the flat canonical form. A case where
//! TypeScript reached the owner's 3-minute ceiling (`stop:ceiling`) carries no inputs and is skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3a::{from_rules, polynomial, show_polynomial};
use super::{Node, R, ctx, err, mismatch, q, rational};
use crate::compact::{CompactOutcome, solve_compact};
use crate::conditions::{ConditionKind, ConditionSource, Conditions, conditions};
use crate::execution::{Ctx, Error};
use crate::linear::LinearSystem;
use crate::log_relations::RadicalRelation;
use crate::rational::Rational;
use crate::restrictions::materialize;
use crate::tower::{Element, Kind, Level, Tower};
use crate::tower_field::level_ring;
use crate::tower_poles::{extract_constant, normal_pole_resonance};
use crate::tower_relations::{hyperexponential_resonance, tower_membership, tower_relations};

/// TypeScript prints at most this many conditions, then `many`.
const MANY: usize = 5000;

pub(super) fn code(e: Error) -> String {
    format!("error:{}", e.code.name())
}

pub(super) fn joined(items: Vec<String>, sep: &str) -> String {
    if items.is_empty() {
        String::from("-")
    } else {
        items.join(sep)
    }
}

/// The `sep`-separated items of a list; `-` (and an empty row of a system) has none.
pub(super) fn items(text: &str, sep: char) -> Vec<&str> {
    if text == "-" || text.is_empty() {
        Vec::new()
    } else {
        text.split(sep).collect()
    }
}

fn rat(c: &mut Ctx, text: &str) -> R<Rational> {
    rational(c, &Node::Atom(text.into()))
}

pub(super) fn relation(b: &RadicalRelation) -> String {
    let list = |vs: &[Rational]| vs.iter().map(q).collect::<Vec<_>>().join(",");
    let powers = b.powers.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
    format!("{}|{}|{}|{powers}", list(&b.coefficients), list(&b.valuations), b.index)
}

fn height(text: &str) -> R<usize> {
    text.parse().map_err(|_| format!("not a height: {text}"))
}

/// The certified tower of the tags, arguments and rules.
pub(super) fn certified(c: &mut Ctx, tags: &str, args: &str, rules: &str) -> R<Tower> {
    let (tags, args) = (items(tags, ','), items(args, ';'));
    let rules: Vec<String> = if rules == "-" {
        Vec::new()
    } else {
        rules
            .split(");(")
            .map(|r| format!("({})", r.trim_start_matches('(').trim_end_matches(')')))
            .collect()
    };
    if tags.len() != args.len() || tags.len() != rules.len() {
        return Err(String::from("tower shape"));
    }
    let mut tower = Tower { levels: Vec::new() };
    for (i, ((tag, arg), rule)) in tags.iter().zip(&args).zip(&rules).enumerate() {
        let base = i + 1;
        let argument = tower.parse(c, base, arg).map_err(err)?;
        let cs = polynomial(c, &tower, base, rule)?;
        let (kind, rate) = match (*tag, cs.as_slice()) {
            ("log" | "prim", [rate]) => (Kind::Logarithmic, rate.clone()),
            ("exp" | "hyp", [zero, rate]) if tower.is_zero(zero) => (Kind::Exponential, rate.clone()),
            _ => return Err(format!("level {} shape: {tag} {rule}", base + 1)),
        };
        tower.levels.push(Level {
            kind,
            argument,
            rule: rate,
            logarithm: *tag == "log",
        });
    }
    Tower::new(c, tower.levels).map_err(err)
}

pub(super) fn conditions_text(c: &mut Ctx, t: &Tower, cs: &Conditions) -> R<String> {
    let Ok(entries) = materialize(c, cs, MANY) else {
        return Ok(String::from("many"));
    };
    let mut out = Vec::with_capacity(entries.len());
    for e in entries {
        let kind = match e.kind {
            ConditionKind::Denominator => "d",
            ConditionKind::LogarithmArgument => "l",
        };
        out.push(format!("{kind},{},{}", e.path, t.text(c, &e.value).map_err(err)?));
    }
    Ok(joined(out, ";"))
}

fn system(c: &mut Ctx, f: &[&str]) -> R<Vec<String>> {
    // A count beyond the platform's `usize` (wasm32) cannot match any row, which the kernel's shape check refuses as
    // TypeScript does.
    let columns: u64 = f[0].parse().map_err(|_| "columns")?;
    let columns = usize::try_from(columns).unwrap_or(usize::MAX);
    let mut matrix = Vec::new();
    for row in items(f[1], ';') {
        let mut entries = Vec::new();
        for e in items(row, ',') {
            entries.push(rat(c, e)?);
        }
        matrix.push(entries);
    }
    let mut rhs = Vec::new();
    for e in items(f[2], ',') {
        rhs.push(rat(c, e)?);
    }
    if columns == 0 {
        matrix = alloc::vec![Vec::new(); rhs.len()];
    }
    let s = match solve_compact(c, &LinearSystem { columns, matrix, rhs }) {
        Ok(s) => s,
        Err(e) => return Ok(alloc::vec![code(e)]),
    };
    let indices = |vs: &[usize]| joined(vs.iter().map(ToString::to_string).collect(), ",");
    let block = |m: &[Vec<Rational>]| {
        joined(
            m.iter()
                .map(|r| r.iter().map(q).collect::<Vec<_>>().join(","))
                .collect(),
            ";",
        )
    };
    let rationals = |vs: &[Rational]| joined(vs.iter().map(q).collect(), ",");
    let (kind, vector) = match &s.outcome {
        CompactOutcome::Consistent(p) => ("consistent", rationals(p)),
        CompactOutcome::Inconsistent(w) => ("inconsistent", rationals(w)),
    };
    Ok(alloc::vec![
        indices(&s.rows),
        indices(&s.pivots),
        block(&s.inverse),
        block(&s.nullspace),
        String::from(kind),
        vector,
    ])
}

/// The cases over a tower given by its rules: pole, const, cond.
fn ruled(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let h = height(f[0])?;
    let t = if f[1] == "-" {
        Tower { levels: Vec::new() }
    } else {
        from_rules(c, f[1])?
    };
    match op {
        "pole" => {
            let a = t.parse(c, h, f[2]).map_err(err)?;
            let cs = polynomial(c, &t, h - 1, f[3])?;
            let r = level_ring(&t, h).map_err(err)?;
            let prime = r.make(c, cs).map_err(err)?;
            let e = match normal_pole_resonance(c, &t, h, &a, &prime) {
                Ok(e) => e,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let order = e.valuation.order.map_or(String::from("-"), |o| o.to_string());
            let roots = match &e.roots.roots {
                None => String::from("all"),
                Some(rs) => joined(rs.iter().map(ToString::to_string).collect(), ","),
            };
            Ok(alloc::vec![
                order,
                show_polynomial(c, &t, e.residue.remainder.coefficients())?,
                show_polynomial(c, &t, e.derivative_remainder.remainder.coefficients())?,
                roots,
                e.positive.map_or(String::from("-"), |p| p.to_string()),
            ])
        }
        "const" => {
            let e = t.parse(c, h, f[2]).map_err(err)?;
            Ok(alloc::vec![match extract_constant(c, &t, h, &e) {
                Ok(v) => q(&v.constant),
                Err(e) => code(e),
            }])
        }
        _ => {
            let mut sources = Vec::new();
            for s in items(f[2], ';') {
                let parts: Vec<&str> = s.splitn(4, ',').collect();
                let [path, sh, flag, value] = parts.as_slice() else {
                    return Err(format!("not a source: {s}"));
                };
                let sh = height(sh)?;
                sources.push(ConditionSource {
                    path: String::from(*path),
                    height: sh,
                    value: t.parse(c, sh, value).map_err(err)?,
                    nonzero: *flag == "1",
                });
            }
            Ok(alloc::vec![match conditions(c, &t, h, &sources) {
                Ok(cs) => conditions_text(c, &t, &cs)?,
                Err(e) => code(e),
            }])
        }
    }
}

/// The cases over a certified tower: rel, mem, res.
fn viewed(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let h = height(f[0])?;
    let t = certified(c, f[1], f[2], f[3])?;
    match op {
        "rel" => {
            let mut inputs: Vec<Element> = Vec::new();
            for e in items(f[4], ';') {
                inputs.push(t.parse(c, h, e).map_err(err)?);
            }
            let r = match tower_relations(c, &t, h, &inputs) {
                Ok(r) => r,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let top = r.top();
            let mut factors = Vec::with_capacity(top.factors.len());
            for f in &top.factors {
                factors.push(t.text(c, &f.input).map_err(err)?);
            }
            Ok(alloc::vec![
                joined(factors, ";"),
                joined(top.basis.iter().map(relation).collect(), ";"),
                conditions_text(c, &t, &top.conditions)?,
            ])
        }
        "mem" => {
            let e = t.parse(c, h, f[4]).map_err(err)?;
            Ok(match tower_membership(c, &t, h, &e) {
                Ok(m) => alloc::vec![
                    String::from(if m.radical { "1" } else { "0" }),
                    String::from(if m.actual { "1" } else { "0" }),
                    m.witness.as_ref().map_or(String::from("-"), relation),
                ],
                Err(e) => alloc::vec![code(e)],
            })
        }
        _ => {
            let alpha = t.parse(c, h - 1, f[4]).map_err(err)?;
            Ok(match hyperexponential_resonance(c, &t, h, &alpha) {
                Ok(r) => alloc::vec![
                    String::from(if r.relations.is_none() { "ratio" } else { "relations" }),
                    r.exponent.as_ref().map_or(String::from("-"), q),
                    r.witness.as_ref().map_or(String::from("-"), relation),
                    String::from(if r.actual { "1" } else { "0" }),
                ],
                Err(e) => alloc::vec![code(e)],
            })
        }
    }
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let fields = match op {
        "cls" | "const" | "cond" => 3,
        "pole" => 4,
        _ => 5,
    };
    if f.len() != fields {
        return Err(format!("{op} has {} inputs, not {fields}", f.len()));
    }
    match op {
        "cls" => system(c, f),
        "pole" | "const" | "cond" => ruled(c, op, f),
        "rel" | "mem" | "res" => viewed(c, op, f),
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g3b1.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g3b1(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields
            .iter()
            .position(|f| *f == "=>")
            .ok_or_else(|| format!("vector {} has no =>", number + 1))?;
        let expected = &fields[arrow + 1..];
        if expected == ["stop:ceiling"] {
            continue;
        }
        let got = run(&mut ctx(), fields[0], &fields[1..arrow])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        if got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}
