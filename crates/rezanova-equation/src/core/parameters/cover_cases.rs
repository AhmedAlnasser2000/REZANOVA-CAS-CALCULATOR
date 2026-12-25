// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether a list of cases covers every value of the letters exactly once (EQUATION-CHECK1 part 3,
//! `docs/architecture/equation/check1-spec.md` §6). Every condition's truth depends only on the signs of the
//! irreducible factors (`signs.rs`), so it is enough that every combination of signs satisfies exactly one case, or
//! several with the same set. A combination that satisfies none, or two cases with different sets, is put to the
//! prover: it may never occur. If it does, the exact values are the contradiction.

use crate::core::execution::Res;
use crate::core::parameters::prover::{Held, all_hold, can_hold};
use crate::core::parameters::signs::{Sign, SignCondition, SignTable};
use crate::core::parameters::verify::Values;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, Domain};
use crate::core::representation::solution_set::Case;

/// The most combinations looked at; past it the question stays open. The caller sets the limit of work.
const COMBINATIONS: u64 = 100_000;

/// Whether the cases cover every value once.
#[derive(Clone, Debug)]
pub enum Coverage {
    /// They do.
    Proven,
    /// No case holds at these exact values.
    Gap(Values),
    /// Cases with different sets hold together at these exact values.
    Overlap(Values),
    /// Not decided here.
    Open,
}

struct Walk<'a> {
    table: &'a SignTable,
    cases: &'a [Case],
    keys: &'a [String],
    rows: Vec<Vec<SignCondition>>,
    possible: Vec<Vec<Sign>>,
    domain: Domain,
    seen: u64,
    /// Whether a combination that no case covers, or two do, was not decided.
    open: bool,
}

/// The coverage of `cases`, whose sets have the keys `keys` (equal keys: equal sets).
pub fn covers(store: &mut ExpressionStore, cases: &[Case], keys: &[String], domain: Domain) -> Res<Coverage> {
    let mut table = SignTable::over(store, cases.iter().flat_map(|c| &c.conditions), domain)?;
    let mut rows = Vec::with_capacity(cases.len());
    for c in cases {
        let mut row = Vec::with_capacity(c.conditions.len());
        for k in &c.conditions {
            row.extend(table.read(store, k)?);
        }
        rows.push(row);
    }
    let all = if domain == Domain::Real {
        vec![-1, 0, 1]
    } else {
        vec![0, 1]
    };
    let letters = vec![all; table.letters.len()];
    let possible = table.possible(store, &letters)?;
    let mut walk = Walk {
        table: &table,
        cases,
        keys,
        rows,
        possible,
        domain,
        seen: 0,
        open: false,
    };
    let found = walk.from(store, &mut Vec::new())?;
    Ok(match found {
        Some(wrong) => wrong,
        None if walk.open => Coverage::Open,
        None => Coverage::Proven,
    })
}

impl Walk<'_> {
    /// Every combination that extends `at`; `None` when each is covered once.
    fn from(&mut self, store: &mut ExpressionStore, at: &mut Vec<Sign>) -> Res<Option<Coverage>> {
        self.seen += 1;
        store.ctx.tick(1)?;
        if self.seen > COMBINATIONS {
            return Ok(Some(Coverage::Open));
        }
        // The cases not ruled out by the signs chosen so far.
        let left: Vec<usize> = (0..self.rows.len())
            .filter(|&i| {
                self.rows[i]
                    .iter()
                    .filter(|c| c.last() <= at.len())
                    .all(|c| c.holds(at))
            })
            .collect();
        if left.is_empty() {
            return self.ask(store, at);
        }
        // One set is left, and a case with it holds whatever the other signs are.
        let one = left.iter().all(|&i| self.keys[i] == self.keys[left[0]]);
        if one && left.iter().any(|&i| self.rows[i].iter().all(|c| c.last() <= at.len())) {
            return Ok(None);
        }
        if at.len() == self.possible.len() {
            return self.ask(store, at);
        }
        for s in self.possible[at.len()].clone() {
            at.push(s);
            let r = if self.table.fits(at) {
                self.from(store, at)?
            } else {
                None
            };
            at.pop();
            if r.is_some() {
                return Ok(r);
            }
        }
        Ok(None)
    }

    /// Whether the factors can have the signs `at` together; if so, the values, and what is wrong there.
    fn ask(&mut self, store: &mut ExpressionStore, at: &[Sign]) -> Res<Option<Coverage>> {
        let mut conditions: Vec<Condition> = Vec::with_capacity(at.len());
        for (i, s) in at.iter().enumerate() {
            conditions.extend(self.table.condition(store, i, *s)?);
        }
        match can_hold(store, &conditions, self.domain)? {
            Held::Never => Ok(None),
            // The search goes on: another combination may give exact values.
            Held::Unknown => {
                self.open = true;
                Ok(None)
            }
            Held::At(values) => {
                // Decided by the conditions themselves at the point, not by the table.
                let mut holding = Vec::new();
                for (i, c) in self.cases.iter().enumerate() {
                    match all_hold(store, &c.conditions, &values, self.domain)? {
                        Some(true) => holding.push(i),
                        Some(false) => {}
                        None => {
                            self.open = true;
                            return Ok(None);
                        }
                    }
                }
                Ok(Some(if holding.is_empty() {
                    Coverage::Gap(values)
                } else if holding.iter().any(|&i| self.keys[i] != self.keys[holding[0]]) {
                    Coverage::Overlap(values)
                } else {
                    Coverage::Open
                }))
            }
        }
    }
}
