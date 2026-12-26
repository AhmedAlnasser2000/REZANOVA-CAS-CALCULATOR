# Completion report — GRAPH-E0: the experience investigation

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

Graphing roadmap step 1 (E0), planned with the user on 2026-12-05 in three question rounds; the decisions are in `.memory/decisions.md` ("GRAPH-E0, the experience investigation"). One pull request, one commit per stage. Route DIRECT; no subagents; no code under `src/`.

## Stage 1 (`backend`): the harness, and our own numbers — complete

**Built.** `tools/graph-bench/` now measures sliders:

- `cases.mjs`: eleven slider scenarios, each as a drag case and a play case (`--suite sliders`); the gesture suite stays the default.
- `instrument.mjs`: marks for the hand's moves on a slider, the value the page shows, and, for the line y = a, the row at which the line is drawn.
- `run.mjs`: the drag (one pointer move about every 16 ms of real time) and play gestures, `--headed`, `--cpu-throttle`, and a summary table.
- `summary.mjs`: the pure summaries, with `summary.test.mjs` and `cases.test.mjs` (`npm run test:graph-bench-unit`).

**Found** (tables in `s1-results.md`):

1. **A continuous drag freezes a CPU-drawn curve.** On the seven scenarios drawn through the worker (the line, sine, the family, roots, piecewise, parametric, polar) the hand changed the value about 20 times a second and the picture was redrawn 0.3 to 1 times a second; the longest wait was the whole 3-second drag. On the line y = a, 3% of the values were ever drawn.
2. **The cause is a timer, not the mathematics.** Every value change waits 80 ms before its preview starts (`PREVIEW_DELAY_MS`, `useGraphWorkspaceController.ts`), and the next change cancels that wait. Values arriving faster than one per 80 ms therefore never draw. An independent read of the page during a drag agreed: the drawn line caught up only when the pointer paused.
3. **GPU-drawn graphs follow the hand.** The circle, the nested-log curve, the inequality and the complex colouring were redrawn about 21 times a second during the drag, as often as the value changed.
4. **Play moves 3 to 4 steps a second, 1 for the complex colouring.** The timer allows 12.5; a step is skipped while the graph is sampling. A sweep of the default range takes 15 to 20 seconds, in jumps of 0.1.
5. **Nothing is busy.** No main-thread task over 50 ms was recorded in any of the 220 runs, and slowing the processor four times changed the numbers little (play 2.9 steps a second against 3.5). The limits are the timers.
6. **After the motion ends** the final picture arrives about half a second later (the 150 ms and 350 ms timers).

**Limits of these numbers.** The drag is a steady 3-second sweep; a hand that pauses for 80 ms lets a picture through. The slider's 61 positions cap a drag at about 20 values a second. Main-thread tasks do not include the worker's own time.

## Stage 2 (`backend`): the other tools — complete

**Built.**

