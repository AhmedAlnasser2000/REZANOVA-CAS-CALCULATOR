# Verification summary — GRAPH-E0

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## Stage 1 (`backend`): the harness, and our own numbers

| Check | Result |
| --- | --- |
| `npm run test:graph-bench-unit` | 12 tests pass |
| Mutation checks on `summary.mjs` (7 planted wrong versions, one at a time) | each makes a test fail: a draw filed under the next frame; the window's ends not counted as waits; repeats of a value counted as changes; a picture filed under the earliest change with its value; pictures before a change counted for it; the pixel row read upside down; failed runs entering the medians |
| The full measurement: 22 cases, 5 repeats, at full speed and slowed four times, in a visible window | 220 runs, none failed, no page error; tables in `s1-results.md` |
| The graphics card the runs used | `ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2)` |
| Repeatability | two earlier single runs (one headless, one visible) of four cases fall inside the five-repeat ranges |
| The freeze during a drag, checked a second way | a throwaway script read the shown value and the drawn line's row directly from the page during a drag: the line stayed behind the value until the pointer paused |
| `npx eslint tools/graph-bench` | clean |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, clean, within caps, pass |

Not run: any unit, UI or canary suite of the app. Nothing under `src/` changed.
