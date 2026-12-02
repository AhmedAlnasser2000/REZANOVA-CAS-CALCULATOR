# Verification summary — W0A-7 BIGINT3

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

- **Unit tests:** 39 `rezanova-bigint` unit tests pass with 64-bit digits and 40 with 32-bit digits:
  - Toom-4 and its square against the schoolbook at every valid shape to 40×40 and larger;
  - exact division by odd digits;
  - the truncated transform against the padded one at every product length to 300 pieces and around powers of two to 2¹², scalar and four-lane;
  - the truncated round trip for all three primes.
- **Integration tests:** `fast_mul` (Toom-4 at its crossovers, against Toom-3 and the transform), with `fast_div`, `fast_gcd` and `fast_radix`, pass in debug and optimized for both digit sizes.
- **WebAssembly against BigInt:** 147,179 checks of the plain module and 147,412 of the SIMD module.
- **Spike parity:** all 14 cases byte-identical in both modules and natively for both digit sizes.
- **Mutation checks** (each alone, then reverted), unit tests failing for 64-bit / 32-bit digits:
  - Toom-4's division by 15 changed to 5: 3 / 3;
  - the sign of `U` in `c₅`: 3 / 3;
  - a skipped known-tail sum: 7 / 8;
  - the forward twiddle in the inverse's last step: 7 / 7;
  - the dropped halving: 7 / 8;
  - the skipped first forward level: 7 / 8.
- **A/B timing** (interleaved in one Node 24 process, median of paired per-round ratios):
  - every case at 0.98–1.04× of part 2c's modules, both builds;
  - S₅ isolated: no Toom-4 calls, an inlining effect, fixed;
  - large operations as in the spec, §8.
- **Gates:** `cargo fmt`; clippy for 64-bit, 32-bit, wasm32 and wasm32 SIMD; `npm run test:rust-core`; `test:file-sizes`; `test:ci-gate-alignment`; the memory validator. All on Node 24, which npm requires.
- **Timing** ran here only, never in CI, with the machine otherwise quiet.
- **Integration:** no Integration test files were run.
