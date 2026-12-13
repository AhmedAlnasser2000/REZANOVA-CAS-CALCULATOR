// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Magnitude addition and subtraction.

use alloc::vec::Vec;

use super::trim;
use crate::limb::{Limb, add_carry, sub_borrow};

/// `a + b`.
pub fn add(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0;
    for i in 0..long.len() {
        let (s, c) = add_carry(long[i], if i < short.len() { short[i] } else { 0 }, carry);
        out.push(s);
        carry = c;
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

/// `a − b` for `a ≥ b`.
pub fn sub(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    debug_assert!(super::cmp(a, b) != core::cmp::Ordering::Less);
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for i in 0..a.len() {
        let (d, br) = sub_borrow(a[i], if i < b.len() { b[i] } else { 0 }, borrow);
        out.push(d);
        borrow = br;
    }
    debug_assert_eq!(borrow, 0);
    trim(&mut out);
    out
}

/// `acc += b` in place; `acc` must have room (its length is at least `b.len()`). Returns the carry out of the
/// top digit. Works on unnormalized slices.
pub fn add_in_place(acc: &mut [Limb], b: &[Limb]) -> Limb {
    let mut carry = 0;
    for i in 0..acc.len() {
        if i >= b.len() && carry == 0 {
            break;
        }
        let (s, c) = add_carry(acc[i], if i < b.len() { b[i] } else { 0 }, carry);
        acc[i] = s;
        carry = c;
    }
    carry
}

/// `a + d` for a single digit.
pub fn add_limb(a: &[Limb], d: Limb) -> Vec<Limb> {
    add(a, if d == 0 { &[] } else { core::slice::from_ref(&d) })
}
