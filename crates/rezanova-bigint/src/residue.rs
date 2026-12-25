// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Numbers modulo an odd number that stay in Montgomery form (BIGINT11 part A), for long chains of products.
//!
//! A residue modulo `m` is stored as the digits of `x·R mod m`, always fully reduced, with as many digits as `m` has.
//! `R` depends on the digit size of the build, so the stored digits do too: nothing here shows them.
//!
//! Beside the product (`montgomery`), every operation takes time in proportion to the length of the modulus.

use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;

use crate::limb::{LIMB_BITS, Limb, add_carry, low_digit, sub_borrow, to_u64};
use crate::montgomery::MontgomeryCtx;
use crate::nat;
use crate::repr::BigInt;

/// What a residue and its context have in common: 128 bits calculated from the length and all 64-bit words of the modulus,
/// so the same with either digit size.
///
/// Each word enters both halves, and every step can be undone, so two moduli of the same length that differ in one word
/// always have different marks. For any others an equal mark is as unlikely as chance makes it. The mark guards against
/// mistakes: it is not built to withstand someone who constructs two moduli with the same mark on purpose. (The first
/// version updated the halves apart, and the independent review built such a pair in seconds.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Mark([u64; 2]);

/// Two rounds of mixing, each step of which can be undone.
fn mix(mut a: u64, mut b: u64) -> (u64, u64) {
    for _ in 0..2 {
        a = a.wrapping_add(b);
        b = b.rotate_left(23) ^ a;
        a = a.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
        b = b.wrapping_mul(0x1656_67b1_9e37_79f9);
        a ^= a >> 29;
        b ^= b >> 32;
    }
    (a, b)
}

impl Mark {
    pub(crate) fn of(modulus: &BigInt) -> Mark {
        let bits = modulus.bit_len();
        let (mut a, mut b) = (bits ^ 0x243f_6a88_85a3_08d3, !bits ^ 0x1319_8a2e_0370_7344);
        let (_, digits) = modulus.parts();
        for word in digits.slice().chunks((64 / LIMB_BITS) as usize) {
            let mut w = 0;
            for &d in word.iter().rev() {
                w = (w << (LIMB_BITS / 2) << (LIMB_BITS / 2)) | to_u64(d);
            }
            a ^= w;
            b ^= w.rotate_left(32).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            (a, b) = mix(a, b);
        }
        // Once more, so that the last word is mixed as well as the others.
        let (a, b) = mix(a, b);
        Mark([a, b])
    }
}

/// A number modulo the modulus of the [`MontgomeryCtx`] that made it, kept in Montgomery form. The context has all its
/// operations.
///
/// **A residue belongs to its modulus.** Every operation refuses one of another modulus and panics, in every build. Two
/// contexts of the same modulus belong together. The test compares a 128-bit mark of the modulus: two moduli of the same
/// length that differ in one 64-bit word are always told apart, others by chance with all but a vanishing probability.
/// It guards against mistakes, not against someone who builds two moduli with the same mark on purpose.
///
/// `==` compares two residues without leaving the form; residues of different moduli are never equal. The digits inside
/// depend on the build, so there is no `Hash` and no way to see them: [`leave`](MontgomeryCtx::leave) gives the number.
#[derive(PartialEq, Eq)]
pub struct Residue {
    /// `x·R mod m`, as many digits as the modulus has.
    digits: Vec<Limb>,
    mark: Mark,
}

impl Clone for Residue {
    fn clone(&self) -> Self {
        Residue {
            digits: self.digits.clone(),
            mark: self.mark,
        }
    }

    /// Uses the memory that `self` has.
    fn clone_from(&mut self, other: &Self) {
        self.digits.clone_from(&other.digits);
        self.mark = other.mark;
    }
}

impl fmt::Debug for Residue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Residue(..)")
    }
}

