// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Digits ("limbs") and the single-digit primitives every kernel is built from.
//!
//! WebAssembly uses 32-bit digits (its 64-bit multiply has no 128-bit result); native builds use 64-bit digits.
//! The `limb32` feature forces 32-bit digits on a native build, so the WebAssembly digit size is tested natively.
//! Results never depend on the digit size; only speed does.
//!
//! The reciprocal-based divisions follow Möller and Granlund, "Improved division by invariant integers",
//! IEEE Transactions on Computers 60(2), 2011 (Algorithms 4, 5 and 6), in the form GMP uses.

#[cfg(any(target_arch = "wasm32", feature = "limb32"))]
mod width {
    pub type Limb = u32;
    pub type Wide = u64;

    /// A digit as a `u64`.
    #[inline]
    pub fn to_u64(d: Limb) -> u64 {
        u64::from(d)
    }

    /// The low digit of a `u64` (truncating).
    #[inline]
    pub fn low_digit(x: u64) -> Limb {
        x as Limb
    }

    /// A `u64` as one digit, if it fits.
    #[inline]
    pub fn fits_digit(x: u64) -> Option<Limb> {
        Limb::try_from(x).ok()
    }
}

#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
mod width {
    pub type Limb = u64;
    pub type Wide = u128;

    /// A digit as a `u64`.
    #[inline]
    pub fn to_u64(d: Limb) -> u64 {
        d
    }

    /// The low digit of a `u64` (truncating).
    #[inline]
    pub fn low_digit(x: u64) -> Limb {
        x
    }

    /// A `u64` as one digit, if it fits.
    #[inline]
    pub fn fits_digit(x: u64) -> Option<Limb> {
        Some(x)
    }
}

pub use width::{Limb, Wide, fits_digit, low_digit, to_u64};

/// Bits per digit.
pub const LIMB_BITS: u32 = Limb::BITS;

/// `a·b` as `(low, high)`.
#[inline]
pub fn mul_wide(a: Limb, b: Limb) -> (Limb, Limb) {
    let p = Wide::from(a) * Wide::from(b);
    (p as Limb, (p >> LIMB_BITS) as Limb)
}

/// `a + b + carry` with `carry ∈ {0, 1}`, as `(sum, carry out)`.
#[inline]
pub fn add_carry(a: Limb, b: Limb, carry: Limb) -> (Limb, Limb) {
    let (s1, c1) = a.overflowing_add(b);
    let (s2, c2) = s1.overflowing_add(carry);
    (s2, Limb::from(c1 | c2))
}

/// `a − b − borrow` with `borrow ∈ {0, 1}`, as `(difference, borrow out)`.
#[inline]
pub fn sub_borrow(a: Limb, b: Limb, borrow: Limb) -> (Limb, Limb) {
    let (d1, b1) = a.overflowing_sub(b);
    let (d2, b2) = d1.overflowing_sub(borrow);
    (d2, Limb::from(b1 | b2))
}

/// `a·b + c + d` as `(low, high)`; never overflows two digits.
#[inline]
pub fn mul_add2(a: Limb, b: Limb, c: Limb, d: Limb) -> (Limb, Limb) {
    let p = Wide::from(a) * Wide::from(b) + Wide::from(c) + Wide::from(d);
    (p as Limb, (p >> LIMB_BITS) as Limb)
}

/// Two-digit `(high, low)` addition modulo `B²`.
#[inline]
fn add_2(h1: Limb, l1: Limb, h2: Limb, l2: Limb) -> (Limb, Limb) {
    let (l, c) = l1.overflowing_add(l2);
    (h1.wrapping_add(h2).wrapping_add(Limb::from(c)), l)
}

/// Two-digit `(high, low)` subtraction modulo `B²`.
#[inline]
fn sub_2(h1: Limb, l1: Limb, h2: Limb, l2: Limb) -> (Limb, Limb) {
    let (l, b) = l1.overflowing_sub(l2);
    (h1.wrapping_sub(h2).wrapping_sub(Limb::from(b)), l)
}

/// The reciprocal `⌊(B² − 1)/d⌋ − B` of a normalized digit `d` (top bit set).
#[inline]
pub fn reciprocal_word(d: Limb) -> Limb {
    debug_assert!(d >> (LIMB_BITS - 1) == 1, "divisor digit must be normalized");
    // For normalized d the quotient lies in [B, 2B), so keeping the low digit subtracts B.
    (Wide::MAX / Wide::from(d)) as Limb
}

/// Divides the two-digit `(u1, u0)` by the normalized digit `d` with `u1 < d`, using `v = reciprocal_word(d)`.
/// Returns `(quotient, remainder)` (Möller–Granlund Algorithm 4).
#[inline]
pub fn div_2by1(u1: Limb, u0: Limb, d: Limb, v: Limb) -> (Limb, Limb) {
    debug_assert!(u1 < d);
    let (q0, q1) = mul_wide(v, u1);
    let (q1, q0) = add_2(q1, q0, u1.wrapping_add(1), u0);
    let mut q1 = q1;
    let mut r = u0.wrapping_sub(q1.wrapping_mul(d));
    if r > q0 {
        q1 = q1.wrapping_sub(1);
        r = r.wrapping_add(d);
    }
    if r >= d {
        q1 = q1.wrapping_add(1);
        r -= d;
    }
    (q1, r)
}

