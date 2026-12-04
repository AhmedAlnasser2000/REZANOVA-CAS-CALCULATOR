# Verification summary — TOOLCHAIN1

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

## Checks (Node 24, local)

- **Static checks:**
  - `tsc -b`: clean on TypeScript 6.0.3, with no tsconfig change;
  - `npm run lint` (ESLint 10, then stylelint 18): 0 errors and 1 warning, the existing Graphing one; the recorded suppressions apply.
- **CI gates, all passing:**
  - `test:memory-protocol`, `test:codex-agent-workflow`, `test:canonical-result-v2-enforcement`, `test:ci-gate-alignment` (with the lockfile's `devEngines`), `test:seam-impact-selector`;
  - `test:printer-migration`, `test:startup-closure`, `test:detail-segment-migration`, `test:result-intent`, `test:result-contract`, `test:mathjson-coverage`, `test:display-contract-inversion`;
  - `test:clipboard-contract`, `test:feature-probes`, `test:app-identity`, `test:surface-protocol`, `test:pillars`, `test:golden`, `test:print-hygiene`;
  - `test:workspace-freshness`, `test:source-mirrors`, `test:area-studies`, `test:ooe-boundaries`, `test:compartments-boundaries`, `test:file-sizes`, `test:mathfield-placeholders`;
  - `test:canary-registry`, `test:runtime-probes`, `test:history-replay`, `test:rust-core`.

  The five ratchets that use the TypeScript API run on TypeScript 6.
- **Unit (Vitest 5):** 320 files, 2,574 tests, the same counts as before. Integration's folders were excluded locally (user rule: never wait for Integration's lanes); CI runs them.
- **UI (Vitest 5, Vite 8 and plugin-react 6):** 70 files, 377 tests and 4 skipped.
- **Build (Vite 8):** passes.
- **Desktop on the pinned Rust 1.100.1:**
  - `cargo check`: clean, with no new warnings;
  - `cargo test --lib`: 80 passed;
  - `clipboard_linux` under `xvfb-run`: passed.

## Bundle (`tools/report-bundle-size.mjs`)

| | Vite 7 (before) | Vite 8 (after) |
| --- | --- | --- |
| Eager JS | 2,742.87 kB raw, 762.58 kB gzip | 2,733.49 kB raw, 756.27 kB gzip |
| Page chunks | 51 | 72 (Rolldown splits shared code more finely) |
| Largest page chunk | 552.39 kB (index) | 562.69 kB (three.js, lazy) |
| Web-worker bundles | not in the manifest | 5, 7,038 kB, reported apart |

## Browser checks (Chromium 158 from the container, through a local wrapper config; CI uses Playwright 1.65's own Chromium 159)

- **The first build crashed at startup:** `Cannot read properties of undefined (reading 'whatItIs')`.
  - The cause: `includeDependenciesRecursively: false` without `strictExecutionOrder`.
  - Unit and UI tests had all passed. The fix went into commit 3 before any push.
- **The 43 kept-page specs pass on the fixed build:** `canonical-current-graph`, `canonical-current-persistence`, `graphing-ui1`, `guide-capability-evidence`, `history-persistence-parity`, `new-equation` and the canaries.
- **The G1 page-opening script**, which opens every page (New Equation, Graph, Guide, Notebook, Settings, History, New Integration), reports:
  - no page errors;
  - Ctrl+K working on every page and from a focused math field;
  - an old saved state loading.
- **Not run:** the Notebook and Integration specs (user rules).
