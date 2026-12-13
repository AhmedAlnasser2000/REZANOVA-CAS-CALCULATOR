// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Multiplication by an exact three-prime number-theoretic transform with Garner reconstruction.
//!
//! Operands are cut into 32-bit pieces (a 64-bit digit gives two). The cyclic convolution of the pieces is computed
//! modulo the primes 2,013,265,921 = 15·2²⁷ + 1, 1,811,939,329 = 27·2²⁶ + 1 and 469,762,049 = 7·2²⁶ + 1, each with
//! residues in `u32` and Montgomery products in `u64` (so WebAssembly's 64-bit multiply is enough). A
//! transform has at most 2²⁶ points, and every exact coefficient is below `n·(2³² − 1)² < 2⁹⁰ < p₁p₂p₃` for
//! `n ≤ 2²⁶`, so Garner's reconstruction in `u128` recovers it exactly; the carries then rebuild the digits.
//! Larger operands are split and multiplied part by part, so no product is refused.
//!
//! The forward transform is decimation in frequency (natural order in, bit-reversed out) and the inverse is
//! decimation in time (bit-reversed in, natural out), so no reordering pass is needed.

use alloc::vec;
use alloc::vec::Vec;

use super::add::add_in_place;
use super::thresholds::TFT_FILL;
use crate::limb::{LIMB_BITS, Limb, low_digit, to_u64};

/// The most points one transform may have (the two smaller primes have 2²⁶ as their largest power-of-two order).
pub const MAX_POINTS: usize = 1 << 26;

/// One prime with its Montgomery constants (`R = 2³²`).
pub(super) struct Prime {
    pub(super) p: u32,
    /// `−p⁻¹ mod 2³²`.
    neg_inv: u32,
    /// `R² mod p`.
    r2: u32,
    /// A primitive root modulo `p`.
    g: u32,
}

