# Verification summary — W0A-3 BIGINT2 part 2a

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Checks

- **Tier unit tests:** 19 `rezanova-bigint` unit tests pass, for 64-bit and 32-bit digits:
  - Karatsuba, Toom-3, Toom-32, Toom-42 and the NTT against the basecase;
  - the NTT's worst-case coefficients and its split path;
  - Garner at `p₁p₂p₃ − 1`;
  - the primitive roots;
  - `divexact_by3`.
- **`tests/fast_mul.rs`:**
  - 5 tests in debug (about 5 s);
  - all 6 optimized for each digit size, including the identities across the transform crossover.
- **WebAssembly against BigInt:** `tools/bigint-wasm-check.mjs` passes 146,670 checks, including every tier and the dispatcher at this build's crossovers ±1 digit.
- **Spike parity:** all 14 SPIKE1 cases are byte-identical to TypeScript:
  - natively, with 64-bit and 32-bit digits;
  - in the WebAssembly build (`wasm-parity.mjs --all`);
  - before and after every timed run.
- **Mutation checks:**
  - Bodrato's `2r(∞)` changed to `4r(∞)`: 2 tests fail;
  - Garner's `p₁⁻¹ mod p₂` off by one: 5 fail;
  - Karatsuba's sign flipped: 5 fail.
- **Gates:**
  - `cargo fmt`;
  - clippy for 64-bit, 32-bit and wasm32;
  - `npm run test:rust-core`;
  - `test:file-sizes`;
  - `test:ci-gate-alignment`;
  - the memory validator.
- **Timing** ran here only, never in CI. The re-measure ran alone (Node, native, then Chromium, then the op bench).
- **Integration:** no Integration test files were run.
