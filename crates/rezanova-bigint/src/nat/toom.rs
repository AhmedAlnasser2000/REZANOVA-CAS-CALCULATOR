// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Toom–Cook multiplication: Toom-3 for balanced operands (evaluation at 0, 1, −1, −2, ∞ with Bodrato's
//! interpolation sequence, "Towards Optimal Toom-Cook Multiplication for Univariate and Multivariate Polynomials in
//! Characteristic 2 and 0", WAIFI 2007), its squaring, and the unbalanced Toom-32 (3 × 2 pieces; points 0, 1, −1, ∞)
//! and Toom-42 (4 × 2 pieces; points 0, 1, −1, 2, ∞). Values at the points are signed; the product's coefficients
//! are not, so the recomposition only adds. Every division in the interpolation is exact: by 2 a shift, by an odd
//! `d` a multiplication by `d⁻¹` modulo `B` ([`divexact_by_odd_in_place`]). Toom-4 (`toom4.rs`) shares these helpers.
//!
//! Nothing is allocated (W0A-3 BIGINT2 part 2b): every temporary lives in the top-level call's scratch buffer
//! ([`super::mul::scratch_len`]). The values at the points take `k + 1`-digit slices and the point products
//! `2k + 2`-digit slices with a sign flag ([`Signed`]), interpolated in place; `r(0)` and `r(∞)` are written straight
//! into `out` at their offsets, and the middle coefficients are added there last.

use core::cmp::Ordering;

use super::add::add_in_place;
use super::karatsuba::{abs_diff_into, cmp_unnormalized, sub_in_place};
use super::mul::{mul_basecase_into, mul_into, sqr_into};
use super::trimmed;
use crate::limb::{LIMB_BITS, Limb, mul_wide, sub_borrow};

/// `d⁻¹ mod B` for odd `d` (Newton's iteration: each step doubles the correct low bits).
pub(super) const fn inverse_mod_b(d: Limb) -> Limb {
    let (mut inv, two): (Limb, Limb) = (1, 2);
    let mut i = 0;
    while i < 7 {
        inv = inv.wrapping_mul(two.wrapping_sub(d.wrapping_mul(inv)));
        i += 1;
    }
    inv
}

/// `3⁻¹ mod B`: `0xAAAA…AAAB`.
pub(super) const INV3: Limb = inverse_mod_b(3);

/// `x / d` in place for a multiple of the odd single digit `d`, with `inv = d⁻¹ mod B` (Hensel division from the
/// low digit up).
pub(super) fn divexact_by_odd_in_place(x: &mut [Limb], d: Limb, inv: Limb) {
    let mut c: Limb = 0;
    for digit in x.iter_mut() {
        let (l, borrow) = digit.overflowing_sub(c);
        let q = l.wrapping_mul(inv);
        *digit = q;
        c = mul_wide(q, d).1 + Limb::from(borrow);
    }
    debug_assert_eq!(c, 0, "an exact division by {d} of a non-multiple");
}

/// `x / 3` in place for a multiple of 3.
fn divexact_by3_in_place(x: &mut [Limb]) {
    divexact_by_odd_in_place(x, 3, INV3);
}

/// `x ← y − x` in place, for `y ≥ x` as numbers (`y` fits in `x`'s width).
fn rsub_in_place(x: &mut [Limb], y: &[Limb]) {
    debug_assert!(y.len() <= x.len());
    let mut borrow = 0;
    for (i, d) in x.iter_mut().enumerate() {
        let (r, b) = sub_borrow(y.get(i).copied().unwrap_or(0), *d, borrow);
        *d = r;
        borrow = b;
    }
    debug_assert_eq!(borrow, 0);
}

/// `x ← x · 2^bits` in place, `0 < bits < LIMB_BITS` (the result fits).
pub(super) fn shl_in_place(x: &mut [Limb], bits: u32) {
    let mut carry = 0;
    for d in x.iter_mut() {
        let next = *d >> (LIMB_BITS - bits);
        *d = (*d << bits) | carry;
        carry = next;
    }
    debug_assert_eq!(carry, 0, "a shifted value outgrew its slice");
}

