// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT3 G4b): the transcendental decision over a certified tower of logarithms and exponentials (port of the
//! producer of `core/transcendental-decision.ts`, rule `recursive-exp-log-liouville-v1`): whether ∫ f has an elementary
//! antiderivative over Q(x)(t_1)…(t_k), and if so, one.
//!
//! The decision goes down the tower one level at a time, then back up:
//! - **Down, at a level h ≥ 2:** Hermite reduction in t (PORT2's [`crate::first_hermite`] over the level); the
//!   residues of the residual (G4a), where a nonconstant residue is the normal-residue obstruction; the log terms and
//!   what remains, the polynomial part's reduction at a logarithmic level (an unsolvable leading coefficient is the
//!   logarithmic-coefficient obstruction) or the Laurent part's at an exponential one (an unsolvable component is the
//!   exponential-component obstruction), which leaves an element one level down to decide.
//! - **At the bottom,** Q(x): PORT1's rational decision, whose answer is always elementary.
//! - **Up:** a level whose remainder below is not elementary is not elementary either (the parent-decision
//!   obstruction); otherwise its antiderivative is its field parts, its log terms and the remainder's antiderivative
//!   carried up (G4a's bridge).
//!
//! The levels are kept in a list, top first: neither building nor dropping a decision recurses with the tower's
//! height (PORT-DESIGN1). Each level carries TypeScript's conditions: its own, then its parent's, its polynomial steps'
//! and its Laurent steps', each under its path prefix. Every elementary level is checked: its antiderivative's
//! derivative is its input. TypeScript's full independent verifier is G5's (owner's plan, 2026-12-08).

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use crate::decision::{Candidate, rational_candidate};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::first_hermite::{FirstHermite, first_hermite};
use crate::first_primitive::FirstPrimitive;
use crate::primitive::FormalDomain;
use crate::restrictions::{concatenate, prefix};
use crate::tower::{Element, Kind};
use crate::tower_admission::{CertifiedTower, Construction, LevelProof};
use crate::tower_conditions::{Mode, TowerConditions, classify, embed_classified, transcendental_conditions};
use crate::tower_decision_check::{
    LevelEvidence, PrimitiveDerivative, certify_primitive, certify_residue_chain, level_derivative,
};
use crate::tower_field::{from_level, level_field, to_level};
use crate::tower_level::{
    LaurentReduction, Level, PolynomialReduction, TowerResidue, embed_parent, embed_rational_level, reduce_laurent,
    reduce_polynomial, tower_residues,
};
use crate::tower_relations::{qx, to_qx};

/// The rule (`TRANSCENDENTAL_RULE`).
pub const TRANSCENDENTAL_RULE: &str = "recursive-exp-log-liouville-v1";

/// Elementary or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    /// An elementary antiderivative exists in the field, up to logarithms.
    Elementary,
    /// No elementary antiderivative.
    NonElementary,
}

/// What the level is (`stage`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Q(x).
    Rational,
    /// A logarithmic level.
    Logarithmic,
    /// An exponential level.
    Exponential,
}

/// Why a level is not elementary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObstructionKind {
    /// A residue that is not constant.
    NormalResidue,
    /// A polynomial coefficient without an antiderivative of the right form.
    LogarithmicCoefficient,
    /// A Laurent component without a solution of its Risch equation.
    ExponentialComponent,
    /// The remainder one level down is not elementary.
    ParentDecision,
}

impl ObstructionKind {
    /// TypeScript's name.
    pub fn name(self) -> &'static str {
        match self {
            ObstructionKind::NormalResidue => "normal-residue",
            ObstructionKind::LogarithmicCoefficient => "logarithmic-coefficient",
            ObstructionKind::ExponentialComponent => "exponential-component",
            ObstructionKind::ParentDecision => "parent-decision",
        }
    }
}

/// An obstruction at a level (`TranscendentalObstruction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obstruction {
    /// Its kind.
    pub kind: ObstructionKind,
    /// The residue coefficient's or the failing step's index.
    pub index: Option<usize>,
    /// The level's height.
    pub level: usize,
}

/// The log terms of the residues and what remains (`TranscendentalRemainder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remainder {
    /// The log terms, as a primitive with no field part.
    pub logarithms: FirstPrimitive<Element>,
    /// Laurent part + residual − D(log terms), at this level.
    pub value: Element,
}

