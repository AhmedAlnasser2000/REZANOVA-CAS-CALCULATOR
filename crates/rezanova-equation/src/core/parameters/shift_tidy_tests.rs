// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `parameters/shift.test.ts` and `parameters/tidy.test.ts`, ported with their cases and expected answers
//! (W0C-1 PORT4). The shift suite's rows are the requests TypeScript's LaTeX reader builds (`core/suite_rows.tsv`).

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::Res;
use crate::core::parameters::assume::{assume_outcome, verify_assumed_outcome};
use crate::core::parameters::shift::shift_plan;
use crate::core::parameters::tidy::tidy_condition;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::mathjson::read_relations;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Relation, RelationProblem, canonical_relation, condition_key,
};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{lowered, problem_in, store};

// ---- shift.test.ts ----

fn decide(key: &str) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let (mut s, problem, _) = lowered(key);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{key}: {e:?}"));
    if matches!(outcome, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        let _ = verify_equation_outcome(&mut s, &problem, &outcome).unwrap_or_else(|e| panic!("{key}: {e:?}"));
    }
    (s, problem, outcome)
}

fn value_kinds(o: &EquationOutcome) -> Vec<&'static str> {
    fn walk(s: &SolutionSet) -> Vec<&'static str> {
        match s {
            SolutionSet::Finite { points, .. } => points
                .iter()
                .map(|p| match &p[0] {
                    PointValue::Rational(_) => "rational",
                    PointValue::Algebraic { .. } => "algebraic",
                    PointValue::Expression(_) => "expression",
                    PointValue::Root(_) => "root",
                })
                .collect(),
            SolutionSet::CaseTree(cases) => cases.iter().flat_map(|c| walk(&c.set)).collect(),
            other => vec![other.kind()],
        }
    }
    match o {
        EquationOutcome::Solved { set, .. } => walk(set),
        other => vec![other.kind()],
    }
}

#[test]
fn binomials_after_a_shift_have_closed_form_values() {
    for key in [
        "(x+a)^{13}=b | auto | real",
        "(2x+a)^{5}=b | auto | real",
        "(x+a)^{4}=b | auto | real",
        "x^{13}=b | auto | real",
        "2x^{5}+3=b | auto | real",
    ] {
        let kinds = value_kinds(&decide(key).2);
        assert!(kinds.iter().all(|k| *k == "expression"), "{key}: {kinds:?}");
    }
}

#[test]
fn a_root_value_stays_when_the_shifted_polynomial_is_not_a_binomial() {
    assert_eq!(value_kinds(&decide("(x-a)^3+2(x-a)=b | auto | real").2), ["root"]);
}

#[test]
fn the_shift_applies_only_when_at_most_one_parameter_remains() {
    let (mut s, p, _) = decide("(x+a)^{13}=b | auto | real");
    assert_eq!(shift_plan(&mut s, &p).unwrap().expect("a plan").sub.parameters, ["b"]);
    let (mut s, p, _) = decide("x^3+a x^2+b=0 | auto | real");
    assert!(shift_plan(&mut s, &p).unwrap().is_none());
}

fn zero_product(key: &str, count: usize) {
    let (_, _, o) = decide(key);
    match o {
        EquationOutcome::Solved {
            set: SolutionSet::Finite { points, .. },
            ..
        } => assert_eq!(points.len(), count, "{key}"),
        other => panic!("{key}: {other:?}"),
    }
}

#[test]
fn a_zero_product_gives_one_value_per_factor() {
    zero_product("(z-a)(z-b)(z-c)(z-d)(z-f)=0 | z | real", 5);
}

/// The 13-factor products take about 130 s unoptimised and 45 s optimised (user, 2026-12-09: the optimised lane).
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn a_zero_product_of_13_factors_gives_one_value_per_factor() {
    for domain in ["real", "complex"] {
        zero_product(
            &format!("(z-a)(z-b)(z-c)(z-d)(z-f)(z-g)(z-h)(z-j)(z-k)(z-l)(z-m)(z-n)(z-p)=0 | z | {domain}"),
            13,
        );
    }
}

