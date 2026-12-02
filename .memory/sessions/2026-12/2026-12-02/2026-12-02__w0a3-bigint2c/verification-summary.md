# Verification summary — W0A-3 BIGINT2 part 2c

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

- **Unit tests:** 34 `rezanova-bigint` unit tests pass with 32-bit digits and 33 with 64-bit digits. The four-lane transform is tested through the lane stand-in, against the scalar transform: products and squares from 1×1 to 1,024×513 digits, five operand styles, and an all-ones square. Before removal, the SIMD basecase passed the same kind of tests against the scalar basecase (every shape up to 40×40, squares up to 80 digits, all ones).
- **Integration tests:** `fast_mul`, `fast_div`, `fast_gcd` and `fast_radix` pass in debug and, with their large sizes, optimized for both digit sizes.
- **WebAssembly against BigInt:** 146,958 checks of the plain module and 147,132 of the SIMD module. The four-lane transform is forced at the top from 1×1 to 9,000×4,000 digits in the SIMD module and refused in the plain one.
- **Spike parity:** all 14 SPIKE1 cases byte-identical to TypeScript in both modules, and natively for both digit sizes.
- **Mutation checks** (each alone, then reverted): the Montgomery conditional subtraction dropped, the twiddle lanes reversed, the high half from the wrong lanes, the inverse butterfly's sum and difference swapped. Each fails 1 of 34 unit tests and the SIMD module's BigInt check.
- **A/B timing** (interleaved in one Node 24 process, median of per-round ratios):
  - the SIMD build with its own constants against the plain build: the CAD exact-zero cases took 8–14% longer;
  - the shipped SIMD build against the plain build: 0.98–1.02× on every spike case;
  - against part 2b's build: 0.97–1.02×;
  - large operations: products 1.20–1.85× from 65,536 bits, long-by-short 1.56× at 131,072 bits, division 1.26× at 262,144 bits.
- **Gates:** `cargo fmt`; clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD; `npm run test:rust-core`; `test:file-sizes`; `test:ci-gate-alignment`; the memory validator.
- **Timing** ran here only, never in CI, on Node 24.22.3 and Chromium 158, with the machine otherwise quiet.
- **Integration:** no Integration test files were run.
