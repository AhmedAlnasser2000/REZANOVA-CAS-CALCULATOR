// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The printer against TypeScript's answers (`equation_cases.json`, written by `tools/equation-port/printer-cases.ts`
//! from the frozen referee): sums, products, fractions, powers, roots, functions, names, factor order, relation
//! layout (zero to the right, all-negative flips, a constant split off, isolation), signs, chains and failures.
//! One expected text is not TypeScript's: −(c + a)/2 is −(a + c)/2 since EQUATION-TIDY2 gave sums one order.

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
        ..EquationPrintOptions::default()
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

const ROOT: &str = r#"["Power",["Add",["Power","b",2],["Multiply",-4,"a","c"]],["Rational",1,2]]"#;

fn text(terms: &[&str], value: bool) -> String {
    let options = EquationPrintOptions {
        whole: HashSet::from(["k".to_string()]),
        value,
        ..EquationPrintOptions::default()
    };
    let sum = format!(r#"["Add",{}]"#, terms.join(","));
    print_equation_math(&parse(&sum).unwrap(), &options).unwrap().text
}

/// The terms of a sum have one order (EQUATION-TIDY2), whatever the order in which they come.
#[test]
fn a_sum_has_one_order() {
    let k = r#"["Multiply",2,"Pi","k"]"#;
    let sixth = r#"["Multiply",["Rational",1,6],"Pi"]"#;
    let ln = |n: i64| format!(r#"["Ln",{n}]"#);
    let sqrt = |n: i64| format!(r#"["Power",{n},["Rational",1,2]]"#);
    let i = |x: &str| format!(r#"["Multiply",{x},"ImaginaryUnit"]"#);
    let negative = |x: &str| format!(r#"["Multiply",-1,{x}]"#);
    for (terms, want) in [
        // Letters: the highest power first, then by the alphabet; a number after them.
        (vec![r#""b""#, r#""a""#, r#""c""#], "a + b + c"),
        (vec!["2", r#""c""#], "c + 2"),
        (vec!["27", r#"["Power","p",3]"#], "p^3 + 27"),
        (
            vec![
                r#"["Power","b",2]"#,
                r#"["Multiply",4,"c"]"#,
                r#"["Multiply",-2,"a","b"]"#,
                r#"["Power","a",2]"#,
            ],
            "a^2 - 2ab + b^2 + 4c",
        ),
        (vec![r#"["Multiply",-4,"a","c"]"#, r#"["Power","b",2]"#], "b^2 - 4ac"),
        (vec![r#""r_10""#, r#""r_2""#], "r₂ + r₁₀"),
        (
            vec![r#"["Power","b",2]"#, r#"["Multiply","d",["Add",1,["Power","a",2]]]"#],
            "d(a^2 + 1) + b^2",
        ),
        // A letter in a divisor stands after the number, a quotient of the degree 0 before it.
        (vec!["1", r#"["Power","a",-1]"#], "1 + 1/a"),
        (vec![r#"["Divide",1,"a"]"#, "1"], "1 + 1/a"),
        (vec!["1", r#"["Multiply","a",["Power","b",-1]]"#], "a/b + 1"),
        (
            vec![r#"["Power",["Add","a",["Multiply",-1,"b"]],-1]"#, "1"],
            "1 + 1/(a - b)",
        ),
        // Functions of letters, then the number, then functions of numbers.
        (vec!["1", r#"["Exp","x"]"#, r#""x""#], "x + e^x + 1"),
        (vec!["1", r#"["Power","ExponentialE","x"]"#], "e^x + 1"),
        (vec!["1", r#"["Power",2,"x"]"#], "2^x + 1"),
        (vec![&ln(5), "2"], "2 + ln(5)"),
        (vec![&ln(17), &ln(5)], "ln(5) + ln(17)"),
        (vec![r#"["Multiply",4,["Ln",10]]"#, &ln(2)], "ln(2) + 4ln(10)"),
        (vec![r#"["Multiply","a",["Ln",2]]"#, "1", r#""b""#], "aln(2) + b + 1"),
        // π and e after a number, roots after both.
        (vec![sixth, "1"], "1 + π/6"),
        (vec![&sqrt(2), "3"], "3 + √2"),
        (vec![&sqrt(10), &sqrt(2)], "√2 + √10"),
        (vec![r#"["Power",4,["Rational",1,3]]"#, &sqrt(2)], "√2 + ∛4"),
        (vec![ROOT, r#""a""#], "a + √(b^2 - 4ac)"),
        (vec![&ln(2), &sqrt(3)], "ln(2) + √3"),
        // A root that holds i is the last.
        (
            vec![
                r#"["Power",["Add","ImaginaryUnit",3],["Rational",1,2]]"#,
                &i(k),
                r#"["Exp",["Add",1,"ImaginaryUnit"]]"#,
            ],
            "e^(1 + i) + 2πki + √(3 + i)",
        ),
        // Whole numbers of a family, then i.
        (vec![k, sixth, "2"], "2 + π/6 + 2πk"),
        (vec![k, r#"["Arctan",3]"#], "arctan(3) + 2πk"),
        (vec![&i(k), &ln(5)], "ln(5) + 2πki"),
        (vec![&i(k), &i(r#""Pi""#), &ln(3)], "ln(3) + πi + 2πki"),
        (vec![&i(r#""k""#), &i(r#""Pi""#)], "πi + ki"),
        (vec![&i("2"), "1"], "1 + 2i"),
        // A minus is not first where a positive term can be.
        (vec!["-1", r#""ExponentialE""#], "e - 1"),
        (vec!["-1", &ln(2)], "ln(2) - 1"),
        (vec![&negative(r#""a""#), "1"], "1 - a"),
        (vec![&negative(r#""a""#), "-1"], "-a - 1"),
        (
            vec!["-1", r#"["Exp",["Add",2,["Multiply",2,"Pi","k"]]]"#],
            "e^(2 + 2πk) - 1",
        ),
        (
            vec!["-1", r#"["Power",["Add",2,["Multiply",2,"Pi","k"]],2]"#],
            "(2 + 2πk)^2 - 1",
        ),
    ] {
        let mut turned: Vec<&str> = terms.clone();
        for _ in 0..terms.len() {
            assert_eq!(text(&turned, true), want, "{turned:?}");
            assert_eq!(text(&turned, false), want, "{turned:?}");
            turned.rotate_left(1);
        }
        turned.reverse();
        assert_eq!(text(&turned, true), want, "{turned:?}");
    }
}

/// In a value, a root, a whole number of a family and i keep their place, so that x = −b + √D reads like x = −b − √D.
#[test]
fn a_pair_reads_alike() {
    let options = |value| EquationPrintOptions {
        whole: HashSet::from(["k".to_string()]),
        value,
        ..EquationPrintOptions::default()
    };
    let half = |inner: String| format!(r#"["Multiply",["Rational",1,2],["Power","a",-1],{inner}]"#);
    let i_root = r#"["Multiply",["Power",3,["Rational",1,2]],"ImaginaryUnit"]"#;
    for (json, value, inside) in [
        (
            half(format!(r#"["Add",{ROOT},["Multiply",-1,"b"]]"#)),
            "(-b + √(b^2 - 4ac))/(2a)",
            "(√(b^2 - 4ac) - b)/(2a)",
        ),
        (
            half(format!(r#"["Add",["Multiply",-1,{ROOT}],["Multiply",-1,"b"]]"#)),
            "(-b - √(b^2 - 4ac))/(2a)",
            "(-b - √(b^2 - 4ac))/(2a)",
        ),
        (
            format!(r#"["Multiply",["Rational",1,2],["Add",{i_root},-1]]"#),
            "(-1 + i√3)/2",
            "(i√3 - 1)/2",
        ),
        (
            r#"["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",-1,2],"Pi"]]"#.to_string(),
            "-π/2 + 2πk",
            "2πk - π/2",
        ),
        // A minus before the whole numerator goes into it.
        (
            r#"["Multiply",["Rational",-1,2],["Add",1,["Power",5,["Rational",1,2]]]]"#.to_string(),
            "(-1 - √5)/2",
            "-(1 + √5)/2",
        ),
        (
            r#"["Multiply",["Rational",-1,2],["Add","b","c"]]"#.to_string(),
            "-(b + c)/2",
            "-(b + c)/2",
        ),
        // ±√ and ±∜ come in pairs, a cube root does not.
        (
            r#"["Add",["Multiply",-1,"a"],["Power","b",["Rational",1,4]]]"#.to_string(),
            "-a + ∜b",
            "∜b - a",
        ),
        (
            r#"["Add",["Multiply",-1,"a"],["Power","b",["Rational",1,3]]]"#.to_string(),
            "∛b - a",
            "∛b - a",
        ),
        // Only the outermost sum: a root, a divisor and a factor keep a positive term first.
        (
            r#"["Power",["Add",-1,["Power",2,["Rational",1,2]]],-1]"#.to_string(),
            "1/(√2 - 1)",
            "1/(√2 - 1)",
        ),
        (
            r#"["Power",["Add",-1,["Power",2,["Rational",1,2]]],["Rational",1,2]]"#.to_string(),
            "√(√2 - 1)",
            "√(√2 - 1)",
        ),
        (
            r#"["Multiply","a",["Add",-1,["Power",2,["Rational",1,2]]]]"#.to_string(),
            "a(√2 - 1)",
            "a(√2 - 1)",
        ),
    ] {
        let printed = |v| print_equation_math(&parse(&json).unwrap(), &options(v)).unwrap().text;
        assert_eq!(
            (printed(true).as_str(), printed(false).as_str()),
            (value, inside),
            "{json}"
        );
    }
}

/// The factors of a product that are no letters have one order too: roots of numbers, sums, then the others.
#[test]
fn factors_have_one_order() {
    let sum = |a: &str, b: &str| format!(r#"["Add","{a}",["Multiply",-1,"{b}"],2]"#);
    let factors = [
        sum("d", "c"),
        r#"["Ln",3]"#.to_string(),
        sum("c", "d"),
        r#"["Power",2,["Rational",1,2]]"#.to_string(),
        r#""m""#.to_string(),
    ];
    let mut list: Vec<&str> = factors.iter().map(String::as_str).collect();
    for _ in 0..list.len() {
        let json = format!(r#"["Multiply",{}]"#, list.join(","));
        let printed = print_equation_math(&parse(&json).unwrap(), &EquationPrintOptions::default()).unwrap();
        assert_eq!(printed.text, "m√2(c - d + 2)(d - c + 2)ln(3)", "{json}");
        list.rotate_left(1);
    }
}

/// A polynomial that defines a root starts with its highest power; without a power, a positive term is first.
#[test]
fn definitions_have_one_order() {
    let options = EquationPrintOptions {
        descending_in: Some("x".to_string()),
        ..EquationPrintOptions::default()
    };
    for (json, want) in [
        (
            r#"["Add",1,["Multiply",-1,"a"],["Power","x",4],"x",["Power","b",2]]"#,
            "x^4 + x + b^2 - a + 1",
        ),
        (
            r#"["Add",3,["Multiply",-1,["Power",["Add",1,"x"],["Rational",1,2]]],["Multiply",-1,["Ln","x"]]]"#,
            "3 - ln(x) - √(x + 1)",
        ),
        (r#"["Add",["Exp","x"],["Multiply",-1,"x"]]"#, "-x + e^x"),
        // It is set equal to 0, so a minus in front of every term says nothing.
        (
            r#"["Add",["Multiply",-1,["Ln","x"]],["Multiply",-2,["Exp","x"]]]"#,
            "2e^x + ln(x)",
        ),
        (r#"["Multiply",-3,"x"]"#, "3x"),
    ] {
        assert_eq!(print_equation_math(&parse(json).unwrap(), &options).unwrap().text, want);
    }
}

/// Each factor of a divisor stands on its own (W3a task 4): X/(2πL), not X/(2(πL)).
#[test]
fn a_divisor_has_no_needless_brackets() {
    for json in [
        r#"["Multiply",["Rational",1,2],"X",["Power",["Multiply","Pi","L"],-1]]"#,
        r#"["Multiply",["Rational",1,2],["Divide","X",["Multiply","Pi","L"]]]"#,
    ] {
        let p = print_equation_math(&parse(json).expect("json"), &EquationPrintOptions::default()).expect("printed");
        assert_eq!(
            (p.latex.as_str(), p.text.as_str()),
            (r"\frac{X}{2\pi L}", "X/(2πL)"),
            "{json}"
        );
    }
}
