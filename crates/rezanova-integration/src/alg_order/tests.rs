// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_model::integral_model;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::nf_present::present;

pub(crate) fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(y) with y^n = Σ cᵢxⁱ (TypeScript's `quadratic` support for n = 2), presented.
pub(crate) fn radical(c: &mut Ctx, n: usize, p: &[i64]) -> AlgebraicTower<RationalFunctions> {
    let base = RationalFunctions::new(c).unwrap();
    let r = qx_ring().unwrap();
    let coefficients = p.iter().map(|&v| Rational::integer(BigInt::from(v))).collect();
    let poly = r.make(c, coefficients).unwrap();
    let value = qx_poly(c, &base, &poly).unwrap();
    let mut relation = alloc::vec![Alg::Base(base.zero()); n + 1];
    relation[0] = Alg::Base(base.neg(c, &value).unwrap());
    relation[n] = Alg::Base(base.one());
    let mut t = AlgebraicTower::new(base);
    let relation = t.ring(0, "y").unwrap().make(c, relation).unwrap();
    t.extend(c, "y", relation).unwrap();
    t
}

pub(crate) fn poly(c: &mut Ctx, p: &[i64]) -> Poly<Rational> {
    let r = qx_ring().unwrap();
    r.make(c, p.iter().map(|&v| Rational::integer(BigInt::from(v))).collect())
        .unwrap()
}

pub(crate) fn identity(f: &RationalFunctions, n: usize) -> Matrix<Element> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect()
}

#[test]
fn the_power_basis_of_sqrt_x_on_both_charts() {
    let c = &mut ctx();
    let owner = radical(c, 2, &[0, 1]);
    let p = present(c, &owner, 1).unwrap();
    let finite = integral_model(c, &p.field, false).unwrap();
    crate::alg_model::verify_integral_model(c, &p.field, false, &finite).unwrap();
    assert_eq!(finite.denominators.common, poly(c, &[1]));
    let order = construct_order(c, &finite, identity(finite.base(), 2)).unwrap();
    verify_order(c, &finite, &order).unwrap();
    assert_eq!(order.discriminant, poly(c, &[0, 4]));
    assert_eq!(order.traces, alloc::vec![poly(c, &[2]), poly(c, &[])]);
    let infinity = integral_model(c, &p.field, true).unwrap();
    crate::alg_model::verify_integral_model(c, &p.field, true, &infinity).unwrap();
    assert_eq!(infinity.denominators.common, poly(c, &[0, 1]));
    let m = infinity.modulus().unwrap();
    let u = poly(c, &[0, -1]);
    assert_eq!(m[0], qx_poly(c, infinity.base(), &u).unwrap());
    let order = construct_order(c, &infinity, identity(infinity.base(), 2)).unwrap();
    assert_eq!(order.discriminant, poly(c, &[0, 4]));
}