/// Working memory for the operations of a [`MontgomeryCtx`], so that a long chain asks for none.
///
/// It belongs to no modulus: one may serve several contexts in turn. It grows when needed, and what it held before never
/// matters.
#[derive(Clone, Default)]
pub struct MontScratch {
    /// For the product.
    pub(crate) wide: Vec<Limb>,
    /// For a result that takes the place of an operand: it changes places with the digits of residues, so it never needs
    /// more digits than a residue has.
    out: Vec<Limb>,
    /// For a product with a small number; never given to a residue.
    more: Vec<Limb>,
    times: Vec<Limb>,
}

impl fmt::Debug for MontScratch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MontScratch(..)")
    }
}

/// `x −= y` for equally many digits, modulo `B^n`; the borrow out of the top.
fn sub_wrapping(x: &mut [Limb], y: &[Limb]) -> Limb {
    let mut borrow = 0;
    for i in 0..y.len() {
        (x[i], borrow) = sub_borrow(x[i], y[i], borrow);
    }
    borrow
}

/// Subtracts `m` once from `over·B^n + x` when that is at least `m`; `x` has as many digits as `m`.
pub(crate) fn reduce_once(x: &mut [Limb], over: Limb, m: &[Limb]) {
    if over != 0 || x.iter().rev().cmp(m.iter().rev()) != Ordering::Less {
        sub_wrapping(x, m);
    }
}

/// Bits `from` to `from + 63` of `x`.
fn window(x: &[Limb], from: u64) -> u64 {
    let (first, part) = (
        (from / u64::from(LIMB_BITS)) as usize,
        (from % u64::from(LIMB_BITS)) as u32,
    );
    let mut out = 0;
    let mut filled = 0;
    let mut i = first;
    while filled < 64 && i < x.len() {
        let d = to_u64(x[i]);
        if i == first {
            out = d >> part;
            filled = LIMB_BITS - part;
        } else {
            out |= d << filled;
            filled += LIMB_BITS;
        }
        i += 1;
    }
    out
}

impl MontgomeryCtx {
    fn check(&self, x: &Residue) {
        assert!(x.mark == self.mark, "a residue of another modulus");
    }

    fn residue(&self, digits: Vec<Limb>) -> Residue {
        Residue {
            digits,
            mark: self.mark,
        }
    }

    /// Makes `out` a copy of `x`, in its own memory.
    fn copy(&self, out: &mut Residue, x: &Residue) {
        self.check(x);
        out.clone_from(x);
    }

    // ---- in and out ----

    /// The residue of any integer, also of a negative one or one above the modulus.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, MontgomeryCtx};
    /// let ctx = MontgomeryCtx::new(&BigInt::from(101)).unwrap();
    /// assert_eq!(ctx.leave(&ctx.enter(&BigInt::from(-1))), BigInt::from(100));
    /// ```
    pub fn enter(&self, a: &BigInt) -> Residue {
        let mut out = self.residue(Vec::new());
        self.enter_into(&mut out, a, &mut MontScratch::default());
        out
    }

    /// [`enter`](Self::enter) into the memory of `out`, whatever that held. It asks for more only when `a` must be divided
    /// by the modulus first.
    pub fn enter_into(&self, out: &mut Residue, a: &BigInt, scratch: &mut MontScratch) {
        self.reduce_into(&mut scratch.out, a);
        self.product_into(&mut out.digits, &scratch.out, &self.r2, &mut scratch.wide);
        out.mark = self.mark;
    }

    /// The number, from 0 to the modulus less 1.
    pub fn leave(&self, x: &Residue) -> BigInt {
        self.check(x);
        self.leave_form(&x.digits)
    }

    // ---- constants and tests ----

    /// The residue of 0.
    pub fn zero(&self) -> Residue {
        self.residue(alloc::vec![0; self.m.len()])
    }

    /// The residue of 1.
    pub fn one(&self) -> Residue {
        self.residue(self.one.clone())
    }

    /// The residue of −1.
    pub fn minus_one(&self) -> Residue {
        let mut x = self.one();
        self.neg_assign(&mut x);
        x
    }

    /// Whether `x` is 0.
    pub fn is_zero(&self, x: &Residue) -> bool {
        self.check(x);
        x.digits.iter().all(|&d| d == 0)
    }

