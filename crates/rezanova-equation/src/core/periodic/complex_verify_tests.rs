// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the complex families' verifier: the TypeScript suite's tampering and resource cases
//! (`periodic/complex-verify.test.ts`). TypeScript's wire round trips have no Rust counterpart (Rust replays through the
//! document, which the response vectors check), and the Rust context has no cancellation hook.

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{problem_in, store};

fn setup(json: &str, mut s: ExpressionStore) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let problem = problem_in(&mut s, json, Domain::Complex, &["z"]);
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

/// The set with its one family's value replaced.
fn family(set: &SolutionSet, value: ExprId, proof: &ProofLog) -> EquationOutcome {
    let SolutionSet::Periodic {
        variables,
        integer_parameters,
        constraints,
        ..
    } = set
    else {
        panic!("periodic");
    };
    EquationOutcome::Solved {
        set: SolutionSet::Periodic {
            variables: variables.clone(),
            values: vec![value],
            integer_parameters: integer_parameters.clone(),
            constraints: constraints.clone(),
        },
        proof: Box::new(proof.clone()),
    }
}

/// A wrong residue, a wrong period and a non-minimal period are rejected.
#[test]
fn rejects_a_wrong_residue_a_wrong_period_and_a_non_minimal_period() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Exp","z"],2]"#, store());
    let (set, proof) = solved(&outcome);
    let k = s.symbol("k").unwrap();
    let (two, three, pi, i) = (
        s.integer(2).unwrap(),
        s.integer(3).unwrap(),
        s.constant("pi").unwrap(),
        s.constant("i").unwrap(),
    );
    let two_pi_i = s.mul(&[two, pi, i]).unwrap();
    let (ln2, ln3) = (s.log(two).unwrap(), s.log(three).unwrap());
    let step = s.mul(&[two_pi_i, k]).unwrap();
    let residue = s.add(&[ln3, step]).unwrap();
    rejects(
        &mut s,
        &problem,
        &family(&set, residue, &proof),
        &["member of the answer's family does not satisfy"],
    );
    let half = s.mul(&[pi, i, k]).unwrap();
    let period = s.add(&[ln2, half]).unwrap();
    rejects(
        &mut s,
        &problem,
        &family(&set, period, &proof),
        &["member of the answer's family does not satisfy"],
    );
    let double = s.mul(&[two, two_pi_i, k]).unwrap();
    let wide = s.add(&[ln2, double]).unwrap();
    rejects(&mut s, &problem, &family(&set, wide, &proof), &["differs"]);
}

/// A missing k ≠ 0 constraint and a family claimed for an empty problem are rejected.
#[test]
fn rejects_a_missing_constraint_and_a_family_for_an_empty_problem() {
    let (mut s, problem, outcome) = setup(r#"["And",["Equal",["Exp","z"],1],["NotEqual","z",0]]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Periodic {
        variables,
        values,
        integer_parameters,
        ..
    } = &set
    else {
        panic!("periodic");
    };
    let unconstrained = EquationOutcome::Solved {
        set: SolutionSet::Periodic {
            variables: variables.clone(),
            values: values.clone(),
            integer_parameters: integer_parameters.clone(),
            constraints: Vec::new(),
        },
        proof: proof.clone(),
    };
    rejects(
        &mut s,
        &problem,
        &unconstrained,
        &["member of the answer's family does not satisfy"],
    );
    rejects(&mut s, &problem, &EquationOutcome::Empty { proof }, &["claimed empty"]);

    let (mut b, empty_problem, empty) = setup(r#"["Equal",["Ln","z"],["Multiply",2,"Pi","ImaginaryUnit"]]"#, store());
    let EquationOutcome::Empty { proof } = empty else {
        panic!("{}", empty.kind());
    };
    let (two, nought, pi, i, k) = (
        b.integer(2).unwrap(),
        b.integer(0).unwrap(),
        b.constant("pi").unwrap(),
        b.constant("i").unwrap(),
        b.symbol("k").unwrap(),
    );
    let two_pi_i = b.mul(&[two, pi, i]).unwrap();
    let e = b.exp(two_pi_i).unwrap();
    let zero_k = b.mul(&[nought, k]).unwrap();
    let value = b.add(&[e, zero_k]).unwrap();
    let claimed = EquationOutcome::Solved {
        set: SolutionSet::Periodic {
            variables: vec!["z".into()],
            values: vec![value],
            integer_parameters: vec!["k".into()],
            constraints: Vec::new(),
        },
        proof,
    };
    rejects(&mut b, &empty_problem, &claimed, &["does not satisfy", "differs"]);
}

/// A proof without its log-domain step is rejected.
#[test]
fn rejects_a_proof_without_its_log_domain_step() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Ln","z"],1]"#, store());
    let (set, proof) = solved(&outcome);
    let k = proof
        .records
        .iter()
        .position(|r| r.rule == "complex-log-domain")
        .expect("a complex-log-domain step");
    let mut dropped = proof.clone();
    dropped.records.remove(k);
    rejects(
        &mut s,
        &problem,
        &EquationOutcome::Solved { set, proof: dropped },
        &["discontinuity"],
    );
}

/// The root that fails the Arg sum and a dropped root are rejected: (−1 − √5)/2 solves z(z + 1) = 1, but
/// Arg z + Arg(z + 1) = 2π.
#[test]
fn rejects_the_root_that_fails_the_arg_sum_and_a_dropped_root() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Add",["Ln","z"],["Ln",["Add","z",1]]],0]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Finite { variables, .. } = &set else {
        panic!("finite");
    };
    let (minus_half, one, five) = (s.fraction(-1, 2).unwrap(), s.integer(1).unwrap(), s.integer(5).unwrap());
    let root5 = s.sqrt(five).unwrap();
    let sum = s.add(&[one, root5]).unwrap();
    let other = s.mul(&[minus_half, sum]).unwrap();
    let forged = EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: variables.clone(),
            points: vec![vec![PointValue::Expression(other)]],
        },
        proof: proof.clone(),
    };
    rejects(&mut s, &problem, &forged, &["does not satisfy"]);
    rejects(&mut s, &problem, &EquationOutcome::Empty { proof }, &["claimed empty"]);
}

/// A typed work stop over ℂ, never a partial answer (Rust's tiny budget is in its own units).
#[test]
fn reports_typed_work_stops_never_partial_answers() {
    let sin2z = r#"["Equal",["Sin",["Multiply",2,"z"]],["Cos","z"]]"#;
    let (_, _, outcome) = setup(sin2z, ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)));
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
    let (_, _, outcome) = setup(sin2z, store());
    assert_eq!(outcome.kind(), "solved");
}
