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

## Stages 2 to 6

Not started: the other tools; the experiments; the look; the state mock-ups; the report with K1's frame interface.

## Durable memory updated

`.memory/decisions.md`, `.memory/journal/2026-12/2026-12-05.md`, `.memory/current-state.md` (the Graphing line), this dossier. The merges of #75 and #76 had left two copies of the Graphing line in `current-state.md`, one from each branch; they are joined into one here.
