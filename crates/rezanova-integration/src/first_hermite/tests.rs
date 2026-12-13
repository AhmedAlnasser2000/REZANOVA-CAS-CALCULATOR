// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::admission::{Admitted, FirstField, Qx, QxElement, build_exponential};
use crate::execution::Limits;
use crate::field::RationalField;
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::rational_function::FractionField;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn qx(k: &Qx, n: &[i64], d: &[i64]) -> QxElement {
    let c = &mut ctx();
    let p = |c: &mut Ctx, v: &[i64]| {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, n), p(c, d));
    k.make(c, &n, &d).unwrap()
}

/// Q(x)(t) with t = e^x.
fn setup() -> (Qx, FirstField) {
    let k = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    let x = qx(&k, &[0, 1], &[1]);
    let Ok(Admitted::Field(a)) = build_exponential(&mut ctx(), &k, "t", &[x]).unwrap() else {
        panic!("not admitted")
    };
    (k, a.field)
}

/// Σ cᵢtⁱ / Σ dᵢtⁱ with integer coefficients.
fn element(f: &FirstField, k: &Qx, n: &[i64], d: &[i64]) -> Fraction<QxElement> {
    let c = &mut ctx();
    let side = |c: &mut Ctx, v: &[i64]| {
        f.ring()
            .make(c, v.iter().map(|&n| qx(k, &[n], &[1])).collect())
            .unwrap()
    };
    let (n, d) = (side(c, n), side(c, d));
    f.make(c, &n, &d).unwrap()
}

#[test]
fn hermite_splits_the_special_power_and_satisfies_its_identity() {
    let (k, f) = setup();
    let c = &mut ctx();
    // 1 / (t²·(t + 1)²): the special power is 2, and the normal block (t + 1)² gives a field part.
    let g = element(&f, &k, &[1], &[0, 0, 1, 2, 1]);
    let h = first_hermite(c, &f, &g).unwrap();
    assert_eq!(h.power, 2);
    assert!(!f.is_zero(&h.field_part));
    check_first_hermite(c, &f, &g, &h).unwrap();
    // The residual's normal denominator is square-free, and the Laurent part's denominator is a power of t.
    let d = h.residual.denominator();
    let power = special_power(d, |e| k.is_zero(e));
    let normal = f.ring().make(c, d.coefficients()[power..].to_vec()).unwrap();
    assert!(
        square_free(c, f.ring(), &normal)
            .unwrap()
            .factors
            .iter()
            .all(|p| p.multiplicity == 1)
    );
    let ld = h.laurent.denominator();
    assert_eq!(special_power(ld, |e| k.is_zero(e)) as isize, ld.degree());
    // A polynomial in t and t⁻¹ is all Laurent part.
    let p = element(&f, &k, &[3, 0, 0, 2], &[0, 1]);
    let h = first_hermite(c, &f, &p).unwrap();
    assert_eq!(
        (
            h.power,
            f.is_zero(&h.field_part),
            f.is_zero(&h.residual),
            h.laurent == p
        ),
        (1, true, true, true)
    );
    // A square-free denominator leaves no field part.
    let r = element(&f, &k, &[1, 1], &[2, 0, 1]);
    let h = first_hermite(c, &f, &r).unwrap();
    assert!(f.is_zero(&h.field_part));
    check_first_hermite(c, &f, &r, &h).unwrap();
}

#[test]
fn a_broken_reduction_fails_its_check() {
    let (k, f) = setup();
    let c = &mut ctx();
    let g = element(&f, &k, &[1], &[1, 2, 1]);
    let mut h = first_hermite(c, &f, &g).unwrap();
    h.residual = f.add(c, &h.residual, &f.one()).unwrap();
    assert_eq!(
        check_first_hermite(c, &f, &g, &h).unwrap_err().code,
        Code::VerificationFailed
    );
}
