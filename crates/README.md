# REZANOVA Rust core

Wave 0 of the Equation plan (`docs/architecture/equation/equation-phase2-roadmap.md`).

- `rezanova-bigint/`: our own arbitrary-precision integers, the only math shared between workspaces ([W0A-1 specification](../docs/architecture/equation/w0a1-bigint1-spec.md)). The only crate published to crates.io (CRATES-BIGINT1): its README is its public documentation, its `LICENSE` must stay a copy of the root one (`npm run test:license-headers`), and CI also tests it on its declared minimum Rust, 1.88. Its owner runs `cargo publish`.
- `rezanova-alloc/`: the engine modules' allocator for small memory blocks, over the system's; no math ([specification](../docs/architecture/engine/core-alloc1-spec.md)).
- `rezanova-bench/`: the core benchmark's own cases (not shipped): Equation and Graphing kernels the app's modules do not export ([core benchmark](../benchmarks/core/README.md)).
- `rezanova-bigint-check/`: raw WebAssembly exports used only to compare the WebAssembly build with JavaScript's BigInt.
- `rezanova-contract/`: result-contract data with no maths: JSON read and written as JavaScript does, the schema-7 document builder within the shared size bounds, and the stored problem's check ([W0C-1 specification](../docs/architecture/equation/w0c1-port-spec.md)).
- `rezanova-display/`: what the app shows, with no maths: the Equation LaTeX and plain-text printer and the canonical LaTeX of Equation math, byte for byte as `src/lib/display/` (W0C-1 PORT2b). Its printer cases come from `tools/equation-port/printer-cases.ts`.
- `rezanova-equation/`: Equation's exact core in Rust: faithful ports of the TypeScript engine ([W0C-1 specification](../docs/architecture/equation/w0c1-port-spec.md)).
- `rezanova-equation-wasm/`: Equation's WebAssembly boundary: a request in, the response out, as JSON (test builds add the vector replay).
- `rezanova-graph/`: Graphing's numeric kernel, its own code on `rezanova-bigint` ([K1 specification](../docs/architecture/graphing/k1-core-spec.md)). It links the standard library for five float operations only; `tools/graph-kernel-rules-core.mjs` holds that rule and the rule for its three modules.
- `rezanova-graph-wasm/`: Graphing's WebAssembly boundary: raw exports, one batch per call (not loaded by the app before K6).
- `rezanova-input/`: the shared math input language: the reader, the binder and the bound-problem contract ([INPUT1 specification](../docs/architecture/input/w0a4-input1-spec.md)).
- `rezanova-input-wasm/`: the input language's WebAssembly boundary: rows in, the bound problem out, as versioned JSON.
- `rezanova-integration/`: Integration's kernel in Rust, ported slice by slice from the TypeScript kernel ([PORT-DESIGN1](../docs/architecture/calculus/integration-port-design1-spec.md), [PORT1](../docs/architecture/calculus/integration-port1-spec.md) to PORT4). The TypeScript kernel and the tools that wrote Rust's vectors and records from it (`tools/integration-port/*.ts` and the `vectors-port4-*.mjs` converters, on the `corpus*.json` inputs) were removed by INTEGRATION-TS-REMOVAL (owner, 2026-12-15) and stay in git at the tag `pre-integration-ts-removal`; the vectors and records under `tests/vectors/` are frozen data, and the doc comments that name those tools record where each file came from.
- `rezanova-integration-wasm/`: Integration's WebAssembly boundary: a lowered problem in, the verified result out, as versioned JSON (test builds add the vector replay).
- `rezanova-numerics/`: the shared certified-numerics crate (owner's exception, 2026-12-23): numbers with proved error bounds ([roadmap](../docs/architecture/numerics/numerics-roadmap.md)). Today only its work meter.
- `rezanova-numerics-check/`: raw WebAssembly exports used only to check `rezanova-numerics` against its golden files (not shipped).
- `rezanova-primes/`: the shared number-theory crate (owner's exception, 2026-12-24): prime proofs with certificates, factoring and sieves ([PRIMES1 specification](../docs/architecture/primes/primes1-spec.md)).
- `rezanova-primes-check/`: raw WebAssembly exports used only to check `rezanova-primes` against its golden files (not shipped).

**Rules:**
- The toolchain is pinned in `rust-toolchain.toml`. Run cargo from this folder so the pin applies.
- No outside crates.
- Libraries `#![forbid(unsafe_code)]`, except the boundary crates the policy lists (`tools/rust-core-policy-core.mjs`).
- Files stay within 1,300 code lines (1,500 for tests); comments and blank lines do not count.

**Every check:** `npm run test:rust-core` from the repository root. It runs:
- the policy check, with the float rule of Graphing's kernel, and the module rule of Graphing's kernel;
- `cargo fmt`;
- clippy for 64-bit digits, 32-bit digits and wasm32;
- the native tests for both digit sizes, and the large generated sets of Graphing's kernel, optimized;
- the WebAssembly builds, plain and SIMD;
- the BigInt comparison and the input language's module check (`tools/input-wasm-check.mjs`).

**After changing `rezanova-input`:** the unit tests include `src/lib/new-equation/bridge/page-reading.test.ts`, which requires the corpus to read into the requests both Equation engines answered alike (W0C-2 PARITY1; it replaced the seam-1 comparison with the Compute Engine reading).
