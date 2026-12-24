// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The list of polynomials is written once and read strictly: a real answer whose list was changed in any way is
//! refused, by the reader or by the comparison with the solved set.

use rezanova_contract::json::{Json, parse};

use super::*;
use crate::core::decide::decide_equation;
use crate::core::execution::Ctx;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::RelationProblem;
use crate::core::representation::solution_set::EquationOutcome;
use crate::new_equation::types::read_request;
use crate::result::project_equation_outcome;
use crate::result_read::replay_equation_document;
use crate::service::input::lower_equation;

fn n(v: i64) -> BigInt {
    BigInt::from(v)
}

/// A solved problem over ℝ: the run's store, the problem, its answer and the document.
fn solved(rows: &str, targets: &str) -> (ExpressionStore, RelationProblem, EquationOutcome, Json) {
    let request = parse(&format!(
        r#"{{"rows":[{rows}],"input":[{{"math":"row"}}],"targets":[{targets}],"domain":"real","limits":{{"work":20000000000,"allocation":1000000000000}},"digits":6}}"#
    ))
    .expect("request");
    let request = read_request(&request).expect("a valid request");
    let mut store = ExpressionStore::new(Ctx::new(request.work, request.allocation));
    let problem = lower_equation(&mut store, &request).expect("rows").problem;
    let outcome = decide_equation(&mut store, &problem).expect("decided");
    let doc = project_equation_outcome(&mut store, &problem, &outcome, &outcome, None)
        .expect("projected")
        .document;
    (store, problem, outcome, doc)
}

/// x³ − 3x + 1 = 0 and y³ − 4y + 1 = 0: nine points, six roots, two polynomials.
fn two_cubics() -> (ExpressionStore, RelationProblem, EquationOutcome, Json) {
    solved(
        r#"{"kind":"relation","json":["Equal",["Add",["Power","x",3],["Multiply",-3,"x"],1],0],"symbols":["x"],"signs":["eq"],"source":0},{"kind":"relation","json":["Equal",["Add",["Power","y",3],["Multiply",-4,"y"],1],0],"symbols":["y"],"signs":["eq"],"source":0}"#,
        r#""x","y""#,
    )
}

fn at<'a>(v: &'a mut Json, key: &str) -> &'a mut Json {
    match v {
        Json::Object(pairs) => pairs.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v).expect(key),
        Json::Array(items) => &mut items[key.parse::<usize>().expect("an index")],
        _ => panic!("{key} of a leaf"),
    }
}

/// The document with one value replaced, named by its path under `primary`.
fn changed(doc: &Json, path: &str, value: &str) -> Json {
    let mut out = doc.clone();
    let mut slot = at(&mut out, "primary");
    for key in path.split('/') {
        slot = at(slot, key);
    }
    *slot = parse(value).expect("value");
    out
}

