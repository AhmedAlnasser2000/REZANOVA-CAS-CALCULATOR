// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A shorter list of cases (EQUATION-TIDY2 part 2, `docs/architecture/equation/tidy2-spec.md` §5):
//! - a case that cannot hold goes;
//! - a condition that the case's other plain conditions imply goes, the longest first, so that the order in which the
//!   conditions were written does not matter (Dolzmann and Sturm 1997 show that it can);
//! - a case's own equation, where it gives a letter outright (q = 0, E = ghm), goes into the other conditions and into
//!   the values, wherever that makes them shorter. It is never solved by a new division.
//!
//! Every step makes the case shorter, so they are repeated until nothing changes.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use crate::core::execution::Res;
use crate::core::parameters::given::given_letters;
use crate::core::parameters::prover::{Held, Implied, can_hold, implies};
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::Case;
use crate::core::tidy::condition::{Tidied, shorter_condition};
use crate::core::tidy::length::length;
use crate::core::tidy::shorter_set;

/// What the answer is given beside, and where.
pub(super) struct Beside<'a> {
    /// The assumptions.
    pub given: &'a [Condition],
    /// ℝ or ℂ.
    pub domain: Domain,
}

impl Beside<'_> {
    /// A case with shorter conditions and values; `None` where it cannot hold.
    pub fn shorter(&self, store: &mut ExpressionStore, case: &Case) -> Res<Option<Case>> {
        let mut conditions = case.conditions.clone();
        loop {
            store.ctx.tick(1)?;
            let before = conditions.clone();
            if !self.one_by_one(store, &mut conditions)? || !self.with_own_equations(store, &mut conditions)? {
                return Ok(None);
            }
            joined_signs(store, &mut conditions)?;
            conditions = needed(store, &conditions, self.given, self.domain)?;
            if format!("{conditions:?}") == format!("{before:?}") {
                break;
            }
        }
        let known = self.known(&conditions);
        if matches!(can_hold(store, &known, self.domain)?, Held::Never) {
            return Ok(None);
        }
        let mut set = shorter_set(store, &case.set, self.domain, &known, &BTreeMap::new())?;
        for c in &conditions {
            for (letter, value) in given_letters(store, c)? {
                let by = BTreeMap::from([(letter, value)]);
                set = shorter_set(store, &set, self.domain, &known, &by)?;
            }
        }
        Ok(Some(Case { conditions, set }))
    }

    fn known(&self, conditions: &[Condition]) -> Vec<Condition> {
        self.given.iter().chain(conditions).copied().collect()
    }

    /// Each condition in its shorter form beside the plain ones of the others; `false` where one cannot hold.
    fn one_by_one(&self, store: &mut ExpressionStore, conditions: &mut Vec<Condition>) -> Res<bool> {
        for c in longest_first(store, conditions)? {
            let Some(at) = conditions.iter().position(|k| *k == c) else {
                continue;
            };
            let others = self.known(&plain_others(store, conditions, at)?);
            match shorter_condition(store, &c, &Under::new(&others, self.domain, &[]))? {
                Tidied::Is(c) => conditions[at] = c,
                Tidied::Always => {
                    conditions.remove(at);
                }
                Tidied::Never => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Each equation that gives a letter, put into the other conditions; `false` where one of them then cannot hold.
    fn with_own_equations(&self, store: &mut ExpressionStore, conditions: &mut Vec<Condition>) -> Res<bool> {
        let mut equations = longest_first(store, conditions)?;
        equations.retain(|c| c.kind == ConditionKind::Equal);
        // The shortest first: J = 0 goes into I = J + G, not I − G for J into J = 0.
        for own in equations.into_iter().rev() {
            if !conditions.contains(&own) {
                continue;
            }
            for (letter, value) in given_letters(store, &own)? {
                let by = BTreeMap::from([(letter, value)]);
                for c in longest_first(store, conditions)? {
                    let Some(at) = conditions.iter().position(|k| *k == c) else {
                        continue;
                    };
                    if c == own || c.kind == ConditionKind::InDomain {
                        continue;
                    }
                    let old = expression_of(store, &c)?;
                    // An equation stored as 0 = X is X = 0: X, not 0 − X, so no −(…) is carried into the result.
                    let side = match c.other {
                        Some(o)
                            if matches!(c.kind, ConditionKind::Equal | ConditionKind::NotEqual)
                                && store.number_value(c.expr).is_some_and(|v| v.num.is_zero()) =>
                        {
                            o
                        }
                        _ => old,
                    };
                    let e = store.substitute(side, &by)?;
                    let new = match c.kind {
                        ConditionKind::Equal | ConditionKind::NotEqual => {
                            Condition::binary(c.kind, e, store.integer(0)?)
                        }
                        _ => Condition::unary(c.kind, e),
                    };
                    let others = self.known(&plain_others(store, conditions, at)?);
                    match shorter_condition(store, &new, &Under::new(&others, self.domain, &[]))? {
                        Tidied::Always => {
                            conditions.remove(at);
                        }
                        Tidied::Never => return Ok(false),
                        Tidied::Is(new) => {
                            let e = expression_of(store, &new)?;
                            if length(store, e)? < length(store, old)? {
                                conditions[at] = new;
                            }
                        }
                    }
                }
            }
        }
        Ok(true)
    }
}

/// One sign for one polynomial: p ≥ 0 beside p ≠ 0 is p > 0, and p ≤ 0 beside it is p < 0 (owner's word on clutter,
/// 2026-12-25: "m ≠ 0 and m ≥ 0" reads "m > 0").
fn joined_signs(store: &mut ExpressionStore, conditions: &mut Vec<Condition>) -> Res<()> {
    loop {
        let mut pair = None;
        'find: for (i, c) in conditions.iter().enumerate() {
            if c.kind != ConditionKind::Nonnegative {
                continue;
            }
            let minus = store.neg(c.expr)?;
            for (j, k) in conditions.iter().enumerate() {
                if !matches!(k.kind, ConditionKind::Nonzero | ConditionKind::NotEqual) {
                    continue;
                }
                let d = expression_of(store, k)?;
                if d == c.expr || d == minus {
                    pair = Some((i, j));
                    break 'find;
                }
            }
        }
        let Some((i, j)) = pair else {
            return Ok(());
        };
        conditions[i] = Condition::unary(ConditionKind::Positive, conditions[i].expr);
        conditions.remove(j);
    }
}

/// The conditions from the longest to the shortest. The digest settles a tie, so that the order in which they were
/// written does not matter.
fn longest_first(store: &mut ExpressionStore, conditions: &[Condition]) -> Res<Vec<Condition>> {
    let mut order = Vec::with_capacity(conditions.len());
    for c in conditions {
        let e = expression_of(store, c)?;
        let name = format!("{}{}", c.kind.name(), store.digest(e));
        order.push((Reverse(length(store, e)?), name, *c));
    }
    order.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    Ok(order.into_iter().map(|(_, _, c)| c).collect())
}

/// The conditions that the others and `given` do not imply, the longest tried first.
pub(super) fn needed(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    given: &[Condition],
    domain: Domain,
) -> Res<Vec<Condition>> {
    let mut kept = conditions.to_vec();
    for c in longest_first(store, conditions)? {
        let Some(at) = kept.iter().position(|k| *k == c) else {
            continue;
        };
        let mut known = given.to_vec();
        known.extend(plain_others(store, &kept, at)?);
        if matches!(implies(store, &known, &c, domain)?, Implied::Yes) {
            kept.remove(at);
        }
    }
    Ok(kept)
}

/// The conditions but number `at` that compare a polynomial with zero.
fn plain_others(store: &mut ExpressionStore, conditions: &[Condition], at: usize) -> Res<Vec<Condition>> {
    let mut out = Vec::with_capacity(conditions.len());
    for (i, c) in conditions.iter().enumerate() {
        if i != at && polynomial(store, c)? {
            out.push(*c);
        }
    }
    Ok(out)
}

/// Whether a condition compares a polynomial in the letters with zero. Only such a condition makes another one needless:
/// a > 0 stays beside c = √(−3ab³)/a and b < 0, although the root has no value for another a.
fn polynomial(store: &mut ExpressionStore, c: &Condition) -> Res<bool> {
    let e = expression_of(store, c)?;
    for n in store.postorder(&[e])? {
        let ok = match store.node(n).clone() {
            Node::Number(_) | Node::Symbol(_) | Node::Algebraic { .. } | Node::Add(_) | Node::Mul(_) => true,
            Node::Pow { exponent, .. } => store
                .number_value(exponent)
                .is_some_and(|q| q.den.is_one() && q.num.is_positive()),
            _ => false,
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}
