// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Bit operations, hashing and random numbers (BIGINT9 part B).

mod common;

use core::hash::{Hash, Hasher};
use std::collections::HashSet;

use common::{Mix, around_the_edges};
use rezanova_bigint::BigInt;

/// The low `n` bits of the endless two's complement of `a`, lowest first, by division alone.
fn plain_bits(a: &BigInt, n: u64) -> Vec<bool> {
    let two = BigInt::from(2);
    let mut x = a.clone();
    let mut out = Vec::new();
    for _ in 0..n {
        let (half, bit) = x.div_rem_floor(&two);
        out.push(!bit.is_zero());
        x = half;
    }
    out
}

/// The value of bits, lowest first, whose last one goes on for ever.
fn value(bits: &[bool]) -> BigInt {
    let bytes: Vec<u8> = bits
        .chunks(8)
        .map(|c| c.iter().enumerate().map(|(i, &b)| u8::from(b) << i).sum())
        .collect();
    let v = BigInt::from_le_bytes(false, &bytes);
    if bits[bits.len() - 1] {
        &v - &BigInt::ONE.shl(bits.len() as u64)
    } else {
        v
    }
}

#[test]
fn and_or_xor_not_as_on_endless_twos_complement() {
    let all = around_the_edges();
    let n = all.iter().map(BigInt::bit_len).max().unwrap() + 2;
    let bits: Vec<Vec<bool>> = all.iter().map(|a| plain_bits(a, n)).collect();
    for (a, x) in all.iter().zip(&bits) {
        let not = -a - BigInt::ONE;
        assert_eq!(!a, not);
        assert_eq!(!a.clone(), not);
        for (b, y) in all.iter().zip(&bits) {
            // As many bits as show the sign of both.
            let n = a.bit_len().max(b.bit_len()) as usize + 2;
            let (x, y) = (&x[..n], &y[..n]);
            macro_rules! same {
                ($op:tt $assign:tt $bit:expr) => {{
                    let bit: fn(bool, bool) -> bool = $bit;
                    let want = value(&x.iter().zip(y).map(|(&x, &y)| bit(x, y)).collect::<Vec<_>>());
                    assert_eq!(a $op b, want, "{a} {} {b}", stringify!($op));
                    assert_eq!(a.clone() $op b.clone(), want);
                    let mut z = a.clone();
                    z $assign b;
                    assert_eq!(z, want);
                }};
            }
            same!(& &= |x, y| x & y);
            same!(| |= |x, y| x | y);
            same!(^ ^= |x, y| x ^ y);
        }
    }
}

#[test]
fn single_bits_and_low_bits() {
    for a in &around_the_edges() {
        let n = a.bit_len() + 70;
        let bits = plain_bits(a, n);
        for k in 0..n {
            assert_eq!(a.bit(k), bits[k as usize], "bit {k} of {a}");
            let low = a.low_bits(k);
            assert_eq!(
                low,
                a.checked_rem_euclid(&BigInt::ONE.shl(k)).unwrap(),
                "{k} low bits of {a}"
            );
            for on in [false, true] {
                let mut x = a.clone();
                x.set_bit(k, on);
                let bit = BigInt::ONE.shl(k);
                let want = match (bits[k as usize], on) {
                    (false, true) => a + &bit,
                    (true, false) => a - &bit,
                    _ => a.clone(),
                };
                assert_eq!(x, want, "bit {k} of {a} set to {on}");
            }
        }
        assert_eq!(a.bit(u64::MAX), a.is_negative());
        let ones = bits.iter().filter(|&&b| b).count() as u64;
        assert_eq!(a.count_ones(), if a.is_negative() { None } else { Some(ones) }, "{a}");
        assert_eq!(a.is_power_of_two(), a.is_positive() && ones == 1, "{a}");
    }
}

#[test]
fn shift_operators() {
    for a in &around_the_edges() {
        for k in [0_u32, 1, 31, 32, 64, 100] {
            let (up, down) = (a.shl(u64::from(k)), a.shr_floor(u64::from(k)));
            assert_eq!(
                (a << k, a.clone() << u64::from(k), a << k as usize),
                (up.clone(), up.clone(), up.clone())
            );
            assert_eq!(
                (a >> k, a.clone() >> u64::from(k), a >> k as i32),
                (down.clone(), down.clone(), down.clone())
            );
            let (mut x, mut y) = (a.clone(), a.clone());
            x <<= k;
            y >>= k;
            assert_eq!((x, y), (up, down));
        }
    }
    assert_eq!(&BigInt::from(-3) >> 1, BigInt::from(-2), "rounded down");
    assert_eq!(BigInt::from(3) << 2, BigInt::from(12));
}

