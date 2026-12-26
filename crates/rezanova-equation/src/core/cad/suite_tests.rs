// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `cad/parameters.test.ts`, `cad/quantifiers.test.ts` and `cad/verify.test.ts`, ported with their cases
//! and expected answers (W0C-1 PORT4). The rows are the requests TypeScript's LaTeX reader builds
//! (`core/suite_rows.tsv`), read through the Rust row reading. Not ported: the wire round trip (`representation/wire`
//! is test-only in TypeScript) and the LaTeX reader's own checks (`autoTargets`, `checkRows`), which are TypeScript's.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::feasible::feasible_point;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Res};
use crate::core::parameters::assume::assume_outcome;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, RelationProblem};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PointValue, RegionCell, SolutionSet,
};
use crate::core::test_support::{describe, lowered};

struct Solved {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
    text: String,
}

fn solve(key: &str) -> Solved {
    let (mut s, problem, _) = lowered(key);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{key}: {e:?}"));
    let text = describe(&mut s, &outcome);
    Solved {
        s,
        problem,
        outcome,
        text,
    }
}

impl Solved {
    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_equation_outcome(&mut self.s, &self.problem, o)
    }

    fn verified(mut self) -> Solved {
        let o = self.outcome.clone();
        let _ = self.verify(&o).unwrap_or_else(|e| panic!("{}: {e:?}", self.text));
        self
    }

    fn with_set(&self, set: SolutionSet) -> EquationOutcome {
        match &self.outcome {
            EquationOutcome::Solved { proof, .. } => EquationOutcome::Solved {
                set,
                proof: proof.clone(),
            },
            other => panic!("not solved: {other:?}"),
        }
    }
}

/// A failure whose reason contains one of `any`.
fn rejects(r: Res<Evidence>, any: &[&str]) {
    let e = r.expect_err("the verifier accepted a tampered answer");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    // Since EQUATION-CHECK1 part 4 the proof finds most of them first, at an exact point.
    let exact = [
        "the answer holds a point",
        "the answer misses a point",
        "an end of the answer has no value",
    ];
    assert!(any.iter().chain(&exact).any(|a| e.reason.contains(a)), "{}", e.reason);
}

fn case_count(o: &EquationOutcome) -> usize {
    match o {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(c),
            ..
        } => c.len(),
        _ => 0,
    }
}

fn q(s: &mut ExpressionStore, n: i64, d: i64) -> Endpoint {
    Endpoint::Value(PointValue::Rational(
        rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap(),
    ))
}

// ---- cad/parameters.test.ts ----

#[test]
fn parameters_as_outer_levels_give_verified_case_trees() {
    // Root order across polynomials, a depressed cubic, and a parametric region in two unknowns. W3a task 3: two
    // letters get sign conditions (on the owner's list): the cubic's four cases of the design's §3 instead of six with
    // bounds such as −2√(−3a³)/9 < b, and five cases for x² < a, x > b instead of four, one of which needed b < −√a.
    for (key, cases) in [
        ("x^2<a ; x>b | x | real", 5),
        ("x^3+ax+b=0 | x | real", 4),
        ("x^2+y^2<a ; y>x | x,y | real", 2),
    ] {
        let r = solve(key);
        assert_eq!(case_count(&r.outcome), cases, "{key}: {}", r.text);
        r.verified();
    }
}

#[test]
fn a_plain_set_when_no_condition_on_the_parameters_is_needed() {
    let r = solve("x+y<a ; x-y>b | x,y | real");
    assert!(
        matches!(
            r.outcome,
            EquationOutcome::Solved {
                set: SolutionSet::Cylindrical { .. },
                ..
            }
        ),
        "{}",
        r.text
    );
    r.verified();
}

#[test]
fn opposite_cases_with_one_answer_join_into_nonzero() {
    let (mut s, problem, assumptions) = lowered("x^2yc+x^3=axy ; a<0 | x | real");
    let outcome = decide_equation(&mut s, &problem).unwrap();
    let o = assume_outcome(&mut s, &problem, &assumptions, &outcome).unwrap();
    // Every case is decided against the coupled assumption: no "could not be checked" note.
    assert!(o.complete);
    let cases = match &o.outcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(c),
            ..
        } => c.clone(),
        _ => Vec::new(),
    };
    assert!(
        cases
            .iter()
            .any(|c| c.conditions.iter().any(|k| k.kind == ConditionKind::Nonzero))
    );
    let _ = verify_equation_outcome(&mut s, &problem, &outcome).unwrap();
}