    /// Whether `x` is 1.
    pub fn is_one(&self, x: &Residue) -> bool {
        self.check(x);
        x.digits == self.one
    }

    /// Whether `x` is −1.
    pub fn is_minus_one(&self, x: &Residue) -> bool {
        self.check(x);
        // x + 1 = m, digit by digit. Both are below m, so no carry leaves the top when the digits match.
        let mut carry = 0;
        let mut same = true;
        for i in 0..self.m.len() {
            let sum;
            (sum, carry) = add_carry(x.digits[i], self.one[i], carry);
            same &= sum == self.m[i];
        }
        same
    }

    // ---- products ----

    /// `out = a · b`. What `out` held does not matter.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, MontScratch, MontgomeryCtx};
    /// let ctx = MontgomeryCtx::new(&BigInt::from(101)).unwrap();
    /// let (a, b) = (ctx.enter(&BigInt::from(20)), ctx.enter(&BigInt::from(6)));
    /// let (mut x, mut scratch) = (ctx.zero(), MontScratch::default());
    /// ctx.mul_into(&mut x, &a, &b, &mut scratch);
    /// assert_eq!(ctx.leave(&x), BigInt::from(19));
    /// ```
    pub fn mul_into(&self, out: &mut Residue, a: &Residue, b: &Residue, scratch: &mut MontScratch) {
        self.check(a);
        self.check(b);
        self.product_into(&mut out.digits, &a.digits, &b.digits, &mut scratch.wide);
        out.mark = self.mark;
    }

    /// `x = x · b`.
    pub fn mul_assign(&self, x: &mut Residue, b: &Residue, scratch: &mut MontScratch) {
        self.check(x);
        self.check(b);
        self.product_into(&mut scratch.out, &x.digits, &b.digits, &mut scratch.wide);
        core::mem::swap(&mut x.digits, &mut scratch.out);
    }

    /// `out = a²`. What `out` held does not matter.
    pub fn square_into(&self, out: &mut Residue, a: &Residue, scratch: &mut MontScratch) {
        self.mul_into(out, a, a, scratch);
    }

    /// `x = x²`.
    pub fn square_assign(&self, x: &mut Residue, scratch: &mut MontScratch) {
        self.check(x);
        self.product_into(&mut scratch.out, &x.digits, &x.digits, &mut scratch.wide);
        core::mem::swap(&mut x.digits, &mut scratch.out);
    }

    /// `out = a · k` for a small number, much faster than a product when `k` is below 2^32 in size. What `out` held does
    /// not matter.
    pub fn mul_small_into(&self, out: &mut Residue, a: &Residue, k: i64, scratch: &mut MontScratch) {
        self.copy(out, a);
        self.mul_small_assign(out, k, scratch);
    }

    /// `x = x · k` for a small number.
    pub fn mul_small_assign(&self, x: &mut Residue, k: i64, scratch: &mut MontScratch) {
        self.check(x);
        let size = k.unsigned_abs();
        let (high, low) = (size >> 32, size & 0xffff_ffff);
        let MontScratch { wide, more, times, .. } = scratch;
        if high == 0 {
            self.times(&mut x.digits, low, wide, times);
        } else {
            // x·k = (x·high)·2^16·2^16 + x·low
            more.clone_from(&x.digits);
            self.times(more, low, wide, times);
            for factor in [high, 1 << 16, 1 << 16] {
                self.times(&mut x.digits, factor, wide, times);
            }
            let carry = nat::add::add_in_place(&mut x.digits, more);
            reduce_once(&mut x.digits, carry, &self.m);
        }
        if k < 0 {
            self.neg_assign(x);
        }
    }

