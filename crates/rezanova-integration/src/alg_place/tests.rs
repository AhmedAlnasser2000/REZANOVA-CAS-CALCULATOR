// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use alloc::vec;

fn shape(d: &PlaceDecomposition) -> Vec<(u64, u64)> {
    d.places.iter().map(|p| (p.ramification, p.residue_degree)).collect()
}

#[test]
fn places_of_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let r = s.scalar.ring.clone();
    let x = r.x(c).unwrap();
    // Over x: y = ±1, two rational places.
    let at_x = decompose_places(c, &s, orders, &x, false).unwrap();
    assert_eq!(shape(&at_x), [(1, 1), (1, 1)]);
    verify_decomposition(c, &s, orders, &x, false, &at_x).unwrap();
    for place in &at_x.places {
        verify_place(c, &s, orders, place).unwrap();
    }
    assert!(equal_places(c, &s, &at_x.places[0], &at_x.places[0]).unwrap());
    assert!(!equal_places(c, &s, &at_x.places[0], &at_x.places[1]).unwrap());
    // y's residues at the two places are 1 and −1 (in some order).
    let y = s.owner.generator(c).unwrap();
    let mut residues = Vec::new();
    for place in &at_x.places {
        let v = evaluate_integral(c, &s, &curve, place, &y).unwrap();
        let field = place.residue.field(3).unwrap();
        let one = field.one();
        let minus = field.neg(c, &one).unwrap();
        residues.push(if v == one {
            1
        } else if v == minus {
            -1
        } else {
            0
        });
    }
    residues.sort();
    assert_eq!(residues, [-1, 1]);
    // Over the cubic, one ramified place; at infinity one ramified place.
    let minus = s.c.neg(c, &s.c.one()).unwrap();
    let cubic = r.make(c, vec![s.c.one(), minus, s.c.zero(), s.c.one()]).unwrap();
    assert_eq!(
        shape(&decompose_places(c, &s, orders, &cubic, false).unwrap()),
        [(2, 1)]
    );
    let u = s.chart.ring.x(c).unwrap();
    let at_infinity = decompose_places(c, &s, orders, &u, true).unwrap();
    assert_eq!(shape(&at_infinity), [(2, 1)]);
    verify_decomposition(c, &s, orders, &u, true, &at_infinity).unwrap();
    // A non-monic input is normalized; a constant and a finite prime at infinity are refused.
    let two = s.c.add(c, &s.c.one(), &s.c.one()).unwrap();
    let two_x = r.scale(c, &x, &two).unwrap();
    let scaled = decompose_places(c, &s, orders, &two_x, false).unwrap();
    assert_eq!((scaled.normalization.clone(), scaled.prime.clone()), (two, x.clone()));
    let e = decompose_places(c, &s, orders, &r.one(), false).unwrap_err();
    assert_eq!(e.reason, "nonconstant base prime");
    let u_plus = s.chart.ring.make(c, vec![s.c.one(), s.c.one()]).unwrap();
    let e = decompose_places(c, &s, orders, &u_plus, true).unwrap_err();
    assert_eq!(e.reason, "infinity localized at u=0");
    // A forged ramification is refused.
    let mut forged = at_x.clone();
    let mut place = (*forged.places[0]).clone();
    place.ramification = 2;
    forged.places[0] = Rc::new(place);
    assert!(verify_decomposition(c, &s, orders, &x, false, &forged).is_err());
}
