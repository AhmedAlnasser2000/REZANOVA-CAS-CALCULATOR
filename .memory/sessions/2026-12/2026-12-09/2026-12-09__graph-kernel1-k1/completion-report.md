# Completion report — GRAPH-KERNEL1 K1 (the kernel's core)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What K1 is

The first part of Graphing's numeric kernel in Rust: `docs/architecture/graphing/k1-core-spec.md`. Built and checked in tests only; the app does not use the kernel before K6. Three pull requests (user, 2026-12-09): K1a (G1, G2), K1b (G3 to G5), K1c (G6, G7, the close).

## K1a

### The colour fix of GRAPH-MOTION1 (first commit, by the user's instruction)

`src/styles/app/graphing.css` had 207 raw colours and 10 gradients, shadows or blurs against the ratchet's 190 and 9, from the Play menu's styles of #91. Ten values that repeat in the file are now variables on `.graph-page`; with the variables put back the file equals the old one byte for byte. The ratchet's entry is lowered to 179 and 8.

### G1: crates and wiring (`backend`)

Built:

- `crates/rezanova-graph`: `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`; `extern crate std;` for five float operations only; modules `base`, `kernel`, `exact`, empty but documented; depends on `rezanova-bigint` only.
- `crates/rezanova-graph-wasm`: one raw export so far, `rg_version`.
- `tools/graph-kernel-rules-core.mjs`: the float rule (the method lists, the check of each crate's `clippy.toml`, no `std::` path in the kernel, the toolchain the lists were derived for) and the module rule (`base` imports neither of the others, `kernel` and `exact` import `base`).
- Wiring: the two crates join the workspace; the shared policy tool calls the float rule and lists the boundary crate; `tools/run-rust-core.mjs` runs the rules' tests and the module rule, tests the two crates with 32-bit digits and builds the boundary module in both WebAssembly builds.

Found while building, beyond the specification's text:

- The method list is derived on the toolchain, not written from memory: 81 documented methods of `f64`, each compiled with and without the standard library; 37 exist only with it.
- `min`, `max` and the five `algebraic_*` methods of the core library are forbidden as well: the documentation leaves their results open.
- The lists are tied to the pinned toolchain. A pull request that raises it fails the policy until the lists are derived again. This reaches other sessions.

Not built in G1: anything that computes.
