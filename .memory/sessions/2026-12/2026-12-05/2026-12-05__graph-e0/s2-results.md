# GRAPH-E0 stage 2: the four tools on the same scenarios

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

Measured on 2026-12-07 with `tools/graph-bench/run.mjs` (`--suite sliders --capture`, `--suite static`) and `tools/graph-bench/graphest-cli.mjs`, five repeats, at full speed and with `--cpu-throttle 4`. Browser: Chrome 158.0.8127.88 without a visible window, on the real graphics card (named at the head of every table), window 1440 by 940, device scale 1. Each cell is the median of five repeats, with the least and greatest in brackets when they differ.

## What was run in each tool

- **Our grapher:** the production build of this branch, served on loopback.
- **Equation.io:** the built client of the local mirror, served on loopback. It has a slider but no play button; play is its time variable (`a = 3sin(t)`), which never stops, so its "last picture after the end" in play is the length of the watch, not a delay. Its polar scenario is written as an equation in x and y (`sqrt(x^2+y^2) = 2cos(a atan2(y,x))`); its `(r, theta) = ...` form drew sixty times a second without the picture reacting to `a`.
- **GeoGebra:** the local mirror in developers' mode (unoptimised code), the Graphing app. Its numbers, above all with the processor slowed, are a floor for what the released GeoGebra does, not a measure of it. It cannot draw the complex colouring. Its slider is drawn on the graph itself, so its knob and value label count as screen changes.
- **Graphest:** version 1.9.1 at `c2be522`, built from source. It has no sliders and no animation, so only still graphs are timed, with its command-line renderer at the same 1012 by 596 pixels and the same bounds; the time includes starting the program. It cannot draw the complex colouring.
- **Desmos** is not measured. The user checked it by hand and found it as smooth as Equation.io.

## How to read the columns

The columns of stage 1 (`s1-results.md`), and two more from a recording of the screen itself, which is the same yardstick for every tool:

- **On screen/s:** how often the picture on the screen changed, with the tool's own moving controls hidden. A check on our grapher counted 59.5 changes a second where 59.8 were made.
- **Longest wait on screen:** the longest time the screen stayed the same during the motion.

In our grapher's play, the screen changes more often than the value: one step is spread over several frames (the scene is marked pending, the curve is rewritten, then the grid and overlays), so there the value changes are the motion. In GeoGebra "Pictures/s" counts canvas redraws, of which some scenarios take two for one value.

