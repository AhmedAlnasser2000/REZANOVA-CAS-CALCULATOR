// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G4a): the transcendental decision's conditions (ports of `core/transcendental-conditions.ts` and
//! `core/restriction-classification.ts`).
//!
//! The decision's conditions are the recursive conditions ([`crate::conditions`]) of its sources, each classified into
//! one of TypeScript's four categories by its full path, read through a finite state as the shared prefixes accumulate
//! (so shared subtrees are classified once per state):
//! - a path beginning `construction.` is a construction condition;
//! - a subsidiary decision's conditions (limited integration's, the RDE's) are coefficient denominators;
//! - a logarithm argument whose path passed `.norm` is a log norm;
//! - a path that passed `.numerator.` or `.denominator.` is a coefficient denominator; otherwise an outer denominator.
//!
//! The sources: the tower's construction (each level's rate and argument), the input, each first-level exponential's
//! aliases, each logarithmic level's argument numerator and denominator (for first-level and recursive admissions, as
//! TypeScript reads them), and the antiderivative's field part, log arguments and log norms.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::conditions::{ConditionKind, ConditionSource, Conditions, conditions, tower_sources};
use crate::execution::{Code, Ctx, Res, demand};
use crate::first_primitive::{Category, FirstPrimitive};
use crate::restrictions::{Restriction, Restrictions, map};
use crate::tower::{Element, Kind, Tower};
use crate::tower_admission::{CertifiedTower, FirstLevel, LevelProof};
use crate::tower_field::from_level;
use crate::tower_level::Level;
use crate::tower_relations::from_qx;

/// A classified condition: a value of the decision's field that must not vanish (`FirstLevelCondition` over a tower).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerCondition {
    /// Its category.
    pub category: Category,
    /// Its path.
    pub path: String,
    /// The value.
    pub value: Element,
}

impl Restriction for TowerCondition {
    fn path(&self) -> &str {
        &self.path
    }
    fn with_path(&self, path: String) -> Self {
        TowerCondition {
            category: self.category,
            path,
            value: self.value.clone(),
        }
    }
}

/// The decision's conditions (`TranscendentalConditions`).
pub type TowerConditions = Restrictions<TowerCondition>;

/// How conditions are classified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The decision's own.
    Native,
    /// A subsidiary decision's (limited integration's, the RDE's).
    Subsidiary,
}

const CONSTRUCTION: &str = "construction.";
const PATTERNS: [&str; 3] = [".norm", ".numerator.", ".denominator."];
/// The longest pattern less one: enough of the path's end to find a pattern across a prefix boundary.
const TAIL: usize = 12;

/// The path read so far: its first characters, its last ones, and whether it passed `.norm` or a coefficient.
#[derive(Clone, Debug)]
struct State {
    head: String,
    tail: String,
    norm: bool,
    coefficient: bool,
}

fn advance(state: &State, text: &str) -> State {
    let joined = format!("{}{text}", state.tail);
    let head: String = format!("{}{text}", state.head)
        .chars()
        .take(CONSTRUCTION.len())
        .collect();
    let skip = joined.chars().count().saturating_sub(TAIL);
    State {
        head,
        tail: joined.chars().skip(skip).collect(),
        norm: state.norm || joined.contains(PATTERNS[0]),
        coefficient: state.coefficient || joined.contains(PATTERNS[1]) || joined.contains(PATTERNS[2]),
    }
}

fn key(state: &State) -> String {
    format!(
        "{}\u{1}{}\u{1}{}\u{1}{}",
        state.head, state.tail, state.norm, state.coefficient
    )
}

fn initial() -> State {
    State {
        head: String::new(),
        tail: String::new(),
        norm: false,
        coefficient: false,
    }
}

/// Classifies recursive conditions whose values lie at height `from` into conditions of height `to`
/// (`classifyRestrictions`).
pub fn classify(
    ctx: &mut Ctx,
    tower: &Tower,
    (from, to): (usize, usize),
    entries: &Conditions,
    mode: Mode,
) -> Res<TowerConditions> {
    map(ctx, entries, initial(), key, advance, |ctx, entry, state| {
        let end = advance(state, &entry.path);
        let category = if end.head == CONSTRUCTION {
            Category::Construction
        } else if mode == Mode::Subsidiary {
            Category::CoefficientDenominator
        } else if end.norm && entry.kind == ConditionKind::LogarithmArgument {
            Category::LogNorm
        } else if end.coefficient {
            Category::CoefficientDenominator
        } else {
            Category::OuterDenominator
        };
        let value = tower.embed(ctx, from, to, &entry.value)?;
        demand(
            !tower.is_zero(&value),
            Code::VerificationFailed,
            "zero evaluation restriction",
        )?;
        ctx.allocate(4)?;
        Ok(TowerCondition {
            category,
            path: entry.path.clone(),
            value,
        })
    })
}

