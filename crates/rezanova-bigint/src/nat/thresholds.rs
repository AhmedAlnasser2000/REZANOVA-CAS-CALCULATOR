//! Crossover points between the multiplication tiers, in digits of this build (W0A-3 BIGINT2 part 2a).
//!
//! They change only speed, never a result: every tier computes the exact product. Each build's digit size has its
//! own set, measured by `tools/bigint-tune.mjs` (WebAssembly constants from Chromium, checked in Node; native
//! constants from native runs). The evidence is in `benchmarks/bigint2/` and the W0A-3 specification.

// Pass-1 sweeps of 2026-12-02 (`benchmarks/bigint2/tuning-*.json`, interleaved paired timing). A tier that never
// beat the one below it in range is given the transform's threshold, so it is not chosen.

#[cfg(any(target_arch = "wasm32", feature = "limb32"))]
mod set {
    //! WebAssembly and `limb32` (32-bit digits): Chromium 158's crossovers, checked against Node 24's.

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 40;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 76;
    /// Balanced products: length from which Toom-3 replaces Karatsuba (at parity with Karatsuba in range: unused).
    pub const MUL_TOOM3: usize = MUL_NTT;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 1814;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 40;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 75;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 1101;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 7384;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 3767;
}

#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
mod set {
    //! Native (64-bit digits).

    /// Balanced products: shorter operand length (digits) from which Karatsuba replaces schoolbook.
    pub const MUL_KARATSUBA: usize = 31;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 39;
    /// Balanced products: length from which Toom-3 replaces Karatsuba.
    pub const MUL_TOOM3: usize = 1814;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring (at parity in range: unused).
    pub const SQR_TOOM3: usize = SQR_NTT;
    /// Shapes past 4:3: shorter operand length from which block splitting replaces schoolbook.
    pub const MUL_BLOCK: usize = 16;
    /// Shapes up to 7:4: shorter operand length from which Toom-32 replaces block splitting.
    pub const MUL_TOOM32: usize = 75;
    /// Shapes up to 5:2: shorter operand length from which Toom-42 replaces block splitting.
    pub const MUL_TOOM42: usize = 451;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 5274;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 5274;
}

pub use set::*;
