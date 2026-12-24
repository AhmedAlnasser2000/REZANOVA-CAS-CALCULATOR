// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Magnitude kernels on little-endian digit slices.
//!
//! Inputs are *normalized* (no zero digit at the top; zero is the empty slice) unless a function says otherwise,
//! and every returned vector is normalized.

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::limb::Limb;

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
    while v.last() == Some(&0) {
        v.pop();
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
    debug_assert!(a.last() != Some(&0) && b.last() != Some(&0));
    a.len().cmp(&b.len()).then_with(|| {
        for i in (0..a.len()).rev() {
            match a[i].cmp(&b[i]) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        Ordering::Equal
    })
}

/// Bit length of a normalized magnitude (0 for zero).
#[inline]
pub fn bit_len(a: &[Limb]) -> u64 {
    match a.last() {
        None => 0,
        Some(&top) => {
            (a.len() as u64 - 1) * u64::from(crate::limb::LIMB_BITS)
                + u64::from(crate::limb::LIMB_BITS - top.leading_zeros())
        }
    }
}

/// Number of trailing zero bits of a nonzero magnitude.
pub fn trailing_zeros(a: &[Limb]) -> u64 {
    for (i, &d) in a.iter().enumerate() {
        if d != 0 {
            return i as u64 * u64::from(crate::limb::LIMB_BITS) + u64::from(d.trailing_zeros());
        }
    }
    0
}

/// Whether bit `k` of the magnitude is set.
#[inline]
pub fn bit(a: &[Limb], k: u64) -> bool {
    let bits = u64::from(crate::limb::LIMB_BITS);
    // Compared in 64 bits: in WebAssembly a `usize` has 32.
    k / bits < a.len() as u64 && (a[(k / bits) as usize] >> (k % bits)) & 1 == 1
}
