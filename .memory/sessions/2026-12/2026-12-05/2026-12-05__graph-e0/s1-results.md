# GRAPH-E0 stage 1: our grapher's slider measurements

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

Measured on 2026-12-05 with `tools/graph-bench/run.mjs --target calcwiz --suite sliders --headed --repeat 5`, once at full speed and once with `--cpu-throttle 4`, against the production build of this branch served on loopback. Browser: Chrome 158.0.8127.88, window 1440 by 940, device scale 1. Each cell is the median of five repeats, with the least and greatest in brackets when they differ.

How to read the columns:

- **Value changes/s:** how often the slider's value changed. For a drag these are the hand's moves (the slider has 61 positions and was swept in 3 s, so about 20 a second); for play they are the page's own steps.
- **Pictures/s:** frames in which sampled geometry, a GPU field or a complex tile was drawn. In play a GPU field is sometimes redrawn without a new value, so there the value changes are the motion.
- **Longest wait:** the longest time without a new picture during the motion.
- **Value to picture, Values shown:** for the line y = a only, whose picture shows the value: how long a value took to appear, and the share of values that were ever drawn.
- **Longest task:** the longest main-thread task over 50 ms (0 means none).
- **Last picture after the end:** when the final picture arrived after the motion stopped.

## Full speed

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), visible window, processor slowed 1x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 20.1 | 0.3 (0.3–0.7) | 3018.8 (3008.4–3024.8) | 25.7 (18.8–26.7) | 0.03 | 0 | 474.8 (471.9–490.2) |
| slider-level-play | 5 | 4 (3.6–4) | 8.2 (7.4–8.4) | 275.1 (273–280.1) | 82.2 (82–86) | 1 | 0 | 505.1 (503.8–506.1) |
| slider-sine-drag | 5 | 20.1 (20–20.1) | 1 (0.7–1) | 3017.9 (3015–3021.9) |  |  | 0 | 483.2 (480–491.9) |
| slider-sine-play | 5 | 3.1 (3–4) | 6.4 (6.1–8.3) | 276.2 (266.8–283.4) |  |  | 0 | 520.2 (510.2–520.9) |
| slider-family-drag | 5 | 20.1 (20.1–20.2) | 0.7 (0.7–1) | 3015.9 (3003.8–3021.9) |  |  | 0 | 490.1 (469.6–495) |
| slider-family-play | 5 | 3.8 (3.6–4.1) | 8.1 (7.4–8.7) | 274.7 (171.7–280.9) |  |  | 0 | 506.8 (504–511.6) |
| slider-roots-drag | 5 | 20.1 (20.1–20.2) | 0.3 | 3027.5 (3021–3036) |  |  | 0 | 489.2 (476.2–490.3) |
| slider-roots-play | 5 | 3.3 (2.6–3.8) | 7.1 (5.6–7.9) | 345.3 (341.8–354) |  |  | 0 | 508.8 (506.3–511.9) |
| slider-piecewise-drag | 5 | 20.1 | 0.7 (0.3–1) | 3017 (3013.1–3030.2) |  |  | 0 | 476.8 (464.3–495.8) |
| slider-piecewise-play | 5 | 3.5 (2.8–3.6) | 7.4 (6.1–7.8) | 277.7 (274–281.2) |  |  | 0 | 511.6 (507.6–514.9) |
| slider-parametric-drag | 5 | 20.1 (20.1–20.2) | 0.7 (0.3–1) | 3019 (3013.5–3025.3) |  |  | 0 | 492.3 (481.5–494.8) |
| slider-parametric-play | 5 | 3.6 (3.1–4.1) | 7.7 (6.6–8.6) | 277.8 (170.8–279.8) |  |  | 0 | 509.8 (507.7–514.9) |
| slider-polar-drag | 5 | 20.1 | 0.7 (0.3–1) | 3020.6 (3015–3024.5) |  |  | 0 | 483.8 (471.6–488.7) |
| slider-polar-play | 5 | 3.5 (3.3–4.1) | 7.4 (6.9–8.8) | 280 (166–283.8) |  |  | 0 | 507.5 (504.6–512.2) |
| slider-circle-drag | 5 | 20.1 (20.1–20.2) | 21.2 (20.8–21.5) | 66.7 (66.6–73.7) |  |  | 0 | 548.7 (534.7–553.8) |
| slider-circle-play | 5 | 2.8 | 14.3 (13–14.4) | 179.8 (174.9–182.5) |  |  | 0 | 565 (547.9–566.5) |
| slider-implicit-nested-log-drag | 5 | 20.1 | 20.8 (20.7–21.1) | 67.8 (58.9–75) |  |  | 0 | 573.6 (560.7–578.9) |
| slider-implicit-nested-log-play | 5 | 2.8 | 14 (13.4–14.5) | 173 (166.6–177.4) |  |  | 0 | 581.6 (573.6–597.6) |
| slider-inequality-drag | 5 | 20.1 (20.1–20.2) | 21.4 (20.8–21.5) | 67.3 (66.7–69.7) |  |  | 0 | 522.4 (500.7–526.2) |
| slider-inequality-play | 5 | 2.8 (2.8–3.1) | 13.5 (12.7–14) | 190.3 (182.5–192) |  |  | 0 | 540.5 (530.7–543.5) |
| slider-complex-drag | 5 | 20.1 (20–20.2) | 21.4 (21.1–22) | 67.7 (66.7–69.6) |  |  | 0 | 945.7 (931.9–946.3) |
| slider-complex-play | 5 | 1 (1–1.2) | 7.4 (7.1–7.9) | 600.3 (574.7–612.6) |  |  | 0 | 1041.2 (886–1321.7) |

