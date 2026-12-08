# Completion report — GRAPH-MOTION1: the grapher's waits redefined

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

## Authority

Planned with the user on 2026-12-08 after GRAPH-E0 stage 2 ("we will just redefine the timers for the graphs and i am saying this seriously"); the decisions are in `.memory/decisions.md` ("GRAPH-MOTION1, the grapher's waits redefined", and the entries of the same day that follow it). Five gates, M1 to M5, one commit each after its results are reported and approved, one pull request at the end. Route DIRECT; no subagents.

## M1 (`ui`): the live lane and the dragged slider — complete

**Built.**

- `src/app/graphing/motion/graph-live-lane.ts`: the lane, with no timers and no React. The newest values are published once per display frame. Sampled curves: one job in flight, every finished picture drawn, then the newest value sampled. A moving value is sampled at the settled quality (the quick preview draws fast-oscillating curves wrongly), and it is refined to the polish quality only after a whole display frame passes with nothing newer; a newer value stops a refinement. The motion rests only when told to (`rest()`), and only then are the values committed.
- `src/app/graphing/motion/useGraphLiveLane.ts`: one lane per Graphing page; live samples go through the existing worker and `runGraphSampleWithOoe`; pictures go straight to the renderer, not through React state.
- `src/app/graphing/motion/slider-grid.ts`: the values a slider can hold: the finest decimal grid no coarser than one pixel of its track, or a typed step counted from the minimum; the value is the same number as the typed decimal, so the readout is exactly the value.
- `GraphParameterControls.tsx`: a continuous slider on that grid; the Step field is optional and empty by default; pointer release, key release and leaving the slider end the motion; an arrow key moves one grid unit or one typed step.
- The stored slider has a second version in which the step is optional (`GraphParameterSpecV2`, `src/lib/graphing/contracts/`); documents with the first version load unchanged and keep their step.
- Live values reach every drawing: the SVG renderer's overlay (now also regions and points, `setGestureScene`), the real GPU fields, the complex pane and its GPU colouring, 3D surfaces, and pan samples taken during a motion.
- Markers (points of interest, asymptotes, the trace marker) are hidden while a slider moves and return, computed for the new values, where it rests.
- One undo step for a whole drag: the document is saved once, at the rest.
- `GraphWorkspacePageHost.tsx` checks a stored session once, not on every render, and re-renders the page only when what it is given has changed.
- `tools/graph-bench`: a steady recording (an invisible veil that changes every frame), a three-part `--capture-check`, the two measures of the bar (first move to first picture; longest wait while moving), and the sampling job's times read from the page.
- `e2e/graphing-motion1.spec.ts`: five browser tests of the drag, the save at release, the continuous and stepped slider, the arrow keys, the markers and a GPU-drawn graph.

**Result** (tables and causes in `m1-results.md`). On the eleven drag scenarios, at full speed and slowed four times, a dragged slider now changes the screen 58.7 to 59.4 times a second (it was once a second or less on the sampled curves and 21 to 25 on the GPU-drawn graphs), and the longest wait while moving is one frame by the median on every scenario at both speeds. Equation.io, measured in the same run, gives 59.0 to 59.3.

**Against the bar** (equal to Equation.io in the same run on three figures). At full speed ours is equal on all three by the median. Slowed four times ours is up to half a screen change a second lower on the sampled curves, and single repeats lose a frame at the start of a drag while the expression editor loses focus. Sampled curves always show their picture on the later of the two frames Equation.io lands on, because the worker's answer arrives after the frame has begun painting; the user decided that the worker stays and that the requirement goes into K1's frame interface. Causes and tables are in `m1-results.md`.

**Changed from the plan's defaults.**

