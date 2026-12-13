// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Multivariate ranges, contraction and the Krawczyk test: the TypeScript suite's cases (`contract.test.ts`), with
//! direct checks of the square-system solver and of certified points (TypeScript checks those through the router,
//! whose suites come with the routing cycle).

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, rational};
use crate::core::composition::derivative::derivative;
use crate::core::composition::range::{XRange, range_over_box, whole};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExpressionStore, Node};
use crate::core::test_support::{read, store};

use super::contract::{contract_system, mean_value_range};
use super::interval::{Iv, approximate_inverse, from_double, to_double};
use super::krawczyk::{KrawczykResult, bits_for, krawczyk, square_system};
use super::systems::{SystemRoots, solve_square_system};

fn q(s: &mut ExpressionStore, n: i64, d: i64) -> Rational {
    rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap()
}

fn iv(lo: Rational, hi: Rational) -> XRange {
    XRange {
        lo: Some(lo),
        hi: Some(hi),
        lo_open: false,
        hi_open: false,
    }
}

fn approx(r: &Option<Rational>) -> Option<f64> {
    r.as_ref().map(to_double)
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn ranges_over_a_box_read_each_variable_from_its_own_interval() {
    let mut s = store();
    let f = read(&mut s, r#"["Add","x",["Multiply",2,"y"]]"#);
    let (a, b, c, d) = (q(&mut s, 0, 1), q(&mut s, 1, 1), q(&mut s, 2, 1), q(&mut s, 3, 1));
    let bx = BTreeMap::from([("x".to_string(), iv(a, b)), ("y".to_string(), iv(c, d))]);
    let r = range_over_box(&mut s, f, &bx, 64).unwrap();
    assert_eq!((approx(&r.lo), approx(&r.hi)), (Some(4.0), Some(7.0)));
}

#[test]
fn hc4_bounds_x_by_exp_x_plus_sin_y_equal_1_leaving_y_unbounded() {
    let mut s = store();
    let f = read(&mut s, r#"["Subtract",["Add",["Exp","x"],["Sin","y"]],1]"#);
    let vars = names(&["x", "y"]);
    let bx = BTreeMap::from([("x".to_string(), whole()), ("y".to_string(), whole())]);
    let out = contract_system(&mut s, &[f], &bx, &vars, 64).unwrap().unwrap();
    assert!(out["x"].lo.is_none());
    assert!((approx(&out["x"].hi).unwrap() - std::f64::consts::LN_2).abs() < 1e-12);
    assert!(out["y"].lo.is_none() && out["y"].hi.is_none());
}

#[test]
fn hc4_bounds_both_unknowns_of_a_circle_and_proves_exp_x_plus_y2_equal_minus_1_empty() {
    let mut s = store();
    let circle = read(&mut s, r#"["Subtract",["Add",["Power","x",2],["Power","y",2]],4]"#);
    let vars = names(&["x", "y"]);
    let bx = BTreeMap::from([("x".to_string(), whole()), ("y".to_string(), whole())]);
    let out = contract_system(&mut s, &[circle], &bx, &vars, 64).unwrap().unwrap();
    for v in ["x", "y"] {
        let r = &out[v];
        let round = |x: f64| (x * 1e9).round() / 1e9;
        assert_eq!(
            (round(approx(&r.lo).unwrap()), round(approx(&r.hi).unwrap())),
            (-2.0, 2.0)
        );
    }
    let none = read(&mut s, r#"["Add",["Exp","x"],["Power","y",2],1]"#);
    assert!(contract_system(&mut s, &[none], &bx, &vars, 64).unwrap().is_none());
}

#[test]
fn the_mean_value_form_is_tighter_than_the_natural_range_on_a_small_box() {
    let mut s = store();
    let f = read(&mut s, r#"["Multiply","x",["Subtract",1,"x"]]"#);
    let (a, b) = (q(&mut s, 49, 100), q(&mut s, 51, 100));
    let bx = BTreeMap::from([("x".to_string(), iv(a, b))]);
    let natural = range_over_box(&mut s, f, &bx, 64).unwrap();
    let d = derivative(&mut s, f, "x").unwrap().unwrap();
    let mv = mean_value_range(&mut s, f, &[d], &names(&["x"]), &bx, 64).unwrap();
    let width = |r: &XRange| approx(&r.hi).unwrap() - approx(&r.lo).unwrap();
    assert!(width(&mv) < width(&natural));
    let quarter = q(&mut s, 1, 4);
    assert_ne!(
        r_compare(&mut s.ctx, mv.hi.as_ref().unwrap(), &quarter).unwrap(),
        std::cmp::Ordering::Less
    );
}

#[test]
fn doubles_convert_exactly_and_the_approximate_inverse_inverts() {
    let mut s = store();
    let three_quarters = q(&mut s, 3, 4);
    assert_eq!(from_double(&mut s.ctx, 0.75).unwrap(), three_quarters);
    let minus_three = q(&mut s, -3, 1);
    assert_eq!(from_double(&mut s.ctx, -3.0).unwrap(), minus_three);
    let inv = approximate_inverse(&[vec![2.0, 1.0], vec![1.0, 3.0]]).unwrap();
    assert!((inv[0][0] * 2.0 + inv[0][1] - 1.0).abs() < 1e-12);
    assert!(approximate_inverse(&[vec![1.0, 2.0], vec![2.0, 4.0]]).is_none());
}

#[test]
fn krawczyk_proves_one_solution_near_a_root_and_none_away_from_it() {
    let mut s = store();
    let circle = read(&mut s, r#"["Subtract",["Add",["Power","x",2],["Power","y",2]],4]"#);
    let line = read(&mut s, r#"["Subtract","x","y"]"#);
    let vars = names(&["x", "y"]);
    let sys = square_system(&mut s, &[circle, line], &vars).unwrap().unwrap();
    let near = |s: &mut ExpressionStore, lo: (i64, i64), hi: (i64, i64)| {
        let (a, b) = (q(s, lo.0, lo.1), q(s, hi.0, hi.1));
        vec![
            Iv {
                lo: a.clone(),
                hi: b.clone(),
            },
            Iv { lo: a, hi: b },
        ]
    };
    let around_root = near(&mut s, (14, 10), (143, 100));
    let bits = bits_for(&around_root);
    assert!(matches!(
        krawczyk(&mut s, &sys, &around_root, bits).unwrap(),
        KrawczykResult::Unique(_)
    ));
    let away = near(&mut s, (3, 1), (4, 1));
    let bits = bits_for(&away);
    assert!(matches!(
        krawczyk(&mut s, &sys, &away, bits).unwrap(),
        KrawczykResult::None
    ));
}

/// x² − 1 on [0, 2] around 1: the Krawczyk image is exactly [0, 2], touching the box, so it proves nothing (TypeScript:
/// `unknown`). A test that accepted a touching image would call it unique (W0C-1 PORT4's mutation check).
#[test]
fn krawczyk_does_not_prove_an_image_that_only_touches_its_box() {
    let mut s = store();
    let f = read(&mut s, r#"["Subtract",["Power","x",2],1]"#);
    let vars = names(&["x"]);
    let sys = square_system(&mut s, &[f], &vars).unwrap().unwrap();
    let (lo, hi) = (q(&mut s, 0, 1), q(&mut s, 2, 1));
    let touching = vec![Iv { lo, hi }];
    let bits = bits_for(&touching);
    assert!(matches!(
        krawczyk(&mut s, &sys, &touching, bits).unwrap(),
        KrawczykResult::Unknown(_)
    ));
}

#[test]
fn the_square_system_solver_certifies_sin_x_plus_y_equal_x_with_cos_x_minus_y_equal_y() {
    let mut s = store();
    // Bounded by contraction alone; one certified point near (0.93508, 0.99802) (TypeScript's suite, by the router).
    let f1 = read(&mut s, r#"["Subtract",["Sin",["Add","x","y"]],"x"]"#);
    let f2 = read(&mut s, r#"["Subtract",["Cos",["Subtract","x","y"]],"y"]"#);
    let vars = names(&["x", "y"]);
    let roots = solve_square_system(&mut s, &[f1, f2], &vars, &BTreeMap::new()).unwrap();
    let SystemRoots::Points(points) = roots else {
        panic!("refused: {roots:?}");
    };
    assert_eq!(points.len(), 1, "{points:?}");
    for (c, reference) in points[0]
        .iter()
        .zip([0.935_082_064_123_103_9_f64, 0.998_020_058_160_098_9])
    {
        assert!(matches!(s.node(*c), Node::IsolatedPoint { .. }));
        // Each coordinate refines through the Krawczyk test to any width.
        let Enclosed::Bounds(e) = enclose(&mut s, *c, 200).unwrap() else {
            panic!("no enclosure")
        };
        assert!(to_double(&e.hi) - to_double(&e.lo) < 1e-50);
        assert!((to_double(&e.lo) - reference).abs() < 1e-15);
    }
}

#[test]
fn the_square_system_solver_refuses_a_tangent_crossing_as_typescript_does() {
    let mut s = store();
    // x² + y² = 4 with y = eˣ − 1: TypeScript refuses it the same way.
    let circle = read(&mut s, r#"["Subtract",["Add",["Power","x",2],["Power","y",2]],4]"#);
    let curve = read(&mut s, r#"["Subtract","y",["Subtract",["Exp","x"],1]]"#);
    let roots = solve_square_system(&mut s, &[circle, curve], &names(&["x", "y"]), &BTreeMap::new()).unwrap();
    let SystemRoots::Refused(r) = roots else {
        panic!("{roots:?}");
    };
    assert!(r.detail.contains("tangent (singular) solution"));
}
