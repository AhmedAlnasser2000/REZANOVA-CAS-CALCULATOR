// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `systems/linear.test.ts`, `systems/nonlinear.test.ts` and `systems/verify-zero-dim.test.ts`, ported
//! with their cases and expected answers (W0C-1 PORT4). Not ported: the wire round trips (`representation/wire` is
//! test-only in TypeScript) and the cancellation stops (Rust cancels by terminating the worker).

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, real_decimal};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx, Res, Stop};
use crate::core::parameters::verify::{Values, case_at};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{TEST_BUDGET, describe, describe_set, lowered_with, problem_in, store};

struct Setup {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
}

fn setup_with(mut s: ExpressionStore, json: &str, targets: &[&str], domain: Domain) -> Setup {
    let problem = problem_in(&mut s, json, domain, targets);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    Setup { s, problem, outcome }
}

fn setup(json: &str) -> Setup {
    setup_with(store(), json, &["x", "y"], Domain::Real)
}

/// Decide, verify independently and describe (`run`).
fn run_in(json: &str, targets: &[&str], domain: Domain) -> (Setup, String) {
    let mut r = setup_with(store(), json, targets, domain);
    let _ = verify_equation_outcome(&mut r.s, &r.problem, &r.outcome).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    let text = describe(&mut r.s, &r.outcome);
    (r, text)
}

fn run(json: &str) -> String {
    run_in(json, &["x", "y"], Domain::Real).1
}

fn solved(o: &EquationOutcome) -> (&SolutionSet, &crate::core::representation::transform::ProofLog) {
    match o {
        EquationOutcome::Solved { set, proof } => (set, proof),
        other => panic!("not solved: {other:?}"),
    }
}

impl Setup {
    fn at(&mut self, values: &[(&str, i64)]) -> String {
        let mut map = Values::new();
        for (k, n) in values {
            let q = rational(&mut self.s.ctx, BigInt::from(*n), BigInt::from(1)).unwrap();
            let v = self.s.number(q).unwrap();
            map.insert((*k).to_string(), v);
        }
        let set = solved(&self.outcome).0.clone();
        match case_at(&mut self.s, &self.problem, &set, &map).unwrap() {
            Some(v) => describe_set(&mut self.s, &v),
            None => "undefined".into(),
        }
    }

    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_equation_outcome(&mut self.s, &self.problem, o)
    }

    fn with_set(&self, set: SolutionSet) -> EquationOutcome {
        EquationOutcome::Solved {
            set,
            proof: Box::new(solved(&self.outcome).1.clone()),
        }
    }

    fn text(&mut self) -> String {
        describe(&mut self.s, &self.outcome)
    }
}

/// A verification failure whose reason contains one of `any`.
fn rejects<T: std::fmt::Debug>(r: Res<T>, any: &[&str]) {
    let e = r.expect_err("the verifier accepted a tampered answer");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(any.iter().any(|a| e.reason.contains(a)), "{}", e.reason);
}

// ---- linear.test.ts ----