## Processor slowed four times

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), visible window, processor slowed 4x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 20 (19.9–20) | 0.7 (0.7–1) | 3016.1 (3009.2–3018.6) | 41.3 (30.1–43.2) | 0.03 | 0 | 466.1 (461.6–486.2) |
| slider-level-play | 5 | 3 (2.8–3.3) | 6.6 (6.2–6.9) | 279.3 (275–282.9) | 87 (86.9–87.6) | 1 | 0 | 492.8 (489.1–498.1) |
| slider-sine-drag | 5 | 20 | 1 (0.7–1) | 3002.4 (3000.3–3009.7) |  |  | 0 | 496.2 (495.1–497.4) |
| slider-sine-play | 5 | 2.9 (2.8–3) | 6.1 (6.1–6.4) | 281 (274.4–286.3) |  |  | 0 | 501.2 (497.4–517.1) |
| slider-family-drag | 5 | 20 (19.9–20) | 0.7 (0.7–1) | 3008.7 (3000.9–3020.7) |  |  | 0 | 475.3 (469.1–488.3) |
| slider-family-play | 5 | 2.9 (2.8–3.3) | 6.4 (6.4–7) | 283.7 (275.2–285.3) |  |  | 0 | 491.3 (484.8–493.6) |
| slider-roots-drag | 5 | 20.1 (20–20.1) | 0 (0–0.3) | 3040 (3028–3045.7) |  |  | 0 | 485.7 (468.8–487.7) |
| slider-roots-play | 5 | 2.5 (2.3–2.6) | 5.6 (5.3–5.9) | 362 (358.2–367.1) |  |  | 0 | 490.3 (486.3–495.5) |
| slider-piecewise-drag | 5 | 20 (19.9–20) | 1 (0.7–1) | 3003.6 (3000.6–3018.5) |  |  | 0 | 485 (475.3–487.5) |
| slider-piecewise-play | 5 | 2.9 (2.8–3.1) | 6.5 (6.2–6.7) | 281.8 (279.3–284.9) |  |  | 0 | 492.8 (491.1–497.1) |
| slider-parametric-drag | 5 | 20 (20–20.1) | 1 (0.7–1) | 3000.9 (2984.9–3013.9) |  |  | 0 | 489.9 (488.1–494) |
| slider-parametric-play | 5 | 2.9 (2.8–2.9) | 6.4 (6.2–6.6) | 283 (279.1–285.5) |  |  | 0 | 497.6 (489–509.5) |
| slider-polar-drag | 5 | 20 (20–20.1) | 1 (0.7–1) | 3004.6 (3002–3019.3) |  |  | 0 | 487.4 (464.2–487.8) |
| slider-polar-play | 5 | 2.9 (2.9–3.1) | 6.4 (6.2–6.7) | 280.9 (278.9–284.6) |  |  | 0 | 497 (490–501.2) |
| slider-circle-drag | 5 | 20 (19.9–20.1) | 21 (20.9–21.4) | 66.7 (59.1–68.1) |  |  | 0 | 550.5 (524.3–565.2) |
| slider-circle-play | 5 | 2.8 | 12.1 (11.5–12.8) | 183.2 (180.4–183.6) |  |  | 0 | 539.8 (528.3–567.2) |
| slider-implicit-nested-log-drag | 5 | 20 (19.9–20.1) | 21 (20.6–21.4) | 69.6 (65–71.7) |  |  | 0 | 566.4 (546.5–567.1) |
| slider-implicit-nested-log-play | 5 | 2.8 | 12.5 (11.3–13.2) | 173.2 (167.6–175.8) |  |  | 0 | 567 (563.6–577.6) |
| slider-inequality-drag | 5 | 20 (19.9–20.1) | 20.7 (20.3–21.5) | 67.6 (63.2–74.9) |  |  | 0 | 528.7 (513.5–533.6) |
| slider-inequality-play | 5 | 2.8 | 11.3 (11.1–12.4) | 190.2 (186.7–191.7) |  |  | 0 | 531.3 (526.8–536.7) |
| slider-complex-drag | 5 | 19.9 (19.8–19.9) | 21.2 (21.1–21.5) | 67.2 (66.1–73.4) |  |  | 0 | 958 (943.2–964.4) |
| slider-complex-play | 5 | 1 | 7.7 (7.5–8.8) | 616.6 (583.1–620) |  |  | 0 | 1011.3 (909.6–1111.7) |
