// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Large answers through the whole run (EQUATION-TIDY2 part 5): shared polynomials with their names, the position of a
//! root among all real roots of its polynomial, and an answer that is over the size limit.

use rezanova_contract::json::{Json, parse};

use super::service::execute_equation;

/// Rows as `(MathJSON, symbols, sign)` in the unknowns `targets`.
fn solve(rows: &[(&str, &str, &str)], targets: &str) -> Json {
    let solver: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(i, (json, symbols, sign))| {
            format!(r#"{{"kind":"relation","json":{json},"symbols":[{symbols}],"signs":["{sign}"],"source":{i}}}"#)
        })
        .collect();
    let input: Vec<String> = (0..rows.len()).map(|i| format!(r#"{{"math":"row {i}"}}"#)).collect();
    let request = parse(&format!(
        r#"{{"rows":[{}],"input":[{}],"targets":[{targets}],"domain":"real","limits":{{"work":20000000000,"allocation":1000000000000}},"digits":6}}"#,
        solver.join(","),
        input.join(",")
    ))
    .expect("request");
    let mut previews = 0;
    let response = execute_equation(&request, &mut |_| previews += 1);
    let title = response
        .get("document")
        .and_then(|d| d.get("title"))
        .and_then(Json::as_str);
    assert_eq!(
        previews,
        usize::from(title == Some("Equation")),
        "a preview for an answer that fits"
    );
    response
}

fn lines(response: &Json) -> Vec<String> {
    let text = response
        .get("presentations")
        .and_then(|p| p.get("exact")?.get("plainText")?.as_str())
        .unwrap_or_default();
    text.lines().map(|l| l.trim().to_string()).collect()
}

#[test]
fn a_position_counts_the_roots_that_the_problem_leaves_out() {
    // x⁷ − 3x + 1 = 0 has three real roots, and the first is below 0.
    const SEVENTH: &str = r#"["Equal",["Add",["Power","x",7],["Multiply",-3,"x"],1],0]"#;
    let r = solve(
        &[(SEVENTH, r#""x""#, "eq"), (r#"["Greater","x",0]"#, r#""x""#, "order")],
        r#""x""#,
    );
    assert_eq!(
        lines(&r),
        [
            "x ≈ 0.333486",
            "the 2nd smallest real root of x^7 - 3x + 1 = 0",
            "x ≈ 1.133197",
            "the largest real root of x^7 - 3x + 1 = 0",
        ]
    );
}

#[test]
fn a_shared_polynomial_is_named_in_the_unknown_it_belongs_to() {
    let quintic = |v: &str| {
        format!(
            r#"["Equal",["Add",["Power","{v}",5],["Multiply",-123456789,["Power","{v}",3]],["Multiply",987654321,"{v}"],123456789],0]"#
        )
    };
    const WRITTEN: &str = "^5 - 123456789";
    let one = lines(&solve(&[(&quintic("x"), r#""x""#, "eq")], r#""x""#));
    assert_eq!(one[1], "the smallest real root of p₁");
    assert_eq!(
        one.last().map(String::as_str),
        Some("p₁(x) = x^5 - 123456789x^3 + 987654321x + 123456789")
    );
    assert_eq!(one.iter().filter(|l| l.contains(WRITTEN)).count(), 1, "{one:?}");
    // The same polynomial for x and for y: a neutral letter.
    let rows = [quintic("x"), quintic("y")];
    let two = lines(&solve(
        &[(&rows[0], r#""x""#, "eq"), (&rows[1], r#""y""#, "eq")],
        r#""x","y""#,
    ));
    assert!(two.contains(&"x: the smallest real root of p₁".to_string()), "{two:?}");
    assert!(two.contains(&"y: the largest real root of p₁".to_string()));
    assert_eq!(
        two.last().map(String::as_str),
        Some("p₁(t) = t^5 - 123456789t^3 + 987654321t + 123456789")
    );
}

#[test]
fn an_answer_over_the_limit_says_that_it_was_solved() {
    // sin x = 0 on 0 ≤ x ≤ 4600 has the 1,465 solutions 0, π, 2π, …, 1464π. A solution kπ takes seven values and the
    // first two take four.
    let r = solve(
        &[
            (r#"["Equal",["Sin","x"],0]"#, r#""x""#, "eq"),
            (r#"["LessEqual",0,"x",4600]"#, r#""x""#, "order"),
        ],
        r#""x""#,
    );
    let document = r.get("document").expect("a document");
    let field = |k: &str| document.get(k).and_then(Json::as_str).unwrap_or_default();
    assert_eq!(
        (field("outcomeKind"), field("title")),
        ("error", "Solved, but too large to show")
    );
    assert_eq!(
        field("error"),
        "The answer was found and checked. It has 10,272 values, and the limit is 10,000."
    );
}