impl Prime {
    const fn new(p: u32, g: u32) -> Prime {
        // Newton iteration for p⁻¹ mod 2³² (p odd): each step doubles the correct low bits.
        let mut inv: u32 = 1;
        let mut i = 0;
        while i < 5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(p.wrapping_mul(inv)));
            i += 1;
        }
        let r = (1u64 << 32) % p as u64;
        let r2 = ((r * r) % p as u64) as u32;
        Prime {
            p,
            neg_inv: inv.wrapping_neg(),
            r2,
            g,
        }
    }

    /// Montgomery product `a·b·R⁻¹ mod p` for `a·b < p·R`.
    #[inline(always)]
    pub(super) fn mul(&self, a: u32, b: u32) -> u32 {
        let t = u64::from(a) * u64::from(b);
        let m = (t as u32).wrapping_mul(self.neg_inv);
        let u = ((t + u64::from(m) * u64::from(self.p)) >> 32) as u32;
        if u >= self.p { u - self.p } else { u }
    }

    /// `x` into Montgomery form (any `x < 2³²`).
    #[inline(always)]
    pub(super) fn to_mont(&self, x: u32) -> u32 {
        self.mul(x, self.r2)
    }

    #[inline(always)]
    pub(super) fn add(&self, a: u32, b: u32) -> u32 {
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }

    #[inline(always)]
    pub(super) fn sub(&self, a: u32, b: u32) -> u32 {
        if a >= b { a - b } else { a + self.p - b }
    }

    /// `base^e mod p` on plain residues.
    pub(super) fn pow(&self, base: u32, mut e: u64) -> u32 {
        let p = u64::from(self.p);
        let (mut acc, mut b) = (1u64, u64::from(base) % p);
        while e > 0 {
            if e & 1 == 1 {
                acc = acc * b % p;
            }
            b = b * b % p;
            e >>= 1;
        }
        acc as u32
    }

    /// Montgomery-form powers `ω⁰ … ω^(n/2 − 1)` of a primitive `n`-th root of unity (or of its inverse).
    pub(super) fn twiddles(&self, n: usize, inverse: bool) -> Vec<u32> {
        let mut w = self.pow(self.g, u64::from(self.p - 1) / n as u64);
        if inverse {
            w = self.pow(w, u64::from(self.p - 2));
        }
        let wm = self.to_mont(w);
        let mut out = Vec::with_capacity(n / 2);
        let mut cur = self.to_mont(1);
        for _ in 0..n / 2 {
            out.push(cur);
            cur = self.mul(cur, wm);
        }
        out
    }

    /// One level of the forward transform: butterflies `len` apart in every group of `2·len`. `tw` is the twiddle table
    /// of a transform of `2·tw.len()` points (so a block of `a` may be any power-of-two part of it); with `simd`, levels
    /// of at least four butterflies per group run four lanes at a time.
    pub(super) fn dif_level(&self, a: &mut [u32], tw: &[u32], len: usize, simd: bool) {
        let stride = tw.len() / len;
        #[cfg(any(
            all(target_arch = "wasm32", target_feature = "simd128"),
            all(test, feature = "limb32")
        ))]
        if simd && len >= 4 {
            self.forward_level4(a, tw, len, stride);
            return;
        }
        let _ = simd;
        for start in (0..a.len()).step_by(2 * len) {
            for j in 0..len {
                let (u, v) = (a[start + j], a[start + j + len]);
                a[start + j] = self.add(u, v);
                a[start + j + len] = self.mul(self.sub(u, v), tw[j * stride]);
            }
        }
    }

    /// In-place forward transform (decimation in frequency; output in bit-reversed order) of the block `a`, with the
    /// twiddles of [`Prime::dif_level`].
    pub(super) fn forward(&self, a: &mut [u32], tw: &[u32], simd: bool) {
        let mut len = a.len() / 2;
        while len >= 1 {
            self.dif_level(a, tw, len, simd);
            len /= 2;
        }
    }

    /// In-place inverse transform without the `1/n` factor (decimation in time; bit-reversed input) of the block `a`;
    /// `tw` and `simd` as in [`Prime::dif_level`].
    pub(super) fn inverse(&self, a: &mut [u32], tw: &[u32], simd: bool) {
        let n = a.len();
        let mut len = 1;
        while len < n {
            let stride = tw.len() / len;
            #[cfg(any(
                all(target_arch = "wasm32", target_feature = "simd128"),
                all(test, feature = "limb32")
            ))]
            if simd && len >= 4 {
                self.inverse_level4(a, tw, len, stride);
                len *= 2;
                continue;
            }
            let _ = simd;
            for start in (0..n).step_by(2 * len) {
                for j in 0..len {
                    let u = a[start + j];
                    let v = self.mul(a[start + j + len], tw[j * stride]);
                    a[start + j] = self.add(u, v);
                    a[start + j + len] = self.sub(u, v);
                }
            }
            len *= 2;
        }
    }

    /// The cyclic convolution of `x` and `y` (or `x` with itself) over `n` points, as plain residues; with `simd`
    /// (SIMD build only), the butterflies, pointwise products and scaling run four lanes at a time.
    fn convolve(&self, x: &[u32], y: Option<&[u32]>, n: usize, simd: bool) -> Vec<u32> {
        let simd = simd && VECTOR;
        let (fw, inv) = (self.twiddles(n, false), self.twiddles(n, true));
        let load = |v: &[u32]| {
            let mut out = vec![0u32; n];
            for (o, &d) in out.iter_mut().zip(v) {
                *o = self.to_mont(d);
            }
            out
        };
        let mut fx = load(x);
        self.forward(&mut fx, &fw, simd);
        let fy = y.map(|y| {
            let mut fy = load(y);
            self.forward(&mut fy, &fw, simd);
            fy
        });
        // Leave Montgomery form and divide by n at once after the inverse: mul(x·R, n⁻¹) = x·n⁻¹.
        let n_inv = self.pow(n as u32 % self.p, u64::from(self.p - 2));
        #[cfg(any(
            all(target_arch = "wasm32", target_feature = "simd128"),
            all(test, feature = "limb32")
        ))]
        if simd && n >= 4 {
            self.pointwise4(&mut fx, fy.as_deref());
            self.inverse(&mut fx, &inv, simd);
            self.scale4(&mut fx, n_inv);
            return fx;
        }
        match &fy {
            Some(fy) => {
                for (a, b) in fx.iter_mut().zip(fy) {
                    *a = self.mul(*a, *b);
                }
            }
            None => {
                for a in fx.iter_mut() {
                    *a = self.mul(*a, *a);
                }
            }
        }
        self.inverse(&mut fx, &inv, simd);
        for a in fx.iter_mut() {
            *a = self.mul(*a, n_inv);
        }
        fx
    }
}

