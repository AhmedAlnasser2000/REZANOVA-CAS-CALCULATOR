// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The truncated transform (W0A-7 BIGINT3; van der Hoeven, "The truncated Fourier transform and applications",
//! ISSAC 2004): a product of `t` coefficients is convolved on `n = 2^⌈log₂ t⌉` points, but only the first `t` outputs
//! of the forward transform are computed and only `t` coefficients are recovered, so a size just past a power of two
//! costs about as much as that power of two instead of twice as much. The arithmetic, the primes and the results are
//! those of the padded transform (`ntt.rs`); only the work changes.
//!
//! Positions follow the decimation-in-frequency layout of `ntt.rs`: after one level on a block of `m` points, the
//! first half holds `sⱼ = xⱼ + xⱼ₊ₕ` and the second `dⱼ = (xⱼ − xⱼ₊ₕ)·ωʲ` (`h = m/2`, `ω` of order `m`), and each half
//! is transformed on its own. So the first `t` outputs of a block need:
//! - for `t ≤ h`, the first `t` outputs of the `s` half only;
//! - for `t > h`, the whole `s` half and the first `t − h` outputs of the `d` half.
//!
//! The inverse recovers the first `t` inputs of a block from its first `t` outputs and its inputs from `t` on (known:
//! zero for a product):
//! - for `t ≤ h`: `sⱼ` is known for `j ≥ t`, so the `s` half is the same problem; then `xⱼ = sⱼ − xⱼ₊ₕ`;
//! - for `t > h`: the whole `s` half is inverted; for `j ≥ t − h`, `xⱼ₊ₕ` is known, so `xⱼ = sⱼ − xⱼ₊ₕ` and
//!   `dⱼ = (xⱼ − xⱼ₊ₕ)·ωʲ`; the `d` half is then the same problem with `t − h`; finally
//!   `xⱼ = (sⱼ + dⱼω⁻ʲ)/2` and `xⱼ₊ₕ = (sⱼ − dⱼω⁻ʲ)/2` for `j < t − h`.

use alloc::vec;
use alloc::vec::Vec;

use super::ntt::{Prime, VECTOR};

impl Prime {
    /// `m⁻¹` in Montgomery form (`m` a power of two up to the transform's size).
    fn inv_mont(&self, m: usize) -> u32 {
        self.to_mont(self.pow(m as u32 % self.p, u64::from(self.p - 2)))
    }

    /// The first `t` outputs (in place, positions `0 … t − 1`) of the forward transform of the block `a`; the rest of
    /// `a` is left in an unspecified state. `tw` as in [`Prime::dif_level`].
    pub(super) fn tft_forward(&self, a: &mut [u32], t: usize, tw: &[u32], simd: bool) {
        let m = a.len();
        if t >= m {
            return self.forward(a, tw, simd);
        }
        if t == 0 {
            return;
        }
        let h = m / 2;
        if t <= h {
            let (lo, hi) = a.split_at_mut(h);
            for (u, &v) in lo.iter_mut().zip(hi.iter()) {
                *u = self.add(*u, v);
            }
            self.tft_forward(lo, t, tw, simd);
        } else {
            self.dif_level(a, tw, h, simd);
            let (lo, hi) = a.split_at_mut(h);
            self.forward(lo, tw, simd);
            self.tft_forward(hi, t - h, tw, simd);
        }
    }

