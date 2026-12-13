// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of absolute values and radicals: the TypeScript suite's cases and expected answers (`constraints.test.ts`),
//! each decided through the router, verified independently and described exactly; and the real radical normal forms.

use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, real_decimal};
use crate::core::generators::solve::rewrite_generators;
use crate::core::representation::relation::Domain;
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{complex, forms, mj, problem_in, real, run_in, store};

fn check(cases: &[(&str, &str, &str)], decide: fn(&str) -> String) {
    for (name, json, expected) in cases {
        assert_eq!(decide(json), *expected, "{name}");
    }
}

/// Baseline corpus A/S/M (exact; A2 and A3 were the old engine's false "no roots", S4 and M1 were refused).
#[test]
fn baseline_corpus() {
    check(
        &[
            ("A1 |x − 1| = 3", r#"["Equal",["Abs",["Add","x",-1]],3]"#, r#"{-2, 4}"#),
            (
                "A2 ||x − 1| − 2| = 3",
                r#"["Equal",["Abs",["Add",["Abs",["Add","x",-1]],-2]],3]"#,
                r#"{-4, 6}"#,
            ),
            (
                "A3 ||||x| − 1| − 2| − 3| = 1",
                r#"["Equal",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs","x"],-1]],-2]],-3]],1]"#,
                r#"{-7, -5, -1, 1, 5, 7}"#,
            ),
            (
                "A4 |x − 1| + |x + 2| = 5",
                r#"["Equal",["Add",["Abs",["Add","x",-1]],["Abs",["Add","x",2]]],5]"#,
                r#"{-3, 2}"#,
            ),
            (
                "S1 √(x + 1) = x − 2",
                r#"["Equal",["Sqrt",["Add","x",1]],["Add","x",-2]]"#,
                r#"{≈4.302776}"#,
            ),
            (
                "S2 √x + √(x + 1) = 3",
                r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]]],3]"#,
                r#"{16/9}"#,
            ),
            (
                "S3 ∛x + √x = 2",
                r#"["Equal",["Add",["Root","x",3],["Sqrt","x"]],2]"#,
                r#"{1}"#,
            ),
            (
                "S4 √x + √(x + 1) + √(x + 2) = 5",
                r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]],["Sqrt",["Add","x",2]]],5]"#,
                r#"{≈1.838601}"#,
            ),
            (
                "M1 √x + ∛x + ∜x = 3",
                r#"["Equal",["Add",["Sqrt","x"],["Root","x",3],["Root","x",4]],3]"#,
                r#"{1}"#,
            ),
        ],
        real,
    );
}

/// S1 carries the proven form (5 + √13)/2; S4 is one exact RootOf matching mpmath (40 digits:
/// 1.838601166658565639682409230952010602680).
#[test]
fn proven_forms_and_an_exact_root() {
    let mut s1 = run_in(r#"["Equal",["Sqrt",["Add","x",1]],["Add","x",-2]]"#, Domain::Real);
    assert_eq!(
        forms(&mut s1.store, &s1.outcome),
        r#"[["Multiply",["Rational",1,2],["Add",5,["Power",13,["Rational",1,2]]]]]"#
    );
    let mut s4 = run_in(
        r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]],["Sqrt",["Add","x",2]]],5]"#,
        Domain::Real,
    );
    let EquationOutcome::Solved {
        set: SolutionSet::Finite { points, .. },
        ..
    } = &s4.outcome
    else {
        panic!("{}", s4.text);
    };
    let PointValue::Algebraic { root, .. } = &points[0][0] else {
        panic!("{}", s4.text);
    };
    let RootOf::Real(root) = &**root else {
        panic!("{}", s4.text);
    };
    assert_eq!(
        real_decimal(&mut s4.store.ctx, root, 30).unwrap(),
        "1.838601166658565639682409230952"
    );
}

