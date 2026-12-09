# GRAPH-MOTION1, M3 results: the finished picture, and typing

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

- `tools/graph-bench`, real Chrome 158 without a window, on the built app, the same graphics card as before; five repeats; medians, with the range in brackets. Ours and Equation.io in one run on the gate's final code, 2026-12-09; "slowed" is Chrome's four-times processor slowdown.
- **Still graphs** (suite `static`): the graph is empty, then the scenario's row is typed in one step (as a paste). The screen recording gives the time to the first change and to the last change; a graph counts as finished when nothing has changed for 1.2 s. The same measure for both tools; for ours the page's own marks are given beside it. Editors, toolbars and status texts are made transparent so that a caret is not counted.
- **After a release** (suite `sliders`, the eleven drag scenarios): the time from the end of the drag to the last change on screen.
- 440 runs in all. None of ours failed. Five of Equation.io's 110 still-graph runs failed in the harness: the typed row did not take ("the screen did not change"); their scenarios have four repeats instead of five.
- The bar (user, 2026-12-09): equal to Equation.io in the same run.
- Short runs found the problems first; this is the gate's one full run.

## Before and after, ours (full speed, the page's own marks)

| | GRAPH-E0 stage 2 and M1 | M3 |
| --- | --- | --- |
| Finished picture after a typed change, the seven sampled curves | about 545 ms, whatever the graph | 37 to 58 ms |
| Last picture after a slider release, the seven sampled curves | about 510 ms | 19 to 27 ms |
| The same for the circle, the nested-log curve and the inequality | 544 to 592 ms | 60 to 143 ms |
| The complex colouring after a release | about 930 ms | about 650 ms |
| The complex colouring after a typed change | about 2.2 s | about 2.0 s (its own work) |

## Ours beside Equation.io

### Still graphs: a typed change, full speed

| Scenario | First change on screen (ms): ours | Equation.io | Last change on screen (ms): ours | Equation.io | Ours, in the page: first picture (ms) | finished picture (ms) |
| --- | --- | --- | --- | --- | --- | --- |
| level | 36 (35–41) | 72 (57–77) | 53 (52–74) | 72 (57–77) | 27 (24–30) | 37 (34–40) |
| sine | 34 (24–38) | 74 (56–83) | 84 (74–88) | 74 (56–83) | 30 (28–34) | 42 (39–46) |
| family | 31 (25–45) | 81 (60–83) | 80 (75–85) | 81 (60–83) | 33 (31–41) | 44 (42–50) |
| roots | 40 (30–40) | 75 (63–87) | 81 (73–107) | 75 (63–87) | 31 (28–36) | 42 (39–48) |
| piecewise | 43 (38–52) | 77 (56–87) | 114 (109–121) | 77 (56–87) | 46 (41–47) | 58 (53–59) |
| parametric | 44 (39–47) | 66 (59–78) | 77 (72–80) | 66 (59–78) | 34 (27–38) | 46 (39–50) |
| polar | 40 (34–46) | 74 (71–88) | 79 (54–107) | 74 (71–88) | 32 (27–33) | 42 (37–45) |
| circle | 41 (30–48) | 79 (62–86) | 292 (258–480) | 79 (62–86) | 63 (53–208) | 131 (110–283) |
| implicit-nested-log | 42 (31–47) | 81 (58–82) | 375 (348–566) | 81 (58–82) | 61 (54–248) | 178 (168–369) |
| inequality | 31 (25–42) | 76 (57–95) | 197 (113–475) | 76 (57–95) | 46 (40–248) | 84 (66–277) |
| complex | 42 (39–47) | 67 (55–80) | 2196 (2172–2223) | 67 (55–80) | 812 (800–828) | 1996 (1970–2023) |

### Still graphs: a typed change, slowed four times