- `run.mjs`: targets `equation-io` and `geogebra` for the slider suite; `--capture`, a recording of the screen itself as one yardstick for every tool (a frame counts when its content differs from the one before, with the tool's moving controls hidden); `--capture-check`; the suite `static` (time to the first and to the finished picture of a still graph).
- `cases.mjs`: each scenario as written in Equation.io, GeoGebra and Graphest; the still-graph cases.
- `instrument.mjs`: canvas strokes, for GeoGebra.
- `graphest-cli.mjs`: times Graphest's command-line renderer on the same relations, bounds and pixel size, and saves an unfinished picture of each.
- Graphest is a registered research mirror (`playground/sources/metadata/graphest.yaml`, `INDEX.md`), pinned to `c2be522` (1.9.1), built from source after the user installed the system build tools.

**Found** (tables in `s2-results.md`; 825 runs, none failed; 45 of them are the complex colouring, which GeoGebra and Graphest cannot draw):

1. **Equation.io shows about 60 new pictures a second in every scenario**, dragged or played, at full speed and slowed four times; the longest wait on screen is about 45 ms. Its slider is continuous, so a drag gives about 59 values a second where ours and GeoGebra's stepped sliders give 20.
2. **GeoGebra, even in its unoptimised developers' mode, shows every value of a drag**: 20 values and 20 screen changes a second, longest wait under 100 ms. Its play moves 6.2 steps a second. Slowed four times its heavier scenarios fall to 6 to 11 values a second with main-thread tasks of 110 to 180 ms; the released build is expected to do better.
3. **Our grapher on the same yardstick:** a dragged CPU-drawn curve changes on screen once a second or less (longest wait 3 s); GPU-drawn graphs change 21 to 25 times a second; play moves 3 to 4 steps a second (1 for the complex colouring). The screen recording agrees with stage 1's counts.
4. **So the order on a drag is Equation.io (59 a second), GeoGebra (20, every value), ours (GPU-drawn 21, CPU-drawn under 1); on play Equation.io (60, continuous), GeoGebra (6.2 steps), ours (3 to 4 steps).** Slowing the processor changes Equation.io and ours little; it is the design of the motion, not the machine, that separates them.
5. **Still graphs:** our first picture comes in 32 to 64 ms (435 ms for the complex colouring) and the finished one at about 545 ms whatever the graph (2.2 s for the complex colouring): the settle and polish timers again. Graphest's proved picture, program start included, takes 17 to 88 ms on nine of the ten relations and 1.04 s on the polar curve.
6. **In our play one step is spread over several frames:** the scene is marked pending, the curve's path is rewritten, then the grid and overlays. About 13 frames a second change something in the page while the curve is rewritten 6 times.

**Not explained yet.** In our `roots` play slowed four times the screen changed 26 times a second while the page's elements changed in 11 frames a second. Stage 3 looks at it.

**Limits.** GeoGebra was measured in developers' mode. Desmos was not measured (the user's own observation stands in). Equation.io's play is a time variable, not a play button, and its polar scenario is written in x and y. Graphest's times include starting the program and it has no motion to measure. The processor slowdown is Chrome's and was not verified to reach our sampling worker; stage 3 times the worker directly. The computer went to sleep once during the runs; the one repeat in flight was run again.

**Conditions changed from the plan.** The runs opened no visible windows (user, 2026-12-07: "can you run them but nowt by disturbing me?"). Chrome without a window uses the same graphics card on this machine, and a recheck of five of stage 1's cases without a window gave the same rates, with waits within one frame of stage 1's.

## Stages 3 to 6, as they stood on 2026-12-08

Not started then: the experiments; the look; the state mock-ups; the report. On 2026-12-08 the user chose to fix the causes found here as their own milestone, GRAPH-MOTION1 (decisions in `.memory/decisions.md`), which also writes K1's frame interface. Stages 1 and 2 go to main in their own pull request; the user decides later whether stage 3 is still needed; the look, the state mock-ups and the report follow on a new branch.

## Stages 4 to 6 (`backend`; records only): the look, the state mock-ups and the report — complete

Done on 2026-12-24 and 2026-12-25 by claude / claude-opus-5-6 / opus-5.6 (live), 3D included (owner, 2026-12-24). Four subagents and one reviewer worked at the owner's request, an exception to the "no subagents" of the plan.

- **Settled by the owner from a mock sheet (2026-12-25):** the seven choices of `docs/architecture/graphing/graphing-look.md` §1, a brighter green, and a setting for the grid's strength.
- **The report:** `look-report.md` (how it was reached) and the look document's §6 (the order of the later parts, and which need the kernel).
- **Settled by question (2026-12-25):** exponent typing, the "Checking…" delay, the slider row and where the grid's strength is remembered (the look document's §7). One question is left open there: the page around the Light background.

Stage 3 was dropped on 2026-12-09. **GRAPH-E0 is complete.** Nothing under `src/` changed.

## Durable memory updated

`.memory/decisions.md`, `.memory/journal/2026-12/2026-12-05.md`, `2026-12-07.md` and `2026-12-08.md`, `.memory/current-state.md` (the Graphing line), this dossier. The merges of #75 and #76 had left two copies of the Graphing line in `current-state.md`, one from each branch; they are joined into one here.
