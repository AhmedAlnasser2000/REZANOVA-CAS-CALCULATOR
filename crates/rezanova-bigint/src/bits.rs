// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Bit operations (BIGINT9 part B). A number is read as endless two's complement, as JavaScript's BigInt does: above its
//! highest digit a negative number has ones for ever. So `(a & b).bit(k) == a.bit(k) & b.bit(k)` for every `k`.

use alloc::vec::Vec;
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, ShlAssign, Shr, ShrAssign};

use crate::limb::{LIMB_BITS, Limb, add_carry, sub_borrow, to_u64};
use crate::nat;
use crate::repr::BigInt;

/// Runs `op` on every pair of digits of the two's complements. The two's complement of −m is m − 1 with every bit the other
/// way round, and a negative result is turned back the same way, both digit by digit.
fn by_digits(a: &BigInt, b: &BigInt, op: fn(Limb, Limb) -> Limb) -> BigInt {
    let ((a_neg, x), (b_neg, y)) = (a.parts(), b.parts());
    let (x, y) = (x.slice(), y.slice());
    let mask = |negative: bool| if negative { Limb::MAX } else { 0 };
    let (a_mask, b_mask) = (mask(a_neg), mask(b_neg));
    // The digits that go on for ever give the result's sign.
    let result = op(a_mask, b_mask);
    let negative = result != 0;
    let (mut a_borrow, mut b_borrow, mut carry) = (Limb::from(a_neg), Limb::from(b_neg), Limb::from(negative));
    let n = x.len().max(y.len());
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..n {
        let (u, v);
        (u, a_borrow) = sub_borrow(if i < x.len() { x[i] } else { 0 }, 0, a_borrow);
        (v, b_borrow) = sub_borrow(if i < y.len() { y[i] } else { 0 }, 0, b_borrow);
        let digit;
        (digit, carry) = add_carry(op(u ^ a_mask, v ^ b_mask) ^ result, 0, carry);
        out.push(digit);
    }
    out.push(carry);
    BigInt::from_parts(negative, out)
}

macro_rules! bit_op {
    ($($trait:ident $method:ident $assign:ident $assign_method:ident $op:tt)*) => { $(
        impl $trait<&BigInt> for &BigInt {
            type Output = BigInt;
            fn $method(self, rhs: &BigInt) -> BigInt {
                match (self.small(), rhs.small()) {
                    (Some(a), Some(b)) => BigInt::from(a $op b),
                    _ => by_digits(self, rhs, |a, b| a $op b),
                }
            }
        }
        impl $trait<BigInt> for BigInt {
            type Output = BigInt;
            fn $method(self, rhs: BigInt) -> BigInt {
                &self $op &rhs
            }
        }
        impl $trait<&BigInt> for BigInt {
            type Output = BigInt;
            fn $method(self, rhs: &BigInt) -> BigInt {
                &self $op rhs
            }
        }
        impl $trait<BigInt> for &BigInt {
            type Output = BigInt;
            fn $method(self, rhs: BigInt) -> BigInt {
                self $op &rhs
            }
        }
        impl $assign<&BigInt> for BigInt {
            fn $assign_method(&mut self, rhs: &BigInt) {
                *self = &*self $op rhs;
            }
        }
        impl $assign<BigInt> for BigInt {
            fn $assign_method(&mut self, rhs: BigInt) {
                *self = &*self $op &rhs;
            }
        }
    )* };
}

bit_op! {
    BitAnd bitand BitAndAssign bitand_assign &
    BitOr bitor BitOrAssign bitor_assign |
    BitXor bitxor BitXorAssign bitxor_assign ^
}

/// `−x − 1`: every bit the other way round.
impl Not for &BigInt {
    type Output = BigInt;
    fn not(self) -> BigInt {
        match self.small() {
            Some(v) => BigInt::from(!v),
            None => -self - BigInt::ONE,
        }
    }
}

impl Not for BigInt {
    type Output = BigInt;
    fn not(self) -> BigInt {
        !&self
    }
}

