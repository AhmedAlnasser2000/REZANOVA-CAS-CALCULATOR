// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Karatsuba multiplication and squaring in the subtractive form: with `a = a₀ + a₁·Bʰ` and `b = b₀ + b₁·Bʰ`,
//! `a·b = z₀ + (z₀ + z₂ − s·|a₀ − a₁|·|b₀ − b₁|)·Bʰ + z₂·B²ʰ`, where `z₀ = a₀b₀`, `z₂ = a₁b₁` and `s` is the sign of
//! `(a₀ − a₁)(b₀ − b₁)`. Every intermediate is a non-negative magnitude, and temporaries live in one scratch buffer
//! per top-level call ([`super::mul::scratch_len`]).

use core::cmp::Ordering;

use super::add::add_in_place;
use super::mul::{mul_into as dispatch_mul, sqr_into as dispatch_sqr};
use super::trimmed;
use crate::limb::{Limb, sub_borrow};

/// Compares `x` and `y` as numbers (either may carry zero digits on top).
pub fn cmp_unnormalized(x: &[Limb], y: &[Limb]) -> Ordering {
    let n = x.len().max(y.len());
    for i in (0..n).rev() {
        let (u, v) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        if u != v {
            return u.cmp(&v);
        }
    }
    Ordering::Equal
}

/// `out = |x − y|` over `out.len()` digits (`x.len(), y.len() ≤ out.len()`); returns whether `x < y`.
#[allow(
    clippy::needless_range_loop,
    reason = "by index, so that the proof tool (Lean with Aeneas) can read it"
)]
pub fn abs_diff_into(out: &mut [Limb], x: &[Limb], y: &[Limb]) -> bool {
    let less = cmp_unnormalized(x, y) == Ordering::Less;
    let (big, small) = if less { (y, x) } else { (x, y) };
    let mut borrow = 0;
    for i in 0..out.len() {
        let (r, b) = sub_borrow(
            big.get(i).copied().unwrap_or(0),
            small.get(i).copied().unwrap_or(0),
            borrow,
        );
        out[i] = r;
        borrow = b;
    }
    debug_assert_eq!(borrow, 0);
    less
}

/// `acc −= b` in place (`acc ≥ b` as numbers; `b.len() ≤ acc.len()`).
#[allow(
    clippy::needless_range_loop,
    reason = "by index, so that the proof tool (Lean with Aeneas) can read it"
)]
pub fn sub_in_place(acc: &mut [Limb], b: &[Limb]) {
    let mut borrow = 0;
    for i in 0..acc.len() {
        if i >= b.len() && borrow == 0 {
            break;
        }
        let (d, br) = sub_borrow(acc[i], b.get(i).copied().unwrap_or(0), borrow);
        acc[i] = d;
        borrow = br;
    }
    debug_assert_eq!(borrow, 0);
}

/// `t = out[..2h] + out[2h..]` (the two outer products), in `t` of `2h + 1` digits.
fn outer_sum(t: &mut [Limb], out: &[Limb], h: usize) {
    t.fill(0);
    t[..2 * h].copy_from_slice(&out[..2 * h]);
    let carry = add_in_place(t, &out[2 * h..]);
    debug_assert_eq!(carry, 0);
}