## Sliders, full speed

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 1x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 20.1 (20–20.1) | 0.7 | 2999.9 (2999.9–3016.5) | 1 | 2960.1 (2959–2978.4) | 27.7 (26.4–36.3) | 0.03 | 0 | 489.4 (470.9–492.1) |
| slider-level-play | 5 | 3.6 (3.3–3.9) | 7.4 (7–7.9) | 283.4 (266.7–283.4) | 9.3 (9–10.5) | 250 (250–266.7) | 86.1 (82.6–86.6) | 1 | 0 | 506.2 (503.9–509.4) |
| slider-sine-drag | 5 | 20 (19.9–20.1) | 0.7 | 3016.5 (2999.8–3016.5) | 1 | 2974.4 (2961.3–2975.8) |  |  | 0 | 487.6 (482.2–505) |
| slider-sine-play | 5 | 3.4 (2.8–3.6) | 7.4 (6.1–7.6) | 283.3 (266.7–283.4) | 12.6 (10.5–12.8) | 183.3 (183.3–200) |  |  | 0 | 515.7 (512.1–521.9) |
| slider-family-drag | 5 | 20 (20–20.1) | 0.7 | 3016.5 (2999.9–3016.5) | 1 | 2974.4 (2957.6–2975.3) |  |  | 0 | 474.6 (472.3–498) |
| slider-family-play | 5 | 3.1 (2.8–3.6) | 6.6 (6.1–7.6) | 283.4 | 11 (9.8–12.3) | 200 (183.3–200) |  |  | 0 | 512.4 (506.5–514.6) |
| slider-roots-drag | 5 | 20.1 (20–20.2) | 0.3 | 3025.5 (3019.2–3043.4) | 0.3 | 2994.1 (2992.5–3005.4) |  |  | 0 | 487.6 (475.1–494.9) |
| slider-roots-play | 5 | 3.9 (3.3–4.1) | 8.2 (6.7–8.7) | 349.9 (183.4–350.1) | 15.9 (13.6–21.7) | 116.7 (100–116.7) |  |  | 0 | 511.1 (506.6–513.8) |
| slider-piecewise-drag | 5 | 19.9 (19.9–20) | 0.7 | 3016.5 (3016.5–3016.6) | 1 | 2976.1 (2974.6–2978.9) |  |  | 0 | 474.9 (472.5–478.8) |
| slider-piecewise-play | 5 | 3.8 (3.5–4.1) | 7.7 (7.1–8.4) | 283.3 (266.7–283.4) | 12.5 (12.2–13.3) | 183.3 (183.3–200) |  |  | 0 | 508.9 (505.2–511.6) |
| slider-parametric-drag | 5 | 20 (19.9–20.1) | 0.7 (0.3–0.7) | 3016.5 (2999.9–3031.1) | 1 | 2973.3 (2960.2–2982.9) |  |  | 0 | 482.2 (468.7–496.5) |
| slider-parametric-play | 5 | 3.3 (3.1–4.1) | 7.1 (6.6–8.6) | 283.4 (166.8–283.4) | 12.3 (11.5–14.3) | 183.3 (83.3–200) |  |  | 0 | 510 (509.3–512.5) |
| slider-polar-drag | 5 | 20 (20–20.1) | 0.7 | 3016.5 (2999.8–3016.6) | 1 | 2975.1 (2956.5–2975.9) |  |  | 0 | 478.4 (473.3–494.9) |
| slider-polar-play | 5 | 4.1 (3.4–4.1) | 8.4 (7.2–8.5) | 266.7 (166.7–283.4) | 13.2 (11.5–13.6) | 183.3 (83.3–200) |  |  | 0 | 508.4 (506.3–511.2) |
| slider-circle-drag | 5 | 20 (19.9–20.1) | 20.7 (20.6–20.8) | 50.1 (50.1–66.8) | 20.6 (20.6–20.8) | 50 (50–66.7) |  |  | 0 | 562.5 (526.1–579.5) |
| slider-circle-play | 5 | 2.8 | 14.4 (14.1–14.8) | 183.4 (183.3–183.4) | 14.1 (12.3–15.6) | 183.3 (183.3–250) |  |  | 0 | 558.1 (548.8–573.2) |
| slider-implicit-nested-log-drag | 5 | 20 (19.9–20.1) | 20.7 (20.6–20.8) | 50.1 | 20.8 (20.6–21.3) | 50 |  |  | 0 | 577 (560.2–579.7) |
| slider-implicit-nested-log-play | 5 | 2.8 | 14.3 (14.1–14.5) | 166.7 (166.7–183.3) | 16.3 (14.8–17.7) | 166.7 (166.7–183.3) |  |  | 0 | 590.2 (582.8–605.9) |
| slider-inequality-drag | 5 | 20 (20–20.1) | 20.7 (20.6–20.8) | 50.1 | 20.7 (20.6–20.8) | 50 |  |  | 0 | 511.6 (510.9–529.3) |
| slider-inequality-play | 5 | 2.8 (2.8–3.1) | 14.1 (13.3–14.8) | 183.4 (183.4–199.9) | 11.3 (10.7–11.6) | 250 (250–266.7) |  |  | 0 | 541.7 (539.5–556.7) |
| slider-complex-drag | 5 | 20.1 (20–20.1) | 20.8 (20.7–21.4) | 50.1 | 24.7 (24.3–24.7) | 50 |  |  | 0 | 928.2 (916.5–948) |
| slider-complex-play | 5 | 1 (1–1.1) | 7.1 (7.1–7.5) | 600 (583.3–600) | 5.4 (5.3–5.9) | 650 (633.3–666.6) |  |  | 0 | 956.4 (936.9–1472.2) |

