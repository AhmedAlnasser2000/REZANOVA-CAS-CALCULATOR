// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the closed-form verifier: the TypeScript suite's tampering and resource cases (`generators/verify.test.ts`).
//! TypeScript's wire round trip has no Rust counterpart (Rust replays through the document, which the response vectors
//! check), and the Rust context has no cancellation hook (a worker is terminated instead).

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::{ExpressionStore, Func};
use crate::core::representation::relation::{Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{problem_in, store};

const E1: &str = r#"["Equal",["Add",["Exp",["Multiply",2,"x"]],["Multiply",-5,["Exp","x"]],6],0]"#;

/// The store, the problem and its outcome, decided through the router.
fn setup(json: &str, mut s: ExpressionStore) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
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

/// Perturbed closed forms and wrong Lambert branches are rejected.
#[test]
fn rejects_perturbed_closed_forms_and_wrong_lambert_branches() {
    let (mut s, problem, outcome) = setup(E1, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Finite { variables, points } = set else {
        panic!("finite");
    };
    let five = s.integer(5).unwrap();
    let ln5 = PointValue::Expression(s.log(five).unwrap());
    let with = |points: Vec<Vec<PointValue>>| EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: variables.clone(),
            points,
        },
        proof: proof.clone(),
    };
    rejects(
        &mut s,
        &problem,
        &with(vec![points[0].clone(), vec![ln5]]),
        &["a point of the answer does not satisfy the rows"],
    );
    rejects(&mut s, &problem, &with(vec![points[0].clone()]), &["differs"]);
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Empty { proof: proof.clone() },
        &["claimed empty"],
    );

    // W₋₁(1) is not a real number: rejected.
    let (mut w, problem, outcome) = setup(r#"["Equal",["Multiply","x",["Exp","x"]],1]"#, store());
    let (_, proof) = solved(&outcome);
    let one = w.integer(1).unwrap();
    let branch = PointValue::Expression(w.apply(Func::Lambertwm1, one).unwrap());
    let forged = EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: vec!["x".into()],
            points: vec![vec![branch]],
        },
        proof,
    };
    assert!(verify_equation_outcome(&mut w, &problem, &forged).is_err());
}

/// Wrong interval endpoints and closedness are rejected.
#[test]
fn rejects_wrong_interval_endpoints_and_closedness() {
    let (mut s, problem, outcome) = setup(r#"["Greater",["Exp","x"],2]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { variables, intervals } = set else {
        panic!("intervals");
    };
    let with = |i: Interval| EquationOutcome::Solved {
        set: SolutionSet::Intervals {
            variables: variables.clone(),
            intervals: vec![i],
        },
        proof: proof.clone(),
    };
    let three = s.integer(3).unwrap();
    let moved = Interval {
        lo: Endpoint::Value(PointValue::Expression(s.log(three).unwrap())),
        ..intervals[0].clone()
    };
    rejects(&mut s, &problem, &with(moved), &["differs"]);
    let closed = Interval {
        lo_closed: true,
        ..intervals[0].clone()
    };
    rejects(
        &mut s,
        &problem,
        &with(closed),
        &["an end of the answer does not satisfy the rows"],
    );
}

/// A log without its domain step, a tampered measure and a foreign proof are rejected.
#[test]
fn rejects_a_missing_domain_step_a_tampered_measure_and_a_foreign_proof() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Add",["Ln","x"],["Ln",["Add","x",1]]],["Ln",6]]"#, store());
    let (set, proof) = solved(&outcome);
    assert_eq!(proof.records[0].rule, "log-domain");
    let mut dropped = proof.clone();
    dropped.records.remove(0);
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved {
            set: set.clone(),
            proof: dropped,
        },
        &["discontinuity"],
    );
    let mut measured = proof.clone();
    measured.records[0].measure.after = vec![measured.records[0].measure.before[0].clone()];
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved { set, proof: measured },
        &["did not decrease", "rejected its step"],
    );
    let x = s.symbol("x").unwrap();
    let (lhs, rhs) = (s.exp(x).unwrap(), s.integer(7).unwrap());
    let other = relation_problem(
        &mut s,
        ProblemInput::new(Domain::Real, vec![Relation { op: Op::Eq, lhs, rhs }], vec!["x".into()]),
    )
    .unwrap();
    rejects(&mut s, &other, &outcome, &["does not start from the problem"]);
}

/// A typed work stop, never a partial answer. Rust counts work in its own units, so the tiny budget differs from
/// TypeScript's 40,000.
#[test]
fn reports_typed_work_stops_never_partial_answers() {
    let (_, _, outcome) = setup(E1, ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)));
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
    let (_, _, outcome) = setup(E1, store());
    assert_eq!(outcome.kind(), "solved");
}

/// An interval where the relation fails is rejected by the independent evidence, before anything is re-derived: with
/// open ends, only its sample can show it. eˣ > 2 claimed on (−∞, ln 2) fails at the sample by a certified sign. (The
/// set comparison would reject it too, so this pins the evidence's own sample check; not a TypeScript case.)
#[test]
fn rejects_an_interval_by_its_sample_before_re_deriving() {
    let (mut s, problem, outcome) = setup(r#"["Greater",["Exp","x"],2]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { variables, intervals } = set else {
        panic!("intervals");
    };
    let below = Interval {
        lo: Endpoint::Infinity(-1),
        hi: intervals[0].lo.clone(),
        lo_closed: false,
        hi_closed: false,
    };
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved {
            set: SolutionSet::Intervals {
                variables,
                intervals: vec![below],
            },
            proof,
        },
        &["a value inside the answer does not satisfy the rows"],
    );
}

/// W1a: a sample between equal ends is refused at once (it used to refine until the work limit), and a claimed
/// empty interval is rejected.
#[test]
fn equal_ends_are_refused_at_once() {
    let mut s = store();
    let zero = s.integer(0).unwrap();
    let e = crate::core::generators::samples::rational_between(&mut s, zero, zero).expect_err("equal ends");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    let other_zero = s.integer(0).unwrap();
    assert!(crate::core::generators::samples::rational_between(&mut s, zero, other_zero).is_err());

    let (mut s, problem, outcome) = setup(
        r#"["Equal",["Abs",["Add","x",["Multiply",-1,["Abs",["Add","x",-1]]]]],1]"#,
        store(),
    );
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { variables, intervals } = set else {
        panic!("intervals");
    };
    assert_eq!(intervals.len(), 2, "[0, 0] and [1, ∞)");
    let mut open = intervals.clone();
    open[0].hi_closed = false;
    let tampered = EquationOutcome::Solved {
        set: SolutionSet::Intervals {
            variables,
            intervals: open,
        },
        proof,
    };
    // Normalization refuses it first (the verifier's own check is a second line).
    let e = verify_equation_outcome(&mut s, &problem, &tampered).expect_err("an empty interval is accepted");
    assert!(e.reason.contains("empty or reversed interval"), "{e:?}");
}
