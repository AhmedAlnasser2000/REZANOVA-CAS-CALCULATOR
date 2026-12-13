// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the class keys: equal keys exactly for equal classes (against Riemann–Roch principality), the key
//! unchanged by a principal divisor, the keyed divisor order against TypeScript's search on odd and even models
//! (the key's place at infinity, or finite when infinity has no rational place), the fallback on a curve without
//! rational places, and the first-match formula against TypeScript's loops.
use super::*;
use crate::reduced_class::{divisor_order, jacobian_bound, pairwise_order};
use crate::reduced_curve::fixture::{ctx, elliptic};
use crate::reduced_divisor::{add_divisors, principal_divisor, scale_divisor};
use crate::reduced_hyper::tests::{choose, divisor, over, places};
use crate::reduced_model::CurveModel;
use crate::reduced_rr::{Principality, principality};
use alloc::rc::Rc;

/// Every rational place of a curve, finite ones by x in element order, then those at infinity.
fn rational_places(c: &mut Ctx, curve: &CurveView, q: i64) -> Vec<Rc<Place>> {
    let mut out = Vec::new();
    for x in 0..q {
        out.extend(places(c, curve, &[-x, 1], false).into_iter().filter(|p| p.degree == 1));
    }
    out.extend(places(c, curve, &[0, 1], true).into_iter().filter(|p| p.degree == 1));
    out
}

fn principal(c: &mut Ctx, curve: &CurveView, d: &Divisor) -> bool {
    matches!(principality(c, curve, d).unwrap(), Principality::Principal { .. })
}

/// P − O for every rational P, keyed; pairs of keys compared with the principality of their difference.
fn keys_match_classes(c: &mut Ctx, model: &CurveModel, q: i64) {
    let curve = &model.view;
    let all = rational_places(c, curve, q);
    let base = all[0].clone();
    let place = rational_place(c, curve).unwrap().unwrap();
    let group = KeyGroup::new(c, curve, place).unwrap();
    let mut keyed = Vec::new();
    for p in &all {
        let d = divisor(c, curve, &[(p.clone(), 1), (base.clone(), -1)]);
        let key = group.of_divisor(c, &d).unwrap();
        keyed.push((d, key));
    }
    // Sums too: (P − O) + (Q − O) against the key arithmetic.
    for i in 0..keyed.len().min(4) {
        for j in 0..keyed.len().min(4) {
            let sum = group.add(c, &keyed[i].1, &keyed[j].1).unwrap();
            let d = add_divisors(c, curve, &keyed[i].0, &keyed[j].0).unwrap();
            assert_eq!(group.of_divisor(c, &d).unwrap().bytes, sum.bytes);
        }
    }
    for (a, ka) in &keyed {
        for (b, kb) in &keyed {
            let minus = scale_divisor(c, curve, b, &BigInt::from(-1)).unwrap();
            let difference = add_divisors(c, curve, a, &minus).unwrap();
            assert_eq!(ka.bytes == kb.bytes, principal(c, curve, &difference));
        }
    }
}

#[test]
fn equal_keys_are_exactly_equal_classes() {
    let c = &mut ctx();
    let model = elliptic(c);
    keys_match_classes(c, &model, 7);
    keys_match_classes(c, &over(&mut ctx(), 3, &[1, 0, 0, 0, 2, 1]), 3);
    keys_match_classes(c, &over(&mut ctx(), 5, &[1, 0, 0, 0, 1]), 5);
    keys_match_classes(c, &over(&mut ctx(), 5, &[1, 0, 0, 0, 2]), 5);
}

/// The key of D is the key of D + div(h) (the outside review's check).
#[test]
fn a_principal_divisor_leaves_the_key_unchanged() {
    let c = &mut ctx();
    let model = over(c, 3, &[1, 0, 0, 0, 2, 1]);
    let curve = &model.view;
    let place = rational_place(c, curve).unwrap().unwrap();
    let group = KeyGroup::new(c, curve, place).unwrap();
    let point = choose(c, curve, &[0, 1], 1);
    let infinity = places(c, curve, &[0, 1], true).remove(0);
    let d = divisor(c, curve, &[(point, 2), (infinity, -2)]);
    let key = group.of_divisor(c, &d).unwrap();
    let a = &curve.algebra;
    let x = a.scalar.from_poly(a.scalar.ring.x(c).unwrap());
    let xv = a.from_scalar(c, x).unwrap();
    let one = a.from_integer(c, 1).unwrap();
    let y = a.unit(1);
    let shifted_x = a.add(c, &xv, &one).unwrap();
    for h in [
        xv.clone(),
        a.sub(c, &y, &one).unwrap(),
        a.mul(c, &shifted_x, &y).unwrap(),
    ] {
        let div = principal_divisor(c, curve, &h).unwrap();
        let moved = add_divisors(c, curve, &d, &div).unwrap();
        assert_eq!(group.of_divisor(c, &moved).unwrap().bytes, key.bytes);
    }
}

