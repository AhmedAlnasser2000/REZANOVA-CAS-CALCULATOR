//! Crossover points between the multiplication tiers, in digits of this build (W0A-3 BIGINT2 part 2a).
//!
//! They change only speed, never a result: every tier computes the exact product. Each build's digit size has its
//! own set, measured by `tools/bigint-tune.mjs` (WebAssembly constants from Chromium, checked in Node; native
//! constants from native runs). The evidence is in `benchmarks/bigint2/` and the W0A-3 specification.

#[cfg(any(target_arch = "wasm32", feature = "limb32"))]
mod set {
    /// Shorter operand length (digits) from which Karatsuba replaces schoolbook multiplication.
    pub const MUL_KARATSUBA: usize = 32;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 48;
    /// Shorter operand length from which Toom-3 replaces Karatsuba for balanced products.
    pub const MUL_TOOM3: usize = 128;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 160;
    /// Shorter operand length from which shapes past 4:3 are block-split (below it, schoolbook).
    pub const MUL_BLOCK: usize = 32;
    /// Shorter operand length from which Toom-32 serves shapes up to 7:4 (below it, balanced blocks).
    pub const MUL_TOOM32: usize = 160;
    /// Shorter operand length from which Toom-42 serves shapes up to 5:2 (below it, balanced blocks).
    pub const MUL_TOOM42: usize = 160;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 3072;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 3072;
}

#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
mod set {
    /// Shorter operand length (digits) from which Karatsuba replaces schoolbook multiplication.
    pub const MUL_KARATSUBA: usize = 24;
    /// Length from which Karatsuba squaring replaces schoolbook squaring.
    pub const SQR_KARATSUBA: usize = 32;
    /// Shorter operand length from which Toom-3 replaces Karatsuba for balanced products.
    pub const MUL_TOOM3: usize = 96;
    /// Length from which Toom-3 squaring replaces Karatsuba squaring.
    pub const SQR_TOOM3: usize = 128;
    /// Shorter operand length from which shapes past 4:3 are block-split (below it, schoolbook).
    pub const MUL_BLOCK: usize = 24;
    /// Shorter operand length from which Toom-32 serves shapes up to 7:4 (below it, balanced blocks).
    pub const MUL_TOOM32: usize = 128;
    /// Shorter operand length from which Toom-42 serves shapes up to 5:2 (below it, balanced blocks).
    pub const MUL_TOOM42: usize = 128;
    /// Shorter operand length from which the number-theoretic transform takes over.
    pub const MUL_NTT: usize = 1536;
    /// Length from which the transform squares.
    pub const SQR_NTT: usize = 1536;
}

pub use set::*;