/// The decision at one level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelDecision {
    /// The level's height.
    pub height: usize,
    /// Rational, logarithmic or exponential.
    pub stage: Stage,
    /// Elementary or not.
    pub kind: DecisionKind,
    /// The input at this level.
    pub input: Element,
    /// PORT1's decision, at Q(x).
    pub rational: Option<Candidate>,
    /// Hermite reduction in t.
    pub hermite: Option<FirstHermite<Element>>,
    /// The residues of the residual.
    pub residue: Option<TowerResidue>,
    /// The log terms and what remains.
    pub remainder: Option<Remainder>,
    /// The polynomial reduction (logarithmic level).
    pub polynomial: Option<PolynomialReduction>,
    /// The Laurent reduction (exponential level).
    pub laurent: Option<LaurentReduction>,
    /// The antiderivative one level down, carried up.
    pub embedding: Option<FirstPrimitive<Element>>,
    /// The antiderivative, when elementary.
    pub primitive: Option<FirstPrimitive<Element>>,
    /// Why not, when not elementary.
    pub obstruction: Option<Obstruction>,
    /// The conditions.
    pub conditions: TowerConditions,
    /// The evidence its verifier reads (PORT3 G5b).
    pub evidence: LevelEvidence,
}

/// The decision: one entry per level reached, top first (TypeScript's `parent` chain).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscendentalDecision {
    /// The levels, from the input's down to where the decision stopped.
    pub levels: Vec<LevelDecision>,
}

impl TranscendentalDecision {
    /// The top level's decision.
    pub fn top(&self) -> Res<&LevelDecision> {
        match self.levels.first() {
            Some(l) => Ok(l),
            None => fail(Code::VerificationFailed, "empty transcendental decision"),
        }
    }
}

/// The decision requires every level to be a logarithm or an exponential (`requireExpLogTower`).
pub(crate) fn require_exp_log(certified: &CertifiedTower) -> Res<()> {
    for proof in certified.proofs() {
        if let LevelProof::Recursive(e) = proof
            && matches!(
                e.construction,
                Construction::Primitive(_) | Construction::Hyperexponential(_)
            )
        {
            // TypeScript's `UnsupportedTranscendentalTower` is a domain mismatch.
            return fail(
                Code::DomainMismatch,
                "unsupported general differential-rule construction in exp/log integration",
            );
        }
    }
    Ok(())
}

/// A level's work on the way down: what it computed, and its input below when it did not stop.
struct Down {
    height: usize,
    stage: Stage,
    input: Element,
    hermite: FirstHermite<Element>,
    residue: Option<TowerResidue>,
    remainder: Remainder,
    polynomial: Option<PolynomialReduction>,
    laurent: Option<LaurentReduction>,
    evidence: LevelEvidence,
}

/// One level on the way down: either it stops (a decision) or it hands an element to the level below.
enum Step {
    Stop(Box<LevelDecision>),
    Continue(Box<(Down, Element)>),
}

pub(crate) fn stage(certified: &CertifiedTower, h: usize) -> Stage {
    if h == 1 {
        Stage::Rational
    } else if certified.tower().levels[h - 2].kind == Kind::Logarithmic {
        Stage::Logarithmic
    } else {
        Stage::Exponential
    }
}

/// The conditions of a level (`transcendentalDecisionConditions`).
pub(crate) fn level_conditions(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    field: &Level<'_>,
    d: &LevelDecision,
    parent: Option<&TowerConditions>,
) -> Res<TowerConditions> {
    let (tower, h) = (certified.tower(), d.height);
    let here = certified.truncated(h)?;
    let retained = match (&d.primitive, &d.hermite) {
        (Some(p), _) => Some(p.clone()),
        (None, Some(hermite)) => {
            let mut part = hermite.field_part.clone();
            if let Some(p) = &d.polynomial {
                let extra = to_level(ctx, field, &p.field_part)?;
                part = field.add(ctx, &part, &extra)?;
            }
            if let Some(l) = &d.laurent {
                let extra = to_level(ctx, field, &l.field_part)?;
                part = field.add(ctx, &part, &extra)?;
            }
            let terms = d
                .remainder
                .as_ref()
                .map(|r| r.logarithms.terms.clone())
                .unwrap_or_default();
            Some(FirstPrimitive {
                field_part: part,
                terms,
            })
        }
        (None, None) => None,
    };
    let own = transcendental_conditions(ctx, &here, &d.input, retained.as_ref().map(|p| (field, p)))?;
    let mut parts = vec![own];
    if let Some(cs) = parent {
        let embedded = embed_classified(ctx, tower, (h - 1, h), cs)?;
        parts.push(prefix(ctx, "parent.", embedded)?);
    }
    if let Some(p) = &d.polynomial {
        for (i, step) in p.steps.iter().enumerate() {
            let mapped = classify(ctx, tower, (h - 1, h), &step.limited.conditions, Mode::Subsidiary)?;
            parts.push(prefix(ctx, &format!("polynomial.{i}."), mapped)?);
        }
    }
    if let Some(l) = &d.laurent {
        for (i, step) in l.steps.iter().enumerate() {
            let mapped = classify(ctx, tower, (h - 1, h), &step.rde.conditions, Mode::Subsidiary)?;
            parts.push(prefix(ctx, &format!("laurent.{i}."), mapped)?);
        }
    }
    concatenate(ctx, parts)
}

