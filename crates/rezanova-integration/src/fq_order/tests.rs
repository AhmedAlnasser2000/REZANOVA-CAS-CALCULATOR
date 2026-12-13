// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the finite-field class orders: the TypeScript tests' cases (orders 1, 2, 3 and 4 in genus one, a
//! prime Jacobian of order 17 in genus two over F_3 checked against an independent point count, order 29 in genus
//! two over F_7 and F_11, the balanced group of y² = x⁴ + 1 over F_5), forged proofs refused, and the hashed
//! search's multiple against an exhaustive scan of the multiples.
use super::*;
use crate::field::Ring;
use crate::fq_hyper::FqRing;
use crate::fq_hyper::tests::{ctx, nine, poly, prime};

fn e(n: i64) -> BigInt {
    BigInt::from(n)
}

fn small(r: &FqRing, cs: &[i64]) -> (FiniteCantorDomain, FqRing) {
    let c = &mut ctx();
    let h = poly(c, r, cs);
    (FiniteCantorDomain::construct(c, r.clone(), h).unwrap(), r.clone())
}

#[test]
fn orders_one_two_and_three_over_f5() {
    let c = &mut ctx();
    let r = prime(c, 5);
    let (d, r) = small(&r, &[1, 0, 0, 1]);
    let (x, one) = (poly(c, &r, &[0, 1]), poly(c, &r, &[1]));
    let point = d.pair(c, x, one).unwrap();
    let x1 = poly(c, &r, &[1, 1]);
    let branch = d.pair(c, x1, r.zero()).unwrap();
    let zero = d.pair(c, r.one(), r.zero()).unwrap();
    for (input, expected) in [(&zero, 1), (&branch, 2), (&point, 3)] {
        let proof = cantor_order(c, &d, input).unwrap();
        assert_eq!(proof.order, e(expected));
        assert_eq!(proof.exclusions.len(), if expected == 1 { 0 } else { 1 });
        assert_eq!(proof.multiple.result.u.degree(), 0);
        verify_cantor_order(c, &d, input, &proof).unwrap();
    }
    // A nonminimal annihilator, and altered evidence, are refused.
    let proof = cantor_order(c, &d, &point).unwrap();
    let six = d.multiply(c, &point, &e(6)).unwrap();
    let nonminimal = CantorOrder {
        order: e(6),
        functions: cantor::multiple_functions(c, &six).unwrap(),
        multiple: six,
        factors: factor_positive_integer(c, &e(6)).unwrap(),
        exclusions: alloc::vec![
            (e(2), d.multiply(c, &point, &e(3)).unwrap()),
            (e(3), d.multiply(c, &point, &e(2)).unwrap()),
        ],
        ..proof.clone()
    };
    assert!(verify_cantor_order(c, &d, &point, &nonminimal).is_err());
    let mut changed = Vec::new();
    changed.push(CantorOrder {
        exclusions: Vec::new(),
        ..proof.clone()
    });
    changed.push(CantorOrder {
        functions: Vec::new(),
        ..proof.clone()
    });
    changed.push(CantorOrder {
        factors: Vec::new(),
        ..proof.clone()
    });
    let mut low = proof.clone();
    low.bound.upper = e(2);
    changed.push(low);
    changed.push(CantorOrder {
        input: branch.clone(),
        ..proof.clone()
    });
    for forged in &changed {
        assert_eq!(
            verify_cantor_order(c, &d, &point, forged).unwrap_err().code,
            Code::VerificationFailed
        );
    }
}

/// y² = x⁵ + 2x⁴ + 1 over F_3: 5 points over F_3 and 15 over F_9 give #J = 17 (the TypeScript test's count).
#[test]
fn a_prime_jacobian_of_order_seventeen_over_f3() {
    let c = &mut ctx();
    let r = prime(c, 3);
    let (d, r) = small(&r, &[1, 0, 0, 0, 2, 1]);
    let x = r.x(c).unwrap();
    let point = d.pair(c, x, r.one()).unwrap();
    let proof = cantor_order(c, &d, &point).unwrap();
    assert_eq!(proof.order, e(17));
    verify_cantor_order(c, &d, &point, &proof).unwrap();
}

#[test]
fn an_order_four_point_over_f9() {
    let c = &mut ctx();
    let r = nine(c);
    let (d, r) = small(&r, &[2, 1, 0, 1]);
    let a = r.base.generator(c).unwrap();
    let (x, v) = (r.x(c).unwrap(), r.constant(c, a).unwrap());
    let point = d.pair(c, x, v).unwrap();
    assert_eq!(cantor_order(c, &d, &point).unwrap().order, e(4));
}

