// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5b's evidence vectors (`tools/integration-port/vectors-g5b.ts`): for the transcendental decisions of
//! g4b.tsv, Rust's evidence tree (G5c, [`crate::proof::encode_answers`]) printed in `evidence-text.ts`'s canonical text
//! must equal TypeScript's byte for byte (Rust's own certificates print `*` on both sides), and the
//! decision and its compact proof must pass Rust's verifiers with every producer forbidden. [`verdicts_g5b`] also checks,
//! on every input of g2b.tsv's logarithmic decisions and g4a.tsv's hyperexponential ones, that Rust's verifiers accept
//! Rust's certificates with producers forbidden (their answers are compared with TypeScript's by G2b's and G4a's
//! vectors).

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::exp::element;
use super::g2b::argument;
use super::g3b1::code;
use super::g4a::rebuilt;
use super::g5a::{Probe, checked, probe, trip};
use super::{R, ctx, err};
use crate::execution::Ctx;
use crate::hyper_decision::{HyperResult, integrate_hyperexponential, verify_hyperexponential};
use crate::log_admission::build_logarithm;
use crate::log_decision::{log_candidate, verify_log_candidate};
use crate::primitive::FormalDomain;
use crate::proof::tower::{
    HyperProblem, HyperProof, LogProblem, LogProof, TowerAnswer, TowerProblem, TowerProof, constructions, export_hyper,
    export_log, export_tower, replay_hyper, replay_log, replay_tower,
};
use crate::proof::tree::{self, TREE_BOUNDS};
use crate::proof::{decode_answers, encode_answers};
use crate::tower::Tower;
use crate::tower_decision::{DecisionKind, integrate_transcendental};
use crate::tower_decision_check::{
    compact_elementary, compact_negative, verify_compact_elementary, verify_transcendental_decision,
};
use crate::tower_relations::{qx, to_qx};

/// A proof's kind, size and replay time (G5c's measurements; the time is the caller's clock's units, zero without one).
#[derive(Clone, Copy, Debug)]
pub struct ProofStat {
    /// The proof kind.
    pub kind: u64,
    /// Its bytes.
    pub bytes: usize,
    /// Its replay's time.
    pub time: u64,
}

/// The measurements of one run: where they go, and the clock.
pub struct Meter<'a> {
    /// The proofs' measurements.
    pub stats: &'a mut Vec<ProofStat>,
    /// A monotonic clock (`|| 0` without one).
    pub clock: &'a dyn Fn() -> u64,
}

