// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Small unsigned integers of a fixed size that never use the heap (BIGINT8;
//! `docs/architecture/bigint/bigint8-spec.md`).
//!
//! [`Fixed`] is for the inner loops of floating-point and ball arithmetic: long sums of products of numbers of 64 to 512
//! bits, each product with a shift of its own, rounded once at the end. Sign and exponent stay with the caller.
//!
//! **An accumulator** is a wider value of the same type. [`Fixed::add_mul`] and [`Fixed::sub_mul`] work modulo
//! 2^[`BITS`](Fixed::BITS), so a sum may go below zero on the way: read as a signed number in two's complement
//! ([`Fixed::is_negative`], [`Fixed::take_sign`]), it is exact as long as the final sum fits. One spare word above the
//! longest shifted product is enough for 2^63 terms.
//!
//! **Sizes are checked when the program is built** (`cargo build` or `cargo test`; `cargo check` does not get that far).
//! Each of these is refused:
//!
//! ```compile_fail
//! // An accumulator shorter than a product.
//! use rezanova_bigint::fixed::{Words2, Words3};
//! Words3::ZERO.clone().add_mul(&Words2::ZERO, &Words2::ZERO, 0);
//! ```
//! ```compile_fail
//! // An accumulator shorter than a term.
//! use rezanova_bigint::fixed::{Words2, Words3};
//! Words2::ZERO.clone().add_shl(&Words3::ZERO, 0);
//! ```
//! ```compile_fail
//! // A product in a place that is not its size.
//! use rezanova_bigint::fixed::{Words2, Words5};
//! Words5::ZERO.clone().set_mul(&Words2::ZERO, &Words2::ZERO);
//! ```
//! ```compile_fail
//! // An operand of more than 8 words.
//! use rezanova_bigint::fixed::{Words1, Words9, Words11};
//! Words11::ZERO.clone().add_mul(&Words9::ZERO, &Words1::ZERO, 0);
//! ```
//! ```compile_fail
//! // A size that is not a whole number of words.
//! let odd = rezanova_bigint::fixed::Fixed::<3>::ZERO;
//! ```
//! ```
//! // The same calls with sizes that fit.
//! use rezanova_bigint::fixed::{Words1, Words2, Words3, Words4, Words5, Words8, Words9};
//! Words4::ZERO.clone().add_mul(&Words2::ZERO, &Words2::ZERO, 0);
//! Words3::ZERO.clone().add_shl(&Words3::ZERO, 0);
//! Words4::ZERO.clone().set_mul(&Words2::ZERO, &Words2::ZERO);
//! Words9::ZERO.clone().add_mul(&Words8::ZERO, &Words1::ZERO, 0);
//! let even = rezanova_bigint::fixed::Fixed::<4>::ZERO;
//! ```
//!
//! **This module is new:** its interface may still change until the crate's first release that documents it as stable.
//!
//! ```
//! use rezanova_bigint::fixed::{Words2, Words5};
//!
//! let (a, b) = (Words2::from_u64(7), Words2::from_u64(9));
//! let mut sum = Words5::ZERO;
//! sum.add_mul(&a, &b, 100); // + 63 · 2^100
//! sum.sub_mul(&a, &a, 101); // − 49 · 2^101
//! assert!(sum.take_sign()); // −35 · 2^100
//! assert!(!sum.shr(100)); // no bit that was set is lost
//! assert_eq!(sum.to_u64(), Some(35));
//! ```

#![allow(
    clippy::needless_range_loop,
    clippy::manual_memcpy,
    reason = "loops by index, so that the proof tool (Lean with Aeneas) can read them"
)]

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

use crate::BigInt;
use crate::limb::{LIMB_BITS, Limb, low_digit, to_u64};

/// The digit's size in bits. It is the same in every build, unlike the digits of [`BigInt`].
const DIGIT: u32 = 32;
const MASK: u64 = 0xffff_ffff;
/// The most digits an operand of a product may have: 8 words.
const LONGEST: usize = 16;
/// From this many digits, equal operands are multiplied by one step of Karatsuba (measured: the specification, §3).
const KARATSUBA: usize = 6;

