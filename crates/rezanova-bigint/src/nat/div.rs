// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Magnitude division: one-digit divisors with a precomputed reciprocal, Knuth's Algorithm D (TAOCP vol. 2, §4.3.1)
//! with each quotient digit estimated by the Möller–Granlund 3-by-2 division, and the dispatcher over the fast tiers
//! of W0A-3 BIGINT2 part 2b (Burnikel–Ziegler in `bz`, Newton reciprocal and Barrett in `newton`).

use alloc::vec;
use alloc::vec::Vec;

use super::thresholds::{DIV_BZ, DIV_NEWTON};
use super::{shift, trim};
use crate::limb::{
    LIMB_BITS, Limb, add_carry, div_2by1, div_3by2, mul_add2, reciprocal_3by2, reciprocal_word, sub_borrow,
};

/// How many times Algorithm D had to add the divisor back (a quotient digit estimate one too large). Test builds
/// only: the pitfall tests prove the rare path really runs.
#[cfg(test)]
pub static ADD_BACKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// How many times the top two digits of the running remainder equalled the divisor's (the q̂ = B − 1 branch).
#[cfg(test)]
pub static TOP_EQUAL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// A one-digit divisor prepared for repeated division: normalized with its reciprocal.
#[derive(Clone, Copy, Debug)]
pub struct LimbDivisor {
    d: Limb,
    shift: u32,
    v: Limb,
}

impl LimbDivisor {
    /// `d` must be nonzero.
    pub fn new(d: Limb) -> Self {
        assert!(d != 0, "division by zero");
        let shift = d.leading_zeros();
        let dn = d << shift;
        LimbDivisor {
            d,
            shift,
            v: reciprocal_word(dn),
        }
    }

    /// `(⌊a/d⌋, a mod d)`.
    pub fn div_rem(&self, a: &[Limb]) -> (Vec<Limb>, Limb) {
        let mut q = vec![0; a.len()];
        let r = self.div_into(a, &mut q);
        trim(&mut q);
        (q, r)
    }

    /// `a mod d`: the walk of [`div_into`](Self::div_into) without the quotient.
    pub fn rem(&self, a: &[Limb]) -> Limb {
        let s = self.shift;
        let dn = self.d << s;
        let mut r = top_extra(a, s);
        let mut i = a.len();
        while i > 0 {
            i -= 1;
            r = div_2by1(r, shifted_digit(a, i, s), dn, self.v).1;
        }
        r >> s
    }

    /// Writes `⌊a/d⌋` to `q`, as long as `a`, and returns `a mod d`. Divides `a·2^shift` by the normalized
    /// `d·2^shift` from the top digit down; the shifted digits are formed on the fly, and the quotient is unchanged by
    /// the common shift.
    fn div_into(&self, a: &[Limb], q: &mut [Limb]) -> Limb {
        let s = self.shift;
        let dn = self.d << s;
        let mut r = top_extra(a, s);
        let mut i = a.len();
        while i > 0 {
            i -= 1;
            let (qi, ri) = div_2by1(r, shifted_digit(a, i, s), dn, self.v);
            q[i] = qi;
            r = ri;
        }
        r >> s
    }
}

/// The extra top digit of `a·2^s` (`s < LIMB_BITS`), which is below `2^s`; 0 for an empty `a`.
fn top_extra(a: &[Limb], s: u32) -> Limb {
    let n = a.len();
    if s == 0 || n == 0 {
        0
    } else {
        a[n - 1] >> (LIMB_BITS - s)
    }
}

/// Digit `i` of `a·2^s` (`s < LIMB_BITS`).
fn shifted_digit(a: &[Limb], i: usize, s: u32) -> Limb {
    let low = if s == 0 || i == 0 {
        0
    } else {
        a[i - 1] >> (LIMB_BITS - s)
    };
    (a[i] << s) | low
}

/// The division tiers (W0A-3 BIGINT2 part 2b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivTier {
    /// Knuth's Algorithm D (and one-digit divisors).
    Knuth,
    /// Burnikel–Ziegler recursive division.
    BurnikelZiegler,
    /// A Newton reciprocal with Barrett quotients.
    Newton,
}

