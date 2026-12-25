// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Magnitude addition and subtraction.

use alloc::vec::Vec;

use super::trim;
use crate::limb::{LIMB_BITS, Limb, add_carry, low_digit, sub_borrow, to_u64};

/// From this many digits the loops in place take two 32-bit digits in one step, because WebAssembly adds 64 bits at
/// once (BIGINT8 part B). 64-bit digits have nothing to gain.
const LONG: usize = if LIMB_BITS == 32 { 8 } else { usize::MAX };

/// What [`pairs`] writes to `x`.
#[derive(Clone, Copy)]
enum Op {
    /// `x + y`
    Add,
    /// `x − y`
    Sub,
    /// `y − x`
    SubFrom,
}

/// Runs `op` on the first digits of `x` and all of `y`, two digits at a time. Returns how many digits are done and the
/// carry or borrow into the next; short operands are left to the caller's loop from the start.
#[inline(always)]
fn pairs(x: &mut [Limb], y: &[Limb], op: Op) -> (usize, Limb) {
    let n = y.len();
    if n < LONG {
        return (0, 0);
    }
    let x = &mut x[..n];
    let (mut i, mut carry) = (0, 0u64);
    while i + 1 < n {
        let u = to_u64(x[i]) | to_u64(x[i + 1]) << 32;
        let v = to_u64(y[i]) | to_u64(y[i + 1]) << 32;
        let (t, over) = match op {
            Op::Add => {
                let (t, a) = u.overflowing_add(v);
                let (t, b) = t.overflowing_add(carry);
                (t, a | b)
            }
            Op::Sub => {
                let (t, a) = u.overflowing_sub(v);
                let (t, b) = t.overflowing_sub(carry);
                (t, a | b)
            }
            Op::SubFrom => {
                let (t, a) = v.overflowing_sub(u);
                let (t, b) = t.overflowing_sub(carry);
                (t, a | b)
            }
        };
        x[i] = low_digit(t);
        x[i + 1] = low_digit(t >> 32);
        carry = u64::from(over);
        i += 2;
    }
    (i, low_digit(carry))
}

