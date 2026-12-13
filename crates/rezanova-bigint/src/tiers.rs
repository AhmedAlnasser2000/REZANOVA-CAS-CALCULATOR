// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Diagnostics and tests only (W0A-3 BIGINT2): runs a chosen multiplication, division, GCD or decimal conversion tier
//! at the top of an operation, so the tiers can be tested at every size and timed against each other by
//! `tools/bigint-tune.mjs`. No result depends on which tier runs; normal code never calls this.

use alloc::vec;

use crate::nat::mul::{self, scratch_for, valid, valid_sqr};
use crate::nat::trim;
use crate::repr::BigInt;

pub use crate::gcd::GcdTier;
pub use crate::nat::div::DivTier;
pub use crate::nat::mul::Tier;
pub use crate::radix_dc::ConvTier;

/// Every tier, in order of the sizes it serves, then the SIMD build's transform (part 2c), which other builds refuse.
pub const ALL: [Tier; 9] = [
    Tier::Basecase,
    Tier::Karatsuba,
    Tier::Toom3,
    Tier::Toom4,
    Tier::Toom32,
    Tier::Toom42,
    Tier::Block,
    Tier::Ntt,
    Tier::NttSimd,
];

/// Whether this is the SIMD WebAssembly build (part 2c).
pub const SIMD_BUILD: bool = crate::nat::mul::SIMD_BUILD;

/// Every division tier, in order of the sizes it serves.
pub const DIV_ALL: [DivTier; 3] = [DivTier::Knuth, DivTier::BurnikelZiegler, DivTier::Newton];

/// Every GCD tier: the reference first, then the basecase and the recursive tier.
pub const GCD_ALL: [GcdTier; 3] = [GcdTier::Euclid, GcdTier::Lehmer, GcdTier::HalfGcd];

/// Every decimal conversion tier.
pub const CONV_ALL: [ConvTier; 2] = [ConvTier::Chunked, ConvTier::DivideConquer];

/// This build's crossovers, by name, in digits (see `nat/thresholds.rs`).
pub const THRESHOLDS: [(&str, usize); 19] = {
    use crate::nat::thresholds as t;
    [
        ("MUL_KARATSUBA", t::MUL_KARATSUBA),
        ("SQR_KARATSUBA", t::SQR_KARATSUBA),
        ("MUL_TOOM3", t::MUL_TOOM3),
        ("SQR_TOOM3", t::SQR_TOOM3),
        ("MUL_BLOCK", t::MUL_BLOCK),
        ("MUL_TOOM32", t::MUL_TOOM32),
        ("MUL_TOOM42", t::MUL_TOOM42),
        ("MUL_NTT", t::MUL_NTT),
        ("SQR_NTT", t::SQR_NTT),
        ("DIV_BZ", t::DIV_BZ),
        ("DIV_NEWTON", t::DIV_NEWTON),
        ("GCD_HGCD", t::GCD_HGCD),
        ("GCDEXT_HGCD", t::GCDEXT_HGCD),
        ("CONV_DC_OUT", t::CONV_DC_OUT),
        ("CONV_DC_IN", t::CONV_DC_IN),
        ("MUL_TOOM4", t::MUL_TOOM4),
        ("SQR_TOOM4", t::SQR_TOOM4),
        ("TFT_FILL", t::TFT_FILL),
        ("DIGIT_BITS", crate::limb::LIMB_BITS as usize),
    ]
};

/// The crossover named `name`.
pub fn threshold(name: &str) -> usize {
    THRESHOLDS.iter().find(|(n, _)| *n == name).map_or(0, |(_, v)| *v)
}

/// The tier with wire code `code` (its index in [`ALL`]).
pub fn from_code(code: u32) -> Option<Tier> {
    ALL.get(code as usize).copied()
}

/// The number of digits of `|a|` in this build.
pub fn digits(a: &BigInt) -> usize {
    a.parts().1.slice().len()
}

/// `a · b` with `tier` at the top, or `None` when the tier cannot take this shape.
pub fn mul_with(tier: Tier, a: &BigInt, b: &BigInt) -> Option<BigInt> {
    let (an, am) = a.parts();
    let (bn, bm) = b.parts();
    let (x, y) = (am.slice(), bm.slice());
    let (long, short) = if x.len() >= y.len() { (x, y) } else { (y, x) };
    if short.is_empty() {
        return Some(BigInt::ZERO);
    }
    if !valid(tier, long.len(), short.len()) {
        return None;
    }
    let mut out = vec![0; long.len() + short.len()];
    let mut scratch = scratch_for(tier, long.len());
    mul::mul_with_into(tier, &mut out, long, short, &mut scratch);
    trim(&mut out);
    Some(BigInt::from_parts(an != bn, out))
}