/// `out = a · b` by one Karatsuba step, for `a.len() ≥ b.len() > ⌈a.len()/2⌉`; `out.len() == a.len() + b.len()`.
pub fn mul_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    let (an, bn) = (a.len(), b.len());
    let h = an.div_ceil(2);
    debug_assert!(an >= bn && bn > h && out.len() == an + bn);
    let (a0, a1) = a.split_at(h);
    let (b0, b1) = b.split_at(h);
    {
        let (lo, hi) = out.split_at_mut(2 * h);
        dispatch_mul(lo, a0, b0, scratch);
        dispatch_mul(hi, a1, b1, scratch);
    }
    let (da, rest) = scratch.split_at_mut(h);
    let (db, rest) = rest.split_at_mut(h);
    let (zm, rest) = rest.split_at_mut(2 * h);
    let (t, rest) = rest.split_at_mut(2 * h + 1);
    let sa = abs_diff_into(da, a0, a1);
    let sb = abs_diff_into(db, b0, b1);
    dispatch_mul(zm, da, db, rest);
    outer_sum(t, out, h);
    if sa == sb {
        // (a₀ − a₁)(b₀ − b₁) ≥ 0: the middle is z₀ + z₂ − zm.
        sub_in_place(t, trimmed(zm));
    } else {
        let carry = add_in_place(t, trimmed(zm));
        debug_assert_eq!(carry, 0);
    }
    let carry = add_in_place(&mut out[h..], trimmed(t));
    debug_assert_eq!(carry, 0);
}

/// `out = a²` by one Karatsuba step (the middle is `z₀ + z₂ − (a₀ − a₁)²`); `out.len() == 2·a.len()`, `a.len() ≥ 2`.
pub fn sqr_into(out: &mut [Limb], a: &[Limb], scratch: &mut [Limb]) {
    let n = a.len();
    let h = n.div_ceil(2);
    debug_assert!(n >= 2 && out.len() == 2 * n);
    let (a0, a1) = a.split_at(h);
    {
        let (lo, hi) = out.split_at_mut(2 * h);
        dispatch_sqr(lo, a0, scratch);
        dispatch_sqr(hi, a1, scratch);
    }
    let (da, rest) = scratch.split_at_mut(h);
    let (_, rest) = rest.split_at_mut(h);
    let (zm, rest) = rest.split_at_mut(2 * h);
    let (t, rest) = rest.split_at_mut(2 * h + 1);
    abs_diff_into(da, a0, a1);
    dispatch_sqr(zm, da, rest);
    outer_sum(t, out, h);
    sub_in_place(t, trimmed(zm));
    let carry = add_in_place(&mut out[h..], trimmed(t));
    debug_assert_eq!(carry, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, scratch_len, square_basecase_into};
    use crate::nat::testing::digits;
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn karatsuba_matches_the_basecase() {
        let mut s = 1;
        for an in [2usize, 3, 4, 5, 8, 9, 31, 32, 33, 64, 65, 100, 257] {
            for bn in [an.div_ceil(2) + 1, (3 * an).div_ceil(4), an] {
                if bn <= an.div_ceil(2) || bn > an {
                    continue;
                }
                for style in 0..5 {
                    let a = digits(&mut s, an, style);
                    let b = digits(&mut s, bn, style + 2);
                    let mut want = vec![0; an + bn];
                    mul_basecase_into(&mut want, &a, &b);
                    let mut got = vec![0; an + bn];
                    let mut scratch = vec![0; scratch_len(an)];
                    mul_into(&mut got, &a, &b, &mut scratch);
                    assert_eq!(got, want, "{an}x{bn} style {style}");
                }
            }
        }
    }

    #[test]
    fn karatsuba_squaring_matches_the_basecase() {
        let mut s = 2;
        for n in [2usize, 3, 7, 32, 33, 48, 49, 100, 255] {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                let mut scratch = vec![0; scratch_len(n)];
                sqr_into(&mut got, &a, &mut scratch);
                assert_eq!(got, want, "{n} style {style}");
            }
        }
    }

    #[test]
    fn equal_halves_give_a_zero_middle_difference() {
        // a₀ = a₁ and b₀ = b₁, so both differences vanish.
        let half: Vec<Limb> = (1..=20).map(|v| v as Limb).collect();
        let a: Vec<Limb> = half.iter().chain(half.iter()).copied().collect();
        let mut want = vec![0; 80];
        mul_basecase_into(&mut want, &a, &a.clone());
        let mut got = vec![0; 80];
        let mut scratch = vec![0; scratch_len(40)];
        mul_into(&mut got, &a, &a.clone(), &mut scratch);
        assert_eq!(got, want);
    }
}
