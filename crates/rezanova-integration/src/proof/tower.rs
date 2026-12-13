// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5c: proofs of PORT3's answers, in the tree format ([`super::tree`]; owner decisions, 2026-12-08: one tree
//! format; self-contained towers).
//!
//! **The kinds:**
//! - 5 and 6: an integrand in a tower, elementary (the compact proof: antiderivative, conditions, derivative evidence)
//!   or not (the compact negative decision). The proof holds the tower itself, as each level's construction with its
//!   admission evidence, bottom first.
//! - 7 and 8: an integrand in Q(x)(t), t = log a (G2b), with the logarithm's admission and the decision's evidence.
//! - 9 and 10: ∫ b·e^r (G4a), with e^r's admission and either the antiderivative or PORT2's certificate that the
//!   Risch equation has no solution.
//!
//! **Replay** puts the context in replay mode (every producer refused), reads the bytes within their bounds, rebuilds
//! the tower by verifying each admission on the tower below it (none is run), binds the proof to the separately
//! supplied problem (the same constructions, the same integrand), checks the evidence, and demands that the evidence
//! read re-encodes to the same bytes.

use alloc::vec::Vec;

use crate::admission::{FirstElement, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::hyper_decision::{HyperDecision, verify_hyperexponential};
use crate::log_admission::{LogarithmicField, check_logarithm};
use crate::log_decision::{LogCandidate, LogKind, verify_log_candidate};
use crate::tower::Element;
use crate::tower_admission::{CertifiedTower, Construction, FirstLevel, LevelProof};
use crate::tower_decision::{DecisionKind, TranscendentalDecision};
use crate::tower_decision_check::{CompactElementary, verify_compact_elementary, verify_transcendental_decision};
use crate::tower_relations::{from_qx, qx};

use super::decode::{el, items, qx as read_qx};
use super::decode_answers as read;
use super::decode_rde::Dec;
use super::encode::{self, N, list};
use super::encode_answers as write;
use super::encode_rde::Enc;
use super::tree;
use super::wire::Bounds;

/// The kind of a tower antiderivative.
pub const KIND_TOWER_ELEMENTARY: u64 = 5;
/// The kind of a tower non-elementarity proof.
pub const KIND_TOWER_NONELEMENTARY: u64 = 6;
/// The kind of a logarithmic antiderivative.
pub const KIND_LOG_ELEMENTARY: u64 = 7;
/// The kind of a logarithmic non-elementarity proof.
pub const KIND_LOG_NONELEMENTARY: u64 = 8;
/// The kind of a hyperexponential antiderivative.
pub const KIND_HYPER_ELEMENTARY: u64 = 9;
/// The kind of a hyperexponential non-elementarity proof.
pub const KIND_HYPER_NONELEMENTARY: u64 = 10;

const FAIL: Code = Code::VerificationFailed;

/// Reads a proof's tree: the kind, the bytes within their bounds, then `read` on the evidence. The evidence read must
/// re-encode to the same bytes (`write`), so every value was in canonical form.
fn read_proof<T>(
    ctx: &mut Ctx,
    kinds: [u64; 2],
    bytes: &[u8],
    bounds: Bounds,
    read: impl FnOnce(&mut Dec<'_>, &N) -> Res<T>,
    write: impl FnOnce(&mut Enc<'_>, &T) -> Res<(u64, N)>,
) -> Res<T> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    demand(kinds.contains(&kind), Code::InvalidInput, "another proof kind")?;
    let root = tree::decode(ctx, kind, bytes, bounds)?;
    let value = read(&mut Dec::new(ctx), &root)?;
    let (again, tree) = write(&mut Enc::new(ctx), &value)?;
    demand(
        again == kind && tree::encode(ctx, kind, &tree)? == bytes,
        Code::InvalidInput,
        "non-canonical proof evidence",
    )?;
    Ok(value)
}

// ---------------------------------------------------------------------------------------------------------------
// Towers (kinds 5 and 6).

/// An integrand in a tower: the tower's constructions, bottom first (a first level by its admitted argument in
/// Q(x)), and the integrand in the top field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerProblem {
    /// The constructions.
    pub constructions: Vec<Construction>,
    /// The integrand.
    pub input: Element,
}

/// A tower answer's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TowerAnswer {
    /// An antiderivative (kind 5).
    Elementary(alloc::boxed::Box<CompactElementary>),
    /// No elementary antiderivative (kind 6): the compact negative decision.
    NonElementary(TranscendentalDecision),
}