#[test]
fn linear_a_point_a_line_an_inconsistent_pair_and_rank_2_in_three_unknowns() {
    assert_eq!(
        run(r#"["And",["Equal",["Add",["Multiply",2,"x"],"y"],3],["Equal",["Subtract","x","y"],0]]"#),
        "{(1, 1)}"
    );
    assert_eq!(
        run(r#"["Equal",["Add","x","y"],1]"#),
        r#"{(["Add",1,["Multiply",-1,"y"]], "y") : y free}"#
    );
    assert_eq!(
        run(r#"["And",["Equal",["Add","x","y"],1],["Equal",["Add","x","y"],2]]"#),
        "empty"
    );
    let (_, t) = run_in(
        r#"["And",["Equal",["Add","x","y","z"],1],["Equal",["Subtract","x","z"],2]]"#,
        &["x", "y", "z"],
        Domain::Real,
    );
    assert!(t.ends_with(": z free}"), "{t}");
}

#[test]
fn linear_natural_domain_exclusions() {
    assert_eq!(
        run(r#"["And",["Equal",["Divide","x","y"],2],["Equal",["Add","x","y"],3]]"#),
        "{(2, 1)}"
    );
    // x/y = 2 alone: the line x = 2y without y = 0.
    assert_eq!(
        run(r#"["Equal",["Divide","x","y"],2]"#),
        r#"{(["Multiply",2,"y"], "y") : y free, nonzero "y"}"#
    );
    // x/y = 2, y = 0 is empty (the point violates y ≠ 0).
    assert_eq!(
        run(r#"["And",["Equal",["Divide","x","y"],2],["Equal","y",0]]"#),
        "empty"
    );
}

#[test]
fn linear_over_c() {
    let (_, t) = run_in(
        r#"["And",["Equal",["Add","x",["Multiply",3,"y"]],4],["Equal",["Subtract","x","y"],0]]"#,
        &["x", "y"],
        Domain::Complex,
    );
    assert_eq!(t, "{(1, 1)}");
    let mut r = setup_with(
        store(),
        r#"["And",["Equal",["Add","x",["Multiply","ImaginaryUnit","y"]],1],["Equal","x","y"]]"#,
        &["x", "y"],
        Domain::Complex,
    );
    assert!(r.text().starts_with("incomplete-implementation"));
}

const AXY_B: &str = r#"["And",["Equal",["Add",["Multiply","a","x"],"y"],1],["Equal",["Subtract","x","y"],"b"]]"#;
const AXY_AY: &str =
    r#"["And",["Equal",["Add",["Multiply","a","x"],"y"],1],["Equal",["Add","x",["Multiply","a","y"]],1]]"#;

fn verified(json: &str) -> Setup {
    let mut r = setup(json);
    let o = r.outcome.clone();
    let _ = r.verify(&o).unwrap();
    r
}

#[test]
fn linear_with_parameters_a_point_or_a_line_or_nothing() {
    let mut r = verified(AXY_B);
    assert_eq!(r.at(&[("a", 1), ("b", 1)]), "{(1, 0)}");
    assert_eq!(r.at(&[("a", -1), ("b", -1)]), r#"{(["Add",-1,"y"], "y") : y free}"#);
    assert_eq!(r.at(&[("a", -1), ("b", 2)]), "{}");
    let mut s = verified(AXY_AY);
    assert_eq!(s.at(&[("a", 2)]), "{(1/3, 1/3)}");
    assert_eq!(s.at(&[("a", 1)]), r#"{(["Add",1,["Multiply",-1,"y"]], "y") : y free}"#);
    assert_eq!(s.at(&[("a", -1)]), "{}");
}

#[test]
fn linear_with_several_parameters() {
    let mut r = verified(r#"["Equal",["Add",["Multiply","a","x"],["Multiply","a","y"]],"b"]"#);
    assert_eq!(r.at(&[("a", 0), ("b", 0)]), r#"{("x", "y") : x, y free}"#);
    assert_eq!(r.at(&[("a", 0), ("b", 1)]), "{}");
    // ½·(4 − 2y), the line x = 2 − y.
    assert_eq!(
        r.at(&[("a", 2), ("b", 4)]),
        r#"{(["Multiply",["Rational",1,2],["Add",4,["Multiply",-2,"y"]]], "y") : y free}"#
    );
}

#[test]
fn systems_name_the_owners_of_what_they_do_not_decide() {
    // Over ℝ the decomposition decides a nonlinear system with parameters (W3a task 1); over ℂ it is still refused.
    let t = setup_with(store(), XX_A_XY, &["x", "y"], Domain::Complex).text();
    assert!(
        t.starts_with("incomplete-implementation: EQUATION-SYSTEMS1: a nonlinear system with parameters"),
        "{t}"
    );
    // Orders in a system without parameters are decided by cylindrical decomposition (EQUATION-SEMIALGEBRAIC1).
    assert_eq!(
        setup(r#"["And",["Less","x","y"],["Equal","x",1]]"#).text(),
        "x = 1 ∧ y ∈ (1, +inf)"
    );
    let t = setup(r#"["And",["Equal",["Exp","x"],"y"],["Equal","y","a"]]"#).text();
    assert!(
        t.starts_with("incomplete-implementation: EQUATION-SYSTEMS1: kernels of the targets with parameters"),
        "{t}"
    );
}

/// x² = a, x = y.
const XX_A_XY: &str = r#"["And",["Equal",["Power","x",2],"a"],["Equal","x","y"]]"#;

/// W3a task 1: over ℝ a nonlinear system with parameters goes to the decomposition, with the parameters as its outer
/// levels; the decomposition's verifier proves the answer, and it holds at values of every case.
#[test]
fn a_nonlinear_system_with_parameters_is_decided_by_the_decomposition() {
    let (mut r, text) = run_in(XX_A_XY, &["x", "y"], Domain::Real);
    let (_, proof) = solved(&r.outcome);
    assert!(proof.by_cad, "{text}");
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("a", 0)]), "{(0, 0)}");
    assert_eq!(r.at(&[("a", -1)]), "{}");
    assert_eq!(r.at(&[("a", 4)]), "{(-2, -2), (2, 2)}");
    // A wrong answer reaches the decomposition's verifier as well and fails there.
    let wrong = match &r.outcome {
        EquationOutcome::Solved { proof, .. } => EquationOutcome::Empty { proof: proof.clone() },
        other => panic!("not solved: {other:?}"),
    };
    assert!(r.verify(&wrong).is_err());
}

/// W3a task 2: a·x = y², y² = 1. x is linear with the letter a as its coefficient: where a ≠ 0, x = y²/a; where a = 0 the
/// row is y² = 0, which y² = 1 contradicts.
const AX_YY: &str = r#"["And",["Equal",["Multiply","a","x"],["Power","y",2]],["Equal",["Power","y",2],1]]"#;

#[test]
fn linear_unknowns_go_first_and_a_branch_without_its_coefficient_condition_is_refuted() {
    let (mut r, text) = run_in(AX_YY, &["x", "y"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("a", 0)]), "{}", "{text}");
    assert_eq!(r.at(&[("a", 2)]), "{(1/2, -1), (1/2, 1)}", "{text}");
    // Planted: the branch a ≠ 0 claimed for every a.
    let one = r.s.integer(1).unwrap();
    let a = r.s.symbol("a").unwrap();
    let inverse = r.s.div(one, a).unwrap();
    let points = [1, -1]
        .into_iter()
        .map(|v| {
            vec![
                PointValue::Expression(inverse),
                PointValue::Rational(rational(&mut r.s.ctx, BigInt::from(v), BigInt::ONE).unwrap()),
            ]
        })
        .collect();
    let planted = match &r.outcome {
        EquationOutcome::Solved { proof, .. } => EquationOutcome::Solved {
            set: SolutionSet::Finite {
                variables: vec!["x".into(), "y".into()],
                points,
            },
            proof: proof.clone(),
        },
        other => panic!("not solved: {other:?}"),
    };
    assert!(r.verify(&planted).is_err(), "{text}");
}

#[test]
fn linear_verifier_rejects_tampering() {
    let mut p = setup(r#"["And",["Equal",["Add",["Multiply",2,"x"],"y"],3],["Equal",["Subtract","x","y"],0]]"#);
    let two = rational(&mut p.s.ctx, BigInt::from(2), BigInt::from(1)).unwrap();
    let minus = rational(&mut p.s.ctx, BigInt::from(-1), BigInt::from(1)).unwrap();
    let o = p.with_set(SolutionSet::Finite {
        variables: vec!["x".into(), "y".into()],
        points: vec![vec![PointValue::Rational(two), PointValue::Rational(minus)]],
    });
    rejects(p.verify(&o), &["does not satisfy", "differs"]);
    let mut l = setup_with(
        store(),
        r#"["Equal",["Add","x","y","z"],1]"#,
        &["x", "y", "z"],
        Domain::Real,
    );
    let SolutionSet::Parametric {
        variables,
        values,
        free_parameters,
        constraints,
    } = solved(&l.outcome).0.clone()
    else {
        panic!("not parametric")
    };
    // Only one free target (z = 0 fixed): every point satisfies, but the nullity is 2.
    let one = l.s.integer(1).unwrap();
    let y = l.s.symbol("y").unwrap();
    let first = l.s.sub(one, y).unwrap();
    let y2 = l.s.symbol("y").unwrap();
    let zero = l.s.integer(0).unwrap();
    let o = l.with_set(SolutionSet::Parametric {
        variables: variables.clone(),
        values: vec![first, y2, zero],
        free_parameters: vec!["y".into()],
        constraints: constraints.clone(),
    });
    rejects(l.verify(&o), &["nullity"]);
    let y3 = l.s.symbol("y").unwrap();
    let o = l.with_set(SolutionSet::Parametric {
        variables,
        values: vec![y3, values[1], values[2]],
        free_parameters,
        constraints,
    });
    rejects(l.verify(&o), &["identically"]);
    let mut q = setup(AXY_B);
    let SolutionSet::CaseTree(cases) = solved(&q.outcome).0.clone() else {
        panic!("not a case tree")
    };
    let kept = cases
        .into_iter()
        .filter(|c| !matches!(&c.set, SolutionSet::Finite { points, .. } if points.is_empty()))
        .collect();
    let o = q.with_set(SolutionSet::CaseTree(kept));
    rejects(q.verify(&o), &["no case covers"]);
}

#[test]
fn linear_with_parameters_stops_on_its_work_limit() {
    // TypeScript's 300 units of work for deciding; Rust's reading of the rows charges more than TypeScript's (work is
    // not imitated, spec §5), so the budget is the reading's own usage plus those 300.
    let mut probe = store();
    problem_in(&mut probe, AXY_AY, Domain::Real, &["x", "y"]);
    let read = probe.ctx.usage().0;
    let r = setup_with(
        ExpressionStore::new(Ctx::new(read + 300, TEST_BUDGET)),
        AXY_AY,
        &["x", "y"],
        Domain::Real,
    );
    assert!(matches!(r.outcome, EquationOutcome::Resource(Stop::Work)));
}

// ---- nonlinear.test.ts ----

const KATSURA: &str = r#"["And",["Equal",["Add","x",["Multiply",2,"y"],["Multiply",2,"z"]],1],["Equal",["Add",["Power","x",2],["Multiply",2,["Power","y",2]],["Multiply",2,["Power","z",2]]],"x"],["Equal",["Add",["Multiply",2,"x","y"],["Multiply",2,"y","z"]],"y"]]"#;

/// A coordinate's digits (rational n/d, or a real algebraic number to 9 places).
fn digits(v: &PointValue) -> String {
    match v {
        PointValue::Rational(q) => format!("{}/{}", q.num, q.den),
        PointValue::Algebraic { root, .. } => match root.as_ref() {
            RootOf::Real(r) => real_decimal(&mut Ctx::new(TEST_BUDGET, TEST_BUDGET), r, 9).unwrap(),
            RootOf::Complex(_) => "algebraic".into(),
        },
        PointValue::Expression(_) => "expression".into(),
        PointValue::Root(_) => "root".into(),
    }
}

fn points_digits(o: &EquationOutcome) -> Vec<Vec<String>> {
    match solved(o).0 {
        SolutionSet::Finite { points, .. } => points.iter().map(|p| p.iter().map(digits).collect()).collect(),
        other => panic!("{}", other.kind()),
    }
}

#[test]
fn four_rational_points() {
    assert_eq!(
        run(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],5],["Equal",["Multiply","x","y"],2]]"#),
        "{(-2, -1), (-1, -2), (1, 2), (2, 1)}"
    );
}

#[test]
fn plus_minus_root_2_over_2_with_radical_forms() {
    let (r, _) = run_in(
        r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],1],["Equal","x","y"]]"#,
        &["x", "y"],
        Domain::Real,
    );
    assert_eq!(
        points_digits(&r.outcome),
        [["-0.707106781", "-0.707106781"], ["0.707106781", "0.707106781"]]
    );
    let SolutionSet::Finite { points, .. } = solved(&r.outcome).0 else {
        unreachable!()
    };
    assert!(points.iter().all(|p| {
        p.iter()
            .all(|v| matches!(v, PointValue::Algebraic { form: Some(_), .. }))
    }));
}

#[test]
fn a_cubic_eliminant_gives_root_coordinates() {
    let (r, _) = run_in(
        r#"["And",["Equal",["Add",["Power","x",3],["Multiply",-1,"x"],-1],0],["Equal","y",["Power","x",2]]]"#,
        &["x", "y"],
        Domain::Real,
    );
    assert_eq!(points_digits(&r.outcome), [["1.324717957", "1.754877666"]]);
}

#[test]
fn complex_only_solutions() {
    let json = r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],-1],["Equal","x","y"]]"#;
    assert_eq!(run(json), "empty");
    assert_eq!(
        run_in(json, &["x", "y"], Domain::Complex).1,
        "{(≈0.000000+0.707107i, ≈0.000000+0.707107i), (≈0.000000-0.707107i, ≈0.000000-0.707107i)}"
    );
}

#[test]
fn katsura_3_has_four_real_solutions() {
    let (r, _) = run_in(KATSURA, &["x", "y", "z"], Domain::Real);
    // Reference: SymPy solve and mpmath findroot (independent of this code).
    assert_eq!(
        points_digits(&r.outcome),
        [
            ["0.226540920", "0.113270460", "0.273459080"],
            ["1/3", "0/1", "1/3"],
            ["0.630601937", "0.315300969", "-0.130601937"],
            ["1/1", "0/1", "0/1"],
        ]
    );
}

#[test]
fn exclusions_are_exact() {
    assert_eq!(
        run(r#"["And",["Equal",["Divide",1,"x"],"y"],["Equal",["Add",["Power","x",2],["Power","y",2]],2]]"#),
        "{(-1, -1), (1, 1)}"
    );
    assert_eq!(
        run(r#"["And",["Equal",["Multiply","x","y"],1],["Equal","x",0]]"#),
        "empty"
    );
}

const CIRCLE: &str = r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#;

#[test]
fn the_circle_has_two_branches() {
    let (r, t) = run_in(CIRCLE, &["x", "y"], Domain::Real);
    assert!(matches!(solved(&r.outcome).0, SolutionSet::Union(_)));
    // TypeScript's /: y free, nonnegative .* ∪ .*: y free, nonnegative/.
    let a = t.find(": y free, nonnegative ").unwrap_or_else(|| panic!("{t}"));
    let b = a + t[a..].find(" ∪ ").unwrap_or_else(|| panic!("{t}"));
    assert!(t[b..].contains(": y free, nonnegative"), "{t}");
    assert!(!run_in(CIRCLE, &["x", "y"], Domain::Complex).1.contains("nonnegative"));
}

#[test]
fn x_y_equal_0_splits_and_a_curve_in_three_unknowns() {
    assert_eq!(
        run(r#"["Equal",["Multiply","x","y"],0]"#),
        r#"{("x", "y") : x, y free, equal 0 "y"} ∪ {(0, "y") : y free, not-equal 0 "y"}"#
    );
    assert_eq!(
        run_in(
            r#"["And",["Equal",["Add",["Power","x",2],["Multiply",-1,"y"]],0],["Equal",["Add","z",["Multiply",-1,"x"]],0]]"#,
            &["x", "y", "z"],
            Domain::Real
        )
        .1,
        r#"{("z", ["Power","z",2], "z") : z free}"#
    );
}

#[test]
fn kernels_by_elimination() {
    assert_eq!(
        run(r#"["And",["Equal",["Add",["Exp","x"],"y"],3],["Equal","y",1]]"#),
        r#"{(["Ln",2], 1)}"#
    );
    assert_eq!(
        run(r#"["And",["Equal",["Add",["Ln","x"],"y"],0],["Equal","y",-1]]"#),
        r#"{(["Exp",1], -1)}"#
    );
    assert_eq!(run(r#"["Equal","y",["Exp","x"]]"#), r#"{("x", ["Exp","x"]) : x free}"#);
}

#[test]
fn sin_x_equal_y_gives_families_or_the_origin() {
    assert_eq!(
        run(r#"["And",["Equal",["Sin","x"],"y"],["Equal",["Multiply",2,"y"],1]]"#),
        r#"{["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",1,6],"Pi"]], ["Rational",1,2] : k ∈ ℤ} ∪ {["Add",["Multiply",2,"Pi","k"],["Multiply",["Rational",5,6],"Pi"]], ["Rational",1,2] : k ∈ ℤ}"#
    );
    assert_eq!(
        run(r#"["And",["Equal",["Sin","x"],"y"],["Equal",["Add","x","y"],0]]"#),
        "{(0, 0)}"
    );
}

#[test]
fn over_c_e_to_the_x_equal_y() {
    assert_eq!(
        run_in(
            r#"["And",["Equal",["Exp","x"],"y"],["Equal","y",2]]"#,
            &["x", "y"],
            Domain::Complex
        )
        .1,
        r#"{["Add",["Multiply",2,"Pi","k","ImaginaryUnit"],["Ln",2]], 2 : k ∈ ℤ}"#
    );
}

#[test]
fn certified_numerics_asks_for_range_rows_when_unbounded() {
    let t = setup(r#"["And",["Equal",["Add",["Exp","x"],["Sin","y"]],1],["Equal",["Add",["Exp","y"],["Sin","x"]],1]]"#)
        .text();
    assert!(
        t.starts_with("incomplete-implementation: EQUATION-CERTIFIED-NUMERICS1: the solutions are not bounded in x and y; add range rows"),
        "{t}"
    );
}

#[test]
fn nonlinear_verifier_rejects_tampering() {
    let mut p =
        setup(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],5],["Equal",["Multiply","x","y"],2]]"#);
    let SolutionSet::Finite { variables, points } = solved(&p.outcome).0.clone() else {
        panic!("not finite")
    };
    let finite = |points: Vec<Vec<PointValue>>| SolutionSet::Finite {
        variables: variables.clone(),
        points,
    };
    let o = p.with_set(finite(points[1..].to_vec()));
    rejects(p.verify(&o), &["number of points"]);
    // Right count, but one solution claimed twice and another dropped (no re-derivation runs for finite answers).
    let mut twice = vec![points[0].clone()];
    twice.extend(points[..points.len() - 1].iter().cloned());
    let o = p.with_set(finite(twice));
    rejects(p.verify(&o), &["claimed twice"]);
    let mut mixed = vec![vec![points[0][0].clone(), points[1][1].clone()]];
    mixed.extend(points[1..].iter().cloned());
    let o = p.with_set(finite(mixed));
    rejects(p.verify(&o), &["does not satisfy"]);
    let o = EquationOutcome::Empty {
        proof: Box::new(solved(&p.outcome).1.clone()),
    };
    rejects(p.verify(&o), &["number of points", "different outcome"]);
    let mut c = setup(CIRCLE);
    let SolutionSet::Union(sets) = solved(&c.outcome).0.clone() else {
        panic!("not a union")
    };
    let o = c.with_set(sets[0].clone());
    rejects(c.verify(&o), &["misses a point"]);
    assert_eq!(c.s.ctx.refutation(), Some("x = 1, y = 0"));
}

#[test]
fn katsura_stops_on_its_work_limit() {
    let r = setup_with(
        ExpressionStore::new(Ctx::new(20_000, TEST_BUDGET)),
        KATSURA,
        &["x", "y", "z"],
        Domain::Real,
    );
    assert!(matches!(r.outcome, EquationOutcome::Resource(Stop::Work)));
}

// ---- verify-zero-dim.test.ts ----

const DEGREE_7: &str = "x^3y^2+x=4y ; x+y=7-x^2 | x,y";

fn degree_7(domain: &str, work: u64) -> Setup {
    let (mut s, problem, _) = lowered_with(&format!("{DEGREE_7} | {domain}"), Some(work));
    let outcome = decide_equation(&mut s, &problem).unwrap();
    assert!(
        matches!(
            outcome,
            EquationOutcome::Solved {
                set: SolutionSet::Finite { .. },
                ..
            }
        ),
        "{outcome:?}"
    );
    Setup { s, problem, outcome }
}

#[test]
fn the_degree_7_system_verifies_in_one_number_field() {
    // TypeScript decides in about 0.35M (ℝ) and 4.5M (ℂ) work units and verifies in about 0.2M and 0.45M.
    for (domain, budget, count) in [("real", 2_000_000, 1), ("complex", 8_000_000, 7)] {
        let mut r = degree_7(domain, budget);
        let SolutionSet::Finite { points, .. } = solved(&r.outcome).0 else {
            unreachable!()
        };
        assert_eq!(points.len(), count, "{domain}");
        let o = r.outcome.clone();
        let _ = r.verify(&o).unwrap_or_else(|e| panic!("{domain}: {e:?}"));
    }
}

#[test]
fn the_number_field_check_rejects_a_mixed_point_a_conjugate_and_a_missing_point() {
    let mut r = degree_7("complex", 20_000_000);
    let SolutionSet::Finite { variables, points } = solved(&r.outcome).0.clone() else {
        unreachable!()
    };
    let finite = |points: Vec<Vec<PointValue>>| SolutionSet::Finite {
        variables: variables.clone(),
        points,
    };
    let mut swapped = vec![vec![points[0][0].clone(), points[1][1].clone()]];
    swapped.extend(points[1..].iter().cloned());
    let o = r.with_set(finite(swapped));
    rejects(r.verify(&o), &["does not satisfy"]);
    let is_complex = |p: &Vec<PointValue>| matches!(&p[1], PointValue::Algebraic { root, .. } if matches!(root.as_ref(), RootOf::Complex(_)));
    let complex = points.iter().position(is_complex).expect("a complex point");
    let partner = points
        .iter()
        .enumerate()
        .position(|(i, p)| i != complex && is_complex(p))
        .expect("its partner");
    let mixed: Vec<Vec<PointValue>> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if i == complex {
                vec![p[0].clone(), points[partner][1].clone()]
            } else {
                p.clone()
            }
        })
        .collect();
    let o = r.with_set(finite(mixed));
    rejects(r.verify(&o), &["does not satisfy"]);
    let o = r.with_set(finite(points[1..].to_vec()));
    rejects(r.verify(&o), &["number of points"]);
}

#[test]
fn the_number_field_check_refutes_a_representation_whose_points_miss_the_system() {
    // W2e step 1: substituting the rational form g₁^δ·e(g/g₁) mod f is what proves the representation's points are
    // solutions. A tampered multiplication matrix (y acting as x) gives a representation whose points are not.
    use crate::core::representation::evaluate::EvaluationDomain;
    use crate::core::systems::groebner::{Order, Term, groebner, normalize};
    use crate::core::systems::verify_zero_dim::verify_points_in_number_field;
    use crate::core::systems::zero_dim::{hermite, multiplication, quotient, rank_signature};
    let mut p =
        setup(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],5],["Equal",["Multiply","x","y"],2]]"#);
    let SolutionSet::Finite { points, .. } = solved(&p.outcome).0.clone() else {
        panic!("not finite")
    };
    let ctx = &mut p.s.ctx;
    let mut term = |c: i64, e: [u64; 2]| Term {
        c: rational(ctx, BigInt::from(c), BigInt::ONE).unwrap(),
        e: e.to_vec(),
    };
    let f1 = [term(1, [2, 0]), term(1, [0, 2]), term(-5, [0, 0])];
    let f2 = [term(1, [1, 1]), term(-2, [0, 0])];
    let extended = vec![
        normalize(ctx, Order::Grevlex, &f1).unwrap(),
        normalize(ctx, Order::Grevlex, &f2).unwrap(),
    ];
    let g = groebner(ctx, Order::Grevlex, &extended).unwrap();
    let q = quotient(ctx, Order::Grevlex, &g, 2).unwrap().expect("zero-dimensional");
    let x = multiplication(ctx, &q, &[1, 0]).unwrap();
    let y = multiplication(ctx, &q, &[0, 1]).unwrap();
    let h = hermite(ctx, &q, &[x.clone(), y.clone()]).unwrap();
    let (rank, _, _) = rank_signature(ctx, &h).unwrap();
    assert_eq!(rank, 4);
    let real = EvaluationDomain::Real;
    let ok = verify_points_in_number_field(&mut p.s, real, &[x.clone(), y], rank, &extended, &points, 2);
    assert!(matches!(ok, Ok(true)), "{ok:?}");
    let tampered = verify_points_in_number_field(&mut p.s, real, &[x.clone(), x], rank, &extended, &points, 2);
    rejects(tampered.map(|_| ()), &["representation does not satisfy"]);
}

#[test]
fn the_number_field_check_refutes_a_near_miss_and_a_point_claimed_twice() {
    // W2e step 1: a claimed coordinate is the eliminant's root its disk singles out only when its defining polynomial
    // is that root's factor, so a rational within 10⁻⁹ of an irrational coordinate is refused; and two claimed points
    // cannot use one solution.
    use crate::core::representation::evaluate::EvaluationDomain;
    use crate::core::systems::groebner::{Order, Term, groebner, normalize};
    use crate::core::systems::verify_zero_dim::verify_points_in_number_field;
    use crate::core::systems::zero_dim::{hermite, multiplication, quotient, rank_signature};
    let mut p =
        setup(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],3],["Equal",["Multiply","x","y"],1]]"#);
    let SolutionSet::Finite { points, .. } = solved(&p.outcome).0.clone() else {
        panic!("not finite")
    };
    let ctx = &mut p.s.ctx;
    let mut term = |c: i64, e: [u64; 2]| Term {
        c: rational(ctx, BigInt::from(c), BigInt::ONE).unwrap(),
        e: e.to_vec(),
    };
    let f1 = [term(1, [2, 0]), term(1, [0, 2]), term(-3, [0, 0])];
    let f2 = [term(1, [1, 1]), term(-1, [0, 0])];
    let extended = vec![
        normalize(ctx, Order::Grevlex, &f1).unwrap(),
        normalize(ctx, Order::Grevlex, &f2).unwrap(),
    ];
    let g = groebner(ctx, Order::Grevlex, &extended).unwrap();
    let q = quotient(ctx, Order::Grevlex, &g, 2).unwrap().expect("zero-dimensional");
    let vars = vec![
        multiplication(ctx, &q, &[1, 0]).unwrap(),
        multiplication(ctx, &q, &[0, 1]).unwrap(),
    ];
    let h = hermite(ctx, &q, &vars).unwrap();
    let (rank, _, _) = rank_signature(ctx, &h).unwrap();
    assert_eq!(rank, 4);
    let real = EvaluationDomain::Real;
    let ok = verify_points_in_number_field(&mut p.s, real, &vars, rank, &extended, &points, 2);
    assert!(matches!(ok, Ok(true)), "{ok:?}");
    // The first coordinate of the first point, replaced by its 9-digit decimal: a rational, not the root.
    let decimal = digits(&points[0][0]);
    assert!(decimal.contains('.'), "{decimal}");
    let scaled: i64 = decimal.replace('.', "").parse().expect("a decimal");
    let near = rational(&mut p.s.ctx, BigInt::from(scaled), BigInt::from(1_000_000_000i64)).unwrap();
    let mut tampered = points.clone();
    tampered[0][0] = PointValue::Rational(near);
    let r = verify_points_in_number_field(&mut p.s, real, &vars, rank, &extended, &tampered, 2);
    rejects(r.map(|_| ()), &["does not satisfy", "meets no root"]);
    let mut twice = points.clone();
    twice[1] = points[0].clone();
    let r = verify_points_in_number_field(&mut p.s, real, &vars, rank, &extended, &twice, 2);
    rejects(r.map(|_| ()), &["does not satisfy"]);
}

#[test]
fn the_modular_route_claims_its_representation_and_the_verifier_proves_the_claim() {
    // W2e step 2 (decisions 79, 80): a radical system in shape position takes the modular route; its outcome carries
    // the representation, which the verifier proves against its own quotient instead of recomputing. Each kind of
    // tampered claim is refused.
    use std::sync::Arc;

    use crate::core::algebra::rational::r_add;
    use crate::core::representation::transform::RurClaim;
    let mut p =
        setup(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],5],["Equal",["Multiply","x","y"],2]]"#);
    let claim = solved(&p.outcome).1.rur.clone().expect("a claimed representation");
    assert_eq!(claim.f.len(), 5, "four simple solutions");
    let outcome = p.outcome.clone();
    let _ = p.verify(&outcome).unwrap();
    let with = |p: &Setup, c: RurClaim| {
        let mut proof = solved(&p.outcome).1.clone();
        proof.rur = Some(Arc::new(c));
        EquationOutcome::Solved {
            set: solved(&p.outcome).0.clone(),
            proof: Box::new(proof),
        }
    };
    let one = rational(&mut p.s.ctx, BigInt::ONE, BigInt::ONE).unwrap();
    // f moved by one in its constant term.
    let mut c = (*claim).clone();
    c.f[0] = r_add(&mut p.s.ctx, &c.f[0], &one).unwrap();
    let o = with(&p, c);
    rejects(p.verify(&o), &["separating", "does not satisfy", "denominator meets"]);
    // y's numerator given as x's.
    let mut c = (*claim).clone();
    c.g[1] = c.g[0].clone();
    let o = with(&p, c);
    rejects(p.verify(&o), &["separating", "does not satisfy"]);
    // Another separating form with the same points: only the separating identity can refuse it.
    let mut c = (*claim).clone();
    c.cs[1] = r_add(&mut p.s.ctx, &c.cs[1], &one).unwrap();
    let o = with(&p, c);
    rejects(p.verify(&o), &["separating element is not reproduced"]);
    // g and g₁ both times f: the identities hold trivially modulo f, and only gcd(f, g₁) = 1 refuses it.
    let mut c = (*claim).clone();
    let ctx = &mut p.s.ctx;
    c.g =
        c.g.iter()
            .map(|gv| crate::core::algebra::polynomial::mul::<QQ>(ctx, gv, &claim.f).unwrap())
            .collect();
    c.g1 = crate::core::algebra::polynomial::mul::<QQ>(ctx, &c.g1, &claim.f).unwrap();
    let o = with(&p, c);
    rejects(p.verify(&o), &["denominator meets"]);
    // A representation of degree 5 for a quotient of dimension 4.
    let mut c = (*claim).clone();
    c.f.insert(0, one.clone());
    let o = with(&p, c);
    rejects(p.verify(&o), &["degree is not the dimension"]);
    // x's eliminant (X−1)(X−2), which misses x = −1 and x = −2.
    let mut c = (*claim).clone();
    let r = |s: &mut Setup, n: i64| rational(&mut s.s.ctx, BigInt::from(n), BigInt::ONE).unwrap();
    c.eliminants[0] = vec![r(&mut p, 2), r(&mut p, -3), r(&mut p, 1)];
    let o = with(&p, c);
    rejects(p.verify(&o), &["eliminant does not vanish"]);
    // No eliminants at all.
    let mut c = (*claim).clone();
    c.eliminants.clear();
    let o = with(&p, c);
    rejects(p.verify(&o), &["lacks an eliminant"]);
    // Another system's representation (x² + y² = 3, xy = 1).
    let other =
        setup(r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],3],["Equal",["Multiply","x","y"],1]]"#);
    let c = (*solved(&other.outcome).1.rur.clone().expect("a claim")).clone();
    let o = with(&p, c);
    rejects(p.verify(&o), &["representation does not satisfy"]);
}

