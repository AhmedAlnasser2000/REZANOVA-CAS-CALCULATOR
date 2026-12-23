// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `parameters/parameters.test.ts`, `kernels.test.ts` and `assume.test.ts`, ported with their cases and
//! expected answers (W0C-1 PORT4). Not ported: the wire round trips (`representation/wire` is test-only in
//! TypeScript) and the cancellation stops (Rust cancels by terminating the worker; the context has no hook).

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::rational::rational;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx, Res, Stop};
use crate::core::parameters::assume::{assume_outcome, assumptions_satisfiable, verify_assumed_outcome};
use crate::core::parameters::verify::{Values, case_at};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::mathjson::read_relations;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Relation, RelationProblem, canonical_relation,
};
use crate::core::representation::solution_set::{Case, EquationOutcome, Interval, PointValue, SolutionSet, set_key};
use crate::core::test_support::{TEST_BUDGET, describe, describe_set, problem_in, store};

struct Setup {
    s: ExpressionStore,
    problem: RelationProblem,
    outcome: EquationOutcome,
}

fn setup_with(mut s: ExpressionStore, json: &str, domain: Domain, target: &str) -> Setup {
    let problem = problem_in(&mut s, json, domain, &[target]);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    Setup { s, problem, outcome }
}

fn setup(json: &str) -> Setup {
    setup_with(store(), json, Domain::Real, "x")
}

/// Decide, verify independently, and read the answer at parameter values (`run`).
fn run_for(json: &str, domain: Domain, target: &str) -> Setup {
    let mut r = setup_with(store(), json, domain, target);
    let _ = verify_equation_outcome(&mut r.s, &r.problem, &r.outcome).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    r
}

fn run(json: &str) -> Setup {
    run_for(json, Domain::Real, "x")
}

fn solved(o: &EquationOutcome) -> (&SolutionSet, &crate::core::representation::transform::ProofLog) {
    match o {
        EquationOutcome::Solved { set, proof } => (set, proof),
        other => panic!("not solved: {other:?}"),
    }
}

impl Setup {
    /// The answer at parameter values: (name, numerator, denominator).
    fn at(&mut self, values: &[(&str, i64, i64)]) -> String {
        let mut map = Values::new();
        for (k, n, d) in values {
            let q = rational(&mut self.s.ctx, BigInt::from(*n), BigInt::from(*d)).unwrap();
            let v = self.s.number(q).unwrap();
            map.insert((*k).to_string(), v);
        }
        let set = solved(&self.outcome).0.clone();
        match case_at(&mut self.s, &self.problem, &set, &map).unwrap() {
            Some(v) => describe_set(&mut self.s, &v),
            None => "undefined".into(),
        }
    }

    fn cases(&self) -> Vec<Case> {
        match &self.outcome {
            EquationOutcome::Solved {
                set: SolutionSet::CaseTree(cases),
                ..
            } => cases.clone(),
            _ => Vec::new(),
        }
    }

    fn with_cases(&self, cases: Vec<Case>) -> EquationOutcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof: Box::new(solved(&self.outcome).1.clone()),
        }
    }

    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_equation_outcome(&mut self.s, &self.problem, o)
    }
}

/// A verification failure whose reason contains one of `any`.
#[track_caller]
fn rejects(r: Res<Evidence>, any: &[&str]) {
    let e = r.expect_err("the verifier accepted a tampered answer");
    assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
    assert!(any.iter().any(|a| e.reason.contains(a)), "{}", e.reason);
}

fn kinds(c: &Case) -> String {
    let mut k: Vec<&str> = c.conditions.iter().map(|k| k.kind.name()).collect();
    k.sort();
    k.join("&")
}

const QUADRATIC: &str = r#"["Equal",["Add",["Multiply","a",["Power","x",2]],["Multiply",2,"x"],1],0]"#;
const QUINTIC: &str = r#"["Equal",["Add",["Power","x",5],["Multiply","a","x"],1],0]"#;
const GENERAL: &str = r#"["Equal",["Add",["Multiply","a",["Power","x",2]],["Multiply","b","x"],"c"],0]"#;
const SQUARE_LESS: &str = r#"["Less",["Power","x",2],"a"]"#;