| Scenario | First change on screen (ms): ours | Equation.io | Last change on screen (ms): ours | Equation.io | Ours, in the page: first picture (ms) | finished picture (ms) |
| --- | --- | --- | --- | --- | --- | --- |
| level | 79 (74–88) | 114 (107–121) | 142 (121–150) | 114 (107–121) | 89 (83–92) | 100 (94–104) |
| sine | 81 (79–88) | 116 (91–121) | 181 (179–188) | 116 (91–121) | 95 (95–97) | 111 (109–113) |
| family | 85 (78–92) | 112 (107–122) | 154 (145–208) | 112 (107–122) | 97 (95–102) | 110 (106–117) |
| roots | 85 (82–92) | 119 (114–120) | 175 (148–185) | 119 (114–120) | 99 (95–100) | 112 (107–114) |
| piecewise | 112 (105–121) | 115 (107–122) | 172 (165–178) | 115 (107–122) | 137 (128–139) | 150 (141–151) |
| parametric | 94 (80–98) | 111 (107–119) | 164 (146–194) | 111 (107–119) | 102 (98–112) | 118 (111–132) |
| polar | 90 (82–97) | 113 (108–123) | 156 (149–180) | 113 (108–123) | 98 (94–101) | 110 (106–112) |
| circle | 92 (87–98) | 113 (92–123) | 348 (292–377) | 113 (92–123) | 112 (109–116) | 194 (182–219) |
| implicit-nested-log | 95 (90–102) | 113 (92–116) | 425 (418–528) | 113 (92–116) | 148 (143–247) | 237 (229–338) |
| inequality | 88 (87–102) | 113 (110–121) | 238 (237–289) | 113 (110–121) | 108 (99–109) | 230 (217–284) |
| complex | 108 (105–114) | 114 (109–122) | 2262 (2256–2271) | 114 (109–122) | 883 (878–890) | 2064 (2057–2070) |

### After a slider is released, full speed

| Scenario | Last screen change after the release (ms): ours | Equation.io | Ours, in the page: last picture (ms) | While dragging, screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 40 (36–43) | 22 (12–29) | 20 (18–21) | 59 (58.8–59.1) | 59.1 (59–59.4) | 16.7 | 16.7 |
| sine | 72 (71–73) | 12 (6–25) | 27 (26–31) | 59 (59–59.1) | 59.3 (59–59.4) | 16.7 | 16.7 |
| family | 40 (38–41) | 11 (0–27) | 20 (19–21) | 58.9 (58.8–59) | 59.3 (59–59.5) | 16.7 | 16.7 |
| roots | 173 (172–220) | 0 (0–24) | 20 (17–22) | 59.2 (43.1–59.4) | 59.2 (59–59.4) | 16.7 (16.7–416.7) | 16.7 |
| piecewise | 54 (34–56) | 23 (12–26) | 19 (16–20) | 58.7 (58.5–59) | 59 (58.9–59.2) | 16.7 | 16.7 |
| parametric | 40 (37–41) | 12 (8–28) | 23 (22–24) | 59 (58.9–59.1) | 59.1 (59–59.5) | 16.7 | 16.7 |
| polar | 40 (39–40) | 22 (4–26) | 21 (20–22) | 58.9 (58.7–59.1) | 59 (55.1–59.2) | 16.7 | 16.7 (16.7–200) |
| circle | 175 (174–224) | 11 (10–28) | 77 (76–93) | 59.3 (59.2–59.4) | 59.1 (40.1–59.4) | 16.7 | 16.7 (16.7–350) |
| implicit-nested-log | 324 (322–325) | 23 (11–26) | 143 (142–144) | 59.3 (59.2–59.4) | 59 (58.9–59.4) | 16.7 | 16.7 |
| inequality | 107 (105–122) | 9 (0–26) | 60 (59–61) | 59.3 (59.2–59.4) | 59.1 (59–59.3) | 16.7 | 16.7 |
| complex | 674 (656–675) | 25 (8–28) | 648 (637–658) | 59.4 (59.3–59.4) | 59.1 (59.1–59.3) | 16.7 | 16.7 |

### After a slider is released, slowed four times

