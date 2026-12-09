# Verification summary — GRAPH-KERNEL1 K1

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

## The colour fix (K1a, first commit)

| Check | Result |
| --- | --- |
| `npm run test:colour-literals` | passes: 741 colours and 74 gradients, shadows or blurs in 29 of 1,205 files |
| The new stylesheet with its ten variables put back | equals the old file byte for byte |
| `npx stylelint src/styles/app/graphing.css`, `npm run lint`, Graphing's UI tests (51) | pass |
| In a browser | not looked at |

## G1 (`backend`): crates and wiring

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | passes |
| clippy on `rezanova-graph` and `rezanova-graph-wasm`: 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, all with `-D warnings` | pass |
| `cargo test` on both crates, 64-bit and 32-bit digits | pass (one test: the boundary reports the kernel's version) |
| Release build of `rezanova_graph_wasm.wasm`, plain and SIMD | both build |
| `node --test tools/graph-kernel-rules.test.mjs` | 12 pass |
| `node --test tools/rust-core-policy.test.mjs`, `node tools/rust-core-policy.mjs` | 7 pass; the policy holds for 13 crates |
| `node tools/graph-kernel-modules.mjs` | passes |
| Planted violations in the real crates, one at a time (`.task_tmp/graph-k1/mutations/g1-planted.py`) | 13 planted, each caught by its check: `sin` as a method and as a path, on the native and the WebAssembly target, and in the boundary crate; `mul_add`; `powi`; `round`; `max`; `algebraic_add`; `f32::sin`; a `std::` path inline and in a `use`; `kernel` importing `exact`. The five allowed operations pass on both targets, and the clean tree passes |
| How the method list was derived | the 81 method names of `f64` from the documentation of Rust 1.100.1; `f64::NAME` and `f32::NAME` compiled on the pinned toolchain with and without the standard library; 37 compile only with it |
| The complete `npm run test:rust-core` | not run locally (it holds the other sessions' suites; about 48 minutes in CI); the pull request's CI runs it |
