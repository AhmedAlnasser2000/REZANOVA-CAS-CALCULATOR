//! Toom–Cook multiplication: Toom-3 for balanced operands (evaluation at 0, 1, −1, −2, ∞ with Bodrato's
//! interpolation sequence, "Towards Optimal Toom-Cook Multiplication for Univariate and Multivariate Polynomials in
//! Characteristic 2 and 0", WAIFI 2007), its squaring, and the unbalanced Toom-32 (3 × 2 pieces; points 0, 1, −1, ∞)
//! and Toom-42 (4 × 2 pieces; points 0, 1, −1, 2, ∞). Values at the points are signed; the product's coefficients
//! are not, so the recomposition only adds. Every division in the interpolation is exact: by 2 a shift, by 3 a
//! multiplication by 3⁻¹ modulo `B` ([`divexact_by3`]).

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::add::{add, add_in_place, sub};
use super::mul::{mul, mul_basecase_into, square};
use super::shift::{shl, shr};
use super::{cmp, trim, trimmed};
use crate::limb::{Limb, mul_wide};

/// A signed value: sign and normalized magnitude (zero is never negative).
#[derive(Clone, Debug, PartialEq, Eq)]
struct S {
    neg: bool,
    mag: Vec<Limb>,
}

impl S {
    fn of(m: &[Limb]) -> S {
        S {
            neg: false,
            mag: trimmed(m).to_vec(),
        }
    }
    fn new(neg: bool, mag: Vec<Limb>) -> S {
        let neg = neg && !mag.is_empty();
        S { neg, mag }
    }
    fn plus(&self, o: &S) -> S {
        if self.neg == o.neg {
            return S::new(self.neg, add(&self.mag, &o.mag));
        }
        match cmp(&self.mag, &o.mag) {
            Ordering::Less => S::new(o.neg, sub(&o.mag, &self.mag)),
            _ => S::new(self.neg, sub(&self.mag, &o.mag)),
        }
    }
    fn minus(&self, o: &S) -> S {
        if self.neg != o.neg {
            return S::new(self.neg, add(&self.mag, &o.mag));
        }
        match cmp(&self.mag, &o.mag) {
            Ordering::Less => S::new(!self.neg, sub(&o.mag, &self.mag)),
            _ => S::new(self.neg, sub(&self.mag, &o.mag)),
        }
    }
    fn times(&self, o: &S) -> S {
        S::new(self.neg != o.neg, mul(&self.mag, &o.mag))
    }
    fn squared(&self) -> S {
        S::new(false, square(&self.mag))
    }
    fn shl(&self, bits: u64) -> S {
        S::new(self.neg, shl(&self.mag, bits))
    }
    /// Exact halving.
    fn half(&self) -> S {
        debug_assert!(self.mag.first().is_none_or(|d| d & 1 == 0));
        S::new(self.neg, shr(&self.mag, 1))
    }
    /// Exact division by 3.
    fn third(&self) -> S {
        S::new(self.neg, divexact_by3(&self.mag))
    }
    /// The magnitude of a value that must be non-negative (a product coefficient).
    fn coefficient(self) -> Vec<Limb> {
        debug_assert!(!self.neg, "a product coefficient came out negative");
        self.mag
    }
}

/// `3⁻¹ mod B`: `0xAAAA…AAAB`.
const INV3: Limb = Limb::MAX / 3 * 2 + 1;

/// `a / 3` for a multiple of 3 (Hensel division from the low digit up, as in GMP's `mpn_divexact_by3c`).
pub fn divexact_by3(a: &[Limb]) -> Vec<Limb> {
    let mut out = Vec::with_capacity(a.len());
    let mut c: Limb = 0;
    for &d in a {
        let (l, borrow) = d.overflowing_sub(c);
        let q = l.wrapping_mul(INV3);
        out.push(q);
        c = mul_wide(q, 3).1 + Limb::from(borrow);
    }
    debug_assert_eq!(c, 0, "divexact_by3 of a non-multiple of 3");
    trim(&mut out);
    out
}

/// Piece `i` of length `k` (the last may be shorter), normalized.
fn piece(a: &[Limb], i: usize, k: usize) -> S {
    let start = (i * k).min(a.len());
    S::of(&a[start..((i + 1) * k).min(a.len())])
}

/// Writes `Σ cᵢ·B^(i·k)` into `out` (all `cᵢ ≥ 0`).
fn recompose(out: &mut [Limb], coefficients: &[Vec<Limb>], k: usize) {
    out.fill(0);
    for (i, c) in coefficients.iter().enumerate() {
        if !c.is_empty() {
            let carry = add_in_place(&mut out[i * k..], c);
            debug_assert_eq!(carry, 0);
        }
    }
}