- "The motion also rests when the newest value's refinement finishes" is dropped: the sampler finishes inside one frame, so that rule saved on every frame of a drag. The user confirmed: only a definite end saves.
- "Refine at once when nothing is waiting" became "refine after a whole frame with nothing newer": refining inside the frame cost a third of the hand's positions when slowed.
- The bar was restated by the user as a same-run comparison with Equation.io on corrected measures, in place of fixed figures.
- The moving picture is the settled quality, not the preview (user decision, after `y = sin(10ax)` was seen drawn as a zigzag while moving). Heavy curves then move in fewer pictures a second: `y = sin(10ax)` about 13, `y = sin(50ax)` about 10.
- The harness was not made to slow the worker separately: a moving job takes 1.6 to 3.2 ms from request to result at full speed, far inside a frame, so it cannot decide the eleven scenarios.

**Left for later gates.** Play is still the old 80 ms tick (M2). The finished picture still waits on its fixed timers, about half a second after the end (M3). Pan and zoom still use their own lane (M4).

**Reported, not changed (not Graphing's code).** The app shell re-renders the whole app on every job start and end; a Graph tab's menu offers "Stop jobs in this tab"; MathLive's work on losing focus costs the first frame of a slowed drag.

## M2 (`ui`): Play — complete

**Built.**

- `src/app/graphing/motion/slider-play.ts`: where a slider is after some time of playing, as a function of elapsed time: back and forth, repeat, once, indefinitely; a speed that scales a five-second sweep; a track that shows only step values when the slider has a typed step, lands on the grid when paused, and carries the maximum along when playing indefinitely.
- `src/app/graphing/motion/graph-play-clock.ts`: one clock for a page's sliders, on display frames and the time between them; each slider has its own elapsed time; a slider the hand has taken is held; time while the page is hidden is not counted.
- `graph-live-lane.ts`: `flush()`, so that the clock's values are published and sampled in the frame the clock computed them in.
- `useGraphLiveLane.ts`: play, hold, pause and leave on the page's motion; a pause lands the slider and rests the motion; a range grown by playing indefinitely is saved in the same step as the value; leaving the page lands and saves; a deleted slider stops.
- `GraphParameterControls.tsx` and `GraphSliderPlayOptions.tsx`: Play and Pause on the clock; a button beside Play that shows the mode and the speed and opens a menu of the four modes and five speeds (a quarter to four times); a grabbed knob follows the hand and Play carries on from the release; the Value field follows a moving slider.
- The stored slider (version 2) holds `play: { mode, speed }`. Whether a slider is playing is not saved. The old play fields are still read, so old documents open, and are dropped when the slider is updated.
- `e2e/graphing-motion1.spec.ts`: six browser tests of Play (eleven in all).
- The Graphing roadmap (§2.3) records, without ordering them, the candidates for the slider row and for deeper analysis of a parameter (user, 2026-12-09).

**Result** (tables in `m2-results.md`). On the eleven play scenarios, at full speed and slowed four times, Play changes the screen 59.0 to 59.8 times a second with no wait longer than one frame in any of the 110 runs. Before, Play moved 3 to 4 steps a second. Equation.io in the same run: 59.0 to 59.8 on ten scenarios, about 55 with waits of 100 to 133 ms on its piecewise scenario. Ours meets the bar on all eleven.

**Decided by the user for this gate** (in `.memory/decisions.md`): a typed step leaves only step values while playing; playing is not saved; the options open from a button that shows the state; a grabbed knob follows the hand and Play carries on; no further Play options now.

**Defaults the agent picked, reported with the gate.** Play starts upward from the current value, and back and forth resumes in the direction it had; play once pressed at the maximum starts over from the minimum; play indefinitely keeps the rate of the range it had when Play was pressed, and a pause leaves the maximum at the value it landed on; a gliding value is shown to the grid's digits and is exact at rest; pausing one of several playing sliders saves all of them and the others keep playing; leaving the page lands and saves a playing slider; a value typed in the Value field while playing is where Play carries on from.

**Left for later gates.** The finished picture after a pause still waits on its timers (M3).

## M3 to M5

Not started. Two answers for M3 are already recorded (the settled quality first; the bar is Equation.io in the same run).

## Durable memory updated

`.memory/decisions.md`, `.memory/journal/2026-12/2026-12-08.md` and `2026-12-09.md`, `.memory/current-state.md` (the Graphing line), `docs/architecture/graphing/graphing-roadmap.md` (the recorded candidates), this dossier.
