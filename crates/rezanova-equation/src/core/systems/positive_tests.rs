// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4 (spec §8.10, §8.13): positive-dimensional systems that today's triangular route refuses, decomposed
//! into pieces and proven by the split certificate; and claims the verifier must refuse.

use std::sync::Arc;

use super::{Node, SplitClaim};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use rezanova_bigint::BigInt;

use crate::core::algebra::rational::Rational;
use crate::core::representation::solution_set::{EquationOutcome, Point, PointValue, SolutionSet, finite_set};
use crate::core::test_support::{describe, problem_in, store};

const CYCLIC_4: &str = r#"["And",["Equal",["Add","x","y","z","w"],0],["Equal",["Add",["Multiply","x","y"],["Multiply","y","z"],["Multiply","z","w"],["Multiply","w","x"]],0],["Equal",["Add",["Multiply","x","y","z"],["Multiply","y","z","w"],["Multiply","z","w","x"],["Multiply","w","x","y"]],0],["Equal",["Multiply","x","y","z","w"],1]]"#;
const CURVE_AND_LINE: &str = r#"["And",["Equal",["Multiply","x","z"],"y"],["Equal",["Power","y",2],"z"]]"#;
const THREE_LINES: &str = r#"["And",["Equal",["Multiply",["Add","x",["Multiply",-1,"z"]],["Add","x",["Multiply",-2,"z"]]],0],["Equal",["Multiply",["Add","y",["Multiply",-1,"z"]],["Add","y",["Multiply",-2,"z"]]],0],["Equal",["Multiply",["Add","x",["Multiply",-1,"z"]],["Add","y",["Multiply",-1,"z"]]],0]]"#;
const PLANE_AND_LINE: &str = r#"["And",["Equal",["Multiply","x","y"],0],["Equal",["Multiply","x","z"],0]]"#;

struct Run {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
}

fn run(json: &str, targets: &[&str], domain: Domain) -> Run {
    let mut s = store();
    let problem = problem_in(&mut s, json, domain, targets);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    Run { s, problem, outcome }
}

/// The verified answer's text.
fn solved(json: &str, targets: &[&str], domain: Domain) -> String {
    let mut r = run(json, targets, domain);
    let _ = verify_equation_outcome(&mut r.s, &r.problem, &r.outcome).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    describe(&mut r.s, &r.outcome)
}

fn pieces(r: &Run) -> usize {
    match &r.outcome {
        EquationOutcome::Solved {
            set: SolutionSet::Union(s),
            ..
        } => s.len(),
        EquationOutcome::Solved { .. } => 1,
        _ => 0,
    }
}

/// The outcome with its split claim changed by `f`, which the verifier must refuse.
fn refused_when(json: &str, targets: &[&str], f: impl Fn(&mut SplitClaim)) {
    let mut r = run(json, targets, Domain::Real);
    let EquationOutcome::Solved { proof, .. } = &mut r.outcome else {
        panic!("not solved");
    };
    let mut claim = proof.split.as_deref().expect("a split claim").clone();
    f(&mut claim);
    proof.split = Some(Arc::new(claim));
    assert!(
        verify_equation_outcome(&mut r.s, &r.problem, &r.outcome).is_err(),
        "a tampered claim verified: {json}"
    );
}

#[test]
fn cyclic_4_is_its_two_curves_over_r_and_c() {
    // The test harness lists the targets in sorted order (w, x, y, z), so z is the free one.
    for domain in [Domain::Real, Domain::Complex] {
        let text = solved(CYCLIC_4, &["x", "y", "z", "w"], domain);
        assert!(
            text.starts_with(
                r#"{(["Power","z",-1], ["Multiply",-1,"z"], ["Multiply",-1,["Power","z",-1]], "z") : z free, "#
            ),
            "{text}"
        );
        assert_eq!(text.matches(" ∪ ").count(), 1, "{text}");
    }
}

#[test]
fn a_curve_and_a_line_in_different_free_targets() {
    // xz = y, y² = z: the curve (1/y, y, y²) and the x-axis, which the split leaves as its rest.
    assert_eq!(
        solved(CURVE_AND_LINE, &["x", "y", "z"], Domain::Real),
        r#"{("x", 0, 0) : x free} ∪ {(["Power","y",-1], "y", ["Power","y",2]) : y free, not-equal 0 "y"}"#
    );
    // Kredel–Weispfenning's Example 1.4: the plane x = 0 and the line y = z = 0; the y- and z-axes are dropped.
    assert_eq!(
        solved(PLANE_AND_LINE, &["x", "y", "z"], Domain::Real),
        r#"{("x", 0, 0) : x free} ∪ {(0, "y", "z") : y, z free}"#
    );
}

