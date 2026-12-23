// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the absolute-value and radical answers' verifier: the TypeScript suite's tampering and resource cases
//! (`constraints/verify.test.ts`). TypeScript's wire round trip has no Rust counterpart (Rust replays through the
//! document, which the response vectors check), and the Rust context has no cancellation hook.

use crate::core::algebra::rational::Rational;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{describe, problem_in, store};

const S1: &str = r#"["Equal",["Sqrt",["Add","x",1]],["Add","x",-2]]"#;
const S4: &str = r#"["Equal",["Add",["Sqrt","x"],["Sqrt",["Add","x",1]],["Sqrt",["Add","x",2]]],5]"#;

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

fn integer(n: i64) -> PointValue {
    PointValue::Rational(Rational::integer(n.into()))
}

fn finite(points: Vec<Vec<PointValue>>, proof: &ProofLog) -> EquationOutcome {
    EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: vec!["x".into()],
            points,
        },
        proof: Box::new(proof.clone()),
    }
}

fn intervals(intervals: Vec<Interval>, proof: &ProofLog) -> EquationOutcome {
    EquationOutcome::Solved {
        set: SolutionSet::Intervals {
            variables: vec!["x".into()],
            intervals,
        },
        proof: Box::new(proof.clone()),
    }
}

/// The unconfirmed candidate (5 − √13)/2 of S1 is rejected by exact substitution: √(x + 1) > 0 > x − 2 there, the
/// squared equation's second root.
#[test]
fn rejects_the_unconfirmed_candidate_by_exact_substitution() {
    let (mut s, problem, outcome) = setup(S1, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Finite { points, .. } = set else {
        panic!("finite");
    };
    let (five, thirteen, two) = (s.integer(5).unwrap(), s.integer(13).unwrap(), s.integer(2).unwrap());
    let root = s.sqrt(thirteen).unwrap();
    let difference = s.sub(five, root).unwrap();
    let spurious = PointValue::Expression(s.div(difference, two).unwrap());
    let mut more = points.clone();
    more.push(vec![spurious.clone()]);
    rejects(
        &mut s,
        &problem,
        &finite(more, &proof),
        &["does not satisfy a relation exactly"],
    );
    rejects(
        &mut s,
        &problem,
        &finite(vec![vec![spurious]], &proof),
        &["does not satisfy a relation exactly"],
    );
    rejects(&mut s, &problem, &EquationOutcome::Empty { proof }, &["claimed empty"]);
}

/// A point outside the radical domain is rejected; √(x²) = |x| = 1 keeps both signs.
#[test]
fn rejects_a_point_outside_the_radical_domain() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Sqrt",["Power","x",2]],1]"#, store());
    let (mut r, root_problem, root_outcome) = setup(r#"["Equal",["Sqrt","x"],1]"#, store());
    let (_, proof) = solved(&root_outcome);
    rejects(
        &mut r,
        &root_problem,
        &finite(vec![vec![integer(-1)]], &proof),
        &["outside the domain"],
    );
    let _ = verify_equation_outcome(&mut s, &problem, &outcome).unwrap();
    assert_eq!(describe(&mut s, &outcome), "{-1, 1}");
}

/// A wrong zero-interval endpoint and a dropped piece are rejected.
#[test]
fn rejects_a_wrong_zero_interval_end_and_a_dropped_piece() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Abs","x"],"x"]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { intervals: found, .. } = set else {
        panic!("intervals");
    };
    let widened = Interval {
        lo: Endpoint::Value(integer(-1)),
        ..found[0].clone()
    };
    rejects(
        &mut s,
        &problem,
        &intervals(vec![widened], &proof),
        &["closed endpoint does not satisfy a relation exactly"],
    );
    let shrunk = Interval {
        lo: Endpoint::Value(integer(1)),
        ..found[0].clone()
    };
    rejects(&mut s, &problem, &intervals(vec![shrunk], &proof), &["differs"]);

    let (mut p, problem, outcome) = setup(
        r#"["Greater",["Add",["Abs",["Add","x",-1]],["Abs",["Add","x",1]]],2]"#,
        store(),
    );
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { intervals: found, .. } = set else {
        panic!("intervals");
    };
    rejects(
        &mut p,
        &problem,
        &intervals(vec![found[1].clone()], &proof),
        &["differs"],
    );
    let closed = Interval {
        hi_closed: true,
        ..found[0].clone()
    };
    rejects(
        &mut p,
        &problem,
        &intervals(vec![closed, found[1].clone()], &proof),
        &["closed endpoint does not satisfy a relation exactly"],
    );
}

/// A proof without its radical-domain step or with a tampered measure is rejected.
#[test]
fn rejects_a_missing_radical_domain_step_or_a_tampered_measure() {
    let (mut s, problem, outcome) = setup(S1, store());
    let (set, proof) = solved(&outcome);
    let k = proof
        .records
        .iter()
        .position(|r| r.rule == "radical-domain")
        .expect("a radical-domain step");
    let mut dropped = proof.clone();
    dropped.records.remove(k);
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
    measured.records[k].measure.after = vec![measured.records[k].measure.before[0].clone()];
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved { set, proof: measured },
        &["did not decrease", "rejected its step"],
    );
}

/// A typed work stop, never a partial answer (Rust's tiny budget is in its own units).
#[test]
fn reports_typed_work_stops_never_partial_answers() {
    let (_, _, outcome) = setup(S4, ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)));
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
    let (_, _, outcome) = setup(S4, store());
    assert_eq!(outcome.kind(), "solved");
}
