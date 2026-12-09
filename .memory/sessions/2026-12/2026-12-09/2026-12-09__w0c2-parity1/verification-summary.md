# Verification summary — W0C-2 PARITY1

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
  - fmt; the Rust policy check;
  - clippy on the workspace with 64-bit and 32-bit digits, wasm32 and SIMD, `-D warnings`;
  - the unit tests with both digit sizes: 325 passed, 10 ignored (the vector tests, which run in the optimised lane);
  - the optimised vectors lane with both digit sizes, after the re-key: 5,693 exact and 2 by meaning, work 93,253,224,282, allocation 2,608,760,081, digest `c4b89548fc61f78e` (64-bit 264 s, 32-bit 230 s).
- **WebAssembly** (both harness builds, `tools/equation-port/wasm-parity.mjs`): the base, polynomial, response and route vectors replay with the native tallies and digests, plain and SIMD (responses 333 s and 313 s); the memory stop and the crash are typed.
- **The engine check** (`npm run test:equation-engine`): Node, plain and SIMD, 5,695 responses by meaning, 0 better, each document approved by the schema-7 validator, 3,472 previews where the referee gave them; Chromium, 5,695 responses through fresh workers in 123 s.
- **The page's reading** (commit 2, while TypeScript existed): 2,764 requests through the binder and the bridge, 125 rows blocked or refused, byte for byte in both engines in every lane; `page-reading.test.ts` re-reads them on every unit run.
- **TypeScript:**
  - `tsc -b`; `npm run lint` (one warning, in Graphing's `useGraphWorkspaceController.ts`, untouched by this branch);
  - the unit suite: 228 files, 1,511 tests passed, 1 skipped (one earlier run failed once on Graphing's `analyze.test.ts` time budget under heavy load; it passes alone and on the rerun);
  - the UI suite: 47 files, 292 tests passed, 4 skipped;
  - the golden corpus: 16 of 16, with the input, Integration and Equation modules built;
  - Playwright's Equation specs on `npm run build`: 8 of 8;
  - a WebKitGTK 2.52 smoke of the Equation page: the SIMD module loads, the decided answer then the checked one (x = ln 2 ≈ 0.693147, verified exactly).
- **Repository checks:** memory protocol, file sizes, CI gate alignment, seam selector, Graphing's ratchet.
- **CI's seam-impact step** (after the pull request opened): with no module built, as at that step, `test:app-runtime-contracts` failed (`useNewEquationRuntime.ui.test.tsx`) and `test:display-contracts` failed (`print-hygiene.test.ts`, missing the Equation module, then Integration's). Both scripts now build the modules first and pass from a clean state; the other selected commands and every CI step before the golden step pass without the module.

## Mutation checks (6 of 6 caught)

Each ran in the working tree and was restored and checked clean (`git diff --quiet`) before the next:
1. Stop never reaches the engine run → `runtime.test.ts`.
2. A stale preview shown → `runtime.test.ts`.
3. The schema-7 check skipped → `runtime.test.ts`.
4. A memory stop shown as a crash → `runtime.test.ts`.
5. The page importing a TypeScript engine file (`numeric/complex-sampling`) → `page-isolation.test.ts`.
6. A recorded `page/…` request changed (L100 over ℝ, its targets) → `page-reading.test.ts`. The first two tries changed nothing (the text was found more than once and the script refused), so the run that passed proves nothing; the third changed the request field alone and was caught.

## Not run (the user's standing instructions)

Integration's lanes, Notebook, the crusher cases, every parked slow run (56).

## Known and not this gate's

The bundle budget check (`npm run test:bundle-size`, not in CI) fails on `main` too: eager JavaScript 2,377.03 kB on `main`, 2,378.09 kB here, against 2,148 kB.