#[test]
#[should_panic(expected = "a shift by a negative number")]
fn a_negative_shift_panics() {
    let _ = BigInt::ONE << -1;
}

#[test]
#[should_panic(expected = "a shift by a negative number")]
fn a_negative_shift_to_the_right_panics() {
    let _ = BigInt::from(100) >> -1;
}

/// Writes down what a value tells a hasher.
#[derive(Default)]
struct Told(Vec<u64>);

impl Hasher for Told {
    fn finish(&self) -> u64 {
        0
    }
    fn write(&mut self, bytes: &[u8]) {
        self.0.extend(bytes.iter().map(|&b| u64::from(b)));
    }
    fn write_u8(&mut self, v: u8) {
        self.0.push(u64::from(v));
    }
    fn write_u64(&mut self, v: u64) {
        self.0.push(v);
    }
}

/// Fixed for good: the sign, the number of 64-bit words, and the words, lowest first. The same with either digit size.
#[test]
fn a_hash_sees_the_sign_and_64_bit_words() {
    let told = |v: &BigInt| {
        let mut h = Told::default();
        v.hash(&mut h);
        h.0
    };
    assert_eq!(told(&BigInt::ZERO), [0, 0]);
    assert_eq!(told(&BigInt::from(7)), [0, 1, 7]);
    assert_eq!(told(&BigInt::from(-7)), [1, 1, 7]);
    assert_eq!(told(&BigInt::from(i64::MIN)), [1, 1, 1 << 63]);
    assert_eq!(told(&BigInt::ONE.shl(64)), [0, 2, 0, 1]);
    assert_eq!(told(&-(&BigInt::ONE.shl(100) + &BigInt::from(5))), [1, 2, 5, 1 << 36]);
    let all = around_the_edges();
    let different: HashSet<&BigInt> = all.iter().collect();
    let mut sorted = all.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(different.len(), sorted.len());
    assert!(
        all.iter()
            .all(|a| different.contains(&(&(a + &BigInt::ONE) - &BigInt::ONE)))
    );
}

/// Fixed for good: which words are taken, and what becomes of them.
#[test]
fn random_numbers_take_the_lowest_word_first() {
    let words = [0x0123_4567_89ab_cdef, u64::MAX, 0xfedc_ba98_7654_3210, 3];
    let take = |bits: u64| {
        let mut taken = 0;
        let v = BigInt::random_bits(bits, || {
            taken += 1;
            words[taken - 1]
        });
        (v, taken)
    };
    assert_eq!(take(0), (BigInt::ZERO, 0));
    assert_eq!(take(1), (BigInt::ONE, 1));
    assert_eq!(take(64), (BigInt::from(words[0]), 1));
    assert_eq!(take(68), (&BigInt::from(15).shl(64) + &BigInt::from(words[0]), 2));
    assert_eq!(
        take(128),
        (&BigInt::from(u64::MAX).shl(64) + &BigInt::from(words[0]), 2)
    );
    // Too large twice, then below the bound: 5 needs 3 bits.
    let mut given = [7, 0xffff_fff5, 0x1002].into_iter();
    assert_eq!(
        BigInt::random_below(&BigInt::from(5), || given.next().unwrap()),
        Some(BigInt::from(2))
    );
    assert_eq!(given.next(), None);
    // A power of two never draws again, and 1 needs no word at all.
    let mut given = [u64::MAX].into_iter();
    assert_eq!(
        BigInt::random_below(&BigInt::from(8), || given.next().unwrap()),
        Some(BigInt::from(7))
    );
    assert_eq!(
        BigInt::random_below(&BigInt::ONE, || unreachable!()),
        Some(BigInt::ZERO)
    );
    for bound in [0, -1, -100] {
        assert_eq!(BigInt::random_below(&BigInt::from(bound), || unreachable!()), None);
    }
}

#[test]
fn random_numbers_are_spread_evenly() {
    let r = &mut Mix::new(1);
    let mut seen = [0; 11];
    for _ in 0..11_000 {
        let v = BigInt::random_below(&BigInt::from(11), || r.next()).unwrap();
        seen[usize::try_from(v).unwrap()] += 1;
    }
    assert!(seen.iter().all(|&n| (850..1_150).contains(&n)), "{seen:?}");
    let bound = &BigInt::ONE.shl(200) + &BigInt::from(12_345);
    for _ in 0..200 {
        let v = BigInt::random_below(&bound, || r.next()).unwrap();
        assert!(!v.is_negative() && v < bound);
    }
}
