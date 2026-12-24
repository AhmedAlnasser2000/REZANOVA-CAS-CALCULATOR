// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What our proofs assume about `rezanova-bigint` (assumption A1 and on, n0-spec.md §4), tested here with 64-bit and
//! with 32-bit digits. The `bits` cases of `rezanova-numerics-check`'s golden files test the same in WebAssembly. A test
//! is not a proof: each assumption goes when its proof arrives.

use rezanova_bigint::BigInt;

/// 2^k for k = 0, 1, 2, … in decimal digits, lowest first, by schoolbook doubling: no `rezanova-bigint` in it.
fn powers_of_two() -> impl Iterator<Item = Vec<u8>> {
    std::iter::successors(Some(vec![1_u8]), |digits| {
        let mut carry = 0;
        let mut doubled: Vec<u8> = digits
            .iter()
            .map(|d| {
                let sum = 2 * d + carry;
                carry = sum / 10;
                sum % 10
            })
            .collect();
        if carry > 0 {
            doubled.push(carry);
        }
        Some(doubled)
    })
}

fn integer(sign: &str, digits: &[u8]) -> BigInt {
    let text: String = digits.iter().rev().map(|d| char::from(b'0' + d)).collect();
    BigInt::from_str_decimal(&format!("{sign}{text}")).unwrap()
}

/// A1: `bit_len` is the number of bits of the absolute value, and 0 for zero. It is k + 1 at 2^k, and k just below.
#[test]
fn a1_bit_len_is_the_number_of_bits() {
    assert_eq!(BigInt::from_str_decimal("0").unwrap().bit_len(), 0);
    for (k, power) in (0_u64..).zip(powers_of_two().take(1_100)) {
        // A power of two never ends in 0, so one less changes only the last digit.
        let mut below = power.clone();
        below[0] -= 1;
        for sign in ["", "-"] {
            assert_eq!(integer(sign, &power).bit_len(), k + 1, "{sign}2^{k}");
            assert_eq!(integer(sign, &below).bit_len(), k, "{sign}(2^{k} - 1)");
        }
    }
}
