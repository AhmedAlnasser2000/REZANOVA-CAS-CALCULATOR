# GRAPH-MOTION1, M1 results: the dragged slider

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

## How it was measured

- `tools/graph-bench`, suite `sliders`, the eleven drag scenarios; a 3-second sweep of the slider with one pointer move about every 16 ms; five repeats; medians, with the range in brackets where the repeats differ.
- Real Chrome 158 without a window, on the built app (`vite preview`), graphics card `ANGLE (NVIDIA GeForce RTX 5070 Ti, OpenGL ES 3.2)`. The app itself runs on WebKitGTK; frame timing there is not verified.
- Ours and Equation.io (the registered mirror's built client) in one run on the gate's final code, 2026-12-08: ours slowed, Equation.io slowed, ours at full speed, Equation.io at full speed. 220 runs, none failed. "Slowed" is Chrome's four-times processor slowdown.
- The bar (user, 2026-12-08): on every scenario and at both speeds, at least as good as Equation.io in the same run on three figures: screen changes a second, the time from the first move to the first new picture, and the longest wait while moving.
- The three figures come from a recording of the screen (a frame counts when its content differs from the one before). The recorder is checked by `--capture-check`: 59.2 changes counted of 59.9 made by a whole-page test, 0 on a still page, 59.5 of 59.9 on a thin moving line.

## Before and after, ours (full speed)

| | GRAPH-E0 stage 2 | M1 |
| --- | --- | --- |
| Screen changes a second, the seven sampled curves | 1 or less | 59.0 to 59.3 |
| Screen changes a second, the four GPU-drawn graphs | 21 to 25 | 59.3 to 59.4 |
| Longest wait while moving | up to the whole 3-second drag | one frame (16.7 ms) on all eleven |
| Values of `y = a` that were drawn | 3% | all |

## Ours beside Equation.io

### Full speed

| Scenario | Screen changes a second: ours | Equation.io | First move to first picture (ms): ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Values a second: ours | Equation.io |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| level | 59.1 (59–59.1) | 59 (59–59.5) | 46 (45.4–46.7) | 45.2 (28.8–46.2) | 16.7 | 16.7 | 59.4 (59.3–59.8) | 59.6 (59.3–59.8) |
| sine | 59.1 (58.9–59.1) | 59 (58.9–59.4) | 45.2 (44.7–46.7) | 45.4 (29.3–45.7) | 16.7 | 16.7 | 59.4 (59.2–59.4) | 59.5 (59.4–59.7) |
| family | 59 (58.9–59) | 59.1 (59–59.4) | 45.3 (44.9–46.3) | 44 (28.9–45.3) | 16.7 | 16.7 | 59.3 (59.2–59.7) | 59.4 (59.3–59.7) |
| roots | 59.3 (59.1–59.4) | 59.2 (59–59.4) | 28.8 (28.3–29.1) | 45.4 (28.1–46.4) | 16.7 | 16.7 | 59.6 (59.4–59.7) | 59.6 (59.4–59.8) |
| piecewise | 59 (58.8–59.1) | 59 (59–59.1) | 46.8 (45.5–46.9) | 46.4 (45.1–46.6) | 16.7 | 16.7 | 59.5 (59.4–59.7) | 59.6 (59.4–59.7) |
| parametric | 59.1 (58.7–59.2) | 59.1 (59–59.4) | 45.8 (44.5–46.5) | 45.1 (29.4–45.5) | 16.7 | 16.7 | 59.4 (59.2–59.5) | 59.5 (59.3–59.7) |
| polar | 59 (58.9–59) | 59.1 (59–59.4) | 45.4 (44.9–45.8) | 45.4 (29.1–46.1) | 16.7 | 16.7 | 59.3 (59.1–59.6) | 59.4 (59.3–59.6) |
| circle | 59.3 (59.2–59.4) | 59.1 (59–59.4) | 27.8 (26–28) | 44.9 (29.1–45.4) | 16.7 | 16.7 | 59.4 (59.3–59.6) | 59.5 (59.4–59.7) |
| implicit-nested-log | 59.3 (59.1–59.4) | 59 (58.9–59.4) | 28.7 (28.4–29.7) | 42.9 (27.6–45.7) | 16.7 | 16.7 | 59.4 (59.1–59.7) | 59.3 (59.2–59.7) |
| inequality | 59.3 (59.2–59.4) | 59.1 (58.9–59.2) | 29.6 (26.1–30.2) | 45.6 (43.6–46) | 16.7 | 16.7 | 59.4 (59.3–59.6) | 59.6 (59.4–59.7) |
| complex | 59.4 (59.2–59.7) | 59.1 (59–59.3) | 28.4 (11.7–29.8) | 45.5 (28.9–46.1) | 16.7 | 16.7 | 59.3 (59.2–59.7) | 59.4 (59.3–59.7) |

| Scenario (ours) | Pictures a second counted in the page | Last picture after the end (ms) | Longest main-thread task over 50 ms |
| --- | --- | --- | --- |
| level | 59.7 (59.6–59.8) | 509 (507–515) | 0 |
| sine | 59.7 (59.6–59.8) | 517 (515–520) | 0 |
| family | 59.6 (59.5–59.7) | 510 (509–512) | 0 |
| roots | 59.6 (59.4–59.7) | 510 (510–513) | 0 |
| piecewise | 59.6 (59.5–59.7) | 510 (508–514) | 0 |
| parametric | 59.7 (59.4–59.9) | 512 (511–517) | 0 |
| polar | 59.6 (59.5–59.7) | 511 (510–517) | 0 |
| circle | 59.6 (59.4–59.7) | 560 (559–574) | 0 |
| implicit-nested-log | 59.6 (59.4–59.7) | 594 (593–609) | 0 |
| inequality | 59.6 (59.5–59.7) | 544 (540–559) | 0 |
| complex | 59.6 (59.5–59.8) | 924 (902–943) | 0 |

### Slowed four times

| Scenario | Screen changes a second: ours | Equation.io | First move to first picture (ms): ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Values a second: ours | Equation.io |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| level | 58.8 (58.8–59) | 59 (58.9–59.1) | 43.8 (41.6–44.7) | 44.1 (43–45.3) | 16.7 (16.7–33.3) | 16.7 | 59.1 (59.1–59.3) | 59.3 (59.3–59.6) |
| sine | 59 (57.7–59.1) | 59.1 (59–59.4) | 44.4 (43.5–45) | 41.3 (27.2–44.5) | 16.7 (16.7–66.7) | 16.7 | 58.9 (57.7–59.2) | 59.4 (59.3–59.8) |
| family | 58.7 (58.6–59.2) | 59.2 (58.8–59.5) | 43.5 (42.1–44.1) | 36.6 (26.1–43) | 16.7 | 16.7 (16.7–33.3) | 59.1 (58.8–59.3) | 59.4 (59.4–59.9) |
| roots | 59.4 (59.1–59.6) | 59.2 (58.9–59.4) | 27.8 (26.5–29.1) | 43.9 (26.7–44.1) | 16.7 | 16.7 | 59 (58.9–59.5) | 59.4 (59.3–59.7) |
| piecewise | 59 (58.4–59.1) | 59 (59–59.5) | 44.9 (44.2–62.5) | 41.1 (27.1–43.5) | 16.7 | 16.7 | 59.1 (58.5–59.3) | 59.3 (59.3–59.5) |
| parametric | 58.9 (58.8–59.2) | 59 (58.9–59.4) | 43.9 (43.8–44.9) | 42.9 (27.6–44.4) | 16.7 (16.7–33.3) | 16.7 | 59.1 (58.9–59.4) | 59.3 (59.3–59.8) |
| polar | 58.9 (58.7–59) | 59 (58.9–59) | 44.3 (43.6–45.1) | 43.9 (43–44.2) | 16.7 | 16.7 | 59.2 (59.1–59.4) | 59.3 (59–59.4) |
| circle | 59.3 (51.2–59.6) | 59.1 (59–59.5) | 27.3 (26.3–28.1) | 42.9 (26.3–44.3) | 16.7 (16.7–66.7) | 16.7 | 59.1 (51.5–59.3) | 59.5 (59.3–59.5) |
| implicit-nested-log | 59.3 (58.8–59.6) | 59.3 (59–59.4) | 27.6 (25.8–28) | 27.1 (26.1–44.6) | 16.7 (16.7–33.3) | 16.7 | 59.2 (58.8–59.3) | 59.4 (59.3–59.4) |
| inequality | 59.1 (58.6–59.3) | 59.1 (58.9–59.4) | 27.7 (25.5–27.9) | 42.9 (26.8–44) | 16.7 (16.7–33.3) | 16.7 | 59.1 (58.6–59.3) | 59.3 (59.3–59.4) |
| complex | 59.3 (59.2–59.8) | 59.2 (58.9–59.4) | 11 (8.5–27.8) | 28.5 (25.8–43.7) | 16.7 | 16.7 (16.7–33.3) | 59.2 (58.9–59.3) | 59.5 (59.3–59.8) |

| Scenario (ours) | Pictures a second counted in the page | Last picture after the end (ms) | Longest main-thread task over 50 ms |
| --- | --- | --- | --- |
| level | 59.4 (59.1–59.8) | 504 (501–504) | 0 |
| sine | 59.2 (58.1–59.5) | 512 (508–517) | 0 |
| family | 59.4 (59.2–59.6) | 506 (494–510) | 0 |
| roots | 59.5 (59.2–59.9) | 504 (499–506) | 0 |
| piecewise | 59.5 (58.9–59.8) | 504 (500–507) | 0 |
| parametric | 59.4 (59.2–59.7) | 508 (504–510) | 0 |
| polar | 59.6 (59.4–59.7) | 505 (502–505) | 0 |
| circle | 59.5 (51.8–59.7) | 557 (555–580) | 0 |
| implicit-nested-log | 59.5 (59.1–59.7) | 590 (587–606) | 0 |
| inequality | 59.6 (59.3–59.7) | 550 (546–551) | 0 |
| complex | 59.5 (59.3–59.6) | 946 (939–950) | 0 |
"Last picture after the end" is the finished picture's fixed waits, which M3 removes.

The sampling worker's job for a moving value, from a separate two-repeat run of the seven sampled scenarios (the full run's column counted the wrong jobs and is left out): 1.6 to 3.2 ms from request to result at full speed, of which 0.2 to 1.9 ms pass between the worker's "started" and its result; 3.8 to 4.2 ms from request to result when slowed.

