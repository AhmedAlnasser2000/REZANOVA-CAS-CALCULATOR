// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Which polynomials get a name, which name and variable, and what the rows, the closing list and both copies say.

use rezanova_contract::json::{Json, parse};

use super::*;
use crate::new_equation::types::OutputStyle;
use crate::presentation::{Presentation, present};

/// x^9 + … whose text has exactly `length` characters: the constant term fills up.
fn polynomial(length: usize) -> Vec<String> {
    let digits = length - "x^9 + ".len();
    let mut out = vec!["7".repeat(digits)];
    out.extend(["0"; 8].map(str::to_string));
    out.push("1".to_string());
    out
}

/// An answer whose points hold real roots: `points` by the numbers of their roots, and each root's polynomial. The
/// layout without a core says "the real root of … in (…)" and needs no solving.
fn answer(polynomials: &[Vec<String>], roots: &[usize], targets: &[&str], points: &[&[usize]], extra: &str) -> Json {
    let quoted = |v: &[String]| format!("[{}]", v.iter().map(|c| format!("{c:?}")).collect::<Vec<_>>().join(","));
    let list = polynomials.iter().map(|p| quoted(p)).collect::<Vec<_>>().join(",");
    let roots = roots.iter().enumerate().map(|(i, p)| {
        format!(
            r#"{{"kind":"real-algebraic","symbol":"r_{}","polynomial":{p},"lo":{{"mathJson":{i}}},"hi":{{"mathJson":{}}}}}"#,
            i + 1,
            i + 1
        )
    });
    let points = points.iter().map(|p| {
        let values = p.iter().map(|r| format!(r#"{{"mathJson":"r_{}"}}"#, r + 1));
        format!("[{}]", values.collect::<Vec<_>>().join(","))
    });
    let names = quoted(&targets.iter().map(|t| t.to_string()).collect::<Vec<_>>());
    parse(&format!(
        r#"{{"primary":{{"domain":"real","targets":{names},"polynomials":[{list}],"roots":[{}],"outcome":{{"kind":"solved","set":{{"kind":"finite","variables":{names},"points":[{}]}}}}{extra}}}}}"#,
        roots.collect::<Vec<_>>().join(","),
        points.collect::<Vec<_>>().join(",")
    ))
    .expect("a document")
}

fn shown(doc: &Json) -> Presentation {
    present(doc, OutputStyle::Exact, 6, None).expect("rows")
}

#[test]
fn the_terms_of_a_polynomial_read_as_the_printer_writes_it() {
    let cases: [&[i64]; 9] = [
        &[1, -3, 0, 0, 0, 0, 0, 1],
        &[-2, 0, 1],
        &[0, 1],
        &[5, -1],
        &[-1, -1, -1, 1],
        &[-9_007_199_254_740_993, 1, 0, 12],
        &[7, 0, 0, 0, -3],
        &[1, 1],
        &[-4, 0, 0, 2, 0, 0, -1],
    ];
    for cs in cases {
        let cs: Vec<BigInt> = cs.iter().map(|&c| BigInt::from(c)).collect();
        for variable in ["x", "r_1", "speed"] {
            let mut sum = vec![Json::str("Add")];
            sum.extend(
                cs.iter()
                    .enumerate()
                    .filter(|(_, c)| !c.is_zero())
                    .map(|(k, c)| term_json(k, c, variable)),
            );
            let whole = if sum.len() == 2 {
                sum.remove(1)
            } else {
                Json::Array(sum)
            };
            let options = EquationPrintOptions {
                descending_in: Some(variable.to_string()),
                ..EquationPrintOptions::default()
            };
            let printed = print_equation_math(&whole, &options).expect("printed");
            let ours = terms(&cs, variable);
            let line = joined(&ours);
            assert_eq!((line.latex, line.text), (printed.latex, printed.text));
            // The digits are apart from the power, so that a long number can wrap.
            assert!(
                variable == "speed"
                    || ours
                        .iter()
                        .all(|t| !t.rest.latex.starts_with(|c: char| c.is_ascii_digit()))
            );
        }
    }
}

#[test]
fn a_long_polynomial_that_two_rows_share_is_written_once() {
    let long = polynomial(41);
    let p = shown(&answer(std::slice::from_ref(&long), &[0, 0], &["x"], &[&[0], &[1]], ""));
    let text = format!("x^9 + {}", long[0]);
    assert_eq!(text.len(), 41);
    assert_eq!(
        p.plain_text.lines().collect::<Vec<_>>(),
        [
            "x = r₁".to_string(),
            "x = r₂".to_string(),
            "  r₁: the real root of p₁ in (0, 1)".to_string(),
            "  r₂: the real root of p₁ in (1, 2)".to_string(),
            format!("p₁(t) = t^9 + {}", long[0]),
        ]
    );
    assert!(
        p.copy_latex
            .ends_with(&format!(" \\\\ p_{{1}}\\left(t\\right) = t^{{9}} + {}", long[0]))
    );
    assert_eq!(p.copy_latex.matches(&long[0]).count(), 1);
    // The rows know where they say the name.
    for row in &p.rows[2..] {
        let name = row.name.as_ref().expect("a name");
        assert_eq!(name.polynomial, 0);
        let units: Vec<u16> = row.latex.encode_utf16().collect();
        assert_eq!(String::from_utf16_lossy(&units[name.span.0..name.span.1]), "p_{1}");
    }
    assert!(p.rows[..2].iter().all(|r| r.name.is_none()));
}

#[test]
fn a_short_polynomial_or_one_that_stands_once_is_written_out() {
    // 40 characters, shared; 300, alone.
    let shared = shown(&answer(&[polynomial(40)], &[0, 0], &["x"], &[&[0], &[1]], ""));
    let alone = shown(&answer(&[polynomial(300)], &[0], &["x"], &[&[0]], ""));
    for p in [shared, alone] {
        assert!(p.polynomials.is_empty() && p.rows.iter().all(|r| r.name.is_none()));
        assert!(
            p.plain_text.contains("r₁: the real root of r₁^9 + 777"),
            "{}",
            p.plain_text
        );
        assert!(p.plain_text.contains("7 = 0 in (0, 1)"));
        assert!(!p.to_json().has("polynomials"));
    }
}

#[test]
fn a_very_long_polynomial_is_named_wherever_it_stands_and_folded() {
    let p = shown(&answer(&[polynomial(301)], &[0], &["x"], &[&[0]], ""));
    let [named] = p.polynomials.as_slice() else { panic!() };
    assert!(named.folded);
    assert_eq!((named.degree, named.terms.len()), (9, 2));
    assert!(p.plain_text.ends_with(&polynomial(301)[0]), "Copy text has it in full");
    let json = p.to_json();
    let stored = &json.get("polynomials").and_then(Json::as_array).expect("the list")[0];
    assert_eq!(stored.get("name").and_then(Json::as_str), Some("p_{1}"));
    assert_eq!(stored.get("head").and_then(Json::as_str), Some("p_{1}\\left(t\\right)"));
    let filled = &polynomial(301)[0];
    assert_eq!(
        stored.get("terms").expect("terms").to_text(),
        format!(r#"[["+","","t^{{9}}"],["+","{filled}",""]]"#)
    );
    // One that is only shared and long is not folded.
    let p = shown(&answer(&[polynomial(300)], &[0, 0], &["x"], &[&[0], &[1]], ""));
    assert!(!p.polynomials[0].folded);
}

#[test]
fn names_follow_the_rows_and_avoid_the_answers_own() {
    let two = [polynomial(50), polynomial(60)];
    let points: [&[usize]; 4] = [&[0], &[1], &[2], &[3]];
    let of = |target: &str, parameters: &str| {
        let extra = format!(r#","parameters":[{parameters}]"#);
        let p = shown(&answer(&two, &[0, 1, 1, 0], &[target], &points, &extra));
        p.polynomials.iter().map(|q| q.head.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(of("x", ""), ["p₁(t)", "p₂(t)"]);
    assert_eq!(of("p", ""), ["q₁(t)", "q₂(t)"]);
    assert_eq!(of("t", r#""p_7","q""#), ["P₁(s)", "P₂(s)"]);
    assert_eq!(of("x", r#""p","q2","P_1""#), ["Q₁(t)", "Q₂(t)"]);
    // A name that only begins with the letter does not take it, and with all four taken the number is free.
    assert_eq!(of("x", r#""pressure""#), ["p₁(t)", "p₂(t)"]);
    assert_eq!(of("x", r#""p_2","q","P","Q""#), ["p₁(t)", "p₃(t)"]);
}
