# Completion report — W0C-2 PARITY1

Date: 2026-12-09. Specification: `docs/architecture/equation/w0c2-parity1-spec.md` (§6 results).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

Wave 0's last gate: switch the Equation page to Rust through the shared loader, prove parity on all 3,080 corpus runs on the same parsed problems, and retire the TypeScript engine. One pull request on a new branch, `claude/w0c2-parity1`, from `main`; the user merges.

The user decided (2026-12-09):
- **Complex support linked to Graphing** is left as it is: `numeric/complex-sampling` and Graphing's complex mode stay until the user rebuilds them with the Graphing agent and says so (first "drop it", then "leave it, sorry i was hasty"; recorded in open questions).
- **The page's own reading** is checked: the whole corpus through the binder and the bridge, on both engines, before TypeScript is deleted.
- **PORT4's 53 slow runs** are not run; all stay parked until SLOWRUNS1 (closes the open question).
- **The golden step** builds the input, Integration and Equation modules first.

## What was built

1. **Records:** the spec, the roadmap row, decisions, open and closed questions, current state.
2. **The page's reading on both engines:** the referee read every corpus row as the page does (binder, `lowerProblem`, the corpus's targets or automatic ones, `problemRecord`): 2,764 requests named `page/<id>/<domain>`, 125 rows blocked or refused, the 66 parked runs left out. They became frozen response vectors, checked in both modes natively and in both WebAssembly builds, and in the engine check (Node and Chromium).
3. **The page on Rust:** `tools/build-equation-wasm.mjs`, `src/lib/new-equation/engine.ts`, `engine-pool.ts`, `engine-node.ts`, `runtime.ts` around the pool (Stop through the pool, only a current preview shown, schema 7 checked, no TypeScript fallback), the warm-up when an Equation tab exists, the golden cases and `tools/website-examples.ts` on the Node engine, `page-isolation.test.ts`.
4. **The TypeScript engine retired:** 197 files deleted, `numeric/complex-sampling` kept (Graphing's). The TypeScript-only tools retired (referee, recorders, harvest, bench's TypeScript side, `equation-parity` runner and report, the slow-case probe, seam 1's compare, SPIKE1's kernel bundle). Seam 1's check is replaced by `src/lib/new-equation/bridge/page-reading.test.ts`, which re-reads the corpus and compares with the recorded `page/…` requests (AGENTS.md updated). Two W0C-1 spec §9 rows close.
5. **The slow runs re-keyed:** PORT3's 10 runs under 1 s in WebAssembly back in the ordinary file as recorded lines (group A still stopped); 56 stay parked. The parity report, the mutation checks and the records.

## Results

- **Parity:** 2,904 old-reader runs and 2,764 page-read runs byte for byte, natively with both digit sizes and in both WebAssembly builds; 1 run equal by meaning in each reading (L1257 over ℂ, a V8 float guess); 176 runs the old reader cannot read make no request. No run better or worse on the ladder.
- **The vectors:** 5,695 lines, 5,693 byte for byte and 2 by meaning; work 93,253,224,282, allocation 2,608,760,081, digest `c4b89548fc61f78e`.
- **The page:** Playwright's 8 Equation specs and a WebKitGTK 2.52 smoke pass; the golden corpus passes 16 of 16, ending `main`'s red golden step.
- **Mutations:** 6 of 6 caught.

## Agent choices (not user decisions)

- A memory stop reads "Stopped: the engine ran out of memory." with the title "Stopped" (spec §4).
- The page-reading test keeps the 66 parked names in the test itself, so it does not depend on the slow file's contents.
- The slow file's outputs pin keeps the 66 runs' value of 2026-12-09; re-pinning it would mean running the parked runs.

## Not done, by the user's standing instructions

Integration's lanes, Notebook, the crusher cases and every parked slow run were not run.

## Left open

- The bundle budget check (`npm run test:bundle-size`, not in CI) fails on `main` too: eager JavaScript 2,377 kB against a 2,148 kB budget.
- SLOWRUNS1 (the 56 parked runs), and the complex support linked to Graphing (the user's call).