/// The tier for dividing `an` digits by `bn ≥ 2` digits: by the shorter of the divisor and the quotient, since
/// both recursive tiers only pay when both are long.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
pub fn choose_div(an: usize, bn: usize) -> DivTier {
    let size = bn.min(an.saturating_sub(bn) + 1);
    if size < DIV_BZ {
        DivTier::Knuth
    } else if size >= DIV_NEWTON {
        DivTier::Newton
    } else {
        DivTier::BurnikelZiegler
    }
}

/// `(⌊a/b⌋, a mod b)` for normalized `a` and nonzero normalized `b`. Zero digits at the bottom of `b` are set aside
/// first (`b = b'·Bˢ`: the quotient is `⌊⌊a/Bˢ⌋/b'⌋` and the remainder takes `a`'s low digits back), so dividing by
/// powers of two, frequent in dyadic arithmetic, costs only the nonzero part.
pub fn div_rem(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    assert!(!b.is_empty(), "division by zero");
    if matches!(super::cmp(a, b), core::cmp::Ordering::Less) {
        return (Vec::new(), a.to_vec());
    }
    // `b` is not zero, so this ends.
    let mut s = 0;
    while b[s] == 0 {
        s += 1;
    }
    if s == 0 {
        let tier = if b.len() == 1 {
            DivTier::Knuth
        } else {
            choose_div(a.len(), b.len())
        };
        return div_with(tier, a, b, false);
    }
    let high = super::trimmed(&a[s..]);
    let (q, r) = div_rem(high, &b[s..]);
    let mut rem = a[..s].to_vec();
    rem.extend_from_slice(&r);
    trim(&mut rem);
    (q, rem)
}

/// `⌊a/b⌋` and whether something is left (`a mod b ≠ 0`), for normalized `a` and nonzero normalized `b`. The quotient
/// is that of [`div_rem`]; the remainder is not built where that can be saved (Algorithm D and one-digit divisors).
pub fn div_left(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, bool) {
    assert!(!b.is_empty(), "division by zero");
    if matches!(super::cmp(a, b), core::cmp::Ordering::Less) {
        return (Vec::new(), !a.is_empty());
    }
    let mut s = 0;
    while b[s] == 0 {
        s += 1;
    }
    if s > 0 {
        // As in `div_rem`: the dividend's digits below the divisor's zero digits are left over too.
        let (q, left) = div_left(super::trimmed(&a[s..]), &b[s..]);
        return (q, left || !super::trimmed(&a[..s]).is_empty());
    }
    if b.len() == 1 {
        let (q, r) = LimbDivisor::new(b[0]).div_rem(a);
        return (q, r != 0);
    }
    match choose_div(a.len(), b.len()) {
        DivTier::Knuth => knuth_left(a, b),
        tier => {
            let (q, r) = div_with(tier, a, b, false);
            (q, !r.is_empty())
        }
    }
}

/// `(⌊a/b⌋, a mod b)` by the given tier (normalized inputs, `b` nonzero). With `force`, Burnikel–Ziegler splits at
/// the top even below its crossover (tier timing and tests).
pub fn div_with(tier: DivTier, a: &[Limb], b: &[Limb], force: bool) -> (Vec<Limb>, Vec<Limb>) {
    if matches!(super::cmp(a, b), core::cmp::Ordering::Less) || b.len() == 1 {
        return knuth_or_small(a, b);
    }
    match tier {
        DivTier::Knuth => knuth(a, b),
        DivTier::BurnikelZiegler => super::bz::div_rem(a, b, force),
        DivTier::Newton => super::newton::div_rem(a, b),
    }
}

/// Knuth's division for any normalized `a` and nonzero normalized `b` (the recursive tiers' basecase).
pub fn knuth_or_small(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    if matches!(super::cmp(a, b), core::cmp::Ordering::Less) {
        return (Vec::new(), a.to_vec());
    }
    if b.len() == 1 {
        let (q, r) = LimbDivisor::new(b[0]).div_rem(a);
        // `vec![r; 1]`, not `vec![r]`: the same, and the proof tool of `rezanova-numerics` reads it.
        return (q, if r == 0 { Vec::new() } else { vec![r; 1] });
    }
    knuth(a, b)
}

