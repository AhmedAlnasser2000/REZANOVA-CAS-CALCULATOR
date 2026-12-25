// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Reading the rows, the request check, routing, and a document's projection and replay (W0C-1 PORT2b). The
//! byte-for-byte proof against TypeScript is the response vectors (`tests/vectors.rs`); these pin each rule.

use rezanova_contract::json::{Json, parse};

use super::*;
use crate::core::decide::{Route, decide_equation, route_of};
use crate::core::execution::Ctx;
use crate::new_equation::types::read_request;
use crate::result::{project_conditions, project_equation_outcome};
use crate::result_read::replay_equation_document;

/// A request as the bridge builds it: one row per `(json, symbols, signs)`, one page row per row.
fn request(rows: &[(&str, &[&str], &[&str])], targets: &[&str], domain: &str) -> Json {
    let quote = |v: &[&str]| {
        format!(
            "[{}]",
            v.iter().map(|s| format!("\"{s}\"")).collect::<Vec<_>>().join(",")
        )
    };
    let solver: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(i, (json, symbols, signs))| {
            format!(
                r#"{{"kind":"relation","json":{json},"symbols":{},"signs":{},"source":{i}}}"#,
                quote(symbols),
                quote(signs)
            )
        })
        .collect();
    let input: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(i, _)| format!(r#"{{"math":"row {i}"}}"#))
        .collect();
    parse(&format!(
        r#"{{"rows":[{}],"input":[{}],"targets":{},"domain":"{domain}","limits":{{"work":20000000000,"allocation":1000000000000}},"digits":6}}"#,
        solver.join(","),
        input.join(","),
        quote(targets)
    ))
    .expect("request")
}

fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::new(20_000_000_000, 1_000_000_000_000))
}

fn edited(base: &Json, key: &str, value: &str) -> Json {
    let mut v = base.clone();
    if let Json::Object(pairs) = &mut v {
        let value = parse(value).expect("value");
        match pairs.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value,
            None => pairs.push((key.to_string(), value)),
        }
    }
    v
}