/// Bodrato's interpolation for Toom-3: from `r(0), r(1), r(−1), r(−2), r(∞)` to the five coefficients.
fn interpolate3(r0: S, r1: S, rm1: S, rm2: S, rinf: S) -> [Vec<Limb>; 5] {
    let r3 = rm2.minus(&r1).third();
    let r1 = r1.minus(&rm1).half();
    let r2 = rm1.minus(&r0);
    let r3 = r2.minus(&r3).half().plus(&rinf.shl(1));
    let r2 = r2.plus(&r1).minus(&rinf);
    let r1 = r1.minus(&r3);
    [
        r0.coefficient(),
        r1.coefficient(),
        r2.coefficient(),
        r3.coefficient(),
        rinf.coefficient(),
    ]
}

/// The values of `x₀ + x₁t + x₂t²` at 1, −1 and −2.
fn evaluate3(x0: &S, x1: &S, x2: &S) -> (S, S, S) {
    let p0 = x0.plus(x2);
    let p1 = p0.plus(x1);
    let pm1 = p0.minus(x1);
    let pm2 = pm1.plus(x2).shl(1).minus(x0);
    (p1, pm1, pm2)
}

/// `out = a · b` by Toom-3, for `a.len() ≥ b.len() > 2·⌈a.len()/3⌉`; `out.len() == a.len() + b.len()`.
pub fn toom3_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(3);
    debug_assert!(an >= bn && out.len() == an + bn);
    if bn <= 2 * k || an <= 2 * k {
        debug_assert!(false, "toom3 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (a0, a1, a2) = (piece(a, 0, k), piece(a, 1, k), piece(a, 2, k));
    let (b0, b1, b2) = (piece(b, 0, k), piece(b, 1, k), piece(b, 2, k));
    let (pa1, pam1, pam2) = evaluate3(&a0, &a1, &a2);
    let (pb1, pbm1, pbm2) = evaluate3(&b0, &b1, &b2);
    let c = interpolate3(
        a0.times(&b0),
        pa1.times(&pb1),
        pam1.times(&pbm1),
        pam2.times(&pbm2),
        a2.times(&b2),
    );
    recompose(out, &c, k);
}

/// `out = a²` by Toom-3, for `a.len() ≥ 3`; `out.len() == 2·a.len()`.
pub fn toom3_sqr_into(out: &mut [Limb], a: &[Limb]) {
    let n = a.len();
    let k = n.div_ceil(3);
    debug_assert!(out.len() == 2 * n);
    if n <= 2 * k {
        debug_assert!(false, "toom3 square of {n} digits");
        return mul_basecase_into(out, a, a);
    }
    let (a0, a1, a2) = (piece(a, 0, k), piece(a, 1, k), piece(a, 2, k));
    let (p1, pm1, pm2) = evaluate3(&a0, &a1, &a2);
    let c = interpolate3(a0.squared(), p1.squared(), pm1.squared(), pm2.squared(), a2.squared());
    recompose(out, &c, k);
}

/// `out = a · b` by Toom-32: `a` in three pieces and `b` in two, of length `k = max(⌈a.len()/3⌉, ⌈b.len()/2⌉)`,
/// with `a.len() > 2k` and `b.len() > k`; `out.len() == a.len() + b.len()`.
pub fn toom32_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(3).max(bn.div_ceil(2));
    debug_assert!(out.len() == an + bn);
    if an <= 2 * k || bn <= k {
        debug_assert!(false, "toom32 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (a0, a1, a2) = (piece(a, 0, k), piece(a, 1, k), piece(a, 2, k));
    let (b0, b1) = (piece(b, 0, k), piece(b, 1, k));
    let p0 = a0.plus(&a2);
    let (pa1, pam1) = (p0.plus(&a1), p0.minus(&a1));
    let (pb1, pbm1) = (b0.plus(&b1), b0.minus(&b1));
    let r0 = a0.times(&b0);
    let (r1, rm1) = (pa1.times(&pb1), pam1.times(&pbm1));
    let rinf = a2.times(&b1);
    // (r(1) + r(−1))/2 = c₀ + c₂ and (r(1) − r(−1))/2 = c₁ + c₃.
    let c2 = r1.plus(&rm1).half().minus(&r0);
    let c1 = r1.minus(&rm1).half().minus(&rinf);
    recompose(
        out,
        &[r0.coefficient(), c1.coefficient(), c2.coefficient(), rinf.coefficient()],
        k,
    );
}

/// `out = a · b` by Toom-42: `a` in four pieces and `b` in two, of length `k = max(⌈a.len()/4⌉, ⌈b.len()/2⌉)`,
/// with `a.len() > 3k` and `b.len() > k`; `out.len() == a.len() + b.len()`.
pub fn toom42_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(4).max(bn.div_ceil(2));
    debug_assert!(out.len() == an + bn);
    if an <= 3 * k || bn <= k {
        debug_assert!(false, "toom42 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (a0, a1, a2, a3) = (piece(a, 0, k), piece(a, 1, k), piece(a, 2, k), piece(a, 3, k));
    let (b0, b1) = (piece(b, 0, k), piece(b, 1, k));
    let (even, odd) = (a0.plus(&a2), a1.plus(&a3));
    let (pa1, pam1) = (even.plus(&odd), even.minus(&odd));
    // a(2) = a₀ + 2a₁ + 4a₂ + 8a₃ = ((2a₃ + a₂)·2 + a₁)·2 + a₀.
    let pa2 = a3.shl(1).plus(&a2).shl(1).plus(&a1).shl(1).plus(&a0);
    let (pb1, pbm1, pb2) = (b0.plus(&b1), b0.minus(&b1), b1.shl(1).plus(&b0));
    let r0 = a0.times(&b0);
    let (r1, rm1, r2) = (pa1.times(&pb1), pam1.times(&pbm1), pa2.times(&pb2));
    let rinf = a3.times(&b1);
    // s = c₀ + c₂ + c₄, d = c₁ + c₃, t = (r(2) − c₀ − 4c₂ − 16c₄)/2 = c₁ + 4c₃.
    let s = r1.plus(&rm1).half();
    let d = r1.minus(&rm1).half();
    let c2 = s.minus(&r0).minus(&rinf);
    let t = r2.minus(&r0).minus(&c2.shl(2)).minus(&rinf.shl(4)).half();
    let c3 = t.minus(&d).third();
    let c1 = d.minus(&c3);
    let coefficients = [
        r0.coefficient(),
        c1.coefficient(),
        c2.coefficient(),
        c3.coefficient(),
        rinf.coefficient(),
    ];
    recompose(out, &coefficients, k);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, square_basecase_into};
    use crate::nat::testing::digits;
    use alloc::vec;

    fn check(f: fn(&mut [Limb], &[Limb], &[Limb]), shapes: &[(usize, usize)], name: &str) {
        let mut s = 7;
        for &(an, bn) in shapes {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let mut want = vec![0; an + bn];
                mul_basecase_into(&mut want, &a, &b);
                let mut got = vec![0; an + bn];
                f(&mut got, &a, &b);
                assert_eq!(got, want, "{name} {an}x{bn} style {style}");
            }
        }
    }

    #[test]
    fn divexact_by3_inverts_multiplication_by_3() {
        assert_eq!(INV3.wrapping_mul(3), 1);
        let mut s = 3;
        for n in [1usize, 2, 5, 40] {
            for style in 0..5 {
                let x = digits(&mut s, n, style);
                let x3 = crate::nat::mul::mul_limb(trimmed(&x), 3);
                assert_eq!(divexact_by3(&x3), trimmed(&x).to_vec());
            }
        }
    }

    #[test]
    fn toom3_matches_the_basecase() {
        check(
            toom3_into,
            &[
                (9, 7),
                (12, 9),
                (30, 21),
                (31, 31),
                (100, 76),
                (200, 200),
                (301, 250),
                (700, 600),
            ],
            "toom3",
        );
    }

    #[test]
    fn toom3_squaring_matches_the_basecase() {
        let mut s = 11;
        for n in [3usize, 5, 10, 31, 100, 333, 700] {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                toom3_sqr_into(&mut got, &a);
                assert_eq!(got, want, "{n} style {style}");
            }
        }
    }

    #[test]
    fn toom32_matches_the_basecase() {
        check(
            toom32_into,
            &[
                (7, 4),
                (12, 8),
                (32, 24),
                (45, 30),
                (100, 60),
                (175, 100),
                (300, 200),
                (701, 401),
            ],
            "toom32",
        );
    }

    #[test]
    fn toom42_matches_the_basecase() {
        check(
            toom42_into,
            &[
                (10, 4),
                (16, 8),
                (42, 24),
                (60, 24),
                (100, 41),
                (250, 100),
                (500, 250),
                (801, 330),
            ],
            "toom42",
        );
    }
}
