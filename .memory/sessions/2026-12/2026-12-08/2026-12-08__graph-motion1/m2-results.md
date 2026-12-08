# GRAPH-MOTION1, M2 results: Play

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

- `tools/graph-bench`, suite `sliders`, the eleven play scenarios: Play is pressed, runs for 3 seconds and is paused; five repeats; medians, with the range in brackets where the repeats differ.
- Real Chrome 158 without a window, on the built app, the same graphics card as M1. Ours and Equation.io in one run on the gate's final code, 2026-12-09: ours slowed, Equation.io slowed, ours at full speed, Equation.io at full speed. 220 runs, none failed. Equation.io has no play button: its scenarios animate with its time variable.
- The bar (user, 2026-12-08): at least as good as Equation.io in the same run. For Play the figures that apply are the screen changes a second and the longest wait while playing; there is no hand, so "first move to first picture" does not apply.
- Found with short runs first (one repeat at each speed), then this one full run (user's rule of 2026-12-08).

## Before and after, ours

| | GRAPH-E0 stage 2 | M2 |
| --- | --- | --- |
| Play, the ten real scenarios | 3 to 4 steps a second, in jumps of 0.1 | 59.2 to 59.7 screen changes a second, gliding |
| Play, the complex colouring | 1 step a second | 59.4 to 59.7 |
| One sweep of the default range | 15 to 20 seconds | 5 seconds at speed 1 |

## Ours beside Equation.io

### Full speed

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while playing (ms): ours | Equation.io | Pictures a second counted in our page | Last picture after the pause (ms), ours |
| --- | --- | --- | --- | --- | --- | --- |
| level | 59.2 (59.2–59.3) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.6) | 508 (507–509) |
| sine | 59.3 (59.2–59.4) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.7) | 515 (513–516) |
| family | 59.2 (59.2–59.4) | 59.8 (59.6–59.8) | 16.7 | 16.7 (16.7–33.3) | 59.5 (59.5–59.6) | 508 (507–509) |
| roots | 59.4 (59.3–59.5) | 59.6 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.6) | 508 (507–508) |
| piecewise | 59.3 (59.1–59.4) | 55.5 (55.3–55.6) | 16.7 | 133.3 | 59.6 (59.6–59.7) | 509 (506–509) |
| parametric | 59.2 (59.2–59.4) | 59.8 | 16.7 | 16.7 | 59.5 (59.5–59.6) | 511 (509–512) |
| polar | 59.3 (59.2–59.4) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.7) | 509 (506–512) |
| circle | 59.3 (59.2–59.4) | 59.8 | 16.7 | 16.7 | 59.6 (59.5–59.7) | 563 (556–570) |
| implicit-nested-log | 59.2 (59.1–59.2) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.5 (59.5–59.6) | 588 (587–589) |
| inequality | 59.3 (59.2–59.3) | 59.8 | 16.7 | 16.7 | 59.6 (59.5–59.6) | 536 (533–539) |
| complex | 59.7 (59.6–59.8) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.7) | 965 (940–977) |

### Slowed four times

| Scenario | Screen changes a second: ours | Equation.io | Longest wait while playing (ms): ours | Equation.io | Pictures a second counted in our page | Last picture after the pause (ms), ours |
| --- | --- | --- | --- | --- | --- | --- |
| level | 59.1 (59–59.2) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.3–59.6) | 497 (495–498) |
| sine | 59 (59–59.1) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.5 (59.4–59.6) | 498 (495–501) |
| family | 59.1 (59–59.3) | 59.8 | 16.7 | 16.7 | 59.5 (59.5–59.7) | 494 (494–498) |
| roots | 59.3 (59.2–59.3) | 59.6 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.6) | 498 (495–499) |
| piecewise | 59 (58.8–59.2) | 55 (54.6–55.6) | 16.7 | 133.3 (100–133.3) | 59.3 (59.3–59.4) | 496 (492–497) |
| parametric | 59.1 (59–59.2) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.5 (59.5–59.6) | 497 (495–499) |
| polar | 59.1 (59–59.3) | 59.6 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.7) | 496 (494–498) |
| circle | 59.1 (59–59.1) | 59.8 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.4–59.6) | 544 (541–546) |
| implicit-nested-log | 59.1 (59–59.3) | 59.6 (59.6–59.8) | 16.7 | 16.7 | 59.6 (59.5–59.7) | 578 (575–596) |
| inequality | 59 (58.9–59.2) | 59.6 (59.6–59.8) | 16.7 | 16.7 (16.7–33.3) | 59.5 (59.4–59.6) | 526 (525–531) |
| complex | 59.8 (59.6–59.9) | 59.8 (59.6–59.8) | 16.7 | 16.7 (16.7–33.3) | 59.6 (59.5–59.7) | 950 (948–961) |
"Last picture after the pause" is the finished picture's fixed waits, which M3 removes.

## Against the bar

- **Screen changes a second:** ours 59.2 to 59.7 at full speed and 59.0 to 59.8 slowed; Equation.io 59.0 to 59.8 on ten scenarios and about 55 on its piecewise scenario.
- **Longest wait while playing:** one frame (16.7 ms) in every one of our 110 runs. Equation.io: one frame by the median on ten scenarios, two frames in three single repeats, and 100 to 133 ms in every repeat of its piecewise scenario. That scenario's cause was not examined; it may be a stretch of its animation in which its picture does not change.
- Ours meets the bar on all eleven scenarios at both speeds.

## Limits

- Chrome only; one machine. The app runs on WebKitGTK, where frame timing is not verified.
- The harness reads the value from the readout, which shows a gliding value to the grid's digits; the screen recording is the measure used here.
- Heavy curves outside the eleven scenarios move in fewer pictures a second, as measured in M1 (`y = sin(10ax)` about 13); Play does not change that.
- The finished picture after a pause still waits on its timers (M3).