equation-io, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 1x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 59.3 (59.2–59.6) | 59.3 (59.2–59.6) | 30.5 (24.6–33.4) | 59.3 (59.3–59.5) | 45.5 (36.7–48.7) |  |  | 0 | 0 |
| slider-level-play | 5 |  | 60 (60–60.1) | 16.8 | 59.6 (59.5–59.8) | 35.8 (33.3–37.7) |  |  | 0 | 1500.9 (1496.4–1502.4) |
| slider-sine-drag | 5 | 59.4 (59.3–59.5) | 59.4 (59.3–59.5) | 31.5 (20.8–33.2) | 59.3 (59.2–59.5) | 46.1 (35.5–47.9) |  |  | 0 | 0 |
| slider-sine-play | 5 |  | 60 | 16.8 | 59.6 (59.6–59.8) | 38.4 (26.9–43.5) |  |  | 0 | 1492.3 (1491.6–1504.5) |
| slider-family-drag | 5 | 59.5 (59.3–59.8) | 59.5 (59.3–59.8) | 28.9 (20.8–32.8) | 59.4 (59.3–59.5) | 43.3 (34.3–47.7) |  |  | 0 | 0 |
| slider-family-play | 5 |  | 60 | 16.8 | 59.8 (59.6–59.8) | 38.6 (29.5–47.4) |  |  | 0 | 1496 (1493.4–1505) |
| slider-roots-drag | 5 | 59.6 (59.5–59.7) | 59.6 (59.5–59.7) | 29.4 (23.6–34.2) | 59.3 (59.2–59.5) | 43.9 (39.3–49) |  |  | 0 | 0 |
| slider-roots-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 32 (29.9–39) |  |  | 0 | 1497.2 (1495–1504.1) |
| slider-piecewise-drag | 5 | 59.3 (58.4–59.6) | 59.3 (58.4–59.6) | 32 (28.3–33.4) | 59.3 (58.3–59.4) | 44.2 (35–47.6) |  |  | 0 | 0 |
| slider-piecewise-play | 5 |  | 60.1 (60–60.1) | 16.8 | 55.6 (55.6–56) | 133.3 (116.7–133.3) |  |  | 0 | 1499.5 (1497.1–1504.5) |
| slider-parametric-drag | 5 | 59.5 (59.3–59.6) | 59.5 (59.3–59.6) | 31.7 (21.6–34.3) | 59.3 (59.2–59.5) | 46.3 (36.7–49.8) |  |  | 0 | 0 |
| slider-parametric-play | 5 |  | 60 (59.9–60.1) | 16.8 | 59.8 | 26.8 (23.9–33.1) |  |  | 0 | 1496.7 (1491.1–1505.3) |
| slider-polar-drag | 5 | 59.5 (59.3–59.5) | 59.5 (59.3–59.5) | 31 (21.4–34.1) | 59.3 (59.2–59.5) | 45.2 (36.3–48.3) |  |  | 0 | 0 |
| slider-polar-play | 5 |  | 60 | 16.8 | 59.6 (59.6–59.8) | 37.3 (23.9–39) |  |  | 0 | 1503.1 (1489.5–1504.1) |
| slider-circle-drag | 5 | 59.5 (59.5–59.8) | 59.5 (59.5–59.8) | 33.2 (20–36.7) | 59.2 (59.2–59.5) | 47 (35.5–51.5) |  |  | 0 | 0 |
| slider-circle-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 34.9 (27–38.5) |  |  | 0 | 1500 (1492.8–1503) |
| slider-implicit-nested-log-drag | 5 | 59.6 (59.3–59.8) | 59.6 (59.3–59.8) | 32 (19.2–33.9) | 59.3 (59.2–59.5) | 46.8 (34.3–49.4) |  |  | 0 | 0 |
| slider-implicit-nested-log-play | 5 |  | 60.1 (60–60.1) | 16.8 | 59.8 | 32.1 (23.2–33.7) |  |  | 0 | 1498.2 (1494.2–1505) |
| slider-inequality-drag | 5 | 59.3 (59.3–59.8) | 59.3 (59.3–59.8) | 32.9 (20.9–34.1) | 59.3 (59.2–59.5) | 47.4 (36.8–48.4) |  |  | 0 | 0 |
| slider-inequality-play | 5 |  | 60 (59.9–60.1) | 16.8 | 59.6 (59.6–59.8) | 37.4 (28.5–39.8) |  |  | 0 | 1502 (1491.7–1505) |
| slider-complex-drag | 5 | 59.6 (59.5–59.8) | 59.6 (59.5–59.8) | 23.2 (22–34.7) | 59.4 (59.2–59.5) | 38.5 (37.5–49.7) |  |  | 0 | 0 |
| slider-complex-play | 5 |  | 60 (60–60.1) | 16.8 | 59.6 (59.6–59.8) | 38.4 (32.4–41.2) |  |  | 0 | 1498.3 (1490.1–1504.2) |

