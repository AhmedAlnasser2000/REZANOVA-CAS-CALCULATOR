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

## M2 (`ui`): Play

| Check | Result |
| --- | --- |
| `npx vitest run src/app/graphing src/lib/graphing/contracts src/lib/graphing/renderers` | 190 tests pass, among them the play functions (12), the play clock (9), the lane (17), the stored play choice and its document update |
| Planted faults, one at a time, in `slider-play.ts`, `graph-play-clock.ts`, the lane's `flush`, the contract and the document update | 30 planted, each makes a test fail. A first round of 31 found three not caught: the sweep time (a test now pins five seconds), an empty range under repeat (tested now), and a line in the clock that turned out to be redundant and was removed |
| `e2e/graphing-motion1.spec.ts` | 11 pass: the five of M1 and six of Play (it glides on nearly every frame and a pause saves an exact value in one undo step; play once stops by itself at the maximum; repeat jumps back and the chosen mode and speed are kept; play indefinitely carries the maximum and one undo restores value and range; a typed step leaves only step values; a grabbed knob follows the hand and Play carries on) |
| Every Graphing browser spec on the final code | 134 pass, 3 fail: the same three that fail on untouched `main` (`graphing-minimum-visible.spec.ts:71`, `graphing-ui1.spec.ts:298`, `graphing-performance.spec.ts:87`) |
| Short check before the full run | one repeat of the eleven play scenarios at each speed: 59.0 to 59.9 screen changes a second, one-frame waits |
| The full measurement: 11 play scenarios, 5 repeats, full speed and slowed four times, ours and Equation.io in one run | 220 runs, none failed, no page error; tables in `m2-results.md` |
| The control and the menu, looked at in a real browser | screenshots of the resting control, the open menu, the playing control and the paused one; the knob moved on 428 of 479 frames watched and a pause landed on a value equal in the readout, the knob and the Value field |
| `npx tsc --noEmit -p tsconfig.app.json`, `-p e2e/tsconfig.json`; `npx eslint` on the touched folders; `npx stylelint src/styles/app/graphing.css` | clean (the one lint warning in `useGraphWorkspaceController.ts` is on `main` too) |
| `npm run test:graph-contracts`, `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, pass, clean, within caps, pass |

Not verified: frame timing in WebKitGTK; the cause of Equation.io's 100 to 133 ms waits on its piecewise scenario; Play with the system's reduced-motion setting on in a real browser (the button is disabled by the same code as before).

The user tries it in the app. For M2: type `a = 1` and `y = sin(ax)`; press Play (the knob glides and turns at both ends; the readout and the Value field follow); press Pause (the value is exact; one Undo returns to 1); open the button beside Play and choose Once and 4× (Play stops by itself at the maximum); choose Indefinitely (the maximum follows; a pause keeps the grown range, one Undo restores it); type `1` in Step and play (only whole values); while it plays, drag the knob and let go (Play carries on from there).

## M3 (`ui`): the finished picture, and typing

| Check | Result |
| --- | --- |
| `npx vitest run src/app/graphing src/lib/graphing` | 519 tests pass, among them the sample queue (4, rewritten), the analysis cut-off report and the limit helper |
| `npx vitest run -c vitest.ui.config.ts src/app/graphing` (the jsdom UI tests) | 48 pass: three new ones (a change is drawn with no wait, the settled quality first and then the polish; a row whose error shows does not hold another row back; the marker search starts at the change and the note appears and goes) and one updated (it counted the two searches as one because the marker search used to start 260 ms later) |
| The same UI tests on the M2 commit | 45 of 45 pass. They had not been run in M1 and M2; those records' "UI tests" was not verified at the time |
| Planted faults, one at a time, in the queue, the controller's two effects, the marker search, the analysis panel, `analyze.ts`, the limit helper and the harness summary | 23 planted, each makes a test fail. One more was equivalent (a condition in the queue that cannot differ). One fault got through at first: the test now edits an existing second row |
| `npm run test:graph-bench-unit` | 15 tests pass |
| Every Graphing browser spec on the final code | 134 pass, 3 fail: the same three that fail on untouched `main` |
| Short runs before the full run | still graphs and four drag scenarios, one repeat at each speed, both tools: no error; they showed the finished picture at 33 to 69 ms in the page |
| What changes on screen after a typed row | a record of the page's changes: the first picture, then the polish and the view's redraw three frames later; for the circle the sampler's first pass at 165 ms and the GPU layer at 160 ms |
| The full measurement: 11 still graphs and 11 drag scenarios, 5 repeats, full speed and slowed four times, ours and Equation.io in one run | 440 runs; none of ours failed; 5 of Equation.io's 110 still-graph runs failed in the harness (the typed row did not take); tables in `m3-results.md` |
| `npx tsc --noEmit -p tsconfig.app.json`, `-p e2e/tsconfig.json`; `npx eslint` on the touched folders; `npx stylelint src/styles/app/graphing.css` | clean (the one lint warning in `useGraphWorkspaceController.ts` is on `main` too) |
| `npm run test:graph-contracts`, `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, pass, clean, within caps, pass |

Not verified: the note in a real browser on a real search that runs out of time (it is tested with a search made to report it); typing key by key, timed; frame timing in WebKitGTK; why typing into Equation.io's editor failed in five runs; the single long waits in one repeat of ours and two of Equation.io's drag runs.

