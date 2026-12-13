// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use crate::alg_place::decompose_places;
use alloc::rc::Rc;
use alloc::vec;

#[test]
fn riemann_roch_and_principality_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1, genus one.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let x_poly = s.scalar.ring.x(c).unwrap();
    let u = s.chart.ring.x(c).unwrap();
    let infinity = decompose_places(c, &s, orders, &u, true).unwrap().places[0].clone();
    let over_x = decompose_places(c, &s, orders, &x_poly, false).unwrap();
    let (p, q) = (over_x.places[0].clone(), over_x.places[1].clone());
    let divisor = |c: &mut Ctx, terms: &[(&Rc<crate::alg_place::Place>, i64)]| {
        let entries: Vec<DivisorEntry> = terms
            .iter()
            .map(|(p, k)| DivisorEntry {
                place: (*p).clone(),
                coefficient: *k,
            })
            .collect();
        alg_divisor::construct_divisor(c, &s, &entries).unwrap()
    };
    // ℓ(m·∞) = 1, 1, 2, 3 for m = 0, 1, 2, 3 (Riemann: ℓ = m for m ≥ 1 in genus one).
    for (m, expected) in [(0, 1), (1, 1), (2, 2), (3, 3)] {
        let d = divisor(c, &[(&infinity, m)]);
        let space = riemann_roch(c, &s, &curve, &d).unwrap();
        assert_eq!(space.dimension, expected, "m = {m}");
        verify_riemann_roch(c, &s, &curve, &d, &space).unwrap();
        check_weight_identity(&s, &curve, &space).unwrap();
    }
    assert_eq!(discriminant_genus(&s, &curve).unwrap(), 1);
    // x lies in L(2∞), with coordinates; 1/x does not.
    let d2 = divisor(c, &[(&infinity, 2)]);
    let space = riemann_roch(c, &s, &curve, &d2).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly.clone())).unwrap();
    let three = s.owner.add(c, &s.owner.one(), &s.owner.one()).unwrap();
    let three = s.owner.add(c, &three, &s.owner.one()).unwrap();
    let x3 = s.owner.add(c, &x, &three).unwrap();
    let coordinates = riemann_roch_coordinates(c, &s, &curve, &space, &x3).unwrap();
    assert_eq!(coordinates.len(), 2);
    let inverse = crate::field::Field::inverse(&s.owner, c, &x).unwrap();
    let e = riemann_roch_coordinates(c, &s, &curve, &space, &inverse).unwrap_err();
    assert_eq!(e.reason, "value outside complete Riemann–Roch space");
    // The constant projection removes the constant: x + 3 becomes a function with a zero coordinate where 1 has one.
    let projection = constant_projection(c, &s, &curve, &space, &coordinates).unwrap();
    assert!(s.c.is_zero(&projection.coordinates[projection.projection_index]));
    verify_constant_projection(c, &s, &curve, &space, &coordinates, &projection).unwrap();
    // div(x) = P + Q − 2∞ is principal; P − ∞ is not (genus one); P + Q is of nonzero degree.
    let dx = divisor(c, &[(&p, 1), (&q, 1), (&infinity, -2)]);
    let decision = decide_principality(c, &s, &curve, &dx).unwrap();
    assert!(matches!(decision, Principality::Principal { .. }));
    verify_principality(c, &s, &curve, &dx, &decision).unwrap();
    let d1 = divisor(c, &[(&p, 1), (&infinity, -1)]);
    let decision = decide_principality(c, &s, &curve, &d1).unwrap();
    assert!(matches!(decision, Principality::ZeroSpace { .. }));
    verify_principality(c, &s, &curve, &d1, &decision).unwrap();
    let dpq = divisor(c, &[(&p, 1), (&q, 1)]);
    assert!(matches!(
        decide_principality(c, &s, &curve, &dpq).unwrap(),
        Principality::NonzeroDegree
    ));
    let rr = decide_rr_principality(c, &s, &curve, &dx).unwrap();
    assert!(rr.witness.is_some());
    verify_rr_principality(c, &s, &curve, &dx, &rr).unwrap();
    let rr = decide_rr_principality(c, &s, &curve, &d1).unwrap();
    assert!(rr.witness.is_none());
    let e = decide_rr_principality(c, &s, &curve, &dpq).unwrap_err();
    assert_eq!(e.reason, "degree-zero RR principality request");
    let _ = vec![0];
}
