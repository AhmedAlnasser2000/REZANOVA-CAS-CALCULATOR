# GUIDE8 · verification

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
| GUIDE8 browser spec (`e2e/guide8.spec.ts`) | 9 passed, twice, after the crash fix (50 s and 48 s) |
| The live graph, repeated tries in Chromium | 1 crash in 8 and 1 in 12 before the fix; 48 of 48 clean after |
| CI's browser step locally (history parity + every Guide spec) | 85 passed (4.2 min); 85 passed (4.3 min) after main's merge |
| Graphing browser specs (motion1, consistency, ui1) | 46 passed after the controller fix |
| Unit tests (Guide, workspaces, Graph app, sampling, OoE) | 355 passed after main's merge |
| UI tests (Graph app, Guide workspace) | 60 passed |
| tsc, lint, main's dead-code check | clean |
| Static gates, one by one | passed, including the graph-kernel corpus after its count (72 → 73) |
| Mutations | fixed view (3), live graph open by default, practice written to storage, picture allowlist (2), tampered picture, sample-results keeper (2 of 4 tests fail with the old behaviour): each caught |
| PR 141 after main's merge | all 17 checks green, no conflict |

Not verified here: a physical phone, WebKit, the desktop app, the owner's read (GUIDE9), CI on GitHub for GUIDE8 (runs on its pull request).
