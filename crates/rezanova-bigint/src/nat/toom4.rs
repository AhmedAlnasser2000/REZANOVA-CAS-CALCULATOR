// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Toom-4 multiplication and squaring (W0A-3 BIGINT3): both operands in four pieces of `k = ⌈a.len()/4⌉` digits,
//! evaluated at 0, 1, −1, 2, −2, ½ and ∞, where ½ is taken as `8·x(½) = 8x₀ + 4x₁ + 2x₂ + x₃` (the reversed
//! polynomial at 2), so its product is `64·r(½)`.
//!
//! The seven coefficients of the product `r = c₀ + c₁t + … + c₆t⁶` are recovered with only exact divisions, by 2, 4,
//! 3 and 15 (`c₀ = r(0)` and `c₆ = r(∞)` are products themselves):
//! - `E₁ = (r(1) + r(−1))/2 = c₀ + c₂ + c₄ + c₆` and `O₁ = (r(1) − r(−1))/2 = c₁ + c₃ + c₅`;
//! - `E₂ = (r(2) + r(−2))/2 = c₀ + 4c₂ + 16c₄ + 64c₆` and `O₂ = (r(2) − r(−2))/4 = c₁ + 4c₃ + 16c₅`;
//! - `c₄ = ((E₂ − c₀ − 64c₆)/4 − (E₁ − c₀ − c₆))/3` and `c₂ = E₁ − c₀ − c₆ − c₄`;
//! - `T = (64·r(½) − 64c₀ − 16c₂ − 4c₄ − c₆)/2 = 16c₁ + 4c₃ + c₅`;
//! - `D = (T − O₂)/15 = c₁ − c₅` and `U = (4O₁ − O₂)/3 = c₁ − 4c₅`;
//! - `c₅ = (D − U)/3`, `c₁ = U + 4c₅` and `c₃ = O₁ − c₁ − c₅`.
//!
//! As in Toom-3, nothing is allocated: the values at the points take `k + 1` digits, the point products `2k + 2`
//! digits with a sign flag, all in the top-level call's scratch, and the coefficients are added into `out` last.

use super::karatsuba::abs_diff_into;
use super::mul::mul_basecase_into;
use super::toom::{Signed, add_at, copy_into, inverse_mod_b, odd_even_sums, product_into, shl_in_place, square_into};
use crate::limb::Limb;

/// `15⁻¹ mod B`.
const INV15: Limb = inverse_mod_b(15);

/// The scratch digits a Toom-4 level on `m` digits takes for itself: ten values at the points and five point
/// products.
pub fn level_scratch(m: usize) -> usize {
    20 * (m.div_ceil(4) + 1)
}

/// The values of `x₀ + x₁t + x₂t² + x₃t³` at 1, −1, 2, −2 and ½ (as `8·x(½)`) into five `k + 1`-digit slices of `p`;
/// returns the signs at −1 and −2.
fn evaluate4(p: &mut [Limb], k: usize, x: [&[Limb]; 4]) -> (bool, bool) {
    let [x0, x1, x2, x3] = x;
    let (p1, p) = p.split_at_mut(k + 1);
    let (pm1, p) = p.split_at_mut(k + 1);
    let (p2, p) = p.split_at_mut(k + 1);
    let (pm2, ph) = p.split_at_mut(k + 1);
    // x(±1) = (x₀ + x₂) ± (x₁ + x₃), the odd sum in p2 for the moment.
    copy_into(p1, x0);
    add_at(p1, 0, x2);
    copy_into(p2, x1);
    add_at(p2, 0, x3);
    let neg1 = abs_diff_into(pm1, p1, p2);
    add_at(p1, 0, p2);
    // x(±2) = (x₀ + 4x₂) ± 2(x₁ + 4x₃), the even part in ph for the moment.
    copy_into(ph, x2);
    shl_in_place(ph, 2);
    add_at(ph, 0, x0);
    copy_into(p2, x3);
    shl_in_place(p2, 2);
    add_at(p2, 0, x1);
    shl_in_place(p2, 1);
    let neg2 = abs_diff_into(pm2, ph, p2);
    add_at(p2, 0, ph);
    // 8·x(½) = ((2x₀ + x₁)·2 + x₂)·2 + x₃.
    copy_into(ph, x0);
    for xi in [x1, x2, x3] {
        shl_in_place(ph, 1);
        add_at(ph, 0, xi);
    }
    (neg1, neg2)
}

