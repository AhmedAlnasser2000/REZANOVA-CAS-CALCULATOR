// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L41 tests: G13's integrals' residue divisors certified and checked with every producer refused; forged copies
//! refused.

use super::*;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_decision::tests as g13;
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_infinity::reducer;
use crate::alg_order::tests::ctx;

/// (components, divisors) of a decision's residue divisors, checked in replay mode, forged copies refused.
fn certified(relation: &[&[i64]], input: &g13::Input) -> (usize, usize) {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let red = reducer(c, &s, &curve, &geometry).unwrap();
    let h = input(c, &s);
    let decision = decide(c, &s, &curve, &geometry, &red, &h).unwrap();
    let path = match &decision.decision {
        Decision::Elementary(p, _) | Decision::Holomorphic(p, ..) | Decision::NonTorsion(p) => p,
        _ => panic!("no residues"),
    };
    let target = &path.split.splitting.target;
    let gamma = s.c.generator(c).unwrap();
    let image = path
        .split
        .splitting
        .embedding
        .map(c, &s.c, &target.top(), &gamma)
        .unwrap();
    let cert = certify_residue_divisors(
        c,
        &s,
        &curve,
        &red.normal,
        &path.remainder,
        &path.residues.denominator,
        target,
        &image,
        &path.split.values,
    )
    .unwrap();
    let replay = &mut ctx();
    replay.forbid_producers();
    let checked = check_residue_divisors(replay, &s, &curve, &cert).unwrap();
    // Forged: another coordinate, another residue value.
    let mut forged = cert.clone();
    if let Some(row) = forged.coordinates.first_mut()
        && let Some(x) = row.first_mut()
    {
        *x = RationalField
            .add(replay, x, &Rational::integer(BigInt::from(1u64)))
            .unwrap();
        assert!(check_residue_divisors(&mut ctx(), &s, &curve, &forged).is_err());
    }
    let mut forged = cert.clone();
    if let Some(k) = forged.infinity_classes.as_mut()
        && let Some(v) = k.values.first_mut()
    {
        *v = target.top().one();
        let _ = check_residue_divisors(&mut ctx(), &s, &curve, &forged)
            .map(|_| ())
            .unwrap_err();
    }
    (checked.components.len(), checked.divisors.len())
}

#[test]
fn residue_divisors_of_g13s_integrals() {
    // Orders 3 and 2 over Q(√−3); the ramified pole of order 2's 1/(2x) on y² = x³ − x; order 3.
    let (components, divisors) = certified(g13::ELLIPTIC, &g13::two_orders);
    assert!(components >= 2 && divisors == 2, "{components} {divisors}");
    assert!(certified(g13::LEGENDRE, &g13::order_two).1 == 1);
    assert!(certified(g13::ELLIPTIC, &g13::order_three).1 == 1);
    // The non-torsion third kind (G15c's input) and Schultz's dependent residues.
    assert!(certified(g13::MORDELL, &g13::third_kind).1 >= 1);
    assert!(certified(g13::ELLIPTIC, &g13::dependent).1 >= 1);
    // Plane quartics, and genus two with order 29.
    assert!(certified(g13::KLEIN, &g13::klein).1 == 1);
    assert!(certified(g13::FERMAT, &g13::fermat).1 == 1);
    assert!(certified(g13::SCHULTZ, &g13::order_twenty_nine).1 == 1);
}

#[test]
#[ignore = "slow in debug: a degree-six residue field"]
fn residue_divisors_over_a_degree_six_field() {
    assert!(certified(g13::ELLIPTIC, &g13::degree_six).1 == 2);
}