#[test]
fn earlier_targets_that_are_not_linear_go_through_the_gate() {
    // The circle at two heights, over ℝ and ℂ: four pieces.
    let circle = r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],1],["Equal",["Power","z",2],1]]"#;
    for domain in [Domain::Real, Domain::Complex] {
        let r = run(circle, &["x", "y", "z"], domain);
        assert_eq!(pieces(&r), 4);
        solved(circle, &["x", "y", "z"], domain);
    }
    // x² = y² = ½ with z free: four lines.
    let lines = r#"["And",["Equal",["Power","x",2],["Rational",1,2]],["Equal",["Power","y",2],["Rational",1,2]]]"#;
    assert_eq!(pieces(&run(lines, &["x", "y", "z"], Domain::Real)), 4);
    solved(lines, &["x", "y", "z"], Domain::Real);
}

#[test]
fn the_degree_rule_writes_the_twisted_cubic_in_x() {
    assert_eq!(
        solved(
            r#"["And",["Equal","y",["Power","x",2]],["Equal","z",["Power","x",3]]]"#,
            &["x", "y", "z"],
            Domain::Real
        ),
        r#"{("x", ["Power","x",2], ["Power","x",3]) : x free}"#
    );
}

#[test]
fn exclusions_apply_to_every_piece_and_constant_ones_are_decided() {
    assert_eq!(
        solved(
            r#"["And",["Equal",["Multiply","x","y"],0],["NotEqual","x",1]]"#,
            &["x", "y"],
            Domain::Real
        ),
        r#"{("x", 0) : x free, nonzero ["Add",-1,"x"]} ∪ {(0, "y") : y free}"#
    );
}

#[test]
fn several_equations_in_one_target_by_a_comprehensive_system() {
    // Three lines. x's group has two equations; with y and z as parameters its comprehensive step gives
    // (y − z)·x − z(y − z) = 0 where y ≠ z, and the degenerate system y = z is solved again (§8.13, decision 96).
    // The hole at the origin of the first line is covered by the others. (z⁻¹·z² awaits the W5 simplifier.)
    assert_eq!(
        solved(THREE_LINES, &["x", "y", "z"], Domain::Real),
        r#"{(["Multiply",["Power","z",-1],["Power","z",2]], ["Multiply",2,"z"], "z") : z free, nonzero "z"} ∪ {(["Multiply",2,"z"], "z", "z") : z free} ∪ {("z", "z", "z") : z free}"#
    );
}

#[test]
fn the_split_certificate_refuses_tampered_claims() {
    let targets = ["x", "y", "z", "w"];
    // A factor left out: the elimination recipe no longer certifies, or the rests no longer match the nodes.
    refused_when(CYCLIC_4, &targets, |c| {
        if let Some(Node::Split { factors, .. }) = c.nodes.first_mut() {
            factors.pop();
        }
    });
    // The elimination recipe dropped.
    refused_when(CYCLIC_4, &targets, |c| {
        if let Some(Node::Split { elimination, .. }) = c.nodes.first_mut() {
            elimination.clear();
        }
    });
    // J's lex recipe dropped.
    refused_when(CYCLIC_4, &targets, |c| {
        if let Some(Node::Split { lex, .. }) = c.nodes.first_mut() {
            lex.clear();
        }
    });
    // A finite rest with points claimed inconsistent.
    refused_when(CYCLIC_4, &targets, |c| {
        if let Some(n) = c.nodes.iter_mut().find(|n| matches!(n, Node::Finite)) {
            *n = Node::Unit;
        }
    });
    // A node left out, and one too many.
    refused_when(CYCLIC_4, &targets, |c| {
        c.nodes.pop();
    });
    refused_when(CYCLIC_4, &targets, |c| c.nodes.push(Node::Unit));
    // Not a permutation.
    refused_when(CURVE_AND_LINE, &["x", "y", "z"], |c| {
        if let Some(Node::Split { order, .. }) = c.nodes.first_mut() {
            order[0] = order[1];
        }
    });
    // A part dropped that lies in no kept piece: the x-axis is not on the curve.
    refused_when(CURVE_AND_LINE, &["x", "y", "z"], |c| c.dropped = vec![1]);
    // A drop of a part that does not exist.
    refused_when(PLANE_AND_LINE, &["x", "y", "z"], |c| c.dropped.push(99));
    // A comprehensive step's recipe dropped, and a step claimed for another target.
    refused_when(THREE_LINES, &["x", "y", "z"], |c| {
        if let Some(Node::Split { groups, .. }) = c.nodes.first_mut() {
            groups[0].1.clear();
        }
    });
    refused_when(THREE_LINES, &["x", "y", "z"], |c| {
        if let Some(Node::Split { groups, .. }) = c.nodes.first_mut() {
            groups[0].0 += 1;
        }
    });
}

