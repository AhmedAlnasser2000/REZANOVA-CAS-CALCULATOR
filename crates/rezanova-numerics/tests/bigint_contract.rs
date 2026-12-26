// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What our proofs assume about `rezanova-bigint` (A1 to A6; n1-spec.md §5), tested here with 64-bit and with 32-bit
//! digits, against machine integers. The `facts` cases of `rezanova-numerics-check`'s golden files test
//! large numbers, in WebAssembly too, against Python's integers. A test is not a proof: each assumption goes when its
//! proof arrives.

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

/// A2: `bit_len` is the number of bits of the absolute value, and 0 for zero. It is k + 1 at 2^k, and k just below.
#[test]
fn a2_bit_len_is_the_number_of_bits() {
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

/// Numbers around zero, around each power of two that ends a digit, and with long runs of zeros and ones.
fn edges() -> Vec<i64> {
    let mut edges = vec![0, 1, 2, 3, 5, 6, 7, 10, i64::MAX, i64::MAX - 1, 0x5555_5555_5555_5555];
    for k in [31, 32, 33, 48, 62] {
        edges.extend([(1 << k) - 1, 1 << k, (1 << k) + 1, 3 << (k - 2)]);
    }
    let negative: Vec<i64> = edges.iter().map(|x| -x).collect();
    edges.extend(negative);
    edges.push(i64::MIN);
    edges
}

fn wide(x: &BigInt) -> i128 {
    x.to_i128().expect("a small number")
}

/// A1: the constants, machine integers and copies. A2: what one number says about itself.
#[test]
fn a1_a2_one_number() {
    assert_eq!((wide(&BigInt::ZERO), wide(&BigInt::ONE)), (0, 1));
    for n in edges() {
        let x = BigInt::from(n);
        let value = i128::from(n);
        assert_eq!((wide(&x), wide(&x.clone())), (value, value), "{n}");
        assert_eq!(x.is_zero(), n == 0, "{n}");
        assert_eq!(x.is_odd(), n % 2 != 0, "{n}");
        assert_eq!(i64::from(x.signum()), n.signum(), "{n}");
        assert_eq!(x.bit_len(), u64::from(64 - n.unsigned_abs().leading_zeros()), "{n}");
        assert_eq!(
            x.trailing_zeros(),
            (n != 0).then(|| u64::from(n.trailing_zeros())),
            "{n}"
        );
        assert_eq!(wide(&-&x), -value, "{n}");
    }
}

/// A4: both shifts, and that the right one rounds down.
#[test]
fn a4_shifts() {
    for n in edges() {
        let (x, value) = (BigInt::from(n), i128::from(n));
        for k in 0..=63_u32 {
            assert_eq!(wide(&x.shl(u64::from(k))), value << k, "{n} << {k}");
        }
        for k in 0..=127_u32 {
            assert_eq!(wide(&x.shr_floor(u64::from(k))), value >> k, "{n} >> {k}");
        }
        assert_eq!(
            wide(&x.shr_floor(u64::MAX)),
            if n < 0 { -1 } else { 0 },
            "{n} >> u64::MAX"
        );
    }
}

/// A3: equality and order. A5: sums and differences. A6: products and division.
#[test]
fn a3_a5_a6_two_numbers() {
    for n in edges() {
        for m in edges() {
            let (x, y) = (BigInt::from(n), BigInt::from(m));
            let (a, b) = (i128::from(n), i128::from(m));
            assert_eq!((x == y, x.cmp(&y)), (n == m, n.cmp(&m)), "{n} and {m}");
            assert_eq!((wide(&(&x + &y)), wide(&(&x - &y))), (a + b, a - b), "{n} ± {m}");
            assert_eq!(wide(&(&x * &y)), a * b, "{n} * {m}");
            let division = x.checked_div_rem_trunc(&y).map(|(q, r)| (wide(&q), wide(&r)));
            assert_eq!(division, (m != 0).then(|| (a / b, a % b)), "{n} / {m}");
            // The exact a/b lies beyond q on the side of what is left, divided by b.
            let side = x.checked_div_trunc_cmp(&y).map(|(q, side)| (wide(&q), side));
            let exact = (m != 0).then(|| (a / b, (a % b * b.signum()).cmp(&0)));
            assert_eq!(side, exact, "{n} / {m}");
        }
    }
}
