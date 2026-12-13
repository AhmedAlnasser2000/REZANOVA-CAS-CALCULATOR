// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The request and its check (port of `src/lib/new-equation/types.ts`, the parts the service uses):
//! `validEquationRequest` with every rule, the stored problem's shape included (user, 2026-12-08), and the request read
//! into typed rows once it passes.

use std::collections::BTreeSet;

use rezanova_contract::equation_problem_schema::check_equation_problem;
use rezanova_contract::input_language::valid_row_input;
use rezanova_contract::json::{Json, utf16_len};

use crate::core::representation::relation::Domain;
use crate::new_equation::problem_record::stores_rows;

/// The app's default work limit (`DEFAULT_EQUATION_LIMITS`).
pub const DEFAULT_WORK: u64 = 20_000_000_000;
/// The app's default allocation limit.
pub const DEFAULT_ALLOCATION: u64 = 1_000_000_000_000;
/// All rows together, UTF-8.
pub const MAX_EQUATION_SOURCE_BYTES: usize = 64 * 1024;
/// The solver rows as JSON, in UTF-16 code units (`JSON.stringify(rows).length`).
pub const MAX_EQUATION_ROWS_JSON: usize = 1024 * 1024;

/// An answer style (`OutputStyle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputStyle {
    /// Exact values.
    Exact,
    /// Decimals.
    Decimal,
    /// Both.
    Both,
}

impl OutputStyle {
    /// The style's name.
    pub fn name(self) -> &'static str {
        match self {
            OutputStyle::Exact => "exact",
            OutputStyle::Decimal => "decimal",
            OutputStyle::Both => "both",
        }
    }
}

/// The styles every response is presented in (`PRESENTATION_STYLES`).
pub const PRESENTATION_STYLES: [OutputStyle; 3] = [OutputStyle::Exact, OutputStyle::Decimal, OutputStyle::Both];

/// A relation's sign class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// =.
    Eq,
    /// ≠.
    Ne,
    /// <, ≤, >, ≥.
    Order,
}

/// A solver row (a relation row of the bridge).
#[derive(Clone, Debug, PartialEq)]
pub struct EquationRow {
    /// The MathJSON the core reads.
    pub json: Json,
    /// Its free names.
    pub symbols: Vec<String>,
    /// The sign of each relation.
    pub signs: Vec<Sign>,
    /// The page row it came from.
    pub source: usize,
    /// The row comes from a declaration.
    pub declared: bool,
    /// The row combines relations with ∨, ¬, ∀ or ∃.
    pub logic: bool,
    /// Names bound by ∀ or ∃.
    pub bound: Option<Vec<String>>,
}

/// A checked request.
#[derive(Clone, Debug)]
pub struct EquationRequest {
    /// The request as received, echoed in the response.
    pub json: Json,
    /// The solver rows.
    pub rows: Vec<EquationRow>,
    /// The unknowns.
    pub targets: Vec<String>,
    /// ℝ or ℂ.
    pub domain: Domain,
    /// The work limit.
    pub work: u64,
    /// The allocation limit.
    pub allocation: u64,
    /// Decimal places for the Decimal and Both presentations.
    pub digits: u32,
}

/// `^[A-Za-z][A-Za-z0-9_]{0,63}$`.
pub fn is_symbol(s: &str) -> bool {
    rezanova_contract::equation_problem_schema::is_solver_name(s)
}

fn count(v: Option<&Json>) -> Option<u64> {
    v.and_then(Json::as_safe_integer).filter(|n| *n >= 0).map(|n| n as u64)
}

/// `validEquationLimits`: exactly `work` and `allocation`, each a safe integer ≥ 0.
pub fn valid_equation_limits(v: &Json) -> bool {
    v.as_object().is_some_and(|p| p.len() == 2)
        && count(v.get("work")).is_some()
        && count(v.get("allocation")).is_some()
}

