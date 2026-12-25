// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Calculating in the memory of a number that is owned (BIGINT9 part B): compound assignment, owned operands of `+`, `-`
//! and the sign, sums shifted by any number of bits, and sums and products of many numbers.
//!
//! A number that grows in place keeps the room its vector has got, so that a long sum seldom asks for memory. It never
//! gives room back by itself.

use alloc::vec::Vec;
use core::iter::{Product, Sum};
use core::ops::{Add, AddAssign, DivAssign, MulAssign, Neg, RemAssign, Sub, SubAssign};

use crate::limb::LIMB_BITS;
use crate::nat;
use crate::repr::{BigInt, Repr, mag_u64, magnitude, u64_digits};

impl BigInt {
    /// Adds `other · 2^bits` in place, without making the shifted number.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut x = BigInt::from(100);
    /// x.add_shl(&BigInt::from(-3), 4);
    /// assert_eq!(x, BigInt::from(52));
    /// ```
    ///
    /// # Panics
    /// When the result is too long for memory to hold. Where the allocator itself refuses, the program aborts instead.
    pub fn add_shl(&mut self, other: &BigInt, bits: u64) {
        self.shifted_sum(other, bits, false);
    }

    /// Subtracts `other · 2^bits` in place, without making the shifted number.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut x = BigInt::from(100);
    /// x.sub_shl(&BigInt::from(3), 4);
    /// assert_eq!(x, BigInt::from(52));
    /// ```
    ///
    /// # Panics
    /// As [`add_shl`](Self::add_shl).
    pub fn sub_shl(&mut self, other: &BigInt, bits: u64) {
        self.shifted_sum(other, bits, true);
    }

    /// How many digits the number could hold without new memory.
    fn room(&self) -> usize {
        match &self.0 {
            Repr::Small(_) => 0,
            Repr::Large { mag, .. } => mag.capacity(),
        }
    }

    /// Turns the sign round without copying. Kept out of line: differences need it in many places.
    #[inline(never)]
    fn negate(&mut self) {
        match &mut self.0 {
            // −2^63 is the one long number whose negative is short.
            Repr::Large { neg, mag } if nat::bit_len(mag) > 64 => *neg = !*neg,
            _ => *self = -&*self,
        }
    }

    /// Makes the number canonical again after its digits were changed, with this sign.
    fn settle(&mut self, negative: bool) {
        if let Repr::Large { neg, mag } = &mut self.0 {
            *neg = negative;
            nat::trim(mag);
            // A negative number may be one larger than a positive one: −2^63 is short.
            if let Some(m) = mag_u64(mag)
                && m <= i64::MAX as u64 + u64::from(negative)
            {
                let v = m as i64;
                self.0 = Repr::Small(if negative { v.wrapping_neg() } else { v });
            }
        }
    }

    /// `self += other`, or `self −= other` with `flip`.
    #[inline(never)]
    fn sum(&mut self, other: &BigInt, flip: bool) {
        let Repr::Large { neg, mag } = &mut self.0 else {
            *self = if flip { &*self - other } else { &*self + other };
            return;
        };
        let (other_neg, other_mag) = other.parts();
        let (other_neg, b) = (other_neg != flip, other_mag.slice());
        if *neg != other_neg && nat::cmp(mag, b).is_ge() {
            nat::add::sub_in_place(mag, b);
            let negative = *neg;
            self.settle(negative);
            return;
        }
        if mag.len() < b.len() {
            mag.resize(b.len(), 0);
        }
        if *neg == other_neg {
            // Longer than before, so it stays long and has no zero on top.
            let carry = nat::add::add_in_place(mag, b);
            if carry != 0 {
                mag.push(carry);
            }
        } else {
            nat::add::rsub_in_place(mag, b);
            self.settle(other_neg);
        }
    }

    /// `self + other`, or `self − other` with `flip`, in the memory of the one with more room.
    fn sum_of_owned(mut self, mut other: BigInt, flip: bool) -> BigInt {
        let swap = other.room() > self.room();
        if swap {
            core::mem::swap(&mut self, &mut other);
        }
        self.sum(&other, flip);
        if swap && flip {
            self.negate();
        }
        self
    }

    /// `self += other · 2^bits`, or `self −= other · 2^bits` with `flip`.
    fn shifted_sum(&mut self, other: &BigInt, bits: u64, flip: bool) {
        if other.is_zero() || bits == 0 {
            return self.sum(other, flip);
        }
        if let Some(v) = other.to_i64()
            && bits < u64::from(magnitude(v).leading_zeros())
        {
            return self.sum(&BigInt::from(v << bits), flip);
        }
        let (other_neg, other_mag) = other.parts();
        let (other_neg, b) = (other_neg != flip, other_mag.slice());
        let digits = bits / u64::from(LIMB_BITS);
        // In WebAssembly a `usize` has 32 bits, so the number of digits must be checked before it is one.
        assert!(
            digits < usize::MAX as u64 - b.len() as u64,
            "the result of a shifted sum does not fit in memory"
        );
        let (digits, part) = (digits as usize, (bits % u64::from(LIMB_BITS)) as u32);
        // Room for the digits of the term and for what its shift moves over the top.
        let room = digits + b.len() + 1;
        if let Repr::Small(v) = self.0 {
            let (own, len) = u64_digits(magnitude(v));
            let mut mag = Vec::with_capacity(room.max(len));
            mag.extend_from_slice(&own[..len]);
            self.0 = Repr::Large { neg: v < 0, mag };
        }
        let Repr::Large { neg, mag } = &mut self.0 else {
            return;
        };
        if mag.len() < room {
            mag.resize(room, 0);
        }
        let negative = *neg;
        let over = nat::add::add_shifted_in_place(mag, b, digits, part, negative != other_neg);
        if over == 0 {
            self.settle(negative);
        } else if negative == other_neg {
            mag.push(over);
        } else {
            // The term was the larger one.
            nat::add::negate_in_place(mag);
            self.settle(other_neg);
        }
    }
}

