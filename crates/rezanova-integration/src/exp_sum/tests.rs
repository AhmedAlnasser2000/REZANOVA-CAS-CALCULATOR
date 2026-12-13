// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// The element num/den of Q(x) from integer coefficients, low to high.
fn qx(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let int = |v: i64| Rational::integer(BigInt::from(v));
    let n = k.ring.make(c, num.iter().map(|&v| int(v)).collect()).unwrap();
    let d = k.ring.make(c, den.iter().map(|&v| int(v)).collect()).unwrap();
    k.make(c, &n, &d).unwrap()
}

fn term(power: i64, coefficient: QxElement, argument: QxElement) -> LaurentTerm {
    LaurentTerm {
        power: BigInt::from(power),
        coefficient,
        argument,
    }
}

#[test]
fn equal_arguments_merge_and_zero_arguments_join_the_rational_part() {
    let c = &mut ctx();
    let o = FormalDomain::new("x").unwrap();
    let k = &o.fractions;
    let (x, two_x, zero) = (qx(c, k, &[0, 1], &[1]), qx(c, k, &[0, 2], &[1]), k.zero());
    let laurent = Laurent {
        rational_part: qx(c, k, &[1], &[0, 1]),
        terms: alloc::vec![
            term(1, qx(c, k, &[1], &[1]), x.clone()),
            term(2, qx(c, k, &[5], &[1]), two_x),
            term(1, qx(c, k, &[2], &[1]), x.clone()),
            term(3, qx(c, k, &[7], &[1]), zero),
        ],
    };
    let sum = integrate_sum(c, &o, &laurent).unwrap();
    // Groups in order of first index: x (terms 0 and 2), 2x, and the zero argument.
    let indices: Vec<Vec<usize>> = sum.groups.iter().map(|g| g.indices.clone()).collect();
    assert_eq!(indices, [alloc::vec![0, 2], alloc::vec![1], alloc::vec![3]]);
    assert_eq!(sum.groups[0].coefficient, qx(c, k, &[3], &[1]));
    // 1/x + 7.
    assert_eq!(sum.rational_part, qx(c, k, &[1, 7], &[0, 1]));
    // e^x and e^{2x}: exponents 1 and 2 over x; y′ + y = 3 gives 3, y′ + 2y = 5 gives 5/2.
    let exponents: Vec<BigInt> = sum.components.iter().map(|c| c.exponent.clone()).collect();
    assert_eq!(exponents, [BigInt::from(1u64), BigInt::from(2u64)]);
    let solutions: Vec<Option<QxElement>> = sum.solved.iter().map(|r| r.particular.clone()).collect();
    assert_eq!(solutions, [Some(qx(c, k, &[3], &[1])), Some(qx(c, k, &[5], &[2]))]);
    assert!(sum.elementary());
    assert_eq!(sum.rational.unwrap().terms.len(), 1);
}

#[test]
fn a_constant_argument_is_refused_and_a_missing_solution_stops() {
    let c = &mut ctx();
    let o = FormalDomain::new("x").unwrap();
    let k = &o.fractions;
    let one = qx(c, k, &[1], &[1]);
    let constant = Laurent {
        rational_part: k.zero(),
        terms: alloc::vec![term(1, one.clone(), qx(c, k, &[3], &[1]))],
    };
    let e = integrate_sum(c, &o, &constant).unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed);
    // e^{x²} and e^{2x²}: the first equation (y′ + 2x·y = 1) has no rational solution, so the second is not tried.
    let square = qx(c, k, &[0, 0, 1], &[1]);
    let double = qx(c, k, &[0, 0, 2], &[1]);
    let gauss = Laurent {
        rational_part: k.zero(),
        terms: alloc::vec![term(1, one.clone(), square), term(2, one, double)],
    };
    let sum = integrate_sum(c, &o, &gauss).unwrap();
    assert_eq!(sum.solved.len(), 1);
    assert!(sum.solved[0].particular.is_none() && !sum.elementary());
}
