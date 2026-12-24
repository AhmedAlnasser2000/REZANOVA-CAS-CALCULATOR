// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The table over ℂ at its ends, and wrong answers that must not be proven: a missing root, a missing family, a k too
//! many or too few, and the wrong sign under a root (EQUATION-TIDY2 part 3).

use super::complex::unfold;
use super::conditions::required;
use super::families::{at_k, to_float};
use super::{Verdict, check};
use crate::core::decide::decide_equation;
use crate::core::periodic::rectangular::complex_bounds;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{Case, EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{problem_in, read, store};

fn number(s: &mut ExpressionStore, e: ExprId) -> Option<(f64, f64)> {
    let (re, im) = complex_bounds(s, e, 128).unwrap()?;
    Some((
        f64::midpoint(to_float(&re.lo), to_float(&re.hi)),
        f64::midpoint(to_float(&im.lo), to_float(&im.hi)),
    ))
}

const NUMBERS: [&str; 10] = [
    "0",
    "1",
    "-1",
    r#"["Rational",1,2]"#,
    r#"["Rational",-1,3]"#,
    "5",
    "-5",
    r#""ImaginaryUnit""#,
    r#"["Negate","ImaginaryUnit"]"#,
    r#"["Add",1,["Multiply",2,"ImaginaryUnit"]]"#,
];

/// f(x) = c for each c: every value of every branch solves it, told by digits, and there are as many branches as f(x) = c
/// has solutions in one period.
#[test]
fn every_line_over_c() {
    for (f, count, period) in [
        ("Exp", 1, None),
        ("Sin", 2, Some(2.0)),
        ("Cos", 2, Some(2.0)),
        ("Tan", 1, Some(1.0)),
    ] {
        for c in NUMBERS {
            let mut s = store();
            let e = read(&mut s, &format!(r#"["{f}","x"]"#));
            let c_ = read(&mut s, c);
            let needs = required(&mut s, e, Domain::Complex).unwrap().unwrap();
            let e = s.sub(e, c_).unwrap();
            let branches = unfold(&mut s, e, &needs, "x").unwrap();
            let branches = branches.unwrap_or_else(|| panic!("{f}(x) = {c} is not unfolded"));
            let none = f == "Exp" && c == "0" || f == "Tan" && c.contains("Imaginary") && !c.contains("Add");
            assert_eq!(branches.len(), if none { 0 } else { count }, "{f}(x) = {c}");
            let mut at_zero = Vec::new();
            for b in &branches {
                let [p, q] = b.poly.as_slice() else {
                    panic!("{f}(x) = {c}")
                };
                let root = s.div(*p, *q).unwrap();
                let root = s.neg(root).unwrap();
                for k in -3..=3 {
                    let v = at_k(&mut s, root, k).unwrap();
                    let back = s.substitute(e, &[("x".to_string(), v)].into()).unwrap();
                    let (re, im) = number(&mut s, back).unwrap();
                    assert!(re.hypot(im) < 1e-12, "{f}(x) = {c} at k = {k}: {re} + {im}i");
                    if k == 0 {
                        at_zero.push(number(&mut s, v).unwrap());
                    }
                    if k == 1 {
                        let (a, b) = (at_zero.last().unwrap(), number(&mut s, v).unwrap());
                        let step = (b.0 - a.0, b.1 - a.1);
                        let turn = std::f64::consts::PI * period.unwrap_or(2.0);
                        let right = if period.is_some() { step.0 - turn } else { step.1 - turn };
                        assert!(right.abs() < 1e-12, "{f}(x) = {c}: a step of {step:?}");
                    }
                }
            }
            // The two solutions in a period belong together: a and π − a for sin, a and −a for cos.
            if let [a, b] = at_zero.as_slice() {
                let sum = (
                    a.0 + b.0 - if f == "Sin" { std::f64::consts::PI } else { 0.0 },
                    a.1 + b.1,
                );
                assert!(sum.0.hypot(sum.1) < 1e-12, "{f}(x) = {c}: {a:?} and {b:?}");
            }
        }
    }
}

/// Whether the values in k (with the conditions k ≠ …) are proven to be the solutions of `equation` over ℂ.
fn says(equation: &str, families: &[(&str, &[&str])], points: &[&str]) -> Verdict {
    let mut s = store();
    let problem = problem_in(&mut s, equation, Domain::Complex, &["x"]);
    // Any proof will do: only the values are looked at.
    let any = problem_in(&mut s, r#"["Equal","x",1]"#, Domain::Complex, &["x"]);
    let EquationOutcome::Solved { proof, .. } = decide_equation(&mut s, &any).unwrap() else {
        panic!("x = 1 is not solved");
    };
    let variables = vec!["x".to_string()];
    let mut sets = Vec::new();
    for (value, apart) in families {
        let constraints = apart
            .iter()
            .map(|c| Condition::unary(ConditionKind::Nonzero, read(&mut s, c)))
            .collect();
        sets.push(SolutionSet::Periodic {
            variables: variables.clone(),
            values: vec![read(&mut s, value)],
            integer_parameters: vec!["k".to_string()],
            constraints,
        });
    }
    sets.push(SolutionSet::Finite {
        variables,
        points: points
            .iter()
            .map(|v| vec![PointValue::Expression(read(&mut s, v))])
            .collect(),
    });
    let set = SolutionSet::Union(sets);
    check(&mut s, &problem, &EquationOutcome::Solved { set, proof }).unwrap()
}

/// k ≠ 0, for an answer.
const NOT_0: &str = r#""k""#;

#[test]
fn every_root_must_be_there() {
    // x² = ln 5 + 2πki
    let equation = r#"["Equal",["Exp",["Power","x",2]],5]"#;
    let inner = r#"["Add",["Ln",5],["Multiply",2,"Pi","ImaginaryUnit","k"]]"#;
    let root = &format!(r#"["Sqrt",{inner}]"#);
    let minus = &format!(r#"["Negate",{root}]"#);
    let turned = &r#"["Sqrt",["Add",["Ln",5],["Multiply",-2,"Pi","ImaginaryUnit",["Add","k",3]]]]"#.to_string();
    let half = &r#"["Sqrt",["Add",["Ln",5],["Multiply",4,"Pi","ImaginaryUnit","k"]]]"#.to_string();
    let wrong = &format!(r#"["Sqrt",["Negate",{inner}]]"#);
    assert_eq!(says(equation, &[(root, &[]), (minus, &[])], &[]), Verdict::Proven);
    assert_eq!(says(equation, &[(turned, &[]), (minus, &[])], &[]), Verdict::Proven);
    for (families, points) in [
        (vec![(root, &[] as &[&str])], vec![]),
        (vec![(root, &[]), (root, &[])], vec![]),
        (vec![(root, &[]), (minus, &[NOT_0])], vec![]),
        (vec![(root, &[]), (minus, &[]), (wrong, &[])], vec![]),
        (vec![(half, &[]), (minus, &[])], vec![]),
        (vec![(root, &[]), (minus, &[])], vec!["2"]),
        (vec![], vec![r#"["Sqrt",["Ln",5]]"#]),
        (vec![], vec![]),
    ] {
        let list: Vec<(&str, &[&str])> = families.iter().map(|(v, c)| (v.as_str(), *c)).collect();
        assert_ne!(says(equation, &list, &points), Verdict::Proven, "{list:?} {points:?}");
    }
}

#[test]
fn values_that_the_problem_does_not_have() {
    // sin(x)/x = 0 is x = πk without 0, as one family or as two.
    let equation = r#"["Equal",["Divide",["Sin","x"],"x"],0]"#;
    let all = r#"["Multiply","Pi","k"]"#;
    let (even, odd) = (r#"["Multiply",2,"Pi","k"]"#, r#"["Add","Pi",["Multiply",2,"Pi","k"]]"#);
    assert_eq!(says(equation, &[(all, &[NOT_0])], &[]), Verdict::Proven);
    assert_eq!(says(equation, &[(even, &[NOT_0]), (odd, &[])], &[]), Verdict::Proven);
    assert_ne!(says(equation, &[(all, &[])], &[]), Verdict::Proven);
    assert_ne!(
        says(equation, &[(all, &[NOT_0, r#"["Subtract","k",4]"#])], &[]),
        Verdict::Proven
    );
    assert_ne!(says(equation, &[(even, &[NOT_0])], &[]), Verdict::Proven);
    // (tan x − 1)/(x − π/4) = 0: the divisor takes k = 0 away, whatever tan needs.
    let equation = r#"["Equal",["Divide",["Subtract",["Tan","x"],1],["Subtract","x",["Divide","Pi",4]]],0]"#;
    let family = r#"["Add",["Divide","Pi",4],["Multiply","Pi","k"]]"#;
    assert_eq!(says(equation, &[(family, &[NOT_0])], &[]), Verdict::Proven);
    assert_ne!(says(equation, &[(family, &[])], &[]), Verdict::Proven);
    // sin(1/x) = 0 is 1/x = πk: k = 0 has no x, and an answer that allows it has a k without a value.
    let equation = r#"["Equal",["Sin",["Divide",1,"x"]],0]"#;
    let inverse = r#"["Divide",1,["Multiply","Pi","k"]]"#;
    assert_eq!(says(equation, &[(inverse, &[NOT_0])], &[]), Verdict::Proven);
    assert_ne!(says(equation, &[(inverse, &[])], &[]), Verdict::Proven);
    assert_ne!(says(equation, &[(inverse, &[NOT_0])], &["0"]), Verdict::Proven);
}

#[test]
fn products_and_single_values_over_c() {
    // x·(eˣ − 1) = 0: 0 is a value of the family too.
    let equation = r#"["Equal",["Multiply","x",["Subtract",["Exp","x"],1]],0]"#;
    let family = r#"["Multiply",2,"Pi","ImaginaryUnit","k"]"#;
    assert_eq!(says(equation, &[(family, &[])], &[]), Verdict::Proven);
    assert_ne!(says(equation, &[(family, &[NOT_0])], &[]), Verdict::Proven);
    // ln x = c has x = eᶜ only for −π < Im c ≤ π.
    let equation = |c: &str| format!(r#"["Equal",["Ln","x"],{c}]"#);
    let two_i = r#"["Multiply",2,"ImaginaryUnit"]"#;
    let four_i = r#"["Multiply",4,"ImaginaryUnit"]"#;
    assert_eq!(
        says(&equation(two_i), &[], &[r#"["Exp",["Multiply",2,"ImaginaryUnit"]]"#]),
        Verdict::Proven
    );
    assert_eq!(says(&equation(four_i), &[], &[]), Verdict::Proven);
    assert_ne!(
        says(&equation(four_i), &[], &[r#"["Exp",["Multiply",4,"ImaginaryUnit"]]"#]),
        Verdict::Proven
    );
    let end = |sign: &str| equation(&format!(r#"["Multiply",{sign},"Pi","ImaginaryUnit"]"#));
    assert_eq!(says(&end("1"), &[], &["-1"]), Verdict::Proven);
    assert_ne!(says(&end("1"), &[], &[]), Verdict::Proven);
    assert_eq!(says(&end("-1"), &[], &[]), Verdict::Proven);
    assert_ne!(says(&end("-1"), &[], &["-1"]), Verdict::Proven);
    // A double root: sin²x − 2 sin x + 1 = 0 and (x − 1)²·eˣ = 0.
    let equation = r#"["Equal",["Multiply",["Exp","x"],["Add",["Power","x",2],["Multiply",-2,"x"],1]],0]"#;
    assert_eq!(says(equation, &[], &["1"]), Verdict::Proven);
    assert_ne!(says(equation, &[], &["1", "-1"]), Verdict::Proven);
}

/// The branches of an equation over ℂ, or `None` where it is left open.
fn count(json: &str) -> Option<usize> {
    let mut s = store();
    let e = read(&mut s, json);
    let needs = required(&mut s, e, Domain::Complex).unwrap().unwrap();
    unfold(&mut s, e, &needs, "x").unwrap().map(|b| b.len())
}

#[test]
fn what_is_left_open_over_c() {
    // sin x = 1/3 and sin x = −1 are two values with two families each.
    let sine = r#"["Add",["Multiply",3,["Power",["Sin","x"],2]],["Multiply",2,["Sin","x"]],-1]"#;
    assert_eq!(count(sine), Some(4));
    // √(3 + 2√2) − 1 − √2 is 0, and then every x would do.
    let zero = r#"["Subtract",["Sqrt",["Add",3,["Multiply",2,["Sqrt",2]]]],["Add",1,["Sqrt",2]]]"#;
    for json in [
        r#"["Subtract",["Exp",["Exp","x"]],2]"#,
        r#"["Subtract",["Exp","x"],"a"]"#,
        r#"["Ln",["Add","x","a"]]"#,
        r#"["Multiply",0,["Subtract",["Exp","x"],1]]"#,
        // The store keeps this product, since ln x has no value at 0.
        r#"["Multiply",0,["Ln","x"]]"#,
        &format!(r#"["Multiply",{zero},["Subtract",["Exp","x"],1]]"#),
        r#"["Subtract",["Power","x",2],4]"#,
    ] {
        assert_eq!(count(json), None, "{json}");
    }
}

/// The solver's own answers to nested problems are proven.
#[test]
fn nested_problems_over_c() {
    for json in [
        r#"["Equal",["Sin",["Power","x",2]],5]"#,
        r#"["Equal",["Exp",["Divide",["Subtract","x",1],["Add","x",2]]],1]"#,
        r#"["Equal",["Exp",["Divide",["Add",["Power","x",2],1],["Subtract","x",2]]],"ImaginaryUnit"]"#,
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, Domain::Complex, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        assert_eq!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven, "{json}");
    }
}

/// sin(π(x² + x + 1)/x²) = 0 is (1 − k)x² + x + 1 = 0: at k = 1 one root is left, x = −1.
#[test]
fn the_degree_can_fall_at_one_k() {
    let u = r#"["Divide",["Multiply","Pi",["Add",["Power","x",2],"x",1]],["Power","x",2]]"#;
    let equation = &format!(r#"["Equal",["Sin",{u}],0]"#);
    let root = |sign: i64| {
        let part = r#"["Sqrt",["Subtract",1,["Multiply",4,["Subtract",1,"k"]]]]"#;
        format!(r#"["Divide",["Add",-1,["Multiply",{sign},{part}]],["Multiply",2,["Subtract",1,"k"]]]"#)
    };
    let (one, other) = (&root(1), &root(-1));
    let not_1: &[&str] = &[r#"["Subtract","k",1]"#];
    let families: &[(&str, &[&str])] = &[(one, not_1), (other, not_1)];
    assert_eq!(says(equation, families, &["-1"]), Verdict::Proven);
    assert_ne!(says(equation, families, &[]), Verdict::Proven);
}

#[test]
fn what_a_divisor_takes_away() {
    // sin(πx²)/(x − 1) = 0: of ±√k only x = 1 has no value. This is left open, and never proven with x = 1.
    let equation = r#"["Equal",["Divide",["Sin",["Multiply","Pi",["Power","x",2]]],["Subtract","x",1]],0]"#;
    let (root, minus) = (r#"["Sqrt","k"]"#, r#"["Negate",["Sqrt","k"]]"#);
    assert_ne!(says(equation, &[(root, &[]), (minus, &[])], &[]), Verdict::Proven);
    // x·ln x = 0 has no value at x = 0.
    let equation = r#"["Equal",["Multiply","x",["Ln","x"]],0]"#;
    assert_eq!(says(equation, &[], &["1"]), Verdict::Proven);
    assert_ne!(says(equation, &[], &["0", "1"]), Verdict::Proven);
    // πk²/k is πk, but not at k = 0, where sin x = 0 has a solution.
    let hole = r#"["Divide",["Multiply","Pi",["Power","k",2]],"k"]"#;
    assert_ne!(says(r#"["Equal",["Sin","x"],0]"#, &[(hole, &[])], &[]), Verdict::Proven);
}

/// Only an equation with one list of values, without conditions, is compared over ℂ.
#[test]
fn conditions_and_other_relations_are_left_open_over_c() {
    let mut s = store();
    let answer = |s: &mut ExpressionStore| SolutionSet::Periodic {
        variables: vec!["x".to_string()],
        values: vec![read(s, r#"["Multiply",2,"Pi","ImaginaryUnit","k"]"#)],
        integer_parameters: vec!["k".to_string()],
        constraints: Vec::new(),
    };
    let problem = problem_in(&mut s, r#"["Equal",["Exp","x"],1]"#, Domain::Complex, &["x"]);
    let EquationOutcome::Solved { proof, .. } = decide_equation(&mut s, &problem).unwrap() else {
        panic!("not solved");
    };
    let set = answer(&mut s);
    let conditions = vec![Condition::unary(ConditionKind::Nonzero, read(&mut s, r#""b""#))];
    let cases = SolutionSet::CaseTree(vec![Case {
        conditions,
        set: set.clone(),
    }]);
    let mut verdict = |json: &str, set: &SolutionSet| {
        let problem = problem_in(&mut s, json, Domain::Complex, &["x"]);
        let (set, proof) = (set.clone(), proof.clone());
        check(&mut s, &problem, &EquationOutcome::Solved { set, proof }).unwrap()
    };
    assert_eq!(verdict(r#"["Equal",["Exp","x"],1]"#, &set), Verdict::Proven);
    assert_ne!(verdict(r#"["Equal",["Exp","x"],1]"#, &cases), Verdict::Proven);
    assert_ne!(verdict(r#"["NotEqual",["Exp","x"],1]"#, &set), Verdict::Proven);
    // A value that does not solve the equation refutes the answer; for another relation nothing is said.
    assert!(matches!(verdict(r#"["Equal",["Exp","x"],2]"#, &set), Verdict::Wrong(_)));
    assert!(matches!(
        verdict(r#"["NotEqual",["Exp","x"],2]"#, &set),
        Verdict::Open(_)
    ));
}