#[test]
fn the_verifier_follows_the_solvers_recipe_and_refuses_tampered_ones() {
    // W2e step 3 (decisions 85, 86): the solver's basis is certified from a signature run modulo a prime, and its
    // recipe travels with the outcome. The verifier rebuilds the basis over ℚ from it and checks the cover criterion;
    // a tampered recipe fails, and with no recipe the tracked cofactors still decide.
    use std::sync::Arc;

    use crate::core::systems::signature::{Outcome, Step};
    let mut p = setup(r#"["And",["Equal",["Multiply","x","y"],2],["Equal",["Power","x",2],4]]"#);
    assert_eq!(p.text(), "{(-2, -1), (2, 1)}");
    let steps: Vec<Step> = (*solved(&p.outcome).1.recipe.clone().expect("a recipe")).clone();
    let outcome = p.outcome.clone();
    let _ = p.verify(&outcome).unwrap();
    let with = |p: &Setup, recipe: Option<Vec<Step>>| {
        let mut proof = solved(&p.outcome).1.clone();
        proof.recipe = recipe.map(Arc::new);
        EquationOutcome::Solved {
            set: solved(&p.outcome).0.clone(),
            proof: Box::new(proof),
        }
    };
    // The last step dropped: a J-pair is left uncovered.
    let mut s = steps.clone();
    s.pop();
    let o = with(&p, Some(s));
    rejects(p.verify(&o), &["not covered", "signature is missing"]);
    // An element called a syzygy.
    let mut s = steps.clone();
    let last = s
        .iter()
        .rposition(|x| x.outcome == Outcome::Element)
        .expect("an element");
    s[last].outcome = Outcome::Syzygy;
    let o = with(&p, Some(s));
    rejects(p.verify(&o), &["does not reduce to zero"]);
    // No steps at all.
    let o = with(&p, Some(Vec::new()));
    rejects(p.verify(&o), &["signature is missing"]);
    // No recipe: the tracked cofactors decide, and the answer still verifies.
    let o = with(&p, None);
    let _ = p.verify(&o).unwrap();
}

#[test]
fn a_system_with_a_double_solution_takes_the_route_over_q() {
    // W2e step 2 (decision 80): x² = 0, y = 1 is not radical, so no χ_t is square-free and the route over ℚ (Hermite
    // count, its own representation) answers, with no claim for the verifier.
    let (r, text) = run_in(
        r#"["And",["Equal",["Power","x",2],0],["Equal","y",1]]"#,
        &["x", "y"],
        Domain::Real,
    );
    assert_eq!(text, "{(0, 1)}");
    assert!(solved(&r.outcome).1.rur.is_none());
}

#[test]
fn the_modular_route_gives_each_coordinate_its_own_eliminant() {
    // W2e step 2: x = ±√2, y = 1 ± √2. The eliminants are x² − 2 and y² − 2y − 1, each the minimal polynomial of
    // its own coordinate's power sums.
    let (r, text) = run_in(
        r#"["And",["Equal",["Power","x",2],2],["Equal","y",["Add","x",1]]]"#,
        &["x", "y"],
        Domain::Real,
    );
    assert_eq!(text, "{(≈-1.414214, ≈-0.414214), (≈1.414214, ≈2.414214)}");
    let claim = solved(&r.outcome).1.rur.clone().expect("a claimed representation");
    let mut s = store();
    let q = |s: &mut ExpressionStore, n: i64| rational(&mut s.ctx, BigInt::from(n), BigInt::ONE).unwrap();
    let x = vec![q(&mut s, -2), q(&mut s, 0), q(&mut s, 1)];
    let y = vec![q(&mut s, -1), q(&mut s, -2), q(&mut s, 1)];
    assert_eq!(claim.eliminants, vec![x, y]);
}

/// EQUATION-CHECK1 part 1: x + 9y = 6z, 6x + y = 9/(xy) leaves one equation, irreducible and cubic in two of its
/// unknowns. Solved for either of those the triangular route can only refuse, and before the check it spent 9.2
/// billion units on the way. The answer now comes within one small limit whatever the order of the unknowns.
#[test]
fn an_irreducible_cubic_is_refused_before_its_work_in_every_order_of_the_unknowns() {
    const SYSTEM: &str = r#"["And",["Equal",["Add","x",["Multiply",9,"y"]],["Multiply",6,"z"]],["Equal",["Add",["Multiply",6,"x"],"y"],["Divide",9,["Multiply","x","y"]]]]"#;
    let orders = [
        ["x", "y", "z"],
        ["x", "z", "y"],
        ["y", "x", "z"],
        ["y", "z", "x"],
        ["z", "x", "y"],
        ["z", "y", "x"],
    ];
    for targets in orders {
        let limited = ExpressionStore::new(Ctx::new(5_000_000, TEST_BUDGET));
        let r = setup_with(limited, SYSTEM, &targets, Domain::Real);
        assert!(
            matches!(r.outcome, EquationOutcome::Solved { .. }),
            "{targets:?}: {:?}",
            r.outcome.kind()
        );
    }
}

/// The odd degree the solver does answer keeps the triangular route: a pure power.
#[test]
fn a_pure_power_keeps_its_closed_form() {
    assert_eq!(
        run(r#"["Equal",["Power","x",3],["Multiply",2,"y"]]"#),
        r#"{(["Multiply",["Power","y",["Rational",1,3]],["Power",2,["Rational",1,3]]], "y") : y free}"#
    );
}

/// Rows that only exclude values: proven over ℝ and ℂ, denominators included; a condition too few, too many or moved is
/// not proven.
#[test]
fn unequal_rows_are_proven_by_their_factors() {
    for domain in [Domain::Real, Domain::Complex] {
        for json in [
            r#"["NotEqual",["Subtract","x","y"],0]"#,
            r#"["NotEqual",["Divide",1,["Multiply",15,"x",["Add","x","y"]]],0]"#,
            r#"["And",["NotEqual",["Multiply","x","y"],1],["NotEqual","x",2]]"#,
        ] {
            let mut p = setup_with(store(), json, &["x", "y"], domain);
            let o = p.outcome.clone();
            assert_eq!(p.verify(&o).unwrap(), Evidence::Proven, "{json}");
            let SolutionSet::Parametric {
                variables,
                values,
                free_parameters,
                constraints,
            } = solved(&p.outcome).0.clone()
            else {
                panic!("{json}: every unknown free");
            };
            let more = Condition::unary(ConditionKind::Nonzero, p.s.symbol("y").unwrap());
            for wrong in [constraints[1..].to_vec(), [constraints.clone(), vec![more]].concat()] {
                let o = p.with_set(SolutionSet::Parametric {
                    variables: variables.clone(),
                    values: values.clone(),
                    free_parameters: free_parameters.clone(),
                    constraints: wrong,
                });
                assert!(p.verify(&o).is_err(), "{json}");
            }
        }
    }
}

/// W3a task 2: x + y = s, xy = p is symmetric: x and y are the roots of T² − sT + p, in both orders.
#[test]
fn symmetric_unknowns_are_the_roots_of_one_polynomial() {
    let json = r#"["And",["Equal",["Add","x","y"],"s"],["Equal",["Multiply","x","y"],"p"]]"#;
    let (mut r, text) = run_in(json, &["x", "y"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("s", 2), ("p", 1)]), "{(1, 1)}", "{text}");
    assert_eq!(r.at(&[("s", 3), ("p", 2)]), "{(1, 2), (2, 1)}", "{text}");
    assert_eq!(r.at(&[("s", 0), ("p", 1)]), "{}", "{text}");
    let direct = crate::core::systems::symmetric::decide_by_symmetry(&mut r.s, &r.problem).unwrap();
    assert!(direct.is_some(), "{text}");
}

/// W3a task 2: x + y = 1, x² + y² = a. T² − T + (1 − a)/2 has its two root formulas on a ≥ 1/2, meeting at a = 1/2; both
/// orders are taken there too (a point on the boundary once counted each formula as a double root, and the checker
/// caught the empty answer).
#[test]
fn symmetric_unknowns_with_root_formulas_that_meet() {
    let json = r#"["And",["Equal",["Add","x","y"],1],["Equal",["Add",["Power","x",2],["Power","y",2]],"a"]]"#;
    let (mut r, text) = run_in(json, &["x", "y"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("a", 1)]), "{(0, 1), (1, 0)}", "{text}");
    assert_eq!(r.at(&[("a", 5)]), "{(-1, 2), (2, -1)}", "{text}");
    assert_eq!(r.at(&[("a", 0)]), "{}", "{text}");
}

