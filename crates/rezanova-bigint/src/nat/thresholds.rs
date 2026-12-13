// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Crossover points between the multiplication, division, GCD and conversion tiers, in digits of this build (W0A-3
//! BIGINT2 parts 2a, 2b and 2c; W0A-7 BIGINT3). There are three sets: the SIMD WebAssembly build, the plain WebAssembly build (and
//! native `limb32`), and native 64-bit digits.
//!
//! They change only speed, never a result: every tier computes the exact product. Each build's digit size has its
//! own set, measured by `tools/bigint-tune.mjs` (WebAssembly constants from Chromium, checked in Node; native
//! constants from native runs). The evidence is in `benchmarks/bigint2/`, `benchmarks/bigint3/` and the W0A-3 and
//! W0A-7 specifications.

// Set from pass-2 sweeps of 2026-12-02: interleaved paired timing, run with the pass-1 constants compiled in so
// sub-products already use near-tuned tiers. Karatsuba and block splitting come from part 2a
// (`benchmarks/bigint2/tuning-{native,node,chromium}.json`, pass 1 in `tuning-pass1-*.json`); every other crossover
// from part 2b (`tuning-2b-*.json`, pass 1 in `tuning-2b-pass1-*.json`). A tier that never beat the one below it in
// the measured range is `NEVER`: not chosen. The two GCD crossovers were re-measured (both passes) after the Lehmer
// cosequence was sped up; the files record it under `remeasured`. The SIMD build's set comes from part 2c's sweeps in
// that build (`tuning-2c-*.json`, pass 1 in `tuning-2c-pass1-*.json`). BIGINT3 sets Toom-4's crossovers, the
// transform's again (against Toom-4) and `TFT_FILL` from its own two passes (`benchmarks/bigint3/tuning-*.json`, pass 1
// in `tuning-pass1-*.json`), with the confirmation-window rule.

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod set {
    //! The SIMD WebAssembly build (32-bit digits, `simd128`; W0A-3 BIGINT2 part 2c). Its transform runs four lanes
    //! at a time and pays from 1,922 digits (7,384 in the plain build): `MUL_NTT` and `SQR_NTT` are Chromium 158's
    //! crossovers in this build, checked against Node 24's. Every other tier runs the same scalar code as the plain
    //! build and keeps the plain build's constants (user decision 2026-12-02): this build's own sweeps of those tiers
    //! sit within a few percent of parity, their crossovers moved with the noise, and with them the SPIKE1 CAD
    //! exact-zero cases took 8–14% longer; with the plain constants every SPIKE1 case is at parity. BIGINT3: Toom-4's
    //! crossovers are the plain build's (the same scalar code); the transform's (against Toom-4) and `TFT_FILL` (its
    //! four-lane truncated transform against the padded one) are this build's own.

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 95;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 380;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 304;
    /// Balanced products: length from which Toom-4 replaces Toom-3 (W0A-7 BIGINT3).
    pub const MUL_TOOM4: usize = 625;
    /// Length from which Toom-4 squaring replaces Toom-3 squaring.
    pub const SQR_TOOM4: usize = 1220;
    /// The truncated transform runs while a product fills at most this many thousandths of its power of two
    /// (W0A-7 BIGINT3).
    pub const TFT_FILL: usize = 880;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 39;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 30;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 94;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 1922;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 2691;
    /// Division: the shorter of divisor and quotient (digits) from which Burnikel–Ziegler replaces Knuth.
    pub const DIV_BZ: usize = 95;
    /// Division: the shorter of divisor and quotient from which the Newton reciprocal replaces Burnikel–Ziegler.
    pub const DIV_NEWTON: usize = super::NEVER;
    /// GCD: the smaller operand's length (digits) from which half-GCD steps replace Lehmer.
    pub const GCD_HGCD: usize = super::NEVER;
    /// Extended GCD: the smaller operand's length from which half-GCD steps replace Lehmer; also the length from which
    /// the half-GCD recurses rather than reducing by Lehmer with a tracked matrix.
    pub const GCDEXT_HGCD: usize = 364;
    /// Decimal output: the value's length (digits) from which it is split by powers of ten instead of chunked.
    pub const CONV_DC_OUT: usize = 25;
    /// Decimal input: the number of decimal chunks (one digit's worth each) from which the text is split in halves.
    pub const CONV_DC_IN: usize = 31;
}

