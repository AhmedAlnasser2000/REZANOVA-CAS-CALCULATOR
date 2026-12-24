// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What equations unfold to, at sample values of their letters: every value whose conditions hold solves the equation,
//! told by digits, and no solution is missing among the values tried. Then what the unfolding must leave open.

use std::collections::BTreeMap;

use super::conditions::{Whole, required};
use super::differs::At;
use super::families::{Compare, Family, Part, Read, at_k, digits, parts_of, shown};
use super::real::{Branch, unfold};
use super::shape::ratio;
use super::{Verdict, check};
use crate::core::decide::decide_equation;
use crate::core::parameters::signs::expression_of;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, RootValue, SolutionSet};
use crate::core::test_support::{problem_in, read, store};
use ConditionKind::{Equal, Nonnegative, Nonzero, NotEqual, Positive};

type Values = BTreeMap<String, ExprId>;

fn value_at(s: &mut ExpressionStore, e: ExprId, at: &Values) -> Option<f64> {
    let e = s.substitute(e, at).ok()?;
    digits(s, e).unwrap()
}

fn hold(s: &mut ExpressionStore, conditions: &[Condition], at: &Values) -> bool {
    conditions.iter().all(|c| {
        let e = expression_of(s, c).unwrap();
        value_at(s, e, at).is_some_and(|v| match c.kind {
            Equal => v.abs() < 1e-12,
            Nonzero | NotEqual => v.abs() > 1e-12,
            Positive => v > 1e-12,
            Nonnegative => v > -1e-12,
            ConditionKind::InDomain => true,
        })
    })
}

fn parts(s: &mut ExpressionStore, json: &str) -> (ExprId, Vec<Part>) {
    let e = read(s, json);
    let needs = required(s, e, Domain::Real).unwrap().unwrap();
    let branches = unfold(s, e, needs, "x").unwrap();
    let mut out = Vec::new();
    for b in branches.unwrap_or_else(|| panic!("{json} is not unfolded")) {
        let Read::Parts(more) = parts_of(s, b).unwrap() else {
            panic!("{json}: the whole numbers are left open");
        };
        out.extend(more);
    }
    (e, out)
}

/// The values of a and b.
const LETTERS: [(i64, i64); 6] = [(-2, 1), (-1, 1), (0, 1), (1, 2), (1, 1), (3, 1)];
/// Values of x that are tried beside those found.
const TRIED: [(i64, i64); 8] = [(-2, 1), (-1, 1), (0, 1), (1, 3), (1, 1), (2, 1), (3, 1), (5, 1)];

