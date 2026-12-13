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
fn relations_with_logarithmic_derivatives() {
    let (c, k) = (&mut ctx(), k());
    // v = 2x/(x² − 1) = 1/(x − 1) + 1/(x + 1): one relation v = (x−1)′/(x−1) + (x+1)′/(x+1).
    let v = qx(c, &k, &[0, 2], &[-1, 0, 1]);
    let rel = solve_log_relations(c, &k, core::slice::from_ref(&v)).unwrap();
    assert_eq!(rel.factors.len(), 2);
    assert_eq!(rel.basis.len(), 1);
    let b = &rel.basis[0];
    assert_eq!(b.coefficients, [int(1)]);
    assert_eq!(b.valuations, [int(1), int(1)]);
    assert_eq!(b.index, BigInt::ONE);
    check_log_relations(c, &k, core::slice::from_ref(&v), &rel).unwrap();
    // v = 1/(2x): the input's coefficient is the pivot, so the relation is 2·v = x′/x.
    let w = qx(c, &k, &[1], &[0, 2]);
    let rel = solve_log_relations(c, &k, core::slice::from_ref(&w)).unwrap();
    let b = &rel.basis[0];
    assert_eq!(
        (b.coefficients.clone(), b.valuations.clone()),
        (alloc::vec![int(2)], alloc::vec![int(1)])
    );
    check_log_relations(c, &k, core::slice::from_ref(&w), &rel).unwrap();
    // The index is the lcm of the valuations' denominators: 1/2 and 2/3 give 6 and powers 3, 4.
    let half = Rational::new(c, &BigInt::from(1), &BigInt::from(2)).unwrap();
    let twothirds = Rational::new(c, &BigInt::from(2), &BigInt::from(3)).unwrap();
    let r = radical_valuations(c, &[int(1)], &[half, twothirds]).unwrap();
    assert_eq!(
        (r.index, r.powers),
        (BigInt::from(6), alloc::vec![BigInt::from(3), BigInt::from(4)])
    );
    // x/(x² + 1) + 1: no relation (the polynomial part 1 is not a logarithmic derivative).
    let u = qx(c, &k, &[1, 1, 1], &[1, 0, 1]);
    assert!(
        solve_log_relations(c, &k, core::slice::from_ref(&u))
            .unwrap()
            .basis
            .is_empty()
    );
}

#[test]
fn completeness_checks_without_producers_and_refuses_tampering() {
    let (c, k) = (&mut ctx(), k());
    let cases = [
        alloc::vec![qx(c, &k, &[0, 2], &[-1, 0, 1])],
        alloc::vec![qx(c, &k, &[1], &[0, 2])],
        alloc::vec![qx(c, &k, &[1, 1, 1], &[1, 0, 1])],
        alloc::vec![qx(c, &k, &[1], &[0, 1]), qx(c, &k, &[3], &[0, 0, 1, 1])],
    ];
    let solved: Vec<LogRelations> = cases.iter().map(|vs| solve_log_relations(c, &k, vs).unwrap()).collect();
    c.forbid_producers();
    for (vs, e) in cases.iter().zip(&solved) {
        verify_log_relations(c, &k, vs, e).unwrap();
    }
    assert!(solve_log_relations(c, &k, &cases[0]).is_err());
    // A missing relation, a missing factor, a swapped clearing.
    let mut bad = solved[0].clone();
    bad.basis.clear();
    assert!(verify_log_relations(c, &k, &cases[0], &bad).is_err());
    let mut bad = solved[0].clone();
    bad.factors.pop();
    assert!(verify_log_relations(c, &k, &cases[0], &bad).is_err());
    let mut bad = solved[3].clone();
    bad.columns.swap(0, 1);
    assert!(verify_log_relations(c, &k, &cases[3], &bad).is_err());
    let mut bad = solved[2].clone();
    bad.factorizations[0].factorization.factors[0].1 += 1;
    assert!(verify_log_relations(c, &k, &cases[2], &bad).is_err());
}
