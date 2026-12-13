// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! GCD, extended GCD, modular inverse, roots, perfect powers and modular exponentiation.

mod common;

use common::{Mix, big, random_int, random_nonzero, with_bits};
use rezanova_bigint::{BigInt, MontgomeryCtx};

/// Plain Euclid as an independent reference.
fn euclid(a: &BigInt, b: &BigInt) -> BigInt {
    let (mut u, mut v) = (a.abs(), b.abs());
    while !v.is_zero() {
        let r = &u % &v;
        u = v;
        v = r;
    }
    u
}

#[test]
fn gcd_matches_euclid_and_divides() {
    let mut g = Mix::new(21);
    for i in 0..6_000 {
        let common = random_int(&mut g, if i % 4 == 0 { 300 } else { 40 });
        let a = &random_int(&mut g, 900) * &common;
        let b = &random_int(&mut g, 900) * &common;
        let d = a.gcd(&b);
        assert_eq!(d, euclid(&a, &b), "gcd({a}, {b})");
        assert!(!d.is_negative());
        if !d.is_zero() {
            assert!((&a % &d).is_zero() && (&b % &d).is_zero());
        }
    }
    assert_eq!(BigInt::ZERO.gcd(&BigInt::ZERO), BigInt::ZERO);
    assert_eq!(BigInt::ZERO.gcd(&BigInt::from(-7)), BigInt::from(7));
}

#[test]
fn lehmer_on_similar_sizes() {
    // Consecutive Fibonacci numbers maximize Euclid's steps; their gcd is 1.
    let (mut a, mut b) = (BigInt::ONE, BigInt::ONE);
    for _ in 0..3000 {
        let c = &a + &b;
        a = b;
        b = c;
    }
    assert_eq!(a.gcd(&b), BigInt::ONE);
    let k = big("1234567890123456789012345678901234567890");
    assert_eq!((&a * &k).gcd(&(&b * &k)), k);
}

#[test]
fn extended_gcd_bezout() {
    let mut g = Mix::new(22);
    for _ in 0..6_000 {
        let a = random_int(&mut g, 600);
        let b = random_int(&mut g, 600);
        let (d, s, t) = a.ext_gcd(&b);
        assert_eq!(d, a.gcd(&b));
        assert_eq!(&(&s * &a) + &(&t * &b), d, "Bezout for {a}, {b}");
        if !a.is_zero() && !b.is_zero() {
            assert!(
                s.abs() <= b.abs() && t.abs() <= a.abs(),
                "cofactors stay below the operands"
            );
        }
    }
}

#[test]
fn modular_inverse() {
    let mut g = Mix::new(23);
    for _ in 0..4_000 {
        let m = random_nonzero(&mut g, 500).abs();
        let a = random_int(&mut g, 600);
        match a.mod_inverse(&m) {
            Some(inv) => {
                assert!(!inv.is_negative() && inv < m.clone().max(BigInt::ONE));
                assert_eq!((&a * &inv).div_rem_euclid(&m).1, BigInt::ONE.div_rem_euclid(&m).1);
            }
            None => assert!(!a.gcd(&m).is_one()),
        }
    }
    assert_eq!(BigInt::from(6).mod_inverse(&BigInt::from(9)), None, "not invertible");
    assert_eq!(
        BigInt::from(5).mod_inverse(&BigInt::ONE),
        Some(BigInt::ZERO),
        "modulus 1"
    );
    assert_eq!(BigInt::from(5).mod_inverse(&BigInt::ZERO), None);
    assert_eq!(BigInt::from(5).mod_inverse(&BigInt::from(-7)), None);
    assert_eq!(BigInt::from(-3).mod_inverse(&BigInt::from(7)), Some(BigInt::from(2)));
}