/// An unsigned integer of `D` digits of 32 bits, stored in place, least significant digit first.
///
/// `D` is even, so that a value is a whole number of 64-bit words. Name a size by its words ([`Words1`] to
/// [`Words25`]); no function speaks of digits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Fixed<const D: usize>([u32; D]);

macro_rules! names {
    ($($name:ident $words:literal)*) => { $(
        #[doc = concat!("An unsigned integer of ", $words, " 64-bit words.")]
        pub type $name = Fixed<{ 2 * $words }>;
    )* };
}

names! {
    Words1 1 Words2 2 Words3 3 Words4 4 Words5 5 Words6 6 Words7 7 Words8 8 Words9 9 Words10 10 Words11 11 Words12 12 Words13 13 Words14 14 Words15 15 Words16 16 Words17 17 Words18 18 Words19 19 Words20 20 Words21 21 Words22 22 Words23 23 Words24 24 Words25 25
}

impl<const D: usize> Fixed<D> {
    /// The size in 64-bit words.
    pub const WORDS: u64 = {
        assert!(D > 0 && D.is_multiple_of(2), "a size is a whole number of 64-bit words");
        D as u64 / 2
    };
    /// The size in bits.
    pub const BITS: u32 = Self::WORDS as u32 * 64;
    /// Zero.
    pub const ZERO: Self = {
        assert!(Self::WORDS > 0);
        Fixed([0; D])
    };

    /// The value of a `u64`.
    pub fn from_u64(v: u64) -> Self {
        let mut out = Self::ZERO;
        out.0[0] = v as u32;
        out.0[1] = (v >> DIGIT) as u32;
        out
    }

    /// The value as a `u64`, if it fits.
    pub fn to_u64(&self) -> Option<u64> {
        for i in 2..D {
            if self.0[i] != 0 {
                return None;
            }
        }
        Some(u64::from(self.0[0]) | u64::from(self.0[1]) << DIGIT)
    }

    /// The value of a `BigInt`; `None` when it is negative or too long.
    pub fn from_bigint(v: &BigInt) -> Option<Self> {
        if v.is_negative() || v.bit_len() > u64::from(Self::BITS) {
            return None;
        }
        let (_, mag) = v.parts();
        Some(Self::from_limbs(mag.slice()))
    }

    /// The size of a `BigInt`, whatever its sign; `None` when it is too long. No new number is made, so a caller that keeps
    /// the sign apart need not negate the number first.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, fixed::Words1};
    /// assert_eq!(Words1::from_abs(&BigInt::from(-7)), Some(Words1::from_u64(7)));
    /// ```
    pub fn from_abs(v: &BigInt) -> Option<Self> {
        if v.bit_len() > u64::from(Self::BITS) {
            return None;
        }
        let (_, mag) = v.parts();
        Some(Self::from_limbs(mag.slice()))
    }

    /// The value of a magnitude that fits.
    fn from_limbs(limbs: &[Limb]) -> Self {
        let mut out = Self::ZERO;
        for i in 0..limbs.len() {
            let limb = to_u64(limbs[i]);
            if LIMB_BITS == DIGIT {
                out.0[i] = limb as u32;
            } else {
                // The length check leaves room for both halves: D is even.
                out.0[2 * i] = limb as u32;
                out.0[2 * i + 1] = (limb >> DIGIT) as u32;
            }
        }
        out
    }

    /// The value as a `BigInt`.
    pub fn to_bigint(&self) -> BigInt {
        self.big(false)
    }

    /// The value as a `BigInt`, read as signed in two's complement.
    pub fn to_bigint_signed(&self) -> BigInt {
        let mut size = *self;
        let negative = size.take_sign();
        size.big(negative)
    }

    fn big(&self, negative: bool) -> BigInt {
        let mut mag: Vec<Limb> = Vec::with_capacity(D);
        if LIMB_BITS == DIGIT {
            for i in 0..D {
                mag.push(low_digit(u64::from(self.0[i])));
            }
        } else {
            for i in 0..D / 2 {
                mag.push(low_digit(
                    u64::from(self.0[2 * i]) | u64::from(self.0[2 * i + 1]) << DIGIT,
                ));
            }
        }
        BigInt::from_parts(negative, mag)
    }

