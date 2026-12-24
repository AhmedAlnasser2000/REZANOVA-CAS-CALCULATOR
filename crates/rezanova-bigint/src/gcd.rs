// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Greatest common divisors: binary GCD on single words, Lehmer's algorithm on digit vectors (`nat::lehmer`), Möller's
//! half-GCD above a measured size (`nat::hgcd`, W0A-3 BIGINT2 part 2b), the extended GCD on the same matrices, and the
//! modular inverse.
//!
//! Every reduction is a unimodular transform applied only when its results are non-negative, so the GCD is exact
//! whichever tier runs. The extended GCD rebuilds a Bézout pair from the tracked matrix and normalizes it to the
//! unique pair with `|s| < |b|/(2g)`, which is exactly what Euclid's algorithm returns (step 1), so its output does not
//! depend on the tier either.

use alloc::vec::Vec;

use crate::limb::Limb;
use crate::nat::lehmer::{Matrix, reduce, reduce_until};
use crate::nat::thresholds::{GCD_HGCD, GCDEXT_HGCD};
use crate::nat::{self, cmp, div::div_rem, hgcd::hgcd_at};
use crate::repr::BigInt;

/// Binary GCD of two words.
pub(crate) fn gcd_u64(a: u64, b: u64) -> u64 {
    let (mut u, mut v) = if a >= b { (a, b) } else { (b, a) };
    if v <= 1 {
        return if v == 0 { u } else { 1 };
    }
    // One division first when the lengths differ by about 8 bits or more: the loop would strip them bit by bit. Any
    // limit from 3 to 8 is as fast (BIGINT9); the larger one is safer where division is slow.
    if u >> 8 >= v {
        (u, v) = (v, u % v);
        if v == 0 {
            return u;
        }
    }
    let shift = (u | v).trailing_zeros();
    u >>= u.trailing_zeros();
    v >>= v.trailing_zeros();
    // Both are odd. (u, v) becomes (|u − v| without its factors of 2, min(u, v)), without a branch on which is larger.
    loop {
        let d = u.wrapping_sub(v);
        if d == 0 {
            return u << shift;
        }
        let less = u < v;
        v = if less { u } else { v };
        u = (if less { d.wrapping_neg() } else { d }) >> d.trailing_zeros();
    }
}

/// The GCD tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GcdTier {
    /// Euclid's algorithm with full divisions (step 1's extended GCD; the reference).
    Euclid,
    /// Lehmer's algorithm on digit vectors.
    Lehmer,
    /// Möller's half-GCD over Lehmer.
    HalfGcd,
}

/// `(u, v)` ordered so that `u ≥ v`, and whether they were swapped.
fn ordered(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>, bool) {
    if cmp(a, b) == core::cmp::Ordering::Less {
        (b.to_vec(), a.to_vec(), true)
    } else {
        (a.to_vec(), b.to_vec(), false)
    }
}

/// Whether a half-GCD step applies to an `n`-digit smaller operand at `threshold` (with `force`, from 8 digits).
fn hgcd_applies(n: usize, threshold: usize, force: bool) -> bool {
    n >= 8 && (n >= threshold || force)
}

/// `gcd(a, b)` of magnitudes by the given tier (half-GCD steps while the smaller operand has at least `GCD_HGCD`
/// digits, then Lehmer). With `force`, the first half-GCD step runs, and recurses, even below the crossover.
pub(crate) fn gcd_mag(tier: GcdTier, a: &[Limb], b: &[Limb], mut force: bool) -> Vec<Limb> {
    let (mut u, mut v, _) = ordered(a, b);
    if tier == GcdTier::Euclid {
        while !v.is_empty() {
            let (_, r) = div_rem(&u, &v);
            (u, v) = (v, r);
        }
        return u;
    }
    while tier == GcdTier::HalfGcd && hgcd_applies(v.len(), GCD_HGCD, force) {
        let (m, a2, b2) = hgcd_at(&u, &v, force);
        force = false;
        if !m.is_identity() {
            (u, v) = (a2, b2);
        }
        if v.is_empty() {
            return u;
        }
        let (_, r) = div_rem(&u, &v);
        (u, v) = (v, r);
    }
    nat::lehmer::gcd(&u, &v)
}