#[test]
fn the_verifier_refuses_a_missing_or_extra_piece() {
    let mut r = run(CURVE_AND_LINE, &["x", "y", "z"], Domain::Real);
    let EquationOutcome::Solved { set, .. } = &mut r.outcome else {
        panic!("not solved");
    };
    let SolutionSet::Union(parts) = set else {
        panic!("not a union");
    };
    let line = parts.remove(0);
    let mut missing = r.outcome.clone();
    assert!(verify_equation_outcome(&mut r.s, &r.problem, &missing).is_err());
    // The line back, plus (2, 1, 1), which is not a solution (xz = 2 ≠ y). A repeated piece would be the same set.
    let point: Point = [2, 1, 1]
        .iter()
        .map(|v| PointValue::Rational(Rational::integer(BigInt::from(*v))))
        .collect();
    let stray = finite_set(&r.problem.targets, vec![point]).unwrap();
    if let EquationOutcome::Solved {
        set: SolutionSet::Union(parts),
        ..
    } = &mut missing
    {
        parts.push(line);
        parts.push(stray);
    }
    assert!(verify_equation_outcome(&mut r.s, &r.problem, &missing).is_err());
}

/// The twisted cubic with the isolated point (1, 0, 0): (y − x², z − x³) ∩ (x − 1, y, z), as the products of their
/// generators.
fn curve_and_point() -> String {
    let curve = [
        r#"["Add","y",["Multiply",-1,["Power","x",2]]]"#,
        r#"["Add","z",["Multiply",-1,["Power","x",3]]]"#,
    ];
    let point = [r#"["Add","x",-1]"#, r#""y""#, r#""z""#];
    let mut rows = Vec::new();
    for f in curve {
        for g in point {
            rows.push(format!(r#"["Equal",["Multiply",{f},{g}],0]"#));
        }
    }
    format!(r#"["And",{}]"#, rows.join(","))
}

#[test]
fn a_curve_with_an_isolated_point() {
    // The finite rest holds (1, 0, 0) and (1, 1, 1); the second lies on the curve, but the part is not wholly inside
    // it, so both stay (a union may repeat a point).
    assert_eq!(
        solved(&curve_and_point(), &["x", "y", "z"], Domain::Real),
        r#"{(1, 0, 0), (1, 1, 1)} ∪ {("x", ["Power","x",2], ["Power","x",3]) : x free}"#
    );
}

/// The curve-and-point outcome with its finite points removed from the answer and the claim changed by `f`
/// consistently; the verifier must refuse it.
fn point_hidden(f: impl Fn(&mut SplitClaim, usize)) {
    let json = curve_and_point();
    let mut r = run(&json, &["x", "y", "z"], Domain::Real);
    let EquationOutcome::Solved { set, proof } = &mut r.outcome else {
        panic!("not solved");
    };
    let SolutionSet::Union(members) = set else {
        panic!("not a union");
    };
    members.retain(|m| !matches!(m, SolutionSet::Finite { .. }));
    let mut claim = proof.split.as_deref().expect("a split claim").clone();
    // The finite part's index among the parts (split and finite nodes, in walk order).
    let finite = claim
        .nodes
        .iter()
        .filter(|n| !matches!(n, Node::Unit))
        .position(|n| matches!(n, Node::Finite))
        .expect("a finite part");
    f(&mut claim, finite);
    proof.split = Some(Arc::new(claim));
    assert!(verify_equation_outcome(&mut r.s, &r.problem, &r.outcome).is_err());
}

#[test]
fn hiding_a_finite_part_is_refused() {
    // Claimed dropped, though (1, 0, 0) lies on no kept piece.
    point_hidden(|c, i| c.dropped.push(i));
    // Claimed inconsistent, though it has solutions.
    point_hidden(|c, _| {
        if let Some(n) = c.nodes.iter_mut().find(|n| matches!(n, Node::Finite)) {
            *n = Node::Unit;
        }
    });
}
