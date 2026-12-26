// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The proof of regions and of polynomials with letters (EQUATION-CHECK1 part 4). The changed answers of the whole
//! benchmark are in `tests/planted.rs`.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::answer_polys::AnswerPolys;
use crate::core::cad::prove_region::prove;
use crate::core::cad::recursive::{key, resultant, terms};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::Code;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{Case, Endpoint, EquationOutcome, PointValue, RootValue, SolutionSet};
use crate::core::test_support::{problem_in, read, store};

fn solved(json: &str, targets: &[&str]) -> (ExpressionStore, RelationProblem, EquationOutcome) {
    let mut s = store();
    let problem = problem_in(&mut s, json, Domain::Real, targets);
    let outcome = decide_equation(&mut s, &problem).unwrap();
    (s, problem, outcome)
}

fn evidence(json: &str, targets: &[&str]) -> Evidence {
    let (mut s, problem, outcome) = solved(json, targets);
    verify_equation_outcome(&mut s, &problem, &outcome).unwrap_or_else(|e| panic!("{json}: {e:?}"))
}

#[test]
fn regions_are_proven_everywhere() {
    for json in [
        r#"["Less",["Add",["Power","x",2],["Power","y",2]],4]"#,
        r#"["And",["Greater","y",["Power","x",2]],["Less","y",4]]"#,
        r#"["And",["Less",["Add","x","y"],1],["Greater","x",0],["Greater","y",0]]"#,
        r#"["And",["LessEqual",["Add",["Power","x",2],["Power","y",2]],2],["Equal","y","x"]]"#,
        r#"["And",["Greater",["Multiply","x","y"],1],["Less",["Add","x","y"],3]]"#,
        r#"["Greater",["Subtract","x",["Multiply",3,"y"]],2]"#,
        // Two pieces, and a line on which the product is 0 for every y.
        r#"["GreaterEqual",["Multiply","x","y"],0]"#,
    ] {
        assert_eq!(evidence(json, &["x", "y"]), Evidence::Proven, "{json}");
    }
}

#[test]
fn one_letter_of_any_degree_and_several_letters_are_proven() {
    for json in [
        r#"["Equal",["Add",["Power","x",3],["Multiply",-3,"x"],"a"],0]"#,
        r#"["Equal",["Add",["Power","x",5],["Multiply","a","x"],1],0]"#,
        r#"["Less",["Add",["Power","x",4],["Multiply","a",["Power","x",2]],1],0]"#,
        r#"["Equal",["Power","x",3],["Add","a","b"]]"#,
        r#"["Equal",["Multiply","a",["Power","x",3]],"b"]"#,
        r#"["Equal",["Add",["Power","x",3],["Multiply","a","x"],"b"],0]"#,
        // Roots inside roots: x = ±√((−a ± √(a² − 4b))/2).
        r#"["Equal",["Add",["Power","x",4],["Multiply","a",["Power","x",2]],"b"],0]"#,
        r#"["And",["Greater","x","a"],["Less","x","b"]]"#,
    ] {
        assert_eq!(evidence(json, &["x"]), Evidence::Proven, "{json}");
    }
}

/// The end of x² < y < 4 written as x² + kx is right at x = 0, where the first cell is tested, and nowhere else.
#[test]
fn an_end_that_is_right_only_at_the_tested_point_is_refused() {
    let json = r#"["And",["Greater","y",["Power","x",2]],["Less","y",4]]"#;
    let (mut s, problem, outcome) = solved(json, &["x", "y"]);
    let EquationOutcome::Solved { set, .. } = outcome else {
        panic!("{json} has solutions");
    };
    assert!(prove(&mut s, &problem, &set).unwrap());
    let mut wrong = set.clone();
    let SolutionSet::Cylindrical { cells, .. } = &mut wrong else {
        panic!("a region");
    };
    let end = read(&mut s, r#"["Add",["Power","x",2],["Divide","x",1000]]"#);
    let inner = cells[0].children.as_mut().expect("cells of y");
    inner[0].lo = Endpoint::Value(PointValue::Expression(end));
    let e = prove(&mut s, &problem, &wrong).unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed);
    let at = s.ctx.refutation().expect("exact values").to_string();
    assert!(at.starts_with("x = ") && at.contains(", y = "), "{at}");
}