/// A Bézout pair `(g, s, t)` for magnitudes `a, b` (`s·a + t·b = g`) by the given tier, before normalization
/// (`force` as in [`gcd_mag`], with `GCDEXT_HGCD`).
fn ext_mag(tier: GcdTier, a: &[Limb], b: &[Limb], mut force: bool) -> (Vec<Limb>, BigInt, BigInt) {
    let (mut u, mut v, swapped) = ordered(a, b);
    let mut total = Matrix::identity();
    while !v.is_empty() {
        if tier != GcdTier::HalfGcd || !hgcd_applies(v.len(), GCDEXT_HGCD, force) {
            let (k, u2, _) = reduce(&u, &v, 0);
            total = total.times(&k);
            u = u2;
            break;
        }
        let (k, a2, b2) = hgcd_at(&u, &v, force);
        force = false;
        if k.is_identity() {
            let (q, r) = div_rem(&u, &v);
            total.push_quotient(&q);
            (u, v) = (v, r);
        } else {
            total = total.times(&k);
            (u, v) = (a2, b2);
        }
    }
    // (u₀, v₀) = M·(g, 0), and M⁻¹ = det·[[m₁₁, −m₀₁], [−m₁₀, m₀₀]] gives g = det·(m₁₁·u₀ − m₀₁·v₀).
    let det = if total.negative { -1 } else { 1 };
    let first = BigInt::from_parts(det < 0, total.m[3].clone());
    let second = BigInt::from_parts(det > 0, total.m[1].clone());
    let (s, t) = if swapped { (second, first) } else { (first, second) };
    (u, s, t)
}

/// Where Euclid's remainder sequence crossed a bound ([`BigInt::ext_gcd_until`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EuclidStop {
    /// rₖ₋₁, at least the bound whenever k ≥ 2.
    pub r_prev: BigInt,
    /// rₖ, the first remainder below the bound.
    pub r: BigInt,
    /// sₖ, with sₖ·a + tₖ·b = rₖ.
    pub s: BigInt,
    /// tₖ.
    pub t: BigInt,
}

/// Applies the inputs' signs to Euclid's cofactors (a cofactor is negated only when its input is negative).
fn signed_stop(a: &BigInt, b: &BigInt, r_prev: BigInt, r: BigInt, s: BigInt, t: BigInt) -> EuclidStop {
    EuclidStop {
        r_prev,
        r,
        s: if a.is_negative() { -s } else { s },
        t: if b.is_negative() { -t } else { t },
    }
}

impl BigInt {
    /// The non-negative greatest common divisor; `gcd(0, 0) = 0`.
    pub fn gcd(&self, other: &BigInt) -> BigInt {
        if let (Some(a), Some(b)) = (self.small(), other.small()) {
            return BigInt::from(gcd_u64(a.unsigned_abs(), b.unsigned_abs()));
        }
        if matches!(self.small(), Some(1 | -1)) || matches!(other.small(), Some(1 | -1)) {
            return BigInt::ONE;
        }
        if let (Some(a), Some(b)) = (self.abs().to_u64(), other.abs().to_u64()) {
            return BigInt::from(gcd_u64(a, b));
        }
        self.gcd_tier(GcdTier::HalfGcd, false, other)
    }

    /// The GCD by a chosen tier, forced at the top (diagnostics and tests; see `tiers`).
    pub(crate) fn gcd_with(&self, tier: GcdTier, other: &BigInt) -> BigInt {
        self.gcd_tier(tier, true, other)
    }

