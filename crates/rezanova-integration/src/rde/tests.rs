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
fn the_resonance_branch_is_refused_and_budgets_stop() {
    let (c, k) = (&mut ctx(), k());
    // a = 1/x has a simple pole: never k·g′ for a rational g.
    let a = qx(c, &k, &[1], &[0, 1]);
    let b = qx(c, &k, &[1], &[1]);
    let e = solve_rde(c, &k, &a, &b).unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed);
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
