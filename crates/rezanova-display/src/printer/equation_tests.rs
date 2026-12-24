// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The printer against TypeScript's answers (`equation_cases.json`, written by `tools/equation-port/printer-cases.ts`
//! from the frozen referee): sums, products, fractions, powers, roots, functions, names, factor order, relation
//! layout (zero to the right, all-negative flips, a constant split off, isolation), signs, chains and failures.

use std::collections::{HashMap, HashSet};

use rezanova_contract::json::{Json, parse};

use super::*;

fn options(o: &Json) -> EquationPrintOptions {
    let strings = |key: &str| -> Vec<String> {
        o.get(key)
            .and_then(Json::as_array)
            .map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    };
    let names: HashMap<String, PrintedEquationMath> = o
        .get("names")
        .and_then(Json::as_object)
        .map(|pairs| {
            pairs
                .iter()
                .map(|(k, v)| {
                    let field = |f: &str| v.get(f).and_then(Json::as_str).unwrap_or_default().to_string();
                    (
                        k.clone(),
                        PrintedEquationMath {
                            latex: field("latex"),
                            text: field("text"),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    EquationPrintOptions {
        names,
        descending_in: o.get("descendingIn").and_then(Json::as_str).map(str::to_string),
        constants: strings("constants").into_iter().collect::<HashSet<_>>(),
        isolate: strings("isolate"),
    }
}

fn operator(name: &str) -> RelationOperator {
    match name {
        "eq" => RelationOperator::Eq,
        "ne" => RelationOperator::Ne,
        "gt" => RelationOperator::Gt,
        "ge" => RelationOperator::Ge,
        "lt" => RelationOperator::Lt,
        "le" => RelationOperator::Le,
        other => panic!("operator {other}"),
    }
}

fn printed(p: &PrintedEquationMath) -> Json {
    Json::object(vec![
        ("latex", Json::str(p.latex.clone())),
        ("text", Json::str(p.text.clone())),
    ])
}

#[test]
fn prints_as_typescript_prints() {
    let cases = parse(include_str!("equation_cases.json")).expect("cases");
    let mut checked = 0;
    for case in cases.as_array().expect("array") {
        let v = case.get("v").cloned().unwrap_or(Json::Null);
        let empty = Json::Object(Vec::new());
        let o = options(case.get("o").unwrap_or(&empty));
        let got = match case.get("f").and_then(Json::as_str) {
            Some("math") => print_equation_math(&v, &o).map_or(Json::Null, |p| printed(&p)),
            Some("relation") => {
                let op = operator(case.get("op").and_then(Json::as_str).expect("op"));
                let other = case.get("other").cloned().unwrap_or(Json::Null);
                print_relation(&v, op, &other, &o).map_or(Json::Null, |r| {
                    Json::object(vec![
                        ("latex", Json::str(r.latex)),
                        ("text", Json::str(r.text)),
                        ("op", Json::str(r.op.name())),
                        ("left", Json::str(r.left_json.to_text())),
                        ("right", Json::str(r.right_json.to_text())),
                    ])
                })
            }
            Some("signed") => print_signed(&v, &o).map_or(Json::Null, |s| {
                Json::object(vec![
                    ("negative", Json::Bool(s.negative)),
                    ("latex", Json::str(s.magnitude.latex)),
                    ("text", Json::str(s.magnitude.text)),
                ])
            }),
            Some("chain") => {
                let none = EquationPrintOptions::default();
                let rel = |v: Json, op, other: i64| print_relation(&v, op, &Json::int(other), &none).expect("relation");
                let lo = rel(Json::str("x"), RelationOperator::Ge, 1);
                let hi = rel(Json::str("x"), RelationOperator::Lt, 3);
                let other = rel(Json::str("y"), RelationOperator::Lt, 3);
                let chained = |a: &PrintedRelation, b: &PrintedRelation| {
                    chain_relations(a, b).map_or(Json::Null, |p| printed(&p))
                };
                Json::Array(vec![chained(&lo, &hi), chained(&lo, &other), chained(&hi, &lo)])
            }
            other => panic!("case kind {other:?}"),
        };
        let want = case.get("want").cloned().unwrap_or(Json::Null);
        assert_eq!(got.to_text(), want.to_text(), "{}", case.to_text());
        checked += 1;
    }
    assert!(checked > 80, "{checked} cases");
}

/// i stands before a root (EQUATION-TIDY2): √3i could be read as √(3i).
#[test]
fn i_stands_before_a_root() {
    for (json, latex, text) in [
        (
            r#"["Multiply",["Power",3,["Rational",1,2]],"ImaginaryUnit"]"#,
            r"i\sqrt{3}",
            "i√3",
        ),
        (
            r#"["Multiply",2,["Power",["Multiply","Pi","k"],["Rational",1,2]],"ImaginaryUnit"]"#,
            r"2i\sqrt{\pi k}",
            "2i√(πk)",
        ),
        (r#"["Multiply",2,"Pi","k","ImaginaryUnit"]"#, r"2\pi ki", "2πki"),
        (
            r#"["Multiply",["Power",432,["Rational",1,6]],"ImaginaryUnit"]"#,
            r"\sqrt[6]{432}i",
            "432^(1/6)i",
        ),
        (r#"["Multiply",["Power",3,["Rational",1,2]],"x"]"#, r"x\sqrt{3}", "x√3"),
    ] {
        let printed = print_equation_math(&parse(json).unwrap(), &EquationPrintOptions::default()).unwrap();
        assert_eq!((printed.latex.as_str(), printed.text.as_str()), (latex, text), "{json}");
    }
}