/// W3a task 3: x³ + ax + b and x³ + bx + a have conditions as signs of 4a³ + 27b² (and 4b³ + 27a²): four cases each,
/// proven, whatever the letters are called (the second was refused: a bound of degree 3 in the other letter).
#[test]
fn conditions_on_two_letters_are_signs_and_letter_names_do_not_decide() {
    for (json, swap) in [
        (r#"["Equal",["Add",["Power","x",3],["Multiply","a","x"],"b"],0]"#, false),
        (r#"["Equal",["Add",["Power","x",3],["Multiply","b","x"],"a"],0]"#, true),
    ] {
        let (mut r, text) = run_in(json, &["x"], Domain::Real);
        let o = r.outcome.clone();
        assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
        let EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } = &r.outcome
        else {
            panic!("not a case tree: {text}");
        };
        assert_eq!(cases.len(), 4, "{text}");
        let at = |a: i64, b: i64| {
            if swap {
                [("a", b), ("b", a)]
            } else {
                [("a", a), ("b", b)]
            }
        };
        assert_eq!(r.at(&at(-3, 2)), "{-2, 1}", "{text}");
        assert_eq!(r.at(&at(0, 0)), "{0}", "{text}");
        assert_eq!(r.at(&at(-1, 0)), "{-1, 0, 1}", "{text}");
        assert_eq!(r.at(&at(1, 0)), "{0}", "{text}");
    }
}

/// A cell of the letters inside a merged region is a cell of its own (W3a task 3). For x³ − ax² + bx − 1 the region
/// with one real root covers a = b = 3, where the cubic is (x − 1)³ and the discriminant vanishes; the walk once read
/// the cells of a neighbouring stack there and missed it, and the answer's boundary case failed its check. Today's
/// bounds refuse this cubic; the root-counting polynomials (the subresultants of f and f′) answer it in four cases, and
/// the checker proves them within its work cap of 150 million (owner's choice, 2026-12-25).
#[test]
fn a_triple_point_inside_a_merged_region_is_a_cell_of_its_own() {
    let json =
        r#"["Equal",["Add",["Power","x",3],["Negate",["Multiply","a",["Power","x",2]]],["Multiply","b","x"],-1],0]"#;
    let mut r = setup_with(store(), json, &["x"], Domain::Real);
    let o = r.outcome.clone();
    let evidence = r.verify(&o).unwrap();
    let text = r.text();
    assert_eq!(evidence, Evidence::Proven, "{text}");
    let EquationOutcome::Solved {
        set: SolutionSet::CaseTree(cases),
        ..
    } = &r.outcome
    else {
        panic!("not a case tree: {text}");
    };
    assert_eq!(cases.len(), 4, "{text}");
    let mut at = |a: i64, b: i64| r.at(&[("a", a), ("b", b)]);
    assert_eq!(at(3, 3), "{1}", "{text}");
    assert_eq!(at(0, 0), "{1}", "{text}");
    assert_eq!(at(1, 1), "{1}", "{text}");
    assert_eq!(at(-1, -1), "{-1, 1}", "{text}");
    assert_eq!(at(5, 5), "{≈0.267949, 1, ≈3.732051}", "{text}");
    assert_eq!(at(0, -3), "{≈-1.532089, ≈-0.347296, ≈1.879385}", "{text}");
}

/// W3a tasks 2 and 3: Vieta's system x + y + z = a, xy + yz + zx = b, xyz = c. Its unknowns are the roots of
/// T³ − aT² + bT − c, decided with sign conditions: three roots in every order where the discriminant is positive; the
/// double root d = (ab − 9c)/(2(a² − 3b)) and the simple root a − 2d where it vanishes and b ≠ a²/3; the triple root a/3
/// where b = a²/3 and c = a³/27 (design §3). The checker's second decomposition agrees at every cell; its proof of six
/// variables stops at the proof's own work cap, so the evidence is "tested" (recorded for the owner's list).
#[test]
fn vieta_system_by_the_roots_of_one_cubic() {
    let json = r#"["And",["Equal",["Add","x","y","z"],"a"],["Equal",["Add",["Multiply","x","y"],["Multiply","y","z"],["Multiply","x","z"]],"b"],["Equal",["Multiply","x","y","z"],"c"]]"#;
    let (mut r, text) = run_in(json, &["x", "y", "z"], Domain::Real);
    let o = r.outcome.clone();
    let evidence = r.verify(&o).unwrap();
    assert!(
        matches!(evidence, Evidence::Proven | Evidence::Tested),
        "{evidence:?}: {text}"
    );
    let EquationOutcome::Solved {
        set: SolutionSet::CaseTree(cases),
        ..
    } = &r.outcome
    else {
        panic!("not a case tree: {text}");
    };
    assert_eq!(cases.len(), 4, "{text}");
    let mut at = |a: i64, b: i64, c: i64| r.at(&[("a", a), ("b", b), ("c", c)]);
    assert_eq!(
        at(6, 11, 6),
        "{(1, 2, 3), (1, 3, 2), (2, 1, 3), (2, 3, 1), (3, 1, 2), (3, 2, 1)}",
        "{text}"
    );
    assert_eq!(at(4, 5, 2), "{(1, 1, 2), (1, 2, 1), (2, 1, 1)}", "{text}");
    assert_eq!(at(3, 3, 1), "{(1, 1, 1)}", "{text}");
    assert_eq!(at(0, 0, 0), "{(0, 0, 0)}", "{text}");
    assert_eq!(at(0, 1, 0), "{}", "{text}");
}

/// A case whose equations are powers still gives its values: where every root meets, the discriminant is a square in
/// the letters. x³ − ax² + bx − c = 0 has the root a/3 where b = a²/3 and (27c − a³)² = 0, and x³ − ax² + bx − 1 = 0
/// the root 1 where b = a²/3 and (a³ − 27)² = 0; both were shown as "the smallest real root of …" (found while the
/// benchmark was written).
#[test]
fn a_triple_root_is_a_value_in_one_unknown_too() {
    for (last, at, want) in [
        (r#""c""#, [("a", 3), ("b", 3), ("c", 1)], "{1}"),
        ("1", [("a", 3), ("b", 3), ("c", 0)], "{1}"),
    ] {
        let json = format!(
            r#"["Equal",["Add",["Power","x",3],["Negate",["Multiply","a",["Power","x",2]]],["Multiply","b","x"],["Negate",{last}]],0]"#
        );
        let mut r = setup_with(store(), &json, &["x"], Domain::Real);
        let o = r.outcome.clone();
        assert_eq!(r.verify(&o).unwrap(), Evidence::Proven);
        let text = r.text();
        let EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } = &r.outcome
        else {
            panic!("not a case tree: {text}");
        };
        let values = cases.iter().filter(|c| {
            matches!(&c.set, SolutionSet::Finite { points, .. }
                if points.len() == 1 && !matches!(points[0][0], PointValue::Root(_)))
        });
        assert_eq!(values.count(), 1, "{text}");
        assert_eq!(r.at(&at), want, "{text}");
    }
}

/// The names of the letters do not decide (W3a, owner's decision 17). x³ + ax² + bx + c = 0, and the same problem with
/// its letters reversed (a³ + xa² + ca + b = 0 for a), were answered and refused, then answered and only tested: the
/// decomposition took the letters alphabetically, and in the order b, c, x the leading coefficient −4b split at b = 0.
/// The letters now take the order of their polynomials, in the solver for the problems only W3a answers and always in
/// the checker: both give the same four cases, and both are proven.
#[test]
fn reversed_letters_give_the_same_cases_and_the_same_proof() {
    let original = r#"["Equal",["Add",["Power","x",3],["Multiply","a",["Power","x",2]],["Multiply","b","x"],"c"],0]"#;
    let reversed = r#"["Equal",["Add",["Power","a",3],["Multiply","x",["Power","a",2]],["Multiply","c","a"],"b"],0]"#;
    for (json, target) in [(original, "x"), (reversed, "a")] {
        let mut r = setup_with(store(), json, &[target], Domain::Real);
        let o = r.outcome.clone();
        let evidence = r.verify(&o).unwrap();
        let text = r.text();
        assert_eq!(evidence, Evidence::Proven, "{text}");
        let EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } = &r.outcome
        else {
            panic!("not a case tree: {text}");
        };
        assert_eq!(cases.len(), 4, "{text}");
    }
}

