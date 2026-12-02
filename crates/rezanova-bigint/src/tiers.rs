//! Diagnostics and tests only (W0A-3 BIGINT2): runs a chosen multiplication tier at the top of a product, so the
//! tiers can be tested at every size and timed against each other by `tools/bigint-tune.mjs`. No result depends on
//! which tier runs; normal code never calls this.

use alloc::vec;

use crate::nat::mul::{self, scratch_for, valid, valid_sqr};
use crate::nat::trim;
use crate::repr::BigInt;

pub use crate::nat::mul::Tier;

/// Every tier, in order of the sizes it serves.
pub const ALL: [Tier; 7] = [
    Tier::Basecase,
    Tier::Karatsuba,
    Tier::Toom3,
    Tier::Toom32,
    Tier::Toom42,
    Tier::Block,
    Tier::Ntt,
];

/// This build's crossovers, by name, in digits (see `nat/thresholds.rs`).
pub const THRESHOLDS: [(&str, usize); 10] = {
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