// ---- parameters.test.ts: one parameter over ℝ ----

#[test]
fn a_quadratic_in_a_splits_at_zero_and_one() {
    let mut r = run(QUADRATIC);
    let mut k: Vec<String> = r.cases().iter().map(kinds).collect();
    k.sort();
    assert_eq!(k, ["equal", "nonnegative&not-equal", "positive"]);
    assert_eq!(r.at(&[("a", 0, 1)]), "{-1/2}");
    assert_eq!(r.at(&[("a", 1, 1)]), "{-1}");
    assert_eq!(r.at(&[("a", 1, 2)]), "{≈-3.414214, ≈-0.585786}");
    assert_eq!(r.at(&[("a", -1, 1)]), "{≈-0.414214, ≈2.414214}");
    assert_eq!(r.at(&[("a", 2, 1)]), "{}");
}

#[test]
fn a_x_greater_than_1_orients_by_the_sign_of_a() {
    let mut r = run(r#"["Greater",["Multiply","a","x"],1]"#);
    assert_eq!(r.cases().len(), 3);
    assert_eq!(r.at(&[("a", 2, 1)]), "(1/2, +inf)");
    assert_eq!(r.at(&[("a", -2, 1)]), "(-inf, -1/2)");
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
}

#[test]
fn x_squared_below_a_joins_the_point_a_0_to_its_cell() {
    let mut r = run(SQUARE_LESS);
    assert_eq!(r.cases().len(), 2);
    let mut k: Vec<&str> = r
        .cases()
        .iter()
        .map(|c| c.conditions[0].kind.name())
        .collect::<Vec<_>>();
    k.sort();
    assert_eq!(k, ["nonnegative", "positive"]);
    assert_eq!(r.at(&[("a", 4, 1)]), "(-2, 2)");
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
}

#[test]
fn a_quintic_cuts_at_the_real_zero_of_its_discriminant() {
    let mut r = run(QUINTIC);
    let cases = r.cases();
    assert_eq!(cases.len(), 3);
    let point = cases
        .iter()
        .find(|c| c.conditions[0].kind == ConditionKind::Equal)
        .expect("the point case");
    assert_eq!(describe_set(&mut r.s, &point.set), "{≈-1.250943, ≈0.757858}");
    let mut names = Vec::new();
    for c in &cases {
        let t = describe_set(&mut r.s, &c.set);
        if t.contains("root") {
            let roots: Vec<&str> = t.match_indices("root").map(|(i, _)| &t[i..i + 5]).collect();
            names.push(roots.join(","));
        }
    }
    assert!(names.iter().any(|n| n == "root1"), "{names:?}");
    assert!(names.iter().any(|n| n == "root1,root2,root3"), "{names:?}");
    // Reference: mpmath polyroots([1, 0, 0, 0, -5, 1]).
    assert_eq!(r.at(&[("a", -5, 1)]), "{≈-1.541652, ≈0.200064, ≈1.440500}");
    assert_eq!(r.at(&[("a", 0, 1)]), "{-1}");
}

#[test]
fn a_conjunction_of_a_bound_and_a_sign() {
    let mut r = run(r#"["And",["Less",["Subtract",["Power","x",2],"a"],0],["Greater","x",0]]"#);
    assert_eq!(r.at(&[("a", 4, 1)]), "(0, 2)");
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
    assert_eq!(r.at(&[("a", -1, 1)]), "{}");
}

#[test]
fn rational_relations_with_denominators_in_the_parameter_and_the_target() {
    let mut r = run(r#"["Equal",["Divide","x","a"],1]"#);
    assert_eq!(r.at(&[("a", 3, 1)]), "{3}");
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
    let mut s = run(r#"["Less",["Divide",1,["Subtract","x","a"]],1]"#);
    assert_eq!(s.at(&[("a", 0, 1)]), "(-inf, 0) ∪ (1, +inf)");
}

#[test]
fn solves_for_any_target() {
    let mut r = run_for(QUADRATIC, Domain::Real, "a");
    assert_eq!(r.problem.parameters, ["x"]);
    assert_eq!(r.at(&[("x", 0, 1)]), "{}");
    assert_eq!(r.at(&[("x", 1, 1)]), "{-3}");
    assert_eq!(r.at(&[("x", -1, 1)]), "{1}");
}

// ---- parameters.test.ts: several parameters ----

#[test]
fn the_general_quadratic_splits_a_b_c_and_the_discriminant() {
    let mut r = run(GENERAL);
    assert_eq!(r.cases().len(), 6);
    assert_eq!(r.at(&[("a", 0, 1), ("b", 0, 1), ("c", 0, 1)]), "(-inf, +inf)");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 0, 1), ("c", 1, 1)]), "{}");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 2, 1), ("c", 1, 1)]), "{-1/2}");
    assert_eq!(r.at(&[("a", 1, 1), ("b", 2, 1), ("c", 1, 1)]), "{-1}");
    assert_eq!(r.at(&[("a", 1, 1), ("b", 0, 1), ("c", -1, 1)]), "{-1, 1}");
    assert_eq!(r.at(&[("a", 1, 1), ("b", 0, 1), ("c", 1, 1)]), "{}");
}

