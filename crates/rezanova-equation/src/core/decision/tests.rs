// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the polynomial decision: the TypeScript suite's cases and expected answers (`decision.test.ts`), each
//! decided and verified independently.

use rezanova_contract::json::parse;

use crate::core::algebraic::root_of::{RootOf, complex_decimal, real_decimal};
use crate::core::execution::Ctx;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::mathjson::{read_relations, write_expression};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};

use super::solve::decide_polynomial_problem;
use super::verify::verify_outcome;

fn problem_of(s: &mut ExpressionStore, json: &str, domain: Domain) -> RelationProblem {
    let j = parse(json).unwrap();
    let relations = read_relations(s, &j).unwrap().unwrap();
    relation_problem(s, ProblemInput::new(domain, relations, vec!["x".into()])).unwrap()
}

fn show_value(s: &mut ExpressionStore, v: &PointValue) -> String {
    match v {
        PointValue::Rational(r) => {
            if r.den.is_one() {
                r.num.to_string()
            } else {
                format!("{}/{}", r.num, r.den)
            }
        }
        PointValue::Expression(id) => write_expression(s, *id).unwrap().to_text(),
        PointValue::Root(_) => "root".into(),
        PointValue::Algebraic { root, .. } => match &**root {
            RootOf::Real(r) => format!("≈{}", real_decimal(&mut s.ctx, r, 6).unwrap()),
            RootOf::Complex(c) => {
                let (re, im) = complex_decimal(&mut s.ctx, c, 6).unwrap();
                format!("≈{re}{}{im}i", if im.starts_with('-') { "" } else { "+" })
            }
        },
    }
}

fn show(s: &mut ExpressionStore, e: &Endpoint) -> String {
    match e {
        Endpoint::Infinity(sign) => {
            if *sign < 0 {
                "-inf".into()
            } else {
                "+inf".into()
            }
        }
        Endpoint::Value(v) => show_value(s, v),
    }
}

fn interval(s: &mut ExpressionStore, i: &Interval) -> String {
    let lo = show(s, &i.lo);
    let hi = show(s, &i.hi);
    format!(
        "{}{lo}, {hi}{}",
        if i.lo_closed { '[' } else { '(' },
        if i.hi_closed { ']' } else { ')' }
    )
}