#[test]
fn unfolded_values_are_the_solutions() {
    let mut compared = 0;
    for json in [
        // A condition of another part stays where a power is taken back.
        r#"["Multiply",["Subtract",["Sqrt","x"],"b"],["Ln","x"]]"#,
        r#"["Multiply","a",["Ln","x"]]"#,
        r#"["Multiply",0,["Ln","x"]]"#,
        r#"["Multiply",0,["Sin","x"],["Ln",["Subtract","x","a"]]]"#,
        r#"["Subtract",["Power","x",-2],"b"]"#,
        r#"["Subtract",["Power",["Subtract","x",1],["Rational",-1,3]],"b"]"#,
        r#"["Subtract",["Power","x",["Rational",-1,2]],"b"]"#,
        r#"["Subtract",["Power","x",["Rational",2,3]],"b"]"#,
        r#"["Subtract",["Power","x",["Rational",3,2]],"b"]"#,
        r#"["Add",["Power","x",2],["Multiply","a","x"],"b"]"#,
        r#"["Add",["Multiply","a",["Power","x",2]],"b"]"#,
        r#"["Divide",["Subtract","x","a"],["Subtract","x","b"]]"#,
        r#"["Subtract",["Tan","x"],"b"]"#,
        r#"["Subtract",["Tan",["Multiply","a","x"]],"b"]"#,
        r#"["Add",["Multiply","a",["Sin","x"]],"b"]"#,
        r#"["Subtract",["Cos","x"],"b"]"#,
        r#"["Subtract",["Abs",["Subtract","x","a"]],"b"]"#,
        r#"["Subtract",["Exp","x"],"b"]"#,
        r#"["Subtract",["Ln",["Subtract","x","a"]],"b"]"#,
        r#"["Subtract",["Arcsin","x"],"b"]"#,
        r#"["Subtract",["Arccos","x"],"b"]"#,
        r#"["Subtract",["Arctan","x"],"b"]"#,
        // A value at which another part has none.
        r#"["Multiply",["Cos","x"],["Tan","x"]]"#,
        r#"["Multiply",["Arcsin","x"],["Subtract","x","a"]]"#,
        r#"["Multiply",["Arccos","x"],["Subtract","x","a"]]"#,
        // Which k, told by turns: 2πk/2, half a turn of cos, and its sign.
        r#"["Divide",["Sin",["Multiply",2,"x"]],["Cos","x"]]"#,
        r#"["Multiply",["Sqrt",["Cos","x"]],["Sin","x"]]"#,
        r#"["Multiply",["Sqrt",["Cos","x"]],["Tan","x"]]"#,
        r#"["Divide",["Tan",["Multiply",2,"x"]],["Cos","x"]]"#,
        r#"["Multiply",["Ln",["Cos","x"]],["Sin",["Divide","x",2]]]"#,
    ] {
        let mut s = store();
        let (e, parts) = parts(&mut s, json);
        let names: Vec<String> = s.free_symbols(&[e]).unwrap().into_iter().filter(|n| n != "x").collect();
        for (a, b) in LETTERS.iter().flat_map(|a| LETTERS.iter().map(move |b| (*a, *b))) {
            if !names.contains(&"a".to_string()) && a != LETTERS[0]
                || !names.contains(&"b".to_string()) && b != LETTERS[0]
            {
                continue;
            }
            let mut at = Values::new();
            for (name, v) in [("a", a), ("b", b)] {
                at.insert(name.to_string(), s.fraction(v.0, v.1).unwrap());
            }
            let mut tried: Vec<ExprId> = TRIED.iter().map(|v| s.fraction(v.0, v.1).unwrap()).collect();
            let (mut found, mut all) = (Vec::new(), Vec::new());
            for p in &parts {
                let Some(v) = p.family.value() else {
                    all.push(&p.letters);
                    continue;
                };
                let here = hold(&mut s, &p.letters, &at);
                let v = s.substitute(v, &at).ok();
                let ks = if p.family.whole.is_some() { -4..=4 } else { 0..=0 };
                for k in ks {
                    let Some(x) = v.and_then(|v| at_k(&mut s, v, k).ok()) else {
                        continue;
                    };
                    let Some(d) = digits(&mut s, x).unwrap() else { continue };
                    if here && p.family.whole.as_ref().is_none_or(|w| w.has(k)) {
                        found.push(d);
                    }
                    if k.abs() <= 1 {
                        let pi = s.pi().unwrap();
                        tried.extend([x, s.neg(x).unwrap(), s.add2(x, pi).unwrap()]);
                    }
                }
            }
            for x in tried {
                at.insert("x".to_string(), x);
                let Some(d) = digits(&mut s, x).unwrap() else { continue };
                let solves = value_at(&mut s, e, &at).is_some_and(|v| v.abs() < 1e-12);
                let given = found.iter().any(|f| (f - d).abs() < 1e-9) || all.iter().any(|c| hold(&mut s, c, &at));
                assert_eq!(given, solves, "{json} at a = {a:?}, b = {b:?}, x = {d}: {found:?}");
                compared += 1;
            }
        }
    }
    println!("{compared} values compared");
    assert!(compared > 3_000);
}