#[test]
fn roots_bound_the_value() {
    let mut g = Mix::new(24);
    for i in 0..4_000 {
        let n = random_int(&mut g, if i % 5 == 0 { 2000 } else { 300 }).abs();
        let k = 1 + g.below(12);
        let r = n.nth_root(k).unwrap();
        assert!(r.pow(k) <= n, "{r}^{k} > {n}");
        assert!((&r + &BigInt::ONE).pow(k) > n, "({r}+1)^{k} <= {n}");
        let s = n.isqrt().unwrap();
        assert!(s.square() <= n && (&s + &BigInt::ONE).square() > n);
    }
    assert_eq!(BigInt::from(-4).isqrt(), None);
    assert_eq!(BigInt::from(8).nth_root(0), None);
    assert_eq!(BigInt::from(u64::MAX).isqrt(), Some(BigInt::from(u32::MAX)));
    // Exact powers and their neighbours.
    let r = big("98765432109876543210987");
    for k in 2..8 {
        let p = r.pow(k);
        assert_eq!(p.nth_root(k), Some(r.clone()));
        assert_eq!((&p - &BigInt::ONE).nth_root(k), Some(&r - &BigInt::ONE));
    }
}

#[test]
fn perfect_powers_are_maximal() {
    let mut g = Mix::new(25);
    for _ in 0..600 {
        let bits = 2 + g.below(60);
        let base = with_bits(&mut g, bits);
        let base = if base < BigInt::from(2) { BigInt::from(3) } else { base };
        let e = 1 + g.below(12);
        let n = base.pow(e);
        let (r, k) = n.perfect_power().unwrap();
        assert_eq!(r.pow(k), n);
        // Maximal: the reported root is not itself a perfect power, and e divides k.
        assert_eq!(r.perfect_power().unwrap().1, 1, "{r} is a perfect power");
        assert_eq!(k % e, 0, "{n} = {base}^{e} but found exponent {k}");
    }
    assert_eq!(BigInt::from(1).perfect_power(), None);
    assert_eq!(BigInt::from(4096).perfect_power(), Some((BigInt::from(2), 12)));
    assert_eq!(BigInt::from(72).perfect_power(), Some((BigInt::from(72), 1)));
    assert_eq!(BigInt::from(1u64 << 62).perfect_power(), Some((BigInt::from(2), 62)));
}

/// Square-and-multiply with plain remainders, as the reference.
fn naive_mod_pow(b: &BigInt, e: &BigInt, m: &BigInt) -> BigInt {
    let mut acc = BigInt::ONE.div_rem_euclid(m).1;
    let base = b.div_rem_euclid(m).1;
    for k in (0..e.bit_len()).rev() {
        acc = acc.square().div_rem_euclid(m).1;
        if !e.shr_floor(k).is_even() {
            acc = (&acc * &base).div_rem_euclid(m).1;
        }
    }
    acc
}

#[test]
fn montgomery_matches_plain_exponentiation() {
    let mut g = Mix::new(26);
    for i in 0..1_500 {
        let m = random_nonzero(&mut g, if i % 6 == 0 { 1100 } else { 300 }).abs();
        let b = random_int(&mut g, 400);
        let e = random_int(&mut g, if i % 10 == 0 { 600 } else { 70 }).abs();
        assert_eq!(b.mod_pow(&e, &m), Some(naive_mod_pow(&b, &e, &m)), "{b}^{e} mod {m}");
        if let Some(ctx) = MontgomeryCtx::new(&m) {
            let c = random_int(&mut g, 400);
            assert_eq!(ctx.mod_mul(&b, &c), (&b * &c).div_rem_euclid(&m).1);
        }
    }
    let m = big("1000000007");
    assert_eq!(
        BigInt::from(5).mod_pow(&BigInt::ZERO, &m),
        Some(BigInt::ONE),
        "exponent 0"
    );
    assert_eq!(
        BigInt::from(5).mod_pow(&BigInt::from(3), &BigInt::ONE),
        Some(BigInt::ZERO),
        "modulus 1"
    );
    assert_eq!(BigInt::from(5).mod_pow(&BigInt::from(-1), &m), None);
    assert_eq!(BigInt::from(5).mod_pow(&BigInt::from(3), &BigInt::ZERO), None);
    assert!(MontgomeryCtx::new(&BigInt::from(10)).is_none(), "even modulus");
    assert!(MontgomeryCtx::new(&BigInt::ONE).is_none());
    // Fermat: a^(p−1) ≡ 1 for the prime 2^127 − 1.
    let p = &BigInt::ONE.shl(127) - &BigInt::ONE;
    assert_eq!(BigInt::from(3).mod_pow(&(&p - &BigInt::ONE), &p), Some(BigInt::ONE));
}