/// Algorithm D for `b.len() ≥ 2` and `a ≥ b`.
fn knuth(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    let (q, u, s) = knuth_parts(a, b);
    // The remainder is u[0..n] shifted back.
    let mut r = shift::shr(&u[..b.len()], u64::from(s));
    trim(&mut r);
    (q, r)
}

/// Algorithm D without its remainder: the quotient, and whether something is left.
fn knuth_left(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, bool) {
    let (q, u, _) = knuth_parts(a, b);
    (q, !super::trimmed(&u[..b.len()]).is_empty())
}

/// The quotient of Algorithm D (trimmed), its working number, whose low `b.len()` digits hold the remainder shifted
/// left, and that shift.
fn knuth_parts(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>, u32) {
    let n = b.len();
    let s = b[n - 1].leading_zeros();
    let d = shift::shl_small_into(b, s, 0);
    let mut u = shift::shl_small_into(a, s, 1);
    let mut q = vec![0; a.len() - n + 1];
    knuth_digits(&mut u, &d, &mut q);
    trim(&mut q);
    (q, u, s)
}

/// The quotient digits of Algorithm D, from the top. `d` is normalized (its top bit set) with at least 2 digits, `u`
/// has `q.len() + d.len()` digits and its top `d.len()` are below `d`. Afterwards `q` holds `⌊u/d⌋` and the low
/// `d.len()` digits of `u` hold `u mod d`; the others are zero. Nothing is allocated.
fn knuth_digits(u: &mut [Limb], d: &[Limb], q: &mut [Limb]) {
    let n = d.len();
    let v = reciprocal_3by2(d[n - 1], d[n - 2]);
    let mut j = q.len();
    while j > 0 {
        j -= 1;
        q[j] = quotient_digit(&mut u[j..j + n + 1], d, v);
    }
}

/// One digit of Algorithm D. `w` has `d.len() + 1` digits and its top `d.len()` are below `d`, which is normalized;
/// `v` is the reciprocal of `d`'s top two digits. Returns `⌊w/d⌋` and leaves `w mod d` in `w`.
///
/// The estimate from the top three digits of `w` is never too small and at most one too large, and then one addition
/// of `d` repairs it: proved by the numerics session for both digit sizes (2026-12-25), so this is an `if`, not a
/// loop.
fn quotient_digit(w: &mut [Limb], d: &[Limb], v: Limb) -> Limb {
    let n = d.len();
    let (d1, d0) = (d[n - 1], d[n - 2]);
    let (u2, u1, u0) = (w[n], w[n - 1], w[n - 2]);
    let qhat = if u2 == d1 && u1 == d0 {
        #[cfg(test)]
        TOP_EQUAL.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        Limb::MAX
    } else {
        div_3by2(u2, u1, u0, d1, d0, v).0
    };
    // w −= qhat · d.
    if submul(w, d, qhat) == 0 {
        return qhat;
    }
    #[cfg(test)]
    ADD_BACKS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    add_back(w, d);
    qhat.wrapping_sub(1)
}

/// `w += d` over `w.len() = d.len() + 1` digits, without the carry out of the top: after a subtraction that went
/// below zero, this undoes the wrap.
fn add_back(w: &mut [Limb], d: &[Limb]) {
    let mut carry: Limb = 0;
    for i in 0..d.len() {
        let (sum, c) = add_carry(w[i], d[i], carry);
        w[i] = sum;
        carry = c;
    }
    let top = d.len();
    w[top] = w[top].wrapping_add(carry);
}

