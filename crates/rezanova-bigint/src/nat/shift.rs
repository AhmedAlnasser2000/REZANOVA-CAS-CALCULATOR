// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Shifts of magnitudes by a number of bits.

use alloc::vec;
use alloc::vec::Vec;

use super::trim;
use crate::limb::{LIMB_BITS, Limb};

/// `a · 2^bits`.
///
/// # Panics
/// When the result is too long for memory to hold. Where the allocator itself refuses, the program aborts instead.
pub fn shl(a: &[Limb], bits: u64) -> Vec<Limb> {
    if a.is_empty() {
        return Vec::new();
    }
    let digits = bits / u64::from(LIMB_BITS);
    // In WebAssembly a `usize` has 32 bits, so the number of digits must be checked before it is one.
    assert!(
        digits < usize::MAX as u64 - a.len() as u64,
        "the result of a left shift does not fit in memory"
    );
    let digits = digits as usize;
    let s = (bits % u64::from(LIMB_BITS)) as u32;
    let mut out = vec![0; digits + a.len() + 1];
    if s == 0 {
        out[digits..digits + a.len()].copy_from_slice(a);
    } else {
        let mut carry = 0;
        for (i, &d) in a.iter().enumerate() {
            out[digits + i] = (d << s) | carry;
            carry = d >> (LIMB_BITS - s);
        }
        out[digits + a.len()] = carry;
    }
    trim(&mut out);
    out
}

/// `⌊a / 2^bits⌋`.
pub fn shr(a: &[Limb], bits: u64) -> Vec<Limb> {
    let digits = bits / u64::from(LIMB_BITS);
    if digits >= a.len() as u64 {
        return Vec::new();
    }
    let digits = digits as usize;
    let s = (bits % u64::from(LIMB_BITS)) as u32;
    let src = &a[digits..];
    let mut out = Vec::with_capacity(src.len());
    if s == 0 {
        out.extend_from_slice(src);
    } else {
        for i in 0..src.len() {
            let hi = if i + 1 < src.len() {
                src[i + 1] << (LIMB_BITS - s)
            } else {
                0
            };
            out.push((src[i] >> s) | hi);
        }
    }
    trim(&mut out);
    out
}

/// Whether any of the low `bits` bits of `a` is set.
pub fn low_bits_nonzero(a: &[Limb], bits: u64) -> bool {
    let digits = bits / u64::from(LIMB_BITS);
    let s = (bits % u64::from(LIMB_BITS)) as u32;
    let whole = if digits < a.len() as u64 {
        digits as usize
    } else {
        a.len()
    };
    let mut i = 0;
    while i < whole {
        if a[i] != 0 {
            return true;
        }
        i += 1;
    }
    whole < a.len() && s > 0 && a[whole] & ((1 << s) - 1) != 0
}

/// `a` shifted left by `s < LIMB_BITS` bits into a buffer one digit longer (unnormalized), for division.
pub fn shl_small_into(a: &[Limb], s: u32, extra: usize) -> Vec<Limb> {
    let mut out = vec![0; a.len() + extra];
    if s == 0 {
        out[..a.len()].copy_from_slice(a);
        return out;
    }
    let mut carry = 0;
    for (i, &d) in a.iter().enumerate() {
        out[i] = (d << s) | carry;
        carry = d >> (LIMB_BITS - s);
    }
    if extra > 0 {
        out[a.len()] = carry;
    } else {
        debug_assert_eq!(carry, 0);
    }
    out
}