    fn gcd_tier(&self, tier: GcdTier, force: bool, other: &BigInt) -> BigInt {
        let (_, a) = self.parts();
        let (_, b) = other.parts();
        BigInt::from_parts(false, gcd_mag(tier, a.slice(), b.slice(), force))
    }

    /// The extended GCD `(g, s, t)` with `s·self + t·other = g ≥ 0`: the pair Euclid's algorithm returns.
    pub fn ext_gcd(&self, other: &BigInt) -> (BigInt, BigInt, BigInt) {
        self.ext_gcd_tier(GcdTier::HalfGcd, false, other)
    }

    /// The extended GCD by a chosen tier, forced at the top; every tier returns the same triple (diagnostics and
    /// tests).
    pub(crate) fn ext_gcd_with(&self, tier: GcdTier, other: &BigInt) -> (BigInt, BigInt, BigInt) {
        self.ext_gcd_tier(tier, true, other)
    }

    fn ext_gcd_tier(&self, tier: GcdTier, force: bool, other: &BigInt) -> (BigInt, BigInt, BigInt) {
        let (a, b) = (self.abs(), other.abs());
        if tier == GcdTier::Euclid || a.is_zero() || b.is_zero() {
            return self.ext_gcd_euclid(other);
        }
        let (g, s, _) = ext_mag(tier, a.parts().1.slice(), b.parts().1.slice(), force);
        let g = BigInt::from_parts(false, g);
        // Bézout pairs are (s + k·b/g, t − k·a/g); Euclid's has |s| < (b/g)/2, unique once b/g > 2.
        let bg = b.div_exact(&g).expect("the GCD divides b");
        if bg <= BigInt::from(2) {
            return self.ext_gcd_euclid(other);
        }
        let mut s = s.checked_rem_euclid(&bg).expect("b/g > 0");
        if &s + &s > bg {
            s = &s - &bg;
        }
        let t = (&g - &(&s * &a)).div_exact(&b).expect("a Bézout pair");
        let s = if self.is_negative() { -s } else { s };
        let t = if other.is_negative() { -t } else { t };
        (g, s, t)
    }

    /// Step 1's extended Euclid, kept as the reference and for the cases the fast path leaves to it.
    pub(crate) fn ext_gcd_euclid(&self, other: &BigInt) -> (BigInt, BigInt, BigInt) {
        let (mut r0, mut r1) = (self.abs(), other.abs());
        let (mut s0, mut s1) = (BigInt::ONE, BigInt::ZERO);
        let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
        while !r1.is_zero() {
            let (q, r) = r0.div_rem_trunc(&r1);
            (r0, r1) = (r1, r);
            let s2 = &s0 - &(&q * &s1);
            (s0, s1) = (s1, s2);
            let t2 = &t0 - &(&q * &t1);
            (t0, t1) = (t1, t2);
        }
        let s = if self.is_negative() { -s0 } else { s0 };
        let t = if other.is_negative() { -t0 } else { t0 };
        (r0, s, t)
    }

    /// Euclid's remainder sequence r₀ = |self|, r₁ = |other|, rᵢ₊₁ = rᵢ₋₁ mod rᵢ, stopped at the first k ≥ 1 with
    /// rₖ < `bound`, with Euclid's own cofactors (s₀, t₀) = (1, 0), (s₁, t₁) = (0, 1),
    /// sᵢ₊₁ = sᵢ₋₁ − qᵢ·sᵢ, tᵢ₊₁ = tᵢ₋₁ − qᵢ·tᵢ, each negated only when its input is negative, so that
    /// s·self + t·other = rₖ. `None` when `bound ≤ 0`. Every tier returns the same result.
    ///
    /// For every k ≥ 1, `r_prev·|t| ≤ |self|` and `r_prev·|s| ≤ |other|`. Rational reconstruction of u mod m with
    /// bounds N, D (unique only when 2·N·D < m): `m.ext_gcd_until(u, N + 1)` gives n = r, d = t; accept when d ≠ 0,
    /// |d| ≤ D and gcd(n, d) = 1. Charge `cost::ext_gcd`.
    pub fn ext_gcd_until(&self, other: &BigInt, bound: &BigInt) -> Option<EuclidStop> {
        self.ext_gcd_until_tier(GcdTier::Lehmer, other, bound)
    }