    /// `x = x · k mod m` for `k < 2^32`, with two working buffers.
    ///
    /// The quotient by `m` is below 2^32 too. It is estimated from the top 32 bits of `m`, never too large and at most 3 too
    /// small.
    fn times(&self, x: &mut [Limb], k: u64, product: &mut Vec<Limb>, multiple: &mut Vec<Limb>) {
        let m = &self.m;
        let n = m.len();
        let scaled = |buffer: &mut Vec<Limb>, digits: &[Limb], factor: u64| {
            buffer.clear();
            buffer.resize(n + 1, 0);
            buffer[n] = nat::mul::mul_limb_add_in_place(&mut buffer[..n], digits, low_digit(factor));
        };
        scaled(product, x, k);
        let from = nat::bit_len(m).saturating_sub(32);
        let (top, divisor) = (window(product, from), window(m, from));
        // The bits of `m` below the window count as if they were all 1.
        let quotient = top / if from == 0 { divisor } else { divisor + 1 };
        scaled(multiple, m, quotient);
        sub_wrapping(product, multiple);
        while product[n] != 0 || product[..n].iter().rev().cmp(m.iter().rev()) != Ordering::Less {
            let borrow = sub_wrapping(&mut product[..n], m);
            product[n] = product[n].wrapping_sub(borrow);
        }
        x.copy_from_slice(&product[..n]);
    }

    // ---- sums ----

    /// `out = a + b`. What `out` held does not matter.
    pub fn add_into(&self, out: &mut Residue, a: &Residue, b: &Residue) {
        self.copy(out, a);
        self.add_assign(out, b);
    }

    /// `x = x + b`.
    pub fn add_assign(&self, x: &mut Residue, b: &Residue) {
        self.check(x);
        self.check(b);
        let carry = nat::add::add_in_place(&mut x.digits, &b.digits);
        reduce_once(&mut x.digits, carry, &self.m);
    }

    /// `out = a − b`. What `out` held does not matter.
    pub fn sub_into(&self, out: &mut Residue, a: &Residue, b: &Residue) {
        self.copy(out, a);
        self.sub_assign(out, b);
    }

    /// `x = x − b`.
    pub fn sub_assign(&self, x: &mut Residue, b: &Residue) {
        self.check(x);
        self.check(b);
        if sub_wrapping(&mut x.digits, &b.digits) != 0 {
            // The carry out of the top undoes the borrow.
            nat::add::add_in_place(&mut x.digits, &self.m);
        }
    }

    /// `out = −a`. What `out` held does not matter.
    pub fn neg_into(&self, out: &mut Residue, a: &Residue) {
        self.copy(out, a);
        self.neg_assign(out);
    }

    /// `x = −x`.
    pub fn neg_assign(&self, x: &mut Residue) {
        if !self.is_zero(x) {
            nat::add::rsub_in_place(&mut x.digits, &self.m);
        }
    }

    /// `out = 2a`. What `out` held does not matter.
    pub fn double_into(&self, out: &mut Residue, a: &Residue) {
        self.copy(out, a);
        self.double_assign(out);
    }

    /// `x = 2x`.
    pub fn double_assign(&self, x: &mut Residue) {
        self.check(x);
        self.double_digits(&mut x.digits);
    }

    fn double_digits(&self, x: &mut [Limb]) {
        let mut top = 0;
        for d in x.iter_mut() {
            let next = *d >> (LIMB_BITS - 1);
            *d = (*d << 1) | top;
            top = next;
        }
        reduce_once(x, top, &self.m);
    }

    /// `out = a / 2`, the residue whose double is `a`. What `out` held does not matter.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, MontgomeryCtx};
    /// let ctx = MontgomeryCtx::new(&BigInt::from(101)).unwrap();
    /// let mut x = ctx.zero();
    /// ctx.halve_into(&mut x, &ctx.one());
    /// assert_eq!(ctx.leave(&x), BigInt::from(51)); // 2 · 51 = 102
    /// ```
    pub fn halve_into(&self, out: &mut Residue, a: &Residue) {
        self.copy(out, a);
        self.halve_assign(out);
    }

    /// `x = x / 2`.
    pub fn halve_assign(&self, x: &mut Residue) {
        self.check(x);
        // Of x and x + m one is even, because m is odd.
        let mut top = if x.digits[0] & 1 == 1 {
            nat::add::add_in_place(&mut x.digits, &self.m)
        } else {
            0
        };
        for d in x.digits.iter_mut().rev() {
            let next = *d & 1;
            *d = (*d >> 1) | (top << (LIMB_BITS - 1));
            top = next;
        }
    }

