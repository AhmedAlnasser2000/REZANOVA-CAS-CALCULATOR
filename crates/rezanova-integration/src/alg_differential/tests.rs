// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_geometry::curve_geometry;
use crate::alg_order::tests::ctx;
use crate::field::IntegralDomain;

#[test]
fn differential_divisor_bound_and_pole_coverage_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ + 1, genus one: x·dx/y has its only pole, a double one, at the ramified place at infinity.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly)).unwrap();
    let y = s.owner.generator(c).unwrap();
    let f = s.owner.exact_divide(c, &x, &y).unwrap();
    let d = certify_differential(c, &s, &curve, &geometry, &f).unwrap();
    let divisor = d.divisor.as_ref().unwrap();
    assert_eq!(divisor.degree, 0);
    let mut shape: Vec<(i64, bool, u64)> = divisor
        .entries
        .iter()
        .map(|e| (e.coefficient, e.place.infinity, e.place.degree))
        .collect();
    shape.sort();
    assert_eq!(shape, [(-2, true, 1), (1, false, 1), (1, false, 1)]);
    let bound = primitive_bound_entries(&d, true).unwrap();
    assert_eq!(bound.len(), 1);
    assert_eq!(bound[0].coefficient, 1);
    assert!(bound[0].place.infinity);
    assert!(simple_poles(d.divisor.as_ref(), true));
    assert!(!simple_poles(d.divisor.as_ref(), false));
    // Zero has no divisor; a forged divisor is refused.
    let zero = certify_differential(c, &s, &curve, &geometry, &s.owner.zero()).unwrap();
    assert!(zero.divisor.is_none() && primitive_bound_entries(&zero, false).unwrap().is_empty());
    let mut forged = d.clone();
    forged.divisor.as_mut().unwrap().degree = 1;
    assert!(verify_differential(c, &s, &curve, &geometry, &f, &forged).is_err());
    // Pole coverage: δ = x³ + 1 (two places, degrees 1 and 2), then infinity; orders 0, 0 and −2.
    let coverage = pole_coverage(c, &s, &curve, &geometry.canonical, &f).unwrap();
    let orders: Vec<(bool, u64, Option<i64>)> = coverage
        .entries
        .iter()
        .map(|e| (e.place.infinity, e.place.degree, e.order))
        .collect();
    assert_eq!(orders.len(), 3);
    assert!(orders.contains(&(true, 1, Some(-2))));
    assert_eq!(orders.iter().filter(|o| !o.0 && o.2 == Some(0)).count(), 2);
    let mut forged = coverage.clone();
    forged.entries[0].order = forged.entries[0].order.map(|o| o + 1);
    assert_eq!(
        verify_pole_coverage(c, &s, &curve, &geometry.canonical, &f, &forged)
            .unwrap_err()
            .reason,
        "pole exact differential order"
    );
    // The integration conditions name the input and the returned values.
    let sources = integration_sources(c, &s, &f, core::slice::from_ref(&x)).unwrap();
    assert_eq!(sources.last().unwrap().path, "integration.returned.0");
}