/// The interpolation (module comment), in place: from the point products and `c₀ = out[..2k]`, `c₆ = out[6k..]`,
/// adds `c₁ … c₅` at their offsets. `tmp` holds `2k + 2` digits.
fn interpolate4(out: &mut [Limb], k: usize, r: [Signed<'_>; 5], tmp: &mut [Limb]) {
    let [mut r1, mut rm1, mut r2, mut rm2, mut rh] = r;
    {
        let (c0, c6) = (&out[..2 * k], &out[6 * k..]);
        // r1 = O₁, rm1 = E₁; r2 = O₂, rm2 = E₂.
        odd_even_sums(&mut r1, &mut rm1);
        odd_even_sums(&mut r2, &mut rm2);
        r2.half();
        // rm1 = E₁ − c₀ − c₆; rm2 = (E₂ − c₀ − 64c₆)/4; then c₄ in rm2 and c₂ in rm1.
        rm1.sub(false, c0);
        rm1.sub(false, c6);
        rm2.sub(false, c0);
        copy_into(tmp, c6);
        shl_in_place(tmp, 6);
        rm2.sub(false, tmp);
        rm2.half();
        rm2.half();
        rm2.minus(&rm1);
        rm2.third();
        rm1.minus(&rm2);
        // rh = T = (64·r(½) − 64c₀ − 16c₂ − 4c₄ − c₆)/2.
        copy_into(tmp, c0);
        shl_in_place(tmp, 6);
        rh.sub(false, tmp);
        copy_into(tmp, rm1.coefficient());
        shl_in_place(tmp, 4);
        rh.sub(false, tmp);
        copy_into(tmp, rm2.coefficient());
        shl_in_place(tmp, 2);
        rh.sub(false, tmp);
        rh.sub(false, c6);
        rh.half();
        // rh = D = (T − O₂)/15; r2 = U = (4O₁ − O₂)/3.
        rh.minus(&r2);
        rh.divexact(15, INV15);
        r2.negate();
        copy_into(tmp, r1.coefficient());
        shl_in_place(tmp, 2);
        r2.add(false, tmp);
        r2.third();
        // c₅ = (D − U)/3 in rh, c₁ = U + 4c₅ in r2, c₃ = O₁ − c₁ − c₅ in r1.
        rh.minus(&r2);
        rh.third();
        copy_into(tmp, rh.coefficient());
        shl_in_place(tmp, 2);
        r2.add(false, tmp);
        r1.minus(&r2);
        r1.minus(&rh);
    }
    add_at(out, k, r2.coefficient());
    add_at(out, 2 * k, rm1.coefficient());
    add_at(out, 3 * k, r1.coefficient());
    add_at(out, 4 * k, rm2.coefficient());
    add_at(out, 5 * k, rh.coefficient());
}

/// The four pieces of `x` of length `k` (the top one shorter).
fn pieces(x: &[Limb], k: usize) -> [&[Limb]; 4] {
    [&x[..k], &x[k..2 * k], &x[2 * k..3 * k], &x[3 * k..]]
}

/// Whether Toom-4 can multiply an `an × bn` product (`an ≥ bn`): both operands need a nonempty top piece.
pub fn fits(an: usize, bn: usize) -> bool {
    let k = an.div_ceil(4);
    an >= bn && bn > 3 * k
}

/// `out = a · b` by Toom-4, for `a.len() ≥ b.len() > 3·⌈a.len()/4⌉`; `out.len() == a.len() + b.len()`. Never
/// inlined: it runs only on long operands, and inlined into the dispatcher it slows the short products' path.
#[inline(never)]
pub fn toom4_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    let (an, bn) = (a.len(), b.len());
    let k = an.div_ceil(4);
    debug_assert!(out.len() == an + bn);
    if !fits(an, bn) {
        debug_assert!(false, "toom4 shape {an}x{bn}");
        return mul_basecase_into(out, a, b);
    }
    let (ev, rest) = scratch.split_at_mut(10 * (k + 1));
    let (r, rest) = rest.split_at_mut(5 * (2 * k + 2));
    let (pa, pb) = ev.split_at_mut(5 * (k + 1));
    let (sa1, sa2) = evaluate4(pa, k, pieces(a, k));
    let (sb1, sb2) = evaluate4(pb, k, pieces(b, k));
    for (ri, (x, y)) in r.chunks_mut(2 * k + 2).zip(pa.chunks(k + 1).zip(pb.chunks(k + 1))) {
        product_into(ri, x, y, rest);
    }
    product_into(&mut out[..2 * k], &a[..k], &b[..k], rest);
    out[2 * k..6 * k].fill(0);
    product_into(&mut out[6 * k..], &a[3 * k..], &b[3 * k..], rest);
    finish(out, k, r, [sa1 != sb1, sa2 != sb2], &mut ev[..2 * k + 2]);
}