#[test]
fn conjunctions_in_several_parameters_are_decided_exactly() {
    let (mut s, _, _) = lowered("x=1 | x | real");
    let a = s.symbol("a").unwrap();
    let b = s.symbol("b").unwrap();
    let bb = s.mul(&[b, b]).unwrap();
    let four = s.integer(4).unwrap();
    let fa = s.mul(&[four, a]).unwrap();
    let disc = s.sub(bb, fa).unwrap();
    let nd = s.neg(disc).unwrap();
    let all = [
        Condition::unary(ConditionKind::Positive, a),
        Condition::unary(ConditionKind::Positive, nd),
        Condition::unary(ConditionKind::Positive, b),
    ];
    assert_eq!(feasible_point(&mut s, &all).unwrap().map(|p| p.is_some()), Some(true));
    // a·b > 0, a > 0 and b < 0 cannot hold together.
    let ab = s.mul(&[a, b]).unwrap();
    let nb = s.neg(b).unwrap();
    let none = [
        Condition::unary(ConditionKind::Positive, ab),
        Condition::unary(ConditionKind::Positive, a),
        Condition::unary(ConditionKind::Positive, nb),
    ];
    assert_eq!(feasible_point(&mut s, &none).unwrap().map(|p| p.is_some()), Some(false));
}

// ---- cad/quantifiers.test.ts ----

#[test]
fn quantifiers_are_eliminated_into_regions_of_the_free_names() {
    for (key, text) in [
        (r"\forall x: x^2+ax+1>0 | auto | real", "(-2, 2)"),
        (r"\exists y: x^2+y^2<1 | auto | real", "(-1, 1)"),
        (r"\exists x: x^2+bx+1=0 | auto | real", "(-inf, -2] ∪ [2, +inf)"),
        (r"\forall y: \left(x-y\right)^2\ge0 | auto | real", "(-inf, +inf)"),
        (r"\forall x,\exists y: y^2=x+a | auto | real", "empty"),
        (r"\exists x,\forall y: y^2\ge a+x^2 | auto | real", "(-inf, 0]"),
    ] {
        let r = solve(key);
        assert_eq!(r.text, text, "{key}");
        r.verified();
    }
}

#[test]
fn a_region_in_two_free_names() {
    let r = solve(r"\exists z: x^2+y^2+z^2<1 | auto | real");
    assert_eq!(r.problem.targets, ["x", "y"]);
    assert!(r.text.starts_with("x ∈ (-1, 1) ∧ y ∈ ("), "{}", r.text);
    r.verified();
}

#[test]
fn statements_whose_every_name_is_quantified_are_true_or_false() {
    for (key, text) in [
        (r"\forall x: x^2+1>0 |  | real", "True"),
        (r"\exists x: x^2<0 |  | real", "False"),
        (r"\forall x,\exists y: y>x^2 |  | real", "True"),
        (r"\exists x,\forall y: y>x |  | real", "False"),
    ] {
        let r = solve(key);
        assert_eq!(r.text, text, "{key}");
        r.verified();
    }
}

#[test]
fn a_wrong_region_and_a_wrong_truth_value_are_rejected() {
    let mut r = solve(r"\forall x: x^2+ax+1>0 | auto | real");
    let (lo, hi) = (q(&mut r.s, -3, 1), q(&mut r.s, 2, 1));
    let wide = r.with_set(SolutionSet::Intervals {
        variables: vec!["a".into()],
        intervals: vec![Interval {
            lo,
            hi,
            lo_closed: false,
            hi_closed: false,
        }],
    });
    rejects(r.verify(&wide), &["does not satisfy", "another variable order"]);
    let mut t = solve(r"\forall x: x^2+1>0 |  | real");
    let wrong = t.with_set(SolutionSet::Truth(false));
    rejects(t.verify(&wrong), &["truth differs"]);
}

// ---- cad/verify.test.ts ----

#[test]
fn decomposition_answers_are_verified() {
    for key in [
        "x^2+y^2<1 ; y>x | x,y | real",
        "x^2+y^2<4 ; x^2+y^2>1 | x,y | real",
        r"x^2+y^2<1\lor x>2 | x,y | real",
        "x^2+y^2=5 ; xy=2 ; x>0 | x,y | real",
        "x^2+y^2<1 ; x+y>2 | x,y | real",
        r"x^2+y^2+z^2\le1 ; z=x+y | x,y,z | real",
        "y^3+xy+1<0 | x,y | real",
        // A disc minus a line, a quartic with root-function bounds, a cubic curve with a range row, the heart curve.
        r"x^2+y^2<1 ; x\ne y | x,y | real",
        "x^4+y^4-4xy<0 | x,y | real",
        r"y^2\le x^3-x ; x\le2 | x,y | real",
        "(x^2+y^2-1)^3<x^2y^3 | x,y | real",
        "x^2+y^2+z^2<1 ; x+y+z>1 ; xyz>0 | x,y,z | real",
    ] {
        let r = solve(key);
        assert!(
            matches!(
                r.outcome,
                EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }
            ),
            "{key}: {}",
            r.text
        );
        r.verified();
    }
}

