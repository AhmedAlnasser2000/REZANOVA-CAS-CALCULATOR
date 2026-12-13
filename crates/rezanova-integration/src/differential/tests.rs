// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn setup() -> (Ctx, FractionField<RationalField>) {
    (
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        }),
        FractionField::new(PolyRing::new(RationalField, "x").unwrap()),
    )
}

/// An element of Q(x), built with its own context so it can sit inside other calls.
fn qx(k: &FractionField<RationalField>, n: &[i64], d: &[i64]) -> Fraction<Rational> {
    let c = &mut Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    });
    let p = |c: &mut Ctx, v: &[i64]| {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, n), p(c, d));
    k.make(c, &n, &d).unwrap()
}

/// e^a over Q(x), with t′ = a′·t.
fn field(
    c: &mut Ctx,
    k: &FractionField<RationalField>,
    a: &Fraction<Rational>,
) -> Monomial<FractionField<RationalField>> {
    let rate = k.derive(c, a).unwrap();
    Monomial::exponential(k.clone(), "t", rate).unwrap()
}

/// (c₀ + c₁ t) / (d₀ + d₁ t) in Q(x)(t).
fn element(
    c: &mut Ctx,
    f: &Monomial<FractionField<RationalField>>,
    cs: [Fraction<Rational>; 4],
) -> Fraction<Fraction<Rational>> {
    let [c0, c1, d0, d1] = cs;
    let n = f.ring().make(c, alloc::vec![c0, c1]).unwrap();
    let d = f.ring().make(c, alloc::vec![d0, d1]).unwrap();
    f.make(c, &n, &d).unwrap()
}

#[test]
fn the_derivation_is_a_derivation_and_t_prime_is_a_prime_t() {
    let (mut c, k) = setup();
    let c = &mut c;
    for a in [
        qx(&k, &[0, 1], &[1]),
        qx(&k, &[0, 0, 1], &[1]),
        qx(&k, &[1], &[0, 1]),
        qx(&k, &[0, 1], &[1, 1]),
    ] {
        let f = field(c, &k, &a);
        // t′ = a′·t.
        let t = f.generator(c).unwrap();
        let da = k.derive(c, &a).unwrap();
        let rate = f.embed(c, da).unwrap();
        assert_eq!(f.derive(c, &t).unwrap(), f.mul(c, &rate, &t).unwrap());
        // On Q(x), D is d/dx.
        let s = qx(&k, &[1, 2, 3], &[1, 0, 1]);
        let (es, ds) = (f.embed(c, s.clone()).unwrap(), k.derive(c, &s).unwrap());
        assert_eq!(f.derive(c, &es).unwrap(), f.embed(c, ds).unwrap());
        // Leibniz and the quotient rule.
        let u = element(
            c,
            &f,
            [
                qx(&k, &[1], &[0, 1]),
                qx(&k, &[2, 1], &[1]),
                qx(&k, &[-1, 1], &[1]),
                qx(&k, &[1], &[1]),
            ],
        );
        let v = element(
            c,
            &f,
            [
                qx(&k, &[0, 3], &[1]),
                qx(&k, &[1], &[1, 1]),
                qx(&k, &[1], &[1]),
                qx(&k, &[0, -2], &[1]),
            ],
        );
        let (du, dv) = (f.derive(c, &u).unwrap(), f.derive(c, &v).unwrap());
        let uv = f.mul(c, &u, &v).unwrap();
        let (left, right) = (f.mul(c, &du, &v).unwrap(), f.mul(c, &u, &dv).unwrap());
        assert_eq!(f.derive(c, &uv).unwrap(), f.add(c, &left, &right).unwrap());
        let quotient = f.exact_divide(c, &u, &v).unwrap();
        let top = f.sub(c, &left, &right).unwrap();
        let bottom = f.mul(c, &v, &v).unwrap();
        assert_eq!(
            f.derive(c, &quotient).unwrap(),
            f.exact_divide(c, &top, &bottom).unwrap()
        );
        // Additivity, and constants differentiate to zero.
        let sum = f.add(c, &u, &v).unwrap();
        assert_eq!(f.derive(c, &sum).unwrap(), f.add(c, &du, &dv).unwrap());
        let seven = f.of_integer(c, &BigInt::from(7)).unwrap();
        assert!(f.is_zero(&f.derive(c, &seven).unwrap()));
    }
}

#[test]
fn the_multivariate_gcd_over_q_x_is_euclids() {
    let (mut c, k) = setup();
    let c = &mut c;
    let ring = PolyRing::new(k.clone(), "t").unwrap();
    let p = |c: &mut Ctx, cs: alloc::vec::Vec<Fraction<Rational>>| ring.make(c, cs).unwrap();
    // g = t + x, then a = g·(t − 1/x), b = g·(x t² + 2).
    let g = p(c, alloc::vec![qx(&k, &[0, 1], &[1]), k.one()]);
    let f1 = p(c, alloc::vec![qx(&k, &[-1], &[0, 1]), k.one()]);
    let f2 = p(c, alloc::vec![qx(&k, &[2], &[1]), k.zero(), qx(&k, &[0, 1], &[1])]);
    let (a, b) = (ring.mul(c, &g, &f1).unwrap(), ring.mul(c, &g, &f2).unwrap());
    let fast = qx_poly_gcd(c, &k, &ring, &a, &b).unwrap();
    assert_eq!(fast, gcd(c, &ring, &a, &b).unwrap());
    assert_eq!(fast, g);
    // Coprime inputs, a zero input, and two zeros.
    let one = qx_poly_gcd(c, &k, &ring, &f1, &f2).unwrap();
    assert_eq!(one, ring.one());
    assert_eq!(
        qx_poly_gcd(c, &k, &ring, &ring.zero(), &a).unwrap(),
        monic(c, &ring, &a).unwrap()
    );
    assert!(qx_poly_gcd(c, &k, &ring, &ring.zero(), &ring.zero()).unwrap().is_zero());
}

#[test]
fn powers_and_fractions_are_canonical() {
    let (mut c, k) = setup();
    let c = &mut c;
    let f = field(c, &k, &qx(&k, &[0, 1], &[1]));
    let t = f.generator(c).unwrap();
    let inverse = f.power(c, &t, &BigInt::from(-2)).unwrap();
    let square = f.power(c, &t, &BigInt::from(2)).unwrap();
    assert_eq!(f.mul(c, &inverse, &square).unwrap(), f.one());
    assert_eq!(f.power(c, &t, &BigInt::ZERO).unwrap(), f.one());
    // (2t + 2) / (2t² − 2) = 1 / (t − 1), with a monic denominator.
    let n = f
        .ring()
        .make(c, alloc::vec![qx(&k, &[2], &[1]), qx(&k, &[2], &[1])])
        .unwrap();
    let d = f
        .ring()
        .make(c, alloc::vec![qx(&k, &[-2], &[1]), k.zero(), qx(&k, &[2], &[1])])
        .unwrap();
    let reduced = f.make(c, &n, &d).unwrap();
    assert_eq!(reduced.numerator(), &f.ring().one());
    assert_eq!(
        reduced.denominator(),
        &f.ring().make(c, alloc::vec![qx(&k, &[-1], &[1]), k.one()]).unwrap()
    );
    assert_eq!(f.make(c, &n, &f.ring().zero()).unwrap_err().code, Code::DivisionByZero);
}
