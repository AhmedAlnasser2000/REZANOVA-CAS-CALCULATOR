// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The proof of a list of cases (EQUATION-CHECK1 part 3): it covers every value of the letters, and each case is right.

use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError};
use crate::core::parameters::prover::{Held, can_hold};
use crate::core::parameters::specialize::instantiate;
use crate::core::parameters::verify::{cases_of, same_set, verify_parametric_outcome_with};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{Case, EquationOutcome, SolutionSet};
use crate::core::representation::transform::ProofLog;
use crate::core::test_support::{describe_set, problem_in, store};

struct Solved {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
    cases: Vec<Case>,
    proof: Box<ProofLog>,
}

fn solve(json: &str, domain: Domain) -> Solved {
    let mut s = store();
    let problem = problem_in(&mut s, json, domain, &["x"]);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    let proof = match &outcome {
        EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } => proof.clone(),
        other => panic!("{json}: {other:?}"),
    };
    let cases = cases_of(&outcome, &problem.targets).unwrap();
    Solved {
        s,
        problem,
        outcome,
        cases,
        proof,
    }
}

impl Solved {
    /// The checker's word on these cases, where solving again would give the same ones: only the proof and the exact
    /// points can refuse them. A refusal carries the exact values.
    fn check(&mut self, cases: Vec<Case>) -> Result<Evidence, String> {
        let outcome = EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof: self.proof.clone(),
        };
        let again = outcome.clone();
        let mut rederive = |_: &mut ExpressionStore, _: &RelationProblem| Ok(again.clone());
        match verify_parametric_outcome_with(&mut self.s, &self.problem, &outcome, &mut rederive) {
            Ok(e) => Ok(e),
            Err(EqError {
                code: Code::VerificationFailed,
                reason,
            }) => Err(format!("{reason}: {}", self.s.ctx.refutation().unwrap_or("no values"))),
            Err(e) => panic!("{e:?}"),
        }
    }

    fn never_holds(&mut self, i: usize) -> bool {
        let c = self.cases[i].conditions.clone();
        matches!(can_hold(&mut self.s, &c, self.problem.domain).unwrap(), Held::Never)
    }

    /// Whether the sets of cases i and j are the same at an example of case i, such as the two roots of a quadratic
    /// where its discriminant is zero.
    fn same_there(&mut self, i: usize, j: usize) -> bool {
        let (c, domain) = (self.cases[i].conditions.clone(), self.problem.domain);
        let Held::At(mut values) = can_hold(&mut self.s, &c, domain).unwrap() else {
            return true;
        };
        for p in &self.problem.parameters {
            values.entry(p.clone()).or_insert(self.s.integer(3).unwrap());
        }
        let mut at = |k: usize| instantiate(&mut self.s, &self.cases[k].set, &values, domain).unwrap();
        let (a, b) = (at(i), at(j));
        matches!((a, b), (Some(a), Some(b)) if same_set(&mut self.s, &a, &b).unwrap())
    }
}

/// Over ℝ and ℂ, then over ℝ only.
const EQUATIONS: &[&str] = &[
    r#"["Equal",["Multiply","a","x"],"b"]"#,
    r#"["Equal",["Multiply",["Subtract","a",5],"x"],"b"]"#,
    r#"["Equal",["Multiply",["Subtract",["Power","a",2],2],"x"],"b"]"#,
    r#"["Equal",["Multiply",["Subtract",["Multiply","a","c"],7],"x"],"b"]"#,
    r#"["Equal",["Add",["Multiply","a",["Power","x",2]],["Multiply","b","x"],"c"],0]"#,
    r#"["Equal",["Multiply","a",["Power","x",2]],["Add","b","c","d"]]"#,
    r#"["Equal",["Multiply",["Subtract","x","a"],["Subtract","x","b"]],0]"#,
    // A product, whose factors are proven one by one.
    r#"["Equal",["Multiply",["Subtract",["Power","x",2],"a"],["Subtract","x","b"],["Subtract",["Multiply","c","x"],1]],0]"#,
    r#"["Equal",["Divide",["Add","x","a"],["Add","x","b"]],"c"]"#,
    // The thin lens, where 0 solves the equation without its denominators.
    r#"["Equal",["Divide",1,"f"],["Add",["Divide",1,"x"],["Divide",1,"v"]]]"#,
    r#"["NotEqual",["Multiply","a","x"],"b"]"#,
    // Its case 4 + (a + b)²c² = 0 holds over ℂ at no rational values.
    r#"["Equal",["Add",["Divide",1,["Subtract","x","a"]],["Divide",1,["Add","x","b"]]],"c"]"#,
];
const REAL_ONLY: &[&str] = &[
    r#"["Less",["Add",["Multiply","a","x"],"b"],["Add",["Multiply","c","x"],"d"]]"#,
    r#"["LessEqual",["Add",["Multiply","a",["Power","x",2]],["Multiply","b","x"],"c"],0]"#,
    r#"["Greater",["Add",["Multiply","a",["Power","x",2]],["Multiply","b","x"],"c"],0]"#,
    r#"["Less",["Divide",["Add","x","a"],["Add","x","b"]],"c"]"#,
    r#"["LessEqual",["Divide",["Add","x","a"],["Add","x","b"]],"c"]"#,
    // A denominator that can be zero for every x, and ends that meet in the middle of a case.
    r#"["Less",["Divide",1,["Add",["Multiply","a","x"],"b"]],"c"]"#,
    r#"["GreaterEqual",["Divide",["Add","x","a"],["Add",["Multiply","a","x"],"b"]],1]"#,
    r#"["Equal",["Exp",["Multiply","a","x"]],"b"]"#,
    r#"["Equal",["Multiply","c",["Exp",["Add",["Multiply","a","x"],"b"]]],"d"]"#,
    // The diode.
    r#"["Equal","I",["Multiply","J",["Subtract",["Exp",["Divide",["Multiply","q","x"],["Multiply","k","T"]]],1]]]"#,
    r#"["Equal",["Multiply","P",["Exp",["Multiply","r","x"]]],"A"]"#,
    r#"["Equal",["Add",["Multiply","a",["Ln","x"]],"b"],0]"#,
    r#"["Equal",["Ln",["Add",["Multiply","a","x"],"b"]],"c"]"#,
    r#"["Equal",["Multiply","d",["Ln",["Divide",["Add",["Multiply","a","x"],"b"],"c"]]],"g"]"#,
];

