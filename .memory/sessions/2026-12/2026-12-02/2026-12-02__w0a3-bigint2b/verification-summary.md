# Verification summary — W0A-3 BIGINT2 part 2b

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

- **Unit tests:** 33 `rezanova-bigint` unit tests pass, for 64-bit and 32-bit digits:
  - each division tier, forced and not, against Knuth; exact reciprocals; zero digits of the divisor;
  - Lehmer against Euclid; the half-GCD's matrix rebuilding and halving its inputs, forced and not;
  - every GCD tier against step 1's Euclid, `gcd` and `ext_gcd`, with signs, orders, common factors, divisors, powers of two and Fibonacci pairs;
  - conversion round trips around the powers of ten the splits use;
  - the allocation-free Toom tiers against the basecase.
- **Integration tests:** `fast_mul`, `fast_div`, `fast_gcd` and `fast_radix` pass in debug and, with their large sizes, optimized for both digit sizes.
- **WebAssembly against BigInt:** `tools/bigint-wasm-check.mjs` passes 146,949 checks, including every new tier forced at the top and the dispatcher at this build's crossovers ±1 digit, and `ext_gcd` equal to Euclid's pair on every random case.
- **Spike parity:** all 14 SPIKE1 cases byte-identical to TypeScript, natively for both digit sizes and in the WebAssembly build, on the final build.
- **Normalization premise:** Euclid's `s` has `2|s| < b/g` on every pair below 400 with `b/g > 2`.
- **Mutation checks** (each alone, then reverted), unit tests failing:
  - Burnikel–Ziegler correction without the decrement: 4;
  - half-GCD matrices composed in the wrong order: 3;
  - one padding chunk too many in conversion: 2;
  - allocation-free Toom-3's `2r(∞)` changed to `4r(∞)`: 4;
  - the wrong half in `ext_gcd`'s normalization: 3;
  - Lehmer's carry dropped: 7 (it hung before the shrink guard);
  - division's remainder losing the divisor's zero digits: 8.
- **A/B timing** (interleaved in one process): the Lehmer rewrite against part 2a, the shrink guard (no measurable cost), the CAD zero cases (2b 1.02–1.06× faster) and native cases (no slowdown).
- **Gates:** `cargo fmt`; clippy for 64-bit, 32-bit and wasm32; `npm run test:rust-core`; `test:file-sizes`; `test:ci-gate-alignment`; the memory validator.
- **Timing** ran here only, never in CI, with the machine otherwise quiet; Node runs used Node 24.22.3 (part 2a's version) after a first run on the session's default Node 22 was discarded.
- **Integration:** no Integration test files were run.
