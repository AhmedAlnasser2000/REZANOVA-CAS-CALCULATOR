# REZANOVA Rust core

Wave 0 of the Equation plan (`docs/architecture/equation/equation-phase2-roadmap.md`).

- `rezanova-bigint/`: our own arbitrary-precision integers, the only math shared between workspaces ([W0A-1 specification](../docs/architecture/equation/w0a1-bigint1-spec.md)).
- `rezanova-bigint-check/`: raw WebAssembly exports used only to compare the WebAssembly build with JavaScript's BigInt.

**Rules:**
- The toolchain is pinned in `rust-toolchain.toml`. Run cargo from this folder so the pin applies.
- No outside crates.
- Libraries `#![forbid(unsafe_code)]`.
- Files stay within 1,300 code lines (1,500 for tests); comments and blank lines do not count.

**Every check:** `npm run test:rust-core` from the repository root. It runs:
- the policy check;
- `cargo fmt`;
- clippy for 64-bit digits, 32-bit digits and wasm32;
- the native tests for both digit sizes;
- the WebAssembly build;
- the BigInt comparison.