/// `x ← x / 2` in place, for even `x`.
fn half_in_place(x: &mut [Limb]) {
    debug_assert!(x.first().is_none_or(|d| d & 1 == 0), "halving an odd value");
    let mut top = 0;
    for d in x.iter_mut().rev() {
        let next = *d & 1;
        *d = (*d >> 1) | (top << (LIMB_BITS - 1));
        top = next;
    }
}

fn is_zero(x: &[Limb]) -> bool {
    x.iter().all(|&d| d == 0)
}

/// `dst ← src` (zero digits above `src`; `trimmed(src)` fits).
pub(super) fn copy_into(dst: &mut [Limb], src: &[Limb]) {
    let src = trimmed(src);
    dst[..src.len()].copy_from_slice(src);
    dst[src.len()..].fill(0);
}

/// `out[at..] += c` (the sum fits).
pub(super) fn add_at(out: &mut [Limb], at: usize, c: &[Limb]) {
    let c = trimmed(c);
    debug_assert!(c.len() <= out.len() - at, "a coefficient outgrew the product");
    let carry = add_in_place(&mut out[at..], c);
    debug_assert_eq!(carry, 0);
}

/// A signed value in a fixed-width slice of scratch: a sign and a magnitude that may carry zero digits on top (zero
/// is never negative). Every value the interpolations form fits its slice.
pub(super) struct Signed<'a> {
    pub(super) neg: bool,
    pub(super) mag: &'a mut [Limb],
}

impl<'a> Signed<'a> {
    pub(super) fn new(neg: bool, mag: &'a mut [Limb]) -> Self {
        let neg = neg && !is_zero(mag);
        Signed { neg, mag }
    }

    /// `self ← self + (−1)^yneg · |y|`.
    pub(super) fn add(&mut self, yneg: bool, y: &[Limb]) {
        let y = trimmed(y);
        if y.is_empty() {
            return;
        }
        debug_assert!(y.len() <= self.mag.len(), "an operand outgrew the slice");
        if self.neg == yneg {
            let carry = add_in_place(self.mag, y);
            debug_assert_eq!(carry, 0, "a sum outgrew its slice");
        } else if cmp_unnormalized(self.mag, y) != Ordering::Less {
            sub_in_place(self.mag, y);
        } else {
            rsub_in_place(self.mag, y);
            self.neg = yneg;
        }
        if self.neg && is_zero(self.mag) {
            self.neg = false;
        }
    }

    /// `self ← self − (−1)^yneg · |y|`.
    pub(super) fn sub(&mut self, yneg: bool, y: &[Limb]) {
        self.add(!yneg, y);
    }

    /// `self ← self + other`.
    pub(super) fn plus(&mut self, other: &Signed<'_>) {
        self.add(other.neg, other.mag);
    }

    /// `self ← self − other`.
    pub(super) fn minus(&mut self, other: &Signed<'_>) {
        self.sub(other.neg, other.mag);
    }

    pub(super) fn negate(&mut self) {
        self.neg = !self.neg && !is_zero(self.mag);
    }

    pub(super) fn half(&mut self) {
        half_in_place(self.mag);
    }

    pub(super) fn third(&mut self) {
        divexact_by3_in_place(self.mag);
    }

    /// `self ← self / d` for a multiple of the odd digit `d`, with `inv = d⁻¹ mod B`.
    pub(super) fn divexact(&mut self, d: Limb, inv: Limb) {
        divexact_by_odd_in_place(self.mag, d, inv);
    }

    pub(super) fn shl(&mut self, bits: u32) {
        shl_in_place(self.mag, bits);
    }

    /// The magnitude of a value that must be non-negative (a product coefficient).
    pub(super) fn coefficient(&self) -> &[Limb] {
        debug_assert!(!self.neg, "a product coefficient came out negative");
        self.mag
    }
}

