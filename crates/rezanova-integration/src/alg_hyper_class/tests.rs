// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_divisor::{DivisorEntry, construct_divisor, equal_divisors, principal_divisor};
use crate::alg_ideal::Orders;
use crate::alg_models::try_ramified;
use crate::alg_order::tests::ctx;
use crate::alg_place::decompose_places;

#[test]
fn cantor_classes_on_an_odd_model() {
    let c = &mut ctx();
    // y² = x³ − x + 1: P = (0, 1), Q = (0, −1) = −P.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let model = try_ramified(c, &s, &curve.coordinates).unwrap().unwrap();
    let x_poly = s.scalar.ring.x(c).unwrap();
    let u = s.chart.ring.x(c).unwrap();
    let over_x = decompose_places(c, &s, orders, &x_poly, false).unwrap();
    let infinity = decompose_places(c, &s, orders, &u, true).unwrap().places[0].clone();
    let (p, q) = (over_x.places[0].clone(), over_x.places[1].clone());
    let divisor = |c: &mut Ctx, terms: &[(&Rc<Place>, i64)]| {
        let entries: Vec<DivisorEntry> = terms
            .iter()
            .map(|(p, k)| DivisorEntry {
                place: (*p).clone(),
                coefficient: *k,
            })
            .collect();
        construct_divisor(c, &s, &entries).unwrap()
    };
    // Transports: P → (x, ±1) of degree one ≤ g; ∞ → (1, 0).
    let tp = transport_cantor_place(c, &s, &curve, &model, &p).unwrap();
    assert_eq!((tp.kind, tp.pair.u.degree()), (CantorPlaceKind::Split, 1));
    let ti = transport_cantor_place(c, &s, &curve, &model, &infinity).unwrap();
    assert_eq!((ti.kind, ti.pair.u.degree()), (CantorPlaceKind::Infinity, 0));
    // P + Q − 2∞ = div(x): principal, and the witness's divisor is D.
    let d = divisor(c, &[(&p, 1), (&q, 1), (&infinity, -2)]);
    let decision = decide_cantor_principality(c, &s, &curve, &model, &d).unwrap();
    assert!(decision.principal);
    let class = decision.reduction.unwrap();
    let witness = expand_witness(c, &s, &class.factors).unwrap();
    let div = principal_divisor(c, &s, &curve, &witness).unwrap();
    assert!(equal_divisors(c, &s, &div.divisor, &d).unwrap());
    // P − ∞ is not principal (genus one), nor 2P − 2∞ (P is not 2-torsion); a nonzero degree has no class.
    let d1 = divisor(c, &[(&p, 1), (&infinity, -1)]);
    assert!(
        !decide_cantor_principality(c, &s, &curve, &model, &d1)
            .unwrap()
            .principal
    );
    let d2 = divisor(c, &[(&p, 2), (&infinity, -2)]);
    assert!(
        !decide_cantor_principality(c, &s, &curve, &model, &d2)
            .unwrap()
            .principal
    );
    let d3 = divisor(c, &[(&p, 1)]);
    let none = decide_cantor_principality(c, &s, &curve, &model, &d3).unwrap();
    assert!(!none.principal && none.reduction.is_none());
    // TypeScript's checks accept every record and refuse forged ones.
    verify_cantor_transport(c, &s, &curve, &model, &p, &tp).unwrap();
    verify_cantor_transport(c, &s, &curve, &model, &infinity, &ti).unwrap();
    verify_cantor_class(c, &s, &curve, &model, &d, &class).unwrap();
    verify_cantor_principality(c, &s, &curve, &model, &d3, &none).unwrap();
    let decided = decide_cantor_principality(c, &s, &curve, &model, &d1).unwrap();
    verify_cantor_principality(c, &s, &curve, &model, &d1, &decided).unwrap();
    let refused = |r: Res<()>| r.unwrap_err().reason;
    let mut forged = tp.clone();
    forged.y_residue = Some(forged.place.residue.field(3).unwrap().zero());
    assert_eq!(
        refused(verify_cantor_transport(c, &s, &curve, &model, &p, &forged)),
        "complete finite Cantor residue branch"
    );
    assert_eq!(
        refused(verify_cantor_transport(c, &s, &curve, &model, &q, &tp)),
        "exact owned Cantor place request"
    );
    let mut forged = class.clone();
    forged.factors.pop();
    assert_eq!(
        refused(verify_cantor_class(c, &s, &curve, &model, &d, &forged)),
        "complete Cantor function/class reconstruction"
    );
    let mut forged = decided.clone();
    forged.principal = true;
    assert_eq!(
        refused(verify_cantor_principality(c, &s, &curve, &model, &d1, &forged)),
        "unique reduced class principality"
    );
}