/// Polynomials beyond the largest degree are left alone.
#[test]
fn large_degrees_are_left_open() {
    let mut s = store();
    for (json, known) in [
        (r#"["Power",["Add","x",1],24]"#, true),
        (r#"["Power",["Add","x",1],25]"#, false),
        (
            r#"["Multiply",["Power",["Add","x",1],12],["Power",["Add","x",2],12]]"#,
            true,
        ),
        (
            r#"["Multiply",["Power",["Add","x",1],13],["Power",["Add","x",2],12]]"#,
            false,
        ),
    ] {
        let e = read(&mut s, json);
        assert_eq!(ratio(&mut s, e, "x").unwrap().is_some(), known, "{json}");
    }
}

/// A condition or a value that the unfolding does not read leaves the problem open; it is never passed over.
#[test]
fn what_is_not_read_is_left_open() {
    let mut s = store();
    let i = read(&mut s, r#"["Multiply","ImaginaryUnit","x"]"#);
    assert!(
        required(&mut s, i, Domain::Real).unwrap().is_none(),
        "i over the real numbers"
    );
    let mut open = |value: &str, conditions: &[(ConditionKind, &str)], whole: &[&str]| {
        let value = Some(read(&mut s, value));
        let conditions = conditions
            .iter()
            .map(|(k, c)| Condition::unary(*k, read(&mut s, c)))
            .collect();
        let whole = whole.iter().map(|k| k.to_string()).collect();
        let b = Branch {
            value,
            conditions,
            whole,
        };
        matches!(parts_of(&mut s, b).unwrap(), Read::Unknown)
    };
    let sum = r#"["Add",["Power","k",3],["Multiply",-3,"k"],1]"#;
    assert!(!open(r#"["Multiply","Pi","k"]"#, &[], &["k"]));
    assert!(open(r#"["Multiply","Pi","k"]"#, &[(Positive, sum)], &["k"]));
    assert!(!open(
        r#"["Multiply","Pi","k"]"#,
        &[(Positive, r#"["Exp",["Multiply","a","k"]]"#)],
        &["k"]
    ));
    assert!(open(
        r#"["Multiply","Pi","k"]"#,
        &[(Positive, r#"["Multiply","a","k"]"#)],
        &["k"]
    ));
    assert!(open(r#"["Add",["Multiply","Pi","k"],"m"]"#, &[], &["k", "m"]));
    // The same in an answer.
    let value = read(&mut s, r#"["Multiply","Pi","k"]"#);
    let c = Condition::unary(Positive, read(&mut s, sum));
    let set = |constraints| SolutionSet::Periodic {
        variables: vec!["x".to_string()],
        values: vec![value],
        integer_parameters: vec!["k".to_string()],
        constraints,
    };
    assert!(matches!(shown(&mut s, &set(Vec::new())).unwrap(), Read::Parts(_)));
    assert!(matches!(shown(&mut s, &set(vec![c])).unwrap(), Read::Unknown));
}

/// The form shown beside an exact root must be that root.
#[test]
fn a_form_is_compared_with_its_root() {
    let mut s = store();
    let json = r#"["Equal",["Add",["Power","x",4],["Multiply",-10,["Power","x",2]],1],0]"#;
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let EquationOutcome::Solved { mut set, .. } = decide_equation(&mut s, &problem).unwrap() else {
        panic!("not solved");
    };
    let root = r#"["Negate",["Add",["Sqrt",2],["Sqrt",3]]]"#;
    for (given, right) in [(root, true), (r#"["Sqrt",3]"#, false)] {
        let given = read(&mut s, given);
        let SolutionSet::Finite { points, .. } = &mut set else {
            panic!("not a list");
        };
        let PointValue::Algebraic { form, .. } = &mut points[0][0] else {
            panic!("not an exact root");
        };
        *form = Some(given);
        assert_eq!(matches!(shown(&mut s, &set).unwrap(), Read::Parts(_)), right);
    }
}

/// "The root of 34x³ − 25 − z²" is ∛((25 + z²)/34): the same polynomial up to a number, the first root, and a root.
#[test]
fn a_root_named_by_its_polynomial() {
    let cube = r#"["Subtract",["Multiply",34,["Power","x",3]],["Add",25,["Power","z",2]]]"#;
    let mut s = store();
    let problem = problem_in(&mut s, &format!(r#"["Equal",{cube},0]"#), Domain::Real, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    assert_eq!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven);
    let mut with = |poly: &str, index: usize| {
        let mut changed = outcome.clone();
        let EquationOutcome::Solved { set, .. } = &mut changed else {
            panic!("not solved");
        };
        let SolutionSet::Finite { points, .. } = set else {
            panic!("not a list: {set:?}");
        };
        points[0][0] = PointValue::Root(Box::new(RootValue {
            poly: read(&mut s, &poly.replace("\"x\"", "\"t\"")),
            variable: "t".to_string(),
            index,
            lo: None,
            hi: None,
        }));
        check(&mut s, &problem, &changed).unwrap()
    };
    assert_eq!(with(cube, 1), Verdict::Proven);
    assert_eq!(with(&format!(r#"["Multiply",-2,{cube}]"#), 1), Verdict::Proven);
    // For c = 0 the polynomial has no roots of its own.
    assert_ne!(with(&format!(r#"["Multiply","c",{cube}]"#), 1), Verdict::Proven);
    assert_ne!(with(cube, 2), Verdict::Proven);
    assert_ne!(with(&cube.replace("25", "26"), 1), Verdict::Proven);
    assert_ne!(with(&cube.replace("\"z\",2", "\"z\",4"), 1), Verdict::Proven);
}

/// A problem with a condition or a bound of its own is not unfolded: x² = 4 beside x > 0 is x = 2.
#[test]
fn conditions_of_the_problem_are_not_passed_over() {
    let mut s = store();
    let json = r#"["Equal",["Exp",["Power","x",2]],5]"#;
    let mut problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    assert_eq!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven);
    let x = read(&mut s, r#""x""#);
    problem.conditions.push(Condition::unary(Positive, x));
    assert_ne!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven);
}

/// A wrong answer is refuted only at exact values, and those are kept: a value too many, one where the problem has none,
/// one missing beside infinitely many others, and one missing in a case with letters.
#[test]
fn a_wrong_answer_is_refuted_at_exact_values() {
    let periodic = |s: &mut ExpressionStore, v: &str, not: Option<&str>| SolutionSet::Periodic {
        variables: vec!["x".to_string()],
        values: vec![read(s, v)],
        integer_parameters: vec!["k".to_string()],
        constraints: not.map(|c| Condition::unary(Nonzero, read(s, c))).into_iter().collect(),
    };
    let list = |s: &mut ExpressionStore, values: &[&str]| SolutionSet::Finite {
        variables: vec!["x".to_string()],
        points: values
            .iter()
            .map(|v| vec![PointValue::Expression(read(s, v))])
            .collect(),
    };
    let sine = r#"["Equal",["Sin","x"],0]"#;
    let square = r#"["Equal",["Cos",["Power","x",2]],1]"#;
    let root = r#"["Sqrt",["Multiply",2,"Pi","k"]]"#;
    let turn = r#"["Multiply","Pi","k"]"#;
    let twice = r#"["Multiply",2,"Pi","k"]"#;
    let abs = r#"["Equal",["Abs","x"],["Add",1,["Power","b",2]]]"#;
    let upper = r#"["Add",1,["Power","b",2]]"#;
    type Make<'a> = &'a dyn Fn(&mut ExpressionStore) -> SolutionSet;
    let cases: [(&str, Make<'_>, Option<&str>); 10] = [
        // Not the answer to eˣ > 1, but x = 1 does hold there: only equations are refuted.
        (r#"["Greater",["Exp","x"],1]"#, &|s| list(s, &["1"]), None),
        (sine, &|s| periodic(s, turn, None), None),
        (sine, &|s| periodic(s, twice, None), Some("x ≈ 3.141593")),
        (
            sine,
            &|s| periodic(s, turn, Some(r#"["Subtract","k",1]"#)),
            Some("x ≈ 3.141593"),
        ),
        (sine, &|s| list(s, &["0", "1"]), Some("x = 1")),
        (square, &|s| periodic(s, root, None), Some("x ≈ -2.506628")),
        (
            r#"["Equal",["Multiply","x",["Ln","x"]],0]"#,
            &|s| list(s, &["0", "1"]),
            Some("x = 0"),
        ),
        (
            r#"["Equal",["Multiply","x",["Ln","x"]],0]"#,
            &|s| list(s, &[]),
            Some("x = 1"),
        ),
        (abs, &|s| list(s, &[upper]), Some("b = 3/7, x = -58/49")),
        // sin 1 and sin(1 + 10⁻¹⁰⁰) are the same within the bounds, and nothing is said.
        (
            r#"["Equal",["Exp","x"],["Sin",1]]"#,
            &|s| list(s, &[r#"["Ln",["Sin",["Add",1,["Power",10,-100]]]]"#]),
            None,
        ),
    ];
    for (i, (json, make, at)) in cases.into_iter().enumerate() {
        let mut s = store();
        let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
        let EquationOutcome::Solved { proof, .. } = decide_equation(&mut s, &problem).unwrap() else {
            panic!("{json} is not solved");
        };
        let set = make(&mut s);
        let verdict = check(&mut s, &problem, &EquationOutcome::Solved { set, proof }).unwrap();
        assert_eq!(
            matches!(verdict, Verdict::Wrong(_)),
            at.is_some(),
            "{i}: {json}: {verdict:?}"
        );
        if at.is_some() {
            assert_eq!(s.ctx.refutation(), at, "{i}: {json}");
        }
    }
}

/// A solution is missing from an interval only where the bounds show it outside.
#[test]
fn a_solution_outside_an_interval_is_missing() {
    let mut s = store();
    let e = read(&mut s, r#"["Subtract","x",1]"#);
    let at = At {
        e,
        x: "x",
        letters: &Values::new(),
        domain: Domain::Real,
    };
    let one = Family::values(s.integer(1).unwrap(), None);
    for (lo, hi, whole, missing) in [
        (Some(2), Some(3), None, true),
        (Some(-3), Some(0), None, true),
        (None, Some(0), None, true),
        (Some(2), None, None, true),
        (Some(0), Some(3), None, false),
        (None, Some(3), None, false),
        (Some(0), None, None, false),
        // Its copies are not looked at.
        (Some(2), Some(3), Some(Whole::default()), false),
    ] {
        let mut end = |n: Option<i64>| n.map(|n| s.integer(n).unwrap());
        let family = Family {
            lo: end(lo),
            hi: end(hi),
            closed: (lo.is_some(), hi.is_some()),
            whole,
        };
        let found = at.missing(&mut s, std::slice::from_ref(&one), &[family]).unwrap();
        assert_eq!(found.is_some(), missing, "{lo:?} {hi:?}");
    }
}

/// Two intervals are the same only where both ends are: digits that agree are no proof.
#[test]
fn ends_with_the_same_digits_are_told_apart() {
    let mut s = store();
    let small = s.fraction(1, 2_000_000_000).unwrap();
    let (zero, one) = (s.integer(0).unwrap(), s.integer(1).unwrap());
    let (more, above) = (s.add2(one, small).unwrap(), s.add2(zero, small).unwrap());
    let compare = Compare {
        known: &[],
        domain: Domain::Real,
        at: &Values::new(),
    };
    let family = |lo, hi| Family {
        lo: Some(lo),
        hi: Some(hi),
        closed: (false, false),
        whole: None,
    };
    let first = family(zero, one);
    for (other, same) in [
        (family(zero, one), true),
        (family(zero, more), false),
        (family(above, one), false),
    ] {
        assert_eq!(
            compare.same(&mut s, std::slice::from_ref(&first), &[other]).unwrap(),
            same
        );
    }
}
