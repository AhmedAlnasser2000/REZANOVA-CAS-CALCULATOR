// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of solution sets.

use super::*;
use crate::core::execution::Ctx;

fn q(s: &mut ExpressionStore, n: i64, d: i64) -> PointValue {
    PointValue::Rational(rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap())
}

#[test]
fn finite_sets_are_deduplicated_and_sorted() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let x = vec!["x".to_string()];
    let two = s.integer(2).unwrap();
    let r2 = s.sqrt(two).unwrap();
    let points = vec![
        vec![q(&mut s, 3, 1)],
        vec![PointValue::Expression(r2)],
        vec![q(&mut s, -1, 2)],
        vec![q(&mut s, 3, 1)],
    ];
    let set = finite_set(&x, points).unwrap();
    let n = normalize_set(&mut s, &set, EvaluationDomain::Real).unwrap();
    let key = set_key(&mut s, &n).unwrap();
    assert!(key.starts_with("finite(x){q:-1/2|a:"), "{key}");
    assert!(key.ends_with("|q:3/1}"), "{key}");
    let three = q(&mut s, 3, 1);
    let member = finite_contains(&mut s, &n, &[three], EvaluationDomain::Real).unwrap();
    assert_eq!(member, Some(true));
}

#[test]
fn intervals_merge_and_points_join() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let x = vec!["x".to_string()];
    let iv = |lo: Endpoint, hi: Endpoint, lc: bool, hc: bool| Interval {
        lo,
        hi,
        lo_closed: lc,
        hi_closed: hc,
    };
    let zero = Endpoint::Value(q(&mut s, 0, 1));
    let one = Endpoint::Value(q(&mut s, 1, 1));
    let two = Endpoint::Value(q(&mut s, 2, 1));
    // (−∞, 0) ∪ {0} ∪ (0, 1] ∪ [1, 2) is (−∞, 2).
    let a = SolutionSet::Intervals {
        variables: x.clone(),
        intervals: vec![iv(Endpoint::Infinity(-1), zero.clone(), false, false)],
    };
    let b = SolutionSet::Finite {
        variables: x.clone(),
        points: vec![vec![zero.value().unwrap().clone()]],
    };
    let c = SolutionSet::Intervals {
        variables: x.clone(),
        intervals: vec![iv(one.clone(), two, true, false), iv(zero, one, false, true)],
    };
    let u = union_set(vec![a, b, c]).unwrap();
    let n = normalize_set(&mut s, &u, EvaluationDomain::Real).unwrap();
    assert_eq!(set_key(&mut s, &n).unwrap(), "intervals(x){(-inf,q:2/1)}");
}

#[test]
fn periodic_points_split_into_orbits() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let x = vec!["x".to_string()];
    let pi = s.pi().unwrap();
    // {0, π} + 2πℤ is {0} + πℤ.
    let two = s.integer(2).unwrap();
    let tau = s.mul(&[two, pi]).unwrap();
    let pt = |v: PointValue| Interval {
        lo: Endpoint::Value(v.clone()),
        hi: Endpoint::Value(v),
        lo_closed: true,
        hi_closed: true,
    };
    let set = PeriodicSet {
        variables: x,
        period: PointValue::Expression(tau),
        components: vec![pt(q(&mut s, 0, 1)), pt(PointValue::Expression(pi))],
        range: Interval {
            lo: Endpoint::Infinity(-1),
            hi: Endpoint::Infinity(1),
            lo_closed: false,
            hi_closed: false,
        },
    };
    let n = normalize_set(&mut s, &SolutionSet::PeriodicSet(Box::new(set)), EvaluationDomain::Real).unwrap();
    let SolutionSet::PeriodicSet(p) = &n else {
        panic!("{n:?}")
    };
    assert_eq!(p.components.len(), 1);
    let pv = value_expression(&mut s, &p.period).unwrap();
    assert_eq!(real_compare(&mut s, pv, pi).unwrap(), 0);
    let three_pi = {
        let three = s.integer(3).unwrap();
        s.mul(&[three, pi]).unwrap()
    };
    assert!(periodic_contains(&mut s, p, &PointValue::Expression(three_pi)).unwrap());
}
