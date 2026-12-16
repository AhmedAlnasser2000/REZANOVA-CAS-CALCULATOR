// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Generated values for the kernel's tests: one small generator with fixed seeds, so every run sees the same cases
//! (no outside crates, no clock).
#![allow(dead_code)]

pub mod bezout;
pub mod bivariate;
pub mod boxes;
pub mod by_fractions;
pub mod check;
pub mod counted;
pub mod exact_interval;
pub mod itl;
pub mod modular;
pub mod range;
pub mod small;

use rezanova_bigint::BigInt;
use rezanova_graph::base::Rational;

/// xoshiro256**, seeded through SplitMix64.
pub struct Rng([u64; 4]);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut s = seed;
        let mut next = || {
            s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = s;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        Rng([next(), next(), next(), next()])
    }

    pub fn u64(&mut self) -> u64 {
        let s = &mut self.0;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// A value in `0..n`.
    pub fn below(&mut self, n: u64) -> u64 {
        self.u64() % n
    }

    /// A value in `lo..=hi`.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }

    pub fn flip(&mut self) -> bool {
        self.u64() & 1 == 1
    }

    /// A whole number of exactly `bits` bits (zero for `bits` = 0), with a random sign.
    pub fn big(&mut self, bits: u64) -> BigInt {
        if bits == 0 {
            return BigInt::ZERO;
        }
        let mut n = BigInt::ONE;
        let mut left = bits - 1;
        while left > 0 {
            let take = left.min(32);
            n = n.shl(take) + BigInt::from(self.u64() & ((1u64 << take) - 1));
            left -= take;
        }
        if self.flip() { -n } else { n }
    }

    /// A rational from several families: small fractions, word-size ones, large ones, exact doubles, and values a
    /// hair away from a double.
    pub fn rational(&mut self) -> Rational {
        match self.below(8) {
            0 => Rational::new(BigInt::from(self.range(-20, 20)), BigInt::from(self.range(1, 20))).unwrap(),
            1 => {
                let bits = self.below(130);
                Rational::from_integer(self.big(bits))
            }
            2 => {
                let (top, bottom) = (self.below(64), 1 + self.below(64));
                Rational::new(self.big(top), self.big(bottom)).unwrap()
            }
            3 | 4 => {
                let (top, bottom) = (self.below(400), 1 + self.below(400));
                Rational::new(self.big(top), self.big(bottom)).unwrap()
            }
            5 => Rational::from_f64(self.double()).unwrap(),
            6 => {
                // A double plus or minus a tiny amount: just off a representable value.
                let x = Rational::from_f64(self.double()).unwrap();
                let tiny = Rational::new(BigInt::ONE, BigInt::ONE.shl(1 + self.below(1300))).unwrap();
                if self.flip() { &x + &tiny } else { &x - &tiny }
            }
            _ => {
                // Exactly halfway between two neighbouring doubles: a tie for rounding to nearest.
                let x = self.double();
                let a = Rational::from_f64(x).unwrap();
                let b = Rational::from_f64(next_up(x)).unwrap_or_else(|| a.clone());
                &(&a + &b) * &Rational::new(BigInt::ONE, BigInt::from(2)).unwrap()
            }
        }
    }

    /// A finite double from several families: any bits, subnormals, the edges of the range, powers of two, small
    /// whole numbers, the zeros.
    pub fn double(&mut self) -> f64 {
        let x = match self.below(10) {
            0..=3 => f64::from_bits(self.u64()),
            4 => f64::from_bits(self.u64() & 0x800F_FFFF_FFFF_FFFF),
            5 => f64::from_bits((self.u64() & 0x800F_FFFF_FFFF_FFFF) | (0x7FE << 52)),
            6 => f64::from_bits((self.u64() & 0x8000_0000_0000_0000) | (self.below(0x7FF) << 52)),
            7 => self.range(-1000, 1000) as f64,
            8 => f64::from_bits((self.u64() & 0x8000_0000_0000_0000) | (self.below(8) + (self.below(3) << 52))),
            _ => {
                if self.flip() {
                    0.0
                } else {
                    -0.0
                }
            }
        };
        if x.is_finite() { x } else { 1.0 }
    }
}

/// The next double above a finite `x`, from the bit pattern (written here so the tests do not lean on the library
/// function they also check).
pub fn next_up(x: f64) -> f64 {
    let bits = x.to_bits();
    if x == 0.0 {
        return f64::from_bits(1);
    }
    f64::from_bits(if bits >> 63 == 0 { bits + 1 } else { bits - 1 })
}

/// The next double below a finite `x`.
pub fn next_down(x: f64) -> f64 {
    -next_up(-x)
}

/// A rational is in lowest terms with a positive denominator.
pub fn assert_reduced(r: &Rational) {
    assert!(r.denominator().is_positive(), "denominator not positive: {r:?}");
    assert!(
        r.numerator().gcd(r.denominator()).is_one(),
        "not in lowest terms: {r:?}"
    );
    if r.is_zero() {
        assert!(r.denominator().is_one(), "zero is 0/1: {r:?}");
    }
}

/// The fraction `n / d` of two small whole numbers.
pub fn q(n: i64, d: i64) -> Rational {
    Rational::new(BigInt::from(n), BigInt::from(d)).unwrap()
}

/// How many generated cases a test takes: a small fixed set in the ordinary run, the large set when the tests are
/// run with `--include-ignored` (optimized, in `npm run test:rust-core`).
pub const SMALL: usize = 1_500;
pub const LARGE: usize = 150_000;
