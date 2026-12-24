// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The wrong answers and test problems of the second outside review (EQUATION-CHECK1, evaluated in the gate's dossier,
//! `review-evaluation-2.md`): each wrong answer agrees with the right one at the points a careless check would test.

use std::collections::BTreeMap;

use crate::core::cad::prove_region::prove;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::Code;
use crate::core::parameters::cover_cases::{Coverage, covers};
use crate::core::periodic::families::full_line;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{Case, Endpoint, EquationOutcome, PointValue, RegionCell, SolutionSet};
use crate::core::test_support::{problem_in, read, store};

fn value(s: &mut ExpressionStore, json: &str) -> Endpoint {
    Endpoint::Value(PointValue::Expression(read(s, json)))
}

fn cell(lo: Endpoint, hi: Endpoint, children: Option<Vec<RegionCell>>) -> RegionCell {
    RegionCell {
        lo_closed: !matches!(lo, Endpoint::Infinity(_)),
        hi_closed: !matches!(hi, Endpoint::Infinity(_)),
        lo,
        hi,
        children,
    }
}

fn at(e: &Endpoint, children: Option<Vec<RegionCell>>) -> RegionCell {
    cell(e.clone(), e.clone(), children)
}

fn line(children: Option<Vec<RegionCell>>) -> RegionCell {
    cell(Endpoint::Infinity(-1), Endpoint::Infinity(1), children)
}

/// (lo, hi), both ends left out.
fn open(lo: Endpoint, hi: Endpoint, children: Option<Vec<RegionCell>>) -> RegionCell {
    RegionCell {
        lo_closed: false,
        hi_closed: false,
        ..cell(lo, hi, children)
    }
}

fn region(names: &[&str], cells: Vec<RegionCell>) -> SolutionSet {
    SolutionSet::Cylindrical {
        variables: names.iter().map(|v| v.to_string()).collect(),
        cells,
    }
}

fn refused(s: &mut ExpressionStore, problem: &RelationProblem, wrong: &SolutionSet, point: &str) {
    let e = prove(s, problem, wrong).expect_err("a wrong answer is accepted");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(
        s.ctx.refutation().is_some_and(|at| at.starts_with(point)),
        "{:?}",
        s.ctx.refutation()
    );
}