| Scenario | Last screen change after the release (ms): ours | Equation.io | Ours, in the page: last picture (ms) | While dragging, screen changes a second: ours | Equation.io | Longest wait while moving (ms): ours | Equation.io |
| --- | --- | --- | --- | --- | --- | --- | --- |
| level | 50 (43–60) | 6 (0–25) | 14 (12–18) | 58.8 (58.7–58.9) | 59.4 (58.9–59.6) | 16.7 (16.7–33.3) | 16.7 |
| sine | 93 (78–111) | 0 (0–9) | 28 (23–30) | 58.7 (58.4–59.1) | 59.4 (59–59.5) | 16.7 (16.7–33.3) | 16.7 |
| family | 58 (44–90) | 8 (0–25) | 15 (14–20) | 58.7 (58.6–59.1) | 59 (59–59.4) | 16.7 | 16.7 |
| roots | 203 (193–242) | 10 (9–10) | 15 (14–20) | 59.2 (58.9–59.4) | 59 (58.9–59) | 16.7 | 16.7 |
| piecewise | 86 (44–104) | 8 (0–24) | 19 (14–21) | 58.6 (58.5–58.7) | 59 (58.9–59.3) | 16.7 (16.7–33.3) | 16.7 |
| parametric | 93 (78–106) | 0 (0–22) | 27 (21–27) | 58.8 (58.6–59.1) | 59 (58.9–59.5) | 16.7 | 16.7 (16.7–33.3) |
| polar | 78 (44–108) | 10 (9–25) | 26 (15–26) | 59.1 (58.6–59.2) | 59 (58.7–59.1) | 16.7 | 16.7 (16.7–33.3) |
| circle | 238 (236–240) | 24 (0–26) | 82 (82–82) | 59 (58.7–59.1) | 59.1 (58.5–59.5) | 16.7 (16.7–33.3) | 16.7 (16.7–33.3) |
| implicit-nested-log | 336 (324–338) | 0 (0–10) | 147 (136–148) | 58.9 (58.6–59) | 59.3 (58.9–59.6) | 16.7 (16.7–33.3) | 16.7 |
| inequality | 207 (201–237) | 0 (0–24) | 74 (69–81) | 58.9 (58.6–59) | 59.2 (59–59.5) | 16.7 (16.7–33.3) | 16.7 |
| complex | 690 (680–711) | 9 (9–12) | 668 (659–688) | 58.8 (58.6–59.3) | 59.1 (59–59.1) | 33.3 (16.7–33.3) | 16.7 |
## Against the bar

- **First picture after a typed change:** ours is on screen before Equation.io's on all eleven scenarios at both speeds (31 to 44 ms against 66 to 81 ms at full speed; 79 to 112 ms against 111 to 119 ms slowed).
- **Finished picture, the seven sampled curves:** at full speed within 10 ms of Equation.io on six (53 to 84 ms against 66 to 81 ms) and 37 ms later on the piecewise curve. Slowed, 30 to 65 ms later (142 to 181 ms against 111 to 119 ms). Ours draws twice, the first picture and then the polish, where Equation.io draws once.
- **Finished picture, the circle, the nested-log curve and the inequality:** 197 to 375 ms against about 80 ms. The GPU shows them at once (the first change is at about 40 ms); the sampled curve that completes the picture takes the old sampler 46 to 63 ms for its first pass and 84 to 178 ms to finish, and the GPU layer is created about 160 ms after the row appears. This is work, not a wait.
- **The complex colouring:** about 2.2 s against 67 ms. Its evaluator's own time, as stated in the plan; its replacement is K4.
- **After a release:** Equation.io has nothing left to draw (0 to 25 ms). Ours redraws at the polish quality and brings the markers back: 40 to 72 ms on the sampled curves, 173 ms where markers return (roots), 107 to 324 ms on the three implicit scenarios, about 670 ms for the complex colouring.
- **The drag itself is unchanged** by this gate: 58.7 to 59.4 screen changes a second, one frame as the longest wait by the median. One repeat of ours (roots, full speed) had a single wait of 417 ms and two of Equation.io's (polar 200 ms, circle 350 ms); they are single repeats in consecutive runs and were not examined.

## The first picture is the finer quality: what it costs

The user chose the settled quality for the first picture, so that no wrong picture flashes. On the eleven scenarios the first picture still arrives in 24 to 47 ms in the page. On heavy curves, single runs: `y = sin(10x)` first at about 50 ms and finished at about 135 ms; `y = tan(20x)` about 50 ms and about 240 ms; `y = sin(50x)` about 165 ms and about 270 ms. The settled pass is limited to 1,000 ms per item by the old engine, so on a still heavier curve the first picture can take up to a second.

## Markers and analysis start at the change

They used to wait 260 ms and 240 ms. In the roots scenario, where an item is selected, the markers are back 173 ms after a release (203 ms slowed), and the picture itself was not later for it: the page's last picture comes 20 ms after the release in that scenario as in the others.

## Limits

- Chrome only; one machine. The app runs on WebKitGTK, where frame timing is not verified.
- Equation.io's still-graph times are read from the screen; it has no "finished" signal. Typing into its editor failed in five of 110 runs, cause not examined.
- The times after typing are for a row entered in one step; typing key by key was checked by tests (each change is drawn at once), not timed.
- The old engine's limits remain (sampling 250, 1,000 and 1,500 ms per item, 160,000 samples, 100,000 vertices; the marker search at most 1.5 s; the analysis 600 ms). K6 replaces them. Since this gate the screen says so when the marker search or the analysis stops on its limit.
