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

## G2 (`backend`): exact rationals

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-graph -p rezanova-graph-wasm`, 64-bit and 32-bit digits | 22 tests pass on each (10 arithmetic, 5 text, 6 doubles, 1 boundary); 3 large sets ignored there |
| `cargo test --release -p rezanova-graph -- --include-ignored`, 64-bit and 32-bit digits | 24 pass on each: 150,000 generated cases for each of the field laws, the order, the whole parts and the powers (5.7 s); 150,000 conversions and 150,000 comparisons with the platform (1.0 s); 30,000 decimal texts (0.1 s) |
| Field laws | commutative, associative, distributive, identities, inverses; every result in lowest terms with a positive denominator; the sum and the product equal their plain definitions |
| Conversion to a double, checked by decoding the result's bits | down ≤ value ≤ up exactly; up is the next double after down unless the value is itself a double; to nearest is the nearer of the two, a tie going to the even one; overflow, the subnormals, values below the smallest subnormal and the sign of a zero result on fixed cases |
| Against the platform (not our code) | the rationals rounded to nearest give the bits of the platform's `a + b`, `a * b` and `a / b` on generated doubles, and of Rust's reading of generated decimal text |
| Decimal text | 29 kinds of text that is not a decimal number are refused with the byte index; the limit is read from the exported constant; the expansion of the double next to 0.1 (55 places) and of the smallest subnormal (1,074 places, checked against 5^1074 computed outside the crate) |
| Planted faults, one at a time (`.task_tmp/graph-k1/mutations/g2-mutations.py`) | 44 planted, each caught; one of them (an endless expansion written) is caught by the test never returning, because the planted line removes a loop's exit |
| The first planted-fault run | hung: a failed comparison printed numbers of 100,000 digits. The test now names the case instead of printing the values. The same run found the two redundant shortcuts, now removed |
| clippy on both crates: 64-bit digits, 32-bit digits, `wasm32`, `wasm32` with SIMD, all with `-D warnings`; `cargo fmt --all --check` | pass |
| The policy (float rule), the module rule, their 19 tests | pass |
| Identical bits natively and in WebAssembly | not checked in G2: the WebAssembly digit size is tested natively (32-bit digits), as for the other crates; a comparison inside a WebAssembly module starts with G3 |