#[test]
fn the_request_check_keeps_every_rule() {
    let ok = request(&[(r#"["Equal",["Power","x",2],2]"#, &["x"], &["eq"])], &["x"], "real");
    assert!(read_request(&ok).is_some());
    for (key, value) in [
        ("digits", "0"),
        ("digits", "51"),
        ("digits", "6.5"),
        ("targets", r#"["x","x"]"#),
        ("targets", r#"["1x"]"#),
        ("domain", r#""rational""#),
        ("limits", r#"{"work":1}"#),
        ("limits", r#"{"work":-1,"allocation":1}"#),
        ("input", "[]"),
        ("input", r#"[{"math":"x","main":"y"}]"#),
        ("rows", "[]"),
        (
            "rows",
            r#"[{"kind":"relation","json":0,"symbols":["x"],"signs":["eq"],"source":1}]"#,
        ),
        (
            "rows",
            r#"[{"kind":"relation","json":0,"symbols":["x"],"signs":[],"source":0}]"#,
        ),
        (
            "rows",
            r#"[{"kind":"relation","json":0,"symbols":["x"],"signs":["le"],"source":0}]"#,
        ),
        (
            "rows",
            r#"[{"kind":"relation","json":0,"symbols":["x"],"signs":["eq"],"source":0,"logic":false}]"#,
        ),
        (
            "rows",
            r#"[{"kind":"relation","json":0,"symbols":["x"],"signs":["eq"],"source":0,"extra":1}]"#,
        ),
        (
            "rows",
            r#"[{"kind":"relation","symbols":["x"],"signs":["eq"],"source":0}]"#,
        ),
        ("problem", "null"),
        ("problem", r#"{"contract":"rezanova-equation/problem"}"#),
        ("extra", "1"),
    ] {
        assert!(read_request(&edited(&ok, key, value)).is_none(), "{key} = {value}");
    }
    // A long declaration row: its fields joined with U+0000 count toward the 64 KiB.
    let long = format!(
        r#"[{{"keyword":"let","main":"{}","where":"","meaning":""}}]"#,
        "a".repeat(64 * 1024 - 2)
    );
    assert!(read_request(&edited(&ok, "input", &long)).is_some());
    let longer = format!(
        r#"[{{"keyword":"let","main":"{}","where":"","meaning":""}}]"#,
        "a".repeat(64 * 1024 - 1)
    );
    assert!(read_request(&edited(&ok, "input", &longer)).is_none());
}

#[test]
fn a_stored_problem_must_hold_the_request_rows() {
    let ok = request(&[(r#"["Equal","x",1]"#, &["x"], &["eq"])], &["x"], "real");
    let problem = |rows: &str| {
        format!(
            r#"{{"contract":"rezanova-equation/problem","version":1,"binder":{{"contract":"rezanova-input/bound-problem","version":2,"build":"rezanova-input 0.1.0 fnv1a64:0123456789abcdef"}},"rows":{rows},"solveFor":null,"limits":{{"work":1,"allocation":1}},"symbols":[],"notes":[]}}"#
        )
    };
    assert!(read_request(&edited(&ok, "problem", &problem(r#"[{"math":"row 0"}]"#))).is_some());
    assert!(read_request(&edited(&ok, "problem", &problem(r#"[{"math":"row 1"}]"#))).is_none());
}

fn lowered(
    rows: &[(&str, &[&str], &[&str])],
    targets: &[&str],
    domain: &str,
) -> (ExpressionStore, Result<LoweredEquation, LowerError>) {
    let mut s = store();
    let r = read_request(&request(rows, targets, domain)).expect("valid");
    let out = lower_equation(&mut s, &r);
    (s, out)
}

fn refusal(out: Result<LoweredEquation, LowerError>) -> (String, Vec<RowNote>) {
    match out {
        Err(LowerError::Input { message, notes }) => (message, notes),
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn rows_are_refused_with_their_notes() {
    let (_, out) = lowered(&[(r#"["Less","x",1]"#, &["x"], &["order"])], &["x"], "complex");
    assert_eq!(
        refusal(out),
        (
            "Inequalities need real numbers.".to_string(),
            vec![RowNote::Error("Inequalities need real numbers.".into())]
        )
    );
    let (_, out) = lowered(&[(r#"["Equal",["Factorial","x"],1]"#, &["x"], &["eq"])], &["x"], "real");
    let (message, notes) = refusal(out);
    assert_eq!(message, "Factorial is not supported here.");
    assert_eq!(notes, vec![RowNote::Error(message.clone())]);
    let (_, out) = lowered(
        &[
            (r#"["Equal","x",1]"#, &["x"], &["eq"]),
            (r#"["Greater","a",0]"#, &["a"], &["order"]),
        ],
        &["x"],
        "real",
    );
    assert_eq!(
        refusal(out),
        (
            "a does not appear in the other rows.".to_string(),
            vec![
                RowNote::Relation,
                RowNote::Error("a does not appear in the other rows.".into())
            ]
        )
    );
    let (_, out) = lowered(&[(r#"["Equal","x",1]"#, &["x"], &["eq"])], &["x", "y"], "real");
    assert_eq!(refusal(out).0, "y does not appear in an equation row.");
}

#[test]
fn formulas_are_read_in_negation_normal_form() {
    let mut s = store();
    let json = parse(r#"["Not",["Or",["Less","x",0],["Greater","x",1]]]"#).expect("json");
    let f = read_formula(&mut s, &json).expect("budget").expect("read");
    let canonical = canonical_formula(&mut s, &f, false).expect("canonical");
    // ¬(x < 0 ∨ x > 1) is 0 ≤ x ∧ x ≤ 1.
    assert!(matches!(&canonical, crate::core::representation::relation::Formula::And(args) if args.len() == 2));
    let bad = parse(r#"["ForAll","1x",["Less","x",0]]"#).expect("json");
    assert_eq!(
        read_formula(&mut s, &bad).expect("budget"),
        Err(ReadFailure::Invalid("ForAll needs a variable name".into()))
    );
}

#[test]
fn domain_conditions_follow_the_structure() {
    let (mut s, out) = lowered(
        &[(r#"["Equal",["Ln","x"],["Sqrt","x"]]"#, &["x"], &["eq"])],
        &["x"],
        "real",
    );
    let lowered = out.expect("lowered");
    let conditions = domain_conditions(&mut s, &lowered.problem).expect("conditions");
    let kinds: Vec<&str> = conditions.iter().map(|c| c.kind.name()).collect();
    // ln x needs x > 0; √x needs x ≥ 0 (a separate condition: only nonzero is dropped beside positive).
    assert!(kinds.contains(&"positive"), "{kinds:?}");
    let shown = project_conditions(&mut s, &lowered.problem, &conditions).expect("projected");
    assert_eq!(shown.len(), conditions.len());
}

#[test]
fn the_router_names_each_route() {
    let route = |rows: &[(&str, &[&str], &[&str])], targets: &[&str], domain: &str| {
        let (mut s, out) = lowered(rows, targets, domain);
        let l = out.expect("lowered");
        route_of(&mut s, &l.problem).expect("route")
    };
    assert_eq!(
        route(&[(r#"["Equal",["Power","x",2],2]"#, &["x"], &["eq"])], &["x"], "real"),
        Route::Polynomial
    );
    assert_eq!(
        route(&[(r#"["Equal",["Abs","x"],1]"#, &["x"], &["eq"])], &["x"], "complex"),
        Route::ComplexConstraint
    );
    assert_eq!(
        route(&[(r#"["Equal",["Abs","x"],1]"#, &["x"], &["eq"])], &["x"], "real"),
        Route::ClosedForm
    );
    assert_eq!(
        route(&[(r#"["Equal",["Exp","x"],2]"#, &["x"], &["eq"])], &["x"], "real"),
        Route::ClosedForm
    );
    assert_eq!(
        route(&[(r#"["Equal","x","Pi"]"#, &["x"], &["eq"])], &["x"], "real"),
        Route::Constants
    );
    assert_eq!(
        route(&[(r#"["Equal","x","ImaginaryUnit"]"#, &["x"], &["eq"])], &["x"], "real"),
        Route::RealRestriction
    );
    assert_eq!(
        route(
            &[(r#"["Equal",["Multiply","a","x"],1]"#, &["a", "x"], &["eq"])],
            &["x"],
            "complex"
        ),
        Route::Parametric
    );
    assert_eq!(
        route(
            &[(r#"["Equal",["Multiply","a","x"],1]"#, &["a", "x"], &["eq"])],
            &["x"],
            "real"
        ),
        Route::Parametric
    );
    assert_eq!(
        route(
            &[
                (r#"["Equal","x","y"]"#, &["x", "y"], &["eq"]),
                (r#"["Equal","x",1]"#, &["x"], &["eq"])
            ],
            &["x", "y"],
            "complex"
        ),
        Route::System
    );
}

#[test]
fn a_polynomial_answer_is_projected_and_replayed() {
    let (mut s, out) = lowered(&[(r#"["Equal",["Power","x",2],2]"#, &["x"], &["eq"])], &["x"], "real");
    let l = out.expect("lowered");
    let outcome = decide_equation(&mut s, &l.problem).expect("decided");
    let result = project_equation_outcome(&mut s, &l.problem, &outcome, &outcome, None).expect("projected");
    assert_eq!(result.kind, "success");
    let text = result.document.to_text();
    assert!(text.starts_with(r#"{"outcomeKind":"success","title":"Equation","warnings":[],"primary":{"kind":"equation-outcome","domain":"real","targets":["x"],"parameters":[],"polynomials":[["-2","0","1"]],"roots":[{"kind":"real-algebraic","symbol":"r_1","polynomial":0,"#), "{text}");
    assert!(text.ends_with(r#","version":7}"#), "{text}");
}

#[test]
fn the_complex_refusal_is_an_error_document() {
    let (mut s, out) = lowered(&[(r#"["Equal",["Abs","x"],1]"#, &["x"], &["eq"])], &["x"], "complex");
    let l = out.expect("lowered");
    let outcome = decide_equation(&mut s, &l.problem).expect("decided");
    let result = project_equation_outcome(&mut s, &l.problem, &outcome, &outcome, None).expect("projected");
    assert_eq!(result.kind, "error");
    assert_eq!(
        result.document.to_text(),
        r#"{"outcomeKind":"error","title":"Equation","error":"No answer (unsupported).","warnings":[],"primary":{"kind":"equation-outcome","domain":"complex","targets":["x"],"parameters":[],"roots":[],"outcome":{"kind":"unsupported","reason":"absolute values and radicals of the target are decided over the reals only"},"provenance":{"verification":"not-applicable","rules":[]}},"version":7}"#
    );
}

#[test]
fn a_document_does_not_replay_against_another_answer() {
    // Replay compares the sets: the document of x² = 2 reads back to the same answer, never to x² = 3's.
    let (mut s, out) = lowered(&[(r#"["Equal",["Power","x",2],2]"#, &["x"], &["eq"])], &["x"], "real");
    let l = out.expect("lowered");
    let outcome = decide_equation(&mut s, &l.problem).expect("decided");
    let doc = project_equation_outcome(&mut s, &l.problem, &outcome, &outcome, None)
        .expect("projected")
        .document;
    replay_equation_document(&mut s, &l.problem, &outcome, &doc, &[]).expect("its own answer");
    let (mut t, out) = lowered(&[(r#"["Equal",["Power","x",2],3]"#, &["x"], &["eq"])], &["x"], "real");
    let other = out.expect("lowered");
    let different = decide_equation(&mut t, &other.problem).expect("decided");
    assert!(replay_equation_document(&mut t, &other.problem, &different, &doc, &[]).is_err());
}
