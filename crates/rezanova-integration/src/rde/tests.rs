// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::{Limits, Stop};
use alloc::vec;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k() -> Qx {
    Qx::new(PolyRing::new(RationalField, "x").unwrap())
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
fn solutions_satisfy_their_equation_and_are_the_known_ones() {
    let (c, k) = (&mut ctx(), k());
    // (a, b, y): y′ + a·y = b.
    let cases = [
        // y′ + y = x: y = x − 1.
        ([1], vec![0, 1], vec![1], vec![-1, 1], vec![1]),
        // y′ + 2y = x²: y = x²/2 − x/2 + 1/4, as (2x² − 2x + 1)/4.
        ([2], vec![0, 0, 1], vec![1], vec![1, -2, 2], vec![4]),
    ];
    for (a, bn, bd, yn, yd) in cases {
        let a = qx(c, &k, &a, &[1]);
        let b = qx(c, &k, &bn, &bd);
        let rde = solve_rde(c, &k, &a, &b).unwrap();
        let y = rde.particular.clone().unwrap();
        assert_eq!(y, qx(c, &k, &yn, &yd));
        assert!(rde.homogeneous.is_empty());
        check_rde_solution(c, &k, &a, &b, &y).unwrap();
    }
    // y′ − y/x² = 1/x² (a = k·g′ with g = 1/x, k = 1): y = −1, through a double pole of a.
    let a = qx(c, &k, &[-1], &[0, 0, 1]);
    let b = qx(c, &k, &[1], &[0, 0, 1]);
    let rde = solve_rde(c, &k, &a, &b).unwrap();
    assert_eq!(rde.particular, Some(qx(c, &k, &[-1], &[1])));
    // y′ + 2x·y = 1 (the equation of ∫e^{x²}, the imaginary error function): no rational solution.
    let a = qx(c, &k, &[0, 2], &[1]);
    let b = qx(c, &k, &[1], &[1]);
    let rde = solve_rde(c, &k, &a, &b).unwrap();
    assert_eq!(rde.particular, None);
    // A wrong solution fails the check.
    let wrong = qx(c, &k, &[1], &[1]);
    assert!(check_rde_solution(c, &k, &a, &b, &wrong).is_err());
}

#[test]
fn simple_poles_resonate_and_budgets_stop() {
    let (c, k) = (&mut ctx(), k());
    // a = 1/x has a simple pole (never k·g′ for a rational g, so PORT2 refused it): y′ + y/x = 1 has y = x/2 + c/x,
    // the pole from the indicial root m = 1 (PORT3 G2a).
    let a = qx(c, &k, &[1], &[0, 1]);
    let b = qx(c, &k, &[1], &[1]);
    let rde = solve_rde(c, &k, &a, &b).unwrap();
    assert_eq!(rde.particular, Some(qx(c, &k, &[0, 1], &[2])));
    assert_eq!(rde.homogeneous, [qx(c, &k, &[1], &[0, 1])]);
    // Every budget stop is typed.
    let a = qx(&mut ctx(), &k, &[2], &[1]);
    let b = qx(&mut ctx(), &k, &[0, 0, 0, 0, 1], &[1]);
    for work in [1u64, 10, 100, 1000] {
        let mut small = Ctx::new(Limits {
            work,
            allocation: 1 << 40,
        });
        let e = solve_rde(&mut small, &k, &a, &b).unwrap_err();
        assert_eq!(e.code, Code::Resource(Stop::Work));
    }
}

/// y′ + (3/x)·y = 3/x: the solutions are 1 + c·x⁻³. The pole of order 3 comes from the resonance: the indicial
/// resultant res_x(x, 3 − m) = 3 − m has the positive integer root 3.
#[test]
fn resonance_finds_poles_at_simple_poles_of_a() {
    let (c, k) = (&mut ctx(), k());
    let a = qx(c, &k, &[3], &[0, 1]);
    let b = qx(c, &k, &[3], &[0, 1]);
    let rde = solve_rde(c, &k, &a, &b).unwrap();
    let r = &rde.resonance[0].as_ref().unwrap();
    assert_eq!(r.integers.roots, [BigInt::from(3)]);
    assert_eq!(
        rde.denominator,
        k.ring.make(c, vec![int(0), int(0), int(0), int(1)]).unwrap()
    );
    assert_eq!(rde.particular, Some(qx(c, &k, &[1], &[1])));
    assert_eq!(rde.homogeneous, [qx(c, &k, &[1], &[0, 0, 0, 1])]);
    check_rde_solution(c, &k, &a, &b, rde.particular.as_ref().unwrap()).unwrap();
    // y′ − (2/x)·y = 0 has y = c·x²: the indicial root −2 is not positive, so no pole is allowed.
    let a = qx(c, &k, &[-2], &[0, 1]);
    let zero = qx(c, &k, &[], &[1]);
    let rde = solve_rde(c, &k, &a, &zero).unwrap();
    assert!(rde.resonance[0].as_ref().unwrap().integers.roots.is_empty());
    assert_eq!(rde.homogeneous, [qx(c, &k, &[0, 0, 1], &[1])]);
}