/// Absolute values: lazy branching, zero intervals; a depth-10 nested absolute value with the same code.
#[test]
fn absolute_values() {
    check(
        &[
            ("|x| = x", r#"["Equal",["Abs","x"],"x"]"#, r#"[0, +inf)"#),
            (
                "|x − 1| + |x + 1| = 2",
                r#"["Equal",["Add",["Abs",["Add","x",-1]],["Abs",["Add","x",1]]],2]"#,
                r#"[-1, 1]"#,
            ),
            (
                "|x² − 4| = 3x",
                r#"["Equal",["Abs",["Add",["Power","x",2],-4]],["Multiply",3,"x"]]"#,
                r#"{1, 4}"#,
            ),
            ("|x| = −1", r#"["Equal",["Abs","x"],-1]"#, r#"empty"#),
            ("√|x| = x", r#"["Equal",["Sqrt",["Abs","x"]],"x"]"#, r#"{0, 1}"#),
            (
                "||x| − x| = 0 (an argument with a zero interval)",
                r#"["Equal",["Abs",["Add",["Abs","x"],["Multiply",-1,"x"]]],0]"#,
                r#"[0, +inf)"#,
            ),
            (
                "|x − 1| = |x + 1|",
                r#"["Equal",["Abs",["Add","x",-1]],["Abs",["Add","x",1]]]"#,
                r#"{0}"#,
            ),
            (
                "depth-10 nested absolute value",
                r#"["Equal",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs",["Add",["Abs","x"],-1]],-1]],-1]],-1]],-1]],-1]],-1]],-1]],-1]],-1],0]"#,
                r#"{-10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10}"#,
            ),
        ],
        real,
    );
}

/// Radicals: inversion, same-base lattice, tower elimination; dependent radicals refused honestly.
#[test]
fn radicals() {
    check(
        &[
            (
                "√(x + √x) = 2",
                r#"["Equal",["Sqrt",["Add","x",["Sqrt","x"]]],2]"#,
                r#"{≈2.438447}"#,
            ),
            ("√x = −1", r#"["Equal",["Sqrt","x"],-1]"#, r#"empty"#),
            (
                "x^{2/3} = 4",
                r#"["Equal",["Power","x",["Divide",2,3]],4]"#,
                r#"{-8, 8}"#,
            ),
            ("∛x = −2", r#"["Equal",["Root","x",3],-2]"#, r#"{-8}"#),
            (
                "√(4x) − 2√x = 0",
                r#"["Equal",["Add",["Sqrt",["Multiply",4,"x"]],["Multiply",-2,["Sqrt","x"]]],0]"#,
                r#"[0, +inf)"#,
            ),
            (
                "x^{−1/2} = 2",
                r#"["Equal",["Power","x",["Rational",-1,2]],2]"#,
                r#"{1/4}"#,
            ),
            (
                "√(x² + 1) = x + 1 (target outside, non-affine base)",
                r#"["Equal",["Sqrt",["Add",["Power","x",2],1]],["Add","x",1]]"#,
                r#"{0}"#,
            ),
            (
                "√2·√x = 2 (number-only radicals)",
                r#"["Equal",["Multiply",["Sqrt",2],["Sqrt","x"]],2]"#,
                r#"{2}"#,
            ),
            (
                "dependent radicals",
                r#"["Equal",["Sqrt",["Add",["Power","x",2],["Multiply",2,"x"],1]],["Add","x",1]]"#,
                r#"incomplete-implementation: EQUATION-CONSTRAINTS1: dependent radicals (the elimination norm vanishes identically)"#,
            ),
        ],
        real,
    );
    // √(x + √x) = 2 is (9 − √17)/2 with its proven form.
    let mut r = run_in(r#"["Equal",["Sqrt",["Add","x",["Sqrt","x"]]],2]"#, Domain::Real);
    assert_eq!(
        forms(&mut r.store, &r.outcome),
        r#"[["Multiply",["Rational",1,2],["Add",9,["Multiply",-1,["Power",17,["Rational",1,2]]]]]]"#
    );
}

#[test]
fn inequalities_and_conjunctions() {
    check(
        &[
            ("|x − 1| < 2", r#"["Less",["Abs",["Add","x",-1]],2]"#, r#"(-1, 3)"#),
            ("√x < x − 2", r#"["Less",["Sqrt","x"],["Add","x",-2]]"#, r#"(4, +inf)"#),
            (
                "√(x + 1) ≤ 2",
                r#"["LessEqual",["Sqrt",["Add","x",1]],2]"#,
                r#"[-1, 3]"#,
            ),
            ("|x| ≥ x", r#"["GreaterEqual",["Abs","x"],"x"]"#, r#"(-inf, +inf)"#),
            (
                "|x − 1| + |x + 1| > 2",
                r#"["Greater",["Add",["Abs",["Add","x",-1]],["Abs",["Add","x",1]]],2]"#,
                r#"(-inf, -1) ∪ (1, +inf)"#,
            ),
            (
                "|x| = x ∧ x ≤ 3",
                r#"["And",["Equal",["Abs","x"],"x"],["LessEqual","x",3]]"#,
                r#"[0, 3]"#,
            ),
        ],
        real,
    );
}

/// Mixing with exp and log (slice 2).
#[test]
fn mixing_with_exp_and_log() {
    check(
        &[
            (
                "e^{|x|} = 2",
                r#"["Equal",["Exp",["Abs","x"]],2]"#,
                r#"{["Multiply",-1,["Ln",2]], ["Ln",2]}"#,
            ),
            ("√(ln x) = 1", r#"["Equal",["Sqrt",["Ln","x"]],1]"#, r#"{["Exp",1]}"#),
            (
                "|eˣ − 2| = 1",
                r#"["Equal",["Abs",["Add",["Exp","x"],-2]],1]"#,
                r#"{0, ["Ln",3]}"#,
            ),
            (
                "e^{√x} = 2",
                r#"["Equal",["Exp",["Sqrt","x"]],2]"#,
                r#"{["Power",["Ln",2],2]}"#,
            ),
            (
                "e^{|x|} ≤ 2",
                r#"["LessEqual",["Exp",["Abs","x"]],2]"#,
                r#"[["Multiply",-1,["Ln",2]], ["Ln",2]]"#,
            ),
        ],
        real,
    );
}

/// Routing to the gates that own a problem; complex absolute values and radicals are unsupported; slices 1 and 2 route
/// unchanged. TypeScript's case with a parameter (`√x + √(x + a) = 1`) takes the parametric route, ported in PORT4.
#[test]
fn routing_to_the_gates_that_own_a_problem() {
    check(
        &[
            (
                "eq(add(sqrt('x'), exp('x')), 3)",
                r#"["Equal",["Add",["Sqrt","x"],["Exp","x"]],3]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",-3,["Power","ξ",["Rational",1,2]],["Exp","ξ"]]],["Rational",3,4],["Rational",7,8]]}"#,
            ),
            (
                "eq(add(sqrt('x'), sqrt(add('x', 1))), ['Ln', 5])",
                r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]]],["Ln",5]]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",["Multiply",-1,["Ln",5]],["Power","ξ",["Rational",1,2]],["Power",["Add",1,"ξ"],["Rational",1,2]]]],["Rational",1,8],["Rational",1,4]]}"#,
            ),
            (
                "eq(add(['Sin', abs('x')], 'x'), 1)",
                r#"["Equal",["Add",["Sin",["Abs","x"]],"x"],1]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",1,["Multiply",-1,["Add","ξ",["Sin","ξ"]]]]],["Rational",1,2],["Rational",3,4]]}"#,
            ),
            ("x² = 4", r#"["Equal",["Power","x",2],4]"#, r#"{-2, 2}"#),
            ("eˣ = 2", r#"["Equal",["Exp","x"],2]"#, r#"{["Ln",2]}"#),
        ],
        real,
    );
    check(
        &[
            (
                "|x| = 1 over ℂ",
                r#"["Equal",["Abs","x"],1]"#,
                r#"unsupported: absolute values and radicals of the target are decided over the reals only"#,
            ),
            (
                "√x = 1 over ℂ",
                r#"["Equal",["Sqrt","x"],1]"#,
                r#"unsupported: absolute values and radicals of the target are decided over the reals only"#,
            ),
        ],
        complex,
    );
}

/// (c·A)^r = c^r·A^r is folded for a positive number c only.
#[test]
fn folds_powers_of_positive_multiples() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let half = rational(&mut s.ctx, 1.into(), 2.into()).unwrap();
    let half = s.number(half).unwrap();
    let (four, two, minus_four) = (s.integer(4).unwrap(), s.integer(2).unwrap(), s.integer(-4).unwrap());
    let four_x = s.mul(&[four, x]).unwrap();
    let left = s.pow(four_x, half).unwrap();
    let root_x = s.pow(x, half).unwrap();
    let right = s.mul(&[two, root_x]).unwrap();
    assert_eq!(left, right);
    let minus_four_x = s.mul(&[minus_four, x]).unwrap();
    let left = s.pow(minus_four_x, half).unwrap();
    let minus_x = s.neg(x).unwrap();
    let root_minus_x = s.pow(minus_x, half).unwrap();
    let right = s.mul(&[two, root_minus_x]).unwrap();
    assert_ne!(left, right);
}

/// The leaf of the generator pipeline: each relation as H = 0, and each condition as [kind, expression].
fn leaf(json: &str) -> (Vec<String>, Vec<String>) {
    let mut s = store();
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let (_, out) = rewrite_generators(&mut s, &problem).unwrap();
    let relations = out
        .relations
        .iter()
        .map(|r| {
            let h = s.sub(r.lhs, r.rhs).unwrap();
            mj(&mut s, h)
        })
        .collect();
    let conditions = out
        .conditions
        .iter()
        .map(|c| format!("[{:?},{}]", c.kind.name(), mj(&mut s, c.expr)))
        .collect();
    (relations, conditions)
}

/// Powers of powers are rewritten by their real meaning and radical domains recorded. Each leaf is one relation H = 0,
/// written −(c − H) by the canonical printer.
#[test]
fn powers_of_powers_by_their_real_meaning() {
    let zero_form = |h: &str, c: i64| vec![format!(r#"["Multiply",-1,["Add",{c},["Multiply",-1,{h}]]]"#)];
    let none: Vec<String> = Vec::new();
    assert_eq!(
        leaf(r#"["Equal",["Sqrt",["Power","x",2]],1]"#),
        (zero_form(r#"["Abs","x"]"#, 1), none.clone())
    );
    assert_eq!(
        leaf(r#"["Equal",["Root",["Power","x",3],3],2]"#),
        (zero_form(r#""x""#, 2), none.clone())
    );
    assert_eq!(
        leaf(r#"["Equal",["Power",["Abs","x"],4],1]"#),
        (
            vec![r#"["Multiply",-1,["Add",-1,["Power","x",4]]]"#.to_string()],
            none.clone()
        )
    );
    assert_eq!(
        leaf(r#"["Equal",["Power",["Exp","x"],["Rational",1,2]],2]"#),
        (
            zero_form(r#"["Exp",["Multiply",["Rational",1,2],"x"]]"#, 2),
            none.clone()
        )
    );
    assert_eq!(
        leaf(r#"["Equal",["Power","x",["Rational",-3,4]],2]"#),
        (
            zero_form(r#"["Power","x",["Rational",-3,4]]"#, 2),
            vec![r#"["nonnegative","x"]"#.to_string(), r#"["nonzero","x"]"#.to_string()]
        )
    );
    assert_eq!(
        leaf(r#"["Equal",["Root",["Add","x",-1],3],2]"#),
        (zero_form(r#"["Power",["Add",-1,"x"],["Rational",1,3]]"#, 2), none)
    );
}

/// Nested absolute values (W1a): a point beside an interval is written as [c, c], which the verifier once sampled
/// until the work limit (the page shows it as {0} ∪ [1, ∞)). Every answer is derived by hand
/// (`docs/architecture/equation/w1-spec.md` §6).
#[test]
fn nested_absolute_values_w1a() {
    let nested = |c: i64| format!(r#"["Equal",["Abs",["Add","x",["Multiply",-1,["Abs",["Add","x",-{c}]]]]],{c}]"#);
    let (one, three) = (nested(1), nested(3));
    check(
        &[
            ("|x − |x − 1|| = 1: {0} ∪ [1, ∞)", one.as_str(), "[0, 0] ∪ [1, +inf)"),
            ("|x − |x − 3|| = 3: {0} ∪ [3, ∞)", three.as_str(), "[0, 0] ∪ [3, +inf)"),
            (
                "||x| − 1| = 1",
                r#"["Equal",["Abs",["Add",["Abs","x"],-1]],1]"#,
                "{-2, 0, 2}",
            ),
            (
                "|x + |x|| = 0",
                r#"["Equal",["Abs",["Add","x",["Abs","x"]]],0]"#,
                "(-inf, 0]",
            ),
            (
                "|x| − |x − 1| = 1",
                r#"["Equal",["Add",["Abs","x"],["Multiply",-1,["Abs",["Add","x",-1]]]],1]"#,
                "[1, +inf)",
            ),
            (
                "|x − |x − 1|| = |x − 1| (nested on both sides)",
                r#"["Equal",["Abs",["Add","x",["Multiply",-1,["Abs",["Add","x",-1]]]]],["Abs",["Add","x",-1]]]"#,
                "{0, 2/3, 2}",
            ),
            (
                "|x − |x − 1|| ≤ 1",
                r#"["LessEqual",["Abs",["Add","x",["Multiply",-1,["Abs",["Add","x",-1]]]]],1]"#,
                "[0, +inf)",
            ),
            (
                "|x − |x − 1|| < 1",
                r#"["Less",["Abs",["Add","x",["Multiply",-1,["Abs",["Add","x",-1]]]]],1]"#,
                "(0, 1)",
            ),
        ],
        real,
    );
}
