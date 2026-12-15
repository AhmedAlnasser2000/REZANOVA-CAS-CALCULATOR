# INTEGRATION-TS-REMOVAL: removing the TypeScript Integration engine

Date: 2026-12-15. Owner: Claude (Opus 5.5). Status: **planned and started on `claude/integration-ts-removal` (from `main` at `51861952`, tagged `pre-integration-ts-removal`); C0 (PORT4's closure) committed; G0, the dependency map, next.**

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

- **C0, PORT4 closed (records):** the PORT4 spec's status, the roadmap's PORT4 row and a row for this milestone, the current state, decisions and journal.
- **G0, the dependency map (read-only; reported; deletion waits for the go):** reachability by TypeScript's own module resolution (a scratch tool in `.task_tmp/`) from the app and its workers, every test, Playwright's specs, `tools/`, the Vite and Vitest configs and CI. It lists what is deleted, what is kept but edited (with each reason), the tools and CI lanes, the policy and documents, and what must keep working (the page, version-4 files opened and version-2 refused, Notebook and History entries, the golden tests and probes, Rust's tests and the WebAssembly parity, the website's examples).
- **G1, the couplings cut:** `new-integration/types.ts` (the referee's limits), the printer test's fixtures as MathJSON, `website-examples.ts` on Rust and the examples regenerated, the compartments manifest and its validator.
- **G2, the engine:** `core/` (production and tests), the 13 referee modules and their tests.
- **G3, tools and CI:** the referee and generator tools, the integration-heavy and slow-cases lanes with their configs and scripts, the validators updated (CI-gate alignment, compartments, printer registry).
- **G4, records and the report:** AGENTS.md, the roadmap, this spec, the dossier and the current state; the full report, then the commit after the owner's OK.

## 4. Verification

Once on the final code, with fast checks per gate: `tsc`, ESLint on the changed tools, the static validators (file sizes, license headers, memory protocol, CI-gate alignment, compartments, seam impact, printer migration and the rest), New Integration's page-path tests, the printer test, the golden tests and probes, the UI tests and the production build; Playwright on the page (solve, open a version-4 file, refuse a version-2 file, Notebook and History entries); the regenerated website examples diffed; `cargo fmt --check` and clippy for Rust's reworded comments. Rust's vectors and the WebAssembly parity run in the pull request's CI.
