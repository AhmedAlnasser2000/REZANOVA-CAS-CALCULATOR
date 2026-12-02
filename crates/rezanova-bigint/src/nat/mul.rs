//! Multiplication and squaring: the schoolbook basecase (step 1) and the dispatcher over the fast tiers (W0A-3
//! BIGINT2 part 2a): Karatsuba, Toom-3, the unbalanced Toom-32 and Toom-42, block splitting for long-by-short
//! products, and the three-prime number-theoretic transform. Every tier computes the exact product, so which one
//! runs changes only speed; the crossovers are in [`super::thresholds`].
//!
//! The `*_into` kernels write a product into a caller's slice of exactly `a.len() + b.len()` digits and accept
//! unnormalized inputs (zero digits on top), as the pieces of a split operand are.

use alloc::vec;
use alloc::vec::Vec;

use super::thresholds::{
    MUL_BLOCK, MUL_KARATSUBA, MUL_NTT, MUL_SIMD, MUL_TOOM3, MUL_TOOM32, MUL_TOOM42, NTT_SIMD, SQR_KARATSUBA, SQR_NTT,
    SQR_SIMD, SQR_TOOM3,
};
use super::{add, karatsuba, ntt, toom, trim};
use crate::limb::{Limb, mul_add2};

/// `acc[0..] += a · m`, returning the carry digit out of `acc[a.len()]`'s position. `acc.len() ≥ a.len()`.
#[inline]
pub fn mul_limb_add_in_place(acc: &mut [Limb], a: &[Limb], m: Limb) -> Limb {
    let mut carry = 0;
    for i in 0..a.len() {
        let (lo, hi) = mul_add2(a[i], m, acc[i], carry);
        acc[i] = lo;
        carry = hi;
    }
    carry
}

/// `a · m` for a single digit.
pub fn mul_limb(a: &[Limb], m: Limb) -> Vec<Limb> {
    if m == 0 || a.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; a.len() + 1];
    let carry = mul_limb_add_in_place(&mut out[..a.len()], a, m);
    out[a.len()] = carry;
    trim(&mut out);
    out
}

/// `out = a · b` by the schoolbook method; `out.len() == a.len() + b.len()`.
pub fn mul_basecase_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    debug_assert_eq!(out.len(), a.len() + b.len());
    out.fill(0);
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    for (j, &m) in short.iter().enumerate() {
        if m == 0 {
            continue;
        }
        let carry = mul_limb_add_in_place(&mut out[j..j + long.len()], long, m);
        out[j + long.len()] = carry;
    }
}

/// `out = a²` by the schoolbook method (each cross product once, doubled, plus the diagonal squares);
/// `out.len() == 2·a.len()`.
pub fn square_basecase_into(out: &mut [Limb], a: &[Limb]) {
    let n = a.len();
    debug_assert_eq!(out.len(), 2 * n);
    out.fill(0);
    for i in 0..n {
        if a[i] == 0 {
            continue;
        }
        let rest = &a[i + 1..];
        if rest.is_empty() {
            continue;
        }
        let carry = mul_limb_add_in_place(&mut out[2 * i + 1..2 * i + 1 + rest.len()], rest, a[i]);
        out[i + n] = carry;
    }
    let mut top = 0;
    for d in out.iter_mut() {
        let next = *d >> (crate::limb::LIMB_BITS - 1);
        *d = (*d << 1) | top;
        top = next;
    }
    debug_assert_eq!(top, 0);
    let mut carry = 0;
    for i in 0..n {
        let (lo, hi) = mul_add2(a[i], a[i], out[2 * i], carry);
        out[2 * i] = lo;
        let (s, c) = out[2 * i + 1].overflowing_add(hi);
        out[2 * i + 1] = s;
        carry = Limb::from(c);
    }
    debug_assert_eq!(carry, 0);
}

/// Scratch digits any product whose longer operand has `n` digits may use, whichever tiers run below it. Each
/// Karatsuba or Toom level on `m` digits takes at most `12·⌈m/2⌉ + 12` digits for itself and passes operands of at
/// most `⌈m/2⌉ + 1` digits down; block splitting and the transform keep their own buffers.
pub fn scratch_len(n: usize) -> usize {
    let mut total = 0;
    let mut m = n;
    while m > 3 {
        let h = m.div_ceil(2);
        total += 12 * h + 12;
        m = h + 1;
    }
    total + 64
}

/// The multiplication tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Schoolbook.
    Basecase,
    /// Karatsuba (balanced).
    Karatsuba,
    /// Toom-3 (balanced).
    Toom3,
    /// Toom-32 (shapes up to 7:4).
    Toom32,
    /// Toom-42 (shapes up to 5:2).
    Toom42,
    /// Long-by-short block splitting.
    Block,
    /// The three-prime number-theoretic transform.
    Ntt,
    /// The SIMD schoolbook basecase (W0A-3 BIGINT2 part 2c; the SIMD WebAssembly build only).
    Simd,
    /// The transform with four-lane butterflies (part 2c; the SIMD WebAssembly build only).
    NttSimd,
}