    /// The same value in another size; `None` when it does not fit.
    pub fn resize<const E: usize>(&self) -> Option<Fixed<E>> {
        let mut out = Fixed::<E>::ZERO;
        for i in 0..D {
            if i < E {
                out.0[i] = self.0[i];
            } else if self.0[i] != 0 {
                return None;
            }
        }
        Some(out)
    }

    /// Whether the value is zero.
    pub fn is_zero(&self) -> bool {
        self.bit_len() == 0
    }

    /// The number of bits: 0 for zero, else ⌊log₂⌋ + 1.
    pub fn bit_len(&self) -> u32 {
        let mut i = D;
        while i > 0 {
            i -= 1;
            if self.0[i] != 0 {
                return DIGIT * i as u32 + (DIGIT - self.0[i].leading_zeros());
            }
        }
        0
    }

    /// The number of zero bits below the lowest set bit; `None` for zero.
    pub fn trailing_zeros(&self) -> Option<u32> {
        for i in 0..D {
            if self.0[i] != 0 {
                return Some(DIGIT * i as u32 + low_zeros(self.0[i]));
            }
        }
        None
    }

    /// Adds `other`, modulo 2^`BITS`; returns the carry.
    #[inline]
    pub fn add(&mut self, other: &Self) -> bool {
        let mut carry = 0;
        for i in 0..D {
            let t = u64::from(self.0[i]) + u64::from(other.0[i]) + carry;
            self.0[i] = t as u32;
            carry = t >> DIGIT;
        }
        carry != 0
    }

    /// Subtracts `other`, modulo 2^`BITS`; returns the borrow.
    #[inline]
    pub fn sub(&mut self, other: &Self) -> bool {
        let mut borrow = 0;
        for i in 0..D {
            let t = u64::from(self.0[i])
                .wrapping_sub(u64::from(other.0[i]))
                .wrapping_sub(borrow);
            self.0[i] = t as u32;
            borrow = (t >> DIGIT) & 1;
        }
        borrow != 0
    }

    /// Whether the value, read as signed in two's complement, is below zero.
    #[inline]
    pub fn is_negative(&self) -> bool {
        self.0[D - 1] >> (DIGIT - 1) != 0
    }

    /// Replaces the value by its negative, modulo 2^`BITS`.
    #[inline]
    pub fn negate(&mut self) {
        let mut carry = 1;
        for i in 0..D {
            let t = u64::from(!self.0[i]) + carry;
            self.0[i] = t as u32;
            carry = t >> DIGIT;
        }
    }

    /// Reads the value as signed in two's complement, leaves its absolute value and returns whether it was negative.
    #[inline]
    pub fn take_sign(&mut self) -> bool {
        let negative = self.is_negative();
        if negative {
            self.negate();
        }
        negative
    }

    /// Multiplies by 2^`bits`, modulo 2^`BITS`; returns whether a set bit was lost.
    pub fn shl(&mut self, bits: u32) -> bool {
        let lost = u64::from(self.bit_len()) + u64::from(bits) > u64::from(Self::BITS) && !self.is_zero();
        let (whole, part) = ((bits / DIGIT) as usize, bits % DIGIT);
        let mut i = D;
        while i > 0 {
            i -= 1;
            let high = if i >= whole { u64::from(self.0[i - whole]) } else { 0 };
            let low = if i > whole { u64::from(self.0[i - whole - 1]) } else { 0 };
            self.0[i] = (((high << DIGIT | low) << part) >> DIGIT) as u32;
        }
        lost
    }

    /// Divides by 2^`bits`, rounding down; returns whether a set bit was lost.
    pub fn shr(&mut self, bits: u32) -> bool {
        let lost = self.trailing_zeros().is_some_and(|zeros| zeros < bits);
        let (whole, part) = ((bits / DIGIT) as usize, bits % DIGIT);
        for i in 0..D {
            let low = if whole < D - i { u64::from(self.0[i + whole]) } else { 0 };
            let high = if whole < D - i - 1 {
                u64::from(self.0[i + whole + 1])
            } else {
                0
            };
            self.0[i] = ((high << DIGIT | low) >> part) as u32;
        }
        lost
    }