    // ---- powers and the inverse ----

    /// `out = base^e`; `None` for a negative exponent, and `out` stays as it was. Any base to the power 0 is 1. It asks
    /// for memory, for a table of small powers.
    pub fn pow_into(&self, out: &mut Residue, base: &Residue, e: &BigInt, scratch: &mut MontScratch) -> Option<()> {
        self.check(base);
        if e.is_negative() {
            return None;
        }
        out.digits = self.power(&base.digits, e, &mut scratch.wide);
        out.mark = self.mark;
        Some(())
    }

    /// [`pow_into`](Self::pow_into) for an exponent of one word.
    pub fn pow_u64_into(&self, out: &mut Residue, base: &Residue, e: u64, scratch: &mut MontScratch) {
        self.check(base);
        out.digits = self.power(&base.digits, &BigInt::from(e), &mut scratch.wide);
        out.mark = self.mark;
    }

    /// `2^e`; `None` for a negative exponent. Faster than a power of another base: a step doubles instead of multiplying.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, MontgomeryCtx};
    /// let m = &BigInt::ONE.shl(127) - &BigInt::ONE; // a prime
    /// let ctx = MontgomeryCtx::new(&m).unwrap();
    /// let e = &m - &BigInt::ONE;
    /// assert!(ctx.is_one(&ctx.pow2(&e).unwrap()));
    /// ```
    pub fn pow2(&self, e: &BigInt) -> Option<Residue> {
        if e.is_negative() {
            return None;
        }
        // As many bits of the exponent as give a power below the modulus, at once.
        let most = nat::bit_len(&self.m) - 1;
        let (mut start, mut left) = (0, e.bit_len());
        while left > 0 {
            let next = 2 * start + u64::from(e.bit(left - 1));
            if next > most {
                break;
            }
            start = next;
            left -= 1;
        }
        let mut x = self.enter(&BigInt::ONE.shl(start));
        let scratch = &mut MontScratch::default();
        while left > 0 {
            left -= 1;
            self.square_assign(&mut x, scratch);
            if e.bit(left) {
                self.double_assign(&mut x);
            }
        }
        Some(x)
    }