/// Whether this build has the four-lane butterflies (the SIMD WebAssembly build, and native tests with 32-bit
/// digits through the scalar stand-in).
pub(super) const VECTOR: bool = cfg!(any(
    all(target_arch = "wasm32", target_feature = "simd128"),
    all(test, feature = "limb32")
));

/// Four butterflies at a time (W0A-3 BIGINT2 part 2c): Montgomery arithmetic on four lanes. Low product halves come
/// from 32-bit lane multiplies, full products from widening ones, and `min(x, x − p)` reduces without branches (every
/// prime is below `2³¹`, so no sum overflows).
#[cfg(any(
    all(target_arch = "wasm32", target_feature = "simd128"),
    all(test, feature = "limb32")
))]
mod vector {
    use super::Prime;
    use crate::nat::lanes::U32x4;

    fn load(a: &[u32], i: usize) -> U32x4 {
        U32x4::load(a[i..i + 4].try_into().expect("four residues"))
    }

    fn store(a: &mut [u32], i: usize, v: U32x4) {
        a[i..i + 4].copy_from_slice(&v.to_array());
    }

    impl Prime {
        /// `p` in four lanes, opaque to the compiler: a known splat would turn the widening multiply `m·p` into a
        /// 64-bit lane multiply, which engines emulate slowly.
        #[inline(always)]
        fn p4(&self) -> U32x4 {
            core::hint::black_box(U32x4::splat(self.p))
        }

        #[inline(always)]
        fn add4(a: U32x4, b: U32x4, p: U32x4) -> U32x4 {
            let s = a.wrapping_add(b);
            s.min(s.wrapping_sub(p))
        }

        #[inline(always)]
        fn sub4(a: U32x4, b: U32x4, p: U32x4) -> U32x4 {
            let d = a.wrapping_sub(b);
            d.min(d.wrapping_add(p))
        }

        /// Montgomery products `aᵢ·bᵢ·R⁻¹ mod p` in four lanes (`p` from [`Prime::p4`]). `p` passes through
        /// `black_box` here too, inside the loop: a loop-invariant multiplicand gets its widening hoisted and the
        /// multiply rewritten as a 64-bit lane multiply.
        #[inline(always)]
        fn mul4(&self, a: U32x4, b: U32x4, p: U32x4) -> U32x4 {
            let m = a.wrapping_mul(b).wrapping_mul(U32x4::splat(self.neg_inv));
            let q = core::hint::black_box(p);
            let lo = a.mul_low(b).add(m.mul_low(q));
            let hi = a.mul_high(b).add(m.mul_high(q));
            let u = U32x4::high_words(lo, hi);
            u.min(u.wrapping_sub(p))
        }

        /// The twiddles `tw[j·stride], …, tw[(j + 3)·stride]`.
        #[inline(always)]
        fn twiddles4(tw: &[u32], j: usize, stride: usize) -> U32x4 {
            U32x4::load(&core::array::from_fn(|k| tw[(j + k) * stride]))
        }

        /// One forward level of groups of `2·len` (`len` a multiple of 4).
        pub(super) fn forward_level4(&self, a: &mut [u32], tw: &[u32], len: usize, stride: usize) {
            let p = self.p4();
            for start in (0..a.len()).step_by(2 * len) {
                for j in (0..len).step_by(4) {
                    let (u, v) = (load(a, start + j), load(a, start + j + len));
                    store(a, start + j, Self::add4(u, v, p));
                    let d = Self::sub4(u, v, p);
                    store(a, start + j + len, self.mul4(d, Self::twiddles4(tw, j, stride), p));
                }
            }
        }

        /// One inverse level of groups of `2·len` (`len` a multiple of 4).
        pub(super) fn inverse_level4(&self, a: &mut [u32], tw: &[u32], len: usize, stride: usize) {
            let p = self.p4();
            for start in (0..a.len()).step_by(2 * len) {
                for j in (0..len).step_by(4) {
                    let u = load(a, start + j);
                    let v = self.mul4(load(a, start + j + len), Self::twiddles4(tw, j, stride), p);
                    store(a, start + j, Self::add4(u, v, p));
                    store(a, start + j + len, Self::sub4(u, v, p));
                }
            }
        }