#[cfg(all(any(target_arch = "wasm32", feature = "limb32"), not(target_feature = "simd128")))]
mod set {
    //! WebAssembly and `limb32` (32-bit digits): Chromium 158's crossovers, checked against Node 24's. Karatsuba and
    //! block splitting are part 2a's; the rest are part 2b's (the Toom tiers re-measured after their allocation-free
    //! rewrite). Newton division and the half-GCD for plain `gcd` were never ahead of the tier below them in the
    //! measured range (to 28,367 and 3,391 digits). BIGINT3: Toom-4 pays from 625 digits (squares 1,220); the
    //! transform still takes over at 7,384, now against Toom-4; the truncated transform runs up to 940 thousandths of
    //! a power of two.

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 95;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 380;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 304;
    /// Balanced products: length from which Toom-4 replaces Toom-3 (W0A-7 BIGINT3).
    pub const MUL_TOOM4: usize = 625;
    /// Length from which Toom-4 squaring replaces Toom-3 squaring.
    pub const SQR_TOOM4: usize = 1220;
    /// The truncated transform runs while a product fills at most this many thousandths of its power of two
    /// (W0A-7 BIGINT3).
    pub const TFT_FILL: usize = 940;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 39;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 30;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 94;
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
    pub const GCDEXT_HGCD: usize = 364;
    /// Decimal output: the value's length (digits) from which it is split by powers of ten instead of chunked.
    pub const CONV_DC_OUT: usize = 25;
    /// Decimal input: the number of decimal chunks (one digit's worth each) from which the text is split in halves.
    pub const CONV_DC_IN: usize = 31;
}

#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
mod set {
    //! Native (64-bit digits). The transform, Toom-42 and Newton division were never ahead of the tier below them in
    //! the measured range (to 28,367 digits for the transform and Newton), nor the half-GCD for plain `gcd` (to 3,391).
    //! BIGINT3: Toom-4 pays from 781 digits (squares 976) and is the top tier natively; the transform stays far behind
    //! it (at most 0.32× of it to 28,367 digits).

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 49;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 380;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 155;
    /// Balanced products: length from which Toom-4 replaces Toom-3 (W0A-7 BIGINT3).
    pub const MUL_TOOM4: usize = 781;
    /// Length from which Toom-4 squaring replaces Toom-3 squaring.
    pub const SQR_TOOM4: usize = 976;
    /// The truncated transform runs while a product fills at most this many thousandths of its power of two
    /// (W0A-7 BIGINT3).
    pub const TFT_FILL: usize = 995;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 31;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 881;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = super::NEVER;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = super::NEVER;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = super::NEVER;
    /// Division: the shorter of divisor and quotient (digits) from which Burnikel–Ziegler replaces Knuth.
    pub const DIV_BZ: usize = 95;
    /// Division: the shorter of divisor and quotient from which the Newton reciprocal replaces Burnikel–Ziegler.
    pub const DIV_NEWTON: usize = super::NEVER;
    /// GCD: the smaller operand's length (digits) from which half-GCD steps replace Lehmer.
    pub const GCD_HGCD: usize = super::NEVER;
    /// Extended GCD: the smaller operand's length from which half-GCD steps replace Lehmer; also the length from which
    /// the half-GCD recurses rather than reducing by Lehmer with a tracked matrix.
    pub const GCDEXT_HGCD: usize = 711;
    /// Decimal output: the value's length (digits) from which it is split by powers of ten instead of chunked.
    pub const CONV_DC_OUT: usize = 25;
    /// Decimal input: the number of decimal chunks (one digit's worth each) from which the text is split in halves.
    pub const CONV_DC_IN: usize = 31;
}

/// The value of a crossover whose tier was never ahead of the tier below it in the measured range: that tier is never
/// chosen (it stays available to `tiers` and the tests).
pub const NEVER: usize = usize::MAX;

pub use set::*;