/// `out ← |x| · |y|` over all of `out`, sub-products with `scratch`.
pub(super) fn product_into(out: &mut [Limb], x: &[Limb], y: &[Limb], scratch: &mut [Limb]) {
    let (x, y) = (trimmed(x), trimmed(y));
    if x.is_empty() || y.is_empty() {
        out.fill(0);
        return;
    }
    let (long, short) = if x.len() >= y.len() { (x, y) } else { (y, x) };
    let n = long.len() + short.len();
    mul_into(&mut out[..n], long, short, scratch);
    out[n..].fill(0);
}

/// `out ← x²` over all of `out`.
pub(super) fn square_into(out: &mut [Limb], x: &[Limb], scratch: &mut [Limb]) {
    let x = trimmed(x);
    if x.is_empty() {
        out.fill(0);
        return;
    }
    sqr_into(&mut out[..2 * x.len()], x, scratch);
    out[2 * x.len()..].fill(0);
}

/// The values of `x₀ + x₁t + x₂t²` at 1, −1 and −2 into `k + 1`-digit slices; returns the signs at −1 and −2.
fn evaluate3(
    p1: &mut [Limb],
    pm1: &mut [Limb],
    pm2: &mut [Limb],
    x0: &[Limb],
    x1: &[Limb],
    x2: &[Limb],
) -> (bool, bool) {
    copy_into(p1, x0);
    add_at(p1, 0, x2);
    let neg1 = abs_diff_into(pm1, p1, x1);
    add_at(p1, 0, x1);
    copy_into(pm2, pm1);
    // x(−2) = 2·(x(−1) + x₂) − x₀.
    let mut m2 = Signed::new(neg1, pm2);
    m2.add(false, x2);
    m2.shl(1);
    m2.sub(false, x0);
    (neg1, m2.neg)
}

/// Bodrato's interpolation for Toom-3, in place: from `r(1), r(−1), r(−2)` and `r(0) = out[..2k]`,
/// `r(∞) = out[4k..]`, adds the coefficients `c₁, c₂, c₃` at their offsets. `tmp` holds `2k + 2` digits.
fn interpolate3(
    out: &mut [Limb],
    k: usize,
    mut r1: Signed<'_>,
    mut rm1: Signed<'_>,
    mut r3: Signed<'_>,
    tmp: &mut [Limb],
) {
    {
        let (r0, rinf) = (&out[..2 * k], &out[4 * k..]);
        // r₃ = (r(−2) − r(1))/3, r₁ = (r(1) − r(−1))/2, r₂ = r(−1) − r(0).
        r3.minus(&r1);
        r3.third();
        r1.minus(&rm1);
        r1.half();
        rm1.sub(false, r0);
        // r₃ = (r₂ − r₃)/2 + 2·r(∞), r₂ = r₂ + r₁ − r(∞), r₁ = r₁ − r₃.
        r3.negate();
        r3.plus(&rm1);
        r3.half();
        copy_into(tmp, rinf);
        shl_in_place(tmp, 1);
        r3.add(false, tmp);
        rm1.plus(&r1);
        rm1.sub(false, rinf);
        r1.minus(&r3);
    }
    add_at(out, k, r1.coefficient());
    add_at(out, 2 * k, rm1.coefficient());
    add_at(out, 3 * k, r3.coefficient());
}