    /// [`BigInt::ext_gcd_until`] by a chosen tier (diagnostics and tests): `Euclid` runs the reference; `Lehmer` and
    /// `HalfGcd` run Lehmer steps (no half-GCD step is taken: in rational reconstruction the bound sits near the
    /// half-GCD's own stopping point).
    pub(crate) fn ext_gcd_until_with(&self, tier: GcdTier, other: &BigInt, bound: &BigInt) -> Option<EuclidStop> {
        self.ext_gcd_until_tier(tier, other, bound)
    }

    fn ext_gcd_until_tier(&self, tier: GcdTier, other: &BigInt, bound: &BigInt) -> Option<EuclidStop> {
        if !bound.is_positive() {
            return None;
        }
        if tier == GcdTier::Euclid {
            return self.ext_gcd_until_euclid(other, bound);
        }
        let (r0, r1) = (self.abs(), other.abs());
        if r1 < *bound {
            return Some(signed_stop(self, other, r0, r1, BigInt::ZERO, BigInt::ONE));
        }
        // Euclid's first quotient is 0 when r₀ < r₁: r₂ = r₀ with cofactors (1, 0), and the sequence continues from
        // (r₁, r₀) with the roles of the cofactors exchanged.
        let swapped = r0 < r1;
        if swapped && r0 < *bound {
            return Some(signed_stop(self, other, r1, r0, BigInt::ONE, BigInt::ZERO));
        }
        let (a, b) = if swapped { (r1, r0) } else { (r0, r1) };
        let (m, u, v) = reduce_until(a.parts().1.slice(), b.parts().1.slice(), bound.parts().1.slice());
        // (a, b) = M·(u, v), so v = det·(−m₁₀·a + m₀₀·b).
        let det_negative = m.negative;
        let [m00, _, m10, _] = m.m;
        let (sa, tb) = (
            BigInt::from_parts(!det_negative, m10),
            BigInt::from_parts(det_negative, m00),
        );
        let (s, t) = if swapped { (tb, sa) } else { (sa, tb) };
        Some(signed_stop(
            self,
            other,
            BigInt::from_parts(false, u),
            BigInt::from_parts(false, v),
            s,
            t,
        ))
    }

    /// The reference for [`BigInt::ext_gcd_until`]: Euclid's sequence with full divisions.
    pub(crate) fn ext_gcd_until_euclid(&self, other: &BigInt, bound: &BigInt) -> Option<EuclidStop> {
        if !bound.is_positive() {
            return None;
        }
        let (mut r0, mut r1) = (self.abs(), other.abs());
        let (mut s0, mut s1) = (BigInt::ONE, BigInt::ZERO);
        let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
        while r1 >= *bound {
            let (q, r) = r0.div_rem_trunc(&r1);
            (r0, r1) = (r1, r);
            let s2 = &s0 - &(&q * &s1);
            (s0, s1) = (s1, s2);
            let t2 = &t0 - &(&q * &t1);
            (t0, t1) = (t1, t2);
        }
        Some(signed_stop(self, other, r0, r1, s1, t1))
    }