#[test]
fn an_inequality_also_splits_the_sign_of_a() {
    let mut r = run(r#"["Less",["Add",["Multiply","a",["Power","x",2]],"b"],0]"#);
    assert_eq!(r.at(&[("a", 1, 1), ("b", -4, 1)]), "(-2, 2)");
    assert_eq!(r.at(&[("a", -1, 1), ("b", 4, 1)]), "(-inf, -2) ∪ (2, +inf)");
    assert_eq!(r.at(&[("a", -1, 1), ("b", -1, 1)]), "(-inf, +inf)");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 1, 1)]), "{}");
}

#[test]
fn root_order_and_cubics_go_through_the_decomposition() {
    for json in [
        r#"["And",["Less",["Power","x",2],"a"],["Greater","x","b"]]"#,
        r#"["Equal",["Add",["Power","x",3],["Multiply","a","x"],"b"],0]"#,
    ] {
        let mut r = setup(json);
        assert!(matches!(solved(&r.outcome).0, SolutionSet::CaseTree(_)), "{json}");
        let o = r.outcome.clone();
        let _ = r.verify(&o).unwrap();
    }
}

// ---- parameters.test.ts: over ℂ ----

#[test]
fn over_c_a_x_squared_plus_1() {
    let mut r = run_for(
        r#"["Equal",["Add",["Multiply","a",["Power","x",2]],1],0]"#,
        Domain::Complex,
        "x",
    );
    assert_eq!(r.cases().len(), 2);
    assert_eq!(r.at(&[("a", 1, 1)]), "{≈0.000000+1.000000i, ≈0.000000-1.000000i}");
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
}