#[test]
fn quadratic_factors_bring_their_own_cases() {
    let (_, _, o) = decide("(z^2-a)(z-b)(z^2-c)(z-d)(z^2-m)(z-f)(z^2-g)(z-h)=0 | auto | real");
    match o {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } => assert_eq!(cases.len(), 16),
        other => panic!("{other:?}"),
    }
}

#[test]
fn exclusion_splitting_gives_the_complete_case_list() {
    for key in [
        r"\frac{z-a}{z-b}=k | auto | real",
        r"\frac{z^2-a}{z-b}=c | auto | real",
        r"\frac{\frac{z-a}{z+b}}{\frac{z+c}{z-d}}=k | auto | real",
    ] {
        let (_, _, o) = decide(key);
        assert!(
            matches!(
                o,
                EquationOutcome::Solved {
                    set: SolutionSet::CaseTree(_),
                    ..
                }
            ),
            "{key}: {o:?}"
        );
    }
}

#[test]
fn the_outer_power_decomposition() {
    for (key, kind) in [
        (r"\left(\frac{z-a}{z-m}\right)^3=b | auto | real", "solved"),
        (r"\left(\frac{z-a}{z-m}\right)^2=b | auto | real", "solved"),
        // The inner equation u = w is a cubic with two parameters: its typed refusal arrives in seconds.
        (
            r"\left(\frac{z^3+z+1}{z-m}\right)^3=b | auto | real",
            "incomplete-implementation",
        ),
        (
            r"\left(\frac{z^4+z+1}{z-m}\right)^2=b | auto | real",
            "incomplete-implementation",
        ),
    ] {
        assert_eq!(decide(key).2.kind(), kind, "{key}");
    }
}

// ---- tidy.test.ts ----

struct Assumed {
    s: ExpressionStore,
    problem: RelationProblem,
    assumptions: Vec<Relation>,
    full: EquationOutcome,
    outcome: EquationOutcome,
}

fn setup(json: &str, given: &[&str]) -> Assumed {
    let mut s = store();
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let mut assumptions = Vec::new();
    for a in given {
        let j = rezanova_contract::json::parse(a).unwrap();
        for r in read_relations(&mut s, &j).unwrap().unwrap() {
            assumptions.push(canonical_relation(&s, &r));
        }
    }
    let full = decide_equation(&mut s, &problem).unwrap();
    let outcome = assume_outcome(&mut s, &problem, &assumptions, &full).unwrap().outcome;
    Assumed {
        s,
        problem,
        assumptions,
        full,
        outcome,
    }
}

impl Assumed {
    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_assumed_outcome(&mut self.s, &self.problem, &self.assumptions, &self.full, o)
    }

    fn verified(&mut self) {
        let o = self.outcome.clone();
        let _ = self.verify(&o).unwrap();
    }
}

fn conditions_of(o: &EquationOutcome) -> Vec<Condition> {
    match o {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } => cases.iter().flat_map(|c| c.conditions.clone()).collect(),
        _ => Vec::new(),
    }
}

fn keys(s: &ExpressionStore, cs: &[Condition]) -> Vec<String> {
    let mut k: Vec<String> = cs.iter().map(|c| condition_key(s, c)).collect();
    k.sort();
    k
}

// I = c(eˣ − 1): the full outcome's cases carry c·I + c² > 0 and −c² − c·I ≥ 0.
const DIODE: &str = r#"["Equal","I",["Multiply","c",["Add",["Exp","x"],-1]]]"#;

fn pos(e: ExprId) -> Condition {
    Condition::unary(ConditionKind::Positive, e)
}

