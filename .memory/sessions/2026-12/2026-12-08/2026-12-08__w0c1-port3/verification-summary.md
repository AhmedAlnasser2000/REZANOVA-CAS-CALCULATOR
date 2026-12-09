# Verification summary — W0C-1 PORT3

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

- **Rust, Equation's crates only** (`rezanova-equation`, `rezanova-equation-wasm`, `rezanova-contract`, `rezanova-display`; Integration's lanes are Integration's):
  - fmt; clippy with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the native tests with both digit sizes (2026-12-09; 151 library tests in `rezanova-equation`, the vector tests about 3–4 min in debug): PORT1's base vectors, PORT2a's decision vectors and PORT2b's routes (unchanged), the 1,726 ordinary response vectors, and the unit tests (TypeScript's suites for these modules: 103 tests, about 220 decided problems; the 47 leaf cases with node counts; the read-back and evidence-sample cases);
  - both product modules (8 functions, the memory and the preview listener imported, no harness text); both Equation WebAssembly harness builds replaying the base, polynomial, response and route vectors with the native tallies and digests.
- **The response vectors:** the ordinary file 1,725 byte for byte and 1 by meaning (L1257/complex); work 15,352,840,563, allocation 400,671,524 and the digest `285fcb44beb41338`, the same natively with 64-bit and 32-bit digits and in both WebAssembly builds. All equal by meaning in the product mode; "better" 0.
- **The 13 slow runs, once (2026-12-08):** all byte for byte in release, natively with both digit sizes and in both WebAssembly harness builds; work 80,105,836,134, allocation 1,633,982,919 and the digest `aea5210afab84674` in all four. From 2026-12-09 they run in no lane until their gate (user).
- **The referee** (`vite-node tools/equation-port/responses.ts`, 2026-12-09): keeps the 13 recorded lines and rewrites every vector file byte for byte (37 s).
- **`npm run test:equation-engine` (2026-12-09):** Node, both product builds: 1,726 responses by meaning, 0 better, each document approved by the schema-7 validator, 1,081 previews exactly where the referee gave them, five routes outside the share not ported yet; the memory stop and a crash typed. Chromium with real workers: the same 1,726, each preview posted before its answer, in about 24 s. (On 2026-12-08, before the slow runs left the lanes, Node checked all 1,739 with 1,090 previews.)
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (the one Graphing warning that was already on `main`);
  - unit (`npm run test:unit:ci`): 278 files, 2,371 tests;
  - UI (`npm run test:ui`): 47 files, 286 tests.
- **Policy checks:** the Rust policy and its tests, file sizes (no cap raised), CI gate alignment, memory protocol.
- **The benchmark** (not CI, 2026-12-08, best of 3): PORT3's 686 ordinary runs TypeScript 16.9 s, native 5.1 s, WebAssembly 7.9 s, median 2.88× faster in WebAssembly, 6 slower; the 13 slow runs TypeScript 44.6 s, native 25.8 s, WebAssembly 65.0 s, L430 over ℂ 56.1 s in WebAssembly against 29.5 s in TypeScript (spec §10).

## Mutation checks (8 of 8 caught), in a separate worktree

| Mutation | Caught by |
| --- | --- |
| An isolated zero certified without a sign change | the isolated-zero cases and the read-back case |
| A complex lattice's period with its sign flipped | the complex suite |
| Lambert W on the principal branch where W₋₁ is due | the generators suite and the leaf cases |
| A range end's closedness flipped | the range cases (strict kernel bounds) |
| The radical chain dropping its squared-side condition | the leaf cases |
| The closed-form verifier skipping its evidence's interval sample | the evidence-sample case (added) |
| The constants route ignoring e | the constants suite |
| An isolated binder read back without its certificate | the read-back case (added) |

The verifier's leaf-level sample check first survived: it cannot fail once the set comparison passes (spec §9, W1), so the mutation was moved to the evidence step's sample.

## Not run

- The 13 slow runs, from 2026-12-09 (user: never run until their gate).
- `cargo test --workspace` and `npm run test:rust-core` as a whole, which include Integration's lanes; Integration's slow lanes and Notebook's suites (standing instruction).
- The corpus crusher cases (standing instruction).
- WebKitGTK by hand: no page or loader change; Node and Chromium cover the engine.