#[test]
fn over_c_a_depressed_cubic_is_its_root_set() {
    let mut r = run_for(
        r#"["Equal",["Add",["Power","x",3],["Multiply","a","x"],"b"],0]"#,
        Domain::Complex,
        "x",
    );
    assert!(matches!(solved(&r.outcome).0, SolutionSet::RootSet { .. }));
    assert_eq!(r.at(&[("a", -3, 1), ("b", 2, 1)]), "{-2, 1}");
    let mut s = run_for(r#"["Equal",["Add",["Power","x",2],"a"],0]"#, Domain::Complex, "x");
    assert!(matches!(solved(&s.outcome).0, SolutionSet::Finite { .. }));
    assert_eq!(s.at(&[("a", 0, 1)]), "{0}");
}

#[test]
fn over_c_a_lone_root_set_is_the_set_itself() {
    // (x⁴ + x + 1)/(x − m) = 0: the one-member union TypeScript built is gone in both engines (W0C-1 PORT4).
    let r = run_for(
        r#"["Equal",["Divide",["Add",["Power","x",4],"x",1],["Add","x",["Multiply",-1,"m"]]],0]"#,
        Domain::Complex,
        "x",
    );
    let sets: Vec<SolutionSet> = if r.cases().is_empty() {
        vec![solved(&r.outcome).0.clone()]
    } else {
        r.cases().into_iter().map(|c| c.set).collect()
    };
    assert!(sets.iter().any(|s| matches!(s, SolutionSet::RootSet { .. })));
    assert!(!sets.iter().any(|s| matches!(s, SolutionSet::Union(u) if u.len() < 2)));
}

#[test]
fn constants_with_parameters_stay_with_their_owners() {
    let mut r = setup(r#"["Equal",["Multiply","Pi","x"],"a"]"#);
    assert!(describe(&mut r.s, &r.outcome).starts_with("incomplete-implementation: EQUATION-PARAMETERS1"));
}

// ---- parameters.test.ts: the verifier rejects tampering ----

#[test]
fn the_verifier_rejects_tampered_case_trees() {
    let mut q = setup(QUADRATIC);
    let tree = q.cases();
    // Moved breakpoint: the empty case from a > 2 instead of a > 1.
    let mut moved = Vec::new();
    for c in &tree {
        if c.conditions[0].kind == ConditionKind::Positive {
            let a = q.s.symbol("a").unwrap();
            let two = q.s.integer(2).unwrap();
            let e = q.s.sub(a, two).unwrap();
            moved.push(Case {
                conditions: vec![Condition::unary(ConditionKind::Positive, e)],
                set: c.set.clone(),
            });
        } else {
            moved.push(c.clone());
        }
    }
    let o = q.with_cases(moved);
    rejects(q.verify(&o), &["no case covers", "is not the solution"]);
    // Missing a = 0 case.
    let missing: Vec<Case> = tree
        .iter()
        .filter(|c| c.conditions[0].kind != ConditionKind::Equal)
        .cloned()
        .collect();
    let o = q.with_cases(missing);
    rejects(q.verify(&o), &["no case covers these values"]);

    let mut p = setup(QUINTIC);
    let wrong_index: Vec<Case> = p
        .cases()
        .into_iter()
        .map(|mut c| {
            if let SolutionSet::Finite { points, .. } = &mut c.set
                && points.len() == 1
                && let PointValue::Root(r) = &mut points[0][0]
            {
                r.index = 2;
            }
            c
        })
        .collect();
    let o = p.with_cases(wrong_index);
    rejects(
        p.verify(&o),
        &[
            "is not the solution of the rows",
            "a cell end is not defined over its cell",
        ],
    );

    // Wrong sign choice: the interval's ends swapped.
    let mut w = setup(SQUARE_LESS);
    let swapped: Vec<Case> = w
        .cases()
        .into_iter()
        .map(|mut c| {
            if let SolutionSet::Intervals { intervals, .. } = &mut c.set
                && !intervals.is_empty()
            {
                let i = intervals[0].clone();
                intervals.clear();
                intervals.push(Interval {
                    lo: i.hi.clone(),
                    hi: i.lo.clone(),
                    lo_closed: i.lo_closed,
                    hi_closed: i.hi_closed,
                });
            }
            c
        })
        .collect();
    let o = w.with_cases(swapped);
    rejects(
        w.verify(&o),
        &["is not the solution of the rows", "the answer misses a point"],
    );

    let mut g = setup(GENERAL);
    let rest: Vec<Case> = g.cases().into_iter().skip(1).collect();
    let o = g.with_cases(rest);
    rejects(g.verify(&o), &["no case covers these values"]);
}

#[test]
fn a_quintic_stops_on_its_work_limit_never_partially() {
    let r = setup_with(
        ExpressionStore::new(Ctx::new(20_000, TEST_BUDGET)),
        QUINTIC,
        Domain::Real,
        "x",
    );
    assert!(matches!(r.outcome, EquationOutcome::Resource(Stop::Work)));
}

// ---- kernels.test.ts ----

const LN2: &str = r#"["Ln",2]"#;
const EXP_AX_B: &str = r#"["Equal",["Exp",["Multiply","a","x"]],"b"]"#;
const SIN_AX_HALF: &str = r#"["Equal",["Sin",["Multiply","a","x"]],["Rational",1,2]]"#;

#[test]
fn e_to_the_a_x_equals_b() {
    let mut r = run(EXP_AX_B);
    assert_eq!(r.cases().len(), 4);
    assert_eq!(r.at(&[("a", 1, 1), ("b", 2, 1)]), format!("{{{LN2}}}"));
    assert_eq!(r.at(&[("a", 0, 1), ("b", 1, 1)]), "(-inf, +inf)");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 2, 1)]), "{}");
    assert_eq!(r.at(&[("a", 1, 1), ("b", -1, 1)]), "{}");
}

