# Verification summary — OLD-CODE-REMOVAL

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

## G0

- **Read-only:** the map was built by a scratch tool on `316bb728`; nothing in the tree changed.
- **Records:** `npm run test:memory-protocol` passes.

## G1

- **Static:** `tsc -b` clean; ESLint 0 errors (one existing Graphing warning); `npm run build` passes.
- **Unit lane** (`vitest run`): 317 files pass, 2,607 tests. The two failures are `NotebookHistorySelectionExtension.test.ts`'s "leaves the history choice alone…" and "differs from plain ProseMirror history…", which fail the same way on the base commit `316bb728` (checked in a detached worktree).
- **UI lane** (`vitest.ui.config.ts`): 50 files, 276 passed, 4 skipped (Notebook's existing skips).
- **CI static gates:** all 18 pass, as do the gate scripts outside CI (`test:result-intent`, `test:result-contract`, `test:feature-probes`, `test:workspace-freshness`, `test:workspace-runtime-contracts`, `test:display-contracts`, `test:graph-workspace-runtime`, `test:app-runtime-contracts`, `test:app-state-contracts`).
- **Browser (Chromium, 18 specs pass):** the workspace canaries, `history-persistence-parity`, `guide-capability-evidence`, `new-integration`, `new-equation` and `canonical-current-persistence`.
- **Older saved data (scratch Playwright script on the built app):** a saved state with old Calculus's memory, the Guide mode and a stored variable loads on one Equation tab, with no notice and no console errors. The next save writes the memory with the mode `calculate`, no variables, answer `0` and an empty session.

## G2

- **Map** (scratch `reach.mjs`, the base commit against the tree): no file that was reachable from the app at `316bb728` is left on disk unreachable, except `print-hygiene.ts`, which the golden ratchet's tool uses. Files reachable from the app: 1,248 at the base, 856 now.
- **Static:** `tsc -b` clean; ESLint 0 errors (the existing Graphing warning); the build passes.
- **Unit lane:** 270 files pass, 2,327 tests; the same two Notebook Undo/Redo failures as on the base commit.
- **UI lane:** 46 files, 264 passed, 4 skipped (Notebook's existing skips).
- **CI static gates:** all 18 pass, as do the other gate scripts.
- **Browser (Chromium, 50 pass):** the workspace canaries, `history-persistence-parity`, `guide-capability-evidence`, `new-integration`, `new-equation`, `canonical-current-persistence`, `graphing-ui1` and `notebook-ribbon-tabs`.
- **Stylesheets:** screenshots of Equation, the Menu, Guide, History, Settings, Notebook, Graphing and New Integration match the base commit pixel for pixel (one antialiased pixel on Notebook). The Settings page's brand overlapping its last navigation entry at 1366×860 is the same on the base.

## G3

- **Map** (scratch `reach.mjs`): files reachable from the app 846 (856 after G2). The 16 files nothing reaches were all unreached before this milestone (Integration's measurement scripts, Equation's spike kernels, `lessons.ts`, `rational-primitive-v5.ts`, an overlay stylesheet); none is newly dead.
- **Static:** `tsc` clean; ESLint 0 errors (the existing Graphing warning); the build passes.
- **Unit lane:** 265 files pass, 2,278 tests; the same two Notebook Undo/Redo failures as on the base commit.
- **UI lane:** 46 files, 262 passed, 4 skipped (Notebook's existing skips).
- **Static gates:** all pass; `test:startup-closure` no longer exists (retired in G1).
- **Older saved data:** unit tests cover an old Calculus History row dropped on load and counted for the notice, the retired quick-notation field dropped from saved settings and replay snapshots, and an unknown saved mode at desktop boot.
- **Browser (Chromium, 50 pass):** the workspace canaries, `history-persistence-parity`, the new `guide-page`, `new-integration`, `new-equation`, `canonical-current-persistence`, `graphing-ui1` and `notebook-ribbon-tabs`.

## G4

- **Map:** files reachable from the app 846, unchanged from G3; nothing newly dead.
- **Static:** `tsc -b` clean; ESLint 0 errors (the existing Graphing warning); the build passes. (G3's records say `tsc`: it ran inside `npm run build`, whose first step is `tsc -b`; the root `tsc --noEmit -p .` checks no files, because the root config only lists project references.)
- **Unit lane:** 264 files pass, 2,274 tests; the same two Notebook Undo/Redo failures as on the base commit.
- **UI lane:** 46 files, 262 passed, 4 skipped.
- **Static gates:** all pass, with `test:calculus-limits-corpus`.
- **Desktop crate** (`npm run test:desktop-rust`): 78 tests pass, with a new one loading an older state file that names old Calculus and carries stored variables. The command-thread check's floor is 40 commands now (41 left after the shell's 11 went).
- **Rust core suite** (`npm run test:rust-core`): passes.
- **Older saved data (scratch Playwright script on the built app):** a browser state whose saved mode is `calculus`, with a stored variable and old Calculus's calculator memory, loads on one Equation tab with no notice and no console errors; the next save writes no `currentMode` or `variableMemory`, and the memory with mode `calculate`, no variables, answer `0` and an empty session.
- **Browser (Chromium, 50 pass):** the workspace canaries, `history-persistence-parity`, `guide-page`, `new-integration`, `new-equation`, `canonical-current-persistence`, `graphing-ui1` and `notebook-ribbon-tabs`.
