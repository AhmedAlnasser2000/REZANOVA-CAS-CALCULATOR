//! Crossover points between the multiplication, division, GCD and conversion tiers, in digits of this build (W0A-3
//! BIGINT2 parts 2a and 2b).
//!
//! They change only speed, never a result: every tier computes the exact product. Each build's digit size has its
//! own set, measured by `tools/bigint-tune.mjs` (WebAssembly constants from Chromium, checked in Node; native
//! constants from native runs). The evidence is in `benchmarks/bigint2/` and the W0A-3 specification.

// Set from the pass-2 sweeps of 2026-12-02 (`benchmarks/bigint2/tuning-{native,node,chromium}.json`: interleaved
// paired timing, run with the pass-1 constants compiled in so sub-products already use near-tuned tiers; pass 1 is
// kept as `tuning-pass1-*.json`). A tier that never beat the one below it in range is given the transform's
// threshold, so it is not chosen.

#[cfg(any(target_arch = "wasm32", feature = "limb32"))]
mod set {
    //! WebAssembly and `limb32` (32-bit digits): Chromium 158's crossovers, checked against Node 24's. Toom-32 takes
    //! Node's 289: Chromium's sweep stays above parity from 75 except one dip to 0.90 at 361, which its rule counts.

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 95;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 194;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 304;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 39;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 185;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 881;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 7384;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 7384;
    /// Division: the shorter of divisor and quotient (digits) from which Burnikel–Ziegler replaces Knuth.
    pub const DIV_BZ: usize = 95;
    /// Division: the shorter of divisor and quotient from which the Newton reciprocal replaces Burnikel–Ziegler.
    pub const DIV_NEWTON: usize = super::NEVER;
    /// GCD: the smaller operand's length (digits) from which half-GCD steps replace Lehmer.
    pub const GCD_HGCD: usize = super::NEVER;
    /// Extended GCD: the smaller operand's length from which half-GCD steps replace Lehmer; also the length from which
    /// the half-GCD recurses rather than reducing by Lehmer with a tracked matrix.
    pub const GCDEXT_HGCD: usize = 291;
    /// Decimal output: the value's length (digits) from which it is split by powers of ten instead of chunked.
    pub const CONV_DC_OUT: usize = 25;
    /// Decimal input: the number of decimal chunks (one digit's worth each) from which the text is split in halves.
    pub const CONV_DC_IN: usize = 31;
}

#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
mod set {
    //! Native (64-bit digits).

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 49;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 155;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 155;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 31;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 30;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 118;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = super::NEVER;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = super::NEVER;
    /// Division: the shorter of divisor and quotient (digits) from which Burnikel–Ziegler replaces Knuth.
    pub const DIV_BZ: usize = 149;
    /// Division: the shorter of divisor and quotient from which the Newton reciprocal replaces Burnikel–Ziegler.
    pub const DIV_NEWTON: usize = super::NEVER;
    /// GCD: the smaller operand's length (digits) from which half-GCD steps replace Lehmer.
    pub const GCD_HGCD: usize = super::NEVER;
    /// Extended GCD: the smaller operand's length from which half-GCD steps replace Lehmer; also the length from which
    /// the half-GCD recurses rather than reducing by Lehmer with a tracked matrix.
    pub const GCDEXT_HGCD: usize = 186;
    /// Decimal output: the value's length (digits) from which it is split by powers of ten instead of chunked.
    pub const CONV_DC_OUT: usize = 25;
    /// Decimal input: the number of decimal chunks (one digit's worth each) from which the text is split in halves.
    pub const CONV_DC_IN: usize = 31;
}

/// The value of a crossover whose tier was never ahead of the tier below it in the measured range: that tier is never
/// chosen (it stays available to `tiers` and the tests).
pub const NEVER: usize = usize::MAX;

pub use set::*;
