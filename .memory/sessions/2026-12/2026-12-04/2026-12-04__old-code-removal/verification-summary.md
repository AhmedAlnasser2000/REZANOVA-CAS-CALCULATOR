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