fn describe(s: &mut ExpressionStore, outcome: &EquationOutcome) -> String {
    match outcome {
        EquationOutcome::Solved { set, .. } => match set {
            SolutionSet::Finite { points, .. } => {
                format!(
                    "{{{}}}",
                    points
                        .iter()
                        .map(|p| show_value(s, &p[0]))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            SolutionSet::Cofinite { except, .. } => {
                format!(
                    "C\\{{{}}}",
                    except
                        .iter()
                        .map(|p| show_value(s, &p[0]))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            SolutionSet::Intervals { intervals, .. } => {
                intervals.iter().map(|i| interval(s, i)).collect::<Vec<_>>().join(" ∪ ")
            }
            other => other.kind().to_string(),
        },
        EquationOutcome::Empty { .. } => "empty".into(),
        EquationOutcome::Undecided(r) => format!("undecided: {r}"),
        EquationOutcome::IncompleteImplementation(r) => format!("incomplete-implementation: {r}"),
        EquationOutcome::Unsupported(r) => format!("unsupported: {r}"),
        EquationOutcome::Resource(stop) => format!("resource: {stop:?}"),
    }
}

fn forms(s: &mut ExpressionStore, outcome: &EquationOutcome) -> Vec<String> {
    let EquationOutcome::Solved {
        set: SolutionSet::Finite { points, .. },
        ..
    } = outcome
    else {
        return Vec::new();
    };
    points
        .iter()
        .map(|p| match &p[0] {
            PointValue::Algebraic { form: Some(f), .. } => write_expression(s, *f).unwrap().to_text(),
            _ => "null".into(),
        })
        .collect()
}

/// Decide, verify independently, and describe.
fn run(json: &str, domain: Domain) -> (String, Vec<String>, EquationOutcome) {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let problem = problem_of(&mut s, json, domain);
    let outcome = decide_polynomial_problem(&mut s, &problem).unwrap();
    let _ = verify_outcome(&mut s, &problem, &outcome).unwrap();
    (describe(&mut s, &outcome), forms(&mut s, &outcome), outcome)
}

fn real(json: &str) -> String {
    run(json, Domain::Real).0
}

fn members(text: &str) -> Vec<String> {
    let mut m: Vec<String> = text[1..text.len() - 1].split(", ").map(String::from).collect();
    m.sort();
    m
}

#[test]
fn baseline_corpus_over_the_reals() {
    let cases = [
        (r#"["Equal",["Add",["Power","x",2],["Multiply",-5,"x"],6],0]"#, "{2, 3}"),
        (
            r#"["Equal",["Add",["Power","x",3],["Multiply",-6,["Power","x",2]],["Multiply",11,"x"],-6],0]"#,
            "{1, 2, 3}",
        ),
        (
            r#"["Equal",["Add",["Power","x",4],["Multiply",-10,["Power","x",2]],9],0]"#,
            "{-3, -1, 1, 3}",
        ),
        (
            r#"["Equal",["Add",["Power","x",5],["Negate","x"],-1],0]"#,
            "{≈1.167304}",
        ),
        (r#"["Equal",["Subtract",["Power","x",5],2],0]"#, "{≈1.148698}"),
        (r#"["Equal",["Subtract",["Power","x",6],1],0]"#, "{-1, 1}"),
        (
            r#"["Equal",["Add",["Power","x",8],["Multiply",-17,["Power","x",4]],16],0]"#,
            "{-2, -1, 1, 2}",
        ),
        (
            r#"["Equal",["Multiply",["Power",["Subtract","x",1],3],["Power",["Add","x",2],2]],0]"#,
            "{-2, 1}",
        ),
        (
            r#"["Equal",["Add",["Power","x",7],["Multiply",-3,"x"],1],0]"#,
            "{≈-1.249223, ≈0.333486, ≈1.133197}",
        ),
        (r#"["Equal",["Subtract",["Power","x",20],1],0]"#, "{-1, 1}"),
        (r#"["Equal",["Subtract",["Power","x",9],9],0]"#, "{≈1.276518}"),
    ];
    for (json, expected) in cases {
        assert_eq!(real(json), expected, "{json}");
    }
}

#[test]
fn pure_and_quadratic_roots_get_proven_radicals() {
    assert_eq!(
        run(r#"["Equal",["Subtract",["Power","x",5],2],0]"#, Domain::Real).1,
        vec![r#"["Power",2,["Rational",1,5]]"#]
    );
    assert_eq!(
        run(r#"["Equal",["Subtract",["Power","x",4],2],0]"#, Domain::Real).1,
        vec![
            r#"["Multiply",-1,["Power",2,["Rational",1,4]]]"#,
            r#"["Power",2,["Rational",1,4]]"#
        ]
    );
    assert_eq!(
        run(r#"["Equal",["Add",["Power","x",3],2],0]"#, Domain::Real).1,
        vec![r#"["Multiply",-1,["Power",2,["Rational",1,3]]]"#]
    );
    assert_eq!(
        run(r#"["Equal",["Add",["Power","x",5],["Negate","x"],-1],0]"#, Domain::Real).1,
        vec!["null"]
    );
}

#[test]
fn rational_equations_and_exclusions() {
    assert_eq!(
        real(r#"["Equal",["Divide",["Subtract",["Power","x",2],1],["Subtract","x",1]],2]"#),
        "empty"
    );
    let (text, forms, _) = run(
        r#"["Equal",["Add",["Divide",1,"x"],["Divide",1,["Add","x",1]]],1]"#,
        Domain::Real,
    );
    assert_eq!(text, "{≈-0.618034, ≈1.618034}");
    assert_eq!(
        forms,
        vec![
            r#"["Multiply",["Rational",1,2],["Add",1,["Multiply",-1,["Power",5,["Rational",1,2]]]]]"#,
            r#"["Multiply",["Rational",1,2],["Add",1,["Power",5,["Rational",1,2]]]]"#,
        ]
    );
    let r3 = r#"["Equal",["Divide",["Add",["Power","x",3],1],["Subtract",["Power","x",2],1]],0]"#;
    let (text, _, outcome) = run(r3, Domain::Real);
    assert_eq!(text, "empty");
    let EquationOutcome::Empty { proof } = outcome else {
        panic!("empty expected")
    };
    assert_eq!(
        proof.records.iter().map(|r| r.rule.as_str()).collect::<Vec<_>>(),
        vec!["natural-domain", "to-polynomial"]
    );
    assert_eq!(run(r3, Domain::Complex).0, "{≈0.500000+0.866025i, ≈0.500000-0.866025i}");
    assert_eq!(real(r#"["Equal",["Divide",1,["Divide",1,"x"]],0]"#), "empty");
    assert_eq!(real(r#"["Equal",["Power","x",0],1]"#), "(-inf, 0) ∪ (0, +inf)");
    assert_eq!(real(r#"["Equal",["Divide","x","x"],1]"#), "(-inf, 0) ∪ (0, +inf)");
    assert_eq!(real(r#"["Equal",["Add","x",["Divide",1,0]],1]"#), "empty");
}

#[test]
fn identities_and_contradictions() {
    let identity = r#"["Equal",["Divide",["Subtract",["Power","x",2],1],["Subtract","x",1]],["Add","x",1]]"#;
    assert_eq!(real(identity), "(-inf, 1) ∪ (1, +inf)");
    assert_eq!(run(identity, Domain::Complex).0, "C\\{1}");
    assert_eq!(real(r#"["Equal",["Multiply",0,"x"],0]"#), "(-inf, +inf)");
    assert_eq!(
        real(r#"["Equal",["Subtract",["Power",["Add","x",1],2],["Add",["Power","x",2],["Multiply",2,"x"],1]],0]"#),
        "(-inf, +inf)"
    );
    assert_eq!(real(r#"["Equal",2,3]"#), "empty");
    assert_eq!(real(r#"["Equal",["Add",["Power","x",2],1],0]"#), "empty");
}

#[test]
fn complete_complex_root_sets() {
    let c = |json: &str| members(&run(json, Domain::Complex).0);
    let mut expected: Vec<String> = [
        "-1",
        "1",
        "≈-0.500000+0.866025i",
        "≈-0.500000-0.866025i",
        "≈0.500000+0.866025i",
        "≈0.500000-0.866025i",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    expected.sort();
    assert_eq!(c(r#"["Equal",["Subtract",["Power","x",6],1],0]"#), expected);
    let (text, forms, _) = run(r#"["Equal",["Add",["Power","x",2],1],0]"#, Domain::Complex);
    assert_eq!(members(&text), vec!["≈0.000000+1.000000i", "≈0.000000-1.000000i"]);
    assert!(forms.len() == 2 && forms.iter().all(|f| f != "null"));
    assert_eq!(
        run(r#"["NotEqual",["Power","x",2],4]"#, Domain::Complex).0,
        "C\\{-2, 2}"
    );
}

#[test]
fn inequalities_and_conjunctions_over_the_reals() {
    let cases = [
        (r#"["Less",["Power","x",2],2]"#, "(≈-1.414214, ≈1.414214)"),
        (r#"["LessEqual",["Power","x",2],2]"#, "[≈-1.414214, ≈1.414214]"),
        (
            r#"["GreaterEqual",["Divide",["Subtract","x",1],["Add","x",2]],0]"#,
            "(-inf, -2) ∪ [1, +inf)",
        ),
        (
            r#"["Greater",["Add",["Power","x",5],["Negate","x"],-1],0]"#,
            "(≈1.167304, +inf)",
        ),
        (r#"["NotEqual",["Power","x",2],4]"#, "(-inf, -2) ∪ (-2, 2) ∪ (2, +inf)"),
        (r#"["LessEqual",["Power",["Subtract","x",1],2],0]"#, "{1}"),
        (r#"["Less",["Add",["Power","x",2],1],0]"#, "empty"),
        (r#"["Greater",["Divide",1,"x"],1]"#, "(0, 1)"),
        (r#"["And",["Equal",["Power","x",2],4],["Greater","x",0]]"#, "{2}"),
        (r#"["And",["Less",0,"x",3],["NotEqual","x",1]]"#, "(0, 1) ∪ (1, 3)"),
        (r#"["And",["GreaterEqual","x",2],["LessEqual","x",2]]"#, "{2}"),
        (r#"["And",["Greater","x",2],["Less","x",1]]"#, "empty"),
    ];
    for (json, expected) in cases {
        assert_eq!(real(json), expected, "{json}");
    }
}

#[test]
fn problem_conditions_are_constraints() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let x = s.symbol("x").unwrap();
    let four = s.integer(4).unwrap();
    let lhs = s.pow(x, four).unwrap();
    let rhs = s.integer(16).unwrap();
    let mut input = ProblemInput::new(Domain::Real, vec![Relation { op: Op::Eq, lhs, rhs }], vec!["x".into()]);
    input.conditions = vec![Condition::unary(ConditionKind::Positive, x)];
    let problem = relation_problem(&mut s, input).unwrap();
    let outcome = decide_polynomial_problem(&mut s, &problem).unwrap();
    let _ = verify_outcome(&mut s, &problem, &outcome).unwrap();
    assert_eq!(describe(&mut s, &outcome), "{2}");
}

#[test]
fn algebraic_coefficients() {
    assert_eq!(
        real(r#"["Equal",["Multiply",["Sqrt",2],["Power","x",2]],3]"#),
        "{≈-1.456475, ≈1.456475}"
    );
    let (text, forms, _) = run(
        r#"["Equal",["Add",["Power","x",2],["Negate",["Multiply",["Add",["Sqrt",2],["Sqrt",3]],"x"]],["Sqrt",6]],0]"#,
        Domain::Real,
    );
    assert_eq!(text, "{≈1.414214, ≈1.732051}");
    assert_eq!(
        forms,
        vec![r#"["Power",2,["Rational",1,2]]"#, r#"["Power",3,["Rational",1,2]]"#]
    );
    assert_eq!(
        run(r#"["Equal",["Multiply","ImaginaryUnit","x"],1]"#, Domain::Complex).0,
        "{≈0.000000-1.000000i}"
    );
    assert_eq!(real(r#"["Equal",["Multiply","ImaginaryUnit","x"],1]"#), "empty");
    assert_eq!(
        real(r#"["Equal",["Subtract",["Power","x",3],["Root",2,3]],0]"#),
        "{≈1.080060}"
    );
    assert_eq!(
        real(r#"["Equal",["Multiply",["Subtract",["Sqrt",8],["Multiply",2,["Sqrt",2]]],"x"],1]"#),
        "empty"
    );
    assert_eq!(
        real(r#"["Equal",["Multiply",["Subtract",["Sqrt",8],["Multiply",2,["Sqrt",2]]],"x"],0]"#),
        "(-inf, +inf)"
    );
    assert_eq!(real(r#"["Less",["Multiply",["Sqrt",2],"x"],1]"#), "(-inf, ≈0.707107)");
}

#[test]
fn routing_to_the_owning_gates() {
    let cases = [
        (
            r#"["Equal",["Sin","x"],["Rational",1,2]]"#,
            "incomplete-implementation: EQUATION-PERIODIC1: sin of the variable",
        ),
        (
            r#"["Equal",["Exp","x"],2]"#,
            "incomplete-implementation: EQUATION-GENERATORS1: exp of the variable",
        ),
        (
            r#"["Equal",["Power",2,"x"],8]"#,
            "incomplete-implementation: EQUATION-GENERATORS1: the variable appears in an exponent",
        ),
        (
            r#"["Equal",["Sqrt","x"],2]"#,
            "incomplete-implementation: EQUATION-CONSTRAINTS1: a non-integer power of the variable (radical)",
        ),
        (
            r#"["Equal",["Abs","x"],2]"#,
            "incomplete-implementation: EQUATION-CONSTRAINTS1: abs of the variable",
        ),
        (
            r#"["Equal",["Multiply","a","x"],1]"#,
            "incomplete-implementation: EQUATION-PARAMETERS1: parameters a",
        ),
        (
            r#"["Equal",["Multiply","Pi","x"],1]"#,
            "incomplete-implementation: EQUATION-PARAMETERS1: transcendental coefficient (π)",
        ),
    ];
    for (json, expected) in cases {
        assert_eq!(real(json), expected, "{json}");
    }
}

#[test]
fn the_verifier_rejects_a_wrong_set() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let problem = problem_of(&mut s, r#"["Equal",["Subtract",["Power","x",2],4],0]"#, Domain::Real);
    let outcome = decide_polynomial_problem(&mut s, &problem).unwrap();
    let EquationOutcome::Solved {
        proof,
        set: SolutionSet::Finite { variables, mut points },
    } = outcome
    else {
        panic!("solved")
    };
    points.pop();
    let wrong = EquationOutcome::Solved {
        proof,
        set: SolutionSet::Finite { variables, points },
    };
    let e = verify_outcome(&mut s, &problem, &wrong).unwrap_err();
    assert_eq!(
        e.reason,
        "the answer differs from the one the exact method gives when it runs again"
    );
}

/// Decides `json` over ℝ and returns the store, the problem and the outcome (verified).
fn solved(json: &str) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let problem = problem_of(&mut s, json, Domain::Real);
    let outcome = decide_polynomial_problem(&mut s, &problem).unwrap();
    let _ = verify_outcome(&mut s, &problem, &outcome).unwrap();
    (s, problem, outcome)
}

fn rejected(s: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome, reason: &str) {
    let e = verify_outcome(s, problem, outcome).expect_err("the verifier accepts a tampered outcome");
    assert_eq!(e.code, crate::core::execution::Code::VerificationFailed, "{e:?}");
    assert!(e.reason.contains(reason), "{} does not name {reason}", e.reason);
}

#[test]
fn the_verifier_rejects_added_removed_and_forged_points() {
    let (mut s, problem, outcome) = solved(r#"["Equal",["Power","x",2],2]"#);
    let EquationOutcome::Solved {
        set: SolutionSet::Finite { variables, points },
        proof,
    } = outcome
    else {
        panic!("finite")
    };
    let (minus, plus) = (points[0].clone(), points[1].clone());
    let with = |pts: Vec<Vec<PointValue>>| EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: variables.clone(),
            points: pts,
        },
        proof: proof.clone(),
    };
    let five = vec![PointValue::Rational(crate::core::algebra::rational::Rational::integer(
        5.into(),
    ))];
    rejected(
        &mut s,
        &problem,
        &with(vec![minus.clone(), plus.clone(), five]),
        "differs",
    );
    rejected(&mut s, &problem, &with(vec![plus.clone()]), "differs");
    rejected(
        &mut s,
        &problem,
        &EquationOutcome::Empty { proof: proof.clone() },
        "claimed empty",
    );
    // A forged form: the form of −√2 attached to +√2.
    let PointValue::Algebraic { form: minus_form, .. } = &minus[0] else {
        panic!("algebraic")
    };
    let PointValue::Algebraic { root, .. } = &plus[0] else {
        panic!("algebraic")
    };
    let forged = vec![PointValue::Algebraic {
        root: root.clone(),
        form: *minus_form,
    }];
    rejected(&mut s, &problem, &with(vec![minus.clone(), forged]), "radical form");
}

#[test]
fn the_verifier_rejects_wrong_closedness() {
    let (mut s, problem, outcome) = solved(r#"["GreaterEqual",["Divide",["Subtract","x",1],["Add","x",2]],0]"#);
    let EquationOutcome::Solved {
        set: SolutionSet::Intervals { variables, intervals },
        proof,
    } = outcome
    else {
        panic!("intervals")
    };
    let with = |list: Vec<Interval>| EquationOutcome::Solved {
        set: SolutionSet::Intervals {
            variables: variables.clone(),
            intervals: list,
        },
        proof: proof.clone(),
    };
    let mut flipped = intervals.clone();
    flipped[1].lo_closed = false;
    rejected(&mut s, &problem, &with(flipped), "differs");
    let mut pole = intervals.clone();
    pole[0].hi_closed = true;
    rejected(&mut s, &problem, &with(pole), "differs");
}

#[test]
fn the_verifier_rejects_a_broken_log_and_a_foreign_problem() {
    let (mut s, problem, outcome) =
        solved(r#"["Equal",["Divide",["Subtract",["Power","x",2],1],["Subtract","x",1]],2]"#);
    let EquationOutcome::Empty { proof } = outcome.clone() else {
        panic!("empty")
    };
    assert_eq!(proof.records[0].rule, "natural-domain");
    let mut dropped = (*proof).clone();
    dropped.records.remove(0);
    rejected(
        &mut s,
        &problem,
        &EquationOutcome::Empty {
            proof: Box::new(dropped),
        },
        "discontinuity",
    );
    let mut measure = (*proof).clone();
    measure.records[0].measure.after = vec![1.into()];
    rejected(
        &mut s,
        &problem,
        &EquationOutcome::Empty {
            proof: Box::new(measure),
        },
        "did not decrease",
    );
    let one = vec![PointValue::Rational(crate::core::algebra::rational::Rational::integer(
        1.into(),
    ))];
    let claim = EquationOutcome::Solved {
        set: SolutionSet::Finite {
            variables: vec!["x".into()],
            points: vec![one],
        },
        proof,
    };
    rejected(&mut s, &problem, &claim, "the exact method finds none");
    let other = problem_of(&mut s, r#"["Equal","x",3]"#, Domain::Real);
    rejected(&mut s, &other, &outcome, "does not start from the problem");
}

#[test]
fn typed_resource_stops_never_partial_answers() {
    let mut tiny = ExpressionStore::new(Ctx::new(20_000, u64::MAX));
    let json = r#"["Equal",["Add",1,["Multiply",-3,"x"],["Power","x",7]],0]"#;
    let problem = problem_of(&mut tiny, json, Domain::Real);
    let outcome = decide_polynomial_problem(&mut tiny, &problem).unwrap();
    assert!(
        matches!(outcome, EquationOutcome::Resource(crate::core::execution::Stop::Work)),
        "{outcome:?}"
    );
    assert_eq!(real(json).chars().filter(|c| *c == '≈').count(), 3);
}
