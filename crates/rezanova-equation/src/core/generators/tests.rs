// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the closed-form route: the TypeScript suite's cases and expected answers (`generators.test.ts`), each
//! decided through the router, verified independently and described exactly.

use crate::core::test_support::{complex, real};

fn check(cases: &[(&str, &str, &str)], decide: fn(&str) -> String) {
    for (name, json, expected) in cases {
        assert_eq!(decide(json), *expected, "{name}");
    }
}

/// Baseline corpus E1–E9 (exact; the old engine refused E1 and gave decimals for E2–E8).
#[test]
fn baseline_corpus() {
    check(
        &[
            (
                "E1 e^{2x} − 5eˣ + 6 = 0",
                r#"["Equal",["Add",["Exp",["Multiply",2,"x"]],["Multiply",-5,["Exp","x"]],6],0]"#,
                r#"{["Ln",2], ["Ln",3]}"#,
            ),
            (
                "E2 e^{4x} − 5e^{2x} + 4 = 0",
                r#"["Equal",["Add",["Exp",["Multiply",4,"x"]],["Multiply",-5,["Exp",["Multiply",2,"x"]]],4],0]"#,
                r#"{0, ["Ln",2]}"#,
            ),
            (
                "E3 e^{x/2} + eˣ = 6",
                r#"["Equal",["Add",["Exp",["Divide","x",2]],["Exp","x"]],6]"#,
                r#"{["Multiply",2,["Ln",2]]}"#,
            ),
            (
                "E4 e^{3x} − 4e^{2x} + 5eˣ − 2 = 0",
                r#"["Equal",["Add",["Exp",["Multiply",3,"x"]],["Multiply",-4,["Exp",["Multiply",2,"x"]]],["Multiply",5,["Exp","x"]],-2],0]"#,
                r#"{0, ["Ln",2]}"#,
            ),
            (
                "E5 2ˣ + 4ˣ = 6",
                r#"["Equal",["Add",["Power",2,"x"],["Power",4,"x"]],6]"#,
                r#"{1}"#,
            ),
            (
                "E6 (ln x)³ − 6(ln x)² + 11 ln x − 6 = 0",
                r#"["Equal",["Add",["Power",["Ln","x"],3],["Multiply",-6,["Power",["Ln","x"],2]],["Multiply",11,["Ln","x"]],-6],0]"#,
                r#"{["Exp",1], ["Exp",2], ["Exp",3]}"#,
            ),
            (
                "E7 (ln x)⁶ − 5(ln x)³ + 4 = 0",
                r#"["Equal",["Add",["Power",["Ln","x"],6],["Multiply",-5,["Power",["Ln","x"],3]],4],0]"#,
                r#"{["Exp",1], ["Exp",["RootOf",["List",-4,0,0,1],0]]}"#,
            ),
            (
                "E8 x·eˣ = 1",
                r#"["Equal",["Multiply","x",["Exp","x"]],1]"#,
                r#"{["LambertW",1]}"#,
            ),
            ("E9 eˣ = −3", r#"["Equal",["Exp","x"],-3]"#, r#"empty"#),
        ],
        real,
    );
}

/// Nested chains: C6 and C7 give the identical canonical answer e^{e^e}; a depth-25 chain is solved by the same code.
#[test]
fn nested_chains() {
    check(
        &[
            (
                "C6",
                r#"["Equal",["Ln",["Ln",["Ln","x"]]],1]"#,
                r#"{["Exp",["Exp",["Exp",1]]]}"#,
            ),
            (
                "C7",
                r#"["Equal",["Ln",["Ln",["Ln",["Ln","x"]]]],0]"#,
                r#"{["Exp",["Exp",["Exp",1]]]}"#,
            ),
            (
                "depth-25 ln(1+…)",
                r#"["Equal",["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,["Ln",["Add",1,"x"]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]],0]"#,
                r#"{0}"#,
            ),
            (
                "depth-25 mixed",
                r#"["Equal",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp",["Ln",["Exp","x"]]]]]]]]]]]]]]]]]]]]]]]]],["Exp",1]]"#,
                r#"{1}"#,
            ),
        ],
        real,
    );
}

/// Equivalent forms converge: lattice and logarithm canonical forms.
#[test]
fn equivalent_forms_converge() {
    check(
        &[
            ("4ˣ = 8", r#"["Equal",["Power",4,"x"],8]"#, r#"{3/2}"#),
            (
                "2^{2x} = 8",
                r#"["Equal",["Power",2,["Multiply",2,"x"]],8]"#,
                r#"{3/2}"#,
            ),
            (
                "e^{2x} = 4",
                r#"["Equal",["Exp",["Multiply",2,"x"]],4]"#,
                r#"{["Ln",2]}"#,
            ),
            ("eˣ = 2", r#"["Equal",["Exp","x"],2]"#, r#"{["Ln",2]}"#),
            ("(eˣ)² = 4", r#"["Equal",["Power",["Exp","x"],2],4]"#, r#"{["Ln",2]}"#),
            ("log₂ x = 3", r#"["Equal",["Log","x",2],3]"#, r#"{8}"#),
            (
                "e^{x + ln 2} = 6",
                r#"["Equal",["Exp",["Add","x",["Ln",2]]],6]"#,
                r#"{["Ln",3]}"#,
            ),
        ],
        real,
    );
    assert_eq!(
        real(r#"["Equal",["Exp","x"],2]"#),
        real(r#"["Equal",["Power",["Exp","x"],2],4]"#)
    );
}

#[test]
fn logarithms() {
    check(
        &[
            (
                "ln x + ln(x+1) = ln 6 (−3 excluded by the domain)",
                r#"["Equal",["Add",["Ln","x"],["Ln",["Add","x",1]]],["Ln",6]]"#,
                r#"{2}"#,
            ),
            (
                "ln(x²) = 2",
                r#"["Equal",["Ln",["Power","x",2]],2]"#,
                r#"{["Multiply",-1,["Exp",1]], ["Exp",1]}"#,
            ),
            (
                "ln(x²+1) = 1 → ±√(e−1)",
                r#"["Equal",["Ln",["Add",["Power","x",2],1]],1]"#,
                r#"{["Multiply",-1,["Power",["Multiply",-1,["Add",1,["Multiply",-1,["Exp",1]]]],["Rational",1,2]]], ["Power",["Multiply",-1,["Add",1,["Multiply",-1,["Exp",1]]]],["Rational",1,2]]}"#,
            ),
            ("log₂ x = 3", r#"["Equal",["Log","x",2],3]"#, r#"{8}"#),
            ("ln(x − 1) = 0", r#"["Equal",["Ln",["Subtract","x",1]],0]"#, r#"{2}"#),
            (
                "ln x = −ln x",
                r#"["Equal",["Ln","x"],["Negate",["Ln","x"]]]"#,
                r#"{1}"#,
            ),
            (
                "ln(x) − ln(x²) = 1",
                r#"["Equal",["Subtract",["Ln","x"],["Ln",["Power","x",2]]],1]"#,
                r#"{["Exp",-1]}"#,
            ),
        ],
        real,
    );
}

/// Transcendental coefficients: shifts absorbed; otherwise degree 1.
#[test]
fn transcendental_coefficients() {
    check(
        &[
            (
                "e^{x+1} + eˣ = 3",
                r#"["Equal",["Add",["Exp",["Add","x",1]],["Exp","x"]],3]"#,
                r#"{["Ln",["Multiply",3,["Power",["Add",1,["Exp",1]],-1]]]}"#,
            ),
            (
                "e^{2x+2} − 3e^{x+1} + 2 = 0",
                r#"["Equal",["Add",["Exp",["Add",["Multiply",2,"x"],2]],["Multiply",-3,["Exp",["Add","x",1]]],2],0]"#,
                r#"{-1, ["Add",-1,["Ln",2]]}"#,
            ),
        ],
        real,
    );
}

/// Lambert W: real branches, exact simplification.
#[test]
fn lambert_w() {
    check(
        &[
            (
                "x·eˣ = −1/(2e): both branches",
                r#"["Equal",["Multiply","x",["Exp","x"]],["Divide",-1,["Multiply",2,"ExponentialE"]]]"#,
                r#"{["LambertW",["Multiply",["Rational",-1,2],["Exp",-1]],-1], ["LambertW",["Multiply",["Rational",-1,2],["Exp",-1]]]}"#,
            ),
            (
                "x·eˣ = −1/e: the double root",
                r#"["Equal",["Multiply","x",["Exp","x"]],["Negate",["Exp",-1]]]"#,
                r#"{-1}"#,
            ),
            (
                "x·eˣ = −1: none (below −1/e)",
                r#"["Equal",["Multiply","x",["Exp","x"]],-1]"#,
                r#"empty"#,
            ),
            (
                "2ˣ = x + 1: exactly {0, 1}",
                r#"["Equal",["Power",2,"x"],["Add","x",1]]"#,
                r#"{0, 1}"#,
            ),
            (
                "x·ln x = 2·ln 2",
                r#"["Equal",["Multiply","x",["Ln","x"]],["Multiply",2,["Ln",2]]]"#,
                r#"{2}"#,
            ),
            ("x^x = 27", r#"["Equal",["Power","x","x"],27]"#, r#"{3}"#),
            (
                "ln x = x − 1 (tangency)",
                r#"["Equal",["Ln","x"],["Subtract","x",1]]"#,
                r#"{1}"#,
            ),
            (
                "(x+1)·e^{x+1} = e",
                r#"["Equal",["Multiply",["Add","x",1],["Exp",["Add","x",1]]],"ExponentialE"]"#,
                r#"{0}"#,
            ),
            (
                "x²·eˣ = 1: real square roots, then W",
                r#"["Equal",["Multiply",["Power","x",2],["Exp","x"]],1]"#,
                r#"{["Multiply",2,["LambertW",["Rational",1,2]]]}"#,
            ),
        ],
        real,
    );
}

#[test]
fn inequalities_and_conjunctions() {
    check(
        &[
            ("eˣ > 2", r#"["Greater",["Exp","x"],2]"#, r#"(["Ln",2], +inf)"#),
            ("ln x ≤ 1", r#"["LessEqual",["Ln","x"],1]"#, r#"(0, ["Exp",1]]"#),
            (
                "2ˣ + 4ˣ < 6",
                r#"["Less",["Add",["Power",2,"x"],["Power",4,"x"]],6]"#,
                r#"(-inf, 1)"#,
            ),
            (
                "x·eˣ < 1",
                r#"["Less",["Multiply","x",["Exp","x"]],1]"#,
                r#"(-inf, ["LambertW",1])"#,
            ),
            (
                "ln(ln x) > 0",
                r#"["Greater",["Ln",["Ln","x"]],0]"#,
                r#"(["Exp",1], +inf)"#,
            ),
            (
                "eˣ = 2 ∧ x > 0",
                r#"["And",["Equal",["Exp","x"],2],["Greater","x",0]]"#,
                r#"{["Ln",2]}"#,
            ),
            (
                "eˣ ≥ x + 1 (everywhere)",
                r#"["GreaterEqual",["Exp","x"],["Add","x",1]]"#,
                r#"(-inf, +inf)"#,
            ),
            (
                "eˣ > x + 1",
                r#"["Greater",["Exp","x"],["Add","x",1]]"#,
                r#"(-inf, 0) ∪ (0, +inf)"#,
            ),
            ("ln x ≠ 0", r#"["NotEqual",["Ln","x"],0]"#, r#"(0, 1) ∪ (1, +inf)"#),
        ],
        real,
    );
}

/// Routing to the gates that own a problem. TypeScript's case with a parameter (`eˣ + a·x = 1`) takes the parametric
/// route, ported in PORT4.
#[test]
fn routing_to_the_gates_that_own_a_problem() {
    check(
        &[
            (
                "2ˣ + 3ˣ = 6",
                r#"["Equal",["Add",["Power",2,"x"],["Power",3,"x"]],6]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",-6,["Exp",["Multiply","ξ",["Ln",3]]],["Exp",["Multiply","ξ",["Ln",2]]]]],["Rational",9,8],["Rational",5,4]]}"#,
            ),
            (
                "eˣ + ln x = 1",
                r#"["Equal",["Add",["Exp","x"],["Ln","x"]],1]"#,
                r#"{["IsolatedRoot",["Add",1,["Multiply",-1,["Add",["Ln","ξ"],["Exp","ξ"]]]],["Rational",65,128],["Rational",33,64]]}"#,
            ),
            (
                "e^{2x} + eˣ = e",
                r#"["Equal",["Add",["Exp",["Multiply",2,"x"]],["Exp","x"]],"ExponentialE"]"#,
                r#"incomplete-implementation: EQUATION-PARAMETERS1: degree-2 equation with transcendental coefficients"#,
            ),
            (
                "ln(x³ + x) = 1",
                r#"["Equal",["Ln",["Add",["Power","x",3],"x"]],1]"#,
                r#"incomplete-implementation: EQUATION-PARAMETERS1: degree-3 equation with transcendental coefficients"#,
            ),
            (
                "√x + eˣ = 3",
                r#"["Equal",["Add",["Sqrt","x"],["Exp","x"]],3]"#,
                r#"{["IsolatedRoot",["Multiply",-1,["Add",-3,["Power","ξ",["Rational",1,2]],["Exp","ξ"]]],["Rational",3,4],["Rational",7,8]]}"#,
            ),
            (
                "eˣ + sin x = 0",
                r#"["Equal",["Add",["Exp","x"],["Sin","x"]],0]"#,
                r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"#,
            ),
            (
                "x² = 2 (slice 1)",
                r#"["Equal",["Power","x",2],2]"#,
                r#"{≈-1.414214, ≈1.414214}"#,
            ),
        ],
        real,
    );
    check(
        &[(
            "eˣ = 2 over ℂ",
            r#"["Equal",["Exp","x"],2]"#,
            r#"{["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]] : k ∈ ℤ}"#,
        )],
        complex,
    );
}
