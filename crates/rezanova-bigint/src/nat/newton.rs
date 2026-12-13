// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Division by a Newton reciprocal and Barrett quotients, for the largest divisors (where the transform makes
//! multiplication nearly linear). The reciprocal `μ = ⌊B^(2n)/b⌋` of a normalized `n`-digit divisor is built by
//! precision doubling: the reciprocal of `b`'s top half, scaled, refined by one Newton step
//! `x ← x + x·(B^(2n) − b·x)/B^(2n)`, then corrected exactly. Each `n`-digit block of the dividend is then divided by
//! Barrett's estimate `q̂ = ⌊⌊z/B^(n−1)⌋·μ / B^(n+1)⌋` (at most two below the true quotient), corrected exactly.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use super::add::{add, sub};
use super::mul::mul;
use super::shift::{shl, shr};
use super::{cmp, trim, trimmed};
use crate::limb::Limb;

/// Below this many digits the reciprocal is a plain division of `B^(2n)`.
const RECIPROCAL_BASE: usize = 16;

/// `B^k`.
fn power(k: usize) -> Vec<Limb> {
    let mut out = vec![0; k];
    out.push(1);
    out
}

/// `⌊x / B^k⌋`.
fn drop_digits(x: &[Limb], k: usize) -> Vec<Limb> {
    if x.len() <= k { Vec::new() } else { x[k..].to_vec() }
}

/// `x · B^k`.
fn shift_digits(x: &[Limb], k: usize) -> Vec<Limb> {
    if x.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; k];
    out.extend_from_slice(x);
    out
}

/// `μ = ⌊B^(2n)/b⌋` for a normalized `b` of `n` digits.
pub fn reciprocal(b: &[Limb]) -> Vec<Limb> {
    let n = b.len();
    let target = power(2 * n);
    if n <= RECIPROCAL_BASE {
        return super::div::knuth_or_small(&target, b).0;
    }
    // The top k digits of b are normalized too; their reciprocal, shifted, approximates μ.
    let k = n.div_ceil(2);
    let top = &b[n - k..];
    let x0 = shift_digits(&reciprocal(top), n - k);
    // One Newton step from x0, then an exact correction.
    let bx = mul(b, &x0);
    let mut x = match cmp(&bx, &target) {
        Ordering::Greater => {
            let e = sub(&bx, &target);
            let c = drop_digits(&mul(&x0, &e), 2 * n);
            if cmp(&c, &x0) == Ordering::Less {
                sub(&x0, &c)
            } else {
                Vec::new()
            }
        }
        _ => {
            let e = sub(&target, &bx);
            add(&x0, &drop_digits(&mul(&x0, &e), 2 * n))
        }
    };
    trim(&mut x);
    correct(&mut x, b, &target);
    x
}

/// Moves `x` to `⌊t/b⌋` exactly: `0 ≤ t − b·x < b`.
fn correct(x: &mut Vec<Limb>, b: &[Limb], t: &[Limb]) {
    let mut bx = mul(b, x);
    let mut steps = 0;
    while cmp(&bx, t) == Ordering::Greater {
        *x = sub(x, &[1]);
        bx = sub(&bx, b);
        steps += 1;
    }
    loop {
        let next = add(&bx, b);
        if cmp(&next, t) == Ordering::Greater {
            break;
        }
        *x = add(x, &[1]);
        bx = next;
        steps += 1;
    }
    debug_assert!(steps <= 8, "Newton reciprocal needed {steps} corrections");
    trim(x);
}

/// `(⌊z/b⌋, z mod b)` for `z < b·Bⁿ`, `b` normalized with `n` digits and `μ = ⌊B^(2n)/b⌋`.
fn barrett(z: &[Limb], b: &[Limb], mu: &[Limb], n: usize) -> (Vec<Limb>, Vec<Limb>) {
    let q1 = drop_digits(z, n - 1);
    let mut q = drop_digits(&mul(&q1, mu), n + 1);
    trim(&mut q);
    let mut r = sub(z, &mul(&q, b));
    let mut steps = 0;
    while cmp(&r, b) != Ordering::Less {
        r = sub(&r, b);
        q = add(&q, &[1]);
        steps += 1;
    }
    debug_assert!(steps <= 2, "Barrett quotient needed {steps} corrections");
    trim(&mut r);
    (q, r)
}

/// `(⌊a/b⌋, a mod b)` for normalized `a ≥ b` and `b` of at least two digits.
pub fn div_rem(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    let bits = u64::from(b[b.len() - 1].leading_zeros());
    let bb = shl(b, bits);
    let aa = shl(a, bits);
    let n = bb.len();
    let mu = reciprocal(&bb);
    let t = (aa.len() + 1).div_ceil(n).max(2);
    let block = |i: usize| trimmed(&aa[(i * n).min(aa.len())..((i + 1) * n).min(aa.len())]).to_vec();
    let mut z = add(&shift_digits(&block(t - 1), n), &block(t - 2));
    let mut q = vec![0; (t - 1) * n];
    let mut r = Vec::new();
    for i in (0..t - 1).rev() {
        let (qi, ri) = barrett(&z, &bb, &mu, n);
        q[i * n..i * n + qi.len()].copy_from_slice(&qi);
        if i > 0 {
            z = add(&shift_digits(&ri, n), &block(i - 1));
        } else {
            r = ri;
        }
    }
    trim(&mut q);
    let mut r = shr(&r, bits);
    trim(&mut r);
    (q, r)
}
