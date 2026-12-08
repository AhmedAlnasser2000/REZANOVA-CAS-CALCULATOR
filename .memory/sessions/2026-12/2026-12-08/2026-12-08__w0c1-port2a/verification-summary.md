# Verification summary — W0C-1 PORT2a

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## Ran and passed

- **Rust** (`npm run test:rust-core`, every step, exit 0):
  - the policy and its tests; fmt; clippy with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the native tests with both digit sizes, including PORT1's base vectors (unchanged) and the 532 decision vectors;
  - the spike's parity, still byte-identical;
  - the WebAssembly builds: the product module's exports (8 functions, no harness text), and both Equation harness builds replaying the base and the decision vectors.
- **The decision vectors:** 532 runs; 531 byte for byte, 1 by meaning (L1257/complex); all 532 equal in the product mode. Work 44,005,939, allocation 29,228,473 and the outputs' digest `a832dd02bc6600f3` are the same natively with 64-bit and 32-bit digits and in both WebAssembly builds. The referee checked that each of its own 532 outcomes verifies.
- **The decision's unit tests:** the TypeScript suite's own cases and expected answers, including the verifier's tampering cases (added, removed and forged points, closedness, a dropped record, a tampered measure, a foreign problem) and a typed work stop; 36 library tests in all.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (the one Graphing warning that was already there);
  - unit: 277 files, 2,365 tests;
  - UI: 47 files, 286 tests.
- **`npm run test:equation-engine`:** Node (both builds' identity, the schema-7 validator, other names refused, the memory stop, a crash) and Chromium with real workers.
- **Policy checks:** the Rust policy, file sizes (no cap raised), CI gate alignment (22 tests), memory protocol.
- **The benchmark** (not CI, 2026-12-08): whole decisions TypeScript 1,315 ms, native 551 ms, WebAssembly 941 ms (SIMD 948 ms); median run 2.4× faster in WebAssembly; 23 complex runs slower.

## Mutation checks (6 of 6 caught)

| Mutation | Caught by |
| --- | --- |
| An interval end's closedness flipped in the sign decomposition | the vectors (37 runs differ) |
| A proof record not logged (`to-polynomial`) | the vectors (163 runs differ) |
| The SHA-256 digest changed by one round constant | the digest's standard vectors |
| The verifier skipping each point's radical-form check | the decision's tampering test |
| Quadratic refinement in the referee mode of the decision vectors | the outputs test (work differs) |
| The pool passing a name outside the allowed list | the pool test |

The verifier's check that each point satisfies the leaf cannot be reached by any test once the set check passes (spec §9).

## Not run

- Integration's slow lanes and Notebook's suites (standing instruction).
- WebKitGTK by hand: the loader's behaviour did not change beyond refusing unlisted names, which Node and Chromium cover.
- The corpus crusher cases (standing instruction).