The user tries it in the app. For M3: type `y = x^2`, then change it to `y = x^3`: the curve changes at once and is sharp at once (no half-second before the final picture). Type `y = x^2 +` and pause: the old curve stays for a moment, then the message appears and the curve goes; finish it with `3`: the curve is back at once. Drag a slider and let go: the final picture and the markers are there without the earlier pause. Select a curve: its roots and turning points appear sooner than before.

## M4 (`ui`): pan and zoom on the lane

By the user's rule of 2026-12-09 only the tests of what this gate touches were run; the complete sets run in the pull request's CI.

| Check | Result |
| --- | --- |
| `npx vitest run src/app/graphing` | 133 tests pass, among them the lane (20, with the `still` signal) and the moving view (9, new) |
| `npx vitest run -c vitest.ui.config.ts src/app/graphing` | 51 pass: the viewport's wheel tests rewritten (a zoom ends after a frame with no newer step; one gesture goes as far as the wheel is turned; on a page it ends through the lane), and two new page tests (a wheel zoom's view is not sampled twice; a pan's final view is sampled in full) |
| Planted faults, one at a time, in the lane, the motion's view, the viewport's wheel, the controller's first-picture rule, the page's hint and the harness cases | 27 planted, each makes a test fail. Two got through at first (a view left held after its end; a pan ended by the wheel's rule) and led to two more tests |
| `npm run test:graph-bench-unit` | 16 tests pass |
| Browser specs that pan, zoom, type or use rows (`graphing-motion1`, `-perf1`, `-gpu-real-fields`, `-gpu-complex`, `-gpu-loci`, `-fix2`, `-sampler-correctness`, `-consistency`, `-minimum-visible`, `-piecewise`, `-piecewise2`) | 69 pass, 1 fails: `graphing-minimum-visible.spec.ts:71`, which fails on `main` too |
| `e2e/graphing-performance.spec.ts:87` | fails, as on `main`, for typing feedback (92 to 99 ms); with this gate it also reports a 95th-percentile frame time of 33.4 ms (budget 24 ms) and in two of three runs one task of 51 to 58 ms (budget 50 ms). Cause and the user's decision are in `m4-results.md` |
| The same zoom by notches on the real graphics card | at most one late frame in 110 when slowed four times, none at full speed; none on the M3 commit |
| What the long tasks were | a profile and a timeline trace: the re-render of every expression row on each saved change, a second sampling and drawing of the view the lane had just drawn, and the GPU fields' full-resolution redraw at each rest |
| Today's pan and zoom before the change | one repeat of the 22 cases in both tools: the "before" column of `m4-results.md` |
| The full measurement: 22 cases, 5 repeats, full speed and slowed four times, ours and Equation.io in one run | 440 runs, none failed; tables in `m4-results.md` |
| `npx tsc --noEmit -p tsconfig.app.json`; `npx eslint` on `src/app/graphing` and `tools/graph-bench` | clean (the one lint warning in `useGraphWorkspaceController.ts` is on `main` too) |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, clean, within caps, pass |

Not run, by that rule: the old engine's unit suites, the engine-behaviour browser specs (`graphing-engine1`, `-ptx*`, `-complex-loci`, `-gpu-parity`, `-equal-axes`, `-gpu-surfaces`, `-gpu-diagnostics`), `graphing-ui1` and `canonical-current-graph`.

Not verified: zooming by notches on a real weak graphics card (only software graphics and the real card were measured); the complex pane's zoom end in a test of its own (it is covered by its browser spec and by the measurement); frame timing in WebKitGTK.

The user tries it in the app. For M4: drag the graph of `y = sin(10x)`: the curve stays right while it moves and fills in at the edges at once. Scroll the wheel: the picture is sharp and the markers are there as soon as you stop, with no pause. Keep scrolling in one long motion: it zooms as far as you turn. Do the same in the complex pane with `f(z) = z^2`.

## M5 (`backend`): the close

| Check | Result |
| --- | --- |
| Every Graphing browser spec, once, on the final code (`e2e/graphing*`, `e2e/canonical-current-graph.spec.ts`; the pull request's CI runs only the history and guide specs) | 134 pass, 3 fail: the three that fail on `main` (`graphing-minimum-visible.spec.ts:71`, `graphing-ui1.spec.ts:298`, `graphing-performance.spec.ts:87`; the last also reports frame pacing since M4, see `m4-results.md`) |
| One browser test added at the close, for a rule of M2 that had none: a slider playing when its page is left lands, is saved, and is not playing on return | passes; `e2e/graphing-motion1.spec.ts` now has 12 tests |
| The documents against the code | the waits listed as removed in `graphing-motion-rules.md` are absent from the source (`PREVIEW_DELAY_MS`, `SETTLED_DELAY_MS`, `POLISH_DELAY_MS`, `VIEWPORT_SETTLED_DELAY_MS`, `GESTURE_LANE_INTERVAL_MS`, `WHEEL_SETTLE_MS`, the 240 and 260 ms starts, Play's 80 ms tick); the waits listed as kept are present with the stated values |
| `npx tsc --noEmit -p e2e/tsconfig.json`; `npx eslint e2e/graphing-motion1.spec.ts` | clean |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, clean, within caps, pass |

Not run locally: the complete unit, UI and canary suites; the pull request's CI runs them.

Not verified: K1's frame interface is a specification; nothing of it is built or measured.
