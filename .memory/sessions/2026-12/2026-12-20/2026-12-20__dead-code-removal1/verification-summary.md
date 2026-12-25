# DEAD-CODE-REMOVAL1 verification · 2026-12-20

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

## backend
- **G0:** the sweep (scratch `.task_tmp/dead-code-removal1/sweep.mjs`) on main `613476ee5`: 1,203 files in the graph,
  597 `src/` files reached by the app; every dead name searched for by text in the repository (none named elsewhere).
- **G1:** `tsc -b` passes; ESLint on every changed file is clean; `npm run test:affected`: unit 144 files, 1,056 tests,
  UI 44 files, 287 passed and 4 skipped; `npm run test:printer-migration` (6 tests, baseline pass after its accepted
  update), `test:compartments-boundaries`, `test:result-contract`, `test:mathjson-coverage`, `test:file-sizes`,
  `test:license-headers` pass. The sweep after G1: no unreachable file, no dead name but the kept toolbar.

- **G2:** `tsc -b` passes; ESLint on the changed files is clean; `vitest related` on the 33 changed source files:
  unit 83 files, 653 tests, UI 43 files, 277 passed and 4 skipped; `test:ooe-boundaries`, `test:surface-protocol`,
  `test:compartments-boundaries`, `test:file-sizes` pass. The sweep after G2: no unreachable file, no dead name but the
  kept toolbar.

- **G3:** `tsc -b` passes; ESLint clean; `vitest related` on the changed source files: unit 183 files, 1,293 tests; UI
  first 49 of 50 files (the Notebook page test failed in its full file, every run, and passed alone); the cause
  bisected to timing (no single file; any of several type-only reverts passed it), explained by the page-number box's
  mount-only state; after the test's one-change fix: the Notebook page file 3 of 3 runs, the UI set 50 files, 319
  passed and 4 skipped. `test:ooe-boundaries`, `test:surface-protocol`, `test:compartments-boundaries`,
  `test:printer-migration`, `test:result-contract`, `test:mathjson-coverage`, `test:file-sizes` pass. Main's own CI on
  `613476ee5` (run 50544172757): every job a success, `rust-core` in 28 min 04 s.

- **G4:** `npm uninstall --package-lock-only --ignore-scripts decimal.js @typescript-eslint/eslint-plugin`; the lock
  diff is the two root entries; `npm ls --package-lock-only` resolves `decimal.js` under Compute Engine and jsdom and the
  plugin under `typescript-eslint`; `test:ci-gate-alignment` 64 pass; ESLint loads and passes.

- **G5:** `node --test tools/validate-dead-code.test.mjs` 5 pass; `node tools/validate-dead-code.mjs`: 1,200 files,
  none dead outside the allow-list; 6 planted faults on the real tree caught, each restored; `tsc -b` passes;
  ESLint clean; `test:ci-gate-alignment` 64 pass (after the release workflow's step); `test:license-headers` 2,092
  files valid (after restoring 3 headers lost in G2–G3 and deleting 2 emptied files); `test:codex-agent-workflow`
  17 pass; zizmor offline: no findings.

- **G6** (2026-12-20, recorded 2026-12-23 by claude / claude-opus-5-6 / opus-5.6): on `e30d7f85e`, 35 of 36 `test:gate`
  steps pass (unit 226 files, 1,474 tests; UI 61 files, 446 passed and 4 skipped; lint; the desktop crate) and the
  production build passes; Playwright 232 pass, 2 fail, both Graphing's and on this machine only. The pull request's CI
  (run 50548841320) and main's (50548875006): every job a success.

## Not checked yet
- Nothing for this milestone.
