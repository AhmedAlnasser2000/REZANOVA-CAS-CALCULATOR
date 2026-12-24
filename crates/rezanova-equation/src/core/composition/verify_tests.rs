// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the composition answers' verifier: the TypeScript suite's tampering and resource cases
//! (`composition/verify.test.ts`). TypeScript's wire round trip has no Rust counterpart (Rust replays through the
//! document, which the response vectors check), and the Rust context has no cancellation hook.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{problem_in, store};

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

/// Rejected for verification, naming one of `reasons` (none: any verification failure).
fn rejects(s: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome, reasons: &[&str]) {
    let e = verify_equation_outcome(s, problem, outcome).expect_err("the verifier accepts a tampered outcome");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(
        reasons.is_empty() || reasons.iter().any(|r| e.reason.contains(r)),
        "{} names none of {reasons:?}",
        e.reason
    );
}

const PIECES: &str = r#"["GreaterEqual",["Multiply",["Add","x",-1],["Add","x",["Sin","x"]]],0]"#;

/// A moved piece end, a wrong piece truth and a missing monotone root are rejected.
#[test]
fn rejects_a_moved_end_a_wrong_truth_and_a_missing_root() {
    let (mut s, problem, outcome) = setup(PIECES, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Intervals { variables, intervals } = set else {
        panic!("intervals");
    };
    let (first, second) = (intervals[0].clone(), intervals[1].clone());
    let with = |intervals: Vec<Interval>| EquationOutcome::Solved {
        set: SolutionSet::Intervals {
            variables: variables.clone(),
            intervals,
        },
        proof: proof.clone(),
    };
    let half = rational(&mut s.ctx, BigInt::from(1), BigInt::from(2)).unwrap();
    let moved = Interval {
        hi: Endpoint::Value(PointValue::Rational(half)),
        ..first
    };
    rejects(
        &mut s,
        &problem,
        &with(vec![moved, second.clone()]),
        &["does not satisfy", "differs"],
    );
    rejects(&mut s, &problem, &with(vec![second]), &["differs"]);
    let (mut b, problem, outcome) = setup(r#"["Equal",["Add","x",["Sin","x"]],0]"#, store());
    let (_, proof) = solved(&outcome);
    rejects(&mut b, &problem, &EquationOutcome::Empty { proof }, &["claimed empty"]);
}

/// A wrong family k-range and overlapping members are rejected.
#[test]
fn rejects_a_wrong_k_range_and_overlapping_members() {
    let (mut s, problem, outcome) = setup(r#"["Greater",["Sin",["Exp","x"]],["Rational",1,2]]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::IntervalFamily {
        variables,
        parameter,
        from,
        to,
        lo,
        hi,
        lo_closed,
        hi_closed,
        ..
    } = set
    else {
        panic!("interval-family");
    };
    let family = |from: Option<BigInt>, hi| EquationOutcome::Solved {
        set: SolutionSet::IntervalFamily {
            variables: variables.clone(),
            parameter: parameter.clone(),
            from,
            to: to.clone(),
            lo,
            hi,
            lo_closed,
            hi_closed,
        },
        proof: proof.clone(),
    };
    // From k = −1: the member at k = −1 has no real ends (log of a negative number).
    rejects(&mut s, &problem, &family(Some(BigInt::from(-1)), hi), &[]);
    // Members widened to [lo(k), lo(k + 1)): samples outside sin(eˣ) > 1/2.
    let (k, one) = (s.symbol("k").unwrap(), s.integer(1).unwrap());
    let k1 = s.add(&[k, one]).unwrap();
    let next = s.substitute(lo, &BTreeMap::from([("k".to_string(), k1)])).unwrap();
    rejects(
        &mut s,
        &problem,
        &family(from.clone(), next),
        &["does not satisfy", "differs"],
    );
}

/// A set claimed for an injective cancellation without its domain is rejected: x = −1 is outside the log domain.
#[test]
fn rejects_a_point_outside_the_domain_of_a_cancellation() {
    let (mut s, problem, outcome) = setup(
        r#"["Equal",["Ln",["Add",["Power","x",2],1]],["Ln",["Multiply",2,"x"]]]"#,
        store(),
    );
    let (set, proof) = solved(&outcome);
    let SolutionSet::Finite { variables, mut points } = set else {
        panic!("finite");
    };
    points.push(vec![PointValue::Expression(s.integer(-1).unwrap())]);
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved {
            set: SolutionSet::Finite { variables, points },
            proof,
        },
        &["where a row is not defined", "does not satisfy", "differs"],
    );
}

/// A typed work stop, never a partial answer (Rust's tiny budget is in its own units).
#[test]
fn reports_typed_work_stops_never_partial_answers() {
    let (_, _, outcome) = setup(PIECES, ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)));
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
    let (_, _, outcome) = setup(PIECES, store());
    assert_eq!(outcome.kind(), "solved");
}