/// Whether this is the SIMD WebAssembly build, the only one with the [`Tier::Simd`] and [`Tier::NttSimd`] kernels.
pub const SIMD_BUILD: bool = cfg!(all(target_arch = "wasm32", target_feature = "simd128"));

/// The basecase for a product whose shorter operand has `bn` digits: the SIMD kernel from `MUL_SIMD`.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
fn basecase(bn: usize) -> Tier {
    if bn >= MUL_SIMD { Tier::Simd } else { Tier::Basecase }
}

/// The transform for a product whose shorter operand has `bn` digits: four-lane butterflies from `NTT_SIMD`.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
fn transform(bn: usize) -> Tier {
    if bn >= NTT_SIMD { Tier::NttSimd } else { Tier::Ntt }
}

/// The tier for an `an × bn` product (`an ≥ bn ≥ 1`). Balanced shapes (up to 4:3) and longer ones have their own
/// crossovers.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
pub fn choose(an: usize, bn: usize) -> Tier {
    if bn >= MUL_NTT {
        transform(bn)
    } else if 4 * bn >= 3 * an {
        if bn < MUL_KARATSUBA {
            basecase(bn)
        } else if bn >= MUL_TOOM3 {
            Tier::Toom3
        } else {
            Tier::Karatsuba
        }
    } else if 7 * bn >= 4 * an && bn >= MUL_TOOM32 {
        Tier::Toom32
    } else if 5 * bn >= 2 * an && bn >= MUL_TOOM42 {
        Tier::Toom42
    } else if bn >= MUL_BLOCK {
        Tier::Block
    } else {
        basecase(bn)
    }
}

/// Whether `tier` can multiply an `an × bn` product directly (`an ≥ bn ≥ 1`): the split tiers need every piece
/// nonempty.
pub fn valid(tier: Tier, an: usize, bn: usize) -> bool {
    if an < bn || bn == 0 {
        return false;
    }
    match tier {
        Tier::Basecase | Tier::Block | Tier::Ntt => true,
        Tier::Simd | Tier::NttSimd => SIMD_BUILD,
        Tier::Karatsuba => an >= 2 && bn > an.div_ceil(2),
        Tier::Toom3 => bn > 2 * an.div_ceil(3),
        Tier::Toom32 => {
            let k = an.div_ceil(3).max(bn.div_ceil(2));
            an > 2 * k && bn > k
        }
        Tier::Toom42 => {
            let k = an.div_ceil(4).max(bn.div_ceil(2));
            an > 3 * k && bn > k
        }
    }
}

/// Whether `tier` can square `n` digits directly.
pub fn valid_sqr(tier: Tier, n: usize) -> bool {
    match tier {
        Tier::Basecase | Tier::Ntt => n >= 1,
        Tier::Simd | Tier::NttSimd => SIMD_BUILD && n >= 1,
        Tier::Karatsuba => n >= 2,
        Tier::Toom3 => n > 2 * n.div_ceil(3),
        _ => false,
    }
}

/// The tier for squaring `n` digits.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
pub fn choose_sqr(n: usize) -> Tier {
    if n < SQR_KARATSUBA {
        if n >= SQR_SIMD { Tier::Simd } else { Tier::Basecase }
    } else if n >= SQR_NTT {
        transform(n)
    } else if n >= SQR_TOOM3 {
        Tier::Toom3
    } else {
        Tier::Karatsuba
    }
}

/// `out = a · b` by the given tier at the top (its sub-products choose their own), for `a.len() ≥ b.len() ≥ 1`;
/// `out.len() == a.len() + b.len()`. The Karatsuba and Toom tiers need `scratch.len() ≥ scratch_len(a.len())`.
pub fn mul_with_into(tier: Tier, out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    debug_assert!(a.len() >= b.len() && !b.is_empty() && out.len() == a.len() + b.len());
    match tier {
        Tier::Basecase => mul_basecase_into(out, a, b),
        Tier::Karatsuba => karatsuba::mul_into(out, a, b, scratch),
        Tier::Toom3 => toom::toom3_into(out, a, b, scratch),
        Tier::Toom32 => toom::toom32_into(out, a, b, scratch),
        Tier::Toom42 => toom::toom42_into(out, a, b, scratch),
        Tier::Block => block_into(out, a, b),
        Tier::Ntt => ntt::mul_into(out, a, b),
        Tier::Simd => simd_mul_into(out, a, b),
        Tier::NttSimd => ntt::mul_into_with(out, a, b, true),
    }
}

/// The SIMD basecase product (only reached in the SIMD build: `valid` refuses the tier elsewhere).
fn simd_mul_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    super::simd::mul_into(out, a, b);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    mul_basecase_into(out, a, b);
}

