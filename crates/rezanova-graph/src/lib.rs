// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-graph`: Graphing's numeric kernel (GRAPH-KERNEL1; `docs/architecture/graphing/k1-core-spec.md`).
//!
//! Three modules, with the imports the specification allows (§5) and a check that fails the build on any other
//! (`tools/graph-kernel-modules.mjs`):
//!
//! - [`base`] imports nothing of the other two: exact rationals, the interval interface, the tape, the evaluator;
//! - [`kernel`] imports [`base`]: exact directed rounding in binary64, intervals, decorations, shortening;
//! - [`exact`] imports [`base`]: the exact tier, empty until X1.
//!
//! No mathematics is shared with another workspace: the crate depends on `rezanova-bigint` only.
//!
//! **Float operations.** The crate keeps the core prelude. The standard library is linked for five float operations
//! and nothing else: `sqrt`, `floor`, `ceil`, `trunc` and `round_ties_even`, each a single instruction in WebAssembly
//! (natively the square root is one, and the other four are routines the toolchain links into the binary), and each
//! correctly rounded or exact by IEEE 754; the tests check each on the machine they run on. Every other float method of the standard library is
//! forbidden by the crate's `clippy.toml` (the elementary functions and `powf` differ between machines; `mul_add` is a
//! software routine in WebAssembly), and so are `min`, `max` and the `algebraic_*` methods of the core library, whose
//! results the documentation leaves open (either zero of `+0.0` and `-0.0`; any algebraic rewriting). The policy tool
//! forbids every `std::` path in this crate's sources (`tools/rust-core-policy-core.mjs`).

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;
// For the five float operations named above, and nothing else: see the crate documentation.
extern crate std;

pub mod base;
pub mod exact;
pub mod kernel;

/// The version of the contracts this crate reads and writes (the tape, `rezanova-graph/tape`, and the batch bytes of
/// the WebAssembly boundary). Nothing compiled is ever stored in a graph document, so a later version costs code only.
pub const VERSION: u32 = 1;
