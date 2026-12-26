// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Constants beside letters (W3a task 4): the answers of the design's §3 and of formulas from physics and geometry,
//! each proven; constants tied to each other; the refusals that stay; and changed answers, none of them proven.

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx};
use crate::core::parameters::beside_constants::UNDECIDED_SIGN;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, SolutionSet};
use crate::core::test_support::{describe, problem_in, store};

struct Decided {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
}

fn decided(json: &str, targets: &[&str]) -> Decided {
    decided_in(json, targets, Domain::Real)
}

fn decided_in(json: &str, targets: &[&str], domain: Domain) -> Decided {
    let mut s = store();
    let problem = problem_in(&mut s, json, domain, targets);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    Decided { s, problem, outcome }
}

/// The answer's text, with whether this route gave it. Its check must prove it.
fn proven(json: &str, targets: &[&str]) -> (String, bool) {
    let mut d = decided(json, targets);
    let text = describe(&mut d.s, &d.outcome);
    let found = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    assert_eq!(found, Evidence::Proven, "{json}: {text}");
    let (EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof }) = &d.outcome else {
        panic!("not solved: {text}");
    };
    (text, proof.beside_constants)
}

/// Each answer, by this route and proven.
fn answers(list: &[(&str, &str)]) {
    for (json, want) in list {
        assert_eq!(proven(json, &["x"]), ((*want).to_string(), true), "{json}");
    }
}

/// A = πr² (design §3), √2·x = a and e·x = −a: a factor of the constants alone leaves the conditions.
#[test]
fn a_factor_of_the_constants_leaves_the_conditions() {
    answers(&[
        (
            r#"["Equal",["Multiply","Pi",["Power","x",2]],"A"]"#,
            r#"[equal 0 "A"] {0} | [positive "A"] {["Multiply",["Power",["Multiply","A","Pi"],["Rational",1,2]],["Power","Pi",-1]], ["Multiply",-1,["Power",["Multiply","A","Pi"],["Rational",1,2]],["Power","Pi",-1]]} | [positive ["Multiply",-1,"A"]] {}"#,
        ),
        (
            r#"["Equal",["Multiply",["Sqrt",2],"x"],"a"]"#,
            r#"{["Multiply","a",["Power",2,["Rational",-1,2]]]}"#,
        ),
        (
            r#"["Equal",["Multiply","ExponentialE","x"],["Negate","a"]]"#,
            r#"{["Multiply",-1,"a",["Exp",-1]]}"#,
        ),
        // The constants' letters are not named like the problem's own.
        (
            r#"["Equal",["Multiply","c1","x"],"Pi"]"#,
            r#"[equal 0 "c1"] {} | [nonzero "c1"] {["Multiply",["Power","c1",-1],"Pi"]}"#,
        ),
    ]);
}

