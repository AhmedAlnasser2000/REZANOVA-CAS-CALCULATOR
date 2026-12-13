// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The classic big-integer pitfalls, asserted one by one. The crafted Knuth add-back and q̂ = B − 1 cases live
//! in the library's own unit tests (`src/nat/div.rs`), where a test-only counter proves the rare paths ran.

mod common;

use common::big;
use rezanova_bigint::BigInt;

#[test]
fn smallest_i64() {
    let min = BigInt::from(i64::MIN);
    let two63 = BigInt::ONE.shl(63);
    assert_eq!(-&min, two63);
    assert_eq!(min.abs(), two63);
    assert_eq!(&min / &BigInt::from(-1), two63);
    assert_eq!(&min % &BigInt::from(-1), BigInt::ZERO);
    assert_eq!(min.div_rem_floor(&BigInt::from(-1)), (two63.clone(), BigInt::ZERO));
    assert_eq!(&min * &BigInt::from(-1), two63);
    assert_eq!(-&two63, min);
    assert_eq!(min.to_i64(), Some(i64::MIN));
    assert_eq!(two63.to_i64(), None);
    assert_eq!(&min - &BigInt::ONE, big("-9223372036854775809"));
    assert_eq!(min.to_string(), "-9223372036854775808");
}

#[test]
fn no_negative_zero_and_canonical_form() {
    let z = &BigInt::from(5) - &BigInt::from(5);
    assert_eq!(z, BigInt::ZERO);
    assert!(!z.is_negative());
    assert_eq!((-&BigInt::ZERO).to_string(), "0");
    let big_z = &big("-123456789012345678901234567890") + &big("123456789012345678901234567890");
    assert_eq!(big_z, BigInt::ZERO);
    assert_eq!(&BigInt::from(-7) * &BigInt::ZERO, BigInt::ZERO);
    assert_eq!(BigInt::ZERO.signum(), 0);
    // A large result that shrinks back must become the inline form again (structural equality).
    let x = &(&BigInt::ONE.shl(200) + &BigInt::from(9)) - &BigInt::ONE.shl(200);
    assert_eq!(x, BigInt::from(9));
    assert_eq!(&BigInt::ONE.shl(300) / &BigInt::ONE.shl(299), BigInt::from(2));
}

#[test]
fn leading_zero_bytes_and_digits() {
    assert_eq!(
        BigInt::from_le_bytes(false, &[5, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        BigInt::from(5)
    );
    assert_eq!(BigInt::from_le_bytes(true, &[0, 0, 0]), BigInt::ZERO);
    assert_eq!(BigInt::from_le_bytes(true, &[]), BigInt::ZERO);
    assert_eq!(BigInt::ZERO.to_le_bytes(), (false, vec![]));
}

#[test]
fn carry_through_every_digit() {
    for bits in [64u64, 128, 1024, 4096] {
        let ones = &BigInt::ONE.shl(bits) - &BigInt::ONE;
        assert_eq!(&ones + &BigInt::ONE, BigInt::ONE.shl(bits));
        assert_eq!(&BigInt::ONE.shl(bits) - &BigInt::ONE, ones);
        // (2^k − 1)² = 2^2k − 2^(k+1) + 1
        let sq = &(&BigInt::ONE.shl(2 * bits) - &BigInt::ONE.shl(bits + 1)) + &BigInt::ONE;
        assert_eq!(ones.square(), sq);
        assert_eq!(&ones * &ones, sq);
    }
}

#[test]
fn divisor_larger_than_dividend_and_single_digit_boundary() {
    let a = big("123456789");
    let b = big("98765432109876543210987654321");
    assert_eq!(a.div_rem_trunc(&b), (BigInt::ZERO, a.clone()));
    assert_eq!((-&a).div_rem_floor(&b), (BigInt::from(-1), &b - &a));
    // Divisors just below and just above one and two digits (32 or 64 bits).
    for bits in [31u64, 32, 33, 63, 64, 65, 127, 128, 129] {
        let d = &BigInt::ONE.shl(bits) - &BigInt::from(3);
        let n = &(&d * &big("1000000000000000000000000000057")) + &BigInt::from(17);
        assert_eq!(
            n.div_rem_trunc(&d),
            (big("1000000000000000000000000000057"), BigInt::from(17))
        );
    }
}

#[test]
fn checked_division_by_zero() {
    assert_eq!(BigInt::from(3).checked_div_rem_trunc(&BigInt::ZERO), None);
    assert_eq!(BigInt::from(3).checked_div_rem_floor(&BigInt::ZERO), None);
    assert_eq!(BigInt::from(3).checked_div_rem_euclid(&BigInt::ZERO), None);
    assert_eq!(BigInt::from(3).div_exact(&BigInt::ZERO), None);
    assert_eq!(BigInt::from(7).div_exact(&BigInt::from(2)), None, "not exact");
}

#[test]
#[should_panic(expected = "division by zero")]
fn operator_division_by_zero_panics() {
    let _ = &BigInt::from(1) / &BigInt::ZERO;
}

#[test]
fn conversions_at_boundaries() {
    assert_eq!(BigInt::from(u64::MAX).to_u64(), Some(u64::MAX));
    assert_eq!((&BigInt::from(u64::MAX) + &BigInt::ONE).to_u64(), None);
    assert_eq!(BigInt::from(-1).to_u64(), None);
    assert_eq!(BigInt::from(i128::MIN).to_i128(), Some(i128::MIN));
    assert_eq!(BigInt::from(u128::MAX).to_u128(), Some(u128::MAX));
    assert_eq!(BigInt::from(u128::MAX).to_i128(), None);
    assert_eq!((-&BigInt::from(i128::MIN)).to_i128(), None);
}
