// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The stored problem of an Equation answer (port of `checkEquationProblem`,
//! `src/lib/result-contract/current/equation-problem-schema.ts`, W0B-2 CONTRACT1): the request's `problem` is checked
//! with it before solving (`validEquationRequest`), so the problem a Rust answer stores is one TypeScript accepts.
//! Checks run in TypeScript's order and the first failure is reported with its message and path.

use std::collections::HashSet;

use crate::binder_text::binder_text_problem;
use crate::input_language::{
    BOUND_PROBLEM, VERSION, is_build_identity, is_count, is_origin, is_sym_kind, valid_row_input,
};
use crate::json::{Json, utf16_len};

/// The stored problem's contract name.
pub const EQUATION_PROBLEM_CONTRACT: &str = "rezanova-equation/problem";
/// The stored problem's contract version.
pub const EQUATION_PROBLEM_VERSION: i64 = 1;
/// The rows' text, every field together, in UTF-8 bytes.
pub const EQUATION_PROBLEM_MAX_SOURCE_BYTES: usize = 64 * 1024;
/// The most rows.
pub const EQUATION_PROBLEM_MAX_ROWS: usize = 1_000;
/// The most symbols.
pub const EQUATION_PROBLEM_MAX_SYMBOLS: usize = 2_000;
/// The most notes.
pub const EQUATION_PROBLEM_MAX_NOTES: usize = 2_000;

/// A refused stored problem: TypeScript's message and path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invalid {
    /// What is wrong.
    pub message: &'static str,
    /// Where, as `$.primary.problem…`.
    pub path: String,
}

const AT: &str = "$.primary.problem";

fn bad(message: &'static str, path: impl Into<String>) -> Result<(), Invalid> {
    Err(Invalid {
        message,
        path: path.into(),
    })
}

/// `exactly`: every required key present, and no key outside required and optional.
fn exactly(v: &Json, required: &[&str], optional: &[&str]) -> bool {
    v.as_object().is_some_and(|pairs| {
        required.iter().all(|r| v.has(r))
            && pairs
                .iter()
                .all(|(k, _)| required.contains(&k.as_str()) || optional.contains(&k.as_str()))
    })
}

fn short_text(v: Option<&Json>, max: usize) -> bool {
    v.and_then(Json::as_str).is_some_and(|s| {
        let n = utf16_len(s);
        n > 0 && n <= max
    })
}

fn int_is(v: Option<&Json>, want: i64) -> bool {
    v.and_then(Json::as_f64) == Some(want as f64)
}

