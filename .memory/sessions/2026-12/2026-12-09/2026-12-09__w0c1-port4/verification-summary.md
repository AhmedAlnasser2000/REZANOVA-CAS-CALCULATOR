# Verification summary — W0C-1 PORT4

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
  - fmt;
  - clippy with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the unit tests with both digit sizes (274 library tests in `rezanova-equation`, 1 ignored there: the 13-factor zero product);
  - the optimised vectors lane (`vectors` profile) with both digit sizes, 201 s and 234 s: the base, polynomial, response and route vectors and their outputs (7 tests), and the 13-factor zero product (33 s);
  - both Equation WebAssembly harness builds replaying the base, polynomial, response and route vectors with the native tallies and digests (commit 4).
- **The response vectors:**
  - **The ordinary file:** 2,920 byte for byte and 1 by meaning (L1257/complex). Work was 16,881,290,618, allocation 1,290,366,633 and the digest `507b1acb70bd3713`, the same natively with 64-bit and 32-bit digits and in both WebAssembly builds. All are equal by meaning in the product mode; "better" is 0.
  - **The routes:** all 2,904 take TypeScript's route.
  - **The earlier vectors:** PORT1's base vectors (16,261 / 7 / 523, `a3ef2bfb399cee3d`) and PORT2a's (531 / 1, `a832dd02bc6600f3`) are unchanged. PORT2b's and PORT3's recorded lines are unchanged byte for byte.
- **The slow file, once (2026-12-09):**
  - **In the referee mode:** all 66 lines byte for byte.
  - **In the product mode:** 62 by meaning and 4 refused where TypeScript stopped, counted equal (user).
  - **Where:** in the `vectors` profile natively with 64-bit digits (2,049 s, which wrote the pins) and 32-bit digits (2,593 s), and in the plain (2,515 s) and SIMD (2,541 s) WebAssembly harness builds.
  - **Pins:** work 238,561,593,512, allocation 13,524,932,702 and the digest `24aecb8f30ec2fd7` in all four.
  - **Since:** parked; no lane runs it.
- **The referee** (`vite-node tools/equation-port/responses.ts`) keeps the slow file's recorded lines and answers each missing slow line once.
- **`npm run test:equation-engine` (2026-12-09, 393 s):**
  - **Node, both product builds:** 2,921 responses by meaning, 0 better. Each document is approved by the schema-7 validator, and 1,753 previews arrive exactly where the referee gave them. The memory stop and a crash are typed.
  - **Chromium with real workers:** the same 2,921 in 66.9 s.
- **TypeScript:**
  - `tsc -b`;
  - `npm run lint` (the one Graphing warning that was already on `main`);
  - unit (`npm run test:unit:ci`): 279 files and 2,374 tests passed; 1 file and 2 tests are skipped as on `main`. The union fix's parameters case is among them.
- **Policy checks:** the Rust policy and its tests, file sizes (no cap raised), CI gate alignment, memory protocol.
- **The benchmark** (not CI, 2026-12-09, best of 3; spec §10):
  - **PORT4's 1,195 ordinary runs:** TypeScript 46.3 s, native 17.1 s, WebAssembly 26.6 s (SIMD 27.7 s). Median 2.75× faster in WebAssembly; 22 are slower, the lowest 0.67×.
  - **The earlier sets, measured again:** base 60.7 s against 3.9 s; decisions 1,259 ms against 921 ms; PORT2b's 6.5 s against 3.8 s; PORT3's 19.1 s against 8.6 s.

## Mutation checks (8 of 8 caught)

Each mutation was made in the working tree with a backup, run against the tests named, and reverted before the next. No commit holds a mutated file.

| Mutation | Caught by |
| --- | --- |
| The Krawczyk test accepting a box its image only touches (`numeric/interval`) | the touching-box case (added; TypeScript answers "unknown" on the same box) |
| CAD's projection dropping a discriminant | 9 tests: the CAD leaf and suite tests, the leaf cases, the parameters and shift suites |
| A CAD sample taken on a section instead of a sector | 14 CAD tests and more |
| A parameter case's condition loosened from > to ≥ (`parameters/cells`) | 6 parameters suite tests |
| The real restriction keeping a non-real point | the leaf cases |
| The zero-dimensional verifier skipping a point's check | the nonlinear verifier's tampering test and the number-field check |
| Formulas deciding ∨ as ∧ | 3 logic tests |
| A certified point read back without its certificate | the read-back case (added) |

Before their cases were added, mutations 1 and 8 survived both the unit tests and the vectors: no answer's box only touches its image, and no test read a certified point back.

## Not run

- **The slow file after its one-time check** (user: parked). There are no per-run times for PORT4's 53 (open questions).
- **The whole of `cargo test --workspace` and `npm run test:rust-core`,** which include Integration's lanes; Integration's slow lanes and Notebook's suites (standing instruction).
- **The corpus crusher cases** (standing instruction).
- **`npm run test:ui` and WebKitGTK by hand:** no page, loader or UI change; Node and Chromium cover the engine.