    /// The inverse of `self` modulo `m` in `[0, m)`; `None` when `m ≤ 0` or `gcd(self, m) ≠ 1`.
    /// Every value is invertible modulo 1, with inverse 0.
    pub fn mod_inverse(&self, m: &BigInt) -> Option<BigInt> {
        if !m.is_positive() {
            return None;
        }
        if m.is_one() {
            return Some(BigInt::ZERO);
        }
        let a = self.checked_rem_euclid(m)?;
        let (g, s, _) = a.ext_gcd(m);
        if !g.is_one() {
            return None;
        }
        s.checked_rem_euclid(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::testing::digits;

    /// Sizes for these unoptimized tests: the extended GCD's crossover, at most 200 digits (the forced tiers split at
    /// any size; `tests/fast_gcd.rs` runs the crossover itself optimized).
    const T: usize = if GCDEXT_HGCD < 200 { GCDEXT_HGCD } else { 200 };

    fn value(s: &mut u64, n: usize, style: u64, negative: bool) -> BigInt {
        BigInt::from_parts(negative, nat::trimmed(&digits(s, n, style)).to_vec())
    }

    fn check_all(a: &BigInt, b: &BigInt, what: &str) {
        let want = a.ext_gcd_euclid(b);
        for tier in [GcdTier::Euclid, GcdTier::Lehmer, GcdTier::HalfGcd] {
            assert_eq!(a.gcd_with(tier, b), want.0, "gcd {tier:?} {what}");
            assert_eq!(a.ext_gcd_with(tier, b), want, "ext_gcd {tier:?} {what}");
        }
        assert_eq!(a.gcd(b), want.0, "gcd {what}");
        assert_eq!(a.ext_gcd(b), want, "ext_gcd {what}");
    }

    #[test]
    fn every_tier_matches_euclid() {
        // Larger sizes and every sign pattern run optimized in tests/fast_gcd.rs.
        let mut s = 51;
        let t = T;
        for (an, bn) in [
            (3usize, 2usize),
            (20, 20),
            (t, t),
            (t + 1, t),
            (2 * t + 5, 2 * t),
            (t, 40),
        ] {
            for style in 0..5 {
                let (na, nb) = (style % 2 == 1, style % 3 == 1);
                let a = value(&mut s, an, style, na);
                let b = value(&mut s, bn, style + 2, nb);
                check_all(&a, &b, &alloc::format!("{an}x{bn} style {style}"));
                if style == 0 {
                    check_all(&b, &a, &alloc::format!("{bn}x{an} swapped"));
                }
            }
        }
    }

    #[test]
    fn common_factors_divisors_and_powers_of_two() {
        let mut s = 52;
        let n = T + 20;
        let g = value(&mut s, n / 3, 2, false);
        let x = value(&mut s, n, 2, false);
        let y = value(&mut s, n, 3, false);
        check_all(&(&x * &g), &(&y * &g), "common factor");
        check_all(&(&x * &y), &x, "one divides the other");
        check_all(&x, &x, "equal");
        check_all(
            &BigInt::ONE.shl(64 * n as u64),
            &BigInt::ONE.shl(32 * n as u64 + 7),
            "powers of two",
        );
        check_all(&(&x + &BigInt::ONE), &x, "consecutive");
    }

    #[test]
    fn fibonacci_pairs_are_the_worst_case() {
        let (mut f0, mut f1) = (BigInt::ONE, BigInt::ONE);
        for _ in 0..(T as u32 * crate::limb::LIMB_BITS * 3 / 2) {
            let f2 = &f0 + &f1;
            (f0, f1) = (f1, f2);
        }
        check_all(&f1, &f0, "consecutive Fibonacci");
    }

    #[test]
    fn modular_inverses_follow() {
        let mut s = 53;
        let m = value(&mut s, T + 9, 2, false);
        let m = if m.is_even() { &m + &BigInt::ONE } else { m };
        for style in 0..5 {
            let a = value(&mut s, T + 3, style, style % 2 == 1);
            if let Some(inv) = a.mod_inverse(&m) {
                assert!(
                    (&(&a * &inv) - &BigInt::ONE)
                        .checked_rem_euclid(&m)
                        .is_some_and(|r| r.is_zero())
                );
            } else {
                assert!(!a.gcd(&m).is_one());
            }
        }
    }
}