/// A case's own copy of the branch condition g = 0 is said once: ax + by = c beside the circle had both −b = 0 and
/// b = 0 in one case.
#[test]
fn a_branch_condition_is_not_said_twice() {
    let json = r#"["And",["Equal",["Add",["Multiply","a","x"],["Multiply","b","y"]],"c"],["Equal",["Add",["Power","x",2],["Power","y",2]],1]]"#;
    let mut r = setup_with(store(), json, &["x", "y"], Domain::Real);
    let text = r.text();
    let EquationOutcome::Solved {
        set: SolutionSet::CaseTree(cases),
        ..
    } = r.outcome.clone()
    else {
        panic!("not a case tree: {text}");
    };
    for case in &cases {
        let mut differences = Vec::new();
        for c in &case.conditions {
            let d = match c.other {
                Some(o) => r.s.sub(c.expr, o).unwrap(),
                None => c.expr,
            };
            let minus = r.s.neg(d).unwrap();
            assert!(
                !differences.contains(&d) && !differences.contains(&minus),
                "a condition twice in one case: {text}"
            );
            differences.push(d);
        }
    }
}

/// Where the best letter order refuses, the next one is tried (owner, 2026-12-25): x⁴ − x² + ax + b is answered in
/// the order (a, b) although (b, a) ranks first and refuses; with its letters renamed it is answered the same way.
#[test]
fn the_next_letter_order_is_tried_where_the_best_refuses() {
    let original = r#"["Equal",["Add",["Power","x",4],["Multiply",-1,["Power","x",2]],["Multiply","a","x"],"b"],0]"#;
    let renamed = r#"["Equal",["Add",["Power","x",4],["Multiply",-1,["Power","x",2]],["Multiply","b","x"],"a"],0]"#;
    let mut counts = Vec::new();
    for json in [original, renamed] {
        let mut r = setup_with(store(), json, &["x"], Domain::Real);
        let text = r.text();
        let EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } = &r.outcome
        else {
            panic!("not answered: {text}");
        };
        counts.push(cases.len());
    }
    assert_eq!(counts[0], counts[1], "renaming the letters changed the number of cases");
}

