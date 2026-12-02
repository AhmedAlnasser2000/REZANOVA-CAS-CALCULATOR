//! The SIMD basecase (W0A-3 BIGINT2 part 2c): schoolbook multiplication and squaring by product scanning, four output
//! columns at a time, for 32-bit digits in the SIMD WebAssembly build.
//!
//! For a block of columns `c₀ … c₀ + 3`, every row `i` adds `aᵢ · b[c₀ − i … c₀ − i + 3]`: two 8-byte loads of
//! consecutive digits of `b`, the row digit in every lane, and two widening multiplies give the four products. Each
//! product is split into its low and high 32-bit halves; the low half belongs to its own column and the high half to
//! the next, and both are summed in 64-bit lanes held in locals. Once the block's rows are done, the lane sums become
//! column sums and one carry pass turns them into digits. No sum can overflow: each column takes at most `2·n` halves
//! below `2³²` (doubled once more for squares).
//!
//! The row digit is passed through `black_box`: a known splat lets the compiler rewrite the widening multiply as a
//! 64-bit lane multiply, which engines emulate slowly on common hardware.
//!
//! Squaring sums only the cross products `aᵢ·aⱼ` with `i < j`: whole rows while all four lanes lie above the
//! diagonal, scalar products for the at most two rows that meet it inside the block; then the sums are doubled and the
//! diagonal squares added. The results are the scalar basecase's bit for bit.

use core::hint::black_box;

use super::lanes::{U32x4, U64x2};
use crate::limb::Limb;

const _: () = assert!(Limb::BITS == 32, "the SIMD basecase works on 32-bit digits");

/// The low 32 bits of a 64-bit value.
const LOW: u64 = 0xffff_ffff;

/// Lane sums of one block: low halves of columns `c₀, c₀ + 1`, their high halves, then the same for `c₀ + 2, c₀ + 3`.
type Acc = [U64x2; 4];

/// Adds `d · m` (each of the four digits times the row digit `m`) to the lane sums. The digits go in as two
/// two-lane vectors, each multiplied by its low lanes only: that matches the 8-byte loads the compiler makes of a
/// window, so both products stay widening multiplies.
#[inline(always)]
fn step(acc: &mut Acc, d: &[Limb; 4], m: Limb) {
    let s = black_box(U32x4::splat(m));
    let (x01, x23) = (U32x4::load(&[d[0], d[1], 0, 0]), U32x4::load(&[d[2], d[3], 0, 0]));
    let (p01, p23) = (x01.mul_low(s), x23.mul_low(s));
    acc[0] = acc[0].add(p01.low_halves());
    acc[1] = acc[1].add(p01.high_halves());
    acc[2] = acc[2].add(p23.low_halves());
    acc[3] = acc[3].add(p23.high_halves());
}

/// The four digits `b[start … start + 3]`, zero outside `b`.
#[inline(always)]
fn edge_lanes(b: &[Limb], start: isize) -> [Limb; 4] {
    let mut lanes = [0; 4];
    for (k, lane) in lanes.iter_mut().enumerate() {
        let j = start + k as isize;
        if j >= 0 && (j as usize) < b.len() {
            *lane = b[j as usize];
        }
    }
    lanes
}

/// Adds `a[i] · b[c₀ − i … c₀ − i + 3]` (zero outside `b`) for every row `i` in `lo ..= hi`. Rows whose four digits
/// all lie inside `b` load them at once; the at most three rows at either end gather them.
#[inline(always)]
fn scan(acc: &mut Acc, a: &[Limb], lo: usize, hi: usize, b: &[Limb], c0: usize) {
    if lo > hi {
        return;
    }
    // Inside b: c₀ − i ≥ 0 and c₀ − i + 3 < b.len().
    let (in_lo, in_hi) = ((c0 + 4).saturating_sub(b.len()).max(lo), c0.min(hi));
    if in_lo > in_hi {
        edge_rows(acc, a, lo, hi + 1, b, c0);
        return;
    }
    edge_rows(acc, a, lo, in_lo, b, c0);
    // Rows in_lo ..= in_hi read the windows b[c₀ − in_hi …] down to b[c₀ − in_lo …], so walk the windows backwards.
    let windows = b[c0 - in_hi..c0 - in_lo + 4].windows(4).rev();
    for (&m, w) in a[in_lo..=in_hi].iter().zip(windows) {
        step(acc, w.try_into().expect("four digits"), m);
    }
    edge_rows(acc, a, in_hi + 1, hi + 1, b, c0);
}

/// Rows `from .. to` of [`scan`] whose digits are gathered one by one.
#[inline(always)]
fn edge_rows(acc: &mut Acc, a: &[Limb], from: usize, to: usize, b: &[Limb], c0: usize) {
    for (i, &m) in (from..to).zip(&a[from..to]) {
        step(acc, &edge_lanes(b, c0 as isize - i as isize), m);
    }
}

/// The block's column sums `c₀ … c₀ + 3`, and the high half spilling into `c₀ + 4`.
#[inline(always)]
fn column_sums(acc: &Acc) -> [u64; 5] {
    let [l01, h01, l23, h23] = *acc;
    [
        l01.lane0(),
        l01.lane1() + h01.lane0(),
        l23.lane0() + h01.lane1(),
        l23.lane1() + h23.lane0(),
        h23.lane1(),
    ]
}

