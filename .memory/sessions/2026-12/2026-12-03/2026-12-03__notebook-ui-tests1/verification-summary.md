# Verification summary — NOTEBOOK-UI-TESTS1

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

| Check | Result |
| --- | --- |
| The two failing files (`NotebookPage.ui.test.tsx`, `NotebookWorkbench.ui.test.tsx`) | before: 8 failed, 23 passed, 4 skipped; after: 31 passed, 4 skipped |
| `npm run test:ui` (2 workers; full suite, because the setup change is shared) | 71/71 files, 386 passed, 4 skipped (CI on `main`: 2 files failed) |
| Notebook unit tests (`src/app/shell/notebook`, `src/lib/notebook`) | 41 files, 192 passed (with the extension's 4) |
| `NotebookHistorySelectionExtension.test.ts` | fails without the extension (2 of 4), passes with it; expected selections match plain `prosemirror-history` 1.5.1 |
| Notebook browser specs (Chromium, 10 files, 31 tests incl. the 2 new) | first run 30 passed, 1 failed (`notebook-pdf-publication.spec.ts:87`, the starting page number); that spec then passed 3/3 alone and the full set 31/31 on a second run. Not reproduced; its flow (a toolbar field) involves no undo or redo |
| `npm run build` (`tsc -b`, Vite) | pass |
| ESLint on the changed files, `test:file-sizes`, `git diff --check`, memory validator | pass |
| Chromium probes (throwaway) | container insertion order (1.44 and 1.42.9), test 860's and test 319's flows including the second label click: all correct for users |