    /// The first `t` inputs of the block `a` (in Montgomery form), in place, from its first `t` outputs in
    /// `a[..t]` and its known inputs in `a[t..]`; the rest of `a` is left in an unspecified state. `fw` and `inv` are
    /// the forward and inverse twiddle tables of [`Prime::dif_level`].
    pub(super) fn tft_inverse(&self, a: &mut [u32], t: usize, fw: &[u32], inv: &[u32], simd: bool) {
        let m = a.len();
        if t == 0 {
            return;
        }
        if t >= m {
            self.inverse(a, inv, simd);
            let minv = self.inv_mont(m);
            for x in a.iter_mut() {
                *x = self.mul(*x, minv);
            }
            return;
        }
        let h = m / 2;
        let stride = fw.len() / h;
        let (lo, hi) = a.split_at_mut(h);
        if t <= h {
            for j in t..h {
                lo[j] = self.add(lo[j], hi[j]);
            }
            self.tft_inverse(lo, t, fw, inv, simd);
            for j in 0..t {
                lo[j] = self.sub(lo[j], hi[j]);
            }
        } else {
            let k = t - h;
            // The whole s half: h·sⱼ from the unscaled inverse.
            self.inverse(lo, inv, simd);
            let hinv = self.inv_mont(h);
            for j in 0..h {
                let s = self.mul(lo[j], hinv);
                if j < k {
                    lo[j] = s;
                } else {
                    let xh = hi[j];
                    let x = self.sub(s, xh);
                    lo[j] = x;
                    hi[j] = self.mul(self.sub(x, xh), fw[j * stride]);
                }
            }
            self.tft_inverse(hi, k, fw, inv, simd);
            let half = self.to_mont(self.p / 2 + 1);
            for j in 0..k {
                let e = self.mul(hi[j], inv[j * stride]);
                let s = lo[j];
                lo[j] = self.mul(self.add(s, e), half);
                hi[j] = self.mul(self.sub(s, e), half);
            }
        }
    }

    /// The first `t` coefficients of the convolution of `x` and `y` (or `x` with itself) on `n ≥ t` points, as plain
    /// residues, by the truncated transform; with `simd` (SIMD build only), the full blocks, pointwise products and
    /// final scaling run four lanes at a time.
    pub(super) fn convolve_truncated(&self, x: &[u32], y: Option<&[u32]>, n: usize, t: usize, simd: bool) -> Vec<u32> {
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
        self.tft_forward(&mut fx, t, &fw, simd);
        let fy = y.map(|y| {
            let mut fy = load(y);
            self.tft_forward(&mut fy, t, &fw, simd);
            fy
        });
        // Four lanes over the first multiple of four, then the rest one by one.
        let done = self.pointwise_prefix(&mut fx, fy.as_deref(), t, simd);
        for i in done..t {
            let b = fy.as_ref().map_or(fx[i], |fy| fy[i]);
            fx[i] = self.mul(fx[i], b);
        }
        // The product's coefficients from t on are zero: the known tail of the inverse.
        fx[t..].fill(0);
        self.tft_inverse(&mut fx, t, &fw, &inv, simd);
        // Leave Montgomery form: mul(x·R, 1) = x.
        let done = self.unmont_prefix(&mut fx, t, simd);
        for v in fx[done..t].iter_mut() {
            *v = self.mul(*v, 1);
        }
        fx
    }