/// An elementary level's check: its antiderivative's derivative is its input, with the derivative's evidence.
fn check_primitive(
    ctx: &mut Ctx,
    field: &Level<'_>,
    p: &FirstPrimitive<Element>,
    input: &Element,
) -> Res<PrimitiveDerivative> {
    let d = certify_primitive(ctx, field, p)?;
    demand(
        d.derivative == *input,
        Code::VerificationFailed,
        "transcendental antiderivative derivative",
    )?;
    Ok(d)
}

/// The decision at Q(x): PORT1's rational antiderivative, carried into level 1.
fn rational_level(ctx: &mut Ctx, certified: &CertifiedTower, input: &Element) -> Res<LevelDecision> {
    let tower = certified.tower();
    let field = level_field(tower, 1)?;
    let o = FormalDomain::new("x")?;
    let q = to_qx(ctx, &qx()?, input)?;
    let candidate = rational_candidate(ctx, &o, &q)?;
    let primitive = embed_rational_level(ctx, &o, &field, &candidate)?;
    let derivative = check_primitive(ctx, &field, &primitive, input)?;
    let mut d = LevelDecision {
        height: 1,
        stage: Stage::Rational,
        kind: DecisionKind::Elementary,
        input: input.clone(),
        rational: Some(candidate),
        hermite: None,
        residue: None,
        remainder: None,
        polynomial: None,
        laurent: None,
        embedding: None,
        primitive: Some(primitive),
        obstruction: None,
        conditions: crate::restrictions::empty(),
        evidence: LevelEvidence {
            primitive: Some(derivative),
            ..LevelEvidence::default()
        },
    };
    d.conditions = level_conditions(ctx, certified, &field, &d, None)?;
    Ok(d)
}

/// One level on the way down (h ≥ 2).
fn down(ctx: &mut Ctx, certified: &CertifiedTower, h: usize, input: &Element) -> Res<Step> {
    let tower = certified.tower();
    let field = level_field(tower, h)?;
    let stage = stage(certified, h);
    let f = to_level(ctx, &field, input)?;
    let hermite = first_hermite(ctx, &field, &f)?;
    let mut evidence = LevelEvidence {
        hermite: Some(level_derivative(ctx, &field, &hermite.field_part)?),
        ..LevelEvidence::default()
    };
    let residue = if field.is_zero(&hermite.residual) {
        None
    } else {
        Some(tower_residues(ctx, &field, &hermite.residual)?)
    };
    let stop = |ctx: &mut Ctx, kind: ObstructionKind, index: Option<usize>, parts: Stopped| -> Res<Step> {
        let mut d = LevelDecision {
            height: h,
            stage,
            kind: DecisionKind::NonElementary,
            input: input.clone(),
            rational: None,
            hermite: Some(parts.hermite),
            residue: parts.residue,
            remainder: parts.remainder,
            polynomial: parts.polynomial,
            laurent: parts.laurent,
            embedding: None,
            primitive: None,
            obstruction: Some(Obstruction { kind, index, level: h }),
            conditions: crate::restrictions::empty(),
            evidence: parts.evidence,
        };
        d.conditions = level_conditions(ctx, certified, &field, &d, None)?;
        Ok(Step::Stop(Box::new(d)))
    };
    if let Some((index, r)) = residue.as_ref().and_then(|r| r.residue.nonconstant.map(|i| (i, r))) {
        evidence.chain = Some(certify_residue_chain(
            ctx,
            &field,
            &hermite.residual,
            &r.residue.monic,
            index,
        )?);
        let parts = Stopped {
            hermite,
            residue,
            remainder: None,
            polynomial: None,
            laurent: None,
            evidence,
        };
        return stop(ctx, ObstructionKind::NormalResidue, Some(index), parts);
    }
    let terms = residue.as_ref().map(|r| r.residue.terms.clone()).unwrap_or_default();
    let logarithms = FirstPrimitive {
        field_part: field.zero(),
        terms,
    };
    let ld = certify_primitive(ctx, &field, &logarithms)?;
    let dl = to_level(ctx, &field, &ld.derivative)?;
    evidence.logarithms = Some(ld);
    let sum = field.add(ctx, &hermite.laurent, &hermite.residual)?;
    let value = field.sub(ctx, &sum, &dl)?;
    let value = from_level(ctx, &field, &value)?;
    let remainder = Remainder { logarithms, value };
    let (mut polynomial, mut laurent) = (None, None);
    let (below, failure) = if stage == Stage::Logarithmic {
        let p = reduce_polynomial(ctx, tower, h, &remainder.value)?;
        let r = (p.remainder.clone(), p.failure);
        polynomial = Some(p);
        r
    } else {
        let l = reduce_laurent(ctx, tower, h, &remainder.value)?;
        let r = (Some(l.remainder.clone()), l.failure);
        laurent = Some(l);
        r
    };
    if let Some(index) = failure {
        let kind = if stage == Stage::Logarithmic {
            ObstructionKind::LogarithmicCoefficient
        } else {
            ObstructionKind::ExponentialComponent
        };
        let parts = Stopped {
            hermite,
            residue,
            remainder: Some(remainder),
            polynomial,
            laurent,
            evidence,
        };
        return stop(ctx, kind, Some(index), parts);
    }
    let Some(below) = below else {
        return fail(Code::VerificationFailed, "parent remainder coverage");
    };
    Ok(Step::Continue(Box::new((
        Down {
            height: h,
            stage,
            input: input.clone(),
            hermite,
            residue,
            remainder,
            polynomial,
            laurent,
            evidence,
        },
        below,
    ))))
}