        /// `x ← x·y` (or `x·x`) pointwise, `x.len()` a multiple of 4.
        pub(in crate::nat) fn pointwise4(&self, x: &mut [u32], y: Option<&[u32]>) {
            let p = self.p4();
            for i in (0..x.len()).step_by(4) {
                let a = load(x, i);
                let b = y.map_or(a, |y| load(y, i));
                store(x, i, self.mul4(a, b, p));
            }
        }

        /// `x ← x·c` (Montgomery), `x.len()` a multiple of 4.
        pub(in crate::nat) fn scale4(&self, x: &mut [u32], c: u32) {
            let (p, c) = (self.p4(), core::hint::black_box(U32x4::splat(c)));
            for i in (0..x.len()).step_by(4) {
                let a = load(x, i);
                store(x, i, self.mul4(a, c, p));
            }
        }
    }
}

pub(super) const P1: Prime = Prime::new(2_013_265_921, 31);
pub(super) const P2: Prime = Prime::new(1_811_939_329, 13);
pub(super) const P3: Prime = Prime::new(469_762_049, 3);

/// The 32-bit pieces of a magnitude, least significant first, without zero pieces on top.
fn pieces(a: &[Limb]) -> Vec<u32> {
    let per = (LIMB_BITS / 32) as usize;
    let mut out = Vec::with_capacity(a.len() * per);
    for &d in a {
        let x = to_u64(d);
        for j in 0..per {
            out.push((x >> (32 * j)) as u32);
        }
    }
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

/// `x mod p` for `x < 2⁶⁴`.
fn reduce(x: u64, p: u32) -> u64 {
    x % u64::from(p)
}

/// Garner's reconstruction of `x < p₁p₂p₃` from its residues.
#[inline]
fn garner(r1: u32, r2: u32, r3: u32) -> u128 {
    // t₂ = (r₂ − r₁)·p₁⁻¹ mod p₂;  t₃ = ((r₃ − r₁)·p₁⁻¹ − t₂)·p₂⁻¹ mod p₃;  x = r₁ + p₁·(t₂ + p₂·t₃).
    const P1_INV_MOD_P2: u64 = inverse(P1.p, P2.p);
    const P1_INV_MOD_P3: u64 = inverse(P1.p, P3.p);
    const P2_INV_MOD_P3: u64 = inverse(P2.p, P3.p);
    let (p2, p3) = (u64::from(P2.p), u64::from(P3.p));
    let t2 = (u64::from(r2) + p2 - reduce(u64::from(r1), P2.p)) % p2 * P1_INV_MOD_P2 % p2;
    let u = (u64::from(r3) + p3 - reduce(u64::from(r1), P3.p)) % p3 * P1_INV_MOD_P3 % p3;
    let t3 = (u + p3 - reduce(t2, P3.p)) % p3 * P2_INV_MOD_P3 % p3;
    u128::from(r1) + u128::from(P1.p) * (u128::from(t2) + u128::from(P2.p) * u128::from(t3))
}

/// `a⁻¹ mod m` for coprime `a`, `m` (compile time).
const fn inverse(a: u32, m: u32) -> u64 {
    let (mut r0, mut r1) = (m as i64, (a % m) as i64);
    let (mut s0, mut s1) = (0i64, 1i64);
    while r1 != 0 {
        let q = r0 / r1;
        let (r2, s2) = (r0 - q * r1, s0 - q * s1);
        r0 = r1;
        r1 = r2;
        s0 = s1;
        s1 = s2;
    }
    (((s0 % m as i64) + m as i64) % m as i64) as u64
}

/// Rebuilds digits from the three residue vectors into `out` (which is zeroed first).
fn assemble(out: &mut [Limb], c1: &[u32], c2: &[u32], c3: &[u32], len: usize) {
    let per = (LIMB_BITS / 32) as usize;
    out.fill(0);
    let mut carry: u128 = 0;
    let mut word: u64 = 0;
    let mut filled = 0;
    let mut digit = 0;
    let total = out.len() * per;
    for i in 0..total {
        if i < len {
            carry += garner(c1[i], c2[i], c3[i]);
        }
        let piece = (carry & 0xffff_ffff) as u64;
        carry >>= 32;
        word |= piece << (32 * filled);
        filled += 1;
        if filled == per {
            out[digit] = low_digit(word);
            digit += 1;
            word = 0;
            filled = 0;
        }
    }
    debug_assert_eq!(carry, 0);
}

/// `out = a · b` (any lengths, `out.len() == a.len() + b.len()`).
pub fn mul_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    mul_into_with(out, a, b, false);
}

