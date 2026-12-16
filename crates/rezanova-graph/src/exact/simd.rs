// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Four-lane kernels for [`super::field::Fp31`] in the SIMD build of WebAssembly (X1 specification, X1a). Each one
//! returns exactly the bits of its scalar twin; the replay of the WebAssembly harness checks it in both builds.
//!
//! Lanes are built from and written to slices through safe intrinsics only (the crate forbids `unsafe`): a value is
//! read with `u32x4` from four elements and written back lane by lane.

use core::arch::wasm32::*;

use super::field::{Fp31, Shoup};

/// Four elements from `s[i..i + 4]`.
#[inline(always)]
pub fn load(s: &[u32], i: usize) -> v128 {
    let c: &[u32; 4] = s[i..i + 4].try_into().expect("four lanes");
    u32x4(c[0], c[1], c[2], c[3])
}

/// Writes four lanes to `s[i..i + 4]`.
#[inline(always)]
pub fn store(s: &mut [u32], i: usize, v: v128) {
    let c: &mut [u32; 4] = (&mut s[i..i + 4]).try_into().expect("four lanes");
    c[0] = u32x4_extract_lane::<0>(v);
    c[1] = u32x4_extract_lane::<1>(v);
    c[2] = u32x4_extract_lane::<2>(v);
    c[3] = u32x4_extract_lane::<3>(v);
}

/// The splat constants of a field.
#[derive(Clone, Copy)]
pub struct Lanes {
    p: v128,
    p_neg_inv: v128,
}

impl Lanes {
    /// The constants of `f`.
    pub fn of(f: &Fp31) -> Lanes {
        Lanes {
            p: u32x4_splat(f.p),
            p_neg_inv: u32x4_splat(f.p_neg_inv),
        }
    }

    /// Montgomery's product in four lanes (twin of [`Fp31::redc`] of `a·b`).
    #[inline(always)]
    pub fn mul(&self, a: v128, b: v128) -> v128 {
        let lo = u64x2_extmul_low_u32x4(a, b);
        let hi = u64x2_extmul_high_u32x4(a, b);
        self.redc(lo, hi)
    }

    /// `a·b + c·d` with one reduction (twin of `Fp31::mul_add`).
    #[inline(always)]
    pub fn mul_add(&self, a: v128, b: v128, c: v128, d: v128) -> v128 {
        let lo = i64x2_add(u64x2_extmul_low_u32x4(a, b), u64x2_extmul_low_u32x4(c, d));
        let hi = i64x2_add(u64x2_extmul_high_u32x4(a, b), u64x2_extmul_high_u32x4(c, d));
        self.redc(lo, hi)
    }

    /// REDC of the four 64-bit values in `lo` (lanes 0, 1) and `hi` (lanes 2, 3).
    #[inline(always)]
    fn redc(&self, lo: v128, hi: v128) -> v128 {
        let t32 = i32x4_shuffle::<0, 2, 4, 6>(lo, hi);
        let m = i32x4_mul(t32, self.p_neg_inv);
        let s_lo = i64x2_add(lo, u64x2_extmul_low_u32x4(m, self.p));
        let s_hi = i64x2_add(hi, u64x2_extmul_high_u32x4(m, self.p));
        let u = i32x4_shuffle::<1, 3, 5, 7>(s_lo, s_hi);
        u32x4_min(u, i32x4_sub(u, self.p))
    }

    /// `a + b` (twin of `Fp31::add`).
    #[inline(always)]
    pub fn add(&self, a: v128, b: v128) -> v128 {
        let s = i32x4_add(a, b);
        u32x4_min(s, i32x4_sub(s, self.p))
    }

    /// `a − b` (twin of `Fp31::sub`).
    #[inline(always)]
    pub fn sub(&self, a: v128, b: v128) -> v128 {
        let d = i32x4_sub(a, b);
        u32x4_min(d, i32x4_add(d, self.p))
    }

    /// Shoup's product `w·b` in four lanes (twin of [`Fp31::shoup`]); `w`, `q` are the constants' lanes.
    #[inline(always)]
    pub fn shoup(&self, b: v128, w: v128, q: v128) -> v128 {
        let qh = i32x4_shuffle::<1, 3, 5, 7>(u64x2_extmul_low_u32x4(q, b), u64x2_extmul_high_u32x4(q, b));
        let r = i32x4_sub(i32x4_mul(w, b), i32x4_mul(qh, self.p));
        u32x4_min(r, i32x4_sub(r, self.p))
    }
}

/// The lanes of four Shoup constants `tw[j..j + 4]`.
#[inline(always)]
fn shoup_lanes(tw: &[Shoup], j: usize) -> (v128, v128) {
    let c: &[Shoup; 4] = tw[j..j + 4].try_into().expect("four lanes");
    (
        u32x4(c[0].w, c[1].w, c[2].w, c[3].w),
        u32x4(c[0].q, c[1].q, c[2].q, c[3].q),
    )
}

