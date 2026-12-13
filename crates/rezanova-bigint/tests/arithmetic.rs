// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Addition, subtraction, multiplication, division and shifts: Rust's own `i128` as an independent oracle where
//! values fit, and algebraic identities everywhere.

mod common;

use common::{Mix, random_int, random_nonzero};
use rezanova_bigint::BigInt;

const CASES: usize = 20_000;

#[test]
fn small_values_match_i128() {
    let mut g = Mix::new(11);
    for _ in 0..CASES {
        let a = random_int(&mut g, 126);
        let b = random_int(&mut g, 126);
        let (x, y) = (a.to_i128().unwrap(), b.to_i128().unwrap());
        if let Some(s) = x.checked_add(y) {
            assert_eq!((&a + &b).to_i128(), Some(s), "{a} + {b}");
        }
        if let Some(d) = x.checked_sub(y) {
            assert_eq!((&a - &b).to_i128(), Some(d), "{a} - {b}");
        }
        if let Some(p) = x.checked_mul(y) {
            assert_eq!((&a * &b).to_i128(), Some(p), "{a} * {b}");
        }
        if y != 0 && !(x == i128::MIN && y == -1) {
            let (q, r) = a.div_rem_trunc(&b);
            assert_eq!((q.to_i128(), r.to_i128()), (Some(x / y), Some(x % y)), "{a} /% {b}");
            let (q, r) = a.div_rem_euclid(&b);
            assert_eq!(
                (q.to_i128(), r.to_i128()),
                (Some(x.div_euclid(y)), Some(x.rem_euclid(y)))
            );
        }
        assert_eq!(a.cmp(&b), x.cmp(&y));
        assert_eq!(a.to_string(), x.to_string());
    }
}

#[test]
fn ring_identities_on_large_values() {
    let mut g = Mix::new(12);
    for _ in 0..CASES / 4 {
        let a = random_int(&mut g, 1500);
        let b = random_int(&mut g, 1500);
        let c = random_int(&mut g, 700);
        assert_eq!(&(&a + &b) - &b, a);
        assert_eq!(&a + &b, &b + &a);
        assert_eq!(&a * &b, &b * &a);
        assert_eq!(&(&a * &b) * &c, &a * &(&b * &c));
        assert_eq!(&a * &(&b + &c), &(&a * &b) + &(&a * &c));
        assert_eq!(a.square(), &a * &a.clone());
        assert_eq!(&a - &a, BigInt::ZERO);
        assert_eq!(&a + &(-&a), BigInt::ZERO);
        assert_eq!(-(-&a), a);
    }
}

fn check_division(a: &BigInt, b: &BigInt) {
    let abs_b = b.abs();
    let (q, r) = a.div_rem_trunc(b);
    assert_eq!(&(&q * b) + &r, *a, "trunc: {a} / {b}");
    assert!(r.abs() < abs_b);
    assert!(
        r.is_zero() || r.is_negative() == a.is_negative(),
        "trunc remainder sign"
    );
    let (q, r) = a.div_rem_floor(b);
    assert_eq!(&(&q * b) + &r, *a, "floor: {a} / {b}");
    assert!(r.abs() < abs_b);
    assert!(
        r.is_zero() || r.is_negative() == b.is_negative(),
        "floor remainder sign"
    );
    let (q, r) = a.div_rem_euclid(b);
    assert_eq!(&(&q * b) + &r, *a, "euclid: {a} / {b}");
    assert!(!r.is_negative() && r < abs_b);
    // Exact division recovers a factor.
    assert_eq!((a * b).div_exact(b).as_ref(), Some(a));
}

#[test]
fn division_identities_all_modes() {
    let mut g = Mix::new(13);
    for i in 0..CASES {
        let a = random_int(&mut g, if i % 10 == 0 { 3000 } else { 600 });
        let b = random_nonzero(&mut g, if i % 3 == 0 { 64 } else { 500 });
        check_division(&a, &b);
    }
}

#[test]
fn unbalanced_operands() {
    let mut g = Mix::new(14);
    for _ in 0..2_000 {
        let long = random_nonzero(&mut g, 4096);
        let short = random_nonzero(&mut g, 70);
        check_division(&long, &short);
        check_division(&short, &long);
        assert_eq!(&(&long * &short) / &short, long);
        assert_eq!(&(&long + &short) - &long, short);
    }
}

#[test]
fn shifts_match_powers_of_two() {
    let mut g = Mix::new(15);
    for _ in 0..5_000 {
        let a = random_int(&mut g, 400);
        let k = g.below(200);
        let p = BigInt::ONE.shl(k);
        assert_eq!(a.shl(k), &a * &p);
        assert_eq!(a.shr_floor(k), a.div_rem_floor(&p).0, "{a} >> {k}");
    }
}

#[test]
fn powers() {
    let mut g = Mix::new(16);
    for _ in 0..500 {
        let a = random_int(&mut g, 120);
        let e = g.below(20);
        let mut expect = BigInt::ONE;
        for _ in 0..e {
            expect = &expect * &a;
        }
        assert_eq!(a.pow(e), expect, "{a}^{e}");
    }
    assert_eq!(BigInt::ZERO.pow(0), BigInt::ONE);
    assert_eq!(BigInt::from(-1).pow(u64::MAX), BigInt::from(-1));
    assert_eq!(BigInt::from(2).pow(200), BigInt::ONE.shl(200));
}

#[test]
fn byte_round_trip_and_word_remainders() {
    let mut g = Mix::new(17);
    for _ in 0..5_000 {
        let a = random_int(&mut g, 300);
        let (neg, bytes) = a.to_le_bytes();
        assert_eq!(BigInt::from_le_bytes(neg, &bytes), a);
        let m = g.next() | 1;
        let m = if g.coin() { m >> g.below(63) } else { m };
        let r = a.rem_euclid_u64(m.max(1)).unwrap();
        assert_eq!(BigInt::from(r), a.div_rem_euclid(&BigInt::from(m.max(1))).1);
    }
    assert_eq!(BigInt::from(5).rem_euclid_u64(0), None);
}
