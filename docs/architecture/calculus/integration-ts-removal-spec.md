# INTEGRATION-TS-REMOVAL: removing the TypeScript Integration engine

Date: 2026-12-15. Owner: Claude (Opus 5.5). Status: **built on `claude/integration-ts-removal` (from `main` at `51861952`, tagged `pre-integration-ts-removal`): C0, G1, G2 and G3 committed; the pull request pending.** Results in §5.

## 1. Why

- PORT1–PORT4 moved Integration's kernel to Rust; PORT4 closed with #118 (2026-12-15). Its spec made the removal of the TypeScript engine "its own milestone after G17, like OLD-CODE-REMOVAL: a dependency map first, nothing deleted without the owner's go".
- **Nothing in the app uses the TypeScript engine any more:**
  - New Integration's page answers with Rust: `src/lib/calculus/new-integration/engine.ts` imports no kernel module; Rust parses, solves, checks and returns the page's schema-7 document and the saved file.
  - The runtime probes and the golden tests run Rust (`runtime.ts`, `engine-node.ts`).
  - Rust writes saved files in version 4 and refuses older version-2 files itself (`page::saved::OLDER_FILE`).
- **What still reaches the engine** (`src/lib/symbolic-engine/integration/core/`: 474 files, about 35,600 code lines, and 219 test files):
  - the TypeScript referee's 13 modules in `src/lib/calculus/new-integration/` (artifact, correspondence, exact-math, execution-input, exponential-lowering, exponential-math, exponential-result, lowering, normalization-result, result, rust-records, service, source-target) and their tests;
  - `src/lib/display/printer/integration.test.ts`;
  - the referee and generator tools in `tools/integration-port/`, and `tools/website-examples.ts`;
  - CI's integration-heavy shards and slow-cases workflow;
  - one entry in the compartments manifest.

## 2. Decisions (owner, 2026-12-15)

- **Tools:** the TypeScript referee and every generator (`tools/integration-port/*.ts`, the `vectors-port4-*.mjs` converters) are deleted; the frozen data they produced (vectors, records, digests under `crates/`) stays, and comments naming removed tools are reworded. `wasm-parity.mjs` stays (Rust only).
- **Website:** `tools/website-examples.ts` moves to Rust (`executeIntegrationWithRust` in `engine-node.ts`, as Equation already does), and the website's examples are regenerated once; any example whose text changes is reported before its commit.
- **Delivery:** branch `claude/integration-ts-removal` in its own worktree; G0's map is reported and nothing is deleted without the owner's go; the removal gates are committed once verified; the last gate ends with the full report; one pull request (push, the tag and opening asked then).
- **PORT4's closure** is recorded in this branch's first commit (C0).

## 3. The gates

As planned, except that the planned G2 (the engine) and G3 (tools and CI) were committed together as G2: the tools, converters and validators imported the engine, so deleting it alone would have left a commit that does not build. The planned G4 became G3.

- **C0, PORT4 closed (records):** the PORT4 spec's status, the roadmap's PORT4 row and a row for this milestone, the current state, decisions and journal.
- **G0, the dependency map (read-only; reported; deletion waited for the go):** reachability by TypeScript's own module resolution (a scratch tool in `.task_tmp/`) over 1,878 files, from the app and its workers, every test, Playwright's specs, `tools/`, the Vite and Vitest configs and CI. The removal set: 757 files (537 production, 42,696 code lines; 220 tests, 14,155 code lines); the app reached none of them, nothing else was left dead, and 14 files imported them.
- **G1, the couplings cut:** the printer's integration test checks exact values with its own BigInt evaluator at 12 points instead of the kernel's rational functions; the integration and exponential presentation tests take their documents from Rust (`executeIntegrationWithRust`); `tools/website-examples.ts` runs Rust for Integration and the website's examples are regenerated.
- **G2, the engine with its tools and CI lanes:** `src/lib/symbolic-engine/integration/` (the engine and its tests); the 13 referee modules with their 8 tests and the 2 isolation tests; every file of `tools/integration-port/` but `wasm-parity.mjs` (the referee, the generators, the `vectors-port4-*.mjs` converters and the `corpus*.json` inputs); the integration-heavy and slow-cases lanes (`tools/integration-heavy-*`, both Vitest configs, the `ci.yml` job, the release step, `integration-slow.yml`, the npm scripts). Edited: `new-integration/types.ts` (the referee's limits), `vitest.config.ts`, the CI-gate validator and its tests, the compartments manifest and its validator's fixtures, the printer-migration registry and its accepted baseline, the seam-impact registry, `eslint-suppressions.json`.
- **G3, records and the report:** AGENTS.md, `crates/README.md` (one note on the removed tools; the Rust doc comments that name them stay as provenance), the roadmap, this spec, the dossier and the current state; the full report, then the commit after the owner's OK.

## 4. Verification

Once on the final code, with fast checks per gate: `tsc`, ESLint, the static validators (file sizes, license headers, memory protocol, CI-gate alignment, compartments, seam impact, printer migration and the rest), the unit and UI suites and the production build; Playwright on the page (solve, open a version-4 file, refuse a version-2 file, Notebook and History entries); the regenerated website examples diffed; the map rerun on the final tree. Rust's code is unchanged (only `crates/README.md`), so its vectors, canonical records and the WebAssembly parity run in the pull request's CI.

## 5. Results

- **Deleted:** 782 files, 67,069 lines (67,440 removed and 283 added across the branch, records included):

  | Area | Files | Lines |
  | --- | ---: | ---: |
  | The engine (`src/lib/symbolic-engine/integration/`) | 480 | 37,947 |
  | Its tests | 219 | 15,041 |
  | The referee modules (`src/lib/calculus/new-integration/`) | 13 | 1,132 |
  | Their tests | 10 | 552 |
  | The referee and generator tools (`tools/integration-port/`) | 43 | 7,007 |
  | Their corpus inputs (`corpus*.json`) | 7 | 4,893 |
  | The integration-heavy and slow-cases lanes | 10 | 497 |

- **CI:** the four `integration-heavy` shards of `ci.yml`, the `integration-slow.yml` workflow and the release's slow Integration step are gone, with `test:unit:integration-heavy` and `test:unit:integration-slow`. Rust's vectors, records and WebAssembly parity stay in `rust-core`.
- **The app:** unchanged. On the final tree it reaches the same 558 files as on `51861952` (the map's rerun; the only extra files are the five generated WebAssembly modules, built locally and never committed), and no remaining file became unreachable. The files the map follows went from 1,878 to 1,111.
- **The website:** the six Integration examples are unchanged but for their times; Equation's "Nested radicals" example shows the interval (0, 1/2) its Rust engine gives today instead of (0, 13/16) (owner: "Take the whole regenerated file").
- **Checks on the final code:** `tsc -b`; the full `npm run lint`; the 17 static validators; the unit suite (219 files, 1,417 tests); the UI suite (47 files, 292 passed, 4 skipped); the production build; Playwright on `new-integration`, `new-integration-exponential`, `new-integration-stages`, `canonical-current-persistence` and `history-persistence-parity` (17 passed, the version-2 refusal among them). All pass.
- **Left as history:** the dated specs, audits, checklists and handoffs that name the removed paths, and the Rust doc comments naming the removed tools (owner: "One note, keep comments").