/// πx² + ex + a = 0: π and e together, and a bound on the letter: a < e²/(4π), not 4πa < e².
#[test]
fn two_constants_and_a_bound_on_the_letter() {
    let (text, here) = proven(
        r#"["Equal",["Add",["Multiply","Pi",["Power","x",2]],["Multiply","ExponentialE","x"],"a"],0]"#,
        &["x"],
    );
    assert!(here);
    let bound = r#"["Add","a",["Multiply",["Rational",-1,4],["Exp",2],["Power","Pi",-1]]]"#;
    let cases: Vec<&str> = text.split(" | ").collect();
    assert_eq!(cases.len(), 3, "{text}");
    assert_eq!(
        cases[0],
        format!(r#"[equal 0 {bound}] {{["Multiply",["Rational",-1,2],["Exp",1],["Power","Pi",-1]]}}"#)
    );
    assert_eq!(cases[1], format!("[positive {bound}] {{}}"));
    assert!(
        cases[2].starts_with(&format!(r#"[positive ["Multiply",-1,{bound}]] {{["#)),
        "{text}"
    );
}

/// ax² + ex + 1 = 0: at a = e²/4 nothing is said about a ≠ 0, which e ≠ 0 makes needless.
#[test]
fn what_is_known_of_a_constant_makes_conditions_needless() {
    let (text, _) = proven(
        r#"["Equal",["Add",["Multiply","a",["Power","x",2]],["Multiply","ExponentialE","x"],1],0]"#,
        &["x"],
    );
    let bound = r#"["Add",["Multiply",4,"a"],["Multiply",-1,["Exp",2]]]"#;
    assert!(
        text.contains(&format!(r#"[equal 0 {bound}] {{["Multiply",-2,["Exp",-1]]}}"#)),
        "{text}"
    );
    assert!(text.contains(&format!("[positive {bound}] {{}}")), "{text}");
}

/// e² beside e, π beside √π, and √6 in the answer to a problem with √2 and √3.
#[test]
fn constants_tied_to_each_other_are_proven() {
    answers(&[
        (
            r#"["Equal",["Add",["Multiply",["Power","ExponentialE",2],"x"],["Multiply","ExponentialE","a"]],0]"#,
            r#"{["Multiply",-1,"a",["Exp",-1]]}"#,
        ),
        (
            r#"["Equal",["Add",["Multiply",["Sqrt","Pi"],"x"],["Multiply","Pi","y"]],"a"]"#,
            r#"{["Multiply",["Power","Pi",["Rational",-1,2]],["Add",["Multiply",-1,"y","Pi"],"a"]]}"#,
        ),
    ]);
    let roots = r#"["Equal",["Add",["Multiply",["Sqrt",2],["Power","x",2]],["Multiply",["Sqrt",3],"x"],"a"],0]"#;
    let (text, here) = proven(roots, &["x"]);
    assert!(here && text.split(" | ").count() == 3, "{text}");
}

/// |x − π| = a, eˣ = πa, sin(πx) = a and the pendulum T = 2π√(x/g).
#[test]
fn the_unknown_in_a_function() {
    answers(&[
        (
            r#"["Equal",["Abs",["Add","x",["Negate","Pi"]]],"a"]"#,
            r#"[equal 0 "a"] {"Pi"} | [positive "a"] {["Add","a","Pi"], ["Add","Pi",["Multiply",-1,"a"]]} | [positive ["Multiply",-1,"a"]] {}"#,
        ),
        (
            r#"["Equal",["Exp","x"],["Multiply","Pi","a"]]"#,
            r#"[nonnegative ["Multiply",-1,"a"]] {} | [positive "a"] {["Ln",["Multiply","a","Pi"]]}"#,
        ),
        (
            r#"["Equal",["Sin",["Multiply","Pi","x"]],"a"]"#,
            r#"[equal 0 ["Add",1,"a"]] {-1/2} + 2ℤ | [equal 0 ["Add",-1,"a"]] {1/2} + 2ℤ | [positive ["Add",1,["Multiply",-1,["Power","a",2]]]] {["Multiply",["Arcsin","a"],["Power","Pi",-1]], ["Multiply",["Add",["Multiply",-1,["Arcsin","a"]],"Pi"],["Power","Pi",-1]]} + 2ℤ | [positive ["Add",-1,["Power","a",2]]] {}"#,
        ),
        (
            r#"["Equal","T",["Multiply",2,"Pi",["Sqrt",["Divide","x","g"]]]]"#,
            r#"[equal 0 "g"] {} | [nonnegative "T" & nonzero "g"] {["Multiply",["Rational",1,4],["Power",["Multiply","T",["Power","Pi",-1]],2],"g"]} | [nonzero "g" & positive ["Multiply",-1,"T"]] {}"#,
        ),
    ]);
}

/// x + y = πa, xy = 1.
#[test]
fn a_system() {
    let (text, here) = proven(
        r#"["And",["Equal",["Add","x","y"],["Multiply","Pi","a"]],["Equal",["Multiply","x","y"],1]]"#,
        &["x", "y"],
    );
    assert!(here && text.split(" | ").count() == 3, "{text}");
}

/// (ln 4 − 2 ln 2)·x = a: the identity is known before any route, and today's answer stays.
#[test]
fn a_known_identity_keeps_the_answer_it_had() {
    let (text, here) = proven(
        r#"["Equal",["Multiply",["Add",["Ln",4],["Multiply",-2,["Ln",2]]],"x"],"a"]"#,
        &["x"],
    );
    assert_eq!(
        (text.as_str(), here),
        (r#"[equal 0 "a"] (-inf, +inf) | [not-equal 0 "a"] {}"#, false)
    );
}

/// (sin²1 + cos²1 − 1)·x = a: whether the factor is zero is not decided, so there is no answer, and it says why.
#[test]
fn a_hidden_zero_of_the_constants_is_refused_with_its_reason() {
    let d = decided(
        r#"["Equal",["Multiply",["Add",["Power",["Sin",1],2],["Power",["Cos",1],2],-1],"x"],"a"]"#,
        &["x"],
    );
    let EquationOutcome::IncompleteImplementation(reason) = &d.outcome else {
        panic!("{:?}", d.outcome);
    };
    assert_eq!(reason, UNDECIDED_SIGN);
}

/// π·x = a over ℂ, and sin(a)·x = π, where a function holds the letter: the refusals the parameters gate had
/// (TypeScript's test "constants with parameters stay with their owners", which W3a task 4 answers over ℝ).
#[test]
fn over_c_and_in_a_function_of_a_letter_the_refusal_stays() {
    for (json, domain) in [
        (r#"["Equal",["Multiply","Pi","x"],"a"]"#, Domain::Complex),
        (r#"["Equal",["Multiply",["Sin","a"],"x"],"Pi"]"#, Domain::Real),
    ] {
        let mut d = decided_in(json, &["x"], domain);
        let text = describe(&mut d.s, &d.outcome);
        assert!(
            text.starts_with("incomplete-implementation: EQUATION-PARAMETERS1"),
            "{json}: {text}"
        );
    }
}

/// The check of an answer changed by `change`, which must not prove it.
fn not_proven(json: &str, change: impl FnOnce(&mut ExpressionStore, &mut SolutionSet)) {
    let mut d = decided(json, &["x"]);
    let EquationOutcome::Solved { set, proof } = &mut d.outcome else {
        panic!("not solved");
    };
    assert!(proof.beside_constants);
    change(&mut d.s, set);
    let found = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome);
    assert!(!matches!(found, Ok(Evidence::Proven)), "a changed answer was proven");
}

/// `e` with π replaced by 355/113, which is inside the checker's first box around π.
fn near_pi(s: &mut ExpressionStore, e: ExprId) -> ExprId {
    let (pi, near) = (s.pi().unwrap(), s.fraction(355, 113).unwrap());
    s.replace(e, &std::collections::BTreeMap::from([(pi, near)])).unwrap()
}

/// π replaced by a rational sample of its box, in a value and in a condition; a case left out; a sign turned.
#[test]
fn changed_answers_are_not_proven() {
    not_proven(r#"["Equal",["Multiply","Pi","x"],"a"]"#, |s, set| {
        let SolutionSet::Finite { points, .. } = set else {
            panic!("one value");
        };
        let PointValue::Expression(e) = points[0][0] else {
            panic!("an expression");
        };
        points[0][0] = PointValue::Expression(near_pi(s, e));
    });
    let square = r#"["Equal",["Add",["Power","x",2],["Multiply","Pi","x"],"a"],0]"#;
    let near = |s: &mut ExpressionStore, set: &mut SolutionSet| {
        let SolutionSet::CaseTree(cases) = set else {
            panic!("cases");
        };
        for c in cases.iter_mut().flat_map(|c| &mut c.conditions) {
            c.expr = near_pi(s, c.expr);
        }
    };
    not_proven(square, near);
    not_proven(square, |_, set| {
        let SolutionSet::CaseTree(cases) = set else {
            panic!("cases");
        };
        cases.pop();
    });
    not_proven(r#"["Equal",["Abs",["Add","x",["Negate","Pi"]]],"a"]"#, |s, set| {
        let SolutionSet::CaseTree(cases) = set else {
            panic!("cases");
        };
        let a = s.symbol("a").unwrap();
        for c in cases.iter_mut().flat_map(|c| &mut c.conditions) {
            if c.kind == ConditionKind::Positive {
                *c = Condition::unary(ConditionKind::Positive, if c.expr == a { s.neg(a).unwrap() } else { a });
            }
        }
    });
}

/// √2·x² + √3·x + a = 0 has one value, −√6/4, as an algebraic number with its closed form: another number beside the
/// same form is not proven.
#[test]
fn a_number_that_is_not_its_closed_form_is_not_proven() {
    let json = r#"["Equal",["Add",["Multiply",["Sqrt",2],["Power","x",2]],["Multiply",["Sqrt",3],"x"],"a"],0]"#;
    not_proven(json, |s, set| {
        let SolutionSet::CaseTree(cases) = set else {
            panic!("cases");
        };
        let mut moved = 0;
        for c in cases {
            if let SolutionSet::Finite { points, .. } = &mut c.set {
                for v in points.iter_mut().flatten() {
                    if let PointValue::Algebraic { root, .. } = v {
                        // √6/4 for −√6/4.
                        let three = s.fraction(3, 8).unwrap();
                        let half = s.fraction(1, 2).unwrap();
                        let other = s.pow(three, half).unwrap();
                        let Evaluation::Exact(ExactValue::Algebraic(r)) =
                            evaluate_exact(s, other, EvaluationDomain::Real).unwrap()
                        else {
                            panic!("an algebraic number");
                        };
                        **root = r;
                        moved += 1;
                    }
                }
            }
        }
        assert_eq!(moved, 1);
    });
}

/// cos x = πa: its edges a = ±1/π are not algebraic, so it is tested at these numbers themselves, and a wrong edge
/// fails.
#[test]
fn an_edge_that_is_not_algebraic_is_tested_at_itself() {
    let json = r#"["Equal",["Cos","x"],["Multiply","Pi","a"]]"#;
    let mut d = decided(json, &["x"]);
    let found = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome).unwrap();
    assert_eq!(found, Evidence::Tested);
    let EquationOutcome::Solved { set, .. } = &mut d.outcome else {
        panic!("not solved");
    };
    let SolutionSet::CaseTree(cases) = set else {
        panic!("cases");
    };
    for c in cases.iter_mut().flat_map(|c| &mut c.conditions) {
        c.expr = near_pi(&mut d.s, c.expr);
    }
    let e = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome).unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
}

/// V = (4/3)πr³ and x³ = πa: 4π is not zero, so the one real root is a cube root and not a numbered root.
#[test]
fn a_power_with_a_constant_in_front_is_a_root() {
    for json in [
        r#"["Equal",["Multiply",["Rational",4,3],"Pi",["Power","x",3]],"V"]"#,
        r#"["Equal",["Power","x",3],["Multiply","Pi","V"]]"#,
    ] {
        let (text, here) = proven(json, &["x"]);
        assert!(
            here && text.contains(r#"["Rational",1,3]"#) && !text.contains(" | "),
            "{text}"
        );
    }
}

/// x² + y² ≤ πa: a region, put back at π.
#[test]
fn a_region() {
    let (text, here) = proven(
        r#"["LessEqual",["Add",["Power","x",2],["Power","y",2]],["Multiply","Pi","a"]]"#,
        &["x", "y"],
    );
    assert!(here && text.contains("Pi") && text.split(" | ").count() == 3, "{text}");
}

/// Without an unknown to solve for there is nothing to decide beside the constants: the refusal of before, and no crash.
#[test]
fn a_problem_without_an_unknown_keeps_its_refusal() {
    for json in [
        r#"["Equal",["Power","x",2],4]"#,
        r#"["Equal",["Multiply","Pi","x"],"a"]"#,
        r#"["Equal",["Sin","x"],0]"#,
        r#"["And",["Equal",["Add","x","y"],"Pi"],["Equal",["Multiply","x","y"],2]]"#,
    ] {
        let d = decided(json, &[]);
        assert!(
            matches!(d.outcome, EquationOutcome::IncompleteImplementation(_)),
            "{json}: {:?}",
            d.outcome
        );
    }
}

/// ax⁴ + bx³ + cx² + dx + e = 0 with e as Euler's number is past the route's limit: today's refusal, not a stop.
#[test]
fn a_problem_past_the_limit_keeps_its_refusal() {
    let json = r#"["Equal",["Add",["Multiply","a",["Power","x",4]],["Multiply","b",["Power","x",3]],["Multiply","c",["Power","x",2]],["Multiply","d","x"],"ExponentialE"],0]"#;
    let mut s = ExpressionStore::new(Ctx::new(20_000_000_000, 1_000_000_000_000));
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    assert!(
        matches!(outcome, EquationOutcome::IncompleteImplementation(_)),
        "{outcome:?}"
    );
}

/// (z+a)/(z+b) + (z+c)/(z+d) = e, for z: with four letters its answer is not proven but tested, at values inside each
/// case (W3a decision 37: it was not checked, for want of values where the discriminant is negative). A solution
/// claimed there fails the check.
#[test]
#[ignore = "heavy unoptimised: runs optimised in the vectors lane (tools/run-rust-core.mjs)"]
fn four_letters_beside_e_are_tested_inside_each_case() {
    let json = r#"["Equal",["Add",["Divide",["Add","z","a"],["Add","z","b"]],["Divide",["Add","z","c"],["Add","z","d"]]],"ExponentialE"]"#;
    let mut d = decided(json, &["z"]);
    let found = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome).unwrap();
    assert_eq!(found, Evidence::Tested);
    let EquationOutcome::Solved { set, .. } = &mut d.outcome else {
        panic!("not solved");
    };
    let SolutionSet::CaseTree(cases) = set else {
        panic!("cases");
    };
    // The case below the discriminant gets the double root's value, which is no solution there.
    let double = cases
        .iter()
        .find(|c| {
            c.conditions.iter().filter(|k| k.kind == ConditionKind::Nonzero).count() == 2
                && matches!(&c.set, SolutionSet::Finite { points, .. } if points.len() == 1)
                && c.conditions.len() == 3
        })
        .expect("the double root's case")
        .set
        .clone();
    let empty = cases
        .iter_mut()
        .find(|c| {
            c.conditions.iter().any(|k| k.kind == ConditionKind::Positive)
                && matches!(&c.set, SolutionSet::Finite { points, .. } if points.is_empty())
        })
        .expect("the case below the discriminant");
    empty.set = double;
    let wrong = verify_equation_outcome(&mut d.s, &d.problem, &d.outcome).unwrap_err();
    assert_eq!(wrong.code, Code::VerificationFailed, "{wrong:?}");
}
