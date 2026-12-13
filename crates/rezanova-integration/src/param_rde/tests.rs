// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k() -> Qx {
    Qx::new(crate::poly::PolyRing::new(RationalField, "x").unwrap())
}

fn int(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// The element num/den of Q(x) from integer coefficients, low to high.
fn qx(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let n = k.ring.make(c, num.iter().map(|&v| int(v)).collect()).unwrap();
    let d = k.ring.make(c, den.iter().map(|&v| int(v)).collect()).unwrap();
    k.make(c, &n, &d).unwrap()
}

#[test]
fn parametric_families() {
    let (c, k) = (&mut ctx(), k());
    // y′ + y = 0 + c·x: y = c·(x − 1), a one-dimensional family through the particular solution y = 0, c = 0.
    let a = qx(c, &k, &[1], &[1]);
    let zero = qx(c, &k, &[], &[1]);
    let f = qx(c, &k, &[0, 1], &[1]);
    let p = solve_parametric_rde(c, &k, &a, &zero, core::slice::from_ref(&f)).unwrap();
    let (particular, directions) = p.family.as_ref().unwrap();
    assert_eq!(
        (particular.value.clone(), particular.coefficients.clone()),
        (zero.clone(), alloc::vec![int(0)])
    );
    assert_eq!(directions.len(), 1);
    check_parametric_rde(c, &k, &a, &zero, core::slice::from_ref(&f), &p).unwrap();
    // y′ + (3/x)·y = 3/x + c·(1/x): resonance at x = 0 gives y = 1 + c/3 + k·x⁻³.
    let a = qx(c, &k, &[3], &[0, 1]);
    let b = qx(c, &k, &[3], &[0, 1]);
    let g = qx(c, &k, &[1], &[0, 1]);
    let p = solve_parametric_rde(c, &k, &a, &b, core::slice::from_ref(&g)).unwrap();
    assert_eq!(p.denominator.degree(), 3);
    assert_eq!(p.family.as_ref().unwrap().1.len(), 2);
    check_parametric_rde(c, &k, &a, &b, core::slice::from_ref(&g), &p).unwrap();
    // y′ = 1/x has no rational solution and no forcing to absorb it.
    let none = solve_parametric_rde(c, &k, &zero, &g, &[]).unwrap();
    assert!(none.family.is_none());
}

#[test]
fn families_and_their_absence_check_without_producers() {
    let (c, k) = (&mut ctx(), k());
    let zero = k.zero();
    // (a, b, forcing): a family, a resonance at x = 0 (a = −2/x: y = x² solves the homogeneous equation), a double
    // pole, and no solution (y′ = 1/x).
    let cases = alloc::vec![
        (
            qx(c, &k, &[1], &[1]),
            zero.clone(),
            alloc::vec![qx(c, &k, &[0, 1], &[1])]
        ),
        (
            qx(c, &k, &[-2], &[0, 1]),
            zero.clone(),
            alloc::vec![qx(c, &k, &[1], &[1])]
        ),
        (qx(c, &k, &[1], &[0, 0, 1]), qx(c, &k, &[1], &[0, 1]), alloc::vec![]),
        (zero.clone(), qx(c, &k, &[1], &[0, 1]), alloc::vec![]),
        (
            qx(c, &k, &[3], &[0, 1]),
            qx(c, &k, &[1, 1], &[1, 0, 1]),
            alloc::vec![qx(c, &k, &[1], &[1, 1])]
        ),
    ];
    let solved: Vec<ParametricRde> = cases
        .iter()
        .map(|(a, b, f)| solve_parametric_rde(c, &k, a, b, f).unwrap())
        .collect();
    assert!(solved[3].family.is_none());
    assert!(solved[1].bound_evidence.resonance.iter().any(Option::is_some));
    c.forbid_producers();
    for ((a, b, f), e) in cases.iter().zip(&solved) {
        verify_parametric_rde(c, &k, a, b, f, e).unwrap();
    }
    let (a, b, f) = &cases[3];
    // A claimed absence over a family, a wrong bound, a dropped split, a dropped resonance.
    let mut bad = solved[3].clone();
    bad.family = solved[0].family.clone();
    assert!(verify_parametric_rde(c, &k, a, b, f, &bad).is_err());
    let mut bad = solved[3].clone();
    bad.bound = &bad.bound - &BigInt::ONE;
    assert!(verify_parametric_rde(c, &k, a, b, f, &bad).is_err());
    let (a, b, f) = &cases[1];
    let mut bad = solved[1].clone();
    for r in bad.bound_evidence.resonance.iter_mut() {
        *r = None;
    }
    assert!(verify_parametric_rde(c, &k, a, b, f, &bad).is_err());
    let mut bad = solved[1].clone();
    bad.bound_evidence.splits[0].pop();
    assert!(verify_parametric_rde(c, &k, a, b, f, &bad).is_err());
    assert!(solve_parametric_rde(c, &k, a, b, f).is_err());
}
