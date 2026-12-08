# Verification summary — GRAPH-MOTION1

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

## M1 (`ui`): the live lane and the dragged slider

| Check | Result |
| --- | --- |
| `npx vitest run src/app/graphing src/lib/graphing/contracts src/lib/graphing/renderers` | 166 tests pass, among them the lane (15), the slider grid (7), the stored slider's two versions and the document's slider updates |
| Planted faults, one at a time, in `slider-grid.ts`, `graph-live-lane.ts`, `summarizeMotionWaits`, the slider's contract and `updateGraphParameterItem` | 30 planted, each makes a test fail. A first round of 27 found three that no test caught (a rounded logarithm at a grid boundary, the last whole step after a rounded division, a value waiting when the lane is blocked); tests were added for them |
| `e2e/graphing-motion1.spec.ts` | 5 pass on the final code: a drag is drawn live and saved once at release with one undo step; a new slider is continuous with an exact readout and a typed step makes it snap; an arrow key moves one grid step; markers hide and return; a GPU-drawn graph follows the live value without the document changing |
| Every Graphing browser spec (`e2e/graphing*`, `e2e/canonical-current-graph.spec.ts`), run before the moving quality changed | 128 pass, 3 fail |
| The 3 failures on untouched `main` (`4ae39a6f`, built and run the same way) | the same 3 fail there: `graphing-minimum-visible.spec.ts:71` (MathLive selection colour), `graphing-ui1.spec.ts:298` (New Equation's Example picker), `graphing-performance.spec.ts:87` (editor feedback 95.9 ms on `main`, over its budget). Not changed here |
| The full measurement on the final code: 11 drag scenarios, 5 repeats, full speed and slowed four times, ours and Equation.io in one run | 220 runs, none failed, no page error; tables in `m1-results.md` |
| The recorder against known rates (`--capture-check`) | whole page 59.2 of 59.9 changes a second; still page 0; thin moving line 59.5 of 59.9 |
| The reported pauses of 117 to 267 ms in the first smoke runs | real screenshots taken inside such a "pause" were all different; with a steady change on the page the recorder delivered 181 of 181 frames |
| The quality of the moving picture | for one held value, the fine picture's points lie within 0.4 pixel of the quick picture's line on `sin(ax)`, `tan(ax)`, a cubic and a polar rose, and up to 99 pixels on `sin(10ax)` (81 points); at the settled quality, within 0.9 pixel |
| Where a slowed drag loses a frame | a timeline trace and a with/without comparison: the expression editor's work on losing focus at pointer-down (4 of 5 drags with the editor focused, 0 of 5 without) |
| Why the app re-rendered during a drag | a sampling profile of an unminified build: `useWorkspaceTabsRuntime` sets state on every job-list change; after the change in `GraphWorkspacePageHost` script per slowed frame fell from 5.1 to 2.1 ms |
| Short check of the final build before the full run | one slowed repeat of the eleven scenarios: 58.6 to 59.3 screen changes a second, no error |
| `npx tsc --noEmit -p tsconfig.app.json`, `-p e2e/tsconfig.json` | clean |
| `npx eslint` on `src/app/graphing`, the contracts, the SVG renderer, the new spec, `tools/graph-bench` | no error; one warning in `useGraphWorkspaceController.ts` (`retiredResultsRef` in an effect cleanup) that is on `main` too |
| `npx stylelint src/styles/app/graphing.css` | clean |
| `npm run test:graph-bench-unit` | 14 tests pass |
| `npm run test:graph-contracts` | pass; boundary check passes for 112 production files |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, clean, within caps, pass |
| After the runs | preview servers stopped; ports 4173, 4177, 4183 and 4184 closed |

Not verified: frame timing in WebKitGTK, where the app runs; that Chrome's slowdown reaches the sampling worker; the cause of the piecewise scenario's late first picture in an earlier run; the tab's "running" marker on a curve whose job outlasts a frame.

Not run: the full unit, UI and canary suites of the app (the pull request's CI runs them); the Graphing browser specs other than the five motion tests after the moving quality changed.

The user tries each `ui` gate in the app. For M1: open a Graph, type `a = 1` and `y = sin(ax)`, drag the slider (the curve follows without pauses, the readout is the exact value, roots and turning-point markers hide while moving and return at release); undo once (the whole drag is undone); type `0.5` in Step (the slider snaps), clear it (continuous again); focus the slider and press an arrow key (one step, saved when the key is released); type `x^2 + y^2 = a^2` and drag (the circle follows).