/// `out = a · b` by Toom-3, for `a.len() ≥ b.len() > 2·⌈a.len()/3⌉`; `out.len() == a.len() + b.len()`.
pub fn toom3_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(3);
    debug_assert!(an >= bn && out.len() == an + bn);
    if bn <= 2 * k || an <= 2 * k {
        debug_assert!(false, "toom3 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (ev, rest) = scratch.split_at_mut(6 * (k + 1));
    let (r, rest) = rest.split_at_mut(3 * (2 * k + 2));
    let (r1, r) = r.split_at_mut(2 * k + 2);
    let (rm1, rm2) = r.split_at_mut(2 * k + 2);
    let (n1, n2) = {
        let (pa, pb) = ev.split_at_mut(3 * (k + 1));
        let (pa1, pa) = pa.split_at_mut(k + 1);
        let (pam1, pam2) = pa.split_at_mut(k + 1);
        let (pb1, pb) = pb.split_at_mut(k + 1);
        let (pbm1, pbm2) = pb.split_at_mut(k + 1);
        let (sa1, sa2) = evaluate3(pa1, pam1, pam2, &a[..k], &a[k..2 * k], &a[2 * k..]);
        let (sb1, sb2) = evaluate3(pb1, pbm1, pbm2, &b[..k], &b[k..2 * k], &b[2 * k..]);
        product_into(r1, pa1, pb1, rest);
        product_into(rm1, pam1, pbm1, rest);
        product_into(rm2, pam2, pbm2, rest);
        (sa1 != sb1, sa2 != sb2)
    };
    product_into(&mut out[..2 * k], &a[..k], &b[..k], rest);
    out[2 * k..4 * k].fill(0);
    product_into(&mut out[4 * k..], &a[2 * k..], &b[2 * k..], rest);
    let (r1, rm1, rm2) = (Signed::new(false, r1), Signed::new(n1, rm1), Signed::new(n2, rm2));
    interpolate3(out, k, r1, rm1, rm2, &mut ev[..2 * k + 2]);
}

/// `out = a²` by Toom-3, for `a.len() ≥ 3`; `out.len() == 2·a.len()`.
pub fn toom3_sqr_into(out: &mut [Limb], a: &[Limb], scratch: &mut [Limb]) {
    let n = a.len();
    let k = n.div_ceil(3);
    debug_assert!(out.len() == 2 * n);
    if n <= 2 * k {
        debug_assert!(false, "toom3 square of {n} digits");
        return mul_basecase_into(out, a, a);
    }
    let (ev, rest) = scratch.split_at_mut(3 * (k + 1));
    let (r, rest) = rest.split_at_mut(3 * (2 * k + 2));
    let (r1, r) = r.split_at_mut(2 * k + 2);
    let (rm1, rm2) = r.split_at_mut(2 * k + 2);
    {
        let (p1, p) = ev.split_at_mut(k + 1);
        let (pm1, pm2) = p.split_at_mut(k + 1);
        evaluate3(p1, pm1, pm2, &a[..k], &a[k..2 * k], &a[2 * k..]);
        square_into(r1, p1, rest);
        square_into(rm1, pm1, rest);
        square_into(rm2, pm2, rest);
    }
    square_into(&mut out[..2 * k], &a[..k], rest);
    out[2 * k..4 * k].fill(0);
    square_into(&mut out[4 * k..], &a[2 * k..], rest);
    let (r1, rm1, rm2) = (Signed::new(false, r1), Signed::new(false, rm1), Signed::new(false, rm2));
    interpolate3(out, k, r1, rm1, rm2, &mut ev[..2 * k + 2]);
}

/// From `r(1)` and `r(−1)` of a product, `d = (r(1) − r(−1))/2` (the odd coefficients' sum) in `r1` and
/// `s = (r(1) + r(−1))/2` (the even coefficients' sum) in `rm1`.
pub(super) fn odd_even_sums(r1: &mut Signed<'_>, rm1: &mut Signed<'_>) {
    r1.minus(rm1);
    // 2·r(−1) + (r(1) − r(−1)) = r(1) + r(−1).
    rm1.shl(1);
    rm1.plus(r1);
    r1.half();
    rm1.half();
}

/// `out = a · b` by Toom-32: `a` in three pieces and `b` in two, of length `k = max(⌈a.len()/3⌉, ⌈b.len()/2⌉)`,
/// with `a.len() > 2k` and `b.len() > k`; `out.len() == a.len() + b.len()`.
pub fn toom32_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(3).max(bn.div_ceil(2));
    debug_assert!(out.len() == an + bn);
    if an <= 2 * k || bn <= k {
        debug_assert!(false, "toom32 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (a0, a1, a2) = (&a[..k], &a[k..2 * k], &a[2 * k..]);
    let (b0, b1) = (&b[..k], &b[k..]);
    let (ev, rest) = scratch.split_at_mut(4 * (k + 1));
    let (r1, rest) = rest.split_at_mut(2 * k + 2);
    let (rm1, rest) = rest.split_at_mut(2 * k + 2);
    let neg = {
        let (pa1, e) = ev.split_at_mut(k + 1);
        let (pam1, e) = e.split_at_mut(k + 1);
        let (pb1, pbm1) = e.split_at_mut(k + 1);
        copy_into(pa1, a0);
        add_at(pa1, 0, a2);
        let na = abs_diff_into(pam1, pa1, a1);
        add_at(pa1, 0, a1);
        copy_into(pb1, b0);
        add_at(pb1, 0, b1);
        let nb = abs_diff_into(pbm1, b0, b1);
        product_into(r1, pa1, pb1, rest);
        product_into(rm1, pam1, pbm1, rest);
        na != nb
    };
    product_into(&mut out[..2 * k], a0, b0, rest);
    out[2 * k..3 * k].fill(0);
    product_into(&mut out[3 * k..], a2, b1, rest);
    let (mut r1, mut rm1) = (Signed::new(false, r1), Signed::new(neg, rm1));
    odd_even_sums(&mut r1, &mut rm1);
    // c₂ = s − c₀ and c₁ = d − c₃.
    rm1.sub(false, &out[..2 * k]);
    r1.sub(false, &out[3 * k..]);
    add_at(out, k, r1.coefficient());
    add_at(out, 2 * k, rm1.coefficient());
}

/// `out = a · b` by Toom-42: `a` in four pieces and `b` in two, of length `k = max(⌈a.len()/4⌉, ⌈b.len()/2⌉)`,
/// with `a.len() > 3k` and `b.len() > k`; `out.len() == a.len() + b.len()`.
pub fn toom42_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(4).max(bn.div_ceil(2));
    debug_assert!(out.len() == an + bn);
    if an <= 3 * k || bn <= k {
        debug_assert!(false, "toom42 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (a0, a1, a2, a3) = (&a[..k], &a[k..2 * k], &a[2 * k..3 * k], &a[3 * k..]);
    let (b0, b1) = (&b[..k], &b[k..]);
    let (ev, rest) = scratch.split_at_mut(6 * (k + 1));
    let (r1, rest) = rest.split_at_mut(2 * k + 2);
    let (rm1, rest) = rest.split_at_mut(2 * k + 2);
    let (r2, rest) = rest.split_at_mut(2 * k + 2);
    let neg = {
        let (pa1, e) = ev.split_at_mut(k + 1);
        let (pam1, e) = e.split_at_mut(k + 1);
        let (pa2, e) = e.split_at_mut(k + 1);
        let (pb1, e) = e.split_at_mut(k + 1);
        let (pbm1, pb2) = e.split_at_mut(k + 1);
        // a(±1) = (a₀ + a₂) ± (a₁ + a₃), with the odd sum in pa2 for the moment.
        copy_into(pa1, a0);
        add_at(pa1, 0, a2);
        copy_into(pa2, a1);
        add_at(pa2, 0, a3);
        let na = abs_diff_into(pam1, pa1, pa2);
        add_at(pa1, 0, pa2);
        // a(2) = ((2a₃ + a₂)·2 + a₁)·2 + a₀.
        copy_into(pa2, a3);
        for x in [a2, a1, a0] {
            shl_in_place(pa2, 1);
            add_at(pa2, 0, x);
        }
        copy_into(pb1, b0);
        add_at(pb1, 0, b1);
        let nb = abs_diff_into(pbm1, b0, b1);
        copy_into(pb2, b1);
        shl_in_place(pb2, 1);
        add_at(pb2, 0, b0);
        product_into(r1, pa1, pb1, rest);
        product_into(rm1, pam1, pbm1, rest);
        product_into(r2, pa2, pb2, rest);
        na != nb
    };
    product_into(&mut out[..2 * k], a0, b0, rest);
    out[2 * k..4 * k].fill(0);
    product_into(&mut out[4 * k..], a3, b1, rest);
    let tmp = &mut ev[..2 * k + 2];
    let (mut r1, mut rm1, mut r2) = (Signed::new(false, r1), Signed::new(neg, rm1), Signed::new(false, r2));
    {
        let (r0, rinf) = (&out[..2 * k], &out[4 * k..]);
        // d = c₁ + c₃ in r1, s = c₀ + c₂ + c₄ in rm1, then c₂ = s − c₀ − c₄.
        odd_even_sums(&mut r1, &mut rm1);
        rm1.sub(false, r0);
        rm1.sub(false, rinf);
        // t = (r(2) − c₀ − 16c₄ − 4c₂)/2 = c₁ + 4c₃, c₃ = (t − d)/3, c₁ = d − c₃.
        r2.sub(false, r0);
        copy_into(tmp, rinf);
        shl_in_place(tmp, 4);
        r2.sub(false, tmp);
        copy_into(tmp, rm1.coefficient());
        shl_in_place(tmp, 2);
        r2.sub(false, tmp);
        r2.half();
        r2.minus(&r1);
        r2.third();
        r1.minus(&r2);
    }
    add_at(out, k, r1.coefficient());
    add_at(out, 2 * k, rm1.coefficient());
    add_at(out, 3 * k, r2.coefficient());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, scratch_len, square_basecase_into};
    use crate::nat::testing::digits;
    use alloc::vec;

    /// A Toom product: `(out, a, b, scratch)`.
    type Product = fn(&mut [Limb], &[Limb], &[Limb], &mut [Limb]);

    fn check(f: Product, shapes: &[(usize, usize)], name: &str) {
        let mut s = 7;
        for &(an, bn) in shapes {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let mut want = vec![0; an + bn];
                mul_basecase_into(&mut want, &a, &b);
                let mut got = vec![0; an + bn];
                let mut scratch = vec![0; scratch_len(an)];
                f(&mut got, &a, &b, &mut scratch);
                assert_eq!(got, want, "{name} {an}x{bn} style {style}");
            }
        }
    }

    #[test]
    fn exact_division_inverts_multiplication_by_odd_digits() {
        assert_eq!(INV3, Limb::MAX / 3 * 2 + 1);
        let mut s = 3;
        let divisors: [Limb; 6] = [3, 5, 9, 15, 45, Limb::MAX];
        for d in divisors {
            let inv = inverse_mod_b(d);
            assert_eq!(inv.wrapping_mul(d), 1, "{d}");
            for n in [1usize, 2, 5, 40] {
                for style in 0..5 {
                    let x = digits(&mut s, n, style);
                    let mut xd = crate::nat::mul::mul_limb(trimmed(&x), d);
                    divexact_by_odd_in_place(&mut xd, d, inv);
                    crate::nat::trim(&mut xd);
                    assert_eq!(xd, trimmed(&x).to_vec(), "{d}");
                }
            }
        }
    }

    #[test]
    fn toom3_matches_the_basecase() {
        check(
            toom3_into,
            &[
                (9, 7),
                (12, 9),
                (30, 21),
                (31, 31),
                (100, 76),
                (200, 200),
                (301, 250),
                (700, 600),
            ],
            "toom3",
        );
    }

    #[test]
    fn toom3_squaring_matches_the_basecase() {
        let mut s = 11;
        for n in [3usize, 5, 10, 31, 100, 333, 700] {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                let mut scratch = vec![0; scratch_len(n)];
                toom3_sqr_into(&mut got, &a, &mut scratch);
                assert_eq!(got, want, "{n} style {style}");
            }
        }
    }

    #[test]
    fn toom32_matches_the_basecase() {
        check(
            toom32_into,
            &[
                (7, 4),
                (12, 8),
                (32, 24),
                (45, 30),
                (100, 60),
                (175, 100),
                (300, 200),
                (701, 401),
            ],
            "toom32",
        );
    }

    #[test]
    fn toom42_matches_the_basecase() {
        check(
            toom42_into,
            &[
                (10, 4),
                (16, 8),
                (42, 24),
                (60, 24),
                (100, 41),
                (250, 100),
                (500, 250),
                (801, 330),
            ],
            "toom42",
        );
    }
}
