// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `logic/logic.test.ts`, ported with its cases and expected answers (W0C-1 PORT4). The rows are the
//! requests TypeScript's LaTeX reader builds (`core/suite_rows.tsv`), read through the Rust row reading. Not ported:
//! the LaTeX reader's own checks (`parseRow`, `checkRows`), which are TypeScript's, and the wire round trip
//! (`representation/wire` is test-only in TypeScript).

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::Code;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{RelationProblem, formula_key};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet, finite_set};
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

fn text(key: &str) -> String {
    solve(key).text
}

#[test]
fn not_is_pushed_onto_relations_and_formulas_stay_canonical() {
    let a = solve(r"\neg\left(x<0\land x>3\right) | x | real");
    let b = solve(r"x\ge0\lor x\le3 | x | real");
    let ka: Vec<String> = a.problem.formulas.iter().map(|f| formula_key(&a.s, f)).collect();
    let kb: Vec<String> = b.problem.formulas.iter().map(|f| formula_key(&b.s, f)).collect();
    assert_eq!(ka, kb);
    assert_eq!(a.problem.hash, b.problem.hash);
}

#[test]
fn the_disjuncts_are_united_intervals_joined_and_points_inside_them_merged() {
    assert_eq!(text(r"x<0\lor x>3 | x | real"), "(-inf, 0) ∪ (3, +inf)");
    assert_eq!(text(r"x<0\lor x<1 | x | real"), "(-inf, 1)");
    assert_eq!(text(r"x^2<4\lor x=1 | x | real"), "(-2, 2)");
    assert_eq!(text(r"x^2=1\lor x^2=4 | x | real"), "{-2, -1, 1, 2}");
    assert_eq!(text(r"\neg\left(x^2\le1\right) | x | real"), "(-inf, -1) ∪ (1, +inf)");
}

#[test]
fn any_slice_works_trig_with_a_range_row_and_over_c() {
    let mut r = solve(r"\sin x=0\lor x^2=1 ; -4\le x\le4 | x | real");
    let o = r.outcome.clone();
    let _ = verify_equation_outcome(&mut r.s, &r.problem, &o).unwrap();
    assert!(
        matches!(
            r.outcome,
            EquationOutcome::Solved {
                set: SolutionSet::Finite { .. },
                ..
            }
        ),
        "{}",
        r.text
    );
    let mut c = solve(r"x^2=-1\lor x=2 | x | complex");
    let o = c.outcome.clone();
    let _ = verify_equation_outcome(&mut c.s, &c.problem, &o).unwrap();
    assert!(c.text.contains('2'), "{}", c.text);
}

#[test]
fn empty_when_every_disjunct_is_and_quantifiers_off_the_polynomial_reals_are_refused() {
    assert!(matches!(
        solve(r"x^2<0\lor x^2=-1 | x | real").outcome,
        EquationOutcome::Empty { .. }
    ));
    match solve(r"\forall y: e^y+x>0 | x | real").outcome {
        EquationOutcome::IncompleteImplementation(reason) => {
            assert!(reason.contains("EQUATION-SEMIALGEBRAIC1: quantifiers"), "{reason}")
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_disjunct_is_verified_and_an_answer_that_is_not_their_union_is_rejected() {
    let mut r = solve(r"x<0\lor x=5 | x | real");
    let o = r.outcome.clone();
    let _ = verify_equation_outcome(&mut r.s, &r.problem, &o).unwrap();
    let EquationOutcome::Solved { proof, .. } = &r.outcome else {
        panic!("{}", r.text)
    };
    let five = crate::core::algebra::rational::rational(&mut r.s.ctx, 5.into(), 1.into()).unwrap();
    let tampered = EquationOutcome::Solved {
        set: finite_set(&["x".to_string()], vec![vec![PointValue::Rational(five)]]).unwrap(),
        proof: proof.clone(),
    };
    let e = verify_equation_outcome(&mut r.s, &r.problem, &tampered).expect_err("accepted");
    assert_eq!(e.code, Code::VerificationFailed);
    assert!(e.reason.contains("union of its disjuncts"), "{}", e.reason);
}