    /// Sets this to `a · b`. The sizes must add up (checked at compile time), so the product is exact.
    #[inline]
    pub fn set_mul<const A: usize, const B: usize>(&mut self, a: &Fixed<A>, b: &Fixed<B>) {
        const { assert!(D == A + B, "the size of a product is the sum of its operands' sizes") };
        let p = product(&a.0, &b.0);
        for i in 0..D {
            self.0[i] = p[i];
        }
    }

    /// Adds `a · b · 2^shift`, modulo 2^`BITS`. The product must not be longer than this value (checked at compile time);
    /// what the shift moves over the top is dropped.
    #[inline]
    pub fn add_mul<const A: usize, const B: usize>(&mut self, a: &Fixed<A>, b: &Fixed<B>, shift: u32) {
        const { assert!(D >= A + B, "the accumulator is at least as long as a product") };
        add_shifted(&mut self.0, &product(&a.0, &b.0), A + B, shift, false);
    }

    /// Subtracts `a · b · 2^shift`, modulo 2^`BITS`: [`add_mul`](Self::add_mul) with the other sign.
    #[inline]
    pub fn sub_mul<const A: usize, const B: usize>(&mut self, a: &Fixed<A>, b: &Fixed<B>, shift: u32) {
        const { assert!(D >= A + B, "the accumulator is at least as long as a product") };
        add_shifted(&mut self.0, &product(&a.0, &b.0), A + B, shift, true);
    }

    /// Adds `a · 2^shift`, modulo 2^`BITS`: one term without a product. `a` must not be longer than this value (checked
    /// at compile time); what the shift moves over the top is dropped.
    #[inline]
    pub fn add_shl<const A: usize>(&mut self, a: &Fixed<A>, shift: u32) {
        const { assert!(D >= A, "the accumulator is at least as long as a term") };
        add_shifted(&mut self.0, &a.0, A, shift, false);
    }

    /// Subtracts `a · 2^shift`, modulo 2^`BITS`: [`add_shl`](Self::add_shl) with the other sign.
    #[inline]
    pub fn sub_shl<const A: usize>(&mut self, a: &Fixed<A>, shift: u32) {
        const { assert!(D >= A, "the accumulator is at least as long as a term") };
        add_shifted(&mut self.0, &a.0, A, shift, true);
    }
}

/// The zero bits below the lowest set bit of `x`, which is not zero.
fn low_zeros(x: u32) -> u32 {
    DIGIT - 1 - (x & 0u32.wrapping_sub(x)).leading_zeros()
}

/// `a · b` in the first `A + B` digits; the others are zero.
#[inline(always)]
fn product<const A: usize, const B: usize>(a: &[u32; A], b: &[u32; B]) -> [u32; 2 * LONGEST] {
    const { assert!(A <= LONGEST && B <= LONGEST, "an operand has at most 8 words") };
    let mut out = [0; 2 * LONGEST];
    if A == B && A >= KARATSUBA {
        karatsuba(&mut out, a, b);
    } else {
        rows(&mut out, a, 0, A, b, 0, B);
    }
    out
}

/// `out[..n + m] = a[at..at + n] · b[bt..bt + m]`, row by row; `out` is zero before.
#[inline(always)]
fn rows<const P: usize, const A: usize, const B: usize>(
    out: &mut [u32; P],
    a: &[u32; A],
    at: usize,
    n: usize,
    b: &[u32; B],
    bt: usize,
    m: usize,
) {
    for i in 0..n {
        let x = u64::from(a[at + i]);
        let mut carry = 0;
        for j in 0..m {
            let t = x * u64::from(b[bt + j]) + u64::from(out[i + j]) + carry;
            out[i + j] = t as u32;
            carry = t >> DIGIT;
        }
        out[i + m] = carry as u32;
    }
}