/// `a²` with `tier` at the top, or `None` when the tier cannot take this length.
pub fn sqr_with(tier: Tier, a: &BigInt) -> Option<BigInt> {
    let parts = a.parts();
    let x = parts.1.slice();
    if x.is_empty() {
        return Some(BigInt::ZERO);
    }
    if !valid_sqr(tier, x.len()) {
        return None;
    }
    let mut out = vec![0; 2 * x.len()];
    let mut scratch = scratch_for(tier, x.len());
    mul::sqr_with_into(tier, &mut out, x, &mut scratch);
    trim(&mut out);
    Some(BigInt::from_parts(false, out))
}

/// The transform's variants (W0A-7 BIGINT3), as `(four lanes, truncated)`: 0 padded, 1 truncated, and the
/// four-lane 2 padded, 3 truncated, which only the SIMD build runs.
pub const TRANSFORM_ALL: [(bool, bool); 4] = [(false, false), (false, true), (true, false), (true, true)];

fn variant(truncated: bool) -> crate::nat::ntt::Variant {
    if truncated {
        crate::nat::ntt::Variant::Truncated
    } else {
        crate::nat::ntt::Variant::Padded
    }
}

/// `|a| · |b|` (or `|a|²` without `b`) by the transform variant `code` of [`TRANSFORM_ALL`] at the top, or `None` for
/// an unknown code or a four-lane variant outside the SIMD build.
pub fn transform_with(code: usize, a: &BigInt, b: Option<&BigInt>) -> Option<BigInt> {
    let &(simd, truncated) = TRANSFORM_ALL.get(code)?;
    if simd && !SIMD_BUILD {
        return None;
    }
    let pa = a.parts();
    let x = pa.1.slice();
    let mut out = match b {
        Some(b) => {
            let pb = b.parts();
            let y = pb.1.slice();
            if x.is_empty() || y.is_empty() {
                return Some(BigInt::ZERO);
            }
            let mut out = vec![0; x.len() + y.len()];
            crate::nat::ntt::mul_into_as(&mut out, x, y, simd, variant(truncated));
            out
        }
        None => {
            if x.is_empty() {
                return Some(BigInt::ZERO);
            }
            let mut out = vec![0; 2 * x.len()];
            crate::nat::ntt::sqr_into_as(&mut out, x, simd, variant(truncated));
            out
        }
    };
    trim(&mut out);
    Some(BigInt::from_parts(false, out))
}

/// `(⌊|a|/|b|⌋, |a| mod |b|)` with `tier` at the top (Burnikel–Ziegler splits there even below its crossover), or
/// `None` when `b = 0`.
pub fn div_with(tier: DivTier, a: &BigInt, b: &BigInt) -> Option<(BigInt, BigInt)> {
    let (pa, pb) = (a.parts(), b.parts());
    let (x, y) = (pa.1.slice(), pb.1.slice());
    if y.is_empty() {
        return None;
    }
    let (q, r) = crate::nat::div::div_with(tier, x, y, true);
    Some((BigInt::from_parts(false, q), BigInt::from_parts(false, r)))
}

/// `gcd(a, b)` by `tier`; the half-GCD tier splits at the top even below its crossover.
pub fn gcd_with(tier: GcdTier, a: &BigInt, b: &BigInt) -> BigInt {
    a.gcd_with(tier, b)
}

/// The extended GCD by `tier` (forced at the top as in [`gcd_with`]); every tier returns the same triple as
/// [`BigInt::ext_gcd`].
pub fn ext_gcd_with(tier: GcdTier, a: &BigInt, b: &BigInt) -> (BigInt, BigInt, BigInt) {
    a.ext_gcd_with(tier, b)
}

/// `a.ext_gcd_until(b, bound)` by `tier`; every tier returns the same result (W0A-9 BIGINT4).
pub fn ext_gcd_until_with(tier: GcdTier, a: &BigInt, b: &BigInt, bound: &BigInt) -> Option<crate::EuclidStop> {
    a.ext_gcd_until_with(tier, b, bound)
}

/// The decimal digits of `|a|` by `tier` (`"0"` for zero).
pub fn to_decimal_with(tier: ConvTier, a: &BigInt) -> alloc::string::String {
    crate::radix::decimal_with(tier, a.parts().1.slice())
}

/// The value of unsigned decimal digits by `tier`.
pub fn from_decimal_with(tier: ConvTier, digits: &str) -> Result<BigInt, crate::ParseBigIntError> {
    crate::radix::parse_with(tier, digits)
}