/// The reciprocal of the normalized two-digit divisor `(d1, d0)` used by [`div_3by2`] (Algorithm 6).
#[inline]
pub fn reciprocal_3by2(d1: Limb, d0: Limb) -> Limb {
    let mut v = reciprocal_word(d1);
    let mut p = d1.wrapping_mul(v).wrapping_add(d0);
    if p < d0 {
        v = v.wrapping_sub(1);
        if p >= d1 {
            v = v.wrapping_sub(1);
            p = p.wrapping_sub(d1);
        }
        p = p.wrapping_sub(d1);
    }
    let (t0, t1) = mul_wide(d0, v);
    p = p.wrapping_add(t1);
    if p < t1 {
        v = v.wrapping_sub(1);
        if p > d1 || (p == d1 && t0 >= d0) {
            v = v.wrapping_sub(1);
        }
    }
    v
}

/// Divides the three-digit `(u2, u1, u0)` by the normalized `(d1, d0)` with `(u2, u1) < (d1, d0)`, using
/// `v = reciprocal_3by2(d1, d0)`. Returns `(quotient, remainder high, remainder low)` (Algorithm 5).
#[inline]
pub fn div_3by2(u2: Limb, u1: Limb, u0: Limb, d1: Limb, d0: Limb, v: Limb) -> (Limb, Limb, Limb) {
    let (q0, q) = mul_wide(v, u2);
    let (q, q0) = add_2(q, q0, u2, u1);
    let r1 = u1.wrapping_sub(d1.wrapping_mul(q));
    let (r1, r0) = sub_2(r1, u0, d1, d0);
    let (t0, t1) = mul_wide(d0, q);
    let (mut r1, mut r0) = sub_2(r1, r0, t1, t0);
    let mut q = q.wrapping_add(1);
    if r1 >= q0 {
        q = q.wrapping_sub(1);
        (r1, r0) = add_2(r1, r0, d1, d0);
    }
    if r1 > d1 || (r1 == d1 && r0 >= d0) {
        q = q.wrapping_add(1);
        (r1, r0) = sub_2(r1, r0, d1, d0);
    }
    (q, r1, r0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(h: Limb, l: Limb) -> Wide {
        (Wide::from(h) << LIMB_BITS) | Wide::from(l)
    }

    /// A fixed-seed generator (SplitMix64) for the digit-level checks.
    struct Mix(u64);
    impl Mix {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }
        fn limb(&mut self) -> Limb {
            self.next() as Limb
        }
    }

    const TOP: Limb = 1 << (LIMB_BITS - 1);

    #[test]
    fn two_by_one_matches_wide_division() {
        let mut g = Mix(1);
        for i in 0..200_000 {
            let d = match i % 4 {
                0 => TOP,
                1 => Limb::MAX,
                _ => g.limb() | TOP,
            };
            let v = reciprocal_word(d);
            let u1 = if i % 7 == 0 { d - 1 } else { g.limb() % d };
            let u0 = if i % 5 == 0 { Limb::MAX } else { g.limb() };
            let (q, r) = div_2by1(u1, u0, d, v);
            let n = wide(u1, u0);
            assert_eq!(Wide::from(q), n / Wide::from(d));
            assert_eq!(Wide::from(r), n % Wide::from(d));
        }
    }

    #[test]
    fn three_by_two_matches_long_division() {
        let mut g = Mix(2);
        for i in 0..200_000 {
            let d1 = if i % 9 == 0 { TOP } else { g.limb() | TOP };
            let d0 = match i % 3 {
                0 => 0,
                1 => Limb::MAX,
                _ => g.limb(),
            };
            let v = reciprocal_3by2(d1, d0);
            let d = wide(d1, d0);
            // (u2, u1) < (d1, d0)
            let top = if i % 11 == 0 {
                d - 1
            } else {
                ((Wide::from(g.limb()) << LIMB_BITS) | Wide::from(g.limb())) % d
            };
            let (u2, u1) = ((top >> LIMB_BITS) as Limb, top as Limb);
            let u0 = g.limb();
            let (q, r1, r0) = div_3by2(u2, u1, u0, d1, d0, v);
            // Check q·d + r = u with r < d, in three-digit arithmetic split across two wides.
            let r = wide(r1, r0);
            assert!(r < d);
            // u = top·B + u0; q·d + r must equal it.
            let (qd_lo, qd_mid) = mul_wide(q, d0);
            let (qd_mid2, qd_hi) = mul_wide(q, d1);
            let (mid, c) = add_carry(qd_mid, qd_mid2, 0);
            let hi = qd_hi + c;
            let (lo, c1) = add_carry(qd_lo, r0, 0);
            let (mid, c2) = add_carry(mid, r1, c1);
            let hi = hi + c2;
            assert_eq!((hi, mid, lo), (u2, u1, u0), "q·d + r ≠ u");
        }
    }

    #[test]
    fn carries_and_borrows() {
        assert_eq!(add_carry(Limb::MAX, 1, 0), (0, 1));
        assert_eq!(add_carry(Limb::MAX, Limb::MAX, 1), (Limb::MAX, 1));
        assert_eq!(sub_borrow(0, 1, 0), (Limb::MAX, 1));
        assert_eq!(sub_borrow(0, Limb::MAX, 1), (0, 1));
        assert_eq!(
            mul_add2(Limb::MAX, Limb::MAX, Limb::MAX, Limb::MAX),
            (Limb::MAX, Limb::MAX)
        );
    }
}