geogebra, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 1x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 20.1 (20–20.1) | 20.1 (20–20.4) | 83.3 (83.3–83.4) | 20.1 (20–20.1) | 100 (83.3–100) |  |  | 0 | 0 |
| slider-level-play | 5 | 6.2 | 6.2 (6.2–6.3) | 183.4 | 6.2 | 183.3 |  |  | 0 | 0 |
| slider-sine-drag | 5 | 20 (20–20.1) | 40 (39.7–40.8) | 66.6 (50–66.7) | 20 (19.7–20.1) | 83.3 (69.7–89.2) |  |  | 0 | 0 |
| slider-sine-play | 5 | 6.3 (6.3–6.6) | 12.5 (12.5–13.3) | 183.4 (166.7–216.7) | 6.3 (6.2–6.5) | 216.7 (183.3–250) |  |  | 0 | 0 (0–41.4) |
| slider-family-drag | 5 | 20 (19.6–20) | 40 (39.3–43.2) | 50 (50–66.7) | 20 (19.6–20) | 83.3 (69.7–96.6) |  |  | 0 | 0 |
| slider-family-play | 5 | 6.5 (6.3–6.7) | 13 (12.6–13.3) | 166.7 (166.7–183.3) | 6.5 (6.3–6.5) | 183.3 |  |  | 0 | 0 (0–40.2) |
| slider-roots-drag | 5 | 20 (19.9–20.1) | 39.9 (38.4–40.2) | 50.1 (50–50.3) | 20 (19.9–20.1) | 76.4 (71.8–82.9) |  |  | 0 | 0 |
| slider-roots-play | 5 | 6.5 (6.5–6.7) | 13 (13–13.3) | 166.7 (166.6–183.4) | 6.5 (6.5–6.7) | 183.3 |  |  | 0 | 0 |
| slider-piecewise-drag | 5 | 20 (19.9–20) | 20 (19.9–20) | 66.7 (66.6–66.8) | 20 (19.9–20) | 66.7 |  |  | 0 | 0 |
| slider-piecewise-play | 5 | 6.2 | 6.2 | 183.4 (183.3–199.9) | 6.2 (6–6.2) | 183.3 (183.3–200) |  |  | 0 | 0 |
| slider-parametric-drag | 5 | 20 (19.9–20.1) | 20 (19.9–20.1) | 66.7 | 20 (19.7–20.1) | 66.7 (66.7–83.3) |  |  | 0 | 0 |
| slider-parametric-play | 5 | 6.2 | 6.2 | 183.4 (183.3–200) | 6.2 (6–6.2) | 183.3 (183.3–200) |  |  | 0 | 0 |
| slider-polar-drag | 5 | 20 (20–20.1) | 20 (20–20.1) | 66.6 (66.6–66.8) | 20 (20–20.1) | 66.7 |  |  | 0 | 0 |
| slider-polar-play | 5 | 6.2 | 6.2 | 183.4 (183.4–200) | 6.2 (6–6.2) | 183.3 (183.3–200) |  |  | 0 | 0 (0–10.9) |
| slider-circle-drag | 5 | 20 (20–20.1) | 20 (20–20.1) | 66.7 (66.6–66.8) | 20 (20–20.1) | 66.7 |  |  | 0 | 0 |
| slider-circle-play | 5 | 6.2 | 6.2 | 183.4 (183.4–200) | 6 (6–6.2) | 183.3 (183.3–200) |  |  | 0 | 0 |
| slider-implicit-nested-log-drag | 5 | 19.5 (19.4–19.8) | 38.6 (37.8–39.3) | 66.6 (50–83.3) | 19.1 (19.1–19.8) | 94.8 (89.7–106.7) |  |  | 0 (0–58) | 0 (0–25.6) |
| slider-implicit-nested-log-play | 5 | 6.1 (6–6.3) | 12 (11.6–12.4) | 183.4 (183.3–200) | 6 (5.8–6.2) | 200 (200–216.7) |  |  | 0 | 0 (0–51.4) |
| slider-inequality-drag | 5 | 20 (19.9–20) | 20.3 | 66.7 (66.6–76.2) | 20 | 83.3 (71.6–83.3) |  |  | 0 | 0 |
| slider-inequality-play | 5 | 6.2 | 6.3 (6.2–7) | 183.4 (183.3–200) | 6.2 | 183.3 (183.3–200) |  |  | 0 | 0 |
| slider-complex-drag | 0 | failed: GeoGebra Graphing cannot draw this scenario | | | | | | | | |
| slider-complex-play | 0 | failed: GeoGebra Graphing cannot draw this scenario | | | | | | | | |

