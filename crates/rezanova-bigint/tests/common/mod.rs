// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Test support: a fixed-seed generator (SplitMix64) and value shapes aimed at digit boundaries.
//! Our own code; no outside test crates.

#![allow(dead_code)]

use rezanova_bigint::BigInt;

/// SplitMix64 (Steele, Lea and Flood, 2014), fixed seeds only.
pub struct Mix(u64);

impl Mix {
    pub fn new(seed: u64) -> Self {
        Mix(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    pub fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

/// Bit lengths concentrated at word and digit boundaries.
const BOUNDARY_BITS: [u64; 22] = [
    0, 1, 2, 7, 31, 32, 33, 52, 53, 54, 62, 63, 64, 65, 95, 96, 97, 127, 128, 129, 191, 192,
];

/// A value with exactly `bits` bits in one of several shapes.
pub fn with_bits(g: &mut Mix, bits: u64) -> BigInt {
    if bits == 0 {
        return BigInt::ZERO;
    }
    match g.below(6) {
        // 2^(bits−1)
        0 => BigInt::ONE.shl(bits - 1),
        // all ones
        1 => &BigInt::ONE.shl(bits) - &BigInt::ONE,
        // 2^(bits−1) + 1
        2 if bits > 1 => &BigInt::ONE.shl(bits - 1) + &BigInt::ONE,
        // sparse: top bit plus a few random bits
        3 => {
            let mut v = BigInt::ONE.shl(bits - 1);
            for _ in 0..3 {
                v = &v + &BigInt::ONE.shl(g.below(bits));
            }
            if v.bit_len() > bits {
                BigInt::ONE.shl(bits - 1)
            } else {
                v
            }
        }
        _ => {
            let nbytes = bits.div_ceil(8) as usize;
            let mut bytes: Vec<u8> = (0..nbytes).map(|_| g.next() as u8).collect();
            let top_bits = bits - 8 * (nbytes as u64 - 1);
            let last = bytes.last_mut().unwrap();
            *last &= ((1u16 << top_bits) - 1) as u8;
            *last |= 1 << (top_bits - 1);
            BigInt::from_le_bytes(false, &bytes)
        }
    }
}

/// A random bit length: boundaries, small, medium, and occasionally large.
pub fn random_bits(g: &mut Mix, max: u64) -> u64 {
    match g.below(4) {
        0 => BOUNDARY_BITS[g.below(BOUNDARY_BITS.len() as u64) as usize].min(max),
        1 => g.below(130.min(max) + 1),
        2 => g.below(max + 1),
        _ => {
            // a multiple of 32 or 64, ± 1
            let k = g.below(max / 32 + 1) * 32;
            (k + g.below(3)).saturating_sub(1).min(max)
        }
    }
}

/// A random signed value up to `max` bits.
pub fn random_int(g: &mut Mix, max: u64) -> BigInt {
    let bits = random_bits(g, max);
    let v = with_bits(g, bits);
    if g.coin() { -v } else { v }
}

/// A random nonzero signed value up to `max` bits.
pub fn random_nonzero(g: &mut Mix, max: u64) -> BigInt {
    loop {
        let v = random_int(g, max);
        if !v.is_zero() {
            return v;
        }
    }
}

pub fn big(s: &str) -> BigInt {
    s.parse().unwrap()
}

#[test]
fn generator_reaches_large_values() {
    let mut g = Mix::new(99);
    let sizes: Vec<u64> = (0..2000).map(|_| random_int(&mut g, 3000).bit_len()).collect();
    assert!(
        sizes.iter().filter(|&&b| b > 1000).count() > 100,
        "large values are generated"
    );
    assert!(
        sizes.iter().filter(|&&b| b <= 64).count() > 300,
        "small values are generated"
    );
}

/// A positive value of exactly `digits` digits of this build in one of five styles: random, all ones (maximal
/// carries), random with runs of zero digits, a single top bit, or random with a zero top half.
pub fn operand(g: &mut Mix, digits: usize, style: u64) -> BigInt {
    let bits = rezanova_bigint::tiers::threshold("DIGIT_BITS") as u64;
    let total = digits as u64 * bits;
    match style % 5 {
        1 => &BigInt::ONE.shl(total) - &BigInt::ONE,
        3 => BigInt::ONE.shl(total - 1),
        _ => {
            let mut v = BigInt::ZERO;
            for i in 0..digits as u64 {
                let zero_run = style % 5 == 2 && i % 9 < 4;
                let zero_top = style % 5 == 4 && i < digits as u64 / 2 && i > 0;
                let d = if zero_run || zero_top {
                    0
                } else {
                    g.next() >> (64 - bits)
                };
                v = &v.shl(bits) + &BigInt::from(d);
            }
            // Keep exactly `digits` digits: set the top bit.
            let top = BigInt::ONE.shl(total - 1);
            if v.bit_len() < total { &v + &top } else { v }
        }
    }
}

/// Sizes at a crossover: one digit below, at, and one above (clamped to at least 2); none when the crossover's tier
/// is never chosen in this build (`NEVER`).
pub fn around(name: &str) -> Vec<usize> {
    let t = rezanova_bigint::tiers::threshold(name);
    if t == usize::MAX {
        return Vec::new();
    }
    let t = t.max(3);
    vec![t - 1, t, t + 1]
}

/// [`around`], or `fallback` when the crossover's tier is never chosen in this build: the tier forced at the top is
/// still checked there.
pub fn around_or(name: &str, fallback: usize) -> Vec<usize> {
    let sizes = around(name);
    if sizes.is_empty() { vec![fallback] } else { sizes }
}

/// Numbers around every power of two where a word or a digit ends, with both signs, and random longer ones.
pub fn around_the_edges() -> Vec<BigInt> {
    let mut all = Vec::new();
    for k in [0, 1, 7, 8, 15, 16, 31, 32, 33, 63, 64, 65, 95, 96, 127, 128, 129, 200] {
        for d in [-2, -1, 0, 1, 2] {
            let v = &BigInt::ONE.shl(k) + &BigInt::from(d);
            all.push(-&v);
            all.push(v);
        }
    }
    let r = &mut Mix::new(12);
    for bytes in [3, 9, 12, 16, 17, 24, 40, 64, 65, 130] {
        for _ in 0..3 {
            let b: Vec<u8> = (0..bytes).map(|_| r.next() as u8).collect();
            all.push(BigInt::from_le_bytes(r.coin(), &b));
        }
    }
    all
}