/// A tower proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerProof {
    /// The tower with its admission evidence.
    pub tower: CertifiedTower,
    /// The integrand.
    pub input: Element,
    /// The answer's evidence.
    pub answer: TowerAnswer,
}

/// A tower's constructions, bottom first: the tower part of its problems.
pub fn constructions(ctx: &mut Ctx, tower: &CertifiedTower) -> Res<Vec<Construction>> {
    (0..tower.proofs().len())
        .map(|i| level_construction(ctx, tower, i))
        .collect()
}

/// The construction of a tower's level `i`.
fn level_construction(ctx: &mut Ctx, tower: &CertifiedTower, i: usize) -> Res<Construction> {
    let base = CertifiedTower::rational_functions();
    Ok(match &tower.proofs()[i] {
        LevelProof::FirstLevel(f) => match &**f {
            FirstLevel::Exponential(a) => Construction::Exponential(from_qx(ctx, base.tower(), &a.argument)?),
            FirstLevel::Logarithmic(a) => Construction::Logarithm(from_qx(ctx, base.tower(), &a.argument)?),
        },
        LevelProof::Recursive(e) => e.construction.clone(),
        LevelProof::Structured(e) => e.construction.clone(),
    })
}

/// Checks a tower proof against its problem, with every producer refused by the context's mode.
pub fn check_tower(ctx: &mut Ctx, problem: &TowerProblem, proof: &TowerProof) -> Res<()> {
    let tower = &proof.tower;
    demand(
        tower.proofs().len() == problem.constructions.len() && proof.input == problem.input,
        FAIL,
        "the proof belongs to another problem",
    )?;
    for (i, c) in problem.constructions.iter().enumerate() {
        demand(
            level_construction(ctx, tower, i)? == *c,
            FAIL,
            "the proof belongs to another tower",
        )?;
    }
    match &proof.answer {
        TowerAnswer::Elementary(c) => {
            demand(c.input == proof.input, FAIL, "compact proof integrand")?;
            verify_compact_elementary(ctx, tower, &proof.input, c)
        }
        TowerAnswer::NonElementary(d) => {
            demand(
                d.top()?.kind == DecisionKind::NonElementary,
                FAIL,
                "a non-elementarity proof of an elementary integrand",
            )?;
            verify_transcendental_decision(ctx, tower, &proof.input, d)
        }
    }
}

fn write_tower(x: &mut Enc<'_>, proof: &TowerProof) -> Res<(u64, N)> {
    let t = proof.tower.tower();
    let top = proof.tower.height();
    let (kind, answer) = match &proof.answer {
        TowerAnswer::Elementary(c) => (KIND_TOWER_ELEMENTARY, write::compact_elementary(x, t, top, c)?),
        TowerAnswer::NonElementary(d) => (KIND_TOWER_NONELEMENTARY, write::decision(x, t, d)?),
    };
    Ok((
        kind,
        list(alloc::vec![
            write::tower(x, &proof.tower)?,
            encode::el(&proof.input),
            answer
        ]),
    ))
}

/// The canonical bytes of a tower proof.
pub fn encode_tower(ctx: &mut Ctx, proof: &TowerProof) -> Res<Vec<u8>> {
    let (kind, root) = write_tower(&mut Enc::new(ctx), proof)?;
    tree::encode(ctx, kind, &root)
}

/// Reads a tower proof within `bounds`; its tower is rebuilt by verifying each admission.
pub fn decode_tower(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<TowerProof> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    read_proof(
        ctx,
        [KIND_TOWER_ELEMENTARY, KIND_TOWER_NONELEMENTARY],
        bytes,
        bounds,
        |d, n| {
            let x = items(n, 3, "tower proof")?;
            let tower = read::tower(d, &x[0])?;
            let (t, top) = (tower.tower().clone(), tower.height());
            let input = el(&x[1], top, "tower proof integrand")?;
            let answer = if kind == KIND_TOWER_ELEMENTARY {
                TowerAnswer::Elementary(alloc::boxed::Box::new(read::compact_elementary(d, &t, &x[2], top)?))
            } else {
                TowerAnswer::NonElementary(read::decision(d, &t, &x[2], top)?)
            };
            Ok(TowerProof { tower, input, answer })
        },
        write_tower,
    )
}