impl Neg for BigInt {
    type Output = BigInt;
    fn neg(mut self) -> BigInt {
        self.negate();
        self
    }
}

impl Add<&BigInt> for BigInt {
    type Output = BigInt;
    fn add(mut self, rhs: &BigInt) -> BigInt {
        self.sum(rhs, false);
        self
    }
}

impl Add<BigInt> for &BigInt {
    type Output = BigInt;
    fn add(self, rhs: BigInt) -> BigInt {
        rhs + self
    }
}

/// In the memory of the operand with more room.
impl Add<BigInt> for BigInt {
    type Output = BigInt;
    fn add(self, rhs: BigInt) -> BigInt {
        self.sum_of_owned(rhs, false)
    }
}

impl Sub<&BigInt> for BigInt {
    type Output = BigInt;
    fn sub(mut self, rhs: &BigInt) -> BigInt {
        self.sum(rhs, true);
        self
    }
}

impl Sub<BigInt> for &BigInt {
    type Output = BigInt;
    fn sub(self, rhs: BigInt) -> BigInt {
        -(rhs - self)
    }
}

/// In the memory of the operand with more room.
impl Sub<BigInt> for BigInt {
    type Output = BigInt;
    fn sub(self, rhs: BigInt) -> BigInt {
        self.sum_of_owned(rhs, true)
    }
}

impl AddAssign<&BigInt> for BigInt {
    fn add_assign(&mut self, rhs: &BigInt) {
        self.sum(rhs, false);
    }
}

impl SubAssign<&BigInt> for BigInt {
    fn sub_assign(&mut self, rhs: &BigInt) {
        self.sum(rhs, true);
    }
}

impl AddAssign<BigInt> for BigInt {
    fn add_assign(&mut self, rhs: BigInt) {
        *self = core::mem::take(self) + rhs;
    }
}

impl SubAssign<BigInt> for BigInt {
    fn sub_assign(&mut self, rhs: BigInt) {
        *self = core::mem::take(self) - rhs;
    }
}

macro_rules! assign {
    ($($trait:ident $method:ident $op:tt)*) => { $(
        impl $trait<&BigInt> for BigInt {
            fn $method(&mut self, rhs: &BigInt) {
                *self = &*self $op rhs;
            }
        }
        impl $trait<BigInt> for BigInt {
            fn $method(&mut self, rhs: BigInt) {
                *self = &*self $op &rhs;
            }
        }
    )* };
}

assign! {
    MulAssign mul_assign *
    DivAssign div_assign /
    RemAssign rem_assign %
}

impl Sum<BigInt> for BigInt {
    fn sum<I: Iterator<Item = BigInt>>(iter: I) -> BigInt {
        iter.fold(BigInt::ZERO, |sum, x| sum + x)
    }
}

impl<'a> Sum<&'a BigInt> for BigInt {
    fn sum<I: Iterator<Item = &'a BigInt>>(iter: I) -> BigInt {
        iter.fold(BigInt::ZERO, |sum, x| sum + x)
    }
}

/// Products of 1, 2, 4, 8, … factors, each made from two of half as many. Numbers of similar length meet in every
/// product, which is far cheaper than one long number times many short ones.
#[derive(Default)]
struct Tree(Vec<Option<BigInt>>);

impl Tree {
    fn push(&mut self, mut factor: BigInt) {
        for place in &mut self.0 {
            match place.take() {
                Some(other) => factor = other * factor,
                None => {
                    *place = Some(factor);
                    return;
                }
            }
        }
        self.0.push(Some(factor));
    }

    fn product(self) -> BigInt {
        self.0.into_iter().flatten().fold(BigInt::ONE, |p, x| x * p)
    }
}

/// Multiplies in a balanced tree, and stops at the first 0.
impl Product<BigInt> for BigInt {
    fn product<I: Iterator<Item = BigInt>>(iter: I) -> BigInt {
        let mut tree = Tree::default();
        for x in iter {
            if x.is_zero() {
                return x;
            }
            tree.push(x);
        }
        tree.product()
    }
}

/// Multiplies in a balanced tree, and stops at the first 0.
impl<'a> Product<&'a BigInt> for BigInt {
    fn product<I: Iterator<Item = &'a BigInt>>(iter: I) -> BigInt {
        iter.cloned().product()
    }
}