/// The forward transform of [`super::ntt`] (decimation in frequency, Shoup twiddles at `tw[len + j]`) in four lanes;
/// the length is a power of two, at least 8.
pub fn ntt_forward(f: &Fp31, a: &mut [u32], tw: &[Shoup]) {
    let n = a.len();
    let l = Lanes::of(f);
    let mut len = n / 2;
    while len >= 4 {
        for blk in (0..n).step_by(2 * len) {
            for j in (0..len).step_by(4) {
                let (x, y) = (load(a, blk + j), load(a, blk + j + len));
                let (w, q) = shoup_lanes(tw, len + j);
                store(a, blk + j, l.add(x, y));
                store(a, blk + j + len, l.shoup(l.sub(x, y), w, q));
            }
        }
        len /= 2;
    }
    // len = 2, then len = 1, on blocks of eight
    let (w2, q2) = (
        u32x4(tw[2].w, tw[3].w, tw[2].w, tw[3].w),
        u32x4(tw[2].q, tw[3].q, tw[2].q, tw[3].q),
    );
    let (w1, q1) = (u32x4_splat(tw[1].w), u32x4_splat(tw[1].q));
    for i in (0..n).step_by(8) {
        let (v1, v2) = (load(a, i), load(a, i + 4));
        let x = i32x4_shuffle::<0, 1, 4, 5>(v1, v2);
        let y = i32x4_shuffle::<2, 3, 6, 7>(v1, v2);
        let (u, v) = (l.add(x, y), l.shoup(l.sub(x, y), w2, q2));
        let v1 = i32x4_shuffle::<0, 1, 4, 5>(u, v);
        let v2 = i32x4_shuffle::<2, 3, 6, 7>(u, v);
        let x = i32x4_shuffle::<0, 2, 4, 6>(v1, v2);
        let y = i32x4_shuffle::<1, 3, 5, 7>(v1, v2);
        let (u, v) = (l.add(x, y), l.shoup(l.sub(x, y), w1, q1));
        store(a, i, i32x4_shuffle::<0, 4, 1, 5>(u, v));
        store(a, i + 4, i32x4_shuffle::<2, 6, 3, 7>(u, v));
    }
}

/// The generic-pattern tile of [`super::tile::principal_tile`] (`deg B = deg A − 1`, every remainder one degree
/// lower) in four lanes; `t` is a multiple of four. When it returns `true`, `out` holds the portable tile's values;
/// `false` as soon as a point leaves the generic pattern, and the portable tile then takes the whole tile.
pub fn principal_tile_generic(f: &Fp31, t: usize, m: usize, a: &[u32], b: &[u32], out: &mut [u32]) -> bool {
    use super::field::{PrimeField, batch_inverse};
    use alloc::vec;
    let l = Lanes::of(f);
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    let mut lc = vec![0u32; t];
    let mut inv = vec![0u32; t];
    let mut prefix = vec![f.one(); t];
    let zero = u32x4_splat(0);
    let mut dy = m - 1;
    for v in out.iter_mut() {
        *v = 0;
    }
    loop {
        lc.copy_from_slice(&y[dy * t..dy * t + t]);
        if lc.contains(&0) {
            return false;
        }
        // s_{dy} = prefix·lc, then prefix ← prefix·lc²
        for w in (0..t).step_by(4) {
            let (pv, cv) = (load(&prefix, w), load(&lc, w));
            store(out, dy * t + w, l.mul(pv, cv));
            store(&mut prefix, w, l.mul(pv, l.mul(cv, cv)));
        }
        if dy == 0 {
            return true;
        }
        batch_inverse(f, &lc, &mut inv).expect("every leading coefficient of the step is nonzero");
        let dx = dy + 1;
        for w in (0..t).step_by(4) {
            let iv = load(&inv, w);
            let q1 = l.mul(load(&x, dx * t + w), iv);
            let q0 = l.mul(
                l.sub(load(&x, (dx - 1) * t + w), l.mul(q1, load(&y, (dy - 1) * t + w))),
                iv,
            );
            let mut prev = zero;
            for c in 0..dy {
                let yc = load(&y, c * t + w);
                let at = c * t + w;
                let r = l.sub(load(&x, at), l.mul_add(q1, prev, q0, yc));
                store(&mut x, at, r);
                prev = yc;
            }
        }
        x.truncate(dy * t);
        core::mem::swap(&mut x, &mut y);
        dy -= 1;
    }
}

/// The truncated transform's crossing row in four lanes (twin of the portable loop in [`super::tft`]).
pub fn tft_cross(f: &Fp31, x: &mut [u32], u: usize, v: usize, m: usize, w: Shoup, both: bool) {
    let l = Lanes::of(f);
    let (wv, qv) = (u32x4_splat(w.w), u32x4_splat(w.q));
    for j in (0..m).step_by(4) {
        let (a, c) = (load(x, u + j), load(x, v + j));
        let t = l.shoup(c, wv, qv);
        store(x, u + j, l.add(a, t));
        if both {
            store(x, v + j, l.sub(a, t));
        }
    }
}

/// The inverse row in four lanes: `((a + c)·h, (a − c)·h·wi)`.
pub fn tft_uncross(f: &Fp31, x: &mut [u32], u: usize, v: usize, m: usize, h: Shoup, wi: Shoup) {
    let l = Lanes::of(f);
    let (hw, hq) = (u32x4_splat(h.w), u32x4_splat(h.q));
    let (iw, iq) = (u32x4_splat(wi.w), u32x4_splat(wi.q));
    for j in (0..m).step_by(4) {
        let (a, c) = (load(x, u + j), load(x, v + j));
        store(x, u + j, l.shoup(l.add(a, c), hw, hq));
        store(x, v + j, l.shoup(l.shoup(l.sub(a, c), hw, hq), iw, iq));
    }
}
