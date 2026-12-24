// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Magnitude kernels on little-endian digit slices.
//!
//! Inputs are *normalized* (no zero digit at the top; zero is the empty slice) unless a function says otherwise,
//! and every returned vector is normalized.

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::limb::{LIMB_BITS, Limb};

pub mod add;
pub mod bz;
pub mod div;
pub mod hgcd;
pub mod karatsuba;
#[cfg(any(
    all(target_arch = "wasm32", target_feature = "simd128"),
    all(test, feature = "limb32")
))]
pub mod lanes;
pub mod lehmer;
pub mod mul;
pub mod newton;
pub mod ntt;
pub mod shift;
#[cfg(test)]
pub mod testing;
pub mod tft;
pub mod thresholds;
pub mod toom;
pub mod toom4;

/// Removes zero digits from the top.
#[inline]
pub fn trim(v: &mut Vec<Limb>) {
    // In words the proof tool (Lean with Aeneas) can read; it compiles to what `last` and `pop` would.
    while !v.is_empty() && v[v.len() - 1] == 0 {
        v.resize(v.len() - 1, 0);
    }
}

/// The normalized prefix of a slice.
#[inline]
pub fn trimmed(s: &[Limb]) -> &[Limb] {
    let mut n = s.len();
    while n > 0 && s[n - 1] == 0 {
        n -= 1;
    }
    &s[..n]
}

/// Compares two normalized magnitudes.
pub fn cmp(a: &[Limb], b: &[Limb]) -> Ordering {
    debug_assert!((a.is_empty() || a[a.len() - 1] != 0) && (b.is_empty() || b[b.len() - 1] != 0));
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Bit length of a normalized magnitude (0 for zero).
#[inline]
pub fn bit_len(a: &[Limb]) -> u64 {
    if a.is_empty() {
        return 0;
    }
    let top = a.len() - 1;
    top as u64 * u64::from(LIMB_BITS) + u64::from(LIMB_BITS - a[top].leading_zeros())
}

/// Number of trailing zero bits of a nonzero magnitude.
pub fn trailing_zeros(a: &[Limb]) -> u64 {
    for (i, &d) in a.iter().enumerate() {
        if d != 0 {
            // The lowest set bit alone, counted from the top.
            let zeros = LIMB_BITS - 1 - (d & Limb::MIN.wrapping_sub(d)).leading_zeros();
            return i as u64 * u64::from(LIMB_BITS) + u64::from(zeros);
        }
    }
    0
}

/// Whether bit `k` of the magnitude is set.
#[inline]
pub fn bit(a: &[Limb], k: u64) -> bool {
    let bits = u64::from(LIMB_BITS);
    // Compared in 64 bits: in WebAssembly a `usize` has 32.
    k / bits < a.len() as u64 && (a[(k / bits) as usize] >> (k % bits)) & 1 == 1
}