/// The double-root formula of S₁ is used only on f's discriminant. x³ − 3x + a = 0 ∧ x > b in the order (b, a) has
/// the boundary b³ − 3b + a = 0, where the three roots stay distinct; the formula put there was refuted by the checker.
/// Now the order (b, a) answers it with signs, and it is proven.
#[test]
fn a_boundary_that_is_not_the_discriminant_keeps_numbered_roots() {
    let json = r#"["And",["Equal",["Add",["Power","x",3],["Multiply",-3,"x"],"a"],0],["Greater","x","b"]]"#;
    let (mut r, text) = run_in(json, &["x"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    // a = 2: (x − 1)²(x + 2); a = −2: (x + 1)²(x − 2).
    assert_eq!(r.at(&[("a", 2), ("b", 0)]), "{1}", "{text}");
    assert_eq!(r.at(&[("a", 2), ("b", -3)]), "{-2, 1}", "{text}");
    assert_eq!(r.at(&[("a", -2), ("b", -3)]), "{-1, 2}", "{text}");
    assert_eq!(r.at(&[("a", -2), ("b", 2)]), "{}", "{text}");
}

/// Hidden linear equations (decision 13): no row is linear in an unknown, but the certified basis in a block order,
/// unknowns before letters, holds a⁴x − b⁴ for x² = a⁴, x³ = b⁴ (and the polar line ax + by = 1 for the circle with
/// x² + y² = ax + by). The branch a = 0 keeps every row (`literature/hidden-linear-block.md`), and a family of
/// solutions inside it stays (E5).
#[test]
fn hidden_linear_equations_come_from_a_block_order_basis() {
    let json = r#"["And",["Equal",["Power","x",2],["Power","a",4]],["Equal",["Power","x",3],["Power","b",4]]]"#;
    let (mut r, text) = run_in(json, &["x"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("a", 4), ("b", 8)]), "{16}", "{text}");
    assert_eq!(r.at(&[("a", 2), ("b", 3)]), "{}", "{text}");
    assert_eq!(r.at(&[("a", 0), ("b", 0)]), "{0}", "{text}");
    assert_eq!(r.at(&[("a", 0), ("b", 1)]), "{}", "{text}");
    // x² = a⁴, ax³ = ab⁴: the basis holds a⁵x − ab⁴, and the line a = 0, x = 0 lies inside its branch a = 0. Dividing
    // the element by a would lose it.
    let family = r#"["And",["Equal",["Power","x",2],["Power","a",4]],["Equal",["Multiply","a",["Power","x",3]],["Multiply","a",["Power","b",4]]]]"#;
    let (mut r, text) = run_in(family, &["x"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    assert_eq!(r.at(&[("a", 0), ("b", 1)]), "{0}", "{text}");
    assert_eq!(r.at(&[("a", 1), ("b", 1)]), "{1}", "{text}");
    assert_eq!(r.at(&[("a", 1), ("b", 2)]), "{}", "{text}");
    let circle = r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],1],["Equal",["Add",["Power","x",2],["Power","y",2]],["Add",["Multiply","a","x"],["Multiply","b","y"]]]]"#;
    let (mut r, text) = run_in(circle, &["x", "y"], Domain::Real);
    let o = r.outcome.clone();
    assert!(
        matches!(r.verify(&o).unwrap(), Evidence::Proven | Evidence::Tested),
        "{text}"
    );
    assert_eq!(r.at(&[("a", 1), ("b", 0)]), "{(1, 0)}", "{text}");
    assert_eq!(r.at(&[("a", 0), ("b", 0)]), "{}", "{text}");
}

