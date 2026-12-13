// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the periodic slice over ℝ and ℂ: the TypeScript suite's cases and expected answers (`periodic.test.ts`),
//! each decided through the router, verified independently and described exactly.

use crate::core::algebraic::root_of::{RootOf, real_decimal};
use crate::core::representation::relation::Domain;
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{complex, real, run_in};

fn check(cases: &[(&str, &str, &str)], decide: fn(&str) -> String) {
    for (name, json, expected) in cases {
        assert_eq!(decide(json), *expected, "{name}");
    }
}

/// Baseline corpus T1–T7 (exact families; the old engine refused T3 and gave decimals for T6); T6 on [0, 100] is the
/// 32 exact points kπ, k = 0…31.
#[test]
fn baseline_corpus() {
    check(
        &[
            (
                "T1 sin x = 1/2",
                r#"["Equal",["Sin","x"],["Rational",1,2]]"#,
                r#"{["Multiply",["Rational",1,6],"Pi"], ["Multiply",["Rational",5,6],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "T2 3sin²x + 2sin x − 1 = 0",
                r#"["Equal",["Add",["Multiply",3,["Power",["Sin","x"],2]],["Multiply",2,["Sin","x"]],-1],0]"#,
                r#"{["Multiply",["Rational",-1,2],"Pi"], ["Arcsin",["Rational",1,3]], ["Add","Pi",["Multiply",-1,["Arcsin",["Rational",1,3]]]]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "T3 sin⁴x − 5sin²x + 4 = 0",
                r#"["Equal",["Add",["Power",["Sin","x"],4],["Multiply",-5,["Power",["Sin","x"],2]],4],0]"#,
                r#"{["Multiply",["Rational",1,2],"Pi"]} + "Pi"ℤ"#,
            ),
            (
                "T4 sin x + cos x = 1",
                r#"["Equal",["Add",["Sin","x"],["Cos","x"]],1]"#,
                r#"{0, ["Multiply",["Rational",1,2],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "T5 sin 2x = cos x (π/2 + 2πk and π/6 + 2πk/3, as sin A = sin B)",
                r#"["Equal",["Sin",["Multiply",2,"x"]],["Cos","x"]]"#,
                r#"{["Multiply",["Rational",1,2],"Pi"]} + ["Multiply",2,"Pi"]ℤ ∪ {["Multiply",["Rational",1,6],"Pi"]} + ["Multiply",["Rational",2,3],"Pi"]ℤ"#,
            ),
            ("T6 sin x = 0", r#"["Equal",["Sin","x"],0]"#, r#"{0} + "Pi"ℤ"#),
            ("T7 sin x = 2", r#"["Equal",["Sin","x"],2]"#, r#"empty"#),
            (
                "T6 on [0, 100] is the 32 exact points kπ, k = 0…31",
                r#"["And",["Equal",["Sin","x"],0],["LessEqual",0,"x"],["LessEqual","x",100]]"#,
                r#"{0, "Pi", ["Multiply",2,"Pi"], ["Multiply",3,"Pi"], ["Multiply",4,"Pi"], ["Multiply",5,"Pi"], ["Multiply",6,"Pi"], ["Multiply",7,"Pi"], ["Multiply",8,"Pi"], ["Multiply",9,"Pi"], ["Multiply",10,"Pi"], ["Multiply",11,"Pi"], ["Multiply",12,"Pi"], ["Multiply",13,"Pi"], ["Multiply",14,"Pi"], ["Multiply",15,"Pi"], ["Multiply",16,"Pi"], ["Multiply",17,"Pi"], ["Multiply",18,"Pi"], ["Multiply",19,"Pi"], ["Multiply",20,"Pi"], ["Multiply",21,"Pi"], ["Multiply",22,"Pi"], ["Multiply",23,"Pi"], ["Multiply",24,"Pi"], ["Multiply",25,"Pi"], ["Multiply",26,"Pi"], ["Multiply",27,"Pi"], ["Multiply",28,"Pi"], ["Multiply",29,"Pi"], ["Multiply",30,"Pi"], ["Multiply",31,"Pi"]}"#,
            ),
        ],
        real,
    );
}

/// Composition chains through trig (C1–C5 moved here from composition).
#[test]
fn composition_chains_through_trig() {
    check(
        &[
            (
                "C1 sin(cos x) = 1/2",
                r#"["Equal",["Sin",["Cos","x"]],["Rational",1,2]]"#,
                r#"{["Multiply",-1,["Arccos",["Multiply",["Rational",1,6],"Pi"]]], ["Arccos",["Multiply",["Rational",1,6],"Pi"]]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "C2 sin(cos eˣ) = 1/2",
                r#"["Equal",["Sin",["Cos",["Exp","x"]]],["Rational",1,2]]"#,
                r#"{["Ln",["Add",["Multiply",-1,["Arccos",["Multiply",["Rational",1,6],"Pi"]]],["Multiply",2,"Pi","k"]]] : k ∈ ℤ, nonnegative ["Add",-1,"k"]} ∪ {["Ln",["Add",["Multiply",2,"Pi","k"],["Arccos",["Multiply",["Rational",1,6],"Pi"]]]] : k ∈ ℤ, nonnegative "k"}"#,
            ),
            (
                "C3 sin(sin(sin(sin x))) = 1/10",
                r#"["Equal",["Sin",["Sin",["Sin",["Sin","x"]]]],["Rational",1,10]]"#,
                r#"{["Arcsin",["Arcsin",["Arcsin",["Arcsin",["Rational",1,10]]]]], ["Add","Pi",["Multiply",-1,["Arcsin",["Arcsin",["Arcsin",["Arcsin",["Rational",1,10]]]]]]]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "C4 cos⁷ x = 1/2 (range argument)",
                r#"["Equal",["Cos",["Cos",["Cos",["Cos",["Cos",["Cos",["Cos","x"]]]]]]],["Rational",1,2]]"#,
                r#"empty"#,
            ),
            (
                "C5 e^{sin x} = 2",
                r#"["Equal",["Exp",["Sin","x"]],2]"#,
                r#"{["Arcsin",["Ln",2]], ["Add","Pi",["Multiply",-1,["Arcsin",["Ln",2]]]]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "sin eˣ = 1/2",
                r#"["Equal",["Sin",["Exp","x"]],["Rational",1,2]]"#,
                r#"{["Ln",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",5,6],"Pi"]]] : k ∈ ℤ, nonnegative "k"} ∪ {["Ln",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,6],"Pi"]]] : k ∈ ℤ, nonnegative "k"}"#,
            ),
            (
                "sin √x = 0",
                r#"["Equal",["Sin",["Sqrt","x"]],0]"#,
                r#"{0} ∪ {["Power",["Multiply","Pi","k"],2] : k ∈ ℤ, nonnegative ["Add",-1,"k"]}"#,
            ),
            (
                "sin x² = 0",
                r#"["Equal",["Sin",["Power","x",2]],0]"#,
                r#"{0} ∪ {["Power",["Multiply","Pi","k"],["Rational",1,2]] : k ∈ ℤ, nonnegative ["Add",-1,"k"]} ∪ {["Multiply",-1,["Power",["Multiply","Pi","k"],["Rational",1,2]]] : k ∈ ℤ, nonnegative ["Add",-1,"k"]}"#,
            ),
            (
                "sin|x| = 0 (half families merge to πℤ)",
                r#"["Equal",["Sin",["Abs","x"]],0]"#,
                r#"{0} + "Pi"ℤ"#,
            ),
        ],
        real,
    );
}

#[test]
fn inequalities_and_conjunctions() {
    check(
        &[
            (
                "sin x > 1/2",
                r#"["Greater",["Sin","x"],["Rational",1,2]]"#,
                r#"(["Multiply",["Rational",1,6],"Pi"], ["Multiply",["Rational",5,6],"Pi"]) + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "tan x ≥ 1",
                r#"["GreaterEqual",["Tan","x"],1]"#,
                r#"[["Multiply",["Rational",1,4],"Pi"], ["Multiply",["Rational",1,2],"Pi"]) + "Pi"ℤ"#,
            ),
            (
                "cos x ≤ 0",
                r#"["LessEqual",["Cos","x"],0]"#,
                r#"[["Multiply",["Rational",1,2],"Pi"], ["Multiply",["Rational",3,2],"Pi"]] + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "|sin x| = sin x",
                r#"["Equal",["Abs",["Sin","x"]],["Sin","x"]]"#,
                r#"[0, "Pi"] + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "|sin x| < 1/2",
                r#"["Less",["Abs",["Sin","x"]],["Rational",1,2]]"#,
                r#"(["Multiply",["Rational",-1,6],"Pi"], ["Multiply",["Rational",1,6],"Pi"]) + "Pi"ℤ"#,
            ),
            (
                "sin x ≥ 0 ∧ x² ≤ 10",
                r#"["And",["GreaterEqual",["Sin","x"],0],["LessEqual",["Power","x",2],10]]"#,
                r#"[≈-3.162278, ["Multiply",-1,"Pi"]] ∪ [0, "Pi"]"#,
            ),
            (
                "sin x = 0 ∧ x > 0",
                r#"["And",["Equal",["Sin","x"],0],["Greater","x",0]]"#,
                r#"{0} + "Pi"ℤ on ["Pi", +inf)"#,
            ),
            (
                "sin x = 0 ∧ x ≠ 0",
                r#"["And",["Equal",["Sin","x"],0],["NotEqual","x",0]]"#,
                r#"{0} + "Pi"ℤ on (-inf, ["Multiply",-1,"Pi"]] ∪ {0} + "Pi"ℤ on ["Pi", +inf)"#,
            ),
            (
                "x·sin x > 0",
                r#"["Greater",["Multiply","x",["Sin","x"]],0]"#,
                r#"(["Multiply",-1,"Pi"], 0) + ["Multiply",2,"Pi"]ℤ on (-inf, 0) ∪ (0, "Pi") + ["Multiply",2,"Pi"]ℤ on (0, +inf)"#,
            ),
            (
                "sin x = 1/2 ∧ cos x > 0",
                r#"["And",["Equal",["Sin","x"],["Rational",1,2]],["Greater",["Cos","x"],0]]"#,
                r#"{["Multiply",["Rational",1,6],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
        ],
        real,
    );
}

/// Inverse trig, factor splitting, shifts and frequencies.
#[test]
fn inverse_trig_factor_splitting_shifts_and_frequencies() {
    check(
        &[
            (
                "asin x = π/6",
                r#"["Equal",["Arcsin","x"],["Divide","Pi",6]]"#,
                r#"{1/2}"#,
            ),
            ("atan x = 2 (2 > π/2)", r#"["Equal",["Arctan","x"],2]"#, r#"empty"#),
            (
                "x·sin x = 0",
                r#"["Equal",["Multiply","x",["Sin","x"]],0]"#,
                r#"{0} + "Pi"ℤ"#,
            ),
            (
                "(eˣ − 2)·sin x = 0",
                r#"["Equal",["Multiply",["Add",["Exp","x"],-2],["Sin","x"]],0]"#,
                r#"{["Ln",2]} ∪ {0} + "Pi"ℤ"#,
            ),
            (
                "sin(x + 1) = 1/2",
                r#"["Equal",["Sin",["Add","x",1]],["Rational",1,2]]"#,
                r#"{["Add",-1,["Multiply",["Rational",1,6],"Pi"]], ["Add",-1,["Multiply",["Rational",5,6],"Pi"]]} + ["Multiply",2,"Pi"]ℤ"#,
            ),
            (
                "sin 3x = 1/2",
                r#"["Equal",["Sin",["Multiply",3,"x"]],["Rational",1,2]]"#,
                r#"{["Multiply",["Rational",1,18],"Pi"], ["Multiply",["Rational",5,18],"Pi"]} + ["Multiply",["Rational",2,3],"Pi"]ℤ"#,
            ),
            (
                "sin(x + 1) + cos x = 0 (harmonic form)",
                r#"["Equal",["Add",["Sin",["Add","x",1]],["Cos","x"]],0]"#,
                r#"{["Multiply",-1,["Arctan",["Multiply",-1,["Add",-1,["Multiply",-1,["Sin",1]]],["Power",["Cos",1],-1]]]]} + "Pi"ℤ"#,
            ),
        ],
        real,
    );
}

/// atan x + atan 2x = π/4 is (−3 + √17)/4 (the other candidate is rejected exactly). mpmath: (sqrt(17) − 3)/4 =
/// 0.28077640640441513745535246399351.
#[test]
fn atan_sum_is_one_exact_root() {
    let mut r = run_in(
        r#"["Equal",["Add",["Arctan","x"],["Arctan",["Multiply",2,"x"]]],["Divide","Pi",4]]"#,
        Domain::Real,
    );
    let EquationOutcome::Solved {
        set: SolutionSet::Finite { points, .. },
        ..
    } = &r.outcome
    else {
        panic!("{}", r.text);
    };
    assert_eq!(points.len(), 1, "{}", r.text);
    let PointValue::Algebraic { root, .. } = &points[0][0] else {
        panic!("{}", r.text);
    };
    let RootOf::Real(root) = &**root else {
        panic!("{}", r.text);
    };
    assert_eq!(
        real_decimal(&mut r.store.ctx, root, 30).unwrap(),
        "0.280776406404415137455352463994"
    );
}

/// Routing to the gates that own a problem. TypeScript's case with a parameter (`sin x > a`) takes the parametric
/// route, ported in PORT4.
#[test]
fn routing_to_the_gates_that_own_a_problem() {
    check(
        &[
            (
                "cos x = x",
                r#"["Equal",["Cos","x"],"x"]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",["Cos","ξ"],["Multiply",-1,"ξ"]]],["Rational",1,2],["Rational",3,4]]}"#,
            ),
            (
                "x·sin x = 1",
                r#"["Equal",["Multiply","x",["Sin","x"]],1]"#,
                r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
            ),
            (
                "sin x + sin √2x = 0",
                r#"["Equal",["Add",["Sin","x"],["Sin",["Multiply",["Sqrt",2],"x"]]],0]"#,
                r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
            ),
            (
                "sin x + eˣ = 0",
                r#"["Equal",["Add",["Sin","x"],["Exp","x"]],0]"#,
                r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
            ),
            ("x² = 4", r#"["Equal",["Power","x",2],4]"#, r#"{-2, 2}"#),
            ("eˣ = 2", r#"["Equal",["Exp","x"],2]"#, r#"{["Ln",2]}"#),
            ("|x| = 1", r#"["Equal",["Abs","x"],1]"#, r#"{-1, 1}"#),
        ],
        real,
    );
    // Complex trig is decided with the complex families: sin x = 1/2 has only real solutions.
    check(
        &[(
            "sin x = 1/2 over ℂ (only real solutions)",
            r#"["Equal",["Sin","x"],["Rational",1,2]]"#,
            r#"{["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,6],"Pi"]] : k ∈ ℤ} ∪ {["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",5,6],"Pi"]] : k ∈ ℤ}"#,
        )],
        complex,
    );
}