#[test]
fn ln_sqrt_and_abs_equal_a() {
    let mut l = run(r#"["Equal",["Ln","x"],"a"]"#);
    assert!(l.cases().is_empty());
    assert_eq!(l.at(&[("a", 0, 1)]), "{1}");
    let mut s = run(r#"["Equal",["Sqrt","x"],"a"]"#);
    assert_eq!(s.cases().len(), 2);
    assert_eq!(
        [s.at(&[("a", 3, 1)]), s.at(&[("a", 0, 1)]), s.at(&[("a", -1, 1)])],
        ["{9}", "{0}", "{}"]
    );
    let mut b = run(r#"["Equal",["Abs","x"],"a"]"#);
    assert_eq!(b.cases().len(), 3);
    assert_eq!(
        [b.at(&[("a", 2, 1)]), b.at(&[("a", 0, 1)]), b.at(&[("a", -1, 1)])],
        ["{-2, 2}", "{0}", "{}"]
    );
}

#[test]
fn sin_x_equals_a() {
    let mut r = run(r#"["Equal",["Sin","x"],"a"]"#);
    assert_eq!(r.cases().len(), 4);
    assert_eq!(
        r.at(&[("a", 1, 2)]),
        r#"{["Multiply",["Rational",1,6],"Pi"], ["Multiply",["Rational",5,6],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#
    );
    assert_eq!(
        r.at(&[("a", 1, 1)]),
        r#"{["Multiply",["Rational",1,2],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#
    );
    assert_eq!(r.at(&[("a", 2, 1)]), "{}");
}

#[test]
fn sin_a_x_equals_one_half() {
    let mut r = run(SIN_AX_HALF);
    assert_eq!(r.cases().len(), 3);
    assert_eq!(
        r.at(&[("a", 2, 1)]),
        r#"{["Multiply",["Rational",1,12],"Pi"], ["Multiply",["Rational",5,12],"Pi"]} + "Pi"ℤ"#
    );
    // sin(−2x) = 1/2 ⇔ sin 2x = −1/2: x = −π/12, −5π/12 (mod π).
    assert_eq!(
        r.at(&[("a", -2, 1)]),
        r#"{["Multiply",["Rational",-5,12],"Pi"], ["Multiply",["Rational",-1,12],"Pi"]} + "Pi"ℤ"#
    );
    assert_eq!(r.at(&[("a", 0, 1)]), "{}");
}

#[test]
fn cos_x_not_equal_a() {
    let mut r = run(r#"["NotEqual",["Cos","x"],"a"]"#);
    assert_eq!(r.at(&[("a", 2, 1)]), "(-inf, +inf)");
    assert_eq!(
        r.at(&[("a", 1, 1)]),
        r#"(0, ["Multiply",2,"Pi"]) + ["Multiply",2,"Pi"]ℤ"#
    );
}

#[test]
fn e_to_the_a_x_above_b() {
    let mut r = run(r#"["Greater",["Exp",["Multiply","a","x"]],"b"]"#);
    assert_eq!(r.at(&[("a", 1, 1), ("b", 2, 1)]), format!("({LN2}, +inf)"));
    assert_eq!(
        r.at(&[("a", -1, 1), ("b", 2, 1)]),
        format!(r#"(-inf, ["Multiply",-1,{LN2}])"#)
    );
    assert_eq!(r.at(&[("a", 1, 1), ("b", -1, 1)]), "(-inf, +inf)");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 1, 2)]), "(-inf, +inf)");
    assert_eq!(r.at(&[("a", 0, 1), ("b", 1, 1)]), "{}");
}

#[test]
fn ln_below_a_and_an_absolute_bound() {
    assert_eq!(run(r#"["Less",["Ln","x"],"a"]"#).at(&[("a", 0, 1)]), "(0, 1)");
    let mut r = run(r#"["LessEqual",["Abs",["Subtract","x","a"]],"b"]"#);
    assert_eq!(
        [
            r.at(&[("a", 1, 1), ("b", 2, 1)]),
            r.at(&[("a", 1, 1), ("b", 0, 1)]),
            r.at(&[("a", 1, 1), ("b", -1, 1)])
        ],
        ["[-1, 3]", "{1}", "{}"]
    );
}

#[test]
fn kernel_refusals_name_the_follow_up_ledger() {
    for (json, domain) in [
        (
            r#"["Equal",["Add",["Exp","x"],["Multiply","a",["Sin","x"]]],0]"#,
            Domain::Real,
        ),
        (r#"["Equal",["Add",["Exp","x"],["Multiply","a","x"]],0]"#, Domain::Real),
        (r#"["Greater",["Sin","x"],"a"]"#, Domain::Real),
        (r#"["Equal",["Tan","x"],"a"]"#, Domain::Real),
        (r#"["Equal",["Exp",["Power","x",2]],"a"]"#, Domain::Real),
        (EXP_AX_B, Domain::Complex),
    ] {
        let mut r = setup_with(store(), json, domain, "x");
        let text = describe(&mut r.s, &r.outcome);
        assert!(
            text.starts_with("incomplete-implementation: EQUATION-PARAMETERS1: ") && text.contains("follow-up ledger"),
            "{json}: {text}"
        );
    }
}

#[test]
fn the_verifier_rejects_a_wrong_range_case_and_a_negative_period() {
    let mut e = setup(EXP_AX_B);
    let b = e.s.symbol("b").unwrap();
    let widened: Vec<Case> = e
        .cases()
        .into_iter()
        .map(|mut c| {
            for k in &mut c.conditions {
                if k.kind == ConditionKind::Positive && k.expr == b {
                    *k = Condition::unary(ConditionKind::Nonnegative, k.expr);
                }
            }
            c
        })
        .collect();
    let o = e.with_cases(widened);
    rejects(
        e.verify(&o),
        &["two cases", "is not the solution", "undefined", "no case"],
    );
    let mut p = setup(SIN_AX_HALF);
    let mut flipped = Vec::new();
    for mut c in p.cases() {
        if let SolutionSet::PeriodicSet(ps) = &mut c.set
            && let PointValue::Expression(id) = ps.period
        {
            ps.period = PointValue::Expression(p.s.neg(id).unwrap());
        }
        flipped.push(c);
    }
    let o = p.with_cases(flipped);
    rejects(p.verify(&o), &["is not the solution"]);
}

#[test]
fn a_kernel_stops_on_its_work_limit() {
    let r = setup_with(
        ExpressionStore::new(Ctx::new(2_000, TEST_BUDGET)),
        SIN_AX_HALF,
        Domain::Real,
        "x",
    );
    assert!(matches!(r.outcome, EquationOutcome::Resource(Stop::Work)));
}

// ---- assume.test.ts ----

struct Assumed {
    s: ExpressionStore,
    problem: RelationProblem,
    assumptions: Vec<Relation>,
    full: EquationOutcome,
    outcome: EquationOutcome,
    complete: bool,
}

fn assumed(json: &str, given: &[&str]) -> Assumed {
    let mut s = store();
    let problem = problem_in(&mut s, json, Domain::Real, &["x"]);
    let mut assumptions = Vec::new();
    for a in given {
        let j = parse(a).unwrap();
        for r in read_relations(&mut s, &j).unwrap().unwrap() {
            assumptions.push(canonical_relation(&s, &r));
        }
    }
    let full = decide_equation(&mut s, &problem).unwrap();
    let a = assume_outcome(&mut s, &problem, &assumptions, &full).unwrap();
    Assumed {
        s,
        problem,
        assumptions,
        full,
        outcome: a.outcome,
        complete: a.complete,
    }
}

impl Assumed {
    fn verify(&mut self, o: &EquationOutcome) -> Res<Evidence> {
        verify_assumed_outcome(&mut self.s, &self.problem, &self.assumptions, &self.full, o)
    }
}

fn case_count(o: &EquationOutcome) -> usize {
    match o {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(c),
            ..
        } => c.len(),
        EquationOutcome::Solved { .. } => 1,
        _ => 0,
    }
}

const SQ: &str = r#"["Equal",["Power","x",2],"a"]"#;

#[test]
fn assumptions_drop_ruled_out_cases_and_implied_conditions() {
    let mut s = assumed(SQ, &[r#"["Greater","a",0]"#]);
    assert_eq!(case_count(&s.full), 2);
    assert!(matches!(
        s.outcome,
        EquationOutcome::Solved {
            set: SolutionSet::Finite { .. },
            ..
        }
    ));
    assert!(s.complete);
    let o = s.outcome.clone();
    let _ = s.verify(&o).unwrap();
}

#[test]
fn assumptions_keep_the_cases_they_allow() {
    let mut s = assumed(SQ, &[r#"["Greater","a",-1]"#]);
    assert_eq!(case_count(&s.outcome), 2);
    let o = s.outcome.clone();
    let _ = s.verify(&o).unwrap();
}

#[test]
fn assumptions_leaving_only_empty_cases_give_no_solution() {
    let mut s = assumed(SQ, &[r#"["Less","a",0]"#]);
    assert!(matches!(s.outcome, EquationOutcome::Empty { .. }));
    let o = s.outcome.clone();
    let _ = s.verify(&o).unwrap();
}

#[test]
fn assumptions_decide_monomials_over_several_parameters_by_signs() {
    let mut s = assumed(
        r#"["Equal",["Power","x",2],["Multiply","a","b"]]"#,
        &[r#"["Greater","a",0]"#, r#"["Greater","b",0]"#],
    );
    assert!(matches!(
        s.outcome,
        EquationOutcome::Solved {
            set: SolutionSet::Finite { .. },
            ..
        }
    ));
    assert!(s.complete);
    let o = s.outcome.clone();
    let _ = s.verify(&o).unwrap();
}

#[test]
fn assumptions_keep_what_they_cannot_decide_and_say_so() {
    let s = assumed(SQ, &[r#"["Greater","a","Pi"]"#]);
    assert!(!s.complete);
    assert_eq!(case_count(&s.outcome), case_count(&s.full));
}

#[test]
fn assumptions_leave_answers_without_cases_unchanged() {
    let mut s = assumed(r#"["Equal",["Add","x","a"],0]"#, &[r#"["Greater","a",0]"#]);
    let (o, f) = (s.outcome.clone(), s.full.clone());
    assert_eq!(describe(&mut s.s, &o), describe(&mut s.s, &f));
}

#[test]
fn assumptions_detect_contradictions() {
    let mut s = assumed(SQ, &[r#"["Greater","a",1]"#, r#"["Less","a",0]"#]);
    let all = s.assumptions.clone();
    assert!(!assumptions_satisfiable(&mut s.s, &s.problem, &all).unwrap());
    assert!(assumptions_satisfiable(&mut s.s, &s.problem, &all[..1]).unwrap());
}

#[test]
fn assumptions_reject_a_tampered_pruning() {
    let mut s = assumed(SQ, &[r#"["Greater","a",-1]"#]);
    let (cases, proof) = match &s.outcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof,
        } => (cases.clone(), proof.clone()),
        other => panic!("expected cases: {other:?}"),
    };
    let dropped = EquationOutcome::Solved {
        set: SolutionSet::CaseTree(cases[..1].to_vec()),
        proof: proof.clone(),
    };
    rejects(s.verify(&dropped), &["which the assumptions allow"]);
    let swapped = EquationOutcome::Solved {
        set: SolutionSet::CaseTree(
            cases
                .iter()
                .enumerate()
                .map(|(i, c)| Case {
                    conditions: c.conditions.clone(),
                    set: cases[1 - i].set.clone(),
                })
                .collect(),
        ),
        proof,
    };
    rejects(
        s.verify(&swapped),
        &["the answer under the assumptions differs from the full answer"],
    );
    let set = solved(&s.outcome).0.clone();
    assert!(!set_key(&mut s.s, &set).unwrap().is_empty());
}