fn balanced(c: &mut Ctx, r: &FqRing, cs: &[i64], root: &FqE) -> FiniteBalancedDomain {
    let h = poly(c, r, cs);
    FiniteBalancedDomain::construct(c, r.clone(), h, root).unwrap()
}

#[test]
fn order_twenty_nine_in_characteristics_seven_and_eleven() {
    for p in [7u64, 11] {
        let c = &mut ctx();
        let r = prime(c, p);
        let one = r.base.one();
        let d = balanced(c, &r, &[0, -16, 33, -12, 6, 4, 1], &one);
        let input = d.divisor(c, r.one(), r.zero(), &e(2)).unwrap();
        let proof = balanced_order(c, &d, &input).unwrap();
        assert_eq!(proof.order, e(29));
        assert_eq!(proof.factors, alloc::vec![(e(29), e(1))]);
        assert_eq!(proof.exclusions.len(), 1);
        verify_balanced_order(c, &d, &input, &proof).unwrap();
        let mut changed = alloc::vec![
            BalancedOrder {
                order: e(58),
                ..proof.clone()
            },
            BalancedOrder {
                exclusions: Vec::new(),
                ..proof.clone()
            },
            BalancedOrder {
                factors: Vec::new(),
                ..proof.clone()
            },
            BalancedOrder {
                functions: Vec::new(),
                ..proof.clone()
            },
            BalancedOrder {
                exclusions: alloc::vec![(e(29), proof.multiple.clone())],
                ..proof.clone()
            },
        ];
        let mut low = proof.clone();
        low.bound.upper = e(1);
        changed.push(low);
        for forged in &changed {
            assert!(verify_balanced_order(c, &d, &input, forged).is_err());
        }
        let zero = d.divisor(c, r.one(), r.zero(), &e(1)).unwrap();
        assert!(verify_balanced_order(c, &d, &zero, &proof).is_err());
    }
}

/// y² = x⁴ + 1 over F_5 has 4 points (two at infinity): the zero class, the difference of the infinities, and a
/// finite point minus an infinity.
#[test]
fn the_balanced_group_of_x4_plus_1_over_f5() {
    let c = &mut ctx();
    let r = prime(c, 5);
    let one = r.base.one();
    let d = balanced(c, &r, &[1, 0, 0, 0, 1], &one);
    let zero = d.divisor(c, r.one(), r.zero(), &e(1)).unwrap();
    let infinity = d.divisor(c, r.one(), r.zero(), &e(0)).unwrap();
    let x = r.x(c).unwrap();
    let finite = d.divisor(c, x, r.one(), &e(0)).unwrap();
    assert_eq!(balanced_order(c, &d, &zero).unwrap().order, e(1));
    assert_eq!(balanced_order(c, &d, &infinity).unwrap().order, e(2));
    assert_eq!(balanced_order(c, &d, &finite).unwrap().order, e(2));
    let r9 = nine(c);
    let a = r9.base.generator(c).unwrap();
    let d9 = balanced(c, &r9, &[2, 0, 0, 0, 2], &a);
    let (x, v) = (r9.x(c).unwrap(), r9.constant(c, a).unwrap());
    let input = d9.divisor(c, x, v, &e(0)).unwrap();
    assert_eq!(balanced_order(c, &d9, &input).unwrap().order, e(2));
}

/// The search's multiple is the least positive k with k·P = 0 (its baby steps stop at the first repeat, and its
/// first giant match lands on the order itself), checked against an exhaustive scan over every point of small
/// curves.
#[test]
fn the_hashed_search_returns_the_order_itself() {
    let c = &mut ctx();
    for (p, cs) in [
        (5u64, &[1i64, 0, 0, 1][..]),
        (7, &[3, 0, 0, 1]),
        (11, &[1, 2, 0, 1]),
        (3, &[1, 0, 0, 0, 2, 1]),
    ] {
        let r = prime(c, p);
        let (d, r) = small(&r, cs);
        let bound = jacobian_bound(c, r.base.size(), d.genus() as u64).unwrap();
        for x in 0..p as i64 {
            for y in 0..p as i64 {
                let (u, v) = (poly(c, &r, &[-x, 1]), poly(c, &r, &[y]));
                let Ok(point) = d.pair(c, u, v) else {
                    continue;
                };
                let multiple = find_order_multiple(c, &CantorGroup { domain: &d }, &point, &bound).unwrap();
                let mut k = 1i64;
                while d.multiply(c, &point, &e(k)).unwrap().result.u.degree() != 0 {
                    k += 1;
                }
                assert_eq!(multiple, e(k), "p = {p}, ({x}, {y})");
            }
        }
    }
}