/// `a + b`.
pub fn add(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0;
    for i in 0..long.len() {
        let (s, c) = add_carry(long[i], if i < short.len() { short[i] } else { 0 }, carry);
        out.push(s);
        carry = c;
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

/// `a − b` for `a ≥ b`.
pub fn sub(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    debug_assert!(!matches!(super::cmp(a, b), core::cmp::Ordering::Less));
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for i in 0..a.len() {
        let (d, br) = sub_borrow(a[i], if i < b.len() { b[i] } else { 0 }, borrow);
        out.push(d);
        borrow = br;
    }
    debug_assert_eq!(borrow, 0);
    trim(&mut out);
    out
}

/// `acc += b` in place; `acc` must have room (its length is at least `b.len()`). Returns the carry out of the
/// top digit. Works on unnormalized slices.
pub fn add_in_place(acc: &mut [Limb], b: &[Limb]) -> Limb {
    let (start, mut carry) = pairs(acc, b, Op::Add);
    for i in start..acc.len() {
        if i >= b.len() && carry == 0 {
            break;
        }
        let (s, c) = add_carry(acc[i], if i < b.len() { b[i] } else { 0 }, carry);
        acc[i] = s;
        carry = c;
    }
    carry
}

/// `acc −= b` in place (`acc ≥ b` as numbers; `b.len() ≤ acc.len()`).
pub fn sub_in_place(acc: &mut [Limb], b: &[Limb]) {
    let (start, mut borrow) = pairs(acc, b, Op::Sub);
    for i in start..acc.len() {
        if i >= b.len() && borrow == 0 {
            break;
        }
        let (d, br) = sub_borrow(acc[i], if i < b.len() { b[i] } else { 0 }, borrow);
        acc[i] = d;
        borrow = br;
    }
    debug_assert_eq!(borrow, 0);
}

/// `x = y − x` in place (`y ≥ x` as numbers; `y.len() ≤ x.len()`).
pub fn rsub_in_place(x: &mut [Limb], y: &[Limb]) {
    let (start, mut borrow) = pairs(x, y, Op::SubFrom);
    for i in start..x.len() {
        let (d, br) = sub_borrow(if i < y.len() { y[i] } else { 0 }, x[i], borrow);
        x[i] = d;
        borrow = br;
    }
    debug_assert_eq!(borrow, 0);
}

/// `acc ± b · 2^(LIMB_BITS·digits + part)` in place, minus when `subtract` is set, with `part < LIMB_BITS` and
/// `acc.len() > digits + b.len()`. Returns the carry or borrow out of the top digit.
///
/// It takes 64 bits in one step with either digit size. A difference adds the complement of the term and 1, so one loop
/// does both.
pub fn add_shifted_in_place(acc: &mut [Limb], b: &[Limb], digits: usize, part: u32, subtract: bool) -> Limb {
    let (n, step) = (b.len(), (64 / LIMB_BITS) as usize);
    let (turn, none) = if subtract { (u64::MAX, 1) } else { (0, 0) };
    // `spill`: the bits that the shift moved out of the step before. `carry == none`: there is nothing to carry.
    let (mut spill, mut carry) = (0u64, none);
    let x = &mut acc[digits..];
    let mut i = 0;
    {
        let x = &mut x[..n];
        while i + step <= n {
            let (mut u, mut v) = (to_u64(x[i]), to_u64(b[i]));
            if step == 2 {
                u |= to_u64(x[i + 1]) << 32;
                v |= to_u64(b[i + 1]) << 32;
            }
            let term = ((v << part) | spill) ^ turn;
            // In two steps, because a shift by all 64 bits is not allowed.
            spill = v >> 1 >> (63 - part);
            let (t, over) = u.overflowing_add(term);
            let (t, more) = t.overflowing_add(carry);
            carry = u64::from(over | more);
            x[i] = low_digit(t);
            if step == 2 {
                x[i + 1] = low_digit(t >> 32);
            }
            i += step;
        }
    }
    // At most one digit of `b` is left, and then what the shift and the sum carry on.
    while i < x.len() && (i < n || spill != 0 || carry != none) {
        let v = if i < n { b[i] } else { 0 };
        let term = low_digit((to_u64(v) << part) | spill) ^ low_digit(turn);
        spill = to_u64(v) >> 1 >> (LIMB_BITS - 1 - part);
        let (t, c) = add_carry(x[i], term, low_digit(carry));
        x[i] = t;
        carry = to_u64(c);
        i += 1;
    }
    low_digit(carry ^ none)
}

/// `B^n − x` in place for the `n` digits of `x`, so the number whose two's complement `x` is.
pub fn negate_in_place(x: &mut [Limb]) {
    let mut carry = 1;
    let mut i = 0;
    while i < x.len() {
        let (r, c) = add_carry(!x[i], 0, carry);
        x[i] = r;
        carry = c;
        i += 1;
    }
}

/// `a + d` for a single digit.
pub fn add_limb(a: &[Limb], d: Limb) -> Vec<Limb> {
    if d == 0 { add(a, &[]) } else { add(a, &[d]) }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::super::testing::digits;
    use super::*;

    /// `x ± y`, digit by digit, over `x`'s digits: the plain reference. Returns the carry or borrow.
    fn plain(x: &[Limb], y: &[Limb], step: fn(Limb, Limb, Limb) -> (Limb, Limb)) -> (Vec<Limb>, Limb) {
        let mut carry = 0;
        let out = (0..x.len()).map(|i| {
            let (d, c) = step(x[i], y.get(i).copied().unwrap_or(0), carry);
            carry = c;
            d
        });
        (out.collect(), carry)
    }

    /// Every pair of lengths around the switch to two digits at a time, and operands that carry through every digit.
    #[test]
    fn the_loops_in_place_match_digit_by_digit() {
        let mut state = 1;
        let mut carries = [0, 0];
        for (n, m) in (0..40).flat_map(|n| (0..=n).map(move |m| (n, m))) {
            for style in 0..25 {
                let mut x = digits(&mut state, n, style % 5);
                let y = digits(&mut state, m, style / 5);
                let (want, carry) = plain(&x, &y, add_carry);
                let mut got = x.clone();
                assert_eq!(add_in_place(&mut got, &y), carry, "{n} + {m} digits, style {style}");
                assert_eq!(got, want, "{n} + {m} digits, style {style}");
                carries[usize::from(carry != 0)] += 1;
                // The differences must not be negative: a top digit that y lacks, or the two in order.
                if n > m {
                    x[n - 1] |= 1;
                } else if plain(&x, &y, sub_borrow).1 != 0 {
                    continue;
                }
                let (want, borrow) = plain(&x, &y, sub_borrow);
                assert_eq!(borrow, 0);
                let mut got = x.clone();
                sub_in_place(&mut got, &y);
                assert_eq!(got, want, "{n} - {m} digits, style {style}");
                let mut got = y.clone();
                got.resize(n, 0);
                rsub_in_place(&mut got, &x);
                assert_eq!(got, want, "{n} - {m} digits the other way, style {style}");
                // A shorter x: rsub's result must still fit in the longer place.
                if n == m {
                    let mut got = y.clone();
                    got.push(0);
                    rsub_in_place(&mut got, &x);
                    assert_eq!((&got[..n], got[n]), (&want[..], 0));
                }
            }
        }
        assert!(carries.iter().all(|&c| c > 1_000), "{carries:?}");
    }
}
