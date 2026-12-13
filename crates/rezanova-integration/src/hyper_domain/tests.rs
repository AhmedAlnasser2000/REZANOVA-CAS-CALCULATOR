// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the registered domains over number fields: the TypeScript tests' Q(√2) cases and the admission
//! failures.
use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use alloc::vec::Vec;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn r(n: i64) -> Rational {
    Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(1)).unwrap()
}

/// Q(a), a² = 2.
fn root_two(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(c, [-2, 0, 1].iter().map(|n| Alg::Base(r(*n))).collect())
        .unwrap();
    t.extend(c, "a", relation).unwrap();
    t
}

fn poly(c: &mut Ctx, ring: &NumberRing<'_>, cs: &[i64]) -> Poly<Number> {
    let values: Vec<Number> = cs.iter().map(|n| ring.base.base(c, r(*n)).unwrap()).collect();
    ring.make(c, values).unwrap()
}

#[test]
fn a_cantor_point_over_root_two_cancels_with_its_negative() {
    let c = &mut ctx();
    let t = root_two(c);
    let ring = t.ring(1, "X").unwrap();
    let h = poly(c, &ring, &[2, 1, 0, 1]);
    let domain = CantorDomain::construct(c, ring.clone(), h).unwrap();
    assert_eq!(domain.genus(), 1);
    let alpha = ring.base.generator(c).unwrap();
    let (u, v) = (poly(c, &ring, &[0, 1]), ring.constant(c, alpha).unwrap());
    let a = domain.pair(c, u, v).unwrap();
    let negative = domain.multiply(c, &a, &BigInt::from(-1)).unwrap();
    let sum = domain.add(c, &a, &negative.result).unwrap();
    assert_eq!(sum.result.u.degree(), 0);
    domain.verify_addition(c, &a, &negative.result, &sum).unwrap();
    domain.verify_multiple(c, &a, &BigInt::from(-1), &negative).unwrap();
}

#[test]
fn a_balanced_point_over_root_two_has_order_two_and_the_root_names_infinity() {
    let c = &mut ctx();
    let t = root_two(c);
    let ring = t.ring(1, "X").unwrap();
    let h = poly(c, &ring, &[2, 0, 0, 0, 2]);
    let alpha = ring.base.generator(c).unwrap();
    let domain = BalancedDomain::construct(c, ring.clone(), h.clone(), &alpha).unwrap();
    let (u, v) = (poly(c, &ring, &[0, 1]), ring.constant(c, alpha.clone()).unwrap());
    let point = domain.divisor(c, u, v, &BigInt::from(0)).unwrap().result;
    let twice = domain.multiply(c, &point, &BigInt::from(2)).unwrap();
    assert_eq!(twice.result, domain.neutral(c).unwrap());
    domain.verify_multiple(c, &point, &BigInt::from(2), &twice).unwrap();
    let one = ring.base.one();
    let e = BalancedDomain::construct(c, ring.clone(), h, &one).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "supplied split infinity root")
    );
}

#[test]
fn models_of_the_wrong_shape_are_refused() {
    let c = &mut ctx();
    let t = AlgebraicTower::new(RationalField);
    let ring = t.ring(0, "X").unwrap();
    let repeated = poly(c, &ring, &[0, 0, 0, 1]);
    let e = CantorDomain::construct(c, ring.clone(), repeated).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "square-free Cantor polynomial")
    );
    let even = poly(c, &ring, &[1, 0, 0, 0, 1]);
    let e = CantorDomain::construct(c, ring.clone(), even).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "odd-degree Cantor model")
    );
    let quartic = poly(c, &ring, &[0, 0, 0, 0, 1]);
    let one = ring.base.one();
    let e = BalancedDomain::construct(c, ring.clone(), quartic, &one).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "square-free balanced model")
    );
    let odd = poly(c, &ring, &[1, 0, 0, 1]);
    let e = BalancedDomain::construct(c, ring, odd, &one).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "even-degree balanced model")
    );
}

#[test]
fn mazur_lists_eleven_orders_without_eleven() {
    assert_eq!(RATIONAL_ELLIPTIC_ORDERS.len(), 11);
    assert!(!RATIONAL_ELLIPTIC_ORDERS.contains(&11) && RATIONAL_ELLIPTIC_ORDERS.contains(&12));
}

#[test]
fn a_pell_unit_over_root_two_keeps_its_constant_norm() {
    let c = &mut ctx();
    let t = root_two(c);
    let ring = t.ring(1, "t").unwrap();
    let alpha = ring.base.generator(c).unwrap();
    let values = alloc::vec![alpha.clone(), ring.base.zero(), ring.base.one()];
    let h = ring.make(c, values).unwrap();
    let proof = solve_pell(c, &ring, &h, &BigInt::from(1)).unwrap();
    assert_eq!(proof.kind, crate::pell::Kind::Unit);
    assert_eq!(proof.least_degree, Some(BigInt::from(1)));
    assert_eq!(proof.norm, Some(ring.base.neg(c, &alpha).unwrap()));
    verify_pell(&mut ctx(), &ring, &h, &BigInt::from(1), &proof).unwrap();
    let empty = solve_pell(c, &ring, &h, &BigInt::from(0)).unwrap();
    assert!(empty.kind == crate::pell::Kind::BoundedEmpty && empty.steps.is_empty());
    let e = verify_pell(&mut ctx(), &ring, &h, &BigInt::from(0), &proof).unwrap_err();
    assert_eq!(e.reason, "Pell exact requested degree bound");
}

#[test]
fn pell_requests_of_the_wrong_shape_are_refused_like_typescript() {
    let c = &mut ctx();
    let t = root_two(c);
    let ring = t.ring(1, "x").unwrap();
    for cs in [&[1][..], &[1, 1], &[1, 0, 2]] {
        let h = poly(c, &ring, cs);
        let e = solve_pell(c, &ring, &h, &BigInt::from(3)).unwrap_err();
        assert_eq!(
            (e.code, e.reason.as_str()),
            (Code::InvalidInput, "monic even-degree bounded Pell input")
        );
    }
    let h = poly(c, &ring, &[1, 0, 1]);
    let e = solve_pell(c, &ring, &h, &BigInt::from(-1)).unwrap_err();
    assert_eq!(e.reason, "monic even-degree bounded Pell input");
    let square = poly(c, &ring, &[1, 2, 1]);
    let e = solve_pell(c, &ring, &square, &BigInt::from(3)).unwrap_err();
    assert_eq!(e.reason, "square-free Pell input required");
}