## Against the bar

- **Screen changes a second:** equal at full speed (59.0 to 59.4 against 59.0 to 59.2). Slowed, ours is 58.7 to 59.4 against 59.0 to 59.3: up to half a change a second lower on the sampled curves.
- **Longest wait while moving:** one frame by the median on all eleven scenarios at both speeds, as Equation.io. Slowed, single repeats were longer on both sides: two frames in some repeats of ours (level, parametric, nested-log, inequality) and of Equation.io (family, complex), and four frames in one repeat each of our sine and circle cases (that circle repeat took 51.5 values a second).
- **First move to first picture:** our GPU-drawn graphs and the roots case 28 to 30 ms; our sampled curves 45 to 47 ms, always the later of two frames. Equation.io lands on either frame (27 to 46 ms across its repeats); its medians in this run were 43 to 46 ms at full speed and 27 to 44 ms slowed. So at full speed ours is the same frame or one earlier by the median. Slowed, the sampled curves are 43.5 to 44.9 ms against 36.6 to 44.1 ms: the same frame on most, with Equation.io's median between the two frames on the family case.

## The causes of what remains

1. **Sampled curves show their picture one frame later than GPU-drawn graphs.** The page learns the pointer's position at the start of a frame and sends it to the sampling worker; the answer returns 1.6 to 3.2 ms later, after that frame has begun painting, so it is shown in the next one. In steady motion a sampled curve therefore trails the hand by one frame more than a GPU-drawn graph. The user's decision (2026-12-08): the worker stays; the requirement goes into K1's frame interface.
2. **Slowed only: a frame can be lost at the start of a drag.** A timeline trace shows the pointer-down moving focus out of the expression editor; the editor's work on losing focus (a `blur` handler of about 4 ms and a frame callback of about 5 ms, as slowed) fills the first frame. With the editor already unfocused none of five drags had a slow first move; with it focused four of five did. The editor is MathLive, which is frozen. During the rest of a slowed drag no frame was late (185 frames, none over 25 ms).
3. **Fewer values a second when slowed** (58.9 to 59.2 against 59.3 to 59.5): the test driver waits for the page to take each pointer move before it sends the next, and our page spends more of a slowed frame on its main thread than Equation.io's (about 6.5 ms of a slowed frame, script 2.1 ms, measured with the quick quality).

