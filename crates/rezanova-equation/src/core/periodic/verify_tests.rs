// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the periodic answers' verifier: the TypeScript suite's tampering and resource cases
//! (`periodic/verify.test.ts`). TypeScript's wire round trip has no Rust counterpart (Rust replays through the
//! document, which the response vectors check), and the Rust context has no cancellation hook.

use crate::core::algebra::rational::{Rational, rational};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx, Stop};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{problem_in, store};

const T1: &str = r#"["Equal",["Sin","x"],["Rational",1,2]]"#;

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

fn rejects(s: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome, reason: &str) {
    let e = verify_equation_outcome(s, problem, outcome).expect_err("the verifier accepts a tampered outcome");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(e.reason.contains(reason), "{} does not name {reason}", e.reason);
}

fn ev(id: ExprId) -> Endpoint {
    Endpoint::Value(PointValue::Expression(id))
}

fn pt(id: ExprId) -> Interval {
    Interval {
        lo: ev(id),
        hi: ev(id),
        lo_closed: true,
        hi_closed: true,
    }
}

fn with(set: SolutionSet, proof: &ProofLog) -> EquationOutcome {
    EquationOutcome::Solved {
        set,
        proof: Box::new(proof.clone()),
    }
}

/// A wrong residue and a wrong period are rejected by exact members.
#[test]
fn rejects_a_wrong_residue_and_a_wrong_period() {
    let (mut s, problem, outcome) = setup(T1, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::PeriodicSet(p) = set else {
        panic!("periodic-set");
    };
    let pi = s.pi().unwrap();
    let qp = |s: &mut ExpressionStore, n: i64, d: i64| {
        let q = rational(&mut s.ctx, n.into(), d.into()).unwrap();
        let q = s.number(q).unwrap();
        s.mul(&[q, pi]).unwrap()
    };
    let (a, b) = (qp(&mut s, 1, 6), qp(&mut s, 2, 3));
    let mut residues = (*p).clone();
    residues.components = vec![pt(a), pt(b)];
    rejects(
        &mut s,
        &problem,
        &with(SolutionSet::PeriodicSet(Box::new(residues)), &proof),
        "repeated point of the answer does not satisfy the rows",
    );
    let mut period = (*p).clone();
    period.period = PointValue::Expression(pi);
    rejects(
        &mut s,
        &problem,
        &with(SolutionSet::PeriodicSet(Box::new(period)), &proof),
        "repeated point of the answer does not satisfy the rows",
    );
    rejects(&mut s, &problem, &EquationOutcome::Empty { proof }, "claimed empty");
}

/// A moved component end, a wrong range and a dropped enumerated point are rejected.
#[test]
fn rejects_a_moved_end_a_wrong_range_and_a_dropped_point() {
    let (mut s, problem, outcome) = setup(r#"["Greater",["Sin","x"],["Rational",1,2]]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::PeriodicSet(p) = set else {
        panic!("periodic-set");
    };
    let mut moved = (*p).clone();
    moved.components[0].hi = ev(s.pi().unwrap());
    rejects(
        &mut s,
        &problem,
        &with(SolutionSet::PeriodicSet(Box::new(moved)), &proof),
        "differs",
    );

    let (mut s, problem, outcome) = setup(r#"["And",["Equal",["Sin","x"],0],["Greater","x",0]]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::PeriodicSet(p) = set else {
        panic!("periodic-set");
    };
    let mut from_zero = (*p).clone();
    from_zero.range.lo = Endpoint::Value(PointValue::Rational(Rational::integer(0.into())));
    rejects(
        &mut s,
        &problem,
        &with(SolutionSet::PeriodicSet(Box::new(from_zero)), &proof),
        "does not satisfy the rows",
    );

    let (mut s, problem, outcome) = setup(
        r#"["And",["Equal",["Sin","x"],0],["LessEqual",0,"x"],["LessEqual","x",100]]"#,
        store(),
    );
    let (set, proof) = solved(&outcome);
    let SolutionSet::Finite { variables, points } = set else {
        panic!("finite");
    };
    rejects(
        &mut s,
        &problem,
        &with(
            SolutionSet::Finite {
                variables,
                points: points[1..].to_vec(),
            },
            &proof,
        ),
        "differs",
    );
}

/// An interval pattern claimed on the whole line for a non-periodic sign is rejected.
#[test]
fn rejects_a_pattern_claimed_on_the_whole_line() {
    let (mut s, problem, outcome) = setup(r#"["Greater",["Multiply","x",["Sin","x"]],0]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::Union(sets) = set else {
        panic!("union");
    };
    let right = sets
        .iter()
        .find_map(|p| match p {
            SolutionSet::PeriodicSet(p)
                if matches!(p.range.hi, Endpoint::Infinity(_)) && !matches!(p.range.lo, Endpoint::Infinity(_)) =>
            {
                Some(p.clone())
            }
            _ => None,
        })
        .expect("a right tail");
    let mut whole = (*right).clone();
    whole.range = Interval {
        lo: Endpoint::Infinity(-1),
        hi: Endpoint::Infinity(1),
        lo_closed: false,
        hi_closed: false,
    };
    rejects(
        &mut s,
        &problem,
        &with(SolutionSet::PeriodicSet(Box::new(whole)), &proof),
        "value inside a repeated part of the answer does not satisfy",
    );
}

/// A proof without its trig-domain step is rejected.
#[test]
fn rejects_a_proof_without_its_trig_domain_step() {
    let (mut s, problem, outcome) = setup(r#"["GreaterEqual",["Tan","x"],1]"#, store());
    let (set, proof) = solved(&outcome);
    let k = proof
        .records
        .iter()
        .position(|r| r.rule == "trig-domain")
        .expect("a trig-domain step");
    let mut dropped = (*proof).clone();
    dropped.records.remove(k);
    rejects(&mut s, &problem, &with(set, &dropped), "discontinuity");
}

/// A typed work stop, never a partial answer (Rust's tiny budget is in its own units).
#[test]
fn reports_typed_work_stops_never_partial_answers() {
    let t5 = r#"["Equal",["Sin",["Multiply",2,"x"]],["Cos","x"]]"#;
    let (_, _, outcome) = setup(t5, ExpressionStore::new(Ctx::new(1_000, 1_000_000_000)));
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
    let (_, _, outcome) = setup(t5, store());
    assert_eq!(outcome.kind(), "solved");
}

/// A repeating answer is proven where every row repeats: over ℝ on the whole line, over ℂ for one integer. Its values
/// are put back exactly, inverse functions, special angles and powers included (EQUATION-CHECK1 Part 7).
#[test]
fn repeating_answers_are_proven() {
    for (json, domain) in [
        (r#"["Equal",["Sin","x"],["Rational",1,2]]"#, Domain::Real),
        (r#"["Equal",["Power",["Sin","x"],2],["Rational",1,4]]"#, Domain::Real),
        (r#"["Greater",["Sin","x"],["Rational",1,2]]"#, Domain::Real),
        (r#"["Equal",["Sin",["Cos","x"]],["Rational",1,2]]"#, Domain::Real),
        (r#"["Equal",["Tan",["Multiply",3,"x"]],2]"#, Domain::Real),
        (r#"["Equal",["Exp","x"],-3]"#, Domain::Complex),
        (
            r#"["Equal",["Add",["Exp",["Divide","x",2]],["Exp","x"]],6]"#,
            Domain::Complex,
        ),
        (r#"["Equal",["Power",9,"x"],27]"#, Domain::Complex),
        (r#"["Equal",["Sin","x"],2]"#, Domain::Complex),
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, domain, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        let found = verify_equation_outcome(&mut s, &problem, &outcome).unwrap();
        assert_eq!(found, Evidence::Proven, "{json}");
    }
}

/// Families that are right at k = 0 and wrong elsewhere: a step that is only half a period, over ℝ and ℂ.
#[test]
fn a_step_that_is_no_period_is_refused_with_the_member() {
    let (mut s, problem, outcome) = setup(r#"["Equal",["Sin","x"],["Rational",1,2]]"#, store());
    let (set, proof) = solved(&outcome);
    let SolutionSet::PeriodicSet(mut ps) = set else {
        panic!("one periodic set");
    };
    let pi = s.constant("pi").unwrap();
    ps.period = PointValue::Expression(pi);
    let both = with(SolutionSet::PeriodicSet(ps.clone()), &proof);
    rejects(&mut s, &problem, &both, "a repeated point of the answer");
    // π/6 alone is right at k = 0; the row repeats after two steps, and the second member is wrong.
    let sixth = s.fraction(1, 6).unwrap();
    let sixth = s.mul(&[sixth, pi]).unwrap();
    ps.components = vec![pt(sixth)];
    let one = with(SolutionSet::PeriodicSet(ps), &proof);
    rejects(&mut s, &problem, &one, "a repeated point of the answer");
    assert_eq!(s.ctx.refutation(), Some("x ≈ 3.665191"));

    let json = r#"["Equal",["Exp","x"],-3]"#;
    let mut s = store();
    let problem = problem_in(&mut s, json, Domain::Complex, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    let (set, proof) = solved(&outcome);
    let SolutionSet::Periodic {
        variables,
        integer_parameters,
        constraints,
        ..
    } = set
    else {
        panic!("one family");
    };
    let half = crate::core::test_support::read(
        &mut s,
        &format!(
            r#"["Add",["Ln",3],["Multiply","Pi","ImaginaryUnit"],["Multiply","Pi","ImaginaryUnit","{}"]]"#,
            integer_parameters[0]
        ),
    );
    let wrong = SolutionSet::Periodic {
        variables,
        values: vec![half],
        integer_parameters,
        constraints,
    };
    rejects(&mut s, &problem, &with(wrong, &proof), "family does not satisfy");
    assert!(s.ctx.refutation().is_some_and(|at| at.starts_with("x ≈ 1.098612")));
}
