// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of composition through the router: the TypeScript suite's decision cases and expected answers
//! (`composition.test.ts`), each decided over ℝ, verified independently and described exactly.

use crate::core::representation::relation::Domain;
use crate::core::representation::solution_set::{EquationOutcome, SolutionSet};
use crate::core::test_support::{real, run_in};

fn check(cases: &[(&str, &str, &str)]) {
    for (name, json, expected) in cases {
        assert_eq!(real(json), *expected, "{name}");
    }
}

/// Injective cancellation f(U) = f(V) → U = V.
#[test]
fn injective_cancellation() {
    check(&[
        (
            "e^{sin x} = e^{cos x}",
            r#"["Equal",["Exp",["Sin","x"]],["Exp",["Cos","x"]]]"#,
            r#"{["Multiply",["Rational",1,4],"Pi"]} + "Pi"ℤ"#,
        ),
        (
            "atan(eˣ) = atan(x + 1) (then the Lambert class)",
            r#"["Equal",["Arctan",["Exp","x"]],["Arctan",["Add","x",1]]]"#,
            r#"{0}"#,
        ),
        (
            "(x² − 1)³ = (2x + 2)³",
            r#"["Equal",["Power",["Add",["Power","x",2],-1],3],["Power",["Add",["Multiply",2,"x"],2],3]]"#,
            r#"{-1, 3}"#,
        ),
        (
            "log(x² + 1) = log(2x)",
            r#"["Equal",["Ln",["Add",["Power","x",2],1]],["Ln",["Multiply",2,"x"]]]"#,
            r#"{1}"#,
        ),
        (
            "√(x + 3) = √(2x)",
            r#"["Equal",["Sqrt",["Add","x",3]],["Sqrt",["Multiply",2,"x"]]]"#,
            r#"{3}"#,
        ),
        (
            "sin²x = cos²x (U = ±V)",
            r#"["Equal",["Power",["Sin","x"],2],["Power",["Cos","x"],2]]"#,
            r#"{["Multiply",["Rational",1,4],"Pi"]} + ["Multiply",["Rational",1,2],"Pi"]ℤ"#,
        ),
    ]);
}

/// Certified ranges, split by exact sign.
#[test]
fn certified_ranges_split_by_exact_sign() {
    check(&[
        (
            "eˣ + sin x = −2 (range (1, ∞))",
            r#"["Equal",["Add",["Exp","x"],["Sin","x"]],-2]"#,
            r#"empty"#,
        ),
        (
            "eˣ + sin x > −1 (strict kernel bounds)",
            r#"["Greater",["Add",["Exp","x"],["Sin","x"]],-1]"#,
            r#"(-inf, +inf)"#,
        ),
        (
            "x² + cos x = −1",
            r#"["Equal",["Add",["Power","x",2],["Cos","x"]],-1]"#,
            r#"empty"#,
        ),
        (
            "atan x + eˣ ≥ −π/2 (a monotone tail with an exact limit)",
            r#"["GreaterEqual",["Add",["Arctan","x"],["Exp","x"]],["Multiply",["Rational",-1,2],"Pi"]]"#,
            r#"(-inf, +inf)"#,
        ),
        (
            "x ≥ 1 ∧ e^{x−1} + sin x + 2 > 0",
            r#"["And",["GreaterEqual","x",1],["Greater",["Add",["Exp",["Add","x",-1]],["Sin","x"],2],0]]"#,
            r#"[1, +inf)"#,
        ),
        (
            "(x² − 4)·(eˣ + 2 + sin x) > 0",
            r#"["Greater",["Multiply",["Add",["Power","x",2],-4],["Add",["Exp","x"],2,["Sin","x"]]],0]"#,
            r#"(-inf, -2) ∪ (2, +inf)"#,
        ),
        (
            "|x|·(eˣ + 2) = 0",
            r#"["Equal",["Multiply",["Abs","x"],["Add",["Exp","x"],2]],0]"#,
            r#"{0}"#,
        ),
        (
            "√x + √(x + 1) = ln 2",
            r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]]],["Ln",2]]"#,
            r#"empty"#,
        ),
    ]);
}