#[test]
fn a_positive_factor_is_dropped() {
    let mut s = setup(DIODE, &[r#"["Greater","c",0]"#]);
    let i = s.s.symbol("I").unwrap();
    let c = s.s.symbol("c").unwrap();
    let sum = s.s.add(&[i, c]).unwrap();
    let ni = s.s.neg(i).unwrap();
    let nc = s.s.neg(c).unwrap();
    let negated = s.s.add(&[ni, nc]).unwrap();
    let expected = [pos(sum), Condition::unary(ConditionKind::Nonnegative, negated)];
    assert_eq!(keys(&s.s, &conditions_of(&s.outcome)), keys(&s.s, &expected));
    s.verified();
}

#[test]
fn a_negative_factor_flips() {
    let mut s = setup(r#"["Equal","y",["Multiply","a",["Exp","x"]]]"#, &[r#"["Less","a",0]"#]);
    let y = s.s.symbol("y").unwrap();
    let ny = s.s.neg(y).unwrap();
    let expected = [pos(ny), Condition::unary(ConditionKind::Nonnegative, y)];
    assert_eq!(keys(&s.s, &conditions_of(&s.outcome)), keys(&s.s, &expected));
    s.verified();
}

#[test]
fn a_factor_whose_strict_sign_is_not_proven_stays() {
    let mut s = setup(DIODE, &[r#"["NotEqual","c",0]"#]);
    let full = keys(&s.s, &conditions_of(&s.full));
    assert!(keys(&s.s, &conditions_of(&s.outcome)).iter().all(|k| full.contains(k)));
    s.verified();
}

#[test]
fn the_cases_other_conditions_count_too() {
    let mut s = setup(DIODE, &[r#"["GreaterEqual","c",0]"#]);
    let i = s.s.symbol("I").unwrap();
    let c = s.s.symbol("c").unwrap();
    let tidied = keys(&s.s, &conditions_of(&s.outcome));
    let sum = s.s.add(&[i, c]).unwrap();
    assert!(tidied.contains(&condition_key(&s.s, &pos(sum))));
    assert!(tidied.contains(&condition_key(&s.s, &Condition::unary(ConditionKind::Nonzero, c))));
    s.verified();
}

#[test]
fn a_symbol_in_a_denominator_is_left_alone() {
    let mut s = store();
    let c = s.symbol("c").unwrap();
    let i = s.symbol("I").unwrap();
    let sum = s.add(&[i, c]).unwrap();
    let q = s.div(sum, c).unwrap();
    let mut never = |_: &mut ExpressionStore, _: &[Condition]| Ok(Some(false));
    assert!(
        tidy_condition(&mut s, &pos(q), &[pos(c)], &mut never)
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_original_stays_when_the_certificate_is_undecided_or_fails() {
    let mut s = store();
    let c = s.symbol("c").unwrap();
    let i = s.symbol("I").unwrap();
    let ci = s.mul(&[c, i]).unwrap();
    let two = s.integer(2).unwrap();
    let c2 = s.pow(c, two).unwrap();
    let e = s.add(&[ci, c2]).unwrap();
    let condition = pos(e);
    let known = [pos(c)];
    // The sign of c is proven (both sign questions answer false); only the certificate's answer varies.
    let tidy = |s: &mut ExpressionStore, certificate: Option<bool>| {
        let mut deciding =
            |_: &mut ExpressionStore, cs: &[Condition]| Ok(if cs.len() == 2 { Some(false) } else { certificate });
        tidy_condition(s, &condition, &known, &mut deciding).unwrap()
    };
    assert!(tidy(&mut s, Some(false)).is_some());
    assert!(tidy(&mut s, None).is_none());
    assert!(tidy(&mut s, Some(true)).is_none());
}

#[test]
fn the_verifier_rejects_a_kept_condition_that_is_not_equivalent() {
    let mut s = setup(DIODE, &[r#"["Greater","c",0]"#]);
    let (cases, proof) = match &s.outcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof,
        } => (cases.clone(), proof.clone()),
        other => panic!("expected cases: {other:?}"),
    };
    let i = s.s.symbol("I").unwrap();
    let c = s.s.symbol("c").unwrap();
    let sum = s.s.add(&[i, c]).unwrap();
    let target = condition_key(&s.s, &pos(sum));
    let tampered_cases = cases
        .into_iter()
        .map(|mut k| {
            for d in &mut k.conditions {
                if condition_key(&s.s, d) == target {
                    *d = pos(i);
                }
            }
            k
        })
        .collect();
    let tampered = EquationOutcome::Solved {
        set: SolutionSet::CaseTree(tampered_cases),
        proof,
    };
    // Rejected by the proof itself, with the exact values it fails at, before the re-derivation.
    let e = s.verify(&tampered).expect_err("accepted");
    assert!(
        e.reason
            .contains("no case covers these values, which the assumptions allow"),
        "{}",
        e.reason
    );
    assert!(
        s.s.ctx.refutation().is_some_and(|v| v.contains("c = ")),
        "{:?}",
        s.s.ctx.refutation()
    );
}