/// Writes columns `c₀ … c₀ + 3` (those inside `out`) from their sums, carrying.
#[inline(always)]
fn emit(out: &mut [Limb], c0: usize, sums: &[u64; 4], carry: &mut u64) {
    for (k, &s) in sums.iter().enumerate() {
        let v = s + *carry;
        match out.get_mut(c0 + k) {
            Some(d) => {
                *d = v as Limb;
                *carry = v >> 32;
            }
            None => debug_assert_eq!(v, 0, "a product outgrew its digits"),
        }
    }
}

/// `out = a · b`; `out.len() == a.len() + b.len()`, both nonempty.
pub fn mul_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let (an, bn) = (long.len(), short.len());
    debug_assert!(bn >= 1 && out.len() == an + bn);
    let (mut carry, mut spill) = (0u64, 0u64);
    for c0 in (0..an + bn).step_by(4) {
        let mut acc = [U64x2::zero(); 4];
        // Rows reaching the block: c₀ − bn < i ≤ c₀ + 3.
        scan(
            &mut acc,
            long,
            (c0 + 1).saturating_sub(bn),
            (c0 + 3).min(an - 1),
            short,
            c0,
        );
        let o = column_sums(&acc);
        emit(out, c0, &[o[0] + spill, o[1], o[2], o[3]], &mut carry);
        spill = o[4];
    }
    debug_assert!(carry == 0 && spill == 0);
}

/// `out = a²`; `out.len() == 2·a.len()`, `a` nonempty.
pub fn sqr_into(out: &mut [Limb], a: &[Limb]) {
    let n = a.len();
    debug_assert!(n >= 1 && out.len() == 2 * n);
    // The cross products' high half spilling into the next block (doubled there). Blocks start at multiples of 4, so
    // the diagonal squares (even columns) never spill.
    let (mut carry, mut cross_spill) = (0u64, 0u64);
    for c0 in (0..2 * n).step_by(4) {
        let mut acc = [U64x2::zero(); 4];
        let lo = (c0 + 1).saturating_sub(n);
        // Rows with all four lanes above the diagonal: 2i < c₀.
        if c0 >= 1 {
            scan(&mut acc, a, lo, ((c0 - 1) / 2).min(n - 1), a, c0);
        }
        let mut o = column_sums(&acc);
        // Rows meeting the diagonal inside the block: c₀ ≤ 2i ≤ c₀ + 2; only lanes with i < j < n count.
        for i in lo.max(c0.div_ceil(2))..=((c0 + 2) / 2).min(n - 1) {
            for k in 0..4 {
                if let Some(j) = (c0 + k).checked_sub(i)
                    && j > i
                    && j < n
                {
                    let p = u64::from(a[i]) * u64::from(a[j]);
                    o[k] += p & LOW;
                    o[k + 1] += p >> 32;
                }
            }
        }
        o[0] += cross_spill;
        cross_spill = o[4];
        let mut sums = [2 * o[0], 2 * o[1], 2 * o[2], 2 * o[3]];
        for k in [0, 2] {
            let half = (c0 + k) / 2;
            if half < n {
                let d = u64::from(a[half]).pow(2);
                sums[k] += d & LOW;
                sums[k + 1] += d >> 32;
            }
        }
        emit(out, c0, &sums, &mut carry);
    }
    debug_assert!(carry == 0 && cross_spill == 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::mul::{mul_basecase_into, square_basecase_into};
    use crate::nat::testing::digits;
    use alloc::vec;

    #[test]
    fn products_match_the_scalar_basecase() {
        let mut s = 71;
        let mut shapes: alloc::vec::Vec<(usize, usize)> = (1..=40).flat_map(|a| (1..=a).map(move |b| (a, b))).collect();
        shapes.extend([(64, 64), (100, 37), (257, 3), (300, 299), (513, 64)]);
        for (an, bn) in shapes {
            for style in 0..5 {
                let a = digits(&mut s, an, style);
                let b = digits(&mut s, bn, style + 1);
                let mut want = vec![0; an + bn];
                mul_basecase_into(&mut want, &a, &b);
                let mut got = vec![0; an + bn];
                mul_into(&mut got, &a, &b);
                assert_eq!(got, want, "{an}x{bn} style {style}");
                mul_into(&mut got, &b, &a);
                assert_eq!(got, want, "{bn}x{an} style {style}");
            }
        }
    }

    #[test]
    fn squares_match_the_scalar_basecase() {
        let mut s = 72;
        for n in (1..=80).chain([127, 128, 129, 300, 511]) {
            for style in 0..5 {
                let a = digits(&mut s, n, style);
                let mut want = vec![0; 2 * n];
                square_basecase_into(&mut want, &a);
                let mut got = vec![0; 2 * n];
                sqr_into(&mut got, &a);
                assert_eq!(got, want, "{n} style {style}");
            }
        }
    }

    #[test]
    fn all_ones_give_the_largest_column_sums() {
        for n in [1usize, 2, 3, 4, 5, 31, 32, 33, 200] {
            let a = vec![Limb::MAX; n];
            let mut want = vec![0; 2 * n];
            mul_basecase_into(&mut want, &a, &a);
            let mut got = vec![0; 2 * n];
            mul_into(&mut got, &a, &a);
            assert_eq!(got, want, "product {n}");
            sqr_into(&mut got, &a);
            assert_eq!(got, want, "square {n}");
        }
    }
}
