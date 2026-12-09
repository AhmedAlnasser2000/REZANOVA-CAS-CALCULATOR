# GRAPH-MOTION1, M4 results: pan and zoom on the lane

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

- `tools/graph-bench`, the new suite `view`: each of the eleven scenarios (a = 1) with the view in motion for three seconds, once by a drag (a pan of a third of the graph's width) and once by the wheel (in for the first half, out for the second, one small step about every 16 ms). Real Chrome 158 without a window, the built app, the same graphics card as before; five repeats; medians, with the range in brackets.
- From the screen recording, for both tools: screen changes a second, the longest wait while moving, and the last change after the end. For ours also, from the page: how often the sampled curves are drawn anew while the view moves.
- Ours and Equation.io in one run on the gate's final code, 2026-12-09: 440 runs, none failed. "Slowed" is Chrome's four-times processor slowdown.
- A pan or zoom moves the whole picture on every frame in both tools, so screen changes a second say little about how fresh the curves are; "curves drawn anew" does, and only our page exposes it.
- The wheel steps are sent by the test driver, which waits for the page to take each one. Where a tool is slow to take a step, fewer steps arrive.
- Short runs found the problems first; this is the gate's one full run.

## Before and after, ours (one-repeat runs of the same cases before the change, full speed)

| | Before | M4 |
| --- | --- | --- |
| Pan: sampled curves drawn anew a second | 9.6 | 58.9 to 59 |
| Wheel zoom: sampled curves drawn anew a second | 8.6 to 9.2 | 59.7 to 59.8 |
| Wheel zoom: screen changes a second, the seven sampled curves | 35 to 38 | 59.4 (53.2 on the line y = 1) |
| Wheel zoom: last screen change after the last step, the seven sampled curves | 211 to 213 ms | 28 to 45 ms |
| The same, circle / nested-log / inequality | 212 / 462 / 245 ms | 12 / 312 / 28 ms |
| A single wheel gesture | held to four times | as far as the wheel is turned |

## Ours beside Equation.io

### Pan, full speed

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Last screen change after the end (ms): ours | Equation.io | Ours: curves drawn anew a second |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 58.7 (58.5–58.7) | 59.7 (59.3–59.7) | 16.7 | 16.7 | 41 (36–41) | 8 (6–10) | 59 (58.9–59.1) |
| sine | 58.6 (58.6–58.8) | 59.5 (59.3–59.8) | 16.7 | 16.7 (16.7–33.3) | 40 (38–42) | 11 (8–28) | 58.9 (58.9–59.1) |
| family | 58.7 (58.6–58.7) | 59.2 (59.1–59.7) | 16.7 | 33.3 (16.7–33.3) | 39 (38–42) | 24 (11–27) | 59 |
| roots | 58.6 (58.6–58.7) | 59.4 (59.1–59.7) | 16.7 | 16.7 | 40 (38–42) | 11 (8–25) | 59 |
| piecewise | 58.7 (58.6–58.7) | 59.7 (59.4–59.8) | 16.7 | 16.7 | 40 (38–42) | 11 (9–26) | 59 (58.9–59) |
| parametric | 58.6 (58.6–58.7) | 59.1 (58.8–59.4) | 16.7 | 16.7 | 39 (37–40) | 22 (9–28) | 59 (58.9–59) |
| polar | 58.6 (58.6–58.7) | 59.7 (59.4–59.7) | 16.7 | 16.7 | 39 (37–41) | 10 (9–28) | 58.9 (58.9–59) |
| circle | 58.7 (58.6–58.7) | 59.2 (54.8–59.7) | 16.7 | 16.7 (16.7–83.3) | 106 (105–124) | 27 (6–28) | 0.3 |
| implicit-nested-log | 58.7 (58.6–58.7) | 59.7 (59.1–59.7) | 16.7 | 16.7 | 173 (172–175) | 10 (6–25) | 0.3 |
| inequality | 58.6 (58.6–58.7) | 59.7 (59.4–59.7) | 16.7 | 16.7 | 39 (38–40) | 10 (9–28) | 0.3 |
| complex | 58.7 (58.7–58.8) | 59.7 (59.3–59.7) | 16.7 | 16.7 | 674 (672–690) | 11 (8–26) | 0 |

### Wheel zoom, full speed

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Last screen change after the end (ms): ours | Equation.io | Ours: curves drawn anew a second |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 53.2 (52.9–53.2) | 19.7 (19.6–29.7) | 33.3 | 50 (33.3–50) | 29 (26–45) | 26 (12–28) | 59.8 (59.5–59.8) |
| sine | 59.4 | 29.7 (29.6–29.7) | 16.7 | 33.3 | 44 (44–46) | 12 (11–29) | 59.7 (59.4–59.8) |
| family | 59.4 | 29.7 (29.7–29.8) | 16.7 | 33.3 | 45 (45–46) | 28 (12–28) | 59.7 (59.7–59.8) |
| roots | 59.4 (59.4–59.5) | 29.7 (19.7–29.7) | 16.7 | 33.3 (33.3–50) | 45 (43–45) | 13 (11–30) | 59.7 (59.7–59.8) |
| piecewise | 59.4 (59.1–59.4) | 29.7 (29.7–29.8) | 16.7 | 33.3 | 44 (42–61) | 12 (10–28) | 59.7 (59.4–59.8) |
| parametric | 59.4 (59.3–59.4) | 29.7 (19.7–29.7) | 16.7 | 33.3 (33.3–50) | 45 (41–46) | 13 (12–28) | 59.7 (59.4–59.8) |
| polar | 59.4 | 29.7 (19.6–29.7) | 16.7 | 33.3 (33.3–50) | 28 (25–28) | 28 (11–28) | 59.7 (59.4–59.8) |
| circle | 35 (34.3–37) | 29.7 (19.7–29.8) | 33.3 | 33.3 (33.3–50) | 12 (11–12) | 12 (11–29) | 28.1 (27.7–28.7) |
| implicit-nested-log | 31.7 (31.6–31.7) | 29.7 | 33.3 | 33.3 | 312 (279–329) | 13 (12–28) | 0.3 |
| inequality | 37.9 (32–44.2) | 29.7 (19.7–29.8) | 33.3 | 33.3 (33.3–50) | 28 (5–61) | 28 (12–29) | 29.7 |
| complex | 32.1 (31.9–32.1) | 29.7 | 33.3 | 33.3 | 913 (896–997) | 12 (11–13) | 0 |

### Pan, slowed four times

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Last screen change after the end (ms): ours | Equation.io | Ours: curves drawn anew a second |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 58.8 (58.7–58.9) | 59.5 (59–59.7) | 16.7 | 16.7 | 31 (25–50) | 6 (3–9) | 58.9 (58.7–59.2) |
| sine | 58.8 (58.6–58.8) | 59.4 (59.1–59.8) | 16.7 | 16.7 (16.7–33.3) | 30 (29–33) | 8 (7–24) | 58.9 (58.8–59.1) |
| family | 58.8 (58.6–58.8) | 59.2 (59.1–59.7) | 16.7 | 33.3 (16.7–33.3) | 31 (30–34) | 22 (8–25) | 58.9 (58.9–59.2) |
| roots | 58.6 (58.5–58.8) | 59.4 (58.9–59.7) | 16.7 | 16.7 | 44 (30–51) | 8 (5–25) | 58.7 (58.7–59.1) |
| piecewise | 58.6 (58.2–58.9) | 59.1 (59.1–59.4) | 16.7 | 33.3 (16.7–33.3) | 51 (30–68) | 25 (23–25) | 58.7 (58.7–59.1) |
| parametric | 58.6 (58.5–58.9) | 59.3 (59–59.4) | 16.7 | 16.7 | 34 (28–52) | 8 (6–25) | 58.9 (58.7–59.1) |
| polar | 58.7 (58.5–58.8) | 59.1 (59.1–59.4) | 16.7 | 33.3 (16.7–33.3) | 30 (29–34) | 24 (22–25) | 59.1 (58.9–59.1) |
| circle | 58.8 (58.2–58.8) | 59.4 (58.7–59.7) | 16.7 (16.7–33.3) | 16.7 | 114 (96–162) | 8 (6–25) | 0.3 (0–0.3) |
| implicit-nested-log | 58.7 (58.5–58.8) | 59.1 (58.8–59.4) | 16.7 | 16.7 | 210 (201–212) | 24 (23–25) | 0.3 (0–0.3) |
| inequality | 58.2 (51.1–58.5) | 59.4 (59.4–59.7) | 33.3 (16.7–66.7) | 16.7 | 50 (50–84) | 8 (7–9) | 0 |
| complex | 58.3 (58.2–58.5) | 59.4 (59–59.7) | 16.7 | 16.7 | 700 (686–702) | 8 (3–25) | 0 |

### Wheel zoom, slowed four times

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io | Last screen change after the end (ms): ours | Equation.io | Ours: curves drawn anew a second |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 53.4 (53.2–54.7) | 29.7 (20.7–29.7) | 33.3 | 33.3 (33.3–50) | 23 (21–50) | 12 (11–28) | 35.3 (33.9–40.8) |
| sine | 59.3 (59–59.3) | 29.7 (29.6–29.8) | 16.7 (16.7–33.3) | 33.3 | 53 (39–171) | 12 (11–26) | 35.6 (29.3–43.1) |
| family | 59.3 | 29.7 (29.6–29.8) | 16.7 | 33.3 | 54 (38–88) | 28 (12–28) | 33.6 (30–39.9) |
| roots | 59.3 (59.3–59.5) | 29.8 (21.1–29.8) | 16.7 | 33.3 (33.3–50) | 56 (50–95) | 13 (12–29) | 35.2 (31–41.2) |
| piecewise | 59.3 (58.7–59.3) | 20.6 (20.5–21.5) | 16.7 | 50 | 56 (37–71) | 28 (27–29) | 34.8 (30–36.9) |
| parametric | 59.3 (59.1–59.5) | 29.7 (29.7–29.8) | 16.7 | 33.3 | 55 (38–55) | 28 (12–29) | 29.9 (29.9–30) |
| polar | 59.3 (59.2–59.4) | 20.5 (19.9–21.6) | 16.7 | 50 | 46 (22–53) | 28 (27–29) | 31.9 (30–33.2) |
| circle | 50.8 (48.8–58) | 21.5 (20.7–29.7) | 33.3 | 50 (33.3–50) | 171 (74–222) | 28 (12–28) | 27.2 (26.7–27.7) |
| implicit-nested-log | 31.8 (31.5–31.9) | 20.8 (20.5–21.3) | 116.7 (50–166.7) | 50 | 292 (262–324) | 28 (28–28) | 0 |
| inequality | 58.9 (58.2–59) | 29.6 (20.6–29.7) | 33.3 (33.3–50) | 33.3 (33.3–50) | 68 (54–152) | 28 (11–28) | 29.3 (29–29.7) |
| complex | 23.2 (22.8–24.1) | 29.7 (21.2–29.8) | 50 | 33.3 (33.3–50) | 945 (926–993) | 28 (11–29) | 0 |
## Against the bar

- **Pan, screen changes a second:** ours 58.6 to 58.8, Equation.io 59.1 to 59.7. Ours is about one change a second lower at both speeds, as before this gate: a drag starts to pan after the pointer has moved four pixels (the distance that tells a pan from a click), so the first frames of the driver's drag do not move the view.
- **Pan, longest wait while moving:** one frame in both tools (ours two frames by the median on the inequality when slowed; Equation.io two frames on three scenarios).
- **Wheel zoom, screen changes a second:** ours is at or above Equation.io on every scenario at full speed (59.4 against about 29.7 on the sampled curves; 31.7 to 37.9 against 29.7 on the implicit ones and the complex colouring). Slowed, ours is above it on ten and below it on the complex colouring (23.2 against 29.7).
- **Wheel zoom, longest wait while moving:** ours one frame on the sampled curves, where Equation.io has two to three. Slowed, our nested-log scenario waits 117 ms by the median (Equation.io 50 ms). Cause not found: the lane sampled nothing for that scenario during the zoom (curves drawn anew: 0), so it is not the sampler; the GPU drawing of that field or the pace of the driver's wheel steps are the candidates.
- **After the end:** Equation.io has nothing left to draw (6 to 28 ms). Ours draws the polish: 39 to 41 ms after a pan and 28 to 45 ms after a wheel zoom on the sampled curves; later where the work is longer (circle 106 ms after a pan, nested-log 173 to 312 ms, the complex colouring 674 to 945 ms).

## The wheel's end, and its cost

A wheel zoom has no release. The user's decision: it ends once the wheel is still, with no timer. In the lane that is the newest view drawn and one display frame with no newer step; the view is then saved, the markers are searched and the saved pipeline draws the polish. With a mouse wheel every notch ends by itself.

`e2e/graphing-performance.spec.ts` zooms by twelve notches, 95 ms apart, on a graph of 25 rows, with software graphics and the processor slowed four times:

| | M3 | The first M4 build | M4 as committed | The spec's budget |
| --- | --- | --- | --- | --- |
| 95th-percentile frame time | 16.8 ms | 67 to 83 ms | 33.4 ms (three runs) | 24 ms |
| Main-thread tasks over 50 ms | none | nine, up to 93 ms | none, or one of 51 to 58 ms | none |

What brought it from the second column to the third: the expression rows no longer render again on every saved change (a row renders when its own data changes); the view a wheel zoom ended on is not sampled and drawn a second time (the lane draws its first picture, the saved pipeline only the polish, and the lane does not polish a wheel zoom); one redundant GPU redraw at each rest is gone. What remains is the rule itself: each notch saves the view and redraws the GPU-drawn graphs at full resolution, where the whole burst used to stay at reduced resolution until 180 ms after its last notch. On the real graphics card the same zoom showed at most one late frame in 110 when slowed four times and none at full speed, as before the change. The user chose to keep the rule (2026-12-09); the spec's budgets are untouched, and it already fails on `main` for the time of typing feedback.

## Limits

- Chrome only; one machine. The app runs on WebKitGTK, where frame timing is not verified.
- The complex colouring comes to rest about 50 ms later after a wheel zoom than in the one-repeat run before the change (913 against 863 ms at full speed): its pane now ends a zoom after two frames with no newer step, so tile work that the next step stops is started between the driver's steps. Not examined further.
- The marks our page writes cover sampled geometry; the GPU-drawn graphs are redrawn on every frame in both versions and are not in "curves drawn anew".
- The wheel was driven in small steps on every frame, and in separate notches only by the performance spec above.