/// `out = a²` (`out.len() == 2·a.len()`).
pub fn sqr_into(out: &mut [Limb], a: &[Limb]) {
    sqr_into_with(out, a, false);
}

/// Which transform a product runs: the padded one, the truncated one (`tft.rs`, W0A-7 BIGINT3), or the measured
/// choice: truncated while the product fills at most `TFT_FILL` thousandths of its power of two, padded above (just
/// below a power of two the truncated transform's extra passes cost more than they save).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Padded,
    Truncated,
    Measured,
}

/// Whether a product of `len` pieces on `n` points runs truncated.
fn truncated(variant: Variant, len: usize, n: usize) -> bool {
    len < n
        && match variant {
            Variant::Padded => false,
            Variant::Truncated => true,
            Variant::Measured => len * 1000 <= TFT_FILL * n,
        }
}

/// [`mul_into`], with the four-lane butterflies when `simd` is set and this build has them.
pub fn mul_into_with(out: &mut [Limb], a: &[Limb], b: &[Limb], simd: bool) {
    mul_into_as(out, a, b, simd, Variant::Measured);
}

/// [`mul_into_with`] by the given variant (the padded transform is the reference in tests and timing).
pub fn mul_into_as(out: &mut [Limb], a: &[Limb], b: &[Limb], simd: bool, variant: Variant) {
    debug_assert_eq!(out.len(), a.len() + b.len());
    let (pa, pb) = (pieces(a), pieces(b));
    if pa.is_empty() || pb.is_empty() {
        out.fill(0);
        return;
    }
    let len = pa.len() + pb.len() - 1;
    if len > MAX_POINTS {
        return split_into(out, a, b);
    }
    let n = len.next_power_of_two();
    let [c1, c2, c3] = [&P1, &P2, &P3].map(|p| {
        if truncated(variant, len, n) {
            p.convolve_truncated(&pa, Some(&pb), n, len, simd)
        } else {
            p.convolve(&pa, Some(&pb), n, simd)
        }
    });
    assemble(out, &c1, &c2, &c3, len);
}

/// [`sqr_into`], with the four-lane butterflies when `simd` is set and this build has them.
pub fn sqr_into_with(out: &mut [Limb], a: &[Limb], simd: bool) {
    sqr_into_as(out, a, simd, Variant::Measured);
}

/// [`sqr_into_with`] by the given variant.
pub fn sqr_into_as(out: &mut [Limb], a: &[Limb], simd: bool, variant: Variant) {
    debug_assert_eq!(out.len(), 2 * a.len());
    let pa = pieces(a);
    if pa.is_empty() {
        out.fill(0);
        return;
    }
    let len = 2 * pa.len() - 1;
    if len > MAX_POINTS {
        return split_into(out, a, a);
    }
    let n = len.next_power_of_two();
    let [c1, c2, c3] = [&P1, &P2, &P3].map(|p| {
        if truncated(variant, len, n) {
            p.convolve_truncated(&pa, None, n, len, simd)
        } else {
            p.convolve(&pa, None, n, simd)
        }
    });
    assemble(out, &c1, &c2, &c3, len);
}