/// Exports a tower proof: checks it against its problem, then encodes it.
pub fn export_tower(ctx: &mut Ctx, problem: &TowerProblem, proof: &TowerProof) -> Res<Vec<u8>> {
    check_tower(ctx, problem, proof)?;
    encode_tower(ctx, proof)
}

/// Replays a tower proof against its separately supplied problem; no producer runs.
pub fn replay_tower(ctx: &mut Ctx, problem: &TowerProblem, bytes: &[u8], bounds: Bounds) -> Res<TowerProof> {
    ctx.forbid_producers();
    let proof = decode_tower(ctx, bytes, bounds)?;
    check_tower(ctx, problem, &proof)?;
    Ok(proof)
}

// ---------------------------------------------------------------------------------------------------------------
// One logarithm (kinds 7 and 8).

/// An integrand in Q(x)(t), t = log a.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogProblem {
    /// a.
    pub argument: QxElement,
    /// The integrand.
    pub input: FirstElement,
}

/// A logarithmic proof: the field with its admission, the integrand and the decision's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogProof {
    /// Q(x)(t) with t's admission.
    pub field: LogarithmicField,
    /// The integrand.
    pub input: FirstElement,
    /// The decision.
    pub candidate: LogCandidate,
}

/// Checks a logarithmic proof against its problem.
pub fn check_log(ctx: &mut Ctx, problem: &LogProblem, proof: &LogProof) -> Res<()> {
    let k = qx()?;
    check_logarithm(ctx, &k, &proof.field.field, &proof.field.admission)?;
    demand(
        proof.field.admission.argument == problem.argument && proof.input == problem.input,
        FAIL,
        "the proof belongs to another problem",
    )?;
    verify_log_candidate(ctx, &proof.field, &proof.input, &proof.candidate)
}

fn write_log(x: &mut Enc<'_>, proof: &LogProof) -> Res<(u64, N)> {
    let kind = if proof.candidate.kind == LogKind::Elementary {
        KIND_LOG_ELEMENTARY
    } else {
        KIND_LOG_NONELEMENTARY
    };
    let root = list(alloc::vec![
        write::logarithmic_admission(x.ctx, &proof.field.admission)?,
        write::first(x.ctx, &proof.input)?,
        write::log_candidate(x.ctx, &proof.candidate)?,
    ]);
    Ok((kind, root))
}

/// The canonical bytes of a logarithmic proof.
pub fn encode_log(ctx: &mut Ctx, proof: &LogProof) -> Res<Vec<u8>> {
    let (kind, root) = write_log(&mut Enc::new(ctx), proof)?;
    tree::encode(ctx, kind, &root)
}

/// The variable of the logarithm in a proof's field.
const LOG_VARIABLE: &str = "t";

/// Reads a logarithmic proof within `bounds`.
pub fn decode_log(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<LogProof> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    let proof = read_proof(
        ctx,
        [KIND_LOG_ELEMENTARY, KIND_LOG_NONELEMENTARY],
        bytes,
        bounds,
        |d, n| {
            let x = items(n, 3, "logarithmic proof")?;
            let admission = read::logarithmic_admission(d.ctx, &x[0])?;
            let field = read::logarithmic_field(d.ctx, LOG_VARIABLE, admission)?;
            let input = read::first(d.ctx, &field.field, &x[1])?;
            let candidate = read::log_candidate(d.ctx, &field, &x[2])?;
            Ok(LogProof {
                field,
                input,
                candidate,
            })
        },
        write_log,
    )?;
    let elementary = proof.candidate.kind == LogKind::Elementary;
    demand(
        elementary == (kind == KIND_LOG_ELEMENTARY),
        Code::InvalidInput,
        "logarithmic proof kind",
    )?;
    Ok(proof)
}

