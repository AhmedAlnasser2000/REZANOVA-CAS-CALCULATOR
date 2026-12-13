// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checks before solving (port of `checkRows` and `isAssumption`, `src/lib/new-equation/rows.ts`; the page's own
//! helpers there are not the solver's): unreadable rows, order relations over ℂ, quantified names, and assumptions on
//! names that appear in no other row; and unknowns that appear in no row.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::representation::relation::Domain;
use crate::new_equation::types::{EquationRow, Sign};

/// What a row became, or why it is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowNote {
    /// Nothing to solve.
    Empty,
    /// A relation to solve.
    Relation,
    /// An assumption on the parameters.
    Assumption,
    /// Refused, with the message.
    Error(String),
}

impl RowNote {
    /// The note as the response writes it.
    pub fn to_json(&self) -> rezanova_contract::json::Json {
        use rezanova_contract::json::Json;
        match self {
            RowNote::Empty => Json::object(vec![("kind", Json::str("empty"))]),
            RowNote::Relation => Json::object(vec![("kind", Json::str("relation"))]),
            RowNote::Assumption => Json::object(vec![("kind", Json::str("assumption"))]),
            RowNote::Error(m) => Json::object(vec![("kind", Json::str("error")), ("message", Json::str(m.clone()))]),
        }
    }
}

/// A relation row whose names are all parameters (none of the unknowns) is an assumption.
pub fn is_assumption(row: &EquationRow, targets: &[String]) -> bool {
    // With no unknowns chosen, only declared rows are assumptions (PAGE-FIX).
    if targets.is_empty() && !row.declared {
        return false;
    }
    !row.logic && !row.symbols.is_empty() && row.symbols.iter().all(|s| !targets.contains(s))
}

/// The checks per row, and the unknowns that appear in no row.
pub struct RowsCheck {
    /// One note per row.
    pub rows: Vec<RowNote>,
    /// Unknowns that appear in no relation row.
    pub missing_targets: Vec<String>,
}

/// `checkRows`, the parts the service reads.
pub fn check_rows(rows: &[EquationRow], targets: &[String], domain: Domain) -> RowsCheck {
    let used: BTreeSet<&String> = rows
        .iter()
        .filter(|r| !is_assumption(r, targets))
        .flat_map(|r| r.symbols.iter())
        .collect();
    // A name quantified in one row is bound there: it cannot be an unknown, nor be used freely in another row.
    let mut bound_in: BTreeMap<&String, usize> = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        for b in r.bound.iter().flatten() {
            bound_in.entry(b).or_insert(i);
        }
    }
    let notes = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let bound = r.bound.as_deref().unwrap_or(&[]);
            if domain == Domain::Complex && r.signs.contains(&Sign::Order) {
                return RowNote::Error("Inequalities need real numbers.".to_string());
            }
            if domain == Domain::Complex && !bound.is_empty() {
                return RowNote::Error("∀ and ∃ need real numbers.".to_string());
            }
            if let Some(t) = bound.iter().find(|b| targets.contains(b)) {
                return RowNote::Error(format!("{t} is quantified here, so it cannot be an unknown."));
            }
            if let Some(clash) = r.symbols.iter().find(|s| bound_in.get(s).is_some_and(|&j| j != i)) {
                let row = bound_in[clash] + 1;
                return RowNote::Error(format!("{clash} is quantified in row {row}; use another name here."));
            }
            if !is_assumption(r, targets) {
                return RowNote::Relation;
            }
            let missing: Vec<&str> = r
                .symbols
                .iter()
                .filter(|s| !used.contains(s))
                .map(String::as_str)
                .collect();
            if missing.is_empty() {
                RowNote::Assumption
            } else {
                let verb = if missing.len() > 1 { "do" } else { "does" };
                RowNote::Error(format!("{} {verb} not appear in the other rows.", missing.join(", ")))
            }
        })
        .collect();
    RowsCheck {
        rows: notes,
        missing_targets: targets.iter().filter(|t| !used.contains(t)).cloned().collect(),
    }
}
