# GUIDE7 · verification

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
| Guide unit tests (`npx vitest run src/lib/guide`) | 89 passed |
| Complex status (`graph-complex-status.test.ts`) | 5 passed |
| UI tests touched (Settings steppers, Notebook library and recovery, editor crash, Explain, Math Field Tools, inspector) | passed, by name where Notebook's suites are restricted |
| CI's browser step locally (history parity + six Guide specs) | 76 passed in 3.4 minutes at `cd7eeb50`, and 76 passed in 3.2 minutes on the closing tree |
| Affected browser tests after the review fixes | branch-cut test and six examples passed |
| Static gates, one by one | 21 passed (the graph-kernel corpus after regenerating its test-file count, 71 → 72) |
| Mutations | census (2), scan (3), Explain sites (6), examples (3), review wording (5), status (2): each caught |

Not verified here: a physical phone, WebKit, the desktop app, CI on GitHub (runs on the pull request).
