// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The short cuts for trivial operands (BIGINT9 part A) against the general path without any short cut, which every
//! operand can take. `old_gcd_u64` is the gcd of two words as it was before them; `old_gcd` ends in the new one.

use alloc::vec::Vec;

use crate::gcd::{GcdTier, gcd_mag, gcd_u64};
use crate::nat;
use crate::repr::BigInt;

/// `±a ± b` on magnitudes, for any operands.
fn old_sum(a: &BigInt, b: &BigInt, flip: bool) -> BigInt {
    let ((an, am), (bn, bm)) = (a.parts(), b.parts());
    let (x, y, bn) = (am.slice(), bm.slice(), bn != flip);
    if an == bn {
        BigInt::from_parts(an, nat::add::add(x, y))
    } else if nat::cmp(x, y).is_ge() {
        BigInt::from_parts(an, nat::add::sub(x, y))
    } else {
        BigInt::from_parts(bn, nat::add::sub(y, x))
    }
}

fn old_product(a: &BigInt, b: &BigInt) -> BigInt {
    let ((an, am), (bn, bm)) = (a.parts(), b.parts());
    BigInt::from_parts(an != bn, nat::mul::mul(am.slice(), bm.slice()))
}

fn old_division(a: &BigInt, b: &BigInt) -> Option<(BigInt, BigInt)> {
    if b.is_zero() {
        return None;
    }
    let ((an, am), (bn, bm)) = (a.parts(), b.parts());
    let (q, r) = nat::div::div_rem(am.slice(), bm.slice());
    Some((BigInt::from_parts(an != bn, q), BigInt::from_parts(an, r)))
}

fn old_gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let ((_, am), (_, bm)) = (a.parts(), b.parts());
    BigInt::from_parts(false, gcd_mag(GcdTier::Lehmer, am.slice(), bm.slice(), false))
}

fn old_left_shift(a: &BigInt, bits: u64) -> BigInt {
    let (neg, mag) = a.parts();
    BigInt::from_parts(neg, nat::shift::shl(mag.slice(), bits))
}

fn old_right_shift(a: &BigInt, bits: u64) -> BigInt {
    let (neg, mag) = a.parts();
    let q = nat::shift::shr(mag.slice(), bits);
    let up = neg && nat::shift::low_bits_nonzero(mag.slice(), bits);
    BigInt::from_parts(neg, if up { nat::add::add_limb(&q, 1) } else { q })
}

/// The gcd of two words until 2026-12-24.
fn old_gcd_u64(mut a: u64, mut b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            core::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            return a << shift;
        }
    }
}

/// SplitMix64.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let z = (*state ^ (*state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Around every place where a short cut begins or ends, with both signs, and some long numbers.
fn operands() -> Vec<BigInt> {
    let mut all = Vec::new();
    for k in [0, 1, 2, 8, 30, 31, 32, 33, 61, 62, 63, 64, 65, 95, 96, 127, 128, 200] {
        for d in [-1, 0, 1] {
            let v = &BigInt::ONE.shl(k) + &BigInt::from(d);
            all.push(-&v);
            all.push(v);
        }
    }
    let mut state = 9;
    for words in [1, 1, 1, 2, 3, 5] {
        for _ in 0..3 {
            let bytes: Vec<u8> = (0..words).flat_map(|_| next(&mut state).to_le_bytes()).collect();
            all.push(BigInt::from_le_bytes(next(&mut state).is_multiple_of(2), &bytes));
        }
    }
    all
}

#[test]
fn every_operation_gives_what_it_gave_before() {
    let all = operands();
    for a in &all {
        for b in &all {
            assert_eq!(a + b, old_sum(a, b, false), "{a} + {b}");
            assert_eq!(a - b, old_sum(a, b, true), "{a} - {b}");
            assert_eq!(a * b, old_product(a, b), "{a} * {b}");
            assert_eq!(a.checked_div_rem_trunc(b), old_division(a, b), "{a} / {b}");
            assert_eq!(a.gcd(b), old_gcd(a, b), "gcd({a}, {b})");
        }
        assert_eq!(a.square(), old_product(a, a), "{a} squared");
        assert_eq!(a - a, BigInt::ZERO);
        for bits in (0..140).chain([1 << 20]) {
            assert_eq!(a.shl(bits), old_left_shift(a, bits), "{a} << {bits}");
        }
        for bits in (0..260).chain([1 << 20, 1 << 37, u64::MAX]) {
            assert_eq!(a.shr_floor(bits), old_right_shift(a, bits), "{a} >> {bits}");
        }
        let lowest_bit = nat::bit(a.parts().1.slice(), 0);
        assert_eq!((a.is_even(), a.is_odd()), (!lowest_bit, lowest_bit), "{a}");
    }
}

/// Products of two words around the length where one word no longer holds them.
#[test]
fn products_at_the_edge_of_one_word() {
    let mut state = 4;
    let mut fits = [0, 0];
    for a_bits in 1..=63_i32 {
        for b_bits in (62 - a_bits).max(1)..=(65 - a_bits).clamp(1, 63) {
            for _ in 0..20 {
                let mut word = |bits: i32| (next(&mut state) >> (64 - bits)) | 1 << (bits - 1);
                let (a, b) = (word(a_bits) as i64, word(b_bits) as i64);
                for (a, b) in [(a, b), (-a, b), (a, -b), (-a, -b), (a, i64::MIN), (i64::MIN, b)] {
                    let want = i128::from(a) * i128::from(b);
                    assert_eq!(&BigInt::from(a) * &BigInt::from(b), BigInt::from(want), "{a} * {b}");
                    fits[usize::from(i64::try_from(want).is_ok())] += 1;
                }
            }
        }
    }
    assert!(fits.iter().all(|&n| n > 1_000), "{fits:?}");
}

#[test]
fn the_gcd_of_two_words() {
    for a in 0..600 {
        for b in 0..600 {
            assert_eq!(gcd_u64(a, b), old_gcd_u64(a, b), "{a}, {b}");
        }
    }
    let mut state = 5;
    for a_bits in 1..=64 {
        for b_bits in 1..=64 {
            let mut word = |bits: u32| (next(&mut state) >> (64 - bits)) | 1 << (bits - 1);
            for _ in 0..8 {
                let (a, b) = (word(a_bits), word(b_bits));
                assert_eq!(gcd_u64(a, b), old_gcd_u64(a, b), "{a}, {b}");
                // A common factor, and one number that divides the other.
                let (a, b) = (a >> (a_bits / 2), b >> (b_bits / 2));
                let c = word(a_bits.min(b_bits).div_ceil(2)).max(1);
                let (x, y) = (a.wrapping_mul(c), b.wrapping_mul(c));
                assert_eq!(gcd_u64(x, y), old_gcd_u64(x, y), "{x}, {y}");
                assert_eq!(gcd_u64(c, x), old_gcd_u64(c, x), "{c}, {x}");
            }
        }
    }
    for k in 0..64 {
        for d in 0..64 {
            assert_eq!(gcd_u64(1 << k, 1 << d), 1 << k.min(d));
            assert_eq!(gcd_u64(u64::MAX, 1 << d), 1);
        }
    }
}