/// The keyed order gives TypeScript's whole proof (bound, search multiple, order, factors) on every P − Q.
fn orders_match_typescripts_search(c: &mut Ctx, model: &CurveModel, q: i64, limit: usize) {
    let curve = &model.view;
    let all = rational_places(c, curve, q);
    for p in all.iter().take(limit) {
        for r in all.iter().rev().take(2) {
            let d = divisor(c, curve, &[(p.clone(), 1), (r.clone(), -1)]);
            let ours = divisor_order(c, curve, &d).unwrap();
            let bound = jacobian_bound(c, curve.algebra.constants.size(), curve.genus).unwrap();
            let theirs = pairwise_order(c, curve, &d, bound).unwrap();
            assert_eq!(ours, theirs);
        }
    }
}

#[test]
fn keyed_orders_give_typescripts_proof() {
    let c = &mut ctx();
    let model = elliptic(c);
    orders_match_typescripts_search(c, &model, 7, 16);
    orders_match_typescripts_search(c, &over(&mut ctx(), 5, &[1, 0, 0, 0, 1]), 5, 8);
    // 2 is not a square modulo 5: infinity is one place of degree two, so the key's place is finite.
    let inert = over(c, 5, &[1, 0, 0, 0, 2]);
    assert!(!rational_place(c, &inert.view).unwrap().unwrap().infinity);
    orders_match_typescripts_search(c, &inert, 5, 8);
    orders_match_typescripts_search(c, &over(&mut ctx(), 3, &[1, 0, 0, 0, 2, 1]), 3, 3);
    orders_match_typescripts_search(c, &over(&mut ctx(), 7, &[0, -16, 33, -12, 6, 4, 1]), 7, 2);
}

/// y² = 2x⁶ + x⁴ + x³ + 2x + 2 over F_3 has no rational point (h is 2, a non-square, at 0, 1 and 2, and its leading
/// coefficient 2 is not a square either): no key, so TypeScript's search runs.
#[test]
fn a_pointless_curve_keeps_typescripts_search() {
    let c = &mut ctx();
    let model = over(c, 3, &[2, 2, 0, 1, 1, 0, 2]);
    let curve = &model.view;
    assert!(rational_place(c, curve).unwrap().is_none());
    let at = places(c, curve, &[0, 1], true);
    assert_eq!(at.len(), 1);
    let finite = places(c, curve, &[1, 0, 1], false);
    let ratio = (finite[0].degree / at[0].degree) as i64;
    let d = divisor(c, curve, &[(finite[0].clone(), 1), (at[0].clone(), -ratio)]);
    let ours = divisor_order(c, curve, &d).unwrap();
    let bound = jacobian_bound(c, curve.algebra.constants.size(), curve.genus).unwrap();
    assert_eq!(ours, pairwise_order(c, curve, &d, bound).unwrap());
}

/// TypeScript's loops over the integers: babies k < s, giants j while (j − 1)·s < upper, the first (j, k) with
/// 0 < j·s − k ≤ upper and m | j·s − k.
#[test]
fn the_first_match_formula_is_typescripts_loop() {
    let c = &mut ctx();
    for upper in 1u64..=400 {
        let step = crate::reduced_class::ceil_sqrt(c, &BigInt::from(upper))
            .unwrap()
            .to_u64()
            .unwrap();
        for m in 1..=upper {
            let mut found = None;
            let mut j = 1u64;
            'outer: while (j - 1) * step < upper {
                for k in 0..step {
                    let value = j * step;
                    if value <= k || value - k > upper {
                        continue;
                    }
                    if (value - k).is_multiple_of(m) {
                        found = Some(value - k);
                        break 'outer;
                    }
                }
                j += 1;
            }
            let formula = first_match(c, &BigInt::from(m), &BigInt::from(step)).unwrap();
            assert_eq!(Some(formula), found.map(BigInt::from), "upper {upper}, m {m}");
        }
    }
}