/// `w −= d · m` over `w.len() = d.len() + 1` digits; returns the borrow out of the top (0 when no wrap).
fn submul(w: &mut [Limb], d: &[Limb], m: Limb) -> Limb {
    let mut carry: Limb = 0;
    let mut borrow: Limb = 0;
    for i in 0..d.len() {
        let (lo, hi) = mul_add2(d[i], m, carry, 0);
        carry = hi;
        let (diff, b) = sub_borrow(w[i], lo, borrow);
        w[i] = diff;
        borrow = b;
    }
    let top = d.len();
    let (diff, b1) = sub_borrow(w[top], carry, borrow);
    w[top] = diff;
    b1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::{add, mul};

    #[test]
    fn crafted_add_back_runs() {
        // D = (d2, d1, d0) with d0 = B − 1 and d2 normalized; U = q̂·(d2·B + d1)·B. The 3-by-2 estimate from the
        // top digits is q̂, but U/D = q̂ − 1, so the divisor must be added back.
        let top: Limb = 1 << (LIMB_BITS - 1);
        let before = ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed);
        for (d2, d1, qhat) in [
            (top, 0, 7),
            (top | 5, Limb::MAX, 1 << 20),
            (Limb::MAX, 123, Limb::MAX - 1),
        ] {
            let d = [Limb::MAX, d1, d2];
            let head = mul::mul_limb(&[d1, d2], qhat);
            let mut u = vec![0];
            u.extend_from_slice(&head);
            let (q, r) = div_rem(&u, &d);
            // q·d + r = u and r < d.
            let back = add::add(&mul::mul(&q, &d), &r);
            assert_eq!(back, u);
            assert_eq!(crate::nat::cmp(&r, &d), core::cmp::Ordering::Less);
            assert_eq!(q, vec![qhat - 1]);
        }
        let after = ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed);
        assert!(after >= before + 3, "the add-back path did not run");
    }

    /// `knuth_digits` as its comment promises, on random and crafted windows: `q·d + r = u` with `r < d` in the low
    /// digits, and every digit above them zero. The crafted ones take the add-back and the q̂ = B − 1 path.
    #[test]
    fn knuth_digits_leaves_the_remainder_and_zeros() {
        let top: Limb = 1 << (LIMB_BITS - 1);
        // As in the two tests below: u = q̂·(d2·B + d1)·B against d = (B − 1, d1, d2) needs the add-back, and the
        // top digits of u equal to d's take the q̂ = B − 1 path.
        let mut cases: Vec<(Vec<Limb>, Vec<Limb>)> = vec![(vec![0, 0, 7, top | 1], vec![9, 7, top | 1])];
        for (d2, d1, qhat) in [
            (top, 0, 7),
            (top | 5, Limb::MAX, 1 << 20),
            (Limb::MAX, 123, Limb::MAX - 1),
        ] {
            let mut u = vec![0];
            u.extend_from_slice(&mul::mul_limb(&[d1, d2], qhat));
            u.resize(4, 0);
            cases.push((u, vec![Limb::MAX, d1, d2]));
        }
        let mut z: u64 = 0x2545_f491_4f6c_dd1d;
        let mut word = || {
            z ^= z << 13;
            z ^= z >> 7;
            z ^= z << 17;
            z as Limb
        };
        for n in 2..9 {
            for qn in 1..9 {
                let mut d: Vec<Limb> = (0..n).map(|_| word()).collect();
                d[n - 1] |= top;
                let mut u: Vec<Limb> = (0..n + qn).map(|_| word()).collect();
                // The top n digits must be below d.
                u[n + qn - 1] = d[n - 1] - 1;
                cases.push((u, d));
            }
        }
        let before = (
            ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed),
            TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed),
        );
        for (u0, d) in cases {
            let n = d.len();
            let mut u = u0.clone();
            let mut q = vec![0; u.len() - n];
            knuth_digits(&mut u, &d, &mut q);
            assert!(
                u[n..].iter().all(|&x| x == 0),
                "digits above the remainder: {u0:?} / {d:?}"
            );
            let r = crate::nat::trimmed(&u[..n]);
            assert_eq!(crate::nat::cmp(r, &d), core::cmp::Ordering::Less);
            let mut back = add::add(&mul::mul(crate::nat::trimmed(&q), &d), r);
            back.resize(u0.len(), 0);
            assert_eq!(back, u0, "q·d + r = u");
        }
        let after = (
            ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed),
            TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed),
        );
        assert!(after.0 >= before.0 + 3, "the add-back did not run");
        assert!(after.1 > before.1, "the q̂ = B − 1 path did not run");
    }

    #[test]
    fn crafted_top_equal_branch_runs() {
        let top: Limb = 1 << (LIMB_BITS - 1);
        let before = TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed);
        // U's top two digits equal D's: U = d2·B³ + d1·B², D = d2·B² + d1·B + d0.
        for (d2, d1, d0) in [(top, 0, 1), (Limb::MAX, Limb::MAX, Limb::MAX), (top | 1, 7, 9)] {
            let d = [d0, d1, d2];
            let u = [0, 0, d1, d2];
            let (q, r) = div_rem(&u, &d);
            let back = add::add(&mul::mul(&q, &d), &r);
            assert_eq!(back, u.to_vec());
            assert_eq!(crate::nat::cmp(&r, &d), core::cmp::Ordering::Less);
        }
        let after = TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed);
        assert!(after >= before + 3, "the q̂ = B − 1 branch did not run");
    }
}

