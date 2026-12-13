// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Test-only operand generator shared by the multiplication tiers' tests.

use alloc::vec::Vec;

use crate::limb::Limb;

/// `n` SplitMix64 digits in one of five styles: all-ones digits (maximal carries), random digits with runs of
/// zeros, or plain random digits.
pub fn digits(state: &mut u64, n: usize, style: u64) -> Vec<Limb> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        out.push(match style % 5 {
            0 => Limb::MAX,
            1 if i % 7 < 3 => 0,
            _ => z as Limb,
        });
    }
    out
}