/// Signs of the decomposition's polynomials cannot tell every two answers of x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b apart, in
/// either order of its letters (`literature/numbered-roots.md`: (a, b) = (1, 2) has no solution, (2, 3/2) has two, with
/// the same signs on every candidate). Brown's derivatives (owner's decision 24) add b − a and b + a, and the answer is
/// ten sign cases, proven.
#[test]
fn derivatives_tell_apart_what_the_projection_cannot() {
    let json = r#"["And",["Equal",["Add",["Power","x",3],["Multiply",-3,["Power","a",2],"x"],["Multiply",2,["Power","a",3]],-1],0],["Greater","x","b"]]"#;
    let (mut r, text) = run_in(json, &["x"], Domain::Real);
    let o = r.outcome.clone();
    assert_eq!(r.verify(&o).unwrap(), Evidence::Proven, "{text}");
    let EquationOutcome::Solved {
        set: SolutionSet::CaseTree(cases),
        ..
    } = &r.outcome
    else {
        panic!("not a case tree: {text}");
    };
    assert_eq!(cases.len(), 10, "{text}");
    let mut at = |a: i64, b: i64| r.at(&[("a", a), ("b", b)]);
    assert_eq!(at(1, 2), "{}", "{text}");
    assert_eq!(at(2, 1), "{≈1.576535, ≈2.395426}", "{text}");
    assert_eq!(at(0, 0), "{1}", "{text}");
    assert_eq!(at(1, -2), "{≈-1.879385, ≈0.347296, ≈1.532089}", "{text}");
    assert_eq!(at(-1, 0), "{≈2.103803}", "{text}");
    assert_eq!(at(1, 1), "{≈1.532089}", "{text}");
}
