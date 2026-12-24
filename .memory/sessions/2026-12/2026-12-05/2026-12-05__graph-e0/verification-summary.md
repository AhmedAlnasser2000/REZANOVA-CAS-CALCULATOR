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

## Stage 2 (`backend`): the other tools

| Check | Result |
| --- | --- |
| `npm run test:graph-bench-unit` | 13 tests pass |
| Mutation checks on the new screen-change count (3 planted wrong versions, one at a time) | each makes a test fail: the first frame counted as a change; frames compared with the first one, not the one before; frames not put in time order |
| The screen recording against a known rate (`--capture-check`) | 59.5 changes a second counted where the page made 59.8 |
| The screen recording against stage 1's counts on our grapher | agree: a dragged CPU-drawn curve about 1 a second on screen (0.7 pictures counted), the GPU-drawn circle 20.6 a second by both |
| Runs without a visible window against stage 1's visible ones | the same graphics card is named; five of stage 1's cases, rechecked, gave the same rates, with waits within one frame |
| The full measurement, five repeats, full speed and slowed four times | 825 runs: sliders in our grapher, Equation.io and GeoGebra (660), our still graphs (110), Graphest's command-line renderer (55); none failed; 45 are the complex colouring, which GeoGebra and Graphest cannot draw; tables in `s2-results.md` |
| The repeat in flight when the computer slept (GeoGebra `slider-sine-play`, slowed) | its screen recording was empty; the case was run again, five repeats: 5.8 screen changes a second (5.6 to 5.9), as in its four undisturbed repeats |
| Why our play changes the screen more often than the value | a throwaway script recorded the changed elements per frame: about 13 frames a second change something, 6 rewrite the curve's path; the rest mark the scene pending and rewrite the grid and overlays |
| `npm run test:source-mirrors` | valid, 28 mirrors (Graphest added) |
| `npx eslint tools/graph-bench` | clean |
| After the runs | the GeoGebra development server and the preview servers stopped; ports 4177, 4181, 8888 and 9876 closed |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs`, `npm run test:ci-gate-alignment` | pass, clean, within caps, pass |

Not verified: that Chrome's processor slowdown reaches our sampling worker; the cause of the 26 screen changes a second in our `roots` play when slowed (the page's elements changed in 11 frames a second).

Not run: any unit, UI or canary suite of the app. Nothing under `src/` changed.

## Stages 4 to 6 (`backend`; records only): the look, the state mock-ups and the report

By claude / claude-opus-5-6 / opus-5.6 (live), 2026-12-24 and 2026-12-25.

| Check | Result |
| --- | --- |
| The four studies' 40 findings, tried by a separate reviewer | 33 confirmed, 7 in part, none wrong as a whole; the refuted sub-claims are dropped |
| The most serious findings, repeated by hand on the page | confirmed: the clicked root, the walls of `tan x`, the torn half-sphere, the left drag that does nothing, `x^2-4` |
| The colour distance against published values | Petroff's six, eight and ten colours give 20.5, 18.1 and 16.2 |
| The settled colours | closest pair 17.2 on dark and 18.8 on Light, over normal sight and three kinds of colour-blindness; contrast at least 4.5 on Dark and Midnight, 3.1 on Light |
| The mock pages | no script error; every control of the settled-look page pressed and its effect read back; no sideways scroll at 390 px |
| `npm run test:memory-protocol`, `git diff --check`, `node tools/validate-file-sizes.mjs` | pass, clean, within caps |

Not verified: no colour-blind reader and no student has tried the colours, the marks or the words. The measurements are from one computer.

Not run: any unit, UI or canary suite of the app. Nothing under `src/` changed.
