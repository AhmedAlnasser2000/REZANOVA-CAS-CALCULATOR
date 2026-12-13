// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;

#[test]
fn divisors_and_principal_divisors_on_an_elliptic_curve() {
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
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly.clone())).unwrap();
    let y = s.owner.generator(c).unwrap();
    // div(x) = P₊ + P₋ − 2∞.
    let dx = principal_divisor(c, &s, &curve, &x).unwrap();
    let mut coefficients: Vec<(i64, u64)> = dx
        .divisor
        .entries
        .iter()
        .map(|e| (e.coefficient, e.place.degree))
        .collect();
    coefficients.sort();
    assert_eq!(coefficients, [(-2, 1), (1, 1), (1, 1)]);
    assert_eq!(dx.divisor.degree, 0);
    verify_principal_divisor(c, &s, &curve, &x, &dx).unwrap();
    check_norm_identity(&curve, &dx).unwrap();
    // div(y) = P_cubic − 3∞ (the place over x³ − x + 1 has degree 3).
    let dy = principal_divisor(c, &s, &curve, &y).unwrap();
    let mut coefficients: Vec<(i64, u64)> = dy
        .divisor
        .entries
        .iter()
        .map(|e| (e.coefficient, e.place.degree))
        .collect();
    coefficients.sort();
    assert_eq!(coefficients, [(-3, 1), (1, 3)]);
    verify_principal_divisor(c, &s, &curve, &y, &dy).unwrap();
    check_norm_identity(&curve, &dy).unwrap();
    // The norm identity refuses a forged valuation, even one that keeps the degree.
    let mut forged = dy.clone();
    let (a, b) = (forged.valuations[0].value, forged.valuations[1].value);
    forged.valuations[0].value = b;
    forged.valuations[1].value = a;
    assert_eq!(
        check_norm_identity(&curve, &forged).unwrap_err().reason,
        "principal divisor norm identity at a finite prime"
    );
    // Arithmetic: 2·div(x) − div(x²) = 0; entries combine by place, zero coefficients drop.
    let x2 = s.owner.mul(c, &x, &x).unwrap();
    let dx2 = principal_divisor(c, &s, &curve, &x2).unwrap();
    let twice = scale_divisor(c, &s, &dx.divisor, 2).unwrap();
    assert!(equal_divisors(c, &s, &twice, &dx2.divisor).unwrap());
    let negated = scale_divisor(c, &s, &dx2.divisor, -1).unwrap();
    let zero = add_divisors(c, &s, &twice, &negated).unwrap();
    assert!(zero.entries.is_empty() && zero.degree == 0);
    verify_divisor(c, &s, &zero.input.clone(), &zero).unwrap();
    // A place listed twice is combined; a forged degree is refused.
    let p = dx.valuations[0].place.clone();
    let d = construct_divisor(
        c,
        &s,
        &[
            DivisorEntry {
                place: p.clone(),
                coefficient: 2,
            },
            DivisorEntry {
                place: p.clone(),
                coefficient: 3,
            },
        ],
    )
    .unwrap();
    assert_eq!((d.entries.len(), d.entries[0].coefficient, d.degree), (1, 5, 5));
    let mut forged = d.clone();
    forged.degree = 4;
    assert!(verify_divisor(c, &s, &d.input.clone(), &forged).is_err());
    let e = principal_divisor(c, &s, &curve, &s.owner.zero()).unwrap_err();
    assert_eq!(e.reason, "principal divisor of zero");
    // Ideal powers: P^(−2)·P² = O.
    let ideal = &p.ideal;
    let up = crate::alg_ideal::power_ideal(c, &s, orders, ideal, 2).unwrap();
    let down = crate::alg_ideal::power_ideal(c, &s, orders, ideal, -2).unwrap();
    crate::alg_ideal::verify_power(c, &s, orders, ideal, 2, &up).unwrap();
    crate::alg_ideal::verify_power(c, &s, orders, ideal, -2, &down).unwrap();
    let product = crate::alg_ideal::multiply_ideals(c, &s, orders, &up.result, &down.result).unwrap();
    let unit = crate::alg_ideal::unit_ideal(c, &s, orders, false).unwrap();
    assert!(crate::alg_ideal::equal_ideals(c, &s, &product.result, &unit).unwrap());
    assert!(crate::alg_ideal::verify_power(c, &s, orders, ideal, 3, &up).is_err());
}