/// Classified conditions of height `from` embedded into height `to`, their categories kept
/// (`embedClassifiedRestrictions`).
pub fn embed_classified(
    ctx: &mut Ctx,
    tower: &Tower,
    (from, to): (usize, usize),
    entries: &TowerConditions,
) -> Res<TowerConditions> {
    map(
        ctx,
        entries,
        (),
        |_| String::new(),
        |_, _| (),
        |ctx, entry, _| {
            let value = tower.embed(ctx, from, to, &entry.value)?;
            demand(
                !tower.is_zero(&value),
                Code::VerificationFailed,
                "zero evaluation restriction",
            )?;
            ctx.allocate(4)?;
            Ok(TowerCondition {
                category: entry.category,
                path: entry.path.clone(),
                value,
            })
        },
    )
}

/// The argument a level's proof reads (`first-level`'s or a recursive construction's; none for a structured one).
fn proof_argument(ctx: &mut Ctx, tower: &Tower, proof: &LevelProof) -> Res<Option<Element>> {
    Ok(match proof {
        LevelProof::FirstLevel(f) => Some(match &**f {
            FirstLevel::Exponential(a) => from_qx(ctx, tower, &a.argument)?,
            FirstLevel::Logarithmic(a) => from_qx(ctx, tower, &a.argument)?,
        }),
        LevelProof::Recursive(e) => Some(e.construction.argument().clone()),
        LevelProof::Structured(_) => None,
    })
}

/// The conditions of a decision for `input` over a certified tower, with its antiderivative when there is one
/// (`transcendentalConditions`).
pub fn transcendental_conditions(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    input: &Element,
    primitive: Option<(&Level<'_>, &FirstPrimitive<Element>)>,
) -> Res<TowerConditions> {
    let (tower, h) = (certified.tower(), certified.height());
    let source = |path: String, height: usize, value: Element, nonzero: bool| ConditionSource {
        path,
        height,
        value,
        nonzero,
    };
    let mut sources = tower_sources(ctx, tower, h)?;
    sources.push(source("input".into(), h, input.clone(), false));
    for v in (2..=h).rev() {
        ctx.tick(1)?;
        let proof = &certified.proofs()[v - 2];
        if let LevelProof::FirstLevel(f) = proof
            && let FirstLevel::Exponential(a) = &**f
        {
            for (i, alias) in a.arguments.iter().enumerate() {
                let value = from_qx(ctx, tower, alias)?;
                sources.push(source(format!("construction.{v}.alias.{i}"), 1, value, false));
            }
        }
        if tower.levels[v - 2].kind == Kind::Logarithmic
            && let Some(a) = proof_argument(ctx, tower, proof)?
        {
            let (n, d) = tower.view(ctx, v - 1, &a)?;
            let one = alloc::vec![tower.one(v - 2)];
            for (side, cs) in [("numerator", &n), ("denominator", &d)] {
                let value = tower.from_view(ctx, v - 1, cs, &one)?;
                sources.push(source(format!("construction.{v}.argument.{side}"), v - 1, value, true));
            }
        }
    }
    if let Some((field, p)) = primitive {
        let part = from_level(ctx, field, &p.field_part)?;
        sources.push(source("primitive.field".into(), h, part, false));
        for (i, t) in p.terms.iter().enumerate() {
            for (j, c) in t.argument.coefficients().iter().enumerate() {
                let value = from_level(ctx, field, c)?;
                sources.push(source(format!("primitive.log.{i}.argument.{j}"), h, value, false));
            }
            let norm = from_level(ctx, field, &t.norm)?;
            sources.push(source(format!("primitive.log.{i}.norm"), h, norm, true));
        }
    }
    let cs = conditions(ctx, tower, h, &sources)?;
    classify(ctx, tower, (h, h), &cs, Mode::Native)
}

/// The conditions in order, at most `maximum` (`materializeRestrictions`).
pub fn listed(ctx: &mut Ctx, cs: &TowerConditions, maximum: usize) -> Res<Vec<TowerCondition>> {
    crate::restrictions::materialize(ctx, cs, maximum)
}

#[cfg(test)]
mod tests;