/// The SIMD basecase square (only reached in the SIMD build).
fn simd_sqr_into(out: &mut [Limb], a: &[Limb]) {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    super::simd::sqr_into(out, a);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    square_basecase_into(out, a);
}

/// `out = a · b`, choosing the tier.
pub fn mul_into(out: &mut [Limb], a: &[Limb], b: &[Limb], scratch: &mut [Limb]) {
    mul_with_into(choose(a.len(), b.len()), out, a, b, scratch);
}

/// `out = a²` by the given tier at the top; `out.len() == 2·a.len()`. Karatsuba and Toom-3 need
/// `scratch_len(a.len())`.
pub fn sqr_with_into(tier: Tier, out: &mut [Limb], a: &[Limb], scratch: &mut [Limb]) {
    debug_assert!(out.len() == 2 * a.len());
    match tier {
        Tier::Basecase => square_basecase_into(out, a),
        Tier::Simd => simd_sqr_into(out, a),
        Tier::Toom3 => toom::toom3_sqr_into(out, a, scratch),
        Tier::Ntt => ntt::sqr_into(out, a),
        Tier::NttSimd => ntt::sqr_into_with(out, a, true),
        _ => karatsuba::sqr_into(out, a, scratch),
    }
}

/// `out = a²`, choosing the tier.
pub fn sqr_into(out: &mut [Limb], a: &[Limb], scratch: &mut [Limb]) {
    sqr_with_into(choose_sqr(a.len()), out, a, scratch);
}

/// Scratch for a top-level product: the Karatsuba and Toom tiers use it (block splitting and the transform keep their
/// own buffers).
pub fn scratch_for(tier: Tier, n: usize) -> Vec<Limb> {
    if matches!(tier, Tier::Karatsuba | Tier::Toom3 | Tier::Toom32 | Tier::Toom42) {
        vec![0; scratch_len(n)]
    } else {
        Vec::new()
    }
}

/// Long-by-short products: `a` is cut into chunks (twice `b`'s length when Toom-42 serves that shape, otherwise
/// `b`'s length, a balanced product), each chunk is multiplied by `b`, and the partial products are added at their
/// offsets.
#[allow(
    clippy::absurd_extreme_comparisons,
    reason = "a crossover may be `NEVER` (its tier never chosen)"
)]
pub fn block_into(out: &mut [Limb], a: &[Limb], b: &[Limb]) {
    let (an, bn) = (a.len(), b.len());
    debug_assert!(an >= bn && bn >= 1 && out.len() == an + bn);
    out.fill(0);
    let chunk = if bn >= MUL_TOOM42 { 2 * bn } else { bn };
    let mut part = vec![0; chunk + bn];
    let mut scratch = scratch_for(Tier::Karatsuba, chunk.max(bn));
    let mut start = 0;
    while start < an {
        let end = (start + chunk).min(an);
        let piece = &a[start..end];
        let len = piece.len() + bn;
        if piece.len() >= bn {
            mul_into(&mut part[..len], piece, b, &mut scratch);
        } else {
            mul_into(&mut part[..len], b, piece, &mut scratch);
        }
        let carry = add::add_in_place(&mut out[start..], super::trimmed(&part[..len]));
        debug_assert_eq!(carry, 0);
        start = end;
    }
}

/// The number of zero digits at the bottom of a nonzero magnitude.
fn low_zero_digits(a: &[Limb]) -> usize {
    a.iter().take_while(|&&d| d == 0).count()
}

/// `a · b` (normalized inputs and result). Zero digits at the bottom of either operand are set aside first (a
/// factor `B^s`) and the result shifted back, so products with powers of two, frequent in dyadic arithmetic, cost only
/// their nonzero part whichever tier runs.
pub fn mul(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    if core::ptr::eq(a, b) {
        return square(a);
    }
    let (za, zb) = (low_zero_digits(a), low_zero_digits(b));
    let (a, b) = (&a[za..], &b[zb..]);
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let shift = za + zb;
    let mut out = vec![0; shift + long.len() + short.len()];
    let tier = choose(long.len(), short.len());
    let mut scratch = scratch_for(tier, long.len());
    mul_with_into(tier, &mut out[shift..], long, short, &mut scratch);
    trim(&mut out);
    out
}

/// `a²` (normalized input and result), with zero digits at the bottom set aside as in [`mul`].
pub fn square(a: &[Limb]) -> Vec<Limb> {
    if a.is_empty() {
        return Vec::new();
    }
    let z = low_zero_digits(a);
    let a = &a[z..];
    let shift = 2 * z;
    let mut out = vec![0; shift + 2 * a.len()];
    let tier = choose_sqr(a.len());
    let mut scratch = scratch_for(tier, a.len());
    sqr_with_into(tier, &mut out[shift..], a, &mut scratch);
    trim(&mut out);
    out
}
