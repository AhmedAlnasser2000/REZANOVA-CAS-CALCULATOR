// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-graph-wasm`: Graphing's WebAssembly boundary (GRAPH-KERNEL1 K1; `docs/architecture/graphing/k1-core-spec.md`
//! G6). Raw exports in the thin-interface style of `rezanova-input-wasm` (no binding generator), over
//! [`rezanova_graph`].
//!
//! - `rg_version() → u32` gives the contracts' version ([`rezanova_graph::VERSION`]).
//!
//! The tape, the batch and the frame interface arrive with G6. One call will do one batch and nothing more: the kernel
//! holds no clock and no time limit.
//!
//! Test builds only (cargo feature `harness`): `rg_round_digest(count) → u64` runs a fixed replay of the kernel's
//! rounding code and returns the digest of every result bit ([`replay`]; K1 specification G3), and
//! `rg_interval_digest(count) → u64` does the same for the interval operations and their decorations (G4), and
//! `rg_tape_digest(count) → u64` for tapes: loading, evaluation, lists and shortening (G5). The native test pins the
//! digest and `tools/graph-kernel-parity.mjs` compares both WebAssembly builds with it. Nothing in the product module
//! refers to the replay, so the product module carries none of it.
//!
//! The same float rule as the kernel crate applies here (this crate's `clippy.toml`): the boundary moves bytes and
//! computes nothing.

pub mod replay;

/// The contracts' version, so a caller never writes it as a literal.
#[unsafe(no_mangle)]
pub extern "C" fn rg_version() -> u32 {
    rezanova_graph::VERSION
}

/// The digest of `count` rounds of the rounding replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_round_digest(count: u32) -> u64 {
    replay::round_digest(count)
}

/// The digest of `count` rounds of the interval replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_interval_digest(count: u32) -> u64 {
    replay::interval_digest(count)
}

/// The digest of `count` rounds of the tape replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_tape_digest(count: u32) -> u64 {
    replay::tape_digest(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boundary_reports_the_kernels_version() {
        assert_eq!(rg_version(), rezanova_graph::VERSION);
    }
}
