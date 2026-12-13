// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the complex families: the TypeScript suite's cases and expected answers (`complex.test.ts`), each decided
//! over ℂ in z through the router, verified independently and described exactly; and the complex substrate's exact
//! zero test, folds, exact evaluation, principal logarithm and enclosures.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::Rational;
use crate::core::representation::enclosure::Bounds;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::log_zero::algebraic_log_is_zero;
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::Domain;
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{mj, read, run_for, store};

use super::rectangular::{complex_bounds, principal_log};

fn check(cases: &[(&str, &str, &str)]) {
    for (name, json, expected) in cases {
        assert_eq!(run_for(json, Domain::Complex, "z").text, *expected, "{name}");
    }
}

/// Complex exponential and logarithmic families (moved here from slice 2).
#[test]
fn exponential_and_logarithmic_families() {
    check(&[
        (
            "E1 over ℂ",
            r#"["Equal",["Add",["Exp",["Multiply",2,"z"]],["Multiply",-5,["Exp","z"]],6],0]"#,
            r#"{["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]] : k ∈ ℤ} ∪ {["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",3]] : k ∈ ℤ}"#,
        ),
        (
            "eᶻ = 1 ∧ z ≠ 0",
            r#"["And",["Equal",["Exp","z"],1],["NotEqual","z",0]]"#,
            r#"{["Multiply",2,"Pi","k","ImaginaryUnit"] : k ∈ ℤ, not-equal 0 "k"}"#,
        ),
        (
            "e^{2z} = 1 (minimal period πi)",
            r#"["Equal",["Exp",["Multiply",2,"z"]],1]"#,
            r#"{["Multiply","Pi","k","ImaginaryUnit"] : k ∈ ℤ}"#,
        ),
        (
            "e^{3z} = 1",
            r#"["Equal",["Exp",["Multiply",3,"z"]],1]"#,
            r#"{["Multiply",["Rational",2,3],"Pi","k","ImaginaryUnit"] : k ∈ ℤ}"#,
        ),
        (
            "(eᶻ)³ = 1",
            r#"["Equal",["Power",["Exp","z"],3],1]"#,
            r#"{["Multiply",["Rational",2,3],"Pi","k","ImaginaryUnit"] : k ∈ ℤ}"#,
        ),
        (
            "eᶻ = −1",
            r#"["Equal",["Exp","z"],-1]"#,
            r#"{["Add",["Multiply","Pi","ImaginaryUnit"],["Multiply",2,"Pi","k","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "eᶻ = 1 + i (canonical Log)",
            r#"["Equal",["Exp","z"],["Add",1,"ImaginaryUnit"]]"#,
            r#"{["Add",["Multiply",["Rational",1,2],["Ln",2]],["Multiply",["Rational",1,4],"Pi","ImaginaryUnit"],["Multiply",2,"Pi","k","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "e^{iz} = 1",
            r#"["Equal",["Exp",["Multiply","ImaginaryUnit","z"]],1]"#,
            r#"{["Multiply",2,"Pi","k"] : k ∈ ℤ}"#,
        ),
        (
            "e^{2z} = π·eᶻ",
            r#"["Equal",["Exp",["Multiply",2,"z"]],["Multiply","Pi",["Exp","z"]]]"#,
            r#"{["Add",["Ln","Pi"],["Multiply",2,"Pi","k","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        ("eᶻ = 0", r#"["Equal",["Exp","z"],0]"#, r#"empty"#),
        ("log z = 1", r#"["Equal",["Ln","z"],1]"#, r#"{["Exp",1]}"#),
        (
            "log z = 2πi (outside the principal strip)",
            r#"["Equal",["Ln","z"],["Multiply",2,"Pi","ImaginaryUnit"]]"#,
            r#"empty"#,
        ),
        (
            "log z = iπ (on the strip boundary)",
            r#"["Equal",["Ln","z"],["Multiply","Pi","ImaginaryUnit"]]"#,
            r#"{-1}"#,
        ),
        (
            "log z = 1 + i",
            r#"["Equal",["Ln","z"],["Add",1,"ImaginaryUnit"]]"#,
            r#"{["Exp",["Add",1,"ImaginaryUnit"]]}"#,
        ),
        (
            "log(z + 1) = 1",
            r#"["Equal",["Ln",["Add","z",1]],1]"#,
            r#"{["Add",-1,["Exp",1]]}"#,
        ),
        (
            "log² z − 3 log z + 2 = 0",
            r#"["Equal",["Add",["Power",["Ln","z"],2],["Multiply",-3,["Ln","z"]],2],0]"#,
            r#"{["Exp",1], ["Exp",2]}"#,
        ),
    ]);
}

/// Principal powers b^z = exp(z·Log b) (user decision).
#[test]
fn principal_powers() {
    check(&[
        (
            "2ᶻ = 3",
            r#"["Equal",["Power",2,"z"],3]"#,
            r#"{["Add",["Multiply",["Power",["Ln",2],-1],["Ln",3]],["Multiply",2,["Power",["Ln",2],-1],"Pi","k","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "(−1)ᶻ = 1",
            r#"["Equal",["Power",-1,"z"],1]"#,
            r#"{["Multiply",2,"k"] : k ∈ ℤ}"#,
        ),
    ]);
}

/// Complex trig through w = e^{iz}.
#[test]
fn trig_through_e_to_the_iz() {
    check(&[
        (
            "sin z = 2: π/2 − i·ln(2 ± √3) + 2πk",
            r#"["Equal",["Sin","z"],2]"#,
            r#"{["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,2],"Pi"],["Multiply",-1,["Ln",["Multiply",["Rational",1,2],["Add",4,["Power",12,["Rational",1,2]]]]],"ImaginaryUnit"]] : k ∈ ℤ} ∪ {["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,2],"Pi"],["Multiply",-1,["Ln",["Multiply",["Rational",1,2],["Add",4,["Multiply",-1,["Power",12,["Rational",1,2]]]]]],"ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "cos z = 0",
            r#"["Equal",["Cos","z"],0]"#,
            r#"{["Add",["Multiply","Pi","k"],["Multiply",["Rational",1,2],"Pi"]] : k ∈ ℤ}"#,
        ),
        (
            "tan z = 2",
            r#"["Equal",["Tan","z"],2]"#,
            r#"{["Add",["Multiply","Pi","k"],["Arctan",2]] : k ∈ ℤ}"#,
        ),
        (
            "tan z = i (the pole of w² + 1 is excluded)",
            r#"["Equal",["Tan","z"],"ImaginaryUnit"]"#,
            r#"empty"#,
        ),
        (
            "sin 2z = cos z (T5 over ℂ: only the real families)",
            r#"["Equal",["Sin",["Multiply",2,"z"]],["Cos","z"]]"#,
            r#"{["Add",["Multiply",["Rational",2,3],"Pi","k"],["Multiply",["Rational",1,6],"Pi"]] : k ∈ ℤ} ∪ {["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,2],"Pi"]] : k ∈ ℤ}"#,
        ),
        (
            "sin(z + 1) = 1/2",
            r#"["Equal",["Sin",["Add","z",1]],["Rational",1,2]]"#,
            r#"{["Add",-1,["Multiply",2,"Pi","k"],["Multiply",["Rational",1,6],"Pi"]] : k ∈ ℤ} ∪ {["Add",-1,["Multiply",2,"Pi","k"],["Multiply",["Rational",5,6],"Pi"]] : k ∈ ℤ}"#,
        ),
    ]);
}

/// Chains, conjunctions and exclusions.
#[test]
fn chains_conjunctions_and_exclusions() {
    check(&[
        (
            "e^{eᶻ} = 1: Log(2πik₁) + 2πik₂, k₁ ≠ 0",
            r#"["Equal",["Exp",["Exp","z"]],1]"#,
            r#"{["Add",["Multiply",2,"Pi","k2","ImaginaryUnit"],["Ln",["Multiply",2,"k1","Pi","ImaginaryUnit"]]] : k1, k2 ∈ ℤ, not-equal 0 "k1"}"#,
        ),
        (
            "e^{1/z} = 1: 1/(2πik), k ≠ 0",
            r#"["Equal",["Exp",["Divide",1,"z"]],1]"#,
            r#"{["Multiply",["Rational",1,2],["Power",["Multiply","Pi","k","ImaginaryUnit"],-1]] : k ∈ ℤ, not-equal 0 "k"}"#,
        ),
        (
            "e^{z²} = 2",
            r#"["Equal",["Exp",["Power","z",2]],2]"#,
            r#"{["Multiply",-1,["Power",["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]],["Rational",1,2]]] : k ∈ ℤ} ∪ {["Power",["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]],["Rational",1,2]] : k ∈ ℤ}"#,
        ),
        (
            "eᶻ = 1 ∧ sin z = 0 (non-parallel lattices)",
            r#"["And",["Equal",["Exp","z"],1],["Equal",["Sin","z"],0]]"#,
            r#"{0}"#,
        ),
        (
            "eᶻ = 1 ∧ z² = −4π²",
            r#"["And",["Equal",["Exp","z"],1],["Equal",["Power","z",2],["Multiply",-4,["Power","Pi",2]]]]"#,
            r#"{["Multiply",2,"Pi","ImaginaryUnit"], ["Multiply",-2,"Pi","ImaginaryUnit"]}"#,
        ),
        (
            "eᶻ = 1 ∧ e^{z/2} = −1 (a congruence)",
            r#"["And",["Equal",["Exp","z"],1],["Equal",["Exp",["Multiply",["Rational",1,2],"z"]],-1]]"#,
            r#"{["Add",["Multiply",4,"Pi","k","ImaginaryUnit"],["Multiply",2,"Pi","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "eᶻ = 1 ∧ e^{z/2} ≠ 1 (a sublattice removed)",
            r#"["And",["Equal",["Exp","z"],1],["NotEqual",["Exp",["Multiply",["Rational",1,2],"z"]],1]]"#,
            r#"{["Add",["Multiply",4,"Pi","k","ImaginaryUnit"],["Multiply",2,"Pi","ImaginaryUnit"]] : k ∈ ℤ}"#,
        ),
        (
            "E1 ∧ z ≠ ln 2 (one member removed)",
            r#"["And",["Equal",["Add",["Exp",["Multiply",2,"z"]],["Multiply",-5,["Exp","z"]],6],0],["NotEqual","z",["Ln",2]]]"#,
            r#"{["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]] : k ∈ ℤ, not-equal 0 "k"} ∪ {["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",3]] : k ∈ ℤ}"#,
        ),
        (
            "(eᶻ − 1)(z − 2) = 0",
            r#"["Equal",["Multiply",["Add",["Exp","z"],-1],["Add","z",-2]],0]"#,
            r#"{2} ∪ {["Multiply",2,"Pi","k","ImaginaryUnit"] : k ∈ ℤ}"#,
        ),
    ]);
}

/// Several principal logarithms (slice 5): exponentiate, then the exact Arg sum. Where TypeScript checks it, the first
/// point is the exact root of its minimal polynomial.
#[test]
fn several_principal_logarithms() {
    let cases: [(&str, &str, &str, Option<[i64; 3]>); 5] = [
        (
            "log z + log(z + 1) = 0: (√5 − 1)/2 (the other root fails the Arg sum)",
            r#"["Equal",["Add",["Ln","z"],["Ln",["Add","z",1]]],0]"#,
            r#"{≈0.618034}"#,
            Some([-1, 1, 1]),
        ),
        (
            "2·log z = log 4: {2} (−2 fails)",
            r#"["Equal",["Multiply",2,["Ln","z"]],["Ln",4]]"#,
            r#"{2}"#,
            None,
        ),
        (
            "log z − log(z − 1) = iπ/2: (1 − i)/2",
            r#"["Equal",["Subtract",["Ln","z"],["Ln",["Add","z",-1]]],["Multiply",["Rational",1,2],"Pi","ImaginaryUnit"]]"#,
            r#"{≈0.500000-0.500000i}"#,
            Some([1, -2, 2]),
        ),
        (
            "log z + log(z + 1) = iπ: only (−1 + i√3)/2",
            r#"["Equal",["Add",["Ln","z"],["Ln",["Add","z",1]]],["Multiply","Pi","ImaginaryUnit"]]"#,
            r#"{≈-0.500000+0.866025i}"#,
            Some([1, 1, 1]),
        ),
        (
            "log z + log(z + 1) + log(z + 2) = log 6: {1}",
            r#"["Equal",["Add",["Ln","z"],["Ln",["Add","z",1]],["Ln",["Add","z",2]]],["Ln",6]]"#,
            r#"{1}"#,
            None,
        ),
    ];
    for (name, json, expected, minimal) in cases {
        let r = run_for(json, Domain::Complex, "z");
        assert_eq!(r.text, expected, "{name}");
        if let (
            Some(minimal),
            EquationOutcome::Solved {
                set: SolutionSet::Finite { points, .. },
                ..
            },
        ) = (minimal, &r.outcome)
        {
            let PointValue::Algebraic { root, .. } = &points[0][0] else {
                panic!("{name}: not algebraic");
            };
            assert_eq!(root.poly(), minimal.map(BigInt::from).as_slice(), "{name}");
        }
    }
}

/// Routing over ℂ.
#[test]
fn routing_over_the_complex_numbers() {
    check(&[
        (
            "z·eᶻ = 1 (complex Lambert)",
            r#"["Equal",["Multiply","z",["Exp","z"]],1]"#,
            r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: the variable outside exponential or logarithmic kernels over ℂ (Lambert class)"#,
        ),
        (
            "√2·log z + log(z + 1) = 0 (an irrational coefficient)",
            r#"["Equal",["Add",["Multiply",["Sqrt",2],["Ln","z"]],["Ln",["Add","z",1]]],0]"#,
            r#"incomplete-implementation: EQUATION-PARAMETERS1: a non-rational multiple of a logarithm over ℂ"#,
        ),
        (
            "log z + z = 1 (the variable outside the logarithm)",
            r#"["Equal",["Add",["Ln","z"],"z"],1]"#,
            r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: the variable outside exponential or logarithmic kernels over ℂ (Lambert class)"#,
        ),
        (
            "eᶻ + sin z = 0 (frequencies 1 and i)",
            r#"["Equal",["Add",["Exp","z"],["Sin","z"]],0]"#,
            r#"incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: independent exponential generators"#,
        ),
        (
            "eᶻ ≠ 1 (complement of a family)",
            r#"["NotEqual",["Exp","z"],1]"#,
            r#"incomplete-implementation: EQUATION-RESULT-CONTRACT1: the complement of an infinite family over ℂ"#,
        ),
        (
            "|z| = 1",
            r#"["Equal",["Abs","z"],1]"#,
            r#"unsupported: absolute values and radicals of the target are decided over the reals only"#,
        ),
        (
            "√z = 1",
            r#"["Equal",["Sqrt","z"],1]"#,
            r#"unsupported: absolute values and radicals of the target are decided over the reals only"#,
        ),
        (
            "z² = −1 stays in slice 1",
            r#"["Equal",["Power","z",2],-1]"#,
            r#"{≈0.000000+1.000000i, ≈0.000000-1.000000i}"#,
        ),
    ]);
}

/// The exact zero test for logs of algebraic numbers: Σ cⱼ·ln αⱼ (+ a) decided exactly.
#[test]
fn exact_zero_test_for_logs_of_algebraic_numbers() {
    let mut s = store();
    let golden = r#"["Multiply",["Rational",1,2],["Add",["Sqrt",5],-1]]"#;
    let conjugate = r#"["Multiply",["Rational",1,2],["Add",["Sqrt",5],1]]"#;
    let mut zero = |json: &str| {
        let id = read(&mut s, json);
        algebraic_log_is_zero(&mut s, id).unwrap()
    };
    assert_eq!(
        zero(&format!(r#"["Add",["Ln",{golden}],["Ln",{conjugate}]]"#)),
        Some(true)
    );
    assert_eq!(
        zero(r#"["Add",["Ln",["Add",1,["Sqrt",2]]],["Ln",["Add",-1,["Sqrt",2]]]]"#),
        Some(true)
    );
    assert_eq!(zero(r#"["Add",["Ln",2],["Ln",["Sqrt",2]]]"#), Some(false));
    assert_eq!(
        zero(&format!(r#"["Add",["Ln",{golden}],["Ln",{conjugate}],1]"#)),
        Some(false)
    );
    let id = read(&mut s, &format!(r#"["Add",["Ln",{golden}],["Ln",{conjugate}]]"#));
    assert_eq!(real_sign(&mut s, id).unwrap(), 0);
}

/// The complex substrate folds exp(qπi), exp(c·log A) and (A·B)ⁿ for never-zero constants.
#[test]
fn complex_substrate_folds() {
    let mut s = store();
    let mut show = |json: &str| {
        let id = read(&mut s, json);
        mj(&mut s, id)
    };
    assert_eq!(show(r#"["Exp",["Multiply","Pi","ImaginaryUnit"]]"#), "-1");
    assert_eq!(
        show(r#"["Exp",["Multiply",["Rational",1,2],"Pi","ImaginaryUnit"]]"#),
        r#""ImaginaryUnit""#
    );
    assert_eq!(
        show(r#"["Exp",["Multiply",["Rational",1,3],"Pi","ImaginaryUnit"]]"#),
        show(r#"["Add",["Rational",1,2],["Multiply",["Rational",1,2],"ImaginaryUnit",["Sqrt",3]]]"#)
    );
    assert_eq!(
        show(r#"["Exp",["Add","z",["Multiply",4,"Pi","ImaginaryUnit"]]]"#),
        r#"["Exp","z"]"#
    );
    assert_eq!(show(r#"["Exp",["Multiply",2,["Ln","Pi"]]]"#), r#"["Power","Pi",2]"#);
    assert_eq!(
        show(r#"["Divide",["Multiply",2,"Pi","ImaginaryUnit"],["Multiply",2,"Pi","ImaginaryUnit"]]"#),
        "1"
    );
}

/// Exponentials of complex linear forms evaluate exactly.
#[test]
fn complex_substrate_evaluates_exactly() {
    let mut s = store();
    let mut exact = |json: &str| {
        let id = read(&mut s, json);
        match evaluate_exact(&mut s, id, EvaluationDomain::Complex).unwrap() {
            Evaluation::Exact(v) => Some(v),
            _ => None,
        }
    };
    let rational = |v: Option<ExactValue>| match v {
        Some(ExactValue::Rational(r)) => Some(r),
        _ => None,
    };
    let two = Rational {
        num: BigInt::from(2),
        den: BigInt::from(1),
    };
    let nought = Rational {
        num: BigInt::from(0),
        den: BigInt::from(1),
    };
    assert_eq!(
        rational(exact(
            r#"["Exp",["Add",["Ln",2],["Multiply",2,"Pi","ImaginaryUnit",3]]]"#
        )),
        Some(two)
    );
    // i·sinh(ln 2) = 3i/4.
    assert!(exact(r#"["Sin",["Multiply","ImaginaryUnit",["Ln",2]]]"#).is_some());
    assert_eq!(
        rational(exact(
            r#"["Add",["Sin",["Multiply","ImaginaryUnit",["Ln",2]]],["Multiply",["Rational",-3,4],"ImaginaryUnit"]]"#
        )),
        Some(nought)
    );
    assert!(exact(r#"["Exp",1]"#).is_none());
}

/// The canonical principal logarithm.
#[test]
fn complex_substrate_principal_logarithm() {
    let mut s = store();
    let mut log = |json: &str| {
        let id = read(&mut s, json);
        let l = principal_log(&mut s, id).unwrap().expect("a logarithm");
        mj(&mut s, l)
    };
    assert_eq!(log("-1"), r#"["Multiply","Pi","ImaginaryUnit"]"#);
    assert_eq!(
        log(r#"["Multiply",-2,"ImaginaryUnit"]"#),
        r#"["Add",["Multiply",["Rational",-1,2],"Pi","ImaginaryUnit"],["Ln",2]]"#
    );
    assert_eq!(
        log(r#"["Add",-1,"ImaginaryUnit"]"#),
        r#"["Add",["Multiply",["Rational",1,2],["Ln",2]],["Multiply",["Rational",3,4],"Pi","ImaginaryUnit"]]"#
    );
}

/// Whether `b` holds the reference decimal (rounded in its last digit, so within ten units of it) and is narrower
/// than a thousand units.
fn inside(b: &Bounds, digits: &str) -> bool {
    let negative = digits.starts_with('-');
    let (int, frac) = digits.trim_start_matches('-').split_once('.').unwrap_or((digits, ""));
    let scale = BigInt::from(10).pow(frac.len() as u64);
    let mut v: BigInt = format!("{int}{frac}").parse().unwrap();
    if negative {
        v = -v;
    }
    let err = BigInt::from(10);
    let (lo, hi) = (&b.lo, &b.hi);
    &lo.num * &scale <= (&v + &err) * &lo.den
        && (&v - &err) * &hi.den <= &hi.num * &scale
        && (&hi.num * &lo.den - &lo.num * &hi.den) * &scale < BigInt::from(1000) * &lo.den * &hi.den
}

/// Complex closed forms are enclosed (mpmath, 40 digits).
#[test]
fn complex_substrate_encloses_closed_forms() {
    let cases = [
        (
            r#"["Exp",["Add",1,"ImaginaryUnit"]]"#,
            "1.468693939915885157138967597326604261327",
            "2.287355287178842391208171906700501808956",
        ),
        (
            r#"["Ln",["Add",1,"ImaginaryUnit"]]"#,
            "0.3465735902799726547086160607290882840378",
            "0.7853981633974483096156608458198757210493",
        ),
        (
            r#"["Sin",["Add",1,["Multiply",2,"ImaginaryUnit"]]]"#,
            "3.165778513216168146740734617191905538379",
            "1.959601041421605897070352049989358278436",
        ),
        (
            r#"["Cos",["Add",2,["Multiply",-1,"ImaginaryUnit"]]]"#,
            "-0.6421481247155199648448006869622787894704",
            "1.068607421382778339597440033783951588665",
        ),
        (
            r#"["Ln",["Add",-3,["Multiply",4,"ImaginaryUnit"]]]"#,
            "1.609437912434100374600759333226187639526",
            "2.21429743558818100603413092035707408014",
        ),
        (
            r#"["Sqrt",["Add",["Ln",2],["Multiply",2,"Pi","ImaginaryUnit"]]]"#,
            "1.872758673921874827938784793219918126283",
            "1.677521347163628132444662947221465633944",
        ),
    ];
    let mut s = store();
    for (json, re, im) in cases {
        let id = read(&mut s, json);
        let (bre, bim) = complex_bounds(&mut s, id, 192).unwrap().expect(json);
        assert!(inside(&bre, re), "{json}: the real part");
        assert!(inside(&bim, im), "{json}: the imaginary part");
    }
}
