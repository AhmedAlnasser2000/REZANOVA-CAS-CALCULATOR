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
//! The same float rule as the kernel crate applies here (this crate's `clippy.toml`): the boundary moves bytes and
//! computes nothing.

/// The contracts' version, so a caller never writes it as a literal.
#[unsafe(no_mangle)]
pub extern "C" fn rg_version() -> u32 {
    rezanova_graph::VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boundary_reports_the_kernels_version() {
        assert_eq!(rg_version(), rezanova_graph::VERSION);
    }
}
