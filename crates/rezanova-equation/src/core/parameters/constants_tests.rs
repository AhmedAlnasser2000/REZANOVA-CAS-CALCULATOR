// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the constants route: the TypeScript suite's cases and expected answers (`parameters/constants.test.ts`),
//! with mpmath's reference digits (polyroots at 30 digits). TypeScript's wire round trip has no Rust counterpart (Rust
//! replays through the document, which the response vectors check), and the Rust context has no cancellation hook.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, r_subtract, rational};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{describe, problem_in, run_in, store};

use super::constants::{ConstantAlgebra, Root, constant_form};
use super::mpoly::coefficients_in;
use super::specialize::parametric_atoms;

const CUBIC: &str = r#"["Add",["Multiply","Pi",["Power","x",3]],"x",["Negate","ExponentialE"]]"#;
const QUINTIC: &str = r#"["Equal",["Add",["Power","x",5],["Multiply",-1,"Pi","x"],1],0]"#;
const CUBIC_ORDER: &str = r#"["Less",["Subtract",["Power","x",3],["Multiply","Pi","x"]],0]"#;

fn setup(json: &str, domain: Domain, mut s: ExpressionStore) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let problem = problem_in(&mut s, json, domain, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    (s, problem, outcome)
}

fn solved(o: &EquationOutcome) -> (SolutionSet, Box<ProofLog>) {
    let EquationOutcome::Solved { set, proof } = o else {
        panic!("{}", o.kind());
    };
    (set.clone(), proof.clone())
}

fn rejects(s: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome, reasons: &[&str]) {
    let e = verify_equation_outcome(s, problem, outcome).expect_err("the verifier accepts a tampered outcome");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(
        reasons.iter().any(|r| e.reason.contains(r)),
        "{} names none of {reasons:?}",
        e.reason
    );
}

/// A root value refined to width 10⁻⁸ and printed to 7 decimals (exact, by the same Sturm algebra).
fn digits(s: &mut ExpressionStore, v: &PointValue) -> String {
    let PointValue::Root(v) = v else {
        panic!("not a root");
    };
    let (Some(lo), Some(hi)) = (v.lo.clone(), v.hi.clone()) else {
        panic!("a root without bounds");
    };
    let nought = s.integer(0).unwrap();
    let own = relation_problem(
        s,
        ProblemInput::new(
            Domain::Real,
            vec![Relation {
                op: Op::Eq,
                lhs: v.poly,
                rhs: nought,
            }],
            vec!["x".into()],
        ),
    )
    .unwrap();
    let form = constant_form(s, &own).unwrap();
    let (_, atoms) = parametric_atoms(s, &form.problem).unwrap().expect("polynomial");
    let mut alg = ConstantAlgebra::new(form.back.clone());
    let poly = alg.square_free(s, &coefficients_in(&atoms[0].poly, 0)).unwrap();
    let mut r = Root {
        poly,
        lo,
        hi,
        exact: None,
    };
    let width = rational(&mut s.ctx, BigInt::from(1), BigInt::from(100_000_000)).unwrap();
    while r.exact.is_none() {
        let w = r_subtract(&mut s.ctx, &r.hi, &r.lo).unwrap();
        if r_compare(&mut s.ctx, &w, &width).unwrap() != Ordering::Greater {
            break;
        }
        r = alg.refine(s, &r).unwrap();
    }
    let mid = r.exact.clone().unwrap_or(r.lo.clone());
    let scaled = (&mid.num * &BigInt::from(1_000_000_000)).div_rem_trunc(&mid.den).0;
    let value = scaled.to_i64().expect("a small value") as f64 / 1e9;
    format!("{value:.7}")
}

fn finite_points(set: &SolutionSet) -> Vec<Vec<PointValue>> {
    let SolutionSet::Finite { points, .. } = set else {
        panic!("{}", set.kind());
    };
    points.clone()
}

