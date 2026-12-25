// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Arithmetic operators, shifts and powers.

use core::cmp::Ordering;
use core::ops::{Add, Div, Mul, Neg, Rem, Sub};

use crate::nat;
use crate::repr::{BigInt, Repr, magnitude};

/// `(−1)^an·a + (−1)^bn·b` on magnitudes.
pub(crate) fn add_signed(an: bool, a: &[crate::limb::Limb], bn: bool, b: &[crate::limb::Limb]) -> BigInt {
    if an == bn {
        return BigInt::from_parts(an, nat::add::add(a, b));
    }
    match nat::cmp(a, b) {
        Ordering::Equal => BigInt::ZERO,
        Ordering::Greater => BigInt::from_parts(an, nat::add::sub(a, b)),
        Ordering::Less => BigInt::from_parts(bn, nat::add::sub(b, a)),
    }
}

/// `a · b` when it fits one word. In WebAssembly `checked_mul` needs a 128-bit product; the leading zeros save it for
/// almost every pair that fits.
#[inline]
fn word_product(a: i64, b: i64) -> Option<i64> {
    // |a| < 2^(64 − x) and |b| < 2^(64 − y), so with x + y ≥ 65 the product stays below 2^63.
    if a.unsigned_abs().leading_zeros() + b.unsigned_abs().leading_zeros() >= 65 {
        Some(a * b)
    } else {
        a.checked_mul(b)
    }
}

// The engines' numbers are mostly 0, 1 and other short ones, so each operation looks for those first (BIGINT9 part A).
impl BigInt {
    fn add_ref(&self, other: &BigInt) -> BigInt {
        if let (Some(a), Some(b)) = (self.small(), other.small())
            && let Some(s) = a.checked_add(b)
        {
            return BigInt::from(s);
        }
        if other.is_zero() {
            return self.clone();
        }
        if self.is_zero() {
            return other.clone();
        }
        let (an, am) = self.parts();
        let (bn, bm) = other.parts();
        add_signed(an, am.slice(), bn, bm.slice())
    }

    fn sub_ref(&self, other: &BigInt) -> BigInt {
        if let (Some(a), Some(b)) = (self.small(), other.small())
            && let Some(s) = a.checked_sub(b)
        {
            return BigInt::from(s);
        }
        if other.is_zero() {
            return self.clone();
        }
        if self.is_zero() {
            return other.neg_ref();
        }
        let (an, am) = self.parts();
        let (bn, bm) = other.parts();
        add_signed(an, am.slice(), !bn, bm.slice())
    }

    fn mul_ref(&self, other: &BigInt) -> BigInt {
        if let (Some(a), Some(b)) = (self.small(), other.small())
            && let Some(p) = word_product(a, b)
        {
            return BigInt::from(p);
        }
        match (self.small(), other.small()) {
            (Some(1), _) => return other.clone(),
            (_, Some(1)) => return self.clone(),
            (Some(-1), _) => return other.neg_ref(),
            (_, Some(-1)) => return self.neg_ref(),
            _ => {}
        }
        let (an, am) = self.parts();
        let (bn, bm) = other.parts();
        let mag = if core::ptr::eq(self, other) {
            nat::mul::square(am.slice())
        } else {
            nat::mul::mul(am.slice(), bm.slice())
        };
        BigInt::from_parts(an != bn, mag)
    }

    fn neg_ref(&self) -> BigInt {
        match &self.0 {
            // `0 − v`, not `checked_neg`: the same for every `i64`, and the proof tool of `rezanova-numerics` knows it.
            Repr::Small(v) => match 0i64.checked_sub(*v) {
                Some(n) => BigInt::from(n),
                None => BigInt::from(1u64 << 63),
            },
            Repr::Large { neg, mag } => BigInt::from_parts(!*neg, mag.clone()),
        }
    }

    /// `self²`.
    pub fn square(&self) -> BigInt {
        self.mul_ref(self)
    }