/// y = √(1 + √(1 − x²))·√(1 − √(1 − x²)) is |x| where |x| ≤ 1, at every sample point, and has no value elsewhere.
/// (x − 2)/(x − 2) is 1 but at x = 2. The polynomials of inner radicands and of divisors are boundaries too.
#[test]
fn an_answer_that_is_not_defined_everywhere_is_refused() {
    let mut s = store();
    let json = r#"["And",["Equal",["Subtract",["Power","y",2],["Power","x",2]],0],["GreaterEqual","y",0]]"#;
    let problem = problem_in(&mut s, json, Domain::Real, &["x", "y"]);
    let inner = r#"["Sqrt",["Subtract",1,["Power","x",2]]]"#;
    let y = format!(r#"["Multiply",["Sqrt",["Add",1,{inner}]],["Sqrt",["Subtract",1,{inner}]]]"#);
    let y = value(&mut s, &y);
    refused(
        &mut s,
        &problem,
        &region(&["x", "y"], vec![line(Some(vec![at(&y, None)]))]),
        "x = -2",
    );

    let mut s = store();
    let problem = problem_in(&mut s, r#"["Equal","y",1]"#, Domain::Real, &["x", "y"]);
    let y = value(&mut s, r#"["Divide",["Subtract","x",2],["Subtract","x",2]]"#);
    refused(
        &mut s,
        &problem,
        &region(&["x", "y"], vec![line(Some(vec![at(&y, None)]))]),
        "x = 2",
    );
}

/// One point claimed for a disc, whose sample point it is; and a point outside a row that is decided before the last
/// variable, beside the right answer.
#[test]
fn a_point_at_a_sample_or_in_a_decided_cell_is_refused() {
    let mut s = store();
    let json = r#"["Less",["Add",["Power","x",2],["Power","y",2]],1]"#;
    let problem = problem_in(&mut s, json, Domain::Real, &["x", "y"]);
    let zero = value(&mut s, "0");
    let point = region(&["x", "y"], vec![at(&zero, Some(vec![at(&zero, None)]))]);
    refused(&mut s, &problem, &point, "x = 0, y = -1/2");

    let mut s = store();
    let json = r#"["And",["Greater","x",0],["Equal",["Multiply",["Add","x",1],["Subtract","y",1]],0]]"#;
    let problem = problem_in(&mut s, json, Domain::Real, &["x", "y"]);
    let (minus, zero, one) = (value(&mut s, "-1"), value(&mut s, "0"), value(&mut s, "1"));
    let right = open(zero, Endpoint::Infinity(1), Some(vec![at(&one, None)]));
    assert!(prove(&mut s, &problem, &region(&["x", "y"], vec![right.clone()])).unwrap());
    let more = region(&["x", "y"], vec![at(&minus, Some(vec![at(&one, None)])), right]);
    refused(&mut s, &problem, &more, "x = -1, y = 1");
}

/// xz = 0 beside z² − 2wz + 1 > 0: at x = 0 the equation holds for every z (a curtain), where the reduced projection
/// for an equation would miss the boundary w² = 1.
#[test]
fn a_curtain_of_the_equation_is_no_way_round_the_proof() {
    let mut s = store();
    let json =
        r#"["And",["Equal",["Multiply","x","z"],0],["Greater",["Add",["Power","z",2],["Multiply",-2,"w","z"],1],0]]"#;
    let problem = problem_in(&mut s, json, Domain::Real, &["w", "x", "z"]);
    let zero = value(&mut s, "0");
    let on = Some(vec![at(&zero, None)]);
    let over_x = vec![
        open(Endpoint::Infinity(-1), zero.clone(), on.clone()),
        at(&zero, Some(vec![line(None)])),
        open(zero.clone(), Endpoint::Infinity(1), on),
    ];
    refused(
        &mut s,
        &problem,
        &region(&["w", "x", "z"], vec![line(Some(over_x))]),
        "w = -2, x = 0",
    );
}

/// The problems of the review that the engine solves are solved right and proven, or tested where that is still open.
#[test]
fn the_problems_of_the_review_pass_the_checker() {
    use Domain::{Complex, Real};
    for (json, targets, domain, expected) in [
        (
            r#"["And",["Equal",["Multiply","x","z"],0],["Greater",["Add",["Power","z",2],["Multiply",-2,"w","z"],1],0]]"#,
            vec!["w", "x", "z"],
            Real,
            Evidence::Proven,
        ),
        (
            r#"["And",["Greater",["Sin","x"],0],["NotEqual",["Sin","x"],1]]"#,
            vec!["x"],
            Real,
            Evidence::Proven,
        ),
        (
            r#"["Equal",["Add",["Sin","x"],["Multiply","ImaginaryUnit",["Cos","x"]]],2]"#,
            vec!["x"],
            Complex,
            Evidence::Proven,
        ),
        (
            r#"["Equal",["Divide",["Subtract",["Power","x",2],1],["Subtract","x",1]],"a"]"#,
            vec!["x"],
            Complex,
            Evidence::Proven,
        ),
        (
            r#"["Equal",["Divide",["Subtract","x",1],"a"],0]"#,
            vec!["x"],
            Complex,
            Evidence::Proven,
        ),
        (
            r#"["Equal",["Sin",["Cos",["Exp","x"]]],["Rational",1,2]]"#,
            vec!["x"],
            Real,
            Evidence::Tested,
        ),
        (
            r#"["Equal",["Divide",["Subtract",["Exp","x"],1],["Subtract",1,"x"]],0]"#,
            vec!["x"],
            Complex,
            Evidence::Tested,
        ),
    ] {
        let mut s = store();
        let problem = problem_in(&mut s, json, domain, &targets);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        assert!(matches!(outcome, EquationOutcome::Solved { .. }), "{json}");
        let found = verify_equation_outcome(&mut s, &problem, &outcome).unwrap();
        assert_eq!(found, expected, "{json}");
    }
}

/// Every claimed value is right, and some are missing or not allowed: one family of two, twice the period, a hole
/// inside an interval that is not claimed as one, and a value where the row is not defined.
#[test]
fn missing_and_forbidden_members_are_refused() {
    let refuse = |s: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome, set: SolutionSet| {
        let EquationOutcome::Solved { proof, .. } = outcome else {
            panic!("a solution");
        };
        let wrong = EquationOutcome::Solved {
            set,
            proof: proof.clone(),
        };
        let e = verify_equation_outcome(s, problem, &wrong).expect_err("a wrong answer is accepted");
        assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    };
    let solve = |json: &str, domain: Domain| {
        let mut s = store();
        let problem = problem_in(&mut s, json, domain, &["x"]);
        let outcome = decide_equation(&mut s, &problem).unwrap();
        let EquationOutcome::Solved { set, .. } = outcome.clone() else {
            panic!("{json} has solutions");
        };
        (s, problem, outcome, set)
    };

    let (mut s, problem, outcome, set) = solve(r#"["Equal",["Sin","x"],["Rational",1,2]]"#, Domain::Real);
    let SolutionSet::PeriodicSet(ps) = set else {
        panic!("one periodic set");
    };
    let mut one = ps.clone();
    one.components.pop();
    refuse(&mut s, &problem, &outcome, SolutionSet::PeriodicSet(one));
    let mut twice = ps;
    twice.period = PointValue::Expression(read(&mut s, r#"["Multiply",4,"Pi"]"#));
    refuse(&mut s, &problem, &outcome, SolutionSet::PeriodicSet(twice));

    let json = r#"["Equal",["Add",["Exp",["Multiply",2,"x"]],["Multiply",-5,["Exp","x"]],6],0]"#;
    let (mut s, problem, outcome, set) = solve(json, Domain::Complex);
    let SolutionSet::Union(sets) = set else {
        panic!("two families");
    };
    refuse(&mut s, &problem, &outcome, sets[0].clone());
    let mut twice = sets;
    let SolutionSet::Periodic {
        values,
        integer_parameters,
        ..
    } = &mut twice[0]
    else {
        panic!("a family");
    };
    let double = read(&mut s, &format!(r#"["Multiply",2,"{}"]"#, integer_parameters[0]));
    let by = BTreeMap::from([(integer_parameters[0].clone(), double)]);
    values[0] = s.substitute(values[0], &by).unwrap();
    refuse(&mut s, &problem, &outcome, SolutionSet::Union(twice));

    let json = r#"["And",["Greater",["Sin","x"],0],["NotEqual",["Sin","x"],1]]"#;
    let (mut s, problem, outcome, set) = solve(json, Domain::Real);
    let SolutionSet::PeriodicSet(mut ps) = set else {
        panic!("one periodic set");
    };
    ps.components[0].hi = ps.components[1].hi.clone();
    ps.components.truncate(1);
    refuse(&mut s, &problem, &outcome, SolutionSet::PeriodicSet(ps));

    let json = r#"["Equal",["Divide",["Subtract",["Multiply",2,["Sin","x"]],1],["Subtract","x",["Divide","Pi",6]]],0]"#;
    let (mut s, problem, outcome, set) = solve(json, Domain::Real);
    let SolutionSet::Union(sets) = set else {
        panic!("two half-lines");
    };
    let SolutionSet::PeriodicSet(mut ps) = sets[0].clone() else {
        panic!("a periodic set");
    };
    ps.range = full_line();
    refuse(&mut s, &problem, &outcome, SolutionSet::PeriodicSet(ps));
    assert!(s.ctx.refutation().is_some_and(|at| at.starts_with("x ≈ 0.523599")));
}

/// A list where each case settles after a few of many conditions: the search stops there, instead of trying the signs
/// of all the others.
#[test]
fn many_conditions_do_not_multiply_the_cases() {
    const LETTERS: usize = 20;
    let mut s = store();
    let letters: Vec<_> = (0..LETTERS).map(|i| s.symbol(&format!("a{i}")).unwrap()).collect();
    let zero = s.integer(0).unwrap();
    let is_zero = |a: &_| Condition::binary(ConditionKind::Equal, *a, zero);
    let set = |points| SolutionSet::Finite {
        variables: vec!["x".to_string()],
        points,
    };
    // a₀ ≠ 0; a₀ = 0 and a₁ ≠ 0; …; all zero: x = 0 and no solution in turn.
    let mut cases = Vec::new();
    let mut keys = Vec::new();
    for i in 0..=LETTERS {
        let mut conditions: Vec<Condition> = letters[..i].iter().map(is_zero).collect();
        if i < LETTERS {
            conditions.push(Condition::unary(ConditionKind::Nonzero, letters[i]));
        }
        let some = i % 2 == 0;
        keys.push(if some { "x = 0" } else { "none" }.to_string());
        let set = set(if some {
            vec![vec![PointValue::Expression(zero)]]
        } else {
            Vec::new()
        });
        cases.push(Case { conditions, set });
    }
    let before = s.ctx.usage().0;
    let found = covers(&mut s, &cases, &keys, Domain::Real).unwrap();
    assert!(matches!(found, Coverage::Proven), "{found:?}");
    assert!(s.ctx.usage().0 - before < 100_000);
}
