// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

/// Σ cs[i]·xⁱ with integer coefficients.
fn poly(c: &mut Ctx, cs: &[i64]) -> Poly<Rational> {
    ring().unwrap().make(c, cs.iter().map(|&v| q(v)).collect()).unwrap()
}

/// The certificate, checked with producers refused.
fn proved(cs: &[i64]) -> ZhengCertificate {
    let c = &mut ctx();
    let f = poly(c, cs);
    let z = zheng_generic(c, &f).unwrap().expect("generic");
    verify_zheng(&mut replay(), &f, &z).unwrap();
    z
}

fn no_verdict(cs: &[i64]) {
    let c = &mut ctx();
    let f = poly(c, cs);
    assert_eq!(zheng_generic(c, &f).unwrap(), None, "{cs:?}");
}

#[test]
fn pair_products_from_power_sums() {
    let c = &mut ctx();
    // g = x³ − 2x − 2: βᵢβⱼ = 2/β_k, so g_[2] = x³ + 2x² − 4.
    let g = poly(c, &[-2, -2, 0, 1]);
    assert_eq!(pair_products(c, &g).unwrap(), poly(c, &[-4, 0, 2, 1]));
    // A quadratic's one product is its constant term.
    let g = poly(c, &[2, -4, 1]);
    assert_eq!(pair_products(c, &g).unwrap(), poly(c, &[-2, 1]));
}

#[test]
fn generic_polynomials_are_proved() {
    // x³ − 2x − 2 (Eisenstein): the roots' product is 2, so all three are independent.
    let z = proved(&[-2, -2, 0, 1]);
    assert_eq!(z.lattice, Lattice::Zero);
    assert!(z.independent(3) && z.independent(2));
    // x³ − x − 1: the product is 1, so any two roots are independent, not all three.
    let z = proved(&[-1, -1, 0, 1]);
    assert_eq!(z.lattice, Lattice::Ones);
    assert!(z.independent(2) && !z.independent(3));
    // x² − 4x + 2, roots 2 ± √2: both independent.
    let z = proved(&[2, -4, 1]);
    assert_eq!(z.lattice, Lattice::Zero);
    assert!(z.independent(2));
    // x² − 2x − 1, roots 1 ± √2 with product −1: one root alone.
    let z = proved(&[-1, -2, 1]);
    assert_eq!(z.lattice, Lattice::Twos);
    assert!(z.independent(1) && !z.independent(2));
    // A power of a generic polynomial: f = 3·(x² − 4x + 2)².
    let z = proved(&[12, -48, 60, -24, 3]);
    assert_eq!(z.minimal.coefficients().len(), 3);
    // A quartic with Galois group S4: x⁴ − x − 1, the roots' product −1.
    let z = proved(&[-1, -1, 0, 0, 1]);
    assert_eq!(z.lattice, Lattice::Twos);
}

#[test]
fn other_shapes_get_no_verdict() {
    // Roots of rationals: √2, 2^{1/4}, 1 + i ((1 + i)⁴ = −4), ζ₃.
    no_verdict(&[-2, 0, 1]);
    no_verdict(&[-2, 0, 0, 0, 1]);
    no_verdict(&[2, -2, 1]);
    no_verdict(&[1, 1, 1]);
    // x⁴ − 2x² − 1 = h(x²): ±β pair up, so g_[2] is not irreducible.
    no_verdict(&[-1, 0, -2, 0, 1]);
    // Two coprime factors, a root at 0, a rational root.
    no_verdict(&[6, 0, -5, 0, 1]);
    no_verdict(&[0, -2, 0, 1]);
    no_verdict(&[-3, 1]);
}

#[test]
fn tampered_certificates_are_rejected() {
    let c = &mut ctx();
    let r = &mut replay();
    let f = poly(c, &[-2, -2, 0, 1]);
    let z = zheng_generic(c, &f).unwrap().unwrap();
    let mut t = z.clone();
    t.lattice = Lattice::Ones;
    assert!(verify_zheng(r, &f, &t).is_err(), "lattice");
    let mut t = z.clone();
    t.pairs = poly(c, &[-4, 1, 2, 1]);
    assert!(verify_zheng(r, &f, &t).is_err(), "pairs");
    let mut t = z.clone();
    t.order_bound = 3;
    assert!(verify_zheng(r, &f, &t).is_err(), "order bound");
    // The certificate of another polynomial.
    let other = poly(c, &[-1, -1, 0, 1]);
    assert!(verify_zheng(r, &other, &z).is_err(), "another polynomial");
    // A root of a rational with a borrowed certificate shape.
    let g = poly(c, &[-2, 0, 1]);
    let h = poly(c, &[2, -4, 1]);
    let w = zheng_generic(c, &h).unwrap().unwrap();
    assert!(verify_zheng(r, &g, &w).is_err(), "x^2 - 2");
    assert!(zheng_generic(r, &f).is_err(), "a producer");
}
