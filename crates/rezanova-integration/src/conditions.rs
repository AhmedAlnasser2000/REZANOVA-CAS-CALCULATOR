// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3b1): the conditions a tower decision carries (port of `core/recursive-conditions.ts` with
//! `core/differential-coefficient-order.ts`): every denominator that must not vanish where the answer is used, at
//! every coefficient of every level, and every logarithm's argument.
//!
//! An element of height h ≥ 1 is a fraction of polynomials in t over the field of height h − 1 (its one-level view,
//! TypeScript's nested representation). Its conditions are its own denominator (as an element, path `""`), then those
//! of each numerator coefficient (paths `.numerator.i…`) and each denominator coefficient (`.denominator.i…`);
//! rationals carry none. A source (a request value, a family member, a level's rate or argument) contributes its
//! logarithm-argument condition when it has one, then its own conditions under its path. Equal coefficients share
//! one subtree ([`crate::restrictions`]), computed once per call in postorder with an explicit stack (TypeScript
//! shares them by object identity; the entries are the same).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::restrictions::{Restriction, Restrictions, concatenate, empty, entry, prefix};
use crate::tower::{Element, Tower};

/// What a condition requires to be nonzero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    /// A denominator.
    Denominator,
    /// A logarithm's argument.
    LogarithmArgument,
}

/// One condition: a value of the decision's field that must not vanish, with its path (`RecursiveCondition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// The kind.
    pub kind: ConditionKind,
    /// The path, relative to where the condition is attached.
    pub path: String,
    /// The value, in the decision's field.
    pub value: Element,
}

impl Restriction for Condition {
    fn path(&self) -> &str {
        &self.path
    }
    fn with_path(&self, path: String) -> Self {
        Condition {
            kind: self.kind,
            path,
            value: self.value.clone(),
        }
    }
}

/// A value whose conditions a decision carries (`RecursiveConditionSource`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionSource {
    /// The path.
    pub path: String,
    /// The value's height.
    pub height: usize,
    /// The value.
    pub value: Element,
    /// Whether the value is a logarithm's argument.
    pub nonzero: bool,
}

/// The conditions of a decision: the ordered restriction sequence (`RecursiveConditions`).
pub type Conditions = Restrictions<Condition>;

/// The sources of the tower's construction below height h: from the top level down, each level's rate, then its
/// argument (`certifiedTowerConditionSources`).
pub fn tower_sources(ctx: &mut Ctx, tower: &Tower, h: usize) -> Res<Vec<ConditionSource>> {
    demand(
        h >= 1 && h <= tower.height(),
        Code::DomainMismatch,
        "tower condition height",
    )?;
    let mut sources = Vec::new();
    for v in (2..=h).rev() {
        ctx.allocate(2)?;
        let level = &tower.levels[v - 2];
        sources.push(ConditionSource {
            path: format!("construction.{v}.rate"),
            height: v - 1,
            value: level.rule.clone(),
            nonzero: false,
        });
        sources.push(ConditionSource {
            path: format!("construction.{v}.argument"),
            height: v - 1,
            value: level.argument.clone(),
            nonzero: level.logarithm,
        });
    }
    Ok(sources)
}

/// The memo key of an element of a height.
type Key = (usize, Element);

fn key(ctx: &mut Ctx, height: usize, a: &Element) -> Res<Key> {
    ctx.allocate((a.num.terms().len() + a.den.terms().len()) as u64 + 2)?;
    Ok((height, a.clone()))
}

/// The conditions of `value` (of height `height`) as values of height h, memoized in `subtrees`.
fn subtree(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    height: usize,
    value: &Element,
    subtrees: &mut BTreeMap<Key, Conditions>,
) -> Res<Conditions> {
    struct Frame {
        height: usize,
        value: Element,
        key: Key,
        /// The view, once the children are pending.
        view: Option<(Vec<Element>, Vec<Element>)>,
    }
    let root = key(ctx, height, value)?;
    let mut pending = vec![Frame {
        height,
        value: value.clone(),
        key: root.clone(),
        view: None,
    }];
    while let Some(frame) = pending.pop() {
        ctx.tick(1)?;
        if subtrees.contains_key(&frame.key) {
            continue;
        }
        if frame.height == 0 {
            subtrees.insert(frame.key, empty());
            continue;
        }
        let Some((n, d)) = frame.view else {
            let (n, d) = tower.view(ctx, frame.height, &frame.value)?;
            ctx.allocate(3 * (n.len() + d.len()) as u64 + 3)?;
            let below = frame.height - 1;
            // Popped numerator coefficients first, lowest first; then the denominator's.
            let children: Vec<Element> = d.iter().rev().chain(n.iter().rev()).cloned().collect();
            pending.push(Frame {
                view: Some((n, d)),
                ..frame
            });
            for c in children {
                pending.push(Frame {
                    height: below,
                    key: key(ctx, below, &c)?,
                    value: c,
                    view: None,
                });
            }
            continue;
        };
        let one = vec![tower.one(frame.height - 1)];
        let denominator = tower.from_view(ctx, frame.height, &d, &one)?;
        let denominator = tower.embed(ctx, frame.height, h, &denominator)?;
        let mut parts = vec![entry(Condition {
            kind: ConditionKind::Denominator,
            path: String::new(),
            value: denominator,
        })];
        for (side, cs) in [("numerator", &n), ("denominator", &d)] {
            for (i, c) in cs.iter().enumerate() {
                let child_key = key(ctx, frame.height - 1, c)?;
                let child = subtrees.get(&child_key).cloned().unwrap_or_else(empty);
                ctx.allocate(1)?;
                parts.push(prefix(ctx, &format!(".{side}.{i}"), child)?);
            }
        }
        let built = concatenate(ctx, parts)?;
        subtrees.insert(frame.key, built);
    }
    Ok(subtrees.get(&root).cloned().unwrap_or_else(empty))
}

/// The conditions of these sources in the field of height h (`recursiveConditions`).
pub fn conditions(ctx: &mut Ctx, tower: &Tower, h: usize, sources: &[ConditionSource]) -> Res<Conditions> {
    ctx.allocate(sources.len() as u64 + 2)?;
    let mut subtrees: BTreeMap<Key, Conditions> = BTreeMap::new();
    let mut roots = Vec::with_capacity(2 * sources.len());
    for source in sources {
        ctx.tick(1)?;
        demand(source.height <= h, Code::DomainMismatch, "condition source height")?;
        if source.nonzero {
            demand(
                !tower.is_zero(&source.value),
                Code::DivisionByZero,
                "zero recursive construction argument",
            )?;
            let value = tower.embed(ctx, source.height, h, &source.value)?;
            ctx.allocate(source.path.len() as u64 + 4)?;
            roots.push(entry(Condition {
                kind: ConditionKind::LogarithmArgument,
                path: source.path.clone(),
                value,
            }));
        }
        let tree = subtree(ctx, tower, h, source.height, &source.value, &mut subtrees)?;
        roots.push(prefix(ctx, &source.path, tree)?);
    }
    concatenate(ctx, roots)
}

/// Checks retained conditions against their sources (`verifyRecursiveConditions`): the conditions are built again
/// from the sources (no search is involved) and compared node by node.
pub fn verify_conditions(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    sources: &[ConditionSource],
    actual: &Conditions,
) -> Res<()> {
    let expected = conditions(ctx, tower, h, sources)?;
    crate::restrictions::verify(ctx, &expected, actual, |a, b| {
        demand(
            a.kind == b.kind && a.path == b.path && a.value == b.value,
            Code::VerificationFailed,
            "recursive retained restriction",
        )
    })
}

#[cfg(test)]
mod tests;