/// π·x³ + x − e = 0 has one real root 0.8421191….
#[test]
fn a_cubic_with_constant_coefficients_has_one_real_root() {
    let mut r = run_in(&format!(r#"["Equal",{CUBIC},0]"#), Domain::Real);
    let (set, _) = solved(&r.outcome);
    let points = finite_points(&set);
    assert_eq!(points.len(), 1);
    assert!(r.text.starts_with("{root1("), "{}", r.text);
    assert_eq!(digits(&mut r.store, &points[0][0]), "0.8421191");
}

/// x⁵ − π·x + 1 = 0 has three real roots.
#[test]
fn a_quintic_with_constant_coefficients_has_three_real_roots() {
    let mut r = run_in(QUINTIC, Domain::Real);
    let (set, _) = solved(&r.outcome);
    let got: Vec<String> = finite_points(&set)
        .iter()
        .map(|p| digits(&mut r.store, &p[0]))
        .collect();
    assert_eq!(got, ["-1.4012416", "0.3193674", "1.2358080"]);
}

/// x³ − π·x < 0 keeps the exact root 0 between two isolated roots.
#[test]
fn an_order_keeps_the_exact_root_between_isolated_roots() {
    let t = run_in(CUBIC_ORDER, Domain::Real).text;
    assert!(t.starts_with("(-inf, root1("), "{t}");
    assert!(t.contains(")) ∪ (0, root3("), "{t}");
    assert!(t.ends_with("))"), "{t}");
}

/// Degree ≤ 2 gives radical closed forms, also in conjunctions.
#[test]
fn degree_two_gives_radical_closed_forms() {
    let real = |json: &str| run_in(json, Domain::Real).text;
    assert_eq!(
        real(r#"["Equal",["Power","x",2],"Pi"]"#),
        r#"{["Multiply",-1,["Power","Pi",["Rational",1,2]]], ["Power","Pi",["Rational",1,2]]}"#
    );
    assert_eq!(real(r#"["Equal",["Multiply","Pi","x"],1]"#), r#"{["Power","Pi",-1]}"#);
    assert_eq!(
        real(r#"["And",["Less",["Power","x",2],"Pi"],["Greater","x",1]]"#),
        r#"(1, ["Power","Pi",["Rational",1,2]])"#
    );
    assert_eq!(real(r#"["Less",["Power","x",2],["Multiply",-1,"Pi"]]"#), "empty");
}

/// Over ℂ, π·x³ + x − e = 0 is the root set of its polynomial.
#[test]
fn over_the_complex_numbers_a_cubic_is_a_root_set() {
    let r = run_in(&format!(r#"["Equal",{CUBIC},0]"#), Domain::Complex);
    assert_eq!(solved(&r.outcome).0.kind(), "root-set");
}

/// Kernel levels of degree ≥ 3 and complex conjunctions stay refused (follow-up ledger).
#[test]
fn keeps_high_kernel_levels_and_complex_conjunctions_refused() {
    let (mut k, _, outcome) = setup(
        r#"["Equal",["Add",["Exp",["Multiply",3,"x"]],["Multiply","Pi",["Exp","x"]]],"ExponentialE"]"#,
        Domain::Real,
        store(),
    );
    assert!(describe(&mut k, &outcome).contains(
        "incomplete-implementation: EQUATION-PARAMETERS1: degree-3 equation with transcendental coefficients"
    ));
    let (mut c, _, outcome) = setup(
        &format!(r#"["And",["Equal",{CUBIC},0],["NotEqual","x",1]]"#),
        Domain::Complex,
        store(),
    );
    let text = describe(&mut c, &outcome);
    assert!(
        text.starts_with("incomplete-implementation: EQUATION-PARAMETERS1: ") && text.contains("follow-up ledger"),
        "{text}"
    );
}

/// Shifted bounds, a wrong index and a widened interval are rejected.
#[test]
fn rejects_shifted_bounds_a_wrong_index_and_a_widened_interval() {
    let (mut p, problem, outcome) = setup(QUINTIC, Domain::Real, store());
    let (set, proof) = solved(&outcome);
    let points = finite_points(&set);
    let swap = |i: usize, v: PointValue| EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: vec!["x".into()],
            points: points
                .iter()
                .enumerate()
                .map(|(j, q)| if j == i { vec![v.clone()] } else { q.clone() })
                .collect(),
        },
        proof: proof.clone(),
    };
    let PointValue::Root(first) = &points[0][0] else {
        panic!("a root");
    };
    let mut shifted = (**first).clone();
    shifted.lo = Some(Rational::integer(BigInt::from(-1)));
    shifted.hi = Some(Rational::integer(BigInt::from(0)));
    rejects(
        &mut p,
        &problem,
        &swap(0, PointValue::Root(Box::new(shifted))),
        &["isolate", "disagree"],
    );
    let mut index = (**first).clone();
    index.index = 2;
    rejects(
        &mut p,
        &problem,
        &swap(0, PointValue::Root(Box::new(index))),
        &["isolate", "disagree"],
    );

    let (mut q, problem, outcome) = setup(CUBIC_ORDER, Domain::Real, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { variables, intervals } = set else {
        panic!("intervals");
    };
    let mut widened = intervals[1].clone();
    widened.lo = Endpoint::Infinity(-1);
    rejects(
        &mut q,
        &problem,
        &EquationOutcome::Solved {
            set: SolutionSet::Intervals {
                variables,
                intervals: vec![widened],
            },
            proof,
        },
        &["disagree"],
    );
}

/// A typed work stop (Rust's tiny budget is in its own units).
#[test]
fn reports_typed_work_stops() {
    let (_, _, outcome) = setup(
        QUINTIC,
        Domain::Real,
        ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)),
    );
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
}
