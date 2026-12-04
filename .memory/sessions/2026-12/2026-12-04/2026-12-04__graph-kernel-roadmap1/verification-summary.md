# Verification summary — GRAPH-KERNEL-ROADMAP1 and the 2026-12-04 functionality check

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

## Did DEPS-SECURITY1 and NOTEBOOK-UI-TESTS1 break anything? (`backend` and `ui` evidence, 2026-12-04)

The user's main concern after the process audit. Run on the code of `main` `9c36d2e4`, which carries both milestones; `e08ca863` added records only. Logs are in the ignored `.task_tmp/verify-functionality1/`.

| Check | Result |
| --- | --- |
| CI on `main` `9c36d2e4` | green: full unit and UI suites, workspace canaries, `rust-core`, the desktop crate's tests, website |
| Whole browser suite, Chromium (`npx playwright test --project=chromium`; 172 tests, 76 of them never run by CI) | 171 passed, 1 failed (`graphing-performance.spec.ts`, see below) in 8.2 min |
| `graphing-performance.spec.ts` (latency budgets 50 ms and 150 ms under a 4× CPU slowdown), 8 runs each | **already failing before the milestones**: on `51940098`, 7 of 8 failed (editor feedback median 52.2 ms, first preview 181 ms); now 8 of 8 (53.2 ms, 195 ms). The ranges overlap almost fully (49–56 vs 50–57 ms; 124–202 vs 125–210 ms); 8 runs cannot separate a small shift from noise. Not a functional failure; recorded in `open-questions.md` |
| Notebook Undo/Redo selection in real Chromium (throwaway probe) | keyboard select-all → bold → Ctrl+Z → Ctrl+Shift+Z keeps the whole document selected; toolbar: a word's selection (12–17) comes back on Redo after clicking elsewhere; bold states correct |
| Desktop app from current code (`npx tauri build --debug --no-bundle`) | builds; the npm/crate version check passes |
| `npm run test:desktop-smoke` on a throwaway `XDG_DATA_HOME` | passes; the user's real profile is unchanged |
| `npm run test:desktop-rust` | 79 passed |

**Conclusion:** no functional break was found. The one red spec is a performance budget that already failed on this machine before either milestone. The user's manual checklists (`.memory/research/checklists/2026-12/2026-12-04/`) cover what only a person can check: native print/PDF, real exports and paste.

## Records

- `npm run test:memory-protocol` passes after the record corrections.