    /// The pointwise products of the first `t − t mod 4` entries four lanes at a time when `simd` is set (and this
    /// build has lanes); returns how many were done.
    fn pointwise_prefix(&self, x: &mut [u32], y: Option<&[u32]>, t: usize, simd: bool) -> usize {
        #[cfg(any(
            all(target_arch = "wasm32", target_feature = "simd128"),
            all(test, feature = "limb32")
        ))]
        if simd {
            let done = t - t % 4;
            self.pointwise4(&mut x[..done], y.map(|y| &y[..done]));
            return done;
        }
        let _ = (x, y, t, simd);
        0
    }

    /// Montgomery form left for the first `t − t mod 4` entries four lanes at a time, as in
    /// [`Prime::pointwise_prefix`].
    fn unmont_prefix(&self, x: &mut [u32], t: usize, simd: bool) -> usize {
        #[cfg(any(
            all(target_arch = "wasm32", target_feature = "simd128"),
            all(test, feature = "limb32")
        ))]
        if simd {
            let done = t - t % 4;
            self.scale4(&mut x[..done], 1);
            return done;
        }
        let _ = (x, t, simd);
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limb::Limb;
    use crate::nat::mul::{mul_basecase_into, square_basecase_into};
    use crate::nat::ntt::{P1, P2, P3, Variant, mul_into_as, sqr_into_as};
    use crate::nat::testing::digits;

    /// Pieces per digit: the transform works on 32-bit pieces.
    const PER: usize = (crate::limb::LIMB_BITS / 32) as usize;

    /// Operand lengths in digits whose products have every length up to 300 pieces, and lengths just below, at and
    /// above every power of two up to 2¹² pieces.
    fn shapes() -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = (1..=150 / PER).flat_map(|an| [(an, an), (an, an / 3 + 1)]).collect();
        for k in 9..=12 {
            let half = (1usize << k) / (2 * PER);
            for an in [half - 1, half, half + 1] {
                out.extend([(an, an), (an + 1, an), (an, an / 2 + 1)]);
            }
        }
        out
    }

    #[test]
    fn truncated_products_match_the_padded_transform() {
        let mut s = 91;
        for (an, bn) in shapes() {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let mut want = vec![0; an + bn];
                mul_into_as(&mut want, &a, &b, false, Variant::Padded);
                if an * bn <= 40_000 {
                    let mut basecase = vec![0; an + bn];
                    mul_basecase_into(&mut basecase, &a, &b);
                    assert_eq!(want, basecase, "padded {an}x{bn} style {style}");
                }
                for simd in [false, true] {
                    let mut got = vec![0; an + bn];
                    mul_into_as(&mut got, &a, &b, simd, Variant::Truncated);
                    let mut measured = vec![0; an + bn];
                    mul_into_as(&mut measured, &a, &b, simd, Variant::Measured);
                    assert_eq!(measured, want, "measured {an}x{bn} style {style} simd {simd}");
                    assert_eq!(got, want, "truncated {an}x{bn} style {style} simd {simd}");
                }
            }
        }
    }

    #[test]
    fn truncated_squares_match_the_padded_transform() {
        let mut s = 92;
        for (an, _) in shapes() {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let mut want = vec![0; 2 * an];
                sqr_into_as(&mut want, &a, false, Variant::Padded);
                if an <= 200 {
                    let mut basecase = vec![0; 2 * an];
                    square_basecase_into(&mut basecase, &a);
                    assert_eq!(want, basecase, "padded square {an} style {style}");
                }
                for simd in [false, true] {
                    let mut got = vec![0; 2 * an];
                    sqr_into_as(&mut got, &a, simd, Variant::Truncated);
                    assert_eq!(got, want, "truncated square {an} style {style} simd {simd}");
                }
            }
        }
        // The largest residues in every point.
        let a = vec![Limb::MAX; 1000 / PER + 3];
        let (mut want, mut got) = (vec![0; 2 * a.len()], vec![0; 2 * a.len()]);
        sqr_into_as(&mut want, &a, false, Variant::Padded);
        sqr_into_as(&mut got, &a, false, Variant::Truncated);
        assert_eq!(got, want, "all ones");
    }

    #[test]
    fn the_truncated_inverse_undoes_the_truncated_forward() {
        let mut s: u64 = 93;
        for prime in [&P1, &P2, &P3] {
            for n in [1usize, 2, 4, 8, 64, 512] {
                let (fw, inv) = (prime.twiddles(n, false), prime.twiddles(n, true));
                for t in 1..=n {
                    let mut x = vec![0u32; n];
                    for v in x[..t].iter_mut() {
                        s ^= s << 13;
                        s ^= s >> 7;
                        s ^= s << 17;
                        *v = prime.to_mont((s % u64::from(prime.p)) as u32);
                    }
                    let mut a = x.clone();
                    prime.tft_forward(&mut a, t, &fw, false);
                    a[t..].fill(0);
                    prime.tft_inverse(&mut a, t, &fw, &inv, false);
                    assert_eq!(a[..t], x[..t], "p {} n {n} t {t}", prime.p);
                }
            }
        }
    }
}