#[test]
fn a_dropped_cell_a_moved_bound_a_wrong_closed_end_and_an_extra_cell_are_rejected() {
    let mut r = solve("x^2+y^2<4 ; x^2+y^2>1 | x,y | real");
    let (variables, cells) = match &r.outcome {
        EquationOutcome::Solved {
            set: SolutionSet::Cylindrical { variables, cells },
            ..
        } => (variables.clone(), cells.clone()),
        other => panic!("not a region: {other:?}"),
    };
    let region = |cells: Vec<RegionCell>| SolutionSet::Cylindrical {
        variables: variables.clone(),
        cells,
    };
    let o = r.with_set(region(cells[1..].to_vec()));
    rejects(r.verify(&o), &["another variable order"]);
    let mut moved = cells.clone();
    moved[0].lo = q(&mut r.s, -3, 1);
    let o = r.with_set(region(moved));
    rejects(r.verify(&o), &["does not satisfy", "another variable order"]);
    // The outer circle y = √(4 − x²) is not part of the open annulus.
    let mut closed = cells.clone();
    let mut inner = closed[0].children.clone().expect("children");
    inner[0].hi_closed = true;
    closed[0].children = Some(vec![inner[0].clone()]);
    let o = r.with_set(region(closed));
    rejects(r.verify(&o), &["another variable order"]);
    let mut extra = cells.clone();
    let (lo, hi) = (q(&mut r.s, 5, 1), q(&mut r.s, 6, 1));
    extra.push(RegionCell {
        lo,
        hi,
        lo_closed: false,
        hi_closed: false,
        children: None,
    });
    let o = r.with_set(region(extra));
    rejects(r.verify(&o), &["does not satisfy"]);
}

/// W2d (spec §7.2.3): sectors first, and sectors only where the full-dimensional cells decide, give the same answers
/// as lifting every cell in order.
#[test]
fn bound_levels_by_sectors_give_the_same_answers() {
    use crate::core::cad::CadSettings;
    let on = CadSettings::default();
    let off = CadSettings {
        sectors_first: false,
        sectors_only: false,
        field_sectors: false,
        verifier_sectors: false,
        ..on
    };
    for key in [
        r"\forall x: x^2+ax+1>0 | auto | real",
        r"\exists y: x^2+y^2<1 | auto | real",
        r"\exists x: x^2+bx+1=0 | auto | real",
        r"\forall y: \left(x-y\right)^2\ge0 | auto | real",
        r"\exists x,\forall y: y^2\ge a+x^2 | auto | real",
        r"\forall x,\exists y: y>x^2 |  | real",
        r"\exists x,\forall y: y>x |  | real",
    ] {
        let mut answers = Vec::new();
        for settings in [on, off] {
            let (mut s, problem, _) = lowered(key);
            s.ctx.set_cad(settings);
            let o = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{key}: {e:?}"));
            answers.push(describe(&mut s, &o));
            // Decision 51: each verifier accepts the answer, its second decomposition lifting sectors only or every
            // cell of a bound level.
            for verifier in [on, off] {
                s.ctx.set_cad(verifier);
                let _ = verify_equation_outcome(&mut s, &problem, &o).unwrap_or_else(|e| panic!("{key}: {e:?}"));
            }
        }
        assert_eq!(answers[0], answers[1], "{key}");
    }
}

/// Decision 51: a verifier whose second decomposition lifts sectors only (an open formula under ∃, a closed one under
/// ∀) still rejects a wrong region and a wrong truth value.
#[test]
fn a_verifier_lifting_sectors_only_rejects_wrong_answers() {
    let mut r = solve(r"\exists y: x^2+y^2<1 | auto | real");
    let (lo, hi) = (q(&mut r.s, -2, 1), q(&mut r.s, 1, 1));
    let wide = r.with_set(SolutionSet::Intervals {
        variables: vec!["x".into()],
        intervals: vec![Interval {
            lo,
            hi,
            lo_closed: false,
            hi_closed: false,
        }],
    });
    rejects(r.verify(&wide), &["does not satisfy", "another variable order"]);
    let mut t = solve(r"\exists x: x^2<0 |  | real");
    let wrong = t.with_set(SolutionSet::Truth(true));
    rejects(t.verify(&wrong), &["truth differs"]);
}
