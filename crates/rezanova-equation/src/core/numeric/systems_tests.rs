// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `numeric/systems.test.ts` and `numeric/systems-mixed.test.ts`, ported with their cases and expected
//! answers (W0C-1 PORT4). The rows are the requests TypeScript's LaTeX reader builds (`core/suite_rows.tsv`).
//! References: mpmath findroot, polished at 60 digits, truncated to 25.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_compare, r_subtract, rational};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Res};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::PointBound;
use crate::core::representation::expression::{ExpressionStore, Node};
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{
    EquationOutcome, Point, PointValue, SolutionSet, normalize_set, value_expression,
};
use crate::core::test_support::lowered;

struct Solved {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
}

fn solve(key: &str) -> Solved {
    let (mut s, problem, _) = lowered(key);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{key}: {e:?}"));
    Solved { s, problem, outcome }
}

impl Solved {
    fn verified(mut self) -> Solved {
        let o = self.outcome.clone();
        let _ = verify_equation_outcome(&mut self.s, &self.problem, &o).unwrap_or_else(|e| panic!("{e:?}"));
        self
    }

    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_equation_outcome(&mut self.s, &self.problem, o)
    }

    /// The normalized finite set's points (`solvedSet`).
    fn normalized_points(&mut self) -> Vec<Point> {
        let EquationOutcome::Solved { set, .. } = &self.outcome else {
            panic!("not solved: {:?}", self.outcome)
        };
        match normalize_set(&mut self.s, set, Domain::Real).unwrap() {
            SolutionSet::Finite { points, .. } => points,
            other => panic!("{}", other.kind()),
        }
    }

    /// The finite set's points as decided (`points`).
    fn points(&self) -> Vec<Point> {
        match &self.outcome {
            EquationOutcome::Solved {
                set: SolutionSet::Finite { points, .. },
                ..
            } => points.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn with_points(&self, points: Vec<Point>) -> EquationOutcome {
        let EquationOutcome::Solved { proof, .. } = &self.outcome else {
            panic!("not solved")
        };
        EquationOutcome::Solved {
            set: SolutionSet::Finite {
                variables: self.problem.targets.clone(),
                points,
            },
            proof: proof.clone(),
        }
    }

    fn reason(&self) -> String {
        match &self.outcome {
            EquationOutcome::IncompleteImplementation(r)
            | EquationOutcome::Undecided(r)
            | EquationOutcome::Unsupported(r) => r.clone(),
            other => format!("{other:?}"),
        }
    }
}

fn decimal(s: &mut ExpressionStore, text: &str) -> Rational {
    let negative = text.starts_with('-');
    let body = text.trim_start_matches('-');
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    let num: BigInt = format!("{whole}{frac}").parse().unwrap();
    let den: BigInt = format!("1{}", "0".repeat(frac.len())).parse().unwrap();
    rational(&mut s.ctx, if negative { -num } else { num }, den).unwrap()
}

/// Each coordinate's 90-bit enclosure holds its reference, to 10⁻²⁴ (`near`).
fn near(s: &mut ExpressionStore, p: &Point, refs: &[&str]) {
    let slack = rational(
        &mut s.ctx,
        BigInt::from(1),
        "1000000000000000000000000".parse().unwrap(),
    )
    .unwrap();
    for (i, v) in p.iter().enumerate() {
        let id = value_expression(s, v).unwrap();
        let Enclosed::Bounds(b) = enclose(s, id, 90).unwrap() else {
            panic!("no enclosure for coordinate {i}")
        };
        let reference = decimal(s, refs[i]);
        let lo = r_subtract(&mut s.ctx, &b.lo, &slack).unwrap();
        let hi = r_add(&mut s.ctx, &b.hi, &slack).unwrap();
        assert!(
            r_compare(&mut s.ctx, &lo, &reference).unwrap().is_le(),
            "coordinate {i}: {}",
            refs[i]
        );
        assert!(
            r_compare(&mut s.ctx, &reference, &hi).unwrap().is_le(),
            "coordinate {i}: {}",
            refs[i]
        );
    }
}

fn rejects(r: Res<Evidence>, any: &[&str]) {
    let e = r.expect_err("the verifier accepted a tampered answer");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(any.iter().any(|a| e.reason.contains(a)), "{}", e.reason);
}

const EXP_SIN: &str = r"e^x+\sin y=1 ; e^y-\sin x=1 ; -5\le x\le1 ; -5\le y\le1 | x,y | real";

// ---- systems.test.ts ----

#[test]
fn exp_sin_on_a_box_the_exact_origin_and_two_certified_points() {
    let mut r = solve(EXP_SIN).verified();
    let ps = r.normalized_points();
    assert_eq!(ps.len(), 3);
    assert!(ps[0].iter().all(|v| matches!(v, PointValue::Rational(_))));
    near(
        &mut r.s,
        &ps[1],
        &["-1.751785103171875706187156", "-4.114518188074636135334440"],
    );
    near(
        &mut r.s,
        &ps[2],
        &["-1.377801608244018255831984", "-3.986436968952929409799460"],
    );
}

#[test]
fn bounded_by_contraction_without_range_rows() {
    let mut r = solve(r"\sin(x+y)=x ; \cos(x-y)=y | x,y | real").verified();
    let ps = r.normalized_points();
    assert_eq!(ps.len(), 1);
    near(
        &mut r.s,
        &ps[0],
        &["0.9350820641231039350725929", "0.9980200581600989796630611"],
    );
}

#[test]
fn three_unknowns_with_no_isolable_one() {
    let mut r = solve(r"x^2+y^2+z^2=3 ; e^x-yz=1 ; \sin y+xz=\frac{1}{2} | x,y,z | real").verified();
    let ps = r.normalized_points();
    assert_eq!(ps.len(), 2);
    near(
        &mut r.s,
        &ps[0],
        &[
            "-0.2236851337688652058724408",
            "0.1169689460917147096537138",
            "-1.713558644044900617036407",
        ],
    );
    near(
        &mut r.s,
        &ps[1],
        &[
            "0.2117331376431243728597517",
            "0.1376201480269751739867344",
            "1.713543046812898479458039",
        ],
    );
}

#[test]
fn solutions_on_the_face_of_the_contracted_box() {
    let mut r = solve(r"x^2+y^2+z^2=3 ; e^x-yz=1 ; \sin y+xz=0 | x,y,z | real").verified();
    let ps = r.normalized_points();
    assert_eq!(ps.len(), 2);
    near(&mut r.s, &ps[0], &["0", "0", "-1.732050807568877293527446"]);
    near(&mut r.s, &ps[1], &["0", "0", "1.732050807568877293527446"]);
}

#[test]
fn unbounded_unknowns_and_a_tangent_solution_are_refused() {
    let open = solve(r"e^x+\sin y=1 ; e^y+\sin x=1 | x,y | real");
    assert!(matches!(open.outcome, EquationOutcome::IncompleteImplementation(_)));
    assert!(
        open.reason()
            .contains("not bounded in x and y; add range rows for x and y"),
        "{}",
        open.reason()
    );
    // At (0, 0) the Jacobian is [[1, 1], [1, 1]]: the equations touch there, so no Krawczyk test can prove it.
    let tangent = solve(r"e^x+\sin y=1 ; e^y+\sin x=1 ; -1\le x\le1 ; -1\le y\le1 | x,y | real");
    assert!(
        tangent.reason().contains("tangent (singular) solution"),
        "{}",
        tangent.reason()
    );
}

#[test]
fn a_dropped_point_a_moved_box_and_two_points_in_one_box_are_rejected() {
    let mut r = solve(EXP_SIN);
    let points = r.normalized_points();
    let o = r.with_points(points[..2].to_vec());
    rejects(r.verify(&o), &["unclaimed solution", "differs"]);
    let system = |r: &mut Solved, v: &PointValue| {
        let id = value_expression(&mut r.s, v).unwrap();
        match r.s.node(id).clone() {
            Node::IsolatedPoint { system, .. } => system,
            other => panic!("not an isolated point: {other:?}"),
        }
    };
    let (x, y) = (system(&mut r, &points[1][0]), system(&mut r, &points[1][1]));
    let mut q = |n: i64, d: i64| rational(&mut r.s.ctx, BigInt::from(n), BigInt::from(d)).unwrap();
    let empty = vec![
        PointBound {
            lo: q(-1, 2),
            hi: q(-1, 4),
        },
        PointBound {
            lo: q(-1, 2),
            hi: q(-1, 4),
        },
    ];
    let wide = vec![
        PointBound {
            lo: q(-2, 1),
            hi: q(-1, 1),
        },
        PointBound {
            lo: q(-9, 2),
            hi: q(-7, 2),
        },
    ];
    let names = ["ξ1".to_string(), "ξ2".to_string()];
    let moved: Point = (0..2)
        .map(|i| PointValue::Expression(r.s.isolated_point(&x, &names, &empty, i).unwrap()))
        .collect();
    let o = r.with_points(vec![points[0].clone(), moved, points[2].clone()]);
    rejects(r.verify(&o), &["Krawczyk test does not prove", "lost its solution"]);
    let both: Point = (0..2)
        .map(|i| PointValue::Expression(r.s.isolated_point(&y, &names, &wide, i).unwrap()))
        .collect();
    let o = r.with_points(vec![points[0].clone(), both]);
    rejects(r.verify(&o), &["Krawczyk test does not prove", "lost its solution"]);
}

// ---- systems-mixed.test.ts ----

const SIN_EXP: &str = r"y=\sin x ; x+e^y=2 | x,y | real";

#[test]
fn y_sin_x_and_x_plus_e_to_the_y_one_certified_point() {
    let mut r = solve(SIN_EXP).verified();
    let ps = r.points();
    assert_eq!(ps.len(), 1);
    near(
        &mut r.s,
        &ps[0],
        &["0.4521282492006645982919857", "0.4368809234145809116203440"],
    );
}

#[test]
fn a_third_target_defined_by_the_others_is_eliminated() {
    let mut r = solve(r"x+e^y=2 ; y=\sin x ; z=x+y | x,y,z | real").verified();
    let ps = r.points();
    assert_eq!(ps.len(), 1);
    near(
        &mut r.s,
        &ps[0],
        &[
            "0.4521282492006645982919857",
            "0.4368809234145809116203440",
            "0.8890091726152455099123297",
        ],
    );
}

#[test]
fn a_circle_and_an_exponential_both_points() {
    let mut r = solve("x^2+y^2=4 ; e^x=y | x,y | real").verified();
    let ps = r.points();
    assert_eq!(ps.len(), 2);
    near(
        &mut r.s,
        &ps[0],
        &["-1.995373170063196022752720", "0.1359629074121019357257651"],
    );
    near(
        &mut r.s,
        &ps[1],
        &["0.6392630748084188960038968", "1.895083829593426145719074"],
    );
}

#[test]
fn a_moved_eliminated_coordinate_is_rejected() {
    let mut r = solve(SIN_EXP);
    let p = r.points().remove(0);
    let x = value_expression(&mut r.s, &p[0]).unwrap();
    let step = rational(&mut r.s.ctx, BigInt::from(1), BigInt::from(1000)).unwrap();
    let d = r.s.number(step).unwrap();
    let moved_x = r.s.add(&[x, d]).unwrap();
    let o = r.with_points(vec![vec![PointValue::Expression(moved_x), p[1].clone()]]);
    rejects(r.verify(&o), &["does not satisfy"]);
}
