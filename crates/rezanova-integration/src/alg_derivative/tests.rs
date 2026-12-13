// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::IntegralDomain;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

#[test]
fn the_derivative_of_sqrt_x_and_of_its_polynomials() {
    let c = &mut ctx();
    let base = RationalFunctions::new(c).unwrap();
    let x = base.tower().generator(c, 1).unwrap();
    let minus_x = base.neg(c, &x).unwrap();
    let mut t = AlgebraicTower::new(base.clone());
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(
            c,
            alloc::vec![Alg::Base(minus_x), Alg::Base(base.zero()), Alg::Base(base.one())],
        )
        .unwrap();
    t.extend(c, "a", relation).unwrap();
    let k = t.top();
    let a = k.generator(c).unwrap();
    // (√x)′ = 1/(2√x) = √x/(2x).
    let d = differentiate(c, &t, 1, &a).unwrap();
    let x2 = base.add(c, &x, &x).unwrap();
    let two_x = k.embed(c, Alg::Base(x2)).unwrap();
    let expected = k.exact_divide(c, &a, &two_x).unwrap();
    assert_eq!(d.value, expected);
    assert_eq!(d.kind, DerivativeKind::Algebraic);
    // (x·√x)′ = (3/2)√x.
    let ex = k.embed(c, Alg::Base(x.clone())).unwrap();
    let xa = k.mul(c, &ex, &a).unwrap();
    let d = differentiate(c, &t, 1, &xa).unwrap();
    let half = Rational::new(c, &rezanova_bigint::BigInt::from(3), &rezanova_bigint::BigInt::from(2)).unwrap();
    let three_halves = k.rational(c, &half).unwrap();
    let expected = k.mul(c, &three_halves, &a).unwrap();
    assert_eq!(d.value, expected);
    // An embedded constant.
    let e = k.embed(c, Alg::Base(x)).unwrap();
    let d = differentiate(c, &t, 1, &e).unwrap();
    assert_eq!((d.kind, d.value), (DerivativeKind::Embedded, k.one()));
    let mut wrong = differentiate(c, &t, 1, &a).unwrap();
    wrong.value = k.one();
    assert!(verify_derivative(c, &t, 1, &a, &wrong).is_err());
}
