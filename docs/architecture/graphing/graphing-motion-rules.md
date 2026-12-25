# Graphing Motion Rules

Date: 2026-12-09. Status: **built** (GRAPH-MOTION1, gates M1 to M4, decided by the user on 2026-12-08 and 2026-12-09). These are the rules by which a moving value or view reaches the picture, and by which a picture is finished. They hold for today's TypeScript engine and are the page's side of the contract with the Rust kernel ([K1's frame interface](k1-core-spec.md), gate G6).

Companion documents: the [roadmap](graphing-roadmap.md) and the [outcome ladder](graphing-outcome-ladder.md). Measurements: `.memory/sessions/2026-12/2026-12-08/2026-12-08__graph-motion1/` (`m1-results.md` to `m4-results.md`).

## 1. The principle

**Nothing waits on a timer before it is drawn.** A change is drawn when its work is done, and a newer change stops the work an older one still has running. The display frame is the only unit of time the drawing knows: "one display frame with nothing newer" is how the page tells that a hand is still.

A **wait** is doing nothing for a fixed time before starting. A **limit** stops work after a fixed time or amount. This document is about waits. The old engine's limits are a different thing and stay until K6 (§6).

## 2. The live lane

`src/app/graphing/motion/`. One lane per Graphing page carries whatever is moving: a slider's value (dragged, stepped by a key, or played) and the view (panned or zoomed).

| Rule | What it means |
| --- | --- |
| Newest only | The newest values are published once per display frame. One sampling job runs at a time; when it ends, the newest values are sampled and those in between are skipped. |
| Every finished picture is drawn | A picture that finishes is shown even when a newer value has arrived meanwhile, so a fast hand never freezes the curve. |
| The moving picture is the settled quality | Never the quicker preview: it draws fast-oscillating curves wrongly (`y = sin(10x)` as a zigzag of 81 points). A heavy curve therefore moves in fewer, correct pictures. |
| Refinement waits for a still hand | The polish is sampled only after one display frame with nothing newer. A newer value stops a polish. |
| Nothing is saved while moving | The saved document and the page's React state are untouched during a motion. Pictures go from the lane straight to the renderer, and GPU-drawn graphs read the moving values in the frame they arrive. |
| A rest is a definite end | See §3. Only a rest saves. |
| What is sampled | A moving value concerns the rows that depend on it. A moving view concerns every sampled row. Rows the GPU draws are not sampled while moving: they follow by themselves on every frame. |
| The live picture gives way to the saved one | At once when it shows other values or another document; when it shows another view, as soon as any saved picture of the saved view exists; otherwise once the saved picture is at least as fine. |

## 3. What ends a motion

| Motion | Its end | What happens then |
| --- | --- | --- |
| A dragged slider | The pointer is released, or the slider loses focus | The value is saved: one undo step for the whole drag. Markers return, found for the new value. |
| A slider moved by a key | The key is released | The same. |
| A playing slider | Pause is pressed; play once reaches the maximum; the page is left | The slider lands on its grid, so the readout is exactly its value, and is saved in one undo step. Play indefinitely saves the range it has grown to in the same step. |
| A pan | The pointer is released | The view is saved. |
| A wheel zoom | **The wheel is still:** its newest view is drawn and one display frame passes with no newer step | The view is saved; the saved pipeline draws the polish (the lane has already drawn the first picture of that view). With a mouse wheel, every notch ends by itself. |

A hand held still on a slider or in a pan gets the polished picture but saves nothing: the save waits for the release. A finished refinement is not an end, because a fast sampler finishes inside one frame and that rule would save on every frame of a drag.

## 4. The saved pipeline

`src/app/graphing/useGraphWorkspaceController.ts` and `graph-sample-queue.ts`. A saved change is typing, a rest of the lane, or any other edit.

- The change asks at once, in the effect that sees it, for its **first picture** (the settled quality) and for its **polish**.
- One job runs at a time. A polish for an older input, and a first picture of an older document, are stopped. A first picture of an older view or slider value always finishes, so a run of saved view or value changes keeps drawing.
- The marker search and the analysis panel start at the change, beside the picture, on their own workers. A newer change stops them.
- Expression rows render again only when their own data changes, so the cost of a save does not grow with the number of rows.

## 5. Sliders and Play

- **Values.** A slider without a typed step is continuous: it moves on the finest decimal grid no coarser than one pixel of its track, and its value is the same number as the typed decimal. A typed step makes it snap, counted from the minimum.
- **Play** runs on a frame clock: the value is a function of elapsed time, not of how many frames were drawn. Four modes (back and forth, repeat, once, indefinitely) and five speeds (a quarter to four times); one sweep takes five seconds at speed 1. With a typed step Play shows only step values.
- **Playing is not saved** with the graph; the mode and the speed are.
- **A grabbed knob** follows the hand, and Play carries on from the release.
- **Markers** are hidden while a slider's value moves and return, found again, where it rests. They stay visible and move with the view during a pan or zoom.

## 6. Waits removed, waits kept, and limits

**Removed (all drawing waits):**

| Wait | Was | Gate |
| --- | --- | --- |
| Before the preview of any change | 80 ms, restarted by each new value | M1 (sliders), M3 (everything else) |
| Play's step | one step per 80 ms, skipped while sampling | M2 |
| Before the settled picture | 150 ms (120 ms after a view change) | M3 |
| Before the polish | a further 350 ms | M3 |
| Before the marker search | 260 ms | M3 |
| Before the analysis | 240 ms | M3 |
| Between samples of a moving view | 100 ms | M4 |
| After the last wheel step | 180 ms, in both panes | M4 |

Also removed in M4: the hold of one wheel gesture to four times.

**Kept, on purpose:**

| Wait | Value | Why |
| --- | --- | --- |
| The error message of a half-typed row | 200 ms | A message wait, left for the new input infrastructure. The row keeps its last curve meanwhile; other rows and other changes are not held back by it. |
| The piecewise editor's error grace | 200 ms | The same. |
| The "Drawing…" label | 120 ms | A label that would only flash for fast work. To become half a second (owner, 2026-12-25; [the look](graphing-look.md) §7; not built). |
| Storing the session | 240 ms | Disk, not visible. |

**Limits, not waits (retired at K6):** sampling stops an item after 250, 1,000 or 1,500 ms (by quality), 160,000 samples or 100,000 vertices; the marker search after at most 1.5 s; the analysis after 600 ms. Until the Rust kernel's finishing rule and memory state exist, a limit is the only thing that ends a hard search. Since M3 the page says so when the marker search or the analysis stops at its limit.

## 7. What was measured

The bar (user, 2026-12-08): at least as good as Equation.io measured in the same run by the same harness. `tools/graph-bench`, eleven scenarios, five repeats, full speed and with the processor slowed four times, real Chrome on the real graphics card; the figures below are medians at full speed.

| | Before | After | Equation.io, same run |
| --- | --- | --- | --- |
| Dragged slider, screen changes a second | 1 or less (sampled curves), 21 to 25 (GPU-drawn) | 59.0 to 59.4 | 59.0 to 59.2 |
| Dragged slider, longest wait while moving | up to the whole drag | one frame | one frame |
| Play | 3 to 4 steps a second | 59.2 to 59.7 screen changes a second, gliding | 59.0 to 59.8 (about 55 on one scenario) |
| Finished picture after a typed change, sampled curves | about 545 ms | 37 to 58 ms in the page | its only picture at 66 to 81 ms on screen; ours first at 31 to 44 ms |
| Last picture after a slider release, sampled curves | about 510 ms | 19 to 27 ms in the page | nothing left to draw |
| Pan and zoom, sampled curves drawn anew a second | about 9 | 59 | not exposed |
| Wheel zoom, screen changes a second, sampled curves | 35 to 38 | 59.4 | about 29.7 |
| Wheel zoom, at rest after the last step, sampled curves | 211 ms | 28 to 45 ms | 12 to 28 ms |

## 8. Known gaps

1. **Sampled curves are shown one frame later than GPU-drawn graphs.** The sampling worker's answer arrives after the frame of its value has begun painting. The user kept the worker (2026-12-08); the kernel's interface is specified so that a moving picture can be answered inside the frame (K1, G6).
2. **Heavy curves move in fewer pictures a second** (`y = sin(10x)` about 13, `y = sin(50x)` about 10) and implicit curves finish in 130 to 375 ms: the old sampler's own time. Its replacement is the kernel (K1 to K3, K5, K6).
3. **The complex colouring** finishes in about 2 s after a change and about 0.9 s after a zoom: its evaluator's own time. Its replacement is K4.
4. **A wheel zoom ends at every notch.** On the real graphics card nothing measurable; on software graphics with the processor slowed four times one performance spec reports a 95th-percentile frame time of 33 ms against 17 ms before. Kept by the user (2026-12-09).
5. **Markers do not travel with the curve** while a slider moves; they return at the rest. Travelling markers need certified following of each feature (K5, K6).
6. **A slowed drag can lose its first frame** while the expression editor loses focus (MathLive, frozen).
7. **Outside Graphing:** the app shell renders again on every job start and end, and a Graph tab's menu offers "Stop jobs in this tab". Reported to the user; shell code.
8. **Frame timing is measured in Chrome.** The app runs on WebKitGTK, where it is not verified.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live
