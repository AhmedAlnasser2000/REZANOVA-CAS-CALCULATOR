// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5c's tampered-copy comparison (`tools/integration-port/tamper-g5c.ts`; owner decisions, 2026-12-08: a seeded
//! sample of at most 16 values per case, over all cases): TypeScript changed one value of its evidence (an element,
//! a rational or an integer + 1, a flag flipped) in a copy that shares everything off the path to it, and recorded its
//! verifier's verdict with the changed atoms of the printed evidence. Rust makes the same changes to the same atoms of
//! its own proof tree (its own certificates, printed `*`, unchanged), writes and reads the tree as bytes, reads the
//! evidence and verifies it with every producer forbidden. Accepting or refusing must agree with TypeScript.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::g5a::{Probe, probe_case};
use super::g5b::probe_decision;
use super::{R, ctx, err};
use crate::execution::Ctx;
use crate::proof::tree::{self, Node, TREE_BOUNDS};
use crate::rational::Rational;
use crate::tower::Tower;

/// The comparison's counts.
#[derive(Debug, Default)]
pub struct Tally {
    /// Tampers compared.
    pub compared: usize,
    /// Refused by both kernels.
    pub refused: usize,
    /// Accepted by both kernels.
    pub accepted: usize,
    /// Tampers on which the verdicts differ: the line, TypeScript's verdict and Rust's.
    pub mismatches: Vec<String>,
    /// Rust's refusals by reason.
    pub reasons: Vec<(String, usize)>,
}

/// The atom `text` read with `old`'s type, or why it cannot be.
fn retyped(c: &mut Ctx, old: &Node, text: &str) -> Result<Node, String> {
    Ok(match old {
        Node::Null if text == "-" => Node::Null,
        Node::Int(_) => Node::Int(text.parse::<BigInt>().map_err(|_| "integer")?),
        Node::Rational(_) => {
            let v = match text.split_once('/') {
                None => Rational::integer(text.parse::<BigInt>().map_err(|_| "rational")?),
                Some((n, d)) => {
                    let (n, d) = (
                        n.parse::<BigInt>().map_err(|_| "rational")?,
                        d.parse::<BigInt>().map_err(|_| "rational")?,
                    );
                    Rational::new(c, &n, &d).map_err(err)?
                }
            };
            Node::Rational(v)
        }
        Node::Text(_) => Node::Text(String::from(text)),
        Node::Element(arity, _) => Node::Element(
            *arity,
            Tower { levels: Vec::new() }.parse(c, *arity, text).map_err(err)?,
        ),
        Node::Own(_) if text == "*" => return Err(String::from("own certificates changed")),
        _ => return Err(format!("a {old:?} atom became {text}")),
    })
}

/// The tree with its atoms (in print order) changed as `changes` (ascending) says, copying only the paths to them.
fn rewrite(
    c: &mut Ctx,
    n: &Rc<Node>,
    next: &mut usize,
    changes: &[(usize, &str)],
    at: &mut usize,
) -> Result<Rc<Node>, String> {
    if let Node::List(xs) = &**n {
        let mut out = Vec::with_capacity(xs.len());
        let mut changed = false;
        for x in xs {
            let y = rewrite(c, x, next, changes, at)?;
            changed |= !Rc::ptr_eq(&y, x);
            out.push(y);
        }
        return Ok(if changed { Rc::new(Node::List(out)) } else { n.clone() });
    }
    let i = *next;
    *next += 1;
    match changes.get(*at) {
        Some(&(k, text)) if k == i => {
            *at += 1;
            Ok(Rc::new(retyped(c, n, text)?))
        }
        _ => Ok(n.clone()),
    }
}

