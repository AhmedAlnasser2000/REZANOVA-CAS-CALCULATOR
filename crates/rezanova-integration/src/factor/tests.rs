// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;

fn setup() -> (Ctx, PolyRing<RationalField>) {
    (
        Ctx::new(Limits {
            work: 1 << 44,
            allocation: 1 << 44,
        }),
        PolyRing::new(RationalField, "x").unwrap(),
    )
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, v: &[i64]) -> Poly<Rational> {
    r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
        .unwrap()
}

fn reconstruct(c: &mut Ctx, r: &PolyRing<RationalField>, f: &Factorization) -> Poly<Rational> {
    let mut out = r.constant(c, f.unit.clone()).unwrap();
    for (g, m) in &f.factors {
        let gm = r.power(c, g, *m).unwrap();
        out = r.mul(c, &out, &gm).unwrap();
    }
    out
}

fn check(c: &mut Ctx, r: &PolyRing<RationalField>, input: &Poly<Rational>, expected: &[(&[i64], u64)]) {
    let f = factor_rational(c, r, input).unwrap().unwrap();
    assert_eq!(reconstruct(c, r, &f), *input);
    let mut want: Vec<(Poly<Rational>, u64)> = expected.iter().map(|(v, m)| (p(c, r, v), *m)).collect();
    let mut got = f.factors.clone();
    let key = |x: &(Poly<Rational>, u64)| (x.1, x.0.degree(), alloc::format!("{:?}", x.0));
    want.sort_by_key(key);
    got.sort_by_key(key);
    assert_eq!(got, want);
}

#[test]
fn classic_factorizations() {
    let (mut c, r) = setup();
    let c = &mut c;
    // x^4 − 1 = (x − 1)(x + 1)(x^2 + 1).
    let f = p(c, &r, &[-1, 0, 0, 0, 1]);
    check(c, &r, &f, &[(&[-1, 1], 1), (&[1, 1], 1), (&[1, 0, 1], 1)]);
    // 2x^3 − 2x^2 − 4x... = 2(x − 2)(x + 1)x after the scalar.
    let g = p(c, &r, &[0, -4, -2, 2]);
    check(c, &r, &g, &[(&[0, 1], 1), (&[-2, 1], 1), (&[1, 1], 1)]);
    // x^4 + 1 is irreducible over Q but splits modulo every prime.
    let h = p(c, &r, &[1, 0, 0, 0, 1]);
    check(c, &r, &h, &[(&[1, 0, 0, 0, 1], 1)]);
    // (x^2 − 2)^2 (x − 3)^3.
    let a = p(c, &r, &[-2, 0, 1]);
    let b = p(c, &r, &[-3, 1]);
    let (a2, b3) = (r.power(c, &a, 2).unwrap(), r.power(c, &b, 3).unwrap());
    let m = r.mul(c, &a2, &b3).unwrap();
    check(c, &r, &m, &[(&[-2, 0, 1], 2), (&[-3, 1], 3)]);
    // x^7 − x − 1 (the TypeScript cap case) is irreducible.
    let t = p(c, &r, &[-1, -1, 0, 0, 0, 0, 0, 1]);
    check(c, &r, &t, &[(&[-1, -1, 0, 0, 0, 0, 0, 1], 1)]);
    assert_eq!(factor_rational(c, &r, &r.zero()).unwrap(), None);
}

#[test]
fn non_monic_and_rational_coefficients() {
    let (mut c, r) = setup();
    let c = &mut c;
    // (6x^2 + 5x + 1)/4 = (3/2)(x + 1/2)(x + 1/3).
    let q = |c: &mut Ctx, n: i64, d: i64| Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap();
    let cs = [q(c, 1, 4), q(c, 5, 4), q(c, 3, 2)];
    let f = r.make(c, cs.into()).unwrap();
    let got = factor_rational(c, &r, &f).unwrap().unwrap();
    assert_eq!(got.unit, q(c, 3, 2));
    assert_eq!(reconstruct(c, &r, &got), f);
    assert_eq!(got.factors.len(), 2);
}

#[test]
fn seeded_products_factor_completely() {
    let (mut c, r) = setup();
    let c = &mut c;
    let mut seed: u64 = 20_261_203;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % (1 << 32);
        seed
    };
    for _ in 0..10 {
        let mut f = r.one();
        let mut parts = 0;
        for _ in 0..3 {
            let degree = 1 + (next() % 3) as usize;
            let mut cs: Vec<i64> = (0..degree).map(|_| (next() % 11) as i64 - 5).collect();
            cs.push(1 + (next() % 3) as i64);
            let g = p(c, &r, &cs);
            f = r.mul(c, &f, &g).unwrap();
            parts += 1;
        }
        let got = factor_rational(c, &r, &f).unwrap().unwrap();
        assert_eq!(reconstruct(c, &r, &got), f);
        // Each factor is irreducible: refactoring it gives itself.
        for (g, _) in &got.factors {
            let again = factor_rational(c, &r, g).unwrap().unwrap();
            assert_eq!(again.factors, [(g.clone(), 1)]);
        }
        assert!(got.factors.iter().map(|(_, m)| *m as usize).sum::<usize>() >= parts.min(1));
    }
}