    /// The residue whose product with `x` is 1.
    ///
    /// ```
    /// use rezanova_bigint::{BigInt, MontgomeryCtx};
    /// let ctx = MontgomeryCtx::new(&BigInt::from(15)).unwrap();
    /// let x = ctx.invert(&ctx.enter(&BigInt::from(2))).unwrap();
    /// assert_eq!(ctx.leave(&x), BigInt::from(8)); // 2 · 8 = 16
    /// assert_eq!(ctx.invert(&ctx.enter(&BigInt::from(6))), Err(BigInt::from(3)));
    /// ```
    ///
    /// # Errors
    /// When there is none: the greatest common divisor of the number and the modulus, which is above 1. For 0 that is the
    /// modulus itself.
    pub fn invert(&self, x: &Residue) -> Result<Residue, BigInt> {
        let (g, s, _) = self.leave(x).ext_gcd(self.modulus());
        if g.is_one() { Ok(self.enter(&s)) } else { Err(g) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from_words(words: &[u64]) -> BigInt {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        BigInt::from_le_bytes(false, &bytes)
    }

    /// Fixed for good, and the same with both digit sizes: the mark is part of what a residue of one build is.
    #[test]
    fn the_mark_is_fixed() {
        let cases: [(BigInt, [u64; 2]); 3] = [
            (BigInt::from(3), [0xef9b_e712_2eff_f5b8, 0xa053_3ae2_93d2_67a9]),
            (from_words(&[1, 1]), [0x5bc2_0c61_3b28_ce42, 0xde0a_0ee1_2f4c_01c3]),
            (
                from_words(&[u64::MAX, u64::MAX, 7]),
                [0x0bf6_25e0_ea51_b837, 0x3b01_f9fc_a219_d372],
            ),
        ];
        for (m, want) in cases {
            assert_eq!(Mark::of(&m).0, want, "{m}");
        }
    }

    /// Pairs that a weaker mark would not tell apart: the colliding pair that the independent review built against the
    /// first version, words in another order, and moduli that differ only in their length.
    #[test]
    fn the_mark_tells_hard_pairs_apart() {
        let pairs = [
            (
                from_words(&[1, 0xe5f4_5bd6_dd6f_96be, 7, 1 << 63]),
                from_words(&[1, 0xd3cf_5bd6_dd6f_96be, 0xd6ad_0000_d6ad_0007, 1 << 63]),
            ),
            (from_words(&[1, 2, 3]), from_words(&[1, 3, 2])),
            (from_words(&[5, 0, 0, 1]), from_words(&[5, 0, 1])),
            (from_words(&[7, 9]), from_words(&[9, 7])),
        ];
        for (m, n) in pairs {
            assert_ne!(Mark::of(&m), Mark::of(&n), "{m} and {n}");
        }
    }

    /// A long chain keeps using the same buffers: no new one, and none given back, after the first round.
    #[test]
    fn a_chain_uses_the_same_buffers() {
        let m = &(&BigInt::ONE.shl(1000) + &BigInt::from(0x1234_5677));
        let ctx = MontgomeryCtx::new(m).unwrap();
        let s = &mut MontScratch::default();
        let (mut x, mut y, mut z, mut t) = (
            ctx.enter(&(m - &BigInt::ONE)),
            ctx.enter(&BigInt::from(77)),
            ctx.enter(&BigInt::from(5)),
            ctx.zero(),
        );
        let round = |x: &mut Residue, y: &mut Residue, z: &mut Residue, t: &mut Residue, s: &mut MontScratch| {
            ctx.mul_assign(x, y, s);
            ctx.square_assign(y, s);
            ctx.square_into(t, z, s);
            ctx.mul_into(z, t, x, s);
            ctx.add_into(t, x, y);
            ctx.halve_assign(t);
            ctx.mul_small_assign(x, 13, s);
            ctx.mul_small_into(z, t, i64::MIN, s);
            ctx.sub_assign(y, x);
            ctx.neg_assign(z);
            ctx.double_assign(t);
            core::mem::swap(x, t);
        };
        round(&mut x, &mut y, &mut z, &mut t, s);
        let buffers = |x: &Residue, y: &Residue, z: &Residue, t: &Residue, s: &MontScratch| {
            let mut all: Vec<usize> = [
                &x.digits, &y.digits, &z.digits, &t.digits, &s.wide, &s.out, &s.more, &s.times,
            ]
            .iter()
            .map(|v| v.as_ptr() as usize)
            .collect();
            all.sort_unstable();
            all
        };
        let first = buffers(&x, &y, &z, &t, s);
        for _ in 0..50 {
            round(&mut x, &mut y, &mut z, &mut t, s);
            assert_eq!(buffers(&x, &y, &z, &t, s), first);
        }
    }

    /// A small product whose result is exactly a multiple of the modulus, which has more than 32 bits.
    #[test]
    fn a_small_product_can_end_at_zero() {
        // 2^32 + 1 = 641 · 6,700,417, and a modulus of more than one word with the same factor.
        for (m, x, k) in [
            (BigInt::from((1_i64 << 32) + 1), BigInt::from(6_700_417), 641),
            (
                &BigInt::from(641).shl(100) * &BigInt::from(3) + &BigInt::from(641 * 5),
                &BigInt::ONE.shl(100) * &BigInt::from(3) + &BigInt::from(5),
                641,
            ),
        ] {
            let ctx = MontgomeryCtx::new(&m).unwrap();
            let mut y = ctx.enter(&x);
            ctx.mul_small_assign(&mut y, k, &mut MontScratch::default());
            assert!(ctx.is_zero(&y) && y == ctx.zero(), "{x} · {k} modulo {m}");
        }
    }
}
