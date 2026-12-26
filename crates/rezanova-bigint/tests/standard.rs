// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The standard functions of BIGINT9 part B: small arithmetic, the top bits, and conversions.

mod common;

use common::around_the_edges;
use rezanova_bigint::{BigInt, ParseBigIntError, TryFromBigIntError};

#[test]
fn multiples_and_distances() {
    let all = around_the_edges();
    let zero = BigInt::ZERO;
    for a in &all {
        for b in &all {
            let l = a.lcm(b);
            if a.is_zero() || b.is_zero() {
                assert_eq!(l, zero, "lcm({a}, {b})");
            } else {
                assert_eq!(&l * &a.gcd(b), (a * b).abs(), "lcm({a}, {b})");
                assert!(l.is_multiple_of(a) && l.is_multiple_of(b));
            }
            assert_eq!(l, b.lcm(a));
            assert_eq!(a.abs_diff(b), (a - b).abs());
            let product = a * b;
            assert!(product.is_multiple_of(b), "{product} is a multiple of {b}");
            let rest = if b.is_zero() { !a.is_zero() } else { !(a % b).is_zero() };
            assert_eq!(a.is_multiple_of(b), !rest, "{a} by {b}");
            if !b.is_zero() {
                let (floor, r) = a.div_rem_floor(b);
                let up = if r.is_zero() { floor } else { &floor + &BigInt::ONE };
                assert_eq!(a.div_ceil(b), up, "{a} / {b} rounded up");
            }
        }
    }
}

#[test]
#[should_panic(expected = "division by zero")]
fn rounding_up_a_division_by_zero_panics() {
    let _ = BigInt::ONE.div_ceil(&BigInt::ZERO);
}

#[test]
fn the_top_bits() {
    assert_eq!(BigInt::ZERO.top_bits(), (0, false));
    for a in around_the_edges().iter().filter(|a| !a.is_zero()) {
        for extra in [0, 1, 31, 32, 63, 64, 100] {
            for v in [a.shl(extra), &a.shl(extra) + &BigInt::ONE, &a.shl(extra) - &BigInt::ONE] {
                if v.is_zero() {
                    continue;
                }
                let (n, m) = (v.bit_len(), v.abs());
                let (top, below) = v.top_bits();
                let want = if n >= 64 { m.shr_floor(n - 64) } else { m.shl(64 - n) };
                assert_eq!(BigInt::from(top), want, "{v}");
                assert_eq!(below, n > 64 && want.shl(n - 64) != m, "{v}");
            }
        }
    }
}

/// Every integer type, both ways: a value converts exactly when it lies in the type's range.
#[test]
fn integers_of_every_type() {
    let all = around_the_edges();
    macro_rules! both_ways {
        ($($t:ty)*) => { $(
            let (min, max) = (BigInt::from(<$t>::MIN), BigInt::from(<$t>::MAX));
            assert_eq!((min.to_string(), max.to_string()), (<$t>::MIN.to_string(), <$t>::MAX.to_string()));
            let mut fits = [0, 0];
            for a in &all {
                let got = <$t>::try_from(a);
                assert_eq!(got, <$t>::try_from(a.clone()));
                let inside = *a >= min && *a <= max;
                assert_eq!(got.is_ok(), inside, "{a} as {}", stringify!($t));
                match got {
                    Ok(v) => assert_eq!(BigInt::from(v), *a),
                    Err(e) => assert_eq!(e, TryFromBigIntError),
                }
                fits[usize::from(inside)] += 1;
            }
            assert!(fits.iter().all(|&n| n > 0), "{}", stringify!($t));
        )* };
    }
    both_ways!(u8 i8 u16 i16 u32 i32 u64 i64 u128 i128 usize isize);
    assert_eq!((BigInt::from(true), BigInt::from(false)), (BigInt::ONE, BigInt::ZERO));
}

#[test]
fn bytes_in_every_order() {
    for a in &around_the_edges() {
        let (neg, mut le) = a.to_le_bytes();
        let (be_neg, be) = a.to_be_bytes();
        le.reverse();
        assert_eq!((neg, &le), (be_neg, &be));
        assert_eq!(BigInt::from_be_bytes(neg, &be), *a);
        assert_eq!(BigInt::from_be_bytes(neg, &[&[0, 0, 0], &be[..]].concat()), *a);
        let signed = a.to_signed_le_bytes();
        assert_eq!(BigInt::from_signed_le_bytes(&signed), *a, "{a}: {signed:x?}");
        let mut turned = signed.clone();
        turned.reverse();
        assert_eq!(a.to_signed_be_bytes(), turned);
        assert_eq!(BigInt::from_signed_be_bytes(&turned), *a);
        // As long as needed and no longer, and any number of sign bytes may be put on top.
        let sign = if a.is_negative() { 0xff } else { 0 };
        if signed.len() > 1 {
            let shorter = &signed[..signed.len() - 1];
            assert_ne!(
                BigInt::from_signed_le_bytes(shorter),
                *a,
                "{a} needs {} bytes",
                signed.len()
            );
        }
        assert_eq!(BigInt::from_signed_le_bytes(&[&signed[..], &[sign; 5]].concat()), *a);
        if let Some(v) = a.to_i64() {
            assert_eq!(BigInt::from_signed_le_bytes(&v.to_le_bytes()), *a);
            assert_eq!(BigInt::from_signed_be_bytes(&v.to_be_bytes()), *a);
        }
    }
    assert_eq!(BigInt::ZERO.to_signed_le_bytes(), [0]);
    assert_eq!(BigInt::from_signed_le_bytes(&[]), BigInt::ZERO);
}

#[test]
fn giving_back_spare_memory_changes_no_value() {
    for a in &around_the_edges() {
        let mut x = a.shl(5_000);
        x.sub_shl(&(a - &BigInt::ONE), 5_000);
        let want = x.clone();
        x.shrink_to_fit();
        assert_eq!(x, want);
    }
}

#[test]
fn both_errors_are_errors() {
    fn text(e: impl core::error::Error) -> String {
        e.to_string()
    }
    assert_eq!(text(ParseBigIntError::Empty), "no digits");
    assert_eq!(text(TryFromBigIntError), "the integer is out of range for the type");
}