/// Rust's verdict on a probe's tree changed as `changes` says: `accept`, or `reject:` and why.
fn verdict(c: &mut Ctx, p: &Probe, changes: &[(usize, &str)]) -> String {
    let (mut next, mut at) = (0, 0);
    let changed = match rewrite(c, &p.root, &mut next, changes, &mut at) {
        Ok(t) if at == changes.len() => t,
        Ok(_) => return String::from("reject:atom index beyond the tree"),
        Err(why) => return format!("reject:malformed ({why})"),
    };
    let read = tree::encode(c, 99, &changed).and_then(|bytes| tree::decode(c, 99, &bytes, TREE_BOUNDS));
    let back = match read {
        Ok(b) => b,
        Err(e) => return format!("reject:{}", e.code.name()),
    };
    let mut v = ctx();
    v.forbid_producers();
    match (p.check)(&mut v, &back) {
        Ok(()) => String::from("accept"),
        Err(e) => format!("reject:{}", e.code.name()),
    }
}

/// Compares every tamper of `g5c.tsv` with Rust's verdict.
pub fn compare_g5c(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut current: Option<(String, Probe)> = None;
    let c = &mut ctx();
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(arrow) = fields.iter().position(|f| *f == "=>") else {
            return Err(format!("tamper {}: no =>", number + 1));
        };
        let key = fields[..arrow].join("\t");
        if current.as_ref().is_none_or(|(k, _)| *k != key) {
            let (op, inputs) = (fields[0], &fields[1..arrow]);
            let probe = if op == "tdec" {
                probe_decision(c, inputs)?
            } else {
                probe_case(c, op, inputs)?
            };
            let probe = probe.map_err(|code| format!("tamper {}: Rust stops on the case ({code})", number + 1))?;
            current = Some((key, probe));
        }
        let Some((_, probe)) = &current else {
            return Err(String::from("no probe"));
        };
        let typescript = fields.get(arrow + 1).copied().unwrap_or("");
        let mut changes = Vec::new();
        for f in &fields[arrow + 2..] {
            let Some((i, t)) = f.split_once('=') else {
                return Err(format!("tamper {}: change {f}", number + 1));
            };
            changes.push((i.parse::<usize>().map_err(|_| "change index")?, t));
        }
        let rust = verdict(c, probe, &changes);
        tally.compared += 1;
        let (ts_accepts, rust_accepts) = (typescript == "accept", rust == "accept");
        if ts_accepts != rust_accepts {
            tally.mismatches.push(format!(
                "tamper {} ({}): TypeScript {typescript}, Rust {rust}",
                number + 1,
                fields[0]
            ));
        } else if rust_accepts {
            tally.accepted += 1;
        } else {
            tally.refused += 1;
            match tally.reasons.iter_mut().find(|(r, _)| *r == rust) {
                Some((_, n)) => *n += 1,
                None => tally.reasons.push((rust.to_string(), 1)),
            }
        }
    }
    Ok(tally)
}

/// Rust's time to read and verify each evidence case of `g5a.tsv` and `g5b.tsv` (every producer forbidden), by
/// operation: the operation, the cases and the total time in `clock`'s units.
pub fn verify_times(g5a: &str, g5b: &str, clock: &dyn Fn() -> u64) -> R<Vec<(String, usize, u64)>> {
    let mut out: Vec<(String, usize, u64)> = Vec::new();
    let c = &mut ctx();
    for line in g5a.lines().chain(g5b.lines()).filter(|l| !l.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(arrow) = fields.iter().position(|f| *f == "=>") else {
            continue;
        };
        let (op, inputs) = (fields[0], &fields[1..arrow]);
        let probe = if op == "tdec" {
            probe_decision(c, inputs)?
        } else {
            probe_case(c, op, inputs)?
        };
        let Ok(probe) = probe else {
            continue;
        };
        let mut v = ctx();
        v.forbid_producers();
        let start = clock();
        (probe.check)(&mut v, &probe.root).map_err(|e| format!("{op}: {}", err(e)))?;
        let time = clock() - start;
        match out.iter_mut().find(|(o, _, _)| o == op) {
            Some((_, n, t)) => {
                *n += 1;
                *t += time;
            }
            None => out.push((String::from(op), 1, time)),
        }
    }
    Ok(out)
}