## Sliders, processor slowed four times

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 4x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 19.9 (19.8–19.9) | 1 (0.7–1) | 3016.5 (3015.7–3016.7) | 1 (1–1.3) | 2978.3 (2971.2–2997.4) | 34.6 (33.3–37.2) | 0.03 | 0 | 475.4 (472.9–485.2) |
| slider-level-play | 5 | 3.1 (2.8–3.3) | 6.5 (6–6.8) | 283.4 (283.3–283.4) | 7.8 (6.5–8.6) | 266.7 | 87.7 (86.9–88.4) | 1 | 0 | 496.8 (495.7–500.7) |
| slider-sine-drag | 5 | 19.9 (19.9–20) | 1 (0.7–1) | 3016.5 (3014.6–3016.6) | 1.3 (1–1.3) | 2979.8 (2966.1–2992) |  |  | 0 | 485.5 (482.2–491.6) |
| slider-sine-play | 5 | 2.8 (2.8–3.1) | 6 (5.9–6.4) | 283.4 | 9.9 (9.1–11) | 200 |  |  | 0 | 512.1 (507–516.5) |
| slider-family-drag | 5 | 19.9 (19.8–19.9) | 1 | 3016.5 (2999.8–3016.6) | 1.3 (1–1.3) | 2979.5 (2964–2999.9) |  |  | 0 | 477 (473.1–489.5) |
| slider-family-play | 5 | 3.1 (2.9–3.1) | 6.5 (6–6.7) | 283.4 (283.3–283.4) | 10.9 (10.1–11.1) | 200 |  |  | 0 | 499.9 (497–501.1) |
| slider-roots-drag | 5 | 20 (19.9–20) | 0 (0–0.3) | 3054.6 (3051.7–3060.9) | 0.3 | 3016.2 (3015.5–3020.9) |  |  | 0 | 470 (467.8–470.9) |
| slider-roots-play | 5 | 2.6 (2.3–2.8) | 5.6 (5.1–5.7) | 350.1 (350–366.7) | 26.5 (24.9–28.3) | 116.7 |  |  | 0 | 498.5 (497.2–504.9) |
| slider-piecewise-drag | 5 | 19.9 (19.8–20) | 0.3 (0.3–0.7) | 3015 (2999.9–3033.1) | 1.3 (1.3–1.6) | 2971.2 (2964.8–2990.3) |  |  | 0 | 487 (467–493.8) |
| slider-piecewise-play | 5 | 2.9 (2.8–3.1) | 6.2 (5.9–6.7) | 283.4 (283.3–283.4) | 10.1 (9.5–10.8) | 200 |  |  | 0 | 499.1 (490.6–507.8) |
| slider-parametric-drag | 5 | 19.9 (19.8–20) | 1 | 3016.4 (2999.8–3016.6) | 1 | 2994.2 (2964.8–2997.6) |  |  | 0 | 480.1 (476.3–497.4) |
| slider-parametric-play | 5 | 3.1 (2.8–3.3) | 6.5 (6–6.9) | 283.4 (283.3–283.4) | 11.1 (10–11.4) | 200 |  |  | 0 | 501.3 (0–510.9) |
| slider-polar-drag | 5 | 19.9 (19.9–20) | 1 (0.7–1) | 3016.5 (2999.8–3016.6) | 1 (1–1.3) | 2981.9 (2963.1–2993.5) |  |  | 0 | 479 (473.2–496.3) |
| slider-polar-play | 5 | 3.1 (3.1–3.4) | 6.7 (6.7–7) | 283.3 (266.8–283.4) | 10.9 (10.8–11.7) | 200 |  |  | 0 | 499 (497.4–500.9) |
| slider-circle-drag | 5 | 19.9 (19.8–20) | 20.7 (20.3–20.9) | 66.7 (66.7–66.8) | 21.2 (20.8–21.3) | 66.7 |  |  | 0 | 545.7 (540–559) |
| slider-circle-play | 5 | 2.8 | 13.4 (13–13.9) | 183.4 (183.3–183.5) | 15 (12.1–16) | 183.3 (183.3–250) |  |  | 0 | 547.3 (543.4–558.5) |
| slider-implicit-nested-log-drag | 5 | 19.9 (19.9–20) | 20.8 (20.3–20.9) | 66.8 (66.7–66.8) | 21.2 (20.8–21.3) | 66.7 |  |  | 0 | 562.3 (556.4–574) |
| slider-implicit-nested-log-play | 5 | 2.8 | 13.4 (12.6–13.7) | 166.7 (166.7–183.3) | 17.1 (16.1–18.4) | 166.7 (166.7–183.3) |  |  | 0 | 593.1 (585–605.2) |
| slider-inequality-drag | 5 | 20 (19.9–20) | 20.6 (20.6–20.9) | 66.8 (66.7–66.8) | 20.6 (20.5–21.3) | 66.7 |  |  | 0 | 525.1 (514.3–531.8) |
| slider-inequality-play | 5 | 2.8 | 13.1 (12.9–13.2) | 199.9 (183.4–200) | 9.9 (9–11.9) | 266.7 (250–266.7) |  |  | 0 | 535.9 (534.7–548.8) |
| slider-complex-drag | 5 | 19.9 (19.8–19.9) | 21.2 (20.8–21.4) | 66.7 (66.6–66.7) | 24.7 (24.4–25) | 66.7 |  |  | 0 | 952.4 (922.5–974.3) |
| slider-complex-play | 5 | 1 | 7.5 (7.3–7.7) | 600 (600–616.7) | 6 (5.9–6.3) | 666.6 (650–666.6) |  |  | 0 | 976.3 (853.6–990.1) |