#[test]
fn a_polynomial_is_written_once_in_the_order_of_the_roots() {
    let mut list = PolynomialList::default();
    assert!(list.to_json().is_none());
    let (a, b) = ([n(1), n(-3), n(0), n(1)], [n(-2), n(0), n(1)]);
    assert_eq!([list.place(&a), list.place(&b), list.place(&a)], [0, 1, 0]);
    assert_eq!(
        list.to_json().expect("a list").to_text(),
        r#"[["1","-3","0","1"],["-2","0","1"]]"#
    );
    let term = |k| term_json(k, &a[k], "t").to_text();
    assert_eq!(
        [term(0), term(1), term(3)],
        ["1", r#"["Multiply",-3,"t"]"#, r#"["Power","t",3]"#]
    );
}

#[test]
fn an_answer_stores_each_polynomial_once() {
    let (_, _, _, doc) = two_cubics();
    let primary = doc.get("primary").expect("primary");
    assert_eq!(
        primary.get("polynomials").expect("the list").to_text(),
        r#"[["1","-3","0","1"],["1","-4","0","1"]]"#
    );
    let named: Vec<i64> = primary
        .get("roots")
        .and_then(Json::as_array)
        .expect("roots")
        .iter()
        .map(|r| r.get("polynomial").and_then(Json::as_safe_integer).expect("a place"))
        .collect();
    assert_eq!(named.len(), 6);
    assert_eq!(named.iter().filter(|&&p| p == 0).count(), 3);
    // An answer without algebraic roots has no list.
    let (_, _, _, doc) = solved(
        r#"{"kind":"relation","json":["Equal","x",1],"symbols":["x"],"signs":["eq"],"source":0}"#,
        r#""x""#,
    );
    assert!(!doc.get("primary").expect("primary").has("polynomials"));
}

#[test]
fn a_changed_list_is_refused() {
    let (mut store, problem, outcome, doc) = two_cubics();
    replay_equation_document(&mut store, &problem, &outcome, &doc, &[]).expect("the answer itself");
    // Every reader starts without anything proven, as for a document from elsewhere.
    let mut refused = |doc: &Json, reason: &str| {
        store.ctx = Ctx::unbounded();
        let e = replay_equation_document(&mut store, &problem, &outcome, doc, &[]).expect_err(reason);
        assert_eq!(e.reason, reason);
    };
    let list = |text: &str| changed(&doc, "polynomials", text);
    let coefficient = |text: &str| changed(&doc, "polynomials/0/1", text);

    let plain = "a stored coefficient is not a plain integer";
    for text in [
        r#""+3""#, r#""03""#, r#""-03""#, r#""-0""#, r#""""#, r#""-""#, r#"" 3""#, r#""3.0""#, r#""3e0""#, "3", "null",
    ] {
        refused(&coefficient(text), plain);
    }
    refused(&list(r#"["1",["1","-4","0","1"]]"#), plain);

    let empty = "the list of polynomials is empty or not a list";
    refused(&list("[]"), empty);
    refused(&list("{}"), empty);

    let degree = "a stored polynomial has no degree or a leading zero";
    refused(&list(r#"[["1"],["1","-4","0","1"]]"#), degree);
    refused(&list(r#"[[],["1","-4","0","1"]]"#), degree);
    refused(&list(r#"[["1","-3","0","1","0"],["1","-4","0","1"]]"#), degree);

    let twice = r#"[["1","-3","0","1"],["1","-3","0","1"]]"#;
    refused(&list(twice), "a polynomial is stored twice");
    refused(
        &list(r#"[["1","-3","0","1"],["1","-4","0","1"],["1","-5","0","1"]]"#),
        "a stored polynomial belongs to no root",
    );

    // A list left out, too short or in another order, or a polynomial that is not minimal.
    let next = "a root names a polynomial that is not the next of the list";
    refused(&list(r#"[["1","-3","0","1"]]"#), next);
    let mut without = doc.clone();
    if let Json::Object(pairs) = at(&mut without, "primary") {
        pairs.retain(|(k, _)| k != "polynomials");
    }
    refused(&without, next);
    for text in ["1", "-1", "2", "0.5", r#""0""#, r#"["Power","r_1",2]"#] {
        refused(&changed(&doc, "roots/0/polynomial", text), next);
    }
    let one = "a root binder does not isolate exactly one root";
    refused(&coefficient(r#""3""#), one);
    // An interval that holds all three roots of its polynomial, and one that holds none.
    let bounds = |lo: &str, hi: &str| changed(&changed(&doc, "roots/0/lo/mathJson", lo), "roots/0/hi/mathJson", hi);
    refused(&bounds("-10", "10"), one);
    refused(&bounds("10", "11"), one);
    // Exchanged, each interval still holds one root, of the other polynomial: another answer.
    refused(
        &list(r#"[["1","-4","0","1"],["1","-3","0","1"]]"#),
        "the document reads back to a different set",
    );
    let minimal = "not a minimal polynomial (primitive, positive leading coefficient, irreducible)";
    refused(&list(r#"[["2","-6","0","2"],["1","-4","0","1"]]"#), minimal);
    refused(&list(r#"[["-1","3","0","-1"],["1","-4","0","1"]]"#), minimal);
    refused(&list(r#"[["0","-3","0","1"],["1","-4","0","1"]]"#), minimal);
}

#[test]
fn exchanged_values_are_another_answer() {
    let (mut store, problem, outcome, doc) = two_cubics();
    let primary = doc.get("primary").expect("primary");
    let points = primary
        .get("outcome")
        .and_then(|o| o.get("set")?.get("points")?.as_array())
        .expect("points");
    // The first two points that differ in y: with their y exchanged, two points of the answer are gone.
    let x = |i: usize, k: usize| points[i].as_array().expect("a point")[k].to_text();
    let j = (1..points.len())
        .find(|&j| x(j, 0) != x(0, 0) && x(j, 1) != x(0, 1))
        .expect("another point");
    let half = changed(&doc, "outcome/set/points/0/1", &x(j, 1));
    let both = changed(&half, &format!("outcome/set/points/{j}/1"), &x(0, 1));
    let e = replay_equation_document(&mut store, &problem, &outcome, &both, &[]).expect_err("another answer");
    assert_eq!(e.reason, "the document reads back to a different set");
}