/// Monotone targets with exact candidates.
#[test]
fn monotone_targets_with_exact_candidates() {
    check(&[
        ("x + sin x = 0", r#"["Equal",["Add","x",["Sin","x"]],0]"#, r#"{0}"#),
        (
            "x + sin x > 0",
            r#"["Greater",["Add","x",["Sin","x"]],0]"#,
            r#"(0, +inf)"#,
        ),
        (
            "x³ + atan x = 0",
            r#"["Equal",["Add",["Power","x",3],["Arctan","x"]],0]"#,
            r#"{0}"#,
        ),
        (
            "(x − 1)·(x + sin x) ≥ 0",
            r#"["GreaterEqual",["Multiply",["Add","x",-1],["Add","x",["Sin","x"]]],0]"#,
            r#"(-inf, 0] ∪ [1, +inf)"#,
        ),
        (
            "sin|x| + x = 0",
            r#"["Equal",["Add",["Sin",["Abs","x"]],"x"],0]"#,
            r#"{0}"#,
        ),
        (
            "2ˣ + 3ˣ = 5",
            r#"["Equal",["Add",["Power",2,"x"],["Power",3,"x"]],5]"#,
            r#"{1}"#,
        ),
        (
            "eˣ + x = 1 (still the Lambert class)",
            r#"["Equal",["Add",["Exp","x"],"x"],1]"#,
            r#"{0}"#,
        ),
    ]);
}

/// Interval families through a monotone common argument.
#[test]
fn interval_families_through_a_monotone_common_argument() {
    check(&[
        (
            "sin(eˣ) > 1/2",
            r#"["Greater",["Sin",["Exp","x"]],["Rational",1,2]]"#,
            r#"⋃ (["Ln",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,6],"Pi"]]], ["Ln",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",5,6],"Pi"]]]) : k ≥ 0"#,
        ),
        (
            "sin √x ≥ 0",
            r#"["GreaterEqual",["Sin",["Sqrt","x"]],0]"#,
            r#"⋃ [["Multiply",4,["Power",["Multiply","Pi","k"],2]], ["Power",["Add",["Multiply",2,"Pi","k"],"Pi"],2]] : k ≥ 0"#,
        ),
        (
            "cos(ln x) < 0",
            r#"["Less",["Cos",["Ln","x"]],0]"#,
            r#"⋃ (["Exp",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,2],"Pi"]]], ["Exp",["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",3,2],"Pi"]]]) : k ∈ ℤ"#,
        ),
        (
            "sin(e^{−x}) > 0 (the member at the limit 0 maps to +∞)",
            r#"["Greater",["Sin",["Exp",["Negate","x"]]],0]"#,
            r#"⋃ (["Multiply",-1,["Ln",["Add",["Multiply",3,"Pi"],["Multiply",2,"Pi","k"]]]], ["Multiply",-1,["Ln",["Add",["Multiply",2,"Pi"],["Multiply",2,"Pi","k"]]]]) : k ≥ 0 ∪ (["Multiply",-1,["Ln","Pi"]], +inf)"#,
        ),
    ]);
}

/// sin x² > 0 is two families, and sin(x³) ≥ 1/2 one on each side of the turning point.
#[test]
fn families_on_each_side_of_a_turning_point() {
    let a = real(r#"["Greater",["Sin",["Power","x",2]],0]"#);
    assert_eq!(a.split(" ∪ ").count(), 2, "{a}");
    assert!(a.contains(": k ≥ 0"), "{a}");
    let b = real(r#"["GreaterEqual",["Sin",["Power","x",3]],["Rational",1,2]]"#);
    assert!(b.contains(": k ≤ 0"), "{b}");
    assert!(b.contains(": k ≥ 0"), "{b}");
}

/// Bounded regions are enumerated as finite intervals.
#[test]
fn bounded_regions_are_finite_intervals() {
    let r = run_in(
        r#"["And",["Greater",["Sin",["Exp","x"]],["Rational",1,2]],["LessEqual","x",3]]"#,
        Domain::Real,
    );
    let EquationOutcome::Solved {
        set: SolutionSet::Intervals { intervals, .. },
        ..
    } = &r.outcome
    else {
        panic!("{}", r.text);
    };
    assert_eq!(intervals.len(), 4, "{}", r.text);
    assert!(r.text.ends_with(", 3]"), "{}", r.text);
}

#[test]
fn routing() {
    check(&[
        (
            "eˣ + sin x > 0 (infinitely many boundary roots toward −∞)",
            r#"["Greater",["Add",["Exp","x"],["Sin","x"]],0]"#,
            r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
        ),
        (
            "x + sin x = 1 (a certified numeric root)",
            r#"["Equal",["Add","x",["Sin","x"]],1]"#,
            r#"{["IsolatedRoot",["Multiply",-1,["Add",-1,"ξ",["Sin","ξ"]]],["Rational",1,2],["Rational",3,4]]}"#,
        ),
        (
            "cos x = x (a certified numeric root)",
            r#"["Equal",["Cos","x"],"x"]"#,
            r#"{["IsolatedRoot",["Multiply",-1,["Add",["Cos","ξ"],["Multiply",-1,"ξ"]]],["Rational",1,2],["Rational",3,4]]}"#,
        ),
        (
            "x·sin x = 1",
            r#"["Equal",["Multiply","x",["Sin","x"]],1]"#,
            r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
        ),
        (
            "dependent radicals stay with slice 3",
            r#"["Equal",["Sqrt",["Add",["Power","x",2],["Multiply",2,"x"],1]],["Add","x",1]]"#,
            r#"incomplete-implementation: EQUATION-CONSTRAINTS1: dependent radicals (the elimination norm vanishes identically)"#,
        ),
    ]);
}