/// The polynomials of a value with roots inside roots: Cardano's x = u + v for x³ + ax + b, with u³ = −b/2 + √Δ and
/// v³ = −b/2 − √Δ, is a root of the cubic itself.
#[test]
fn the_roots_of_an_end_are_eliminated() {
    let mut s = store();
    let names: Vec<String> = ["a", "b", "x"].iter().map(|s| s.to_string()).collect();
    let delta = r#"["Add",["Divide",["Power","b",2],4],["Divide",["Power","a",3],27]]"#;
    let part = |sign: i32| format!(r#"["Root",["Add",["Divide","b",-2],["Multiply",{sign},["Sqrt",{delta}]]],3]"#);
    let e = read(&mut s, &format!(r#"["Add",{},{}]"#, part(1), part(-1)));
    let mut polys = AnswerPolys::over(&names);
    let f = polys
        .end(&mut s, &PointValue::Expression(e), 2)
        .unwrap()
        .expect("a function");
    let end = f.last().expect("its polynomial");
    // The cubic divides it: their resultant in x is zero.
    let root = PointValue::Root(Box::new(RootValue {
        poly: read(&mut s, r#"["Add",["Power","x",3],["Multiply","a","x"],"b"]"#),
        variable: "x".into(),
        index: 1,
        lo: None,
        hi: None,
    }));
    let cubic = AnswerPolys::over(&names)
        .end(&mut s, &root, 2)
        .unwrap()
        .expect("a function")
        .remove(0);
    let r = resultant(&mut s.ctx, end, &cubic, 3).unwrap();
    assert!(terms(&r, 2).is_empty(), "{}", key(&r));
}

// ---- systems (EQUATION-CHECK1 part 5) ----

const XYZ: &[&str] = &["x", "y", "z"];
/// y² = x²(x − 1): the curve x ≥ 1 and the single point (0, 0).
const NODE: &str = r#"["Equal",["Power","y",2],["Multiply",["Power","x",2],["Add","x",-1]]]"#;
/// y² = (x − 5)²(x − 6): the curve x ≥ 6 and the single point (5, 0).
const NODE_AT_5: &str = r#"["Equal",["Power","y",2],["Multiply",["Power",["Add","x",-5],2],["Add","x",-6]]]"#;

/// The systems of the measurements whose right answer was called wrong: no real solution beside infinitely many
/// complex ones, and a piece that satisfies the equation only where its own condition holds.
#[test]
fn right_answers_of_systems_with_infinitely_many_complex_solutions_are_proven() {
    let square = |v: &str| format!(r#"["Power","{v}",2]"#);
    let (x2, y2, z2) = (square("x"), square("y"), square("z"));
    let none = [
        (format!(r#"["Equal",["Add",{x2},{y2}],-1]"#), &XYZ[..2]),
        (format!(r#"["Equal",["Add",{x2},{y2},1],0]"#), &XYZ[..2]),
        (
            r#"["Equal",["Add",["Power","x",4],["Power","y",4]],-1]"#.into(),
            &XYZ[..2],
        ),
        (r#"["Equal",["Power",["Add","x","y"],2],-1]"#.into(), &XYZ[..2]),
        (
            format!(r#"["Equal",["Add",{x2},["Multiply","x","y"],{y2}],-3]"#),
            &XYZ[..2],
        ),
        (
            format!(r#"["And",["Equal",["Add",{x2},{y2},{z2}],-1],["Equal","x","y"]]"#),
            XYZ,
        ),
        (
            format!(r#"["And",["Equal",["Add",{x2},{y2},{z2}],1],["Equal",["Add","x","y","z"],5]]"#),
            XYZ,
        ),
        (
            format!(r#"["And",["Equal",["Add",{x2},{y2},{z2}],0],["Equal",["Add","x","y","z"],1]]"#),
            XYZ,
        ),
    ];
    for (json, targets) in &none {
        let (mut s, problem, outcome) = solved(json, targets);
        assert!(
            matches!(outcome, EquationOutcome::Empty { .. }),
            "{json} has no real solution"
        );
        let e = verify_equation_outcome(&mut s, &problem, &outcome).unwrap_or_else(|e| panic!("{json}: {e:?}"));
        assert_eq!(e, Evidence::Proven, "{json}");
    }
    for json in [NODE, NODE_AT_5] {
        assert_eq!(evidence(json, &XYZ[..2]), Evidence::Proven, "{json}");
    }
}

/// "No solution" is refused with a point where there is one.
#[test]
fn no_solution_is_refused_where_there_is_one() {
    let sphere = r#"["Equal",["Add",["Power","x",2],["Power","y",2],["Power","z",2]],1]"#;
    let cut = format!(r#"["And",{sphere},["Equal","x","y"]]"#);
    for (json, targets, point) in [
        (NODE, &XYZ[..2], "x = 0, y = 0"),
        (
            r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#,
            &XYZ[..2],
            "x = -1, y = 0",
        ),
        // One real point beside infinitely many complex ones.
        (
            r#"["Equal",["Add",["Power","x",2],["Power","y",2]],0]"#,
            &XYZ[..2],
            "x = 0, y = 0",
        ),
        (cut.as_str(), XYZ, "x ≈ -0.707107, y ≈ -0.707107, z = 0"),
    ] {
        let (mut s, problem, outcome) = solved(json, targets);
        let EquationOutcome::Solved { proof, .. } = outcome else {
            panic!("{json} has solutions");
        };
        let mut proof = proof.clone();
        proof.split = None;
        let e = verify_equation_outcome(&mut s, &problem, &EquationOutcome::Empty { proof }).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed, "{json}: {}", e.reason);
        assert_eq!(s.ctx.refutation(), Some(point), "{json}");
    }
}

/// An answer that forgets the single point of the curve is refused, and the point is named.
#[test]
fn a_forgotten_point_is_refused_with_its_values() {
    for (json, point) in [(NODE, "x = 0, y = 0"), (NODE_AT_5, "x = 5, y = 0")] {
        let (mut s, problem, outcome) = solved(json, &XYZ[..2]);
        let EquationOutcome::Solved { set, proof } = outcome else {
            panic!("{json} has solutions");
        };
        assert!(prove(&mut s, &problem, &set).unwrap(), "{json}");
        let SolutionSet::Union(sets) = &set else {
            panic!("{json}: a curve and a point");
        };
        let mut named = 0;
        for i in 0..sets.len() {
            let mut rest = sets.clone();
            rest.remove(i);
            let set = SolutionSet::Union(rest);
            let wrong = EquationOutcome::Solved {
                set,
                proof: proof.clone(),
            };
            let e = verify_equation_outcome(&mut s, &problem, &wrong).unwrap_err();
            assert_eq!(e.code, Code::VerificationFailed, "{json}: {}", e.reason);
            named += usize::from(s.ctx.refutation() == Some(point));
        }
        assert_eq!(named, 1, "{json}: {point} is named once");
    }
}

/// x² + y² = 1 and xy + yz + zx = 11: two curves and the two single points with x = y. A point's coordinates are
/// compared with the boundaries over it. With its polynomials in the projection this proof took over 3 billion units
/// of work, and now takes 6 million. A point that is not there is refused with its values, wherever it is.
#[test]
fn a_single_point_beside_curves_needs_no_polynomials() {
    let json = r#"["And",["Equal",["Add",["Power","x",2],["Power","y",2]],1],["Equal",["Add",["Multiply","x","y"],["Multiply","y","z"],["Multiply","z","x"]],11]]"#;
    let (mut s, problem, outcome) = solved(json, XYZ);
    let EquationOutcome::Solved { set, .. } = &outcome else {
        panic!("{json} has solutions");
    };
    let before = s.ctx.usage().0;
    assert!(prove(&mut s, &problem, set).unwrap());
    assert!(s.ctx.usage().0 - before < 10_000_000);
    let SolutionSet::Union(sets) = set else {
        panic!("curves and points");
    };
    for (at, text) in [
        ([(0, 1), (1, 1), (10, 1)], "x = 0, y = 1, z = 10"),
        ([(1, 2), (1, 3), (0, 1)], "x = 1/2, y = 1/3, z = 0"),
    ] {
        let point = at
            .iter()
            .map(|&(n, d)| PointValue::Rational(rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap()))
            .collect();
        let mut more = sets.clone();
        more.push(SolutionSet::Finite {
            variables: XYZ.iter().map(|v| v.to_string()).collect(),
            points: vec![point],
        });
        let e = prove(&mut s, &problem, &SolutionSet::Union(more)).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed, "{text}: {}", e.reason);
        assert_eq!(s.ctx.refutation(), Some(text));
    }
}

/// x³ − ax² + bx − 1 = 0 has the triple root 1 at a = b = 3: a case that fixes every letter and has one solution is one
/// point, and is tested at its cell without its polynomials. With them the proof took over 3 billion units of work. The
/// value 2 there, the same case at other letters, and one more case at a point where another answer holds are refused.
#[test]
fn a_case_that_fixes_every_letter_needs_no_polynomials() {
    let json = r#"["Equal",["Add",["Power","x",3],["Multiply",-1,"a",["Power","x",2]],["Multiply","b","x"],-1],0]"#;
    let (mut s, problem, outcome) = solved(json, &["x"]);
    let EquationOutcome::Solved { set, .. } = &outcome else {
        panic!("{json} has solutions");
    };
    let SolutionSet::CaseTree(cases) = set else {
        panic!("cases on the letters");
    };
    let before = s.ctx.usage().0;
    assert!(prove(&mut s, &problem, set).unwrap());
    assert!(s.ctx.usage().0 - before < 150_000_000);
    let one = |c: &Case| matches!(&c.set, SolutionSet::Finite { points, .. } if matches!(points[..], [ref p] if matches!(p[0], PointValue::Rational(_))));
    let at = cases.iter().position(one).expect("the case a = b = 3");
    let value = |s: &mut ExpressionStore, n: i64| SolutionSet::Finite {
        variables: vec!["x".to_string()],
        points: vec![vec![PointValue::Rational(
            rational(&mut s.ctx, BigInt::from(n), BigInt::ONE).unwrap(),
        )]],
    };
    let fixed = |s: &mut ExpressionStore, a: i64, b: i64| -> Vec<Condition> {
        [("a", a), ("b", b)]
            .into_iter()
            .map(|(l, n)| {
                let (l, n) = (s.symbol(l).unwrap(), s.integer(n).unwrap());
                Condition::binary(ConditionKind::Equal, l, n)
            })
            .collect()
    };
    let mut wrong = Vec::new();
    let mut other_value = cases.clone();
    other_value[at].set = value(&mut s, 2);
    wrong.push(other_value);
    let mut other_letters = cases.clone();
    other_letters[at].conditions = fixed(&mut s, 4, 3);
    wrong.push(other_letters);
    // a = 0, b = 1 has one root, and it is not 1.
    let mut one_more = cases.clone();
    one_more.push(Case {
        conditions: fixed(&mut s, 0, 1),
        set: value(&mut s, 1),
    });
    wrong.push(one_more);
    for cases in wrong {
        let e = prove(&mut s, &problem, &SolutionSet::CaseTree(cases)).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed, "{}", e.reason);
    }
}