/// `out = a²` by Toom-4, for `a.len() > 3·⌈a.len()/4⌉`; `out.len() == 2·a.len()`. Never inlined, as
/// [`toom4_into`].
#[inline(never)]
pub fn toom4_sqr_into(out: &mut [Limb], a: &[Limb], scratch: &mut [Limb]) {
    let n = a.len();
    let k = n.div_ceil(4);
    debug_assert!(out.len() == 2 * n);
    if !fits(n, n) {
        debug_assert!(false, "toom4 square of {n} digits");
        return mul_basecase_into(out, a, a);
    }
    let (ev, rest) = scratch.split_at_mut(5 * (k + 1));
    let (r, rest) = rest.split_at_mut(5 * (2 * k + 2));
    evaluate4(ev, k, pieces(a, k));
    for (ri, x) in r.chunks_mut(2 * k + 2).zip(ev.chunks(k + 1)) {
        square_into(ri, x, rest);
    }
    square_into(&mut out[..2 * k], &a[..k], rest);
    out[2 * k..6 * k].fill(0);
    square_into(&mut out[6 * k..], &a[3 * k..], rest);
    finish(out, k, r, [false, false], &mut ev[..2 * k + 2]);
}

/// Wraps the five point products (`r(1), r(−1), r(2), r(−2), 64·r(½)`, with the signs at −1 and −2) and interpolates.
fn finish(out: &mut [Limb], k: usize, r: &mut [Limb], neg: [bool; 2], tmp: &mut [Limb]) {
    let (r1, r) = r.split_at_mut(2 * k + 2);
    let (rm1, r) = r.split_at_mut(2 * k + 2);
    let (r2, r) = r.split_at_mut(2 * k + 2);
    let (rm2, rh) = r.split_at_mut(2 * k + 2);
    let signed = [
        Signed::new(false, r1),
        Signed::new(neg[0], rm1),
        Signed::new(false, r2),
        Signed::new(neg[1], rm2),
        Signed::new(false, rh),
    ];
    interpolate4(out, k, signed, tmp);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, scratch_len, square_basecase_into};
    use crate::nat::testing::digits;
    use alloc::vec;

    #[test]
    fn toom4_matches_the_basecase() {
        let mut s = 41;
        let mut shapes: alloc::vec::Vec<(usize, usize)> = (4..=40)
            .flat_map(|an| (1..=an).map(move |bn| (an, bn)))
            .filter(|&(an, bn)| fits(an, bn))
            .collect();
        shapes.extend([(100, 76), (101, 100), (256, 200), (333, 333), (1000, 751), (1201, 1200)]);
        for (an, bn) in shapes {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let mut want = vec![0; an + bn];
                mul_basecase_into(&mut want, &a, &b);
                let mut got = vec![0; an + bn];
                let mut scratch = vec![0; scratch_len(an)];
                toom4_into(&mut got, &a, &b, &mut scratch);
                assert_eq!(got, want, "toom4 {an}x{bn} style {style}");
            }
        }
    }

    #[test]
    fn toom4_squaring_matches_the_basecase() {
        let mut s = 43;
        for n in (4..=60).filter(|&n| fits(n, n)).chain([127, 128, 129, 400, 1001]) {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                let mut scratch = vec![0; scratch_len(n)];
                toom4_sqr_into(&mut got, &a, &mut scratch);
                assert_eq!(got, want, "toom4 square {n} style {style}");
            }
        }
    }

    #[test]
    fn all_ones_give_the_largest_values_at_the_points() {
        for n in [4usize, 7, 8, 13, 64, 257] {
            let a = vec![Limb::MAX; n];
            let mut want = vec![0; 2 * n];
            mul_basecase_into(&mut want, &a, &a);
            let mut got = vec![0; 2 * n];
            let mut scratch = vec![0; scratch_len(n)];
            toom4_into(&mut got, &a, &a, &mut scratch);
            assert_eq!(got, want, "product {n}");
            toom4_sqr_into(&mut got, &a, &mut scratch);
            assert_eq!(got, want, "square {n}");
        }
    }
}