#[test]
fn balanced_and_pell_on_an_even_model() {
    let c = &mut ctx();
    // y² = x⁴ + 1: x² + y is a unit of degree 2 (x⁴ − (x⁴ + 1) = −1), so ∞⁺ − ∞⁻ has order 2.
    let t = tower(c, &[&[-1, 0, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let u = s.chart.ring.x(c).unwrap();
    let at_infinity = decompose_places(c, &s, orders, &u, true).unwrap();
    assert_eq!(at_infinity.places.len(), 2);
    let model = try_split(c, &s, &curve.coordinates).unwrap().unwrap();
    let source = balanced_curve_model(c, &s, &model).unwrap();
    let (a, b) = (at_infinity.places[0].clone(), at_infinity.places[1].clone());
    let ta = transport_balanced_place(c, &s, &curve, &source, &a).unwrap();
    let tb = transport_balanced_place(c, &s, &curve, &source, &b).unwrap();
    let mut kinds = [ta.kind, tb.kind];
    kinds.sort_by_key(|k| *k as u8);
    assert_eq!(
        kinds,
        [BalancedPlaceKind::InfinityPlus, BalancedPlaceKind::InfinityMinus]
    );
    let divisor = |c: &mut Ctx, k: i64| {
        let entries = [
            DivisorEntry {
                place: a.clone(),
                coefficient: k,
            },
            DivisorEntry {
                place: b.clone(),
                coefficient: -k,
            },
        ];
        construct_divisor(c, &s, &entries).unwrap()
    };
    for (k, principal) in [(1, false), (2, true), (3, false), (4, true)] {
        let d = divisor(c, k);
        let balanced = decide_balanced_principality(c, &s, &curve, &source, &d).unwrap();
        assert_eq!(balanced.principal, principal, "balanced k = {k}");
        let pell = try_decide_infinity_principality(c, &s, &curve, &d).unwrap().unwrap();
        assert_eq!(pell.principal, principal, "Pell k = {k}");
        if principal {
            assert_eq!(pell.reason, InfinityReason::UnitMultiple);
            let (value, exponent) = pell.factors[0].clone();
            let witness = expand_witness(c, &s, &[(value, BigInt::from(exponent))]).unwrap();
            let div = principal_divisor(c, &s, &curve, &witness).unwrap();
            assert!(equal_divisors(c, &s, &div.divisor, &d).unwrap());
        } else {
            assert_eq!(
                pell.reason,
                if k == 1 {
                    InfinityReason::BoundedEmpty
                } else {
                    InfinityReason::NondividingUnit
                }
            );
        }
        // TypeScript's checks accept both decisions.
        verify_balanced_principality(c, &s, &curve, &source, &d, &balanced).unwrap();
        verify_infinity_principality(c, &s, &curve, &d, &pell).unwrap();
    }
    verify_balanced_model(c, &s, &curve, &model, &source).unwrap();
    verify_balanced_transport(c, &s, &curve, &source, &a, &ta).unwrap();
    verify_balanced_transport(c, &s, &curve, &source, &b, &tb).unwrap();
    let refused = |r: Res<()>| r.unwrap_err().reason;
    // Forged: the other infinity place's transport, a principal claim for k = 1, a wrong exponent, a forged unit.
    assert_eq!(
        refused(verify_balanced_transport(c, &s, &curve, &source, &a, &tb)),
        "balanced exact place request"
    );
    let d = divisor(c, 1);
    let mut forged = decide_balanced_principality(c, &s, &curve, &source, &d).unwrap();
    forged.principal = true;
    assert_eq!(
        refused(verify_balanced_principality(c, &s, &curve, &source, &d, &forged)),
        "unique balanced class principality"
    );
    let d = divisor(c, 4);
    let mut forged = try_decide_infinity_principality(c, &s, &curve, &d).unwrap().unwrap();
    forged.factors[0].1 += 1;
    assert_eq!(
        refused(verify_infinity_principality(c, &s, &curve, &d, &forged)),
        "exact factored principal witness sign and exponent"
    );
    let mut unit = forged.unit.clone().unwrap();
    verify_pell_unit(c, &s, &curve, &model, &unit).unwrap();
    unit.inverse = unit.argument.clone();
    assert_eq!(
        refused(verify_pell_unit(c, &s, &curve, &model, &unit)),
        "complete native Pell argument/conjugate/unit map"
    );
}