/// `a · b` for operands of `2h` digits, by one step of Karatsuba: with a = a₁·Bʰ + a₀ and the same for b, the middle is
/// a₁b₁ + a₀b₀ − (a₁ − a₀)(b₁ − b₀).
///
/// One shared function for each size, not a copy at every use: as fast from 4 words up, and less code.
#[inline(never)]
fn karatsuba<const A: usize, const B: usize>(out: &mut [u32; 2 * LONGEST], a: &[u32; A], b: &[u32; B]) {
    let h = A / 2;
    let (mut low, mut high, mut cross) = ([0; LONGEST], [0; LONGEST], [0; LONGEST]);
    rows(&mut low, a, 0, h, b, 0, h);
    rows(&mut high, a, h, h, b, h, h);
    let (da, a_negative) = halves_apart(a, h);
    let (db, b_negative) = halves_apart(b, h);
    rows(&mut cross, &da, 0, h, &db, 0, h);
    for i in 0..2 * h {
        out[i] = low[i];
        out[2 * h + i] = high[i];
    }
    let mut carry = 0i64;
    for i in 0..2 * h {
        let sides = (low[i] as i64) + (high[i] as i64);
        let cross = cross[i] as i64;
        let middle = if a_negative == b_negative {
            sides - cross
        } else {
            sides + cross
        };
        let t = (out[h + i] as i64) + middle + carry;
        out[h + i] = t as u32;
        carry = t >> DIGIT;
    }
    // The whole product is in range, so the carry dies out before the end.
    for i in 3 * h..4 * h {
        let t = (out[i] as i64) + carry;
        out[i] = t as u32;
        carry = t >> DIGIT;
    }
}

/// `|a₁ − a₀|` for the halves of `h` digits, and whether a₁ < a₀.
#[inline(always)]
fn halves_apart<const A: usize>(a: &[u32; A], h: usize) -> ([u32; LONGEST / 2], bool) {
    let mut out = [0; LONGEST / 2];
    let mut borrow = 0;
    for i in 0..h {
        let t = u64::from(a[h + i]).wrapping_sub(u64::from(a[i])).wrapping_sub(borrow);
        out[i] = t as u32;
        borrow = (t >> DIGIT) & 1;
    }
    let negative = borrow != 0;
    if negative {
        let mut carry = 1;
        for i in 0..h {
            let t = u64::from(!out[i]) + carry;
            out[i] = t as u32;
            carry = t >> DIGIT;
        }
    }
    (out, negative)
}

/// `acc ± p[..n]·2^shift` (minus when `subtract` is set) in one pass, modulo 2^(32·D).
#[inline(always)]
fn add_shifted<const D: usize, const P: usize>(acc: &mut [u32; D], p: &[u32; P], n: usize, shift: u32, subtract: bool) {
    let (whole, part) = ((shift / DIGIT) as usize, shift % DIGIT);
    // `spill`: the bits of the digit before that the shift moved into this one. `carry`: the carry, or the borrow.
    let (mut spill, mut carry) = (0u64, 0u64);
    let mut k = 0;
    while k < n && whole + k < D {
        let v = u64::from(p[k]) << part | spill;
        spill = v >> DIGIT;
        let t = step(acc[whole + k], v & MASK, carry, subtract);
        acc[whole + k] = t as u32;
        carry = (t >> DIGIT) & 1;
        k += 1;
    }
    let mut i = whole.saturating_add(n);
    while i < D && (spill | carry) != 0 {
        let t = step(acc[i], spill, carry, subtract);
        acc[i] = t as u32;
        carry = (t >> DIGIT) & 1;
        spill = 0;
        i += 1;
    }
}

/// `x ± (v + carry)`: the new digit in the low half, the carry or borrow in the bit above it.
#[inline(always)]
fn step(x: u32, v: u64, carry: u64, subtract: bool) -> u64 {
    if subtract {
        u64::from(x).wrapping_sub(v).wrapping_sub(carry)
    } else {
        u64::from(x) + v + carry
    }
}

impl<const D: usize> Ord for Fixed<D> {
    fn cmp(&self, other: &Self) -> Ordering {
        let mut i = D;
        while i > 0 {
            i -= 1;
            if self.0[i] != other.0[i] {
                return if self.0[i] < other.0[i] {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
        }
        Ordering::Equal
    }
}

impl<const D: usize> PartialOrd for Fixed<D> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Hexadecimal, digit by digit.
impl<const D: usize> fmt::Debug for Fixed<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fixed(0x")?;
        for i in (0..D).rev() {
            write!(f, "{:08x}{}", self.0[i], if i == 0 { ")" } else { "_" })?;
        }
        Ok(())
    }
}