macro_rules! shifts {
    ($($t:ty)*) => { $(
        /// # Panics
        /// For a negative count, or when the result is too long for memory to hold. Where the allocator itself refuses, the program aborts instead.
        impl Shl<$t> for &BigInt {
            type Output = BigInt;
            fn shl(self, bits: $t) -> BigInt {
                BigInt::shl(self, u64::try_from(bits).expect("a shift by a negative number"))
            }
        }
        impl Shl<$t> for BigInt {
            type Output = BigInt;
            fn shl(self, bits: $t) -> BigInt {
                &self << bits
            }
        }
        /// Rounds down, also for a negative number.
        ///
        /// # Panics
        /// For a negative count.
        impl Shr<$t> for &BigInt {
            type Output = BigInt;
            fn shr(self, bits: $t) -> BigInt {
                self.shr_floor(u64::try_from(bits).expect("a shift by a negative number"))
            }
        }
        impl Shr<$t> for BigInt {
            type Output = BigInt;
            fn shr(self, bits: $t) -> BigInt {
                &self >> bits
            }
        }
        impl ShlAssign<$t> for BigInt {
            fn shl_assign(&mut self, bits: $t) {
                *self = &*self << bits;
            }
        }
        impl ShrAssign<$t> for BigInt {
            fn shr_assign(&mut self, bits: $t) {
                *self = &*self >> bits;
            }
        }
    )* };
}

shifts!(i32 u32 u64 usize);

impl BigInt {
    /// Bit `k` of the endless two's complement: for a negative number every bit from some place on is set.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let x = BigInt::from(-4); // …11100
    /// assert_eq!((x.bit(1), x.bit(2), x.bit(1_000)), (false, true, true));
    /// ```
    pub fn bit(&self, k: u64) -> bool {
        let (negative, mag) = self.parts();
        let d = mag.slice();
        if !negative {
            return nat::bit(d, k);
        }
        // −m is m with every bit above the lowest set one the other way round.
        let lowest = nat::trailing_zeros(d);
        if k <= lowest { k == lowest } else { !nat::bit(d, k) }
    }

    /// Sets bit `k` of the endless two's complement, or clears it.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut x = BigInt::from(5);
    /// x.set_bit(1, true);
    /// assert_eq!(x, BigInt::from(7));
    /// ```
    ///
    /// # Panics
    /// When the result is too long for memory to hold. Where the allocator itself refuses, the program aborts instead.
    pub fn set_bit(&mut self, k: u64, on: bool) {
        if self.bit(k) != on {
            if on {
                self.add_shl(&BigInt::ONE, k);
            } else {
                self.sub_shl(&BigInt::ONE, k);
            }
        }
    }

    /// The value of the lowest `k` bits of the endless two's complement: `self` modulo 2ᵏ, never negative.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(-1).low_bits(8), BigInt::from(255));
    /// ```
    ///
    /// # Panics
    /// For a negative number, when 2ᵏ is too long for memory to hold. Where the allocator itself refuses, the program aborts instead. A short negative
    /// number has a long result here: `k` bits.
    pub fn low_bits(&self, k: u64) -> BigInt {
        let (negative, mag) = self.parts();
        let d = mag.slice();
        let low = if k >= nat::bit_len(d) {
            BigInt::from_parts(false, d.to_vec())
        } else {
            // `k` is below the length of the number, so the digits that are kept can be counted.
            let whole = (k / u64::from(LIMB_BITS)) as usize;
            let part = (k % u64::from(LIMB_BITS)) as u32;
            let mut kept = d[..=whole].to_vec();
            kept[whole] &= ((1 as Limb) << part) - 1;
            BigInt::from_parts(false, kept)
        };
        if negative && !low.is_zero() {
            BigInt::ONE.shl(k) - low
        } else {
            low
        }
    }

    /// How many bits are set; `None` for a negative number, which has infinitely many.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(255).count_ones(), Some(8));
    /// assert_eq!(BigInt::from(-1).count_ones(), None);
    /// ```
    pub fn count_ones(&self) -> Option<u64> {
        let (negative, mag) = self.parts();
        if negative {
            None
        } else {
            Some(mag.slice().iter().map(|d| u64::from(d.count_ones())).sum())
        }
    }

    /// Whether the number is 1, 2, 4, 8, …. Never for a negative number.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert!(BigInt::ONE.shl(100).is_power_of_two());
    /// assert!(!BigInt::from(-8).is_power_of_two());
    /// ```
    pub fn is_power_of_two(&self) -> bool {
        self.is_positive() && self.trailing_zeros().is_some_and(|zeros| zeros + 1 == self.bit_len())
    }
}

/// The sign, the number of 64-bit words of the magnitude, and the words, lowest first. This never changes, and it is the
/// same with 32-bit and 64-bit digits.
impl core::hash::Hash for BigInt {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        let (negative, mag) = self.parts();
        let per = (64 / LIMB_BITS) as usize;
        state.write_u8(u8::from(negative));
        state.write_u64(mag.slice().len().div_ceil(per) as u64);
        for word in mag.slice().chunks(per) {
            let mut w = 0;
            for &d in word.iter().rev() {
                w = (w << (LIMB_BITS / 2) << (LIMB_BITS / 2)) | to_u64(d);
            }
            state.write_u64(w);
        }
    }
}