    /// `self^e` by binary exponentiation; `0^0 = 1`.
    pub fn pow(&self, e: u64) -> BigInt {
        if let Some(a) = self.small() {
            if let Ok(e32) = u32::try_from(e)
                && let Some(p) = a.checked_pow(e32)
            {
                return BigInt::from(p);
            }
            match a {
                0 => return if e == 0 { BigInt::ONE } else { BigInt::ZERO },
                1 => return BigInt::ONE,
                -1 => {
                    return if e.is_multiple_of(2) {
                        BigInt::ONE
                    } else {
                        BigInt::from(-1)
                    };
                }
                _ => {}
            }
        }
        let mut result = BigInt::ONE;
        let mut base = self.clone();
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                result = &result * &base;
            }
            e >>= 1;
            if e > 0 {
                base = base.square();
            }
        }
        result
    }

    /// `self · 2^bits`.
    ///
    /// # Panics
    /// When the result is too long for memory to hold. Where the allocator itself refuses, the program aborts instead.
    pub fn shl(&self, bits: u64) -> BigInt {
        if self.is_zero() || bits == 0 {
            return self.clone();
        }
        if let Some(v) = self.to_i64()
            && bits < u64::from(magnitude(v).leading_zeros())
        {
            // |v| · 2^bits stays below 2^63.
            return BigInt::from(v << bits);
        }
        let (neg, mag) = self.parts();
        BigInt::from_parts(neg, nat::shift::shl(mag.slice(), bits))
    }

    /// `⌊self / 2^bits⌋` (rounds toward −∞, like JavaScript's `>>` on BigInt).
    pub fn shr_floor(&self, bits: u64) -> BigInt {
        if bits == 0 || self.is_zero() {
            return self.clone();
        }
        if let Some(v) = self.to_i64() {
            // An i64 shifted right by 63 or more is 0 or −1.
            return BigInt::from(v >> if bits < 63 { bits } else { 63 });
        }
        let (neg, mag) = self.parts();
        let q = nat::shift::shr(mag.slice(), bits);
        if neg && nat::shift::low_bits_nonzero(mag.slice(), bits) {
            // −⌈|a|/2^k⌉ = −(⌊|a|/2^k⌋ + 1) when bits were dropped.
            BigInt::from_parts(true, nat::add::add_limb(&q, 1))
        } else {
            BigInt::from_parts(neg, q)
        }
    }
}

macro_rules! binary_op {
    ($trait:ident, $method:ident, $imp:ident) => {
        impl $trait<&BigInt> for &BigInt {
            type Output = BigInt;
            fn $method(self, rhs: &BigInt) -> BigInt {
                self.$imp(rhs)
            }
        }
        impl $trait<BigInt> for BigInt {
            type Output = BigInt;
            fn $method(self, rhs: BigInt) -> BigInt {
                (&self).$imp(&rhs)
            }
        }
        impl $trait<&BigInt> for BigInt {
            type Output = BigInt;
            fn $method(self, rhs: &BigInt) -> BigInt {
                (&self).$imp(rhs)
            }
        }
        impl $trait<BigInt> for &BigInt {
            type Output = BigInt;
            fn $method(self, rhs: BigInt) -> BigInt {
                self.$imp(&rhs)
            }
        }
    };
}

/// Only borrowed operands here: `in_place` gives a sum the memory of an operand that is owned.
impl Add<&BigInt> for &BigInt {
    type Output = BigInt;
    fn add(self, rhs: &BigInt) -> BigInt {
        self.add_ref(rhs)
    }
}

impl Sub<&BigInt> for &BigInt {
    type Output = BigInt;
    fn sub(self, rhs: &BigInt) -> BigInt {
        self.sub_ref(rhs)
    }
}

binary_op!(Mul, mul, mul_ref);
binary_op!(Div, div, div_trunc_ref);
binary_op!(Rem, rem, rem_trunc_ref);

impl Neg for &BigInt {
    type Output = BigInt;
    fn neg(self) -> BigInt {
        self.neg_ref()
    }
}