## The quality of the moving picture

The quick `preview` quality draws a fast-oscillating curve wrongly: `y = sin(10ax)` at a = 1.93 came out as a zigzag of 81 points, up to 99 pixels from the curve, and was right only 50 ms after the hand stopped. On smooth curves (`sin(ax)`, `tan(ax)`, a cubic, a polar rose) the quick and the fine picture agree within 0.4 pixel. The user decided (2026-12-08) that a moving curve is drawn at the `settled` quality: `y = sin(10ax)` is then within 0.9 pixel of the fine picture while it moves, in about 13 pictures a second. The eleven scenarios keep their figures (the tables above are measured this way).

## What was found and fixed on the way

- **Refinement inside the frame cost values when slowed.** With every quality drawn in the frame of its value, the slowed page took only about 40 of the hand's 59 positions a second on the sampled curves (first formal run). The lane now refines a value only after a whole display frame has passed with nothing newer.
- **Resting when a refinement finished saved on every frame.** The sampler finishes inside one frame, so that rule committed to the document during the drag (a page re-render mid-drag, pauses of 117 to 267 ms in the first smoke runs). Only a definite end commits (user, 2026-12-08).
- **The whole app re-rendered about twice per frame during a drag.** Every sampling job is entered in the shared job list; the tab strip's hook (`src/app/runtime/useWorkspaceTabsRuntime.ts`) sets state on every change of that list, which re-renders the app; `GraphWorkspacePageHost` re-validated the whole stored session on each of those renders, and the page re-rendered under it. Of 330 ms of script in a 3-second drag, about 200 ms was React work and 51 ms the session check. `GraphWorkspacePageHost` now checks a stored session once and re-renders the page only when what it is given has changed, and a live value redraws only the GPU fields instead of the whole view. Script per slowed frame: 5.1 ms before, 2.1 ms after. The shell itself is not changed (shared code).
- **The tab's "running" marker** turns on and off once per frame during a drag (181 times in 3 seconds) but was never on at a frame callback, so it was not painted. A curve whose job outlasts a frame was not tested.
- **The recorder skipped frames.** Chrome's screencast delivers a frame only when its damaged area changes; a thin curve whose damaged area keeps changing size lost frames (up to 267 ms reported as "no change", which real screenshots disproved). The harness now puts an invisible full-window veil on the page that changes on every frame, and `--capture-check` proves the count on three kinds of page.
- **"Longest wait on screen" included the driver's lead-in** before the first move and the rest after the last. Two measures replace it for the bar: first move to first picture, and the longest wait while moving.
- **An earlier formal run (quick quality) showed the piecewise scenario's first picture a frame late in three of five repeats.** In the final run it happened in one slowed repeat of ten. Not explained.

## Outside the eleven scenarios

- Heavy curves move in fewer pictures: `y = sin(10ax)` about 13 a second and `y = sin(50ax)` about 10 a second while dragged, each one correct. One sample of such a curve takes several frames. The lane always shows the newest value and never freezes. This is the TypeScript sampler's speed, which this milestone does not change.
- A Graph tab's menu offers "Stop jobs in this tab" (`COMPUTING_PAGE_TAB_ACTION_POLICY`), against Graphing's rule of no Stop button. It predates this work and is shell code; reported to the user, not changed.

## Limits

- Chrome only; one machine; a steady 3-second sweep.
- The slowdown is Chrome's and was not verified to reach the sampling worker; the worker's time read from the slowed page is not reliable (the page's own slowed thread handles both of the worker's messages late).
- Play is still the old 80 ms tick in this gate (M2 replaces it), and the finished picture still arrives about half a second after the end (M3).
- The full measurement was run four times in this gate where once would have done; from here on short runs find the problems and the full run comes once, at the end (user, 2026-12-08).
