// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The proof of regions and of polynomials with letters (EQUATION-CHECK1 part 4). The changed answers of the whole
//! benchmark are in `tests/planted.rs`.

use crate::core::cad::answer_polys::AnswerPolys;
use crate::core::cad::prove_region::prove;
use crate::core::cad::recursive::{key, resultant, terms};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::Code;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, PointValue, RootValue, SolutionSet};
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