/// Exports a logarithmic proof: checks it against its problem, then encodes it.
pub fn export_log(ctx: &mut Ctx, problem: &LogProblem, proof: &LogProof) -> Res<Vec<u8>> {
    check_log(ctx, problem, proof)?;
    encode_log(ctx, proof)
}

/// Replays a logarithmic proof against its separately supplied problem; no producer runs.
pub fn replay_log(ctx: &mut Ctx, problem: &LogProblem, bytes: &[u8], bounds: Bounds) -> Res<LogProof> {
    ctx.forbid_producers();
    let proof = decode_log(ctx, bytes, bounds)?;
    check_log(ctx, problem, &proof)?;
    Ok(proof)
}

// ---------------------------------------------------------------------------------------------------------------
// ∫ b·e^r (kinds 9 and 10).

/// ∫ b·e^r with b, r in Q(x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperProblem {
    /// b.
    pub coefficient: QxElement,
    /// r.
    pub exponent: QxElement,
}

/// A hyperexponential proof: the problem it was made for and the decision's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperProof {
    /// The problem.
    pub problem: HyperProblem,
    /// The decision.
    pub decision: HyperDecision,
}

/// Checks a hyperexponential proof against its problem.
pub fn check_hyper(ctx: &mut Ctx, problem: &HyperProblem, proof: &HyperProof) -> Res<()> {
    demand(proof.problem == *problem, FAIL, "the proof belongs to another problem")?;
    let k = qx()?;
    verify_hyperexponential(ctx, &k, &problem.coefficient, &problem.exponent, &proof.decision)
}

fn write_hyper(x: &mut Enc<'_>, proof: &HyperProof) -> Res<(u64, N)> {
    let kind = if proof.decision.primitive.is_some() {
        KIND_HYPER_ELEMENTARY
    } else {
        KIND_HYPER_NONELEMENTARY
    };
    let root = list(alloc::vec![
        encode::qx(x.ctx, &proof.problem.coefficient)?,
        encode::qx(x.ctx, &proof.problem.exponent)?,
        write::hyper(x.ctx, &proof.decision)?,
    ]);
    Ok((kind, root))
}

/// The canonical bytes of a hyperexponential proof.
pub fn encode_hyper(ctx: &mut Ctx, proof: &HyperProof) -> Res<Vec<u8>> {
    let (kind, root) = write_hyper(&mut Enc::new(ctx), proof)?;
    tree::encode(ctx, kind, &root)
}

/// Reads a hyperexponential proof within `bounds`.
pub fn decode_hyper(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<HyperProof> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    let proof = read_proof(
        ctx,
        [KIND_HYPER_ELEMENTARY, KIND_HYPER_NONELEMENTARY],
        bytes,
        bounds,
        |d, n| {
            let x = items(n, 3, "hyperexponential proof")?;
            let k = qx()?;
            Ok(HyperProof {
                problem: HyperProblem {
                    coefficient: read_qx(d.ctx, &x[0])?,
                    exponent: read_qx(d.ctx, &x[1])?,
                },
                decision: read::hyper(d.ctx, &k, &x[2])?,
            })
        },
        write_hyper,
    )?;
    demand(
        proof.decision.primitive.is_some() == (kind == KIND_HYPER_ELEMENTARY),
        Code::InvalidInput,
        "hyperexponential proof kind",
    )?;
    Ok(proof)
}

/// Exports a hyperexponential proof: checks it against its problem, then encodes it.
pub fn export_hyper(ctx: &mut Ctx, proof: &HyperProof) -> Res<Vec<u8>> {
    check_hyper(ctx, &proof.problem, proof)?;
    encode_hyper(ctx, proof)
}

/// Replays a hyperexponential proof against its separately supplied problem; no producer runs.
pub fn replay_hyper(ctx: &mut Ctx, problem: &HyperProblem, bytes: &[u8], bounds: Bounds) -> Res<HyperProof> {
    ctx.forbid_producers();
    let proof = decode_hyper(ctx, bytes, bounds)?;
    check_hyper(ctx, problem, &proof)?;
    Ok(proof)
}

#[cfg(test)]
mod tests;
