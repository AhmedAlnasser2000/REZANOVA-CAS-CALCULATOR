# Verification summary — G1 STRIP1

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
  - `tsc -b`: clean;
  - `eslint .`: 0 errors; 1 warning, the existing Graphing one in `useGraphWorkspaceController.ts`.
- **CI gates, all passing:**
  - `test:memory-protocol`, `test:codex-agent-workflow`, `test:canonical-result-v2-enforcement`, `test:ci-gate-alignment`, `test:seam-impact-selector`;
  - `test:printer-migration`, `test:startup-closure`, `test:detail-segment-migration`, `test:result-intent`, `test:result-contract`, `test:mathjson-coverage`, `test:display-contract-inversion`;
  - `test:clipboard-contract`, `test:feature-probes`, `test:app-identity`, `test:surface-protocol`, `test:pillars`, `test:golden`, `test:print-hygiene`;
  - `test:workspace-freshness`, `test:source-mirrors`, `test:area-studies`, `test:ooe-boundaries`, `test:compartments-boundaries`, `test:file-sizes`, `test:mathfield-placeholders`;
  - `test:canary-registry`, `test:runtime-probes`, `test:history-replay`, `test:workspace-runtime-contracts`.
- **The V2 enforcement baseline:** checked against `main`'s with `compareEnforcementBaselines`, with no errors.
- **Unit (`vitest run`, CI options):** 320 files, 2,574 tests, after fixing three stale assertions. Integration's core and New Integration folders were excluded (untouched).
- **UI (`vitest.ui.config.ts`):** 70 files, 381 tests, after deleting two tests of removed behaviour (Matrix title de-duplication, the Statistics result view).
- **Desktop:**
  - `cargo check` in `src-tauri`: clean;
  - `cargo test --lib`: 80 passed;
  - `clipboard_linux` under `xvfb-run`: passed.
- **Build:** `npm run build` passes.
- **Reachability** (import graph from `src/main.tsx` with the workers): 1,561 → 1,249 product files, no new orphans. The one new test-only file is `src/lib/kernel/runtime-hosts.ts`, reached only by the already test-only `kernel/capabilities.ts` (handed off).

## Bundle (`tools/report-bundle-size.mjs`; before is `main` `e08ca863`)

| | Before | After |
| --- | --- | --- |
| JS chunks | 67 | 51 |
| Eager JS | 2,858.19 kB raw, 787.09 kB gzip | 2,742.87 kB raw, 762.58 kB gzip |
| Largest app chunk | 656.54 kB | 552.39 kB |
| All JS in `dist/assets` | 13,527,565 bytes (72 files) | 12,680,648 bytes (56 files) |

The 563.88 kB `vendor-statistics-charts` chunk is gone.

## Browser checks (Chromium, preview build)

- **Evidence script, before and after** (screenshots in the session scratchpad, not committed):
  - the Menu lists the 7 pages and the 8 greyed entries, as before;
  - every page opens, and Ctrl+K opens the Menu from each;
  - Ctrl+K inside New Equation's focused math field opens the Menu, focuses its first item, and the arrows move;
  - Escape closes the Menu and returns focus to its button;
  - Escape, F1, F2, F5, F6, Enter and ArrowDown on a page change nothing;
  - New Equation solves and verifies x² − 5x + 6 = 0;
  - Settings shows no angle, complex, answer-mode, auto-switch or domain control;
  - a saved state with `currentMode: 'calculate'` and the five removed settings loads to New Equation with no page error, and the next write drops those fields;
  - Ctrl+, , Ctrl+G and Graphing behave identically before and after.
- **Playwright specs:** 43 passed, with the container's preinstalled Chromium through a local wrapper config (not committed). Specs run:
  - `canonical-current-graph`, `canonical-current-persistence`, `graphing-ui1`;
  - `guide-capability-evidence`, `history-persistence-parity`, `new-equation`;
  - the workspace canaries (New Equation's two).
- **Not run, by rule:** the Notebook and Integration specs (untouched).