#[cfg(test)]
mod tier_tests {
    use super::*;
    use crate::nat::testing::digits;
    use crate::nat::{newton, trimmed};

    /// Normalized operands `(a, b)` with `b` of `bn` digits (nonzero) and a quotient of about `qn` digits.
    fn pair(s: &mut u64, bn: usize, qn: usize, style: u64) -> (Vec<Limb>, Vec<Limb>) {
        let mut b = digits(s, bn, style + 1);
        if let Some(top) = b.last_mut() {
            *top |= 1;
        }
        let a = trimmed(&digits(s, bn + qn, style)).to_vec();
        (a, b)
    }

    fn check(tier: DivTier, sizes: &[usize]) {
        let mut s = 99;
        for &bn in sizes {
            for qn in [1, 2, bn / 2 + 1, bn, 2 * bn + 1, 5 * bn] {
                for style in 0..5 {
                    let (a, b) = pair(&mut s, bn, qn, style);
                    let want = knuth_or_small(&a, &b);
                    for force in [false, true] {
                        assert_eq!(
                            div_with(tier, &a, &b, force),
                            want,
                            "{tier:?} {bn} digits, quotient {qn}, style {style}, forced {force}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn burnikel_ziegler_matches_knuth() {
        check(
            DivTier::BurnikelZiegler,
            &[2, 3, 7, DIV_BZ - 1, DIV_BZ, DIV_BZ + 1, 2 * DIV_BZ + 3, 200, 333],
        );
    }

    #[test]
    fn newton_matches_knuth() {
        check(DivTier::Newton, &[2, 5, 16, 17, 33, 64, 100, 257, 300]);
    }

    #[test]
    fn reciprocals_are_exact_floors() {
        let mut s = 5;
        for n in [2usize, 16, 17, 31, 64, 129, 400] {
            for style in 0..5 {
                let mut b = digits(&mut s, n, style);
                b[n - 1] |= 1 << (crate::limb::LIMB_BITS - 1);
                let mut target = vec![0; 2 * n];
                target.push(1);
                assert_eq!(
                    newton::reciprocal(&b),
                    knuth_or_small(&target, &b).0,
                    "{n} style {style}"
                );
            }
        }
    }

    #[test]
    fn zero_digits_at_the_bottom_of_the_divisor_are_set_aside() {
        let mut s = 7;
        for (zeros, bn, an) in [(1usize, 3usize, 9usize), (5, 2, 30), (20, 40, 200), (3, 1, 12)] {
            for style in 0..5 {
                let mut b = vec![0; zeros];
                let mut top = digits(&mut s, bn, style + 2);
                top[bn - 1] |= 1;
                b.extend_from_slice(&top);
                let a = trimmed(&digits(&mut s, an, style)).to_vec();
                assert_eq!(div_rem(&a, &b), knuth_or_small(&a, &b), "{zeros} zeros, style {style}");
            }
        }
    }
}