equation-io, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 4x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 59.3 (59–59.5) | 59.3 (59–59.5) | 32.3 (22.7–38.8) | 59.2 (59–59.5) | 46.1 (34.5–49.4) |  |  | 0 | 0 |
| slider-level-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 34.3 (27.7–39.1) |  |  | 0 | 1499.6 (1494.5–1504.3) |
| slider-sine-drag | 5 | 59.3 (59.3–59.4) | 59.3 (59.3–59.4) | 28.9 (25.4–31) | 59.4 (59.2–59.4) | 43.8 (35.5–46.5) |  |  | 0 | 0 |
| slider-sine-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 | 30.6 (20.4–33.4) |  |  | 0 | 1497.1 (1493.8–1502.3) |
| slider-family-drag | 5 | 59.3 (59–59.4) | 59.3 (59–59.4) | 31.3 (25.9–39.4) | 59.3 (59–59.4) | 44.9 (40.6–47.9) |  |  | 0 | 0 |
| slider-family-play | 5 |  | 60.1 (59.5–60.1) | 16.8 (16.8–66.7) | 59.8 (59.1–59.8) | 33.7 (31.9–83.3) |  |  | 0 | 1497.6 (1495.1–1500.2) |
| slider-roots-drag | 5 | 59.3 (58.9–59.5) | 59.3 (58.9–59.5) | 33.9 (21.6–39.3) | 59.3 (58.9–59.5) | 47.1 (34.9–49.4) |  |  | 0 | 0 |
| slider-roots-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 32.2 (28.7–40.1) |  |  | 0 | 1498 (1493.7–1505.3) |
| slider-piecewise-drag | 5 | 59.3 (59.1–59.5) | 59.3 (59.1–59.5) | 27.9 (24.4–33.8) | 59.3 (59.2–59.4) | 43.4 (39.4–49) |  |  | 0 | 0 |
| slider-piecewise-play | 5 |  | 60 (60–60.1) | 16.8 | 54.8 (54.6–55) | 133.3 |  |  | 0 | 1495.9 (1490.5–1506.2) |
| slider-parametric-drag | 5 | 59.3 (59.2–59.4) | 59.3 (59.2–59.4) | 31.9 (26.2–38.9) | 59.3 (59.2–59.4) | 42.6 (34–47.5) |  |  | 0 | 0 |
| slider-parametric-play | 5 |  | 60.1 (60–60.1) | 16.8 | 59.8 | 33.9 (30.5–35.3) |  |  | 0 | 1498.8 (1495.9–1500.5) |
| slider-polar-drag | 5 | 59.3 | 59.3 | 31 (29.3–31.1) | 59.3 (59–59.3) | 44.8 (44.5–45.4) |  |  | 0 | 0 |
| slider-polar-play | 5 |  | 60.1 (60–60.1) | 16.8 | 59.8 | 33.7 (29.5–35.6) |  |  | 0 | 1498.7 (1495.6–1501.8) |
| slider-circle-drag | 5 | 59.3 (59.2–59.4) | 59.3 (59.2–59.4) | 31.5 (24.4–32.8) | 59.3 (59.3–59.4) | 46.9 (39.5–47.4) |  |  | 0 | 0 |
| slider-circle-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 33.3 (28.7–36.8) |  |  | 0 | 1498 (1493.7–1502.3) |
| slider-implicit-nested-log-drag | 5 | 59.4 (58.9–59.5) | 59.4 (58.9–59.5) | 26.2 (23.2–40.3) | 59.4 (58.9–59.5) | 41.4 (37.8–48.2) |  |  | 0 | 0 |
| slider-implicit-nested-log-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 | 30.4 (30–33.4) |  |  | 0 | 1496.7 (1495.7–1499.6) |
| slider-inequality-drag | 5 | 59.2 (55–59.6) | 59.2 (55–59.6) | 33.7 (31.1–216.6) | 59.2 (55–59.3) | 49.2 (45.8–216.7) |  |  | 0 | 0 |
| slider-inequality-play | 5 |  | 60 (47.3–60) | 16.8 (16.8–749.9) | 59.8 (46.8–59.8) | 36.2 (28.5–750) |  |  | 0 (0–148) | 1498.5 (1494.3–1501.7) |
| slider-complex-drag | 5 | 59.3 (57.7–59.5) | 59.3 (57.7–59.5) | 30.9 (22.8–33.4) | 59.3 (57.7–59.5) | 46.4 (34.2–50) |  |  | 0 | 0 |
| slider-complex-play | 5 |  | 60 (60–60.1) | 16.8 | 59.8 (59.6–59.8) | 36.2 (34.8–38.5) |  |  | 0 | 1502.2 (1499–1505.4) |