fn problems() -> Vec<(&'static str, Domain)> {
    let both = EQUATIONS
        .iter()
        .flat_map(|e| [(*e, Domain::Real), (*e, Domain::Complex)]);
    both.chain(REAL_ONLY.iter().map(|e| (*e, Domain::Real))).collect()
}

#[test]
fn degree_two_and_one_exponential_are_proven_for_every_value() {
    for (json, domain) in problems() {
        let mut v = solve(json, domain);
        let e = verify_equation_outcome(&mut v.s, &v.problem, &v.outcome).unwrap();
        assert_eq!(e, Evidence::Proven, "{json} over {domain:?}");
    }
}

/// The first three are proven only by the checker's own unfolding.
#[test]
fn what_has_no_proof_is_tested() {
    for (json, expected) in [
        (
            r#"["Equal",["Sqrt",["Add",["Multiply","a","x"],"b"]],"c"]"#,
            Evidence::Proven,
        ),
        (r#"["Equal",["Abs",["Subtract","x","a"]],"b"]"#, Evidence::Proven),
        (r#"["Equal",["Sin","x"],"a"]"#, Evidence::Proven),
        (r#"["Greater",["Exp",["Multiply","a","x"]],"b"]"#, Evidence::Tested),
    ] {
        let mut v = solve(json, Domain::Real);
        let e = verify_equation_outcome(&mut v.s, &v.problem, &v.outcome).unwrap();
        assert_eq!(e, expected, "{json}");
    }
}

#[test]
fn a_case_left_out_is_found_with_exact_values() {
    for (json, domain) in problems() {
        let mut v = solve(json, domain);
        for i in 0..v.cases.len() {
            if v.cases.len() == 1 || v.never_holds(i) {
                continue;
            }
            let mut cases = v.cases.clone();
            cases.remove(i);
            let said = v.check(cases);
            let missing = matches!(&said, Err(e) if e.starts_with("no case covers") && e.contains(" = "));
            assert!(missing, "{json} over {domain:?} without case {i}: {said:?}");
        }
    }
}

#[test]
fn a_case_with_another_cases_set_is_refused_with_exact_values() {
    for (json, domain) in problems() {
        let mut v = solve(json, domain);
        for i in 0..v.cases.len() {
            // The next two cases, which are the nearest ones.
            for j in [(i + 1) % v.cases.len(), (i + 2) % v.cases.len()] {
                if v.same_there(i, j) {
                    continue;
                }
                let mut cases = v.cases.clone();
                cases[i].set = cases[j].set.clone();
                let said = v.check(cases);
                let wrong = matches!(&said, Err(e) if !e.contains("no values"));
                let set = describe_set(&mut v.s, &v.cases[j].set.clone());
                assert!(wrong, "{json} over {domain:?}, case {i} with {set}: {said:?}");
            }
        }
    }
}

/// The three bugs of the review, which no value of the old grid {0, ±1, 2, ½} meets: the case where the coefficient
/// of x is zero and b is not says "every x" in place of "no x", and solving again says the same. For the third the
/// proof of regions finds a = −1, c = −7, where x = 0 is claimed and does not solve it.
#[test]
fn a_wrong_case_between_the_grid_values_is_refused() {
    for (json, at) in [
        (EQUATIONS[1], "a = 5, b = "),
        (EQUATIONS[2], "a ≈ "),
        (EQUATIONS[3], "x = 0"),
    ] {
        let mut v = solve(json, Domain::Real);
        let none = v
            .cases
            .iter()
            .position(|c| matches!(&c.set, SolutionSet::Finite { points, .. } if points.is_empty()));
        let every = v
            .cases
            .iter()
            .position(|c| matches!(&c.set, SolutionSet::Intervals { .. }));
        let mut cases = v.cases.clone();
        cases[none.unwrap()].set = cases[every.unwrap()].set.clone();
        let said = v.check(cases).unwrap_err();
        assert!(said.contains(at), "{json}: {said}");
    }
}

/// Over ℂ, "every root of" a polynomial of any degree (Part 7): proven where it is right in every case, beside single
/// values, repeated factors and excluded values.
#[test]
fn root_sets_over_c_are_proven() {
    for json in [
        r#"["Equal",["Add",["Power","x",5],["Multiply","a","x"],1],0]"#,
        r#"["Equal",["Subtract",["Power","x",7],["Multiply","a",["Power","x",3]]],0]"#,
        r#"["Equal",["Power",["Subtract","x","a"],3],0]"#,
        r#"["Equal",["Power",["Add",["Power","x",3],["Multiply","a","x"],"b"],2],0]"#,
        r#"["Equal",["Add",["Multiply","a",["Power","x",3]],["Multiply","b","x"],"c"],0]"#,
    ] {
        let mut p = solve(json, Domain::Complex);
        let cases = p.cases.clone();
        assert_eq!(p.check(cases), Ok(Evidence::Proven), "{json}");
    }
}

/// A root set with a coefficient moved, without the single value beside it, or of a factor only, is not proven.
#[test]
fn wrong_root_sets_over_c_are_not() {
    let json = r#"["Equal",["Subtract",["Power","x",7],["Multiply","a",["Power","x",3]]],0]"#;
    let mut p = solve(json, Domain::Complex);
    let right = p.cases.clone();
    assert_eq!(p.check(right.clone()), Ok(Evidence::Proven));
    let SolutionSet::Union(sets) = right[0].set.clone() else {
        panic!("x = 0, and every root of x⁴ − a");
    };
    let root_set = |s: &mut ExpressionStore, json: &str| SolutionSet::RootSet {
        variables: vec!["x".to_string()],
        poly: crate::core::test_support::read(s, json),
    };
    let moved = root_set(
        &mut p.s,
        r#"["Subtract",["Power","x",4],["Multiply",["Rational",1001,1000],"a"]]"#,
    );
    let whole = root_set(
        &mut p.s,
        r#"["Subtract",["Power","x",7],["Multiply","a",["Power","x",3]]]"#,
    );
    let more = root_set(&mut p.s, r#"["Subtract",["Power","x",5],"a"]"#);
    let point = sets
        .iter()
        .find(|s| matches!(s, SolutionSet::Finite { .. }))
        .expect("x = 0")
        .clone();
    let family = sets
        .iter()
        .find(|s| matches!(s, SolutionSet::RootSet { .. }))
        .expect("the roots")
        .clone();
    for (set, right) in [
        (whole, true),
        (SolutionSet::Union(vec![point.clone(), moved]), false),
        (SolutionSet::Union(vec![point.clone(), more]), false),
        (family, false),
        (point, false),
    ] {
        let mut cases = p.cases.clone();
        cases[0].set = set;
        let found = p.check(cases);
        assert_eq!(found == Ok(Evidence::Proven), right, "{found:?}");
    }
}

/// Over ℂ, a root where a denominator is zero is no solution: (x⁵ − a)/x = 0 has every root of x⁵ − a only while 0 is
/// not one of them, so one root set for every a is wrong at a = 0.
#[test]
fn a_root_set_stays_away_from_an_excluded_value() {
    let json = r#"["Equal",["Divide",["Subtract",["Power","x",5],"a"],"x"],0]"#;
    let mut p = solve(json, Domain::Complex);
    let right = p.cases.clone();
    assert!(right.len() > 1, "a = 0 is a case of its own");
    assert_eq!(p.check(right), Ok(Evidence::Proven));
    let set = SolutionSet::RootSet {
        variables: vec!["x".to_string()],
        poly: crate::core::test_support::read(&mut p.s, r#"["Subtract",["Power","x",5],"a"]"#),
    };
    let one = vec![Case {
        conditions: Vec::new(),
        set,
    }];
    let found = p.check(one);
    assert_ne!(found, Ok(Evidence::Proven), "wrong at a = 0");
}