/// A decision's probe (G5c's tampered-copy comparison): its tree, and how Rust reads and verifies a tree of its shape.
pub(super) fn probe_decision(c: &mut Ctx, f: &[&str]) -> R<Result<Probe, String>> {
    if f.len() != 4 {
        return Err(format!("tdec has {} inputs, not 4", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let certified = rebuilt(c, f[1], f[2])?;
    let t = certified.tower().clone();
    let e = t.parse(c, h, f[3]).map_err(err)?;
    let d = match integrate_transcendental(c, &certified, &e) {
        Ok(d) => d,
        Err(e) => return Ok(Err(code(e))),
    };
    let top = certified.height();
    let read = t.clone();
    probe(
        c,
        &d,
        |x| encode_answers::decision(x, &t, &d),
        move |x, n| decode_answers::decision(x, &read, n, top),
        move |v, d| verify_transcendental_decision(v, &certified, &e, d),
    )
    .map(Ok)
}

/// One decision's evidence text, the decision and its compact proof checked.
fn run(c: &mut Ctx, f: &[&str], meter: &mut Meter<'_>) -> R<String> {
    if f.len() != 4 {
        return Err(format!("tdec has {} inputs, not 4", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let certified = rebuilt(c, f[1], f[2])?;
    let t = certified.tower().clone();
    let e = t.parse(c, h, f[3]).map_err(err)?;
    let d = match integrate_transcendental(c, &certified, &e) {
        Ok(d) => d,
        Err(e) => return Ok(code(e)),
    };
    let top = certified.height();
    // G5c: the tower, the decision and its compact proof, each written, read back and checked from the copy read.
    let (tower, _) = trip(
        c,
        &certified,
        |x| encode_answers::tower(x, &certified),
        decode_answers::tower,
    )?;
    let (d, text) = trip(
        c,
        &d,
        |x| encode_answers::decision(x, &t, &d),
        |x, n| decode_answers::decision(x, &t, n, top),
    )?;
    checked(|v| verify_transcendental_decision(v, &tower, &e, &d))?;
    let answer = if d.top().map_err(err)?.kind == DecisionKind::Elementary {
        let compact = compact_elementary(c, &certified, &d).map_err(err)?;
        let (compact, _) = trip(
            c,
            &compact,
            |x| encode_answers::compact_elementary(x, &t, top, &compact),
            |x, n| decode_answers::compact_elementary(x, &t, n, top),
        )?;
        checked(|v| verify_compact_elementary(v, &tower, &e, &compact))?;
        TowerAnswer::Elementary(Box::new(compact))
    } else {
        let compact = compact_negative(c, &certified, &d).map_err(err)?;
        let (compact, _) = trip(
            c,
            &compact,
            |x| encode_answers::decision(x, &t, &compact),
            |x, n| decode_answers::decision(x, &t, n, top),
        )?;
        checked(|v| verify_transcendental_decision(v, &tower, &e, &compact))?;
        TowerAnswer::NonElementary(compact)
    };
    // The proof (kind 5 or 6): exported, then replayed in a fresh context against the problem stated apart.
    let problem = TowerProblem {
        constructions: constructions(c, &certified).map_err(err)?,
        input: e.clone(),
    };
    let proof = TowerProof {
        tower: certified.clone(),
        input: e,
        answer,
    };
    let bytes = export_tower(c, &problem, &proof).map_err(err)?;
    let start = (meter.clock)();
    let back = replay_tower(&mut ctx(), &problem, &bytes, TREE_BOUNDS).map_err(|e| format!("replay: {}", err(e)))?;
    let time = (meter.clock)() - start;
    if back != proof {
        return Err(String::from("the replayed tower proof differs"));
    }
    let kind = tree::kind_of(c, &bytes, TREE_BOUNDS).map_err(err)?;
    meter.stats.push(ProofStat {
        kind,
        bytes: bytes.len(),
        time,
    });
    Ok(text)
}

/// Replays `g5b.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g5b(text: &str) -> R<usize> {
    replay_g5b_measured(
        text,
        &mut Meter {
            stats: &mut Vec::new(),
            clock: &|| 0,
        },
    )
}

/// [`replay_g5b`], measuring each proof.
pub fn replay_g5b_measured(text: &str, meter: &mut Meter<'_>) -> R<usize> {
    let mut count = 0;
    for (number, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(arrow) = fields.iter().position(|f| *f == "=>") else {
            return Err(format!("vector {}: no =>", number + 1));
        };
        let expected = fields[arrow + 1..].join("\t");
        if expected == "stop:ceiling" {
            continue;
        }
        let got = run(&mut ctx(), &fields[1..arrow], meter).map_err(|e| format!("vector {}: {e}", number + 1))?;
        if got != expected {
            let at = got
                .bytes()
                .zip(expected.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(got.len().min(expected.len()));
            let from = at.saturating_sub(120);
            return Err(format!(
                "vector {}: evidence differs at byte {at}:\n got …{}\nwant …{}",
                number + 1,
                got.get(from..(at + 120).min(got.len())).unwrap_or(""),
                expected.get(from..(at + 120).min(expected.len())).unwrap_or("")
            ));
        }
        count += 1;
    }
    Ok(count)
}

/// Checks Rust's certificates with producers forbidden on every logarithmic decision of `g2b` and hyperexponential
/// decision of `g4a` (G5c: each also written as a proof and replayed): the number of decisions checked, or the first
/// refusal.
pub fn verdicts_g5b(g2b: &str, g4a: &str) -> R<usize> {
    verdicts_g5b_measured(
        g2b,
        g4a,
        &mut Meter {
            stats: &mut Vec::new(),
            clock: &|| 0,
        },
    )
}

/// [`verdicts_g5b`], measuring each proof.
pub fn verdicts_g5b_measured(g2b: &str, g4a: &str, meter: &mut Meter<'_>) -> R<usize> {
    let mut count = 0;
    for line in g2b.lines().filter(|l| l.starts_with("logdecide\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = &mut ctx();
        let o = FormalDomain::new("x").map_err(err)?;
        let a = argument(c, &o, f[1])?;
        let Ok(Ok(log)) = build_logarithm(c, &o.fractions, "t", &a) else {
            continue;
        };
        let input = element(c, &o, &log.field, f[2])?;
        let Ok(candidate) = log_candidate(c, &o, &log, &input) else {
            continue;
        };
        let (admission, _) = trip(
            c,
            &log.admission,
            |x| encode_answers::logarithmic_admission(x.ctx, &log.admission),
            |x, n| decode_answers::logarithmic_admission(x.ctx, n),
        )
        .map_err(|e| format!("logdecide {e}: {line}"))?;
        let field = decode_answers::logarithmic_field(c, "t", admission).map_err(err)?;
        if field != log {
            return Err(format!("logdecide: the logarithmic field read back differs: {line}"));
        }
        let (candidate, _) = trip(
            c,
            &candidate,
            |x| encode_answers::log_candidate(x.ctx, &candidate),
            |x, n| decode_answers::log_candidate(x.ctx, &field, n),
        )
        .map_err(|e| format!("logdecide {e}: {line}"))?;
        checked(|v| verify_log_candidate(v, &field, &input, &candidate))
            .map_err(|e| format!("logdecide {e}: {line}"))?;
        // The proof (kind 7 or 8), exported and replayed against the problem stated apart.
        let problem = LogProblem {
            argument: a.clone(),
            input: input.clone(),
        };
        let proof = LogProof {
            field,
            input,
            candidate,
        };
        let bytes = export_log(c, &problem, &proof).map_err(|e| format!("logdecide export {}: {line}", err(e)))?;
        let start = (meter.clock)();
        let back = replay_log(&mut ctx(), &problem, &bytes, TREE_BOUNDS)
            .map_err(|e| format!("logdecide replay {}: {line}", err(e)))?;
        let time = (meter.clock)() - start;
        if back != proof {
            return Err(format!("logdecide: the replayed proof differs: {line}"));
        }
        let kind = tree::kind_of(c, &bytes, TREE_BOUNDS).map_err(err)?;
        meter.stats.push(ProofStat {
            kind,
            bytes: bytes.len(),
            time,
        });
        count += 1;
    }
    for line in g4a.lines().filter(|l| l.starts_with("hypd\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = &mut ctx();
        let t = Tower { levels: Vec::new() };
        let k = qx().map_err(err)?;
        let (b, r) = (t.parse(c, 1, f[1]).map_err(err)?, t.parse(c, 1, f[2]).map_err(err)?);
        let (b, r) = (to_qx(c, &k, &b).map_err(err)?, to_qx(c, &k, &r).map_err(err)?);
        let Ok(HyperResult::Decided(d)) = integrate_hyperexponential(c, &k, &b, &r) else {
            continue;
        };
        let (d, _) = trip(
            c,
            &*d,
            |x| encode_answers::hyper(x.ctx, &d),
            |x, n| decode_answers::hyper(x.ctx, &k, n),
        )
        .map_err(|e| format!("hypd {e}: {line}"))?;
        checked(|v| verify_hyperexponential(v, &k, &b, &r, &d)).map_err(|e| format!("hypd {e}: {line}"))?;
        // The proof (kind 9 or 10), exported and replayed against the problem stated apart.
        let problem = HyperProblem {
            coefficient: b,
            exponent: r,
        };
        let proof = HyperProof {
            problem: problem.clone(),
            decision: d,
        };
        let bytes = export_hyper(c, &proof).map_err(|e| format!("hypd export {}: {line}", err(e)))?;
        let start = (meter.clock)();
        let back = replay_hyper(&mut ctx(), &problem, &bytes, TREE_BOUNDS)
            .map_err(|e| format!("hypd replay {}: {line}", err(e)))?;
        let time = (meter.clock)() - start;
        if back != proof {
            return Err(format!("hypd: the replayed proof differs: {line}"));
        }
        let kind = tree::kind_of(c, &bytes, TREE_BOUNDS).map_err(err)?;
        meter.stats.push(ProofStat {
            kind,
            bytes: bytes.len(),
            time,
        });
        count += 1;
    }
    Ok(count)
}
