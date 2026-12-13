// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Addition, subtraction, multiplication, division and square root with both
//! bounds exact.
//!
//! Each operation takes the platform's result, rounded to nearest, and then
//! learns on which side of it the exact result lies ([`around`] turns that
//! into the two bounds). For a sum the side is the sign of the error that
//! Fast2Sum returns. For a product, a quotient and a root it is an exact
//! comparison of whole numbers, valid for every input.

use core::cmp::Ordering;

use super::format::{Bounds, Format, Parts, around, cmp_magnitude, negate, zero};

/// `a · b` for `a, b < 2^53`, exactly, with four 64-bit multiplications
/// (WebAssembly has no instruction for a 128-bit product).
pub(super) fn wide_mul(a: u64, b: u64) -> u128 {
    const LOW: u64 = (1 << 26) - 1;
    let (ah, al, bh, bl) = (a >> 26, a & LOW, b >> 26, b & LOW);
    (u128::from(ah * bh) << 52) + (u128::from(ah * bl + al * bh) << 26) + u128::from(al * bl)
}

/// Compares `m1 · 2^e1` with `m2 · 2^e2` for `m1 > 0`, `m2 ≥ 0`.
pub(super) fn cmp_scaled(m1: u128, e1: i32, m2: u128, e2: i32) -> Ordering {
    if m2 == 0 {
        return Ordering::Greater;
    }
    let top1 = i64::from(128 - m1.leading_zeros()) + i64::from(e1);
    let top2 = i64::from(128 - m2.leading_zeros()) + i64::from(e2);
    if top1 != top2 {
        return top1.cmp(&top2);
    }
    // Equal leading positions: the shifted number has as many bits as the other.
    if e1 >= e2 {
        (m1 << (e1 - e2)).cmp(&m2)
    } else {
        m1.cmp(&(m2 << (e2 - e1)))
    }
}

fn signed(neg: bool, magnitude: Ordering) -> Ordering {
    if neg { magnitude.reverse() } else { magnitude }
}

fn finite<F: Format>(x: F) -> Parts {
    x.parts().expect("the operands of a rounded operation are finite")
}

/// Both bounds of `a + b`.
///
/// Fast2Sum (Dekker 1971): with the operands ordered by magnitude and the sum
/// `s` rounded to nearest, `t = small − (s − big)` is the error `a + b − s`
/// exactly, and no step can overflow unless the sum itself does (Boldo,
/// Graillat, Muller 2017, Theorem 5.1).
pub fn add<F: Format>(a: F, b: F) -> Bounds<F> {
    let (pa, pb) = (finite(a), finite(b));
    let s = a.add_nearest(b);
    if s.parts().is_none() {
        return around(s, if s > zero() { Ordering::Less } else { Ordering::Greater });
    }
    let (big, small) = if cmp_magnitude(pa, pb) == Ordering::Less {
        (b, a)
    } else {
        (a, b)
    };
    let t = small.sub_nearest(s.sub_nearest(big));
    around(s, t.partial_cmp(&zero()).expect("the error of a finite sum is finite"))
}

/// Both bounds of `a − b`.
pub fn sub<F: Format>(a: F, b: F) -> Bounds<F> {
    add(a, negate(b))
}

/// Both bounds of `a · b`.
pub fn mul<F: Format>(a: F, b: F) -> Bounds<F> {
    let (pa, pb) = (finite(a), finite(b));
    if pa.m == 0 || pb.m == 0 {
        return Bounds::exact(zero());
    }
    let p = a.mul_nearest(b);
    let magnitude = match p.parts() {
        None => Ordering::Less,
        Some(pp) => cmp_scaled(wide_mul(pa.m, pb.m), pa.q + pb.q, u128::from(pp.m), pp.q),
    };
    around(p, signed(pa.neg != pb.neg, magnitude))
}

/// Both bounds of `a / b`; `None` when `b` is zero.
pub fn div<F: Format>(a: F, b: F) -> Option<Bounds<F>> {
    let (pa, pb) = (finite(a), finite(b));
    if pb.m == 0 {
        return None;
    }
    if pa.m == 0 {
        return Some(Bounds::exact(zero()));
    }
    let q = a.div_nearest(b);
    // |a/b| against |q| is |a| against |q|·|b|.
    let magnitude = match q.parts() {
        None => Ordering::Less,
        Some(pq) => cmp_scaled(u128::from(pa.m), pa.q, wide_mul(pq.m, pb.m), pq.q + pb.q),
    };
    Some(around(q, signed(pa.neg != pb.neg, magnitude)))
}

/// Both bounds of `√a`; `None` when `a` is negative.
pub fn sqrt<F: Format>(a: F) -> Option<Bounds<F>> {
    let pa = finite(a);
    if pa.m == 0 {
        return Some(Bounds::exact(zero()));
    }
    if pa.neg {
        return None;
    }
    let s = a.sqrt_nearest();
    let ps = finite(s);
    // √a against s is a against s².
    Some(around(
        s,
        cmp_scaled(u128::from(pa.m), pa.q, wide_mul(ps.m, ps.m), 2 * ps.q),
    ))
}