/// The parts a level computed before it stopped.
struct Stopped {
    hermite: FirstHermite<Element>,
    residue: Option<TowerResidue>,
    remainder: Option<Remainder>,
    polynomial: Option<PolynomialReduction>,
    laurent: Option<LaurentReduction>,
    evidence: LevelEvidence,
}

/// One level on the way up, given the decision one level down.
fn up(ctx: &mut Ctx, certified: &CertifiedTower, d: Down, below: &LevelDecision) -> Res<LevelDecision> {
    let tower = certified.tower();
    let h = d.height;
    let field = level_field(tower, h)?;
    let mut out = LevelDecision {
        height: h,
        stage: d.stage,
        kind: DecisionKind::NonElementary,
        input: d.input,
        rational: None,
        hermite: Some(d.hermite),
        residue: d.residue,
        remainder: Some(d.remainder),
        polynomial: d.polynomial,
        laurent: d.laurent,
        embedding: None,
        primitive: None,
        obstruction: None,
        conditions: crate::restrictions::empty(),
        evidence: d.evidence,
    };
    match (&below.kind, &below.primitive) {
        (DecisionKind::Elementary, Some(p)) => {
            let lower = level_field(tower, h - 1)?;
            let embedding = embed_parent(ctx, &field, &lower, p)?;
            let hermite = out
                .hermite
                .as_ref()
                .map(|x| x.field_part.clone())
                .unwrap_or_else(|| field.zero());
            let reduction = match (&out.polynomial, &out.laurent) {
                (Some(p), _) => p.field_part.clone(),
                (None, Some(l)) => l.field_part.clone(),
                (None, None) => tower.zero(h),
            };
            let reduction = to_level(ctx, &field, &reduction)?;
            let part = field.add(ctx, &reduction, &embedding.field_part)?;
            let part = field.add(ctx, &hermite, &part)?;
            let mut terms = out
                .remainder
                .as_ref()
                .map(|r| r.logarithms.terms.clone())
                .unwrap_or_default();
            terms.extend(embedding.terms.iter().cloned());
            let primitive = FirstPrimitive {
                field_part: part,
                terms,
            };
            out.evidence.primitive = Some(check_primitive(ctx, &field, &primitive, &out.input)?);
            out.kind = DecisionKind::Elementary;
            out.embedding = Some(embedding);
            out.primitive = Some(primitive);
        }
        _ => {
            out.obstruction = Some(Obstruction {
                kind: ObstructionKind::ParentDecision,
                index: None,
                level: h,
            });
        }
    }
    out.conditions = level_conditions(ctx, certified, &field, &out, Some(&below.conditions))?;
    Ok(out)
}

/// Decides ∫ f over a certified tower of logarithms and exponentials (`produceTranscendentalCandidate`).
pub fn integrate_transcendental(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    input: &Element,
) -> Res<TranscendentalDecision> {
    require_exp_log(certified)?;
    let tower = certified.tower();
    let height = certified.height();
    tower.check(ctx, height, input)?;
    let (mut pending, mut h, mut current) = (Vec::new(), height, input.clone());
    let bottom = loop {
        ctx.tick(1)?;
        if h == 1 {
            break rational_level(ctx, certified, &current)?;
        }
        match down(ctx, certified, h, &current)? {
            Step::Stop(d) => break *d,
            Step::Continue(next) => {
                let (work, below) = *next;
                pending.push(work);
                current = below;
                h -= 1;
            }
        }
    };
    let mut levels = vec![bottom];
    while let Some(work) = pending.pop() {
        ctx.tick(1)?;
        let below = levels
            .last()
            .unwrap_or_else(|| unreachable!("the bottom level is always present"));
        let next = up(ctx, certified, work, below)?;
        levels.push(next);
    }
    levels.reverse();
    Ok(TranscendentalDecision { levels })
}

#[cfg(test)]
mod tests;