/// `^[A-Za-z][A-Za-z0-9_]{0,63}$`.
pub fn is_solver_name(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphabetic()
        && b[1..].iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

/// `^[a-z0-9]+(-[a-z0-9]+)*$`.
fn is_rule_id(s: &str) -> bool {
    s.split('-')
        .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

/// The rows' `math`, `main`, `where` and `meaning` strings together, in UTF-8 bytes.
fn source_bytes(rows: &[Json]) -> usize {
    rows.iter()
        .map(|r| {
            ["math", "main", "where", "meaning"]
                .iter()
                .filter_map(|f| r.get(f).and_then(Json::as_str))
                .map(str::len)
                .sum::<usize>()
        })
        .sum()
}

/// `checkEquationProblem`: `Ok` when TypeScript accepts the stored problem, else its first failure.
pub fn check_equation_problem(v: &Json) -> Result<(), Invalid> {
    if !exactly(
        v,
        &[
            "contract", "version", "binder", "rows", "solveFor", "limits", "symbols", "notes",
        ],
        &[],
    ) || v.get("contract").and_then(Json::as_str) != Some(EQUATION_PROBLEM_CONTRACT)
        || !int_is(v.get("version"), EQUATION_PROBLEM_VERSION)
    {
        return bad("Invalid stored problem.", AT);
    }
    let b = v.get("binder");
    if !b.is_some_and(|b| {
        exactly(b, &["contract", "version", "build"], &[])
            && b.get("contract").and_then(Json::as_str) == Some(BOUND_PROBLEM)
            && int_is(b.get("version"), VERSION)
            && b.get("build").and_then(Json::as_str).is_some_and(is_build_identity)
    }) {
        return bad("Invalid binder identity.", format!("{AT}.binder"));
    }

    let rows = match v.get("rows").and_then(Json::as_array) {
        Some(r) if !r.is_empty() && r.len() <= EQUATION_PROBLEM_MAX_ROWS => r,
        _ => return bad("A stored problem has 1 to 1,000 rows.", format!("{AT}.rows")),
    };
    for (i, r) in rows.iter().enumerate() {
        if !valid_row_input(r) {
            return bad("Invalid row.", format!("{AT}.rows[{i}]"));
        }
    }
    if source_bytes(rows) > EQUATION_PROBLEM_MAX_SOURCE_BYTES {
        return bad("The rows are longer than 64 KiB.", format!("{AT}.rows"));
    }
    let in_range = |n: Option<&Json>| {
        is_count(n)
            && n.and_then(Json::as_safe_integer)
                .is_some_and(|n| (n as usize) < rows.len())
    };

    match v.get("solveFor") {
        Some(Json::Null) => {}
        Some(Json::Array(names)) => {
            let mut seen = HashSet::new();
            if !names
                .iter()
                .all(|n| n.as_str().is_some_and(|s| is_solver_name(s) && seen.insert(s)))
            {
                return bad(
                    "Solve for is null (automatic) or distinct solver names.",
                    format!("{AT}.solveFor"),
                );
            }
        }
        _ => {
            return bad(
                "Solve for is null (automatic) or distinct solver names.",
                format!("{AT}.solveFor"),
            );
        }
    }
    let l = v.get("limits");
    if !l.is_some_and(|l| {
        exactly(l, &["work", "allocation"], &[]) && is_count(l.get("work")) && is_count(l.get("allocation"))
    }) {
        return bad("Invalid limits.", format!("{AT}.limits"));
    }

    let symbols = match v.get("symbols").and_then(Json::as_array) {
        Some(s) if s.len() <= EQUATION_PROBLEM_MAX_SYMBOLS => s,
        _ => return bad("Invalid symbols.", format!("{AT}.symbols")),
    };
    for (i, y) in symbols.iter().enumerate() {
        let here = format!("{AT}.symbols[{i}]");
        if !(exactly(y, &["key", "display", "kind", "origin", "target"], &[])
            && short_text(y.get("key"), 256)
            && short_text(y.get("display"), 1_024)
            && y.get("target").and_then(Json::as_bool).is_some()
            && y.get("kind").is_some_and(is_sym_kind)
            && y.get("origin").is_some_and(is_origin))
        {
            return bad("Invalid symbol.", here);
        }
        let o = y.get("origin");
        if o.is_some_and(|o| o.has("row")) && !in_range(o.and_then(|o| o.get("row"))) {
            return bad(
                "A symbol's origin names a row the problem does not have.",
                format!("{here}.origin"),
            );
        }
    }

    let notes = match v.get("notes").and_then(Json::as_array) {
        Some(n) if n.len() <= EQUATION_PROBLEM_MAX_NOTES => n,
        _ => return bad("Invalid notes.", format!("{AT}.notes")),
    };
    for (i, n) in notes.iter().enumerate() {
        if !(exactly(n, &["rule", "row", "text"], &[])
            && n.get("rule").and_then(Json::as_str).is_some_and(is_rule_id)
            && in_range(n.get("row"))
            && short_text(n.get("text"), 2_048)
            && n.get("text")
                .and_then(Json::as_str)
                .and_then(binder_text_problem)
                .is_none())
        {
            return bad("Invalid note.", format!("{AT}.notes[{i}]"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    const GOOD: &str = r#"{"contract":"rezanova-equation/problem","version":1,"binder":{"contract":"rezanova-input/bound-problem","version":2,"build":"rezanova-input 0.1.0 fnv1a64:0123456789abcdef"},"rows":[{"math":"x^2=2"},{"keyword":"param","main":"a"}],"solveFor":["x"],"limits":{"work":10,"allocation":20},"symbols":[{"key":"x","display":"x","kind":{"k":"var"},"origin":{"k":"inline","row":0},"target":true}],"notes":[{"rule":"default-real","row":1,"text":"Assumed \\(a\\) is real."}]}"#;

    fn with(edit: &str, value: &str) -> Json {
        let mut v = parse(GOOD).expect("good");
        let path: Vec<&str> = edit.split('.').collect();
        let mut at = &mut v;
        for (i, key) in path.iter().enumerate() {
            let next = match at {
                Json::Object(pairs) => match pairs.iter().position(|(k, _)| k == key) {
                    Some(p) => &mut pairs[p].1,
                    None => {
                        pairs.push(((*key).to_string(), Json::Null));
                        &mut pairs.last_mut().expect("pushed").1
                    }
                },
                Json::Array(items) => &mut items[key.parse::<usize>().expect("index")],
                _ => panic!("no {key}"),
            };
            if i + 1 == path.len() {
                *next = parse(value).expect("value");
                break;
            }
            at = next;
        }
        v
    }

    fn message(v: &Json) -> Option<(&'static str, String)> {
        check_equation_problem(v).err().map(|e| (e.message, e.path))
    }

    #[test]
    fn accepts_a_well_formed_problem() {
        assert_eq!(message(&parse(GOOD).expect("good")), None);
        assert_eq!(message(&with("solveFor", "null")), None);
    }

    #[test]
    fn refuses_as_typescript_does() {
        // checkEquationProblem in Node 24 on the same edits.
        let at = |p: &str| format!("$.primary.problem{p}");
        for (edit, value, msg, path) in [
            ("version", "2", "Invalid stored problem.", at("")),
            ("extra", "1", "Invalid stored problem.", at("")),
            ("binder.version", "1", "Invalid binder identity.", at(".binder")),
            ("rows", "[]", "A stored problem has 1 to 1,000 rows.", at(".rows")),
            (
                "rows.1",
                r#"{"keyword":"x","main":"a"}"#,
                "Invalid row.",
                at(".rows[1]"),
            ),
            (
                "solveFor",
                r#"["x","x"]"#,
                "Solve for is null (automatic) or distinct solver names.",
                at(".solveFor"),
            ),
            (
                "solveFor",
                r#"["1x"]"#,
                "Solve for is null (automatic) or distinct solver names.",
                at(".solveFor"),
            ),
            ("limits.work", "-1", "Invalid limits.", at(".limits")),
            ("symbols.0.key", r#""""#, "Invalid symbol.", at(".symbols[0]")),
            (
                "symbols.0.origin",
                r#"{"k":"inline","row":2}"#,
                "A symbol's origin names a row the problem does not have.",
                at(".symbols[0].origin"),
            ),
            ("notes.0.rule", r#""Default""#, "Invalid note.", at(".notes[0]")),
            ("notes.0.row", "2", "Invalid note.", at(".notes[0]")),
            ("notes.0.text", r#""a_b""#, "Invalid note.", at(".notes[0]")),
        ] {
            assert_eq!(message(&with(edit, value)), Some((msg, path)), "{edit} = {value}");
        }
        let long = format!(r#"[{{"math":"{}"}}]"#, "é".repeat(32 * 1024 + 1));
        assert_eq!(
            message(&with("rows", &long)),
            Some(("The rows are longer than 64 KiB.", at(".rows")))
        );
        // Exactly 64 KiB passes the size check; the note then names a row the problem no longer has.
        let fine = format!(r#"[{{"math":"{}"}}]"#, "é".repeat(32 * 1024));
        assert_eq!(message(&with("rows", &fine)), Some(("Invalid note.", at(".notes[0]"))));
    }
}
