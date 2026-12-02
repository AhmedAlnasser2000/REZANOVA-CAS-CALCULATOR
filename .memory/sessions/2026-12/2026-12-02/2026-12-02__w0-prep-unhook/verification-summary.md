# Verification summary — W0-PREP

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

## Checks

- Static startup closure (own source): 357 → 310 modules, 2,306 → 1,846 KB.
- `npm run build:analyze`: eager JS 3,081.90 → 2,852.76 kB raw (839.48 → 784.80 kB gzip); largest app chunk 885.64 → 656.54 kB; all built JS 7,938 → 6,198 KB; 107 → 67 chunks (the locked workspaces' lazy engines are no longer referenced, so no longer built). The non-CI `test:bundle-size` budget failed before and still fails on eager size; its app-chunk limit now passes.
- `tsc -b` clean; `npm run lint` 0 errors (one pre-existing Graphing warning).
- `npm run test:startup-closure` 7/7; negative check: re-hooking `useCalculusRuntime` fails with the import chain.
- `test:ci-gate-alignment` (19 static gates), `test:file-sizes`, `test:seam-impact-selector` (24/24), memory validator.
- Affected tests only (user rule: never run Integration test files unless touched or affected; none were affected): unit 12 files / 141 tests pass; UI 3 files / 19 tests pass; `AppMain.status` and `AppMain.workspace-tabs` UI 2 files / 7 tests pass. Other affected files are retired from CI and excluded by the configs.
- An earlier full unit run was stopped: before stopping, its only failures were three timeouts in `src/lib/symbolic-engine/integration/core/` (Integration's engine, untouched here; the known `ci-linux` red on `main`).
- Playwright smoke on the built app (chromium): 10/10 — Equation solves x²−5x+6=0 verified exactly; the "+" menu lists the eight locked workspaces disabled with "Unavailable: being rebuilt"; Integration (view only), Graph, Notebook, Guide, Settings and History open; no console errors. Screenshots checked.
