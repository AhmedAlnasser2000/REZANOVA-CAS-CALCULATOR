// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The unfolding, line by line at its ends, and the traps: a value where the problem has none, a value lost at the end
//! of a range, and one family out of two (EQUATION-TIDY2 part 3; the outside review's wrong answers are among them).

use super::conditions::Whole;
use super::families::{at_k, digits};
use super::intervals::unfold;
use super::{Verdict, check};
use crate::core::decide::decide_equation;
use crate::core::periodic::families::full_line;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op};
use crate::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, Interval, PointValue, SolutionSet, value_expression,
};
use crate::core::test_support::{mj, problem_in, read, store};
use ConditionKind::{Equal, Nonnegative, Nonzero, Positive};

/// Whether the solver's own answer to the equation `lhs` = `rhs` in x is proven.
fn solved(lhs: &str, rhs: &str) -> Verdict {
    let mut s = store();
    let problem = problem_in(&mut s, &format!(r#"["Equal",{lhs},{rhs}]"#), Domain::Real, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    check(&mut s, &problem, &outcome).unwrap()
}

/// The answers to these equations in x are proven.
fn all_proven(list: &[(&str, &str)]) {
    let open: Vec<String> = list
        .iter()
        .filter_map(|(l, r)| match solved(l, r) {
            Verdict::Proven => None,
            Verdict::Open(why) | Verdict::Wrong(why) => Some(format!("{l} = {r}: {why}")),
        })
        .collect();
    assert!(open.is_empty(), "{}", open.join("\n"));
}

#[test]
fn every_line_at_its_ends() {
    let x = r#""x""#;
    let of = |f: &str| format!(r#"["{f}","x"]"#);
    let half_pi = r#"["Divide","Pi",2]"#;
    let minus_half_pi = r#"["Divide","Pi",-2]"#;
    let mut list: Vec<(String, String)> = Vec::new();
    for (f, values) in [
        ("Exp", vec!["5", "1", "0", "-1"]),
        ("Ln", vec!["-2", "0", "3"]),
        ("Sqrt", vec!["3", "0", "-3"]),
        ("Abs", vec!["2", "0", "-1"]),
        (
            "Sin",
            vec!["1", "-1", "0", r#"["Rational",1,2]"#, r#"["Rational",1,3]"#, "2", "-2"],
        ),
        (
            "Cos",
            vec!["1", "-1", "0", r#"["Rational",1,2]"#, r#"["Rational",1,3]"#, "2", "-2"],
        ),
        ("Tan", vec!["0", "1", "-7"]),
        ("Arcsin", vec![half_pi, minus_half_pi, "0", "1", "2", "-2"]),
        ("Arccos", vec!["0", "Pi", "1", "-1", "4"]),
        ("Arctan", vec!["0", "1", half_pi, "2", "-2"]),
    ] {
        for v in values {
            let v = if v == "Pi" { r#""Pi""# } else { v };
            list.push((of(f), v.to_string()));
        }
    }
    for (p, q) in [(1, 3), (2, 3), (3, 2), (1, 4), (-1, 2), (-1, 3), (-2, 3)] {
        for v in ["8", "0", "-8"] {
            list.push((format!(r#"["Power",{x},["Rational",{p},{q}]]"#), v.to_string()));
        }
    }
    let list: Vec<(&str, &str)> = list.iter().map(|(l, r)| (l.as_str(), r.as_str())).collect();
    all_proven(&list);
}

#[test]
fn products_quotients_and_polynomials_in_one_function() {
    all_proven(&[
        (r#"["Multiply","x",["Ln","x"]]"#, "0"),
        (r#"["Multiply",["Subtract","x",1],["Sqrt",["Subtract","x",2]]]"#, "0"),
        (r#"["Divide",["Subtract",["Exp","x"],1],"x"]"#, "0"),
        (r#"["Divide",["Sin","x"],"x"]"#, "0"),
        (r#"["Power",["Sin","x"],2]"#, "1"),
        (r#"["Abs",["Sin","x"]]"#, r#"["Rational",1,2]"#),
        (
            r#"["Add",["Multiply",2,["Power",["Sin","x"],2]],["Multiply",-3,["Sin","x"]],1]"#,
            "0",
        ),
        (r#"["Divide",1,["Add",1,["Exp","x"]]]"#, r#"["Rational",1,3]"#),
        (r#"["Sin",["Power",["Add",["Multiply",2,"x"],1],3]]"#, "0"),
        (r#"["Cot","x"]"#, "0"),
        (r#"["Sec","x"]"#, "2"),
    ]);
}

/// The whole numbers at the end of a range: cos(x²) = 1 holds at k = 0, sin(1/x) = 0 does not.
#[test]
fn boundaries_of_k() {
    all_proven(&[
        (r#"["Cos",["Power","x",2]]"#, "1"),
        (r#"["Sin",["Power","x",2]]"#, "0"),
        (r#"["Sin",["Divide",1,"x"]]"#, "0"),
        (r#"["Sin",["Sqrt","x"]]"#, "0"),
        (r#"["Cos",["Ln","x"]]"#, r#"["Rational",1,2]"#),
        (r#"["Sin",["Cos",["Exp","x"]]]"#, r#"["Rational",1,2]"#),
    ]);
}

#[test]
fn letters_are_split_into_cases() {
    all_proven(&[
        (r#"["Sqrt",["Add","x","a"]]"#, r#""b""#),
        (r#"["Sqrt",["Add",["Multiply","a","x"],"b"]]"#, r#""c""#),
        (r#"["Abs",["Multiply","a","x"]]"#, r#""b""#),
        (r#"["Sin",["Multiply","a","x"]]"#, r#""b""#),
        (r#"["Sin",["Add",["Multiply","a","x"],"c"]]"#, r#""b""#),
        (r#"["Add",["Multiply","a",["Sin","x"]],"c"]"#, r#""d""#),
        (r#"["Divide",["Sin","x"],"c"]"#, "0"),
        (r#"["Power",["Add","x","a"],13]"#, "32"),
        (r#"["Add",["Power","x",2],["Multiply","a","x"]]"#, r#""b""#),
    ]);
}

/// The whole numbers kept by a condition are those at which its value has the right sign, told by digits.
#[test]
fn whole_numbers_where_a_condition_holds() {
    let forms = [
        r#"["Add","k",3]"#,
        r#"["Subtract",["Multiply",-2,"k"],7]"#,
        r#"["Add",["Divide","Pi",6],["Multiply",2,"Pi","k"]]"#,
        r#"["Subtract",["Multiply",["Rational",-5,6],"Pi"],["Multiply",2,"Pi","k"]]"#,
        r#"["Subtract",["Sqrt",50],["Multiply",["Sqrt",2],"k"]]"#,
        r#"["Divide",1,["Subtract","k",2]]"#,
        r#"["Divide","Pi",["Subtract",["Rational",7,2],"k"]]"#,
        r#"["Divide",["Add","k",4],["Subtract","k",2]]"#,
    ];
    for form in forms {
        for kind in [Equal, ConditionKind::NotEqual, Nonzero, Positive, Nonnegative] {
            let mut s = store();
            let e = read(&mut s, form);
            let c = match kind {
                Equal | ConditionKind::NotEqual => Condition::binary(kind, e, s.integer(0).unwrap()),
                _ => Condition::unary(kind, e),
            };
            let mut found = Whole::default();
            if !found.cut(&mut s, &c, "k").unwrap() {
                // An order between two sums in k is left open.
                assert!(form.starts_with(r#"["Divide",["Add""#) && matches!(kind, Positive | Nonnegative));
                continue;
            }
            for k in -20..=20 {
                let n = s.integer(k).unwrap();
                let at = s.substitute(e, &[("k".to_string(), n)].into());
                let holds = at
                    .ok()
                    .and_then(|v| digits(&mut s, v).unwrap())
                    .is_some_and(|d| match kind {
                        Equal => d.abs() < 1e-12,
                        Positive => d > 1e-12,
                        Nonnegative => d > -1e-12,
                        _ => d.abs() > 1e-12,
                    });
                assert_eq!(found.has(k), holds, "{form} {kind:?} at k = {k}: {found:?}");
            }
        }
    }
}

type C = (ConditionKind, &'static str);

/// An answer: values between bars, `all`, or families in k with the conditions on k.
enum Set {
    Values(&'static str),
    All,
    Families(Vec<(&'static str, &'static [C])>),
}
use Set::{All, Families, Values};

fn condition(s: &mut ExpressionStore, (kind, json): C) -> Condition {
    let e = read(s, json);
    match kind {
        Equal => Condition::binary(kind, e, s.integer(0).unwrap()),
        _ => Condition::unary(kind, e),
    }
}

fn set(s: &mut ExpressionStore, set: &Set) -> SolutionSet {
    let variables = vec!["x".to_string()];
    match set {
        All => SolutionSet::Intervals {
            variables,
            intervals: vec![full_line()],
        },
        Values(list) => SolutionSet::Finite {
            variables,
            points: list
                .split('|')
                .filter(|v| !v.is_empty())
                .map(|v| vec![PointValue::Expression(read(s, v))])
                .collect(),
        },
        Families(list) => SolutionSet::Union(
            list.iter()
                .map(|(v, conditions)| SolutionSet::Periodic {
                    variables: variables.clone(),
                    values: vec![read(s, v)],
                    integer_parameters: vec!["k".to_string()],
                    constraints: conditions.iter().map(|c| condition(s, *c)).collect(),
                })
                .collect(),
        ),
    }
}

/// What the unfolding says of a list of cases given as the answer to `equation` in x.
fn says(equation: &str, cases: &[(&[C], Set)]) -> Verdict {
    let mut s = store();
    let problem = problem_in(&mut s, equation, Domain::Real, &["x"]);
    // Any proof will do: only the cases are looked at.
    let any = problem_in(&mut s, r#"["Equal","x",1]"#, Domain::Real, &["x"]);
    let EquationOutcome::Solved { proof, .. } = decide_equation(&mut s, &any).unwrap() else {
        panic!("x = 1 is not solved");
    };
    let mut list = Vec::new();
    for (conditions, x) in cases {
        list.push(Case {
            conditions: conditions.iter().map(|c| condition(&mut s, *c)).collect(),
            set: set(&mut s, x),
        });
    }
    let set = match list.as_slice() {
        [only] if only.conditions.is_empty() => only.set.clone(),
        _ => SolutionSet::CaseTree(list),
    };
    check(&mut s, &problem, &EquationOutcome::Solved { set, proof }).unwrap()
}

/// The first answer is proven, and none of the others is.
fn right_and_wrong(equation: &str, right: Set, wrong: Vec<Set>) {
    assert_eq!(says(equation, &[(&[], right)]), Verdict::Proven, "{equation}");
    for (i, w) in wrong.into_iter().enumerate() {
        assert_ne!(
            says(equation, &[(&[], w)]),
            Verdict::Proven,
            "{equation}: wrong answer {i} is proven"
        );
    }
}

const K: &str = r#""k""#;
const NOT_0: &[C] = &[(Nonzero, K)];
const AFTER_0: &[C] = &[(Positive, K)];
const K_1: &str = r#"["Subtract","k",1]"#;

#[test]
fn a_value_where_the_problem_has_none() {
    right_and_wrong(
        r#"["Equal",["Multiply","x",["Ln","x"]],0]"#,
        Values("1"),
        vec![Values("0|1"), Values("0"), Values("")],
    );
    right_and_wrong(
        r#"["Equal",["Divide",["Subtract",["Exp","x"],1],"x"],0]"#,
        Values(""),
        vec![Values("0"), All],
    );
    right_and_wrong(
        r#"["Equal",["Multiply",["Subtract","x",1],["Sqrt",["Subtract","x",2]]],0]"#,
        Values("2"),
        vec![Values("1|2"), Values("1")],
    );
    right_and_wrong(r#"["Equal",["Sqrt","x"],-3]"#, Values(""), vec![Values("9")]);
    // Close is not equal.
    right_and_wrong(
        r#"["Equal",["Exp","x"],5]"#,
        Values(r#"["Ln",5]"#),
        vec![Values(r#"["Add",["Ln",5],["Power",10,-14]]"#)],
    );
    // √x·ln x = 0: x > 0 is needed by the logarithm, whatever the root says.
    right_and_wrong(
        r#"["Equal",["Multiply",["Sqrt","x"],["Ln","x"]],0]"#,
        Values("1"),
        vec![Values("0|1")],
    );
    // x·x^(−1/2) = 0 and x^(−2) = 0: x = 0 has no value there.
    for left in [
        r#"["Multiply","x",["Power","x",["Rational",-1,2]]]"#,
        r#"["Power","x",-2]"#,
    ] {
        right_and_wrong(&format!(r#"["Equal",{left},0]"#), Values(""), vec![Values("0"), All]);
    }
    // arcsin x = 2 has no solution, although x = sin 2 exists.
    right_and_wrong(
        r#"["Equal",["Arcsin","x"],2]"#,
        Values(""),
        vec![Values(r#"["Sin",2]"#)],
    );
}

#[test]
fn whole_numbers_at_the_end_of_a_range() {
    let root = r#"["Sqrt",["Multiply",2,"Pi","k"]]"#;
    let minus = r#"["Negate",["Sqrt",["Multiply",2,"Pi","k"]]]"#;
    const FROM_0: &[C] = &[(Nonnegative, K)];
    const FROM_1: &[C] = &[(Nonnegative, K_1)];
    let both = |c: &'static [C]| Families(vec![(root, c), (minus, c)]);
    // k = 0 gives x = 0, which cos(x²) = 1 has.
    right_and_wrong(
        r#"["Equal",["Cos",["Power","x",2]],1]"#,
        both(FROM_0),
        vec![both(FROM_1), Families(vec![(root, FROM_0)])],
    );
    // sin(1/x) = 0: k = 0 gives no x.
    right_and_wrong(
        r#"["Equal",["Sin",["Divide",1,"x"]],0]"#,
        Families(vec![(r#"["Divide",1,["Multiply","Pi","k"]]"#, NOT_0)]),
        vec![
            Families(vec![(r#"["Divide",1,["Multiply","Pi","k"]]"#, AFTER_0)]),
            Families(vec![(r#"["Divide",1,["Multiply",2,"Pi","k"]]"#, NOT_0)]),
            Values(""),
        ],
    );
}

#[test]
fn families_in_other_words() {
    let sin_half = r#"["Equal",["Sin","x"],["Rational",1,2]]"#;
    let first = r#"["Add",["Divide","Pi",6],["Multiply",2,"Pi","k"]]"#;
    let second = r#"["Add",["Multiply",["Rational",5,6],"Pi"],["Multiply",2,"Pi","k"]]"#;
    let backwards = r#"["Subtract",["Multiply",["Rational",-7,6],"Pi"],["Multiply",2,"Pi","k"]]"#;
    let two = |a, b| Families(vec![(a, &[]), (b, &[])]);
    right_and_wrong(
        sin_half,
        two(first, second),
        vec![
            Families(vec![(first, &[])]),
            two(first, first),
            two(
                first,
                r#"["Add",["Multiply",["Rational",5,6],"Pi"],["Multiply",4,"Pi","k"]]"#,
            ),
        ],
    );
    assert_eq!(says(sin_half, &[(&[], two(first, backwards))]), Verdict::Proven);
    // 1/2 + 10⁻¹⁴ is not 1/2, although its angle has the same digits as π/6.
    let nearly = r#"["Equal",["Sin","x"],["Add",["Rational",1,2],["Power",10,-14]]]"#;
    assert_ne!(says(nearly, &[(&[], two(first, second))]), Verdict::Proven);
    // |sin x| = 1 with step π, and with step 2π twice.
    let abs = r#"["Equal",["Abs",["Sin","x"]],1]"#;
    let one = r#"["Add",["Divide","Pi",2],["Multiply","Pi","k"]]"#;
    let (even, odd) = (
        r#"["Add",["Divide","Pi",2],["Multiply",2,"Pi","k"]]"#,
        r#"["Add",["Divide","Pi",-2],["Multiply",2,"Pi","k"]]"#,
    );
    assert_eq!(says(abs, &[(&[], Families(vec![(one, &[])]))]), Verdict::Proven);
    right_and_wrong(abs, two(even, odd), vec![two(even, even)]);
}

const ABOVE: C = (Nonnegative, r#""b""#);
const BELOW: C = (Positive, r#"["Negate","b"]"#);
const FLAT: C = (Equal, r#""a""#);
const STEEP: C = (Nonzero, r#""a""#);

#[test]
fn cases_must_cover_every_letter_and_be_right_in_each() {
    let root = r#"["Equal",["Sqrt","x"],"b"]"#;
    let square = || Values(r#"["Power","b",2]"#);
    assert_eq!(
        says(root, &[(&[ABOVE], square()), (&[BELOW], Values(""))]),
        Verdict::Proven
    );
    for wrong in [
        vec![(&[ABOVE] as &[C], square())],
        vec![(&[], square())],
        vec![(&[ABOVE], square()), (&[BELOW], square())],
        vec![(&[(Positive, r#""b""#)], square()), (&[BELOW], Values(""))],
    ] {
        assert_ne!(says(root, &wrong), Verdict::Proven);
    }
    // x^(−1/3) = b has no solution for b = 0.
    let power = r#"["Equal",["Power","x",["Rational",-1,3]],"b"]"#;
    let cube = || Values(r#"["Power","b",-3]"#);
    const NO_B: C = (Equal, r#""b""#);
    const SOME_B: C = (Nonzero, r#""b""#);
    assert_eq!(
        says(power, &[(&[SOME_B], cube()), (&[NO_B], Values(""))]),
        Verdict::Proven
    );
    assert_ne!(
        says(power, &[(&[SOME_B], cube()), (&[NO_B], Values("0"))]),
        Verdict::Proven
    );
    // a·sin x = 0: for a = 0 every x.
    let product = r#"["Equal",["Multiply","a",["Sin","x"]],0]"#;
    let turn = || Families(vec![(r#"["Multiply","Pi","k"]"#, &[])]);
    assert_eq!(says(product, &[(&[FLAT], All), (&[STEEP], turn())]), Verdict::Proven);
    assert_ne!(says(product, &[(&[], turn())]), Verdict::Proven);
    assert_ne!(says(product, &[(&[FLAT], turn()), (&[STEEP], turn())]), Verdict::Proven);
}

/// The sets that inequalities unfold to hold a sample point exactly where the inequality holds there, told by digits:
/// every function and power of the table, with bounds inside its range, at its ends and outside.
#[test]
fn unfolded_intervals_hold_the_right_points() {
    let inner = r#"["Subtract",["Multiply",["Rational",3,2],"x"],["Rational",1,3]]"#;
    let mut left: Vec<String> = Vec::new();
    for f in [
        "Exp", "Ln", "Sqrt", "Abs", "Sin", "Cos", "Tan", "Arcsin", "Arccos", "Arctan",
    ] {
        left.push(format!(r#"["{f}",{inner}]"#));
    }
    for (p, q) in [
        (2, 1),
        (3, 1),
        (4, 1),
        (-1, 1),
        (-2, 1),
        (-3, 1),
        (1, 3),
        (2, 3),
        (3, 2),
        (-1, 2),
        (-2, 3),
    ] {
        left.push(format!(r#"["Power",{inner},["Rational",{p},{q}]]"#));
    }
    for more in [
        r#"["Sin",["Power","x",2]]"#,
        r#"["Cos",["Sqrt","x"]]"#,
        r#"["Sin",["Multiply",3,["Sin","x"]]]"#,
        r#"["Tan",["Sqrt",["Ln",["Divide",20,["Power","x",2]]]]]"#,
        r#"["Subtract",["Power",["Sin","x"],2],["Multiply",["Rational",1,2],["Sin","x"]]]"#,
        r#"["Divide",["Add",["Exp","x"],1],["Subtract",["Exp","x"],2]]"#,
        r#"["Add",["Power","x",2],["Multiply",-2,"x"]]"#,
        r#"["Divide",1,["Sin","x"]]"#,
        // t/(t + 1) has a value at t = 0, where 1/(1 + 1/t) has none.
        r#"["Divide",1,["Add",1,["Divide",1,["Sin","x"]]]]"#,
        r#"["Add",["Divide",1,["Add",1,["Divide",1,["Sin","x"]]]],["Divide",2,["Add",["Sin","x"],1]]]"#,
        r#"["Add",["Divide",1,["Add",1,["Divide",1,"x"]]],["Divide",2,["Add","x",1]]]"#,
        // The same with a divisor of degree 2: 3/(4(x + 1)), but not at x = ±1/2.
        r#"["Subtract",["Divide",1,["Divide",["Add","x",1],["Subtract",["Power","x",2],["Rational",1,4]]]],["Subtract","x",1]]"#,
    ] {
        left.push(more.to_string());
    }
    let (mut compared, mut open) = (0, Vec::new());
    for l in &left {
        let mut s = store();
        let e = read(&mut s, l);
        for c in [(0, 1), (1, 1), (-1, 1), (1, 2), (-1, 3), (2, 1), (-3, 1)] {
            let c = s.fraction(c.0, c.1).unwrap();
            let bound = digits(&mut s, c).unwrap().unwrap();
            // The values of the left side at the sample points.
            let mut at = Vec::new();
            for n in (-40..=40).map(|n| (n, 7)).chain([(2, 9), (-4, 9), (8, 9)]) {
                let x = s.fraction(n.0, n.1).unwrap();
                let v = s.substitute(e, &[("x".to_string(), x)].into()).ok();
                at.push((n.0 as f64 / n.1 as f64, v.and_then(|v| digits(&mut s, v).unwrap())));
            }
            for op in [Op::Lt, Op::Le, Op::Gt, Op::Ge, Op::Ne] {
                let Some(found) = unfold(&mut s, e, op, c, "x").unwrap() else {
                    open.push(l.clone());
                    continue;
                };
                let mut sets = Vec::new();
                // The ends themselves are looked at too, as exact values.
                let mut at = at.clone();
                for f in found {
                    let ks = if f.whole.is_some() { -6..=6 } else { 0..=0 };
                    for k in ks.filter(|k| f.whole.as_ref().is_none_or(|w| w.has(*k))) {
                        let one = f.map(&mut s, &mut |s, e| at_k(s, e, k)).unwrap();
                        for x in [one.lo, one.hi].into_iter().flatten().filter(|_| k.abs() <= 1) {
                            let v = s.substitute(e, &[("x".to_string(), x)].into()).ok();
                            let v = v.and_then(|v| digits(&mut s, v).unwrap());
                            at.push((digits(&mut s, x).unwrap().unwrap(), v));
                        }
                        let mut end = |e: Option<ExprId>, far: f64| {
                            let Some(e) = e else { return far };
                            let shown = mj(&mut s, e);
                            let found = digits(&mut s, e).unwrap();
                            found.unwrap_or_else(|| panic!("{l} {op:?} {bound}: no digits of {shown}"))
                        };
                        let (lo, hi) = (end(one.lo, f64::NEG_INFINITY), end(one.hi, f64::INFINITY));
                        assert!(
                            lo < hi || lo == hi && f.closed == (true, true),
                            "{l}: an empty interval {lo} {hi}"
                        );
                        sets.push((lo, hi, f.closed));
                    }
                }
                for (x, v) in &at {
                    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
                    let holds = v.is_some_and(|v| match op {
                        Op::Lt => v < bound && !near(v, bound),
                        Op::Le => v < bound || near(v, bound),
                        Op::Gt => v > bound && !near(v, bound),
                        Op::Ge => v > bound || near(v, bound),
                        _ => !near(v, bound),
                    });
                    let inside = sets.iter().any(|(lo, hi, closed)| {
                        let from = if near(*x, *lo) { closed.0 } else { x > lo };
                        let to = if near(*x, *hi) { closed.1 } else { x < hi };
                        from && to
                    });
                    assert_eq!(inside, holds, "{l} {op:?} {bound} at {x}: {v:?} in {sets:?}");
                    compared += 1;
                }
            }
        }
    }
    println!("{compared} points compared, {} left open: {open:?}", open.len());
    open.dedup();
    assert!(compared > 80_000 && open.len() == 3, "{open:?}");
}

/// `e` + 1.
fn moved(s: &mut ExpressionStore, e: ExprId) -> ExprId {
    let one = s.integer(1).unwrap();
    s.add2(e, one).unwrap()
}

/// The first interval of the list left out, with an end taken in or left out, or with an end moved.
fn change_first(s: &mut ExpressionStore, list: &mut Vec<Interval>, how: usize) {
    let mut move_end = |e: &mut Endpoint| {
        if let Endpoint::Value(v) = e {
            let v = value_expression(s, v).unwrap();
            *e = Endpoint::Value(PointValue::Expression(moved(s, v)));
        }
    };
    match how {
        0 => {
            list.remove(0);
        }
        1 => list[0].lo_closed = !list[0].lo_closed,
        2 => list[0].hi_closed = !list[0].hi_closed,
        3 => move_end(&mut list[0].lo),
        _ => move_end(&mut list[0].hi),
    }
}

/// An answer in intervals changed in one place.
fn changed(s: &mut ExpressionStore, set: &SolutionSet, how: usize) -> SolutionSet {
    let mut set = set.clone();
    match &mut set {
        SolutionSet::Union(sets) if how == 0 => {
            sets.remove(0);
        }
        SolutionSet::Union(sets) => sets[0] = changed(s, &sets[0].clone(), how),
        SolutionSet::Intervals { intervals, .. } => change_first(s, intervals, how),
        SolutionSet::PeriodicSet(p) => change_first(s, &mut p.components, how),
        SolutionSet::IntervalFamily {
            lo,
            hi,
            lo_closed,
            hi_closed,
            from,
            ..
        } => match how {
            0 => *from = None,
            1 => *lo_closed = !*lo_closed,
            2 => *hi_closed = !*hi_closed,
            3 => *lo = moved(s, *lo),
            _ => *hi = moved(s, *hi),
        },
        other => panic!("not in intervals: {other:?}"),
    }
    set
}

#[test]
fn inequalities_with_functions() {
    for json in [
        r#"["Greater",["Sin",["Power","x",2]],0]"#,
        r#"["LessEqual",["Tan",["Sqrt",["Ln",["Divide",1,["Power","x",2]]]]],1]"#,
        r#"["Greater",["Sin","x"],["Rational",1,2]]"#,
        r#"["Less",["Sin","x"],["Rational",1,2]]"#,
        r#"["LessEqual",["Abs",["Subtract","x",1]],3]"#,
        r#"["GreaterEqual",["Arctan","x"],0]"#,
        r#"["Less",["Ln","x"],2]"#,
        r#"["Greater",["Abs","x"],2]"#,
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        assert_eq!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven, "{json}");
        let EquationOutcome::Solved { set, proof } = &outcome else {
            panic!("{json} is not solved");
        };
        for how in 0..5 {
            let set = changed(&mut s, set, how);
            let same = format!("{set:?}") == format!("{:?}", outcome_set(&outcome));
            let proof = proof.clone();
            let verdict = check(&mut s, &problem, &EquationOutcome::Solved { set, proof }).unwrap();
            assert!(same || verdict != Verdict::Proven, "{json} changed in way {how}");
        }
    }
    // Single points: no interval is there to change.
    for json in [
        r#"["GreaterEqual",["Cos","x"],1]"#,
        r#"["GreaterEqual",["Negate",["Power",["Subtract",["Sin","x"],1],2]],0]"#,
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        assert_eq!(check(&mut s, &problem, &outcome).unwrap(), Verdict::Proven, "{json}");
    }
}

fn outcome_set(o: &EquationOutcome) -> &SolutionSet {
    let EquationOutcome::Solved { set, .. } = o else {
        panic!("not solved");
    };
    set
}

/// Two whole numbers at once, and letters, are left open in an inequality.
#[test]
fn what_an_inequality_leaves_open() {
    for (json, open) in [
        (r#"["Sin",["Tan","x"]]"#, true),
        (r#"["Multiply","a","x"]"#, true),
        (r#"["Sin","x"]"#, false),
    ] {
        let mut s = store();
        let (l, r) = (read(&mut s, json), s.fraction(1, 2).unwrap());
        assert_eq!(unfold(&mut s, l, Op::Ge, r, "x").unwrap().is_none(), open, "{json}");
    }
}

/// Subtracting the sides must not lose a place where the problem has no value: x + e^(1/x) ≥ e^(1/x) at x = 0. The store
/// keeps 0·e^(1/x) there.
#[test]
fn gaps_that_cancel_are_not_lost() {
    for (gone, open) in [
        (r#"["Exp",["Divide",1,"x"]]"#, true),
        (r#"["Ln","x"]"#, true),
        (r#"["Exp","x"]"#, false),
    ] {
        let mut s = store();
        let (l, r) = (read(&mut s, &format!(r#"["Add","x",{gone}]"#)), read(&mut s, gone));
        assert_eq!(unfold(&mut s, l, Op::Ge, r, "x").unwrap().is_none(), open, "{gone}");
    }
}

/// The outside review's test problems that the solver answers: each answer is proven.
#[test]
fn the_reviews_problems() {
    let minus_square = r#"["Negate",["Power",["Subtract",["Sin","x"],1],2]]"#;
    let mut open = Vec::new();
    for (domain, json) in [
        (
            Domain::Real,
            r#"["Equal",["Multiply","x",["Power","x",["Rational",-1,2]]],0]"#,
        ),
        (
            Domain::Real,
            r#"["Equal",["Multiply",["Sqrt","x"],["Sqrt",["Subtract","x",1]]],0]"#,
        ),
        (Domain::Real, r#"["Equal",["Multiply",["Tan","x"],["Cos","x"]],0]"#),
        (Domain::Real, r#"["Equal",["Power","x",-2],0]"#),
        (Domain::Real, r#"["Equal",["Arctan","x"],["Divide","Pi",2]]"#),
        (Domain::Real, r#"["LessEqual",["Arctan","x"],["Divide","Pi",2]]"#),
        (Domain::Real, &format!(r#"["GreaterEqual",{minus_square},0]"#)),
        (Domain::Real, r#"["Less",["Sin","x"],["Rational",1,2]]"#),
        (
            Domain::Real,
            r#"["Equal",["Sin",["Add",["Multiply","a","x"],"b"]],"c"]"#,
        ),
        (Domain::Real, r#"["Equal",["Cos",["Ln","x"]],["Rational",1,2]]"#),
        (Domain::Real, r#"["Equal",["Cos",["Multiply",4,"x"]],-1]"#),
        (Domain::Complex, r#"["Equal",["Sin","x"],1]"#),
        (Domain::Complex, r#"["Equal",["Cos","x"],-1]"#),
        (
            Domain::Complex,
            r#"["Equal",["Ln","x"],["Multiply","Pi","ImaginaryUnit"]]"#,
        ),
        (
            Domain::Complex,
            r#"["Equal",["Ln","x"],["Multiply",-1,"Pi","ImaginaryUnit"]]"#,
        ),
        (Domain::Complex, r#"["Equal",["Tan","x"],"ImaginaryUnit"]"#),
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, domain, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        if let Verdict::Open(why) | Verdict::Wrong(why) = check(&mut s, &problem, &outcome).unwrap() {
            open.push(format!(
                "{json}: {why}, {}",
                format!("{outcome:?}").chars().take(60).collect::<String>()
            ));
        }
    }
    assert!(open.is_empty(), "{}", open.join("\n"));
}
