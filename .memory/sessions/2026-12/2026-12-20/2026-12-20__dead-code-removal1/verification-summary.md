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

## Not checked yet
- The full static gate list, the production build, the golden tests and Playwright: once, on the final code (G6).