geogebra, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 4x, 5 repeat(s)

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-level-drag | 5 | 18.3 (18.1–19.8) | 28.9 (27.3–29.5) | 83.3 (83.3–83.4) | 16.7 (15.2–17.8) | 100 (88–116.7) |  |  | 56 (52–87) | 0 |
| slider-level-play | 5 | 6.3 (6.3–6.5) | 12 (11.6–12.6) | 199.9 (183.3–216.6) | 6.3 (6.3–6.5) | 216.7 (200–250) |  |  | 0 | 0 |
| slider-sine-drag | 5 | 8.1 (8–8.7) | 13.7 (12.5–14.2) | 150 (133.4–183.4) | 7.5 (6.8–8.1) | 200 (153.1–283.3) |  |  | 149 (136–166) | 4.5 (0–24.9) |
| slider-sine-play | 5 | 5.8 (5.7–6) | 10.2 (9.3–10.5) | 266.7 (250–299.9) | 5.7 (0–5.8) | 300 (266.7–6009.3) |  |  | 0 | 0 (0–98) |
| slider-family-drag | 5 | 9.6 (9.3–10.7) | 15.4 (14.7–16.9) | 116.7 (116.7–166.7) | 9.1 (9–9.4) | 150 (150–166.7) |  |  | 122 (121–124) | 6 (0–20.4) |
| slider-family-play | 5 | 5.9 (5.8–5.9) | 11.3 (11–11.7) | 200 (150.1–249.9) | 5.8 (5.8–5.9) | 250 (239.1–266.7) |  |  | 0 | 0 |
| slider-roots-drag | 5 | 10.7 (10.4–11.8) | 18.6 (17.1–19.6) | 100.1 (100–133.3) | 9.9 (9.5–10.2) | 161.3 (123.8–183.3) |  |  | 112 (106–117) | 0 (0–18.2) |
| slider-roots-play | 5 | 5.8 (5.8–6) | 11.3 (10.5–11.6) | 183.3 (183.3–216.7) | 5.8 | 250 (237–250) |  |  | 0 | 0 (0–77.2) |
| slider-piecewise-drag | 5 | 19.9 (19.8–19.9) | 20.1 (19.9–20.2) | 83.4 (73.3–83.4) | 18.6 (17.8–19.2) | 88.6 (83.3–100) |  |  | 0 | 0 |
| slider-piecewise-play | 5 | 6.3 | 6.5 (6.5–6.7) | 183.5 (183.3–216.7) | 6.3 (6.1–6.3) | 183.3 (183.3–216.7) |  |  | 0 | 0 |
| slider-parametric-drag | 5 | 19.8 (19.7–19.9) | 19.8 (19.7–19.9) | 83.3 (72.2–83.4) | 19.8 (18.8–19.9) | 100 (83.3–100) |  |  | 0 | 0 |
| slider-parametric-play | 5 | 6.2 (6.1–6.3) | 6.2 (6.1–6.3) | 183.4 (183.3–200) | 6.1 (6.1–6.2) | 183.3 (183.3–200) |  |  | 0 | 0 (0–7.4) |
| slider-polar-drag | 5 | 19.8 (19.8–19.9) | 19.8 (19.8–19.9) | 89.1 (83.2–96.7) | 19.5 (19.1–19.5) | 116.7 (100–116.7) |  |  | 0 | 0 |
| slider-polar-play | 5 | 6.3 | 6.3 (6.3–6.5) | 183.3 (183.3–183.4) | 6.3 (6.2–6.3) | 183.3 |  |  | 0 | 0 |
| slider-circle-drag | 5 | 19.9 (19.8–19.9) | 19.9 (19.8–19.9) | 83.4 (77.9–99.9) | 19.9 (19.4–19.9) | 100 (83.3–100) |  |  | 0 | 0 |
| slider-circle-play | 5 | 6.2 | 6.2 (6–6.2) | 200 (183.3–200) | 6.2 (6–6.2) | 200 (183.3–200) |  |  | 0 | 0 (0–5.3) |
| slider-implicit-nested-log-drag | 5 | 6.4 (6.3–7) | 11.9 (10.9–12.2) | 166.7 (166.7–216.6) | 6.4 (6.3–6.7) | 228.8 (219.7–239.5) |  |  | 180 (176–188) | 0 (0–26.5) |
| slider-implicit-nested-log-play | 5 | 5.7 (5.6–5.8) | 10.8 (10.7–11) | 216.6 (200–216.7) | 5.5 (5.4–5.7) | 333.3 (316.7–333.3) |  |  | 0 | 0 (0–125.9) |
| slider-inequality-drag | 5 | 18.6 (18.2–18.9) | 26.4 (24.6–27.5) | 83.4 (66.7–147.5) | 18.3 (16.4–18.4) | 113.6 (105.9–123.2) |  |  | 60 (58–89) | 0 |
| slider-inequality-play | 5 | 6.3 (6.3–6.5) | 11.3 (11–11.3) | 183.4 (183.3–233.3) | 6.3 | 216.7 (200–216.7) |  |  | 0 | 0 (0–25.9) |
| slider-complex-drag | 0 | failed: GeoGebra Graphing cannot draw this scenario | | | | | | | | |
| slider-complex-play | 0 | failed: GeoGebra Graphing cannot draw this scenario | | | | | | | | |

One repeat of GeoGebra's `slider-sine-play` in this table was in flight when the computer went to sleep, and its screen recording is empty (the 0 and the 6009 ms in that row's brackets). The case was run again afterwards, five repeats:

| Case | Runs | Value changes/s | Pictures/s | Longest wait (ms) | On screen/s | Longest wait on screen (ms) | Value to picture, median (ms) | Values shown | Longest task (ms) | Last picture after the end (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| slider-sine-play | 5 | 5.9 (5.7–6) | 10.6 (10.1–11) | 266.6 (233.4–316.6) | 5.8 (5.6–5.9) | 283.3 (250–416.6) |  |  | 0 | 0 (0–108.8) |

## Still graphs: time to a picture

Our grapher: **first picture** is the first frame with the graph drawn after the row is entered; **finished picture** is when the status reads Ready and no new picture has come for 1.2 s.

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 1x, 5 repeat(s)

| Case | Runs | First picture (ms) | Finished picture (ms) | Longest task (ms) |
| --- | --- | --- | --- | --- |
| static-level | 5 | 32.2 (28.5–37.7) | 542.2 (540.9–550.1) | 0 |
| static-sine | 5 | 32.7 (30.6–35.7) | 544.9 (543.9–548.5) | 0 |
| static-family | 5 | 42 (37.2–43.3) | 548.4 (544.6–551.2) | 0 |
| static-roots | 5 | 36.3 (34.8–43.4) | 546.8 (545.9–550.9) | 0 |
| static-piecewise | 5 | 53.6 (48.2–61.4) | 557.6 (554–560.5) | 0 |
| static-parametric | 5 | 36.1 (34.4–41.9) | 546.2 (542.1–553.8) | 0 |
| static-polar | 5 | 35.7 (32.9–46) | 546.6 (540.7–552.4) | 0 |
| static-circle | 5 | 63.6 (48.9–222.1) | 598.4 (589.4–600.8) | 0 (0–172) |
| static-implicit-nested-log | 5 | 60.9 (52.5–113.6) | 627.6 (612.1–649) | 0 (0–71) |
| static-inequality | 5 | 56 (46–160.3) | 562.5 (555.2–570) | 0 (0–118) |
| static-complex | 5 | 435.1 (428.8–438.8) | 2226.2 (2213.6–2249.3) | 0 (0–83) |

calcwiz, ANGLE (NVIDIA Corporation, NVIDIA GeForce RTX 5070 Ti/PCIe/SSE2, OpenGL ES 3.2), headless, processor slowed 4x, 5 repeat(s)

| Case | Runs | First picture (ms) | Finished picture (ms) | Longest task (ms) |
| --- | --- | --- | --- | --- |
| static-level | 5 | 75.2 (73.5–82.2) | 561 (558.4–564.2) | 0 |
| static-sine | 5 | 82.3 (79.3–92.1) | 569.3 (564.8–571.3) | 0 |
| static-family | 5 | 91.1 (87.3–96.6) | 571.2 (568.4–574.6) | 51 (0–51) |
| static-roots | 5 | 87.2 (83.6–90.8) | 570.2 (566.8–572.4) | 0 (0–51) |
| static-piecewise | 5 | 125.3 (120.8–126) | 591.9 (588.7–594.3) | 67 (66–70) |
| static-parametric | 5 | 89.8 (83.1–92.2) | 574.6 (568.6–577.2) | 51 (0–53) |
| static-polar | 5 | 87 (80.9–90.2) | 570.5 (565.5–581.6) | 0 |
| static-circle | 5 | 98.2 (95.7–104.8) | 621.5 (616–636.9) | 59 (56–172) |
| static-implicit-nested-log | 5 | 105.7 (102.3–109) | 656.5 (653.1–657.2) | 61 (59–218) |
| static-inequality | 5 | 95.2 (93.3–98.2) | 589.5 (581.2–593.5) | 53 (0–71) |
| static-complex | 5 | 489.8 (488.4–497.1) | 2381.6 (2354.7–2404.2) | 71 (70–233) |

Graphest command-line renderer, 1012 by 596 pixels, 5 repeat(s); the time includes starting the program

| Case | Runs | Finished picture (ms) |
| --- | --- | --- |
| static-level | 5 | 16.9 (15.6–17.3) |
| static-sine | 5 | 19.9 (19.7–20) |
| static-family | 5 | 47.5 (47.1–51) |
| static-roots | 5 | 18.4 (18.3–19.6) |
| static-piecewise | 5 | 87.8 (87.1–88.7) |
| static-parametric | 5 | 20.6 (19.9–25) |
| static-polar | 5 | 1043.5 (1041.8–1074.7) |
| static-circle | 5 | 19.9 (18.4–21.8) |
| static-implicit-nested-log | 5 | 74 (70.8–75) |
| static-inequality | 5 | 29.8 (27.1–34.6) |
| static-complex | 0 | failed: Graphest cannot draw this scenario |