/// Products too long for one transform: the longer operand is halved and each half multiplied separately.
fn split_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mid = long.len() / 2;
    out.fill(0);
    for (offset, part) in [(0, &long[..mid]), (mid, &long[mid..])] {
        let product = super::mul::mul(super::trimmed(part), super::trimmed(short));
        if !product.is_empty() {
            let carry = add_in_place(&mut out[offset..], &product);
            debug_assert_eq!(carry, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, square_basecase_into};
    use crate::nat::testing::digits;

    #[test]
    fn the_primes_have_the_stated_roots_and_constants() {
        for (pr, factors) in [(&P1, [2u64, 3, 5]), (&P2, [2, 3, 3]), (&P3, [2, 7, 7])] {
            let p = u64::from(pr.p);
            // g is a primitive root: g^((p−1)/q) ≠ 1 for every prime q dividing p − 1.
            for q in factors {
                assert_ne!(pr.pow(pr.g, (p - 1) / q), 1, "{p}");
            }
            assert_eq!(pr.p.wrapping_mul(pr.neg_inv.wrapping_neg()), 1);
            assert_eq!(u64::from(pr.r2), (1u128 << 64).rem_euclid(u128::from(p)) as u64);
            assert_eq!((p - 1) % (1 << 26), 0);
        }
        assert_eq!(inverse(P1.p, P2.p) * u64::from(P1.p) % u64::from(P2.p), 1);
    }

    #[test]
    fn garner_recovers_the_largest_coefficients() {
        let m = u128::from(P1.p) * u128::from(P2.p) * u128::from(P3.p);
        for x in [0u128, 1, u128::from(u64::MAX), (1u128 << 90) - 1, m - 1] {
            let r = |p: u32| (x % u128::from(p)) as u32;
            assert_eq!(garner(r(P1.p), r(P2.p), r(P3.p)), x);
        }
    }

    #[test]
    fn transform_products_match_the_basecase() {
        let mut s = 21;
        for (an, bn) in [
            (1usize, 1usize),
            (2, 1),
            (5, 3),
            (16, 16),
            (17, 15),
            (64, 64),
            (100, 7),
            (257, 255),
            (600, 333),
        ] {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 3);
                let mut want = vec![0; an + bn];
                mul_basecase_into(&mut want, &a, &b);
                let mut got = vec![0; an + bn];
                mul_into(&mut got, &a, &b);
                assert_eq!(got, want, "{an}x{bn} style {style}");
            }
        }
    }

    #[test]
    fn transform_squares_match_the_basecase() {
        let mut s = 22;
        for n in [1usize, 2, 31, 32, 33, 128, 500] {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                sqr_into(&mut got, &a);
                assert_eq!(got, want, "{n} style {style}");
            }
        }
    }

    #[test]
    fn worst_case_coefficients_at_power_of_two_boundaries() {
        // All pieces 2³² − 1 maximize every convolution coefficient.
        for pieces_len in [512usize, 513, 1024, 1025] {
            let digits_len = pieces_len.div_ceil((LIMB_BITS / 32) as usize);
            let a = vec![Limb::MAX; digits_len];
            let mut want = vec![0; 2 * digits_len];
            square_basecase_into(&mut want, &a);
            let mut got = vec![0; 2 * digits_len];
            mul_into(&mut got, &a, &a.clone());
            assert_eq!(got, want, "{pieces_len}");
            sqr_into(&mut got, &a);
            assert_eq!(got, want, "{pieces_len} squared");
        }
    }

    #[test]
    fn the_split_path_matches_one_transform() {
        let mut s = 23;
        let a = digits(&mut s, 300, 2);
        let b = digits(&mut s, 120, 3);
        let mut want = vec![0; 420];
        mul_into(&mut want, &a, &b);
        let mut got = vec![0; 420];
        split_into(&mut got, &a, &b);
        assert_eq!(got, want);
    }

    /// The four-lane butterflies (through the scalar stand-in natively) against the scalar transform, products and
    /// squares, from the smallest transforms to the split path's neighbourhood.
    #[cfg(feature = "limb32")]
    #[test]
    fn four_lane_butterflies_match_the_scalar_transform() {
        let mut s = 81;
        for (an, bn) in [
            (1usize, 1usize),
            (2, 1),
            (3, 2),
            (4, 4),
            (7, 5),
            (16, 16),
            (33, 17),
            (100, 3),
            (300, 299),
            (1024, 513),
        ] {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let (mut want, mut got) = (vec![0; an + bn], vec![0; an + bn]);
                mul_into_with(&mut want, &a, &b, false);
                mul_into_with(&mut got, &a, &b, true);
                assert_eq!(got, want, "{an}x{bn} style {style}");
                let (mut want, mut got) = (vec![0; 2 * an], vec![0; 2 * an]);
                sqr_into_with(&mut want, &a, false);
                sqr_into_with(&mut got, &a, true);
                assert_eq!(got, want, "square {an} style {style}");
            }
        }
        // The largest residues in every lane.
        let a = vec![Limb::MAX; 600];
        let (mut want, mut got) = (vec![0; 1200], vec![0; 1200]);
        sqr_into_with(&mut want, &a, false);
        sqr_into_with(&mut got, &a, true);
        assert_eq!(got, want, "all ones");
    }
}