/// `sourceBytes`: every row's text (a declaration's fields joined with U+0000), in UTF-8 bytes.
pub fn source_bytes(rows: &[Json]) -> usize {
    rows.iter()
        .map(|r| match r.get("math") {
            Some(m) => m.as_str().map_or(0, str::len),
            None => {
                let field = |k: &str| r.get(k).and_then(Json::as_str).unwrap_or("").len();
                field("main") + field("where") + field("meaning") + 2
            }
        })
        .sum()
}

fn names(v: Option<&Json>) -> Option<Vec<String>> {
    let items = v?.as_array()?;
    items
        .iter()
        .map(|t| t.as_str().filter(|s| is_symbol(s)).map(str::to_string))
        .collect()
}

/// `validEquationRow`, reading the row when it passes.
fn equation_row(v: &Json, input_rows: usize) -> Option<EquationRow> {
    let pairs = v.as_object()?;
    if v.get("kind").and_then(Json::as_str) != Some("relation") || !v.has("json") {
        return None;
    }
    let symbols = names(v.get("symbols"))?;
    let signs: Vec<Sign> = v
        .get("signs")?
        .as_array()?
        .iter()
        .map(|t| match t.as_str() {
            Some("eq") => Some(Sign::Eq),
            Some("ne") => Some(Sign::Ne),
            Some("order") => Some(Sign::Order),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if signs.is_empty() {
        return None;
    }
    let source = count(v.get("source")).filter(|s| (*s as usize) < input_rows)? as usize;
    let flag = |k: &str| -> Option<bool> {
        match v.get(k) {
            None => Some(false),
            Some(Json::Bool(true)) => Some(true),
            _ => None,
        }
    };
    let (declared, logic) = (flag("declared")?, flag("logic")?);
    let bound = match v.get("bound") {
        None => None,
        b => Some(names(b)?),
    };
    let known = [
        "kind", "json", "symbols", "signs", "source", "declared", "logic", "bound",
    ];
    if !pairs.iter().all(|(k, _)| known.contains(&k.as_str())) {
        return None;
    }
    Some(EquationRow {
        json: v.get("json").cloned().unwrap_or(Json::Null),
        symbols,
        signs,
        source,
        declared,
        logic,
        bound,
    })
}

/// `validEquationRequest`, in TypeScript's order; the checked request when it passes.
pub fn read_request(v: &Json) -> Option<EquationRequest> {
    let pairs = v.as_object()?;
    let problem = v.get("problem");
    if pairs.len() != if problem.is_none() { 6 } else { 7 } {
        return None;
    }
    let input = v.get("input")?.as_array()?;
    if input.is_empty() || !input.iter().all(valid_row_input) {
        return None;
    }
    // A stored problem is well formed and stores exactly the request's rows.
    if let Some(p) = problem
        && (check_equation_problem(p).is_err() || !stores_rows(p, input))
    {
        return None;
    }
    if source_bytes(input) > MAX_EQUATION_SOURCE_BYTES {
        return None;
    }
    let rows_json = v.get("rows")?;
    let rows: Vec<EquationRow> = rows_json
        .as_array()?
        .iter()
        .map(|x| equation_row(x, input.len()))
        .collect::<Option<_>>()?;
    if rows.is_empty() || utf16_len(&rows_json.to_text()) > MAX_EQUATION_ROWS_JSON {
        return None;
    }
    let targets = names(v.get("targets"))?;
    if targets.iter().collect::<BTreeSet<_>>().len() != targets.len() {
        return None;
    }
    let domain = match v.get("domain").and_then(Json::as_str)? {
        "real" => Domain::Real,
        "complex" => Domain::Complex,
        _ => return None,
    };
    let limits = v.get("limits")?;
    if !valid_equation_limits(limits) {
        return None;
    }
    let digits = v
        .get("digits")
        .and_then(Json::as_safe_integer)
        .filter(|d| (1..=50).contains(d))? as u32;
    Some(EquationRequest {
        json: v.clone(),
        rows,
        targets,
        domain,
        work: count(limits.get("work"))?,
        allocation: count(limits.get("allocation"))?,
        digits,
    })
}
