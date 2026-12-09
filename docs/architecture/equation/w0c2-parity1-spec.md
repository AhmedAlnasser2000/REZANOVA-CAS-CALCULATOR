# W0C-2 PARITY1: the Equation page on Rust, the TypeScript engine retired

Date: 2026-12-09. Status: **approved by the user (2026-12-09); in progress.** It is the last gate of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It follows W0C-1 ([port specification](w0c1-port-spec.md)), whose four parts are merged (#84, #86, #87, #89, #93).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. What PARITY1 does

After W0C-1, Rust answers every corpus run that reaches the solver byte for byte as TypeScript does. The Equation page still runs the TypeScript engine (`src/lib/new-equation/runtime.ts` starts `symbolic-engine/equation/service/equation.worker.ts`). PARITY1:

1. **Checks the page's own reading on both engines.** The W0C-1 vectors were read by the old test reader (Compute Engine, `parseRow`). The page reads rows with the binder and the bridge.
2. **Switches the page to Rust** through W0C-1's shared loader, as Integration's page did in #90.
3. **Retires the TypeScript engine.**
4. **Re-keys the parked slow runs** by the slow-runs plan.

The bar is the roadmap's: all 3,080 runs give the same mathematics, never worse on the ladder, compared on the same parsed problems. Time is measured, never a grade.

## 2. Decisions

**Already decided:**
- **The bar** (roadmap, W0C-1 spec §1).
- **The TypeScript engine is retired** (roadmap).
- **The slow-runs plan** (2026-12-09): after PARITY1, PORT3's 13 parked runs are re-keyed on their recorded WebAssembly times. L430 over ℂ, L430 over ℝ and L1472 stay parked. The other 10 return to the ordinary lanes, and group A (L473, L474 and L1008) is pinned "stopped".

**Decided by the user, 2026-12-09:**

| Topic | Decision |
| --- | --- |
| Complex support linked to Graphing | **Left as it is.** `src/lib/symbolic-engine/equation/numeric/complex-sampling/` (7 files, which import nothing else from the engine) and Graphing's complex mode stay untouched. The user deals with them later, when rebuilding with the Graphing agent, and will say when. This keeps the 2026-12-08 safeguard ("W0C-2 does not delete the old module while the app still runs on it"). The roadmap's "Graphing's link to the complex-sampling module is dropped" no longer applies to PARITY1. |
| The page's reading | **Every corpus row goes through the binder and the bridge, on both engines, once,** byte for byte, before TypeScript is deleted (§3). The parked slow runs are left out. The lines become frozen vectors. |
| PORT4's 53 slow runs | **Not run.** They have no per-run WebAssembly times; they are keyed on TypeScript's times (all over 1 s), so all 53 stay parked until SLOWRUNS1. |
| The golden step | **It builds the input, Integration and Equation modules first.** `ci-linux` has been red on `main` since #90, because the golden step needs Integration's module and nothing built it. PARITY1 adds the same need for Equation's module. No Integration code changes. |
| Delivery | One pull request on `claude/w0c2-parity1`, five commits. The user merges. |

## 3. The page's reading on both engines

- **The referee** (`tools/equation-port/responses.ts`, while TypeScript exists) reads every row of `tools/equation-parity/corpus.json` the way the page does: `nodeBinder`, the bridge's `lowerProblem`, then `problemRecord`. This is group 8's path (W0C-1 PORT4).
  - Each row runs over ℝ and ℂ, with the corpus's targets where it gives them and automatic targets (`automaticTargets`) otherwise.
  - A row the binder blocks or the bridge refuses makes no request, and is counted.
  - The 66 parked names (`responses-slow.tsv`) are skipped.
  - The lines are named `page/<id>/<domain>`.
- **The harness** checks them as every response vector: byte for byte in the referee mode, by meaning in the product mode. That covers native runs with both digit sizes and both WebAssembly harness builds, with their own tally and digest pins.
- **A difference is brought to the user** before anything is deleted.

## 4. The page on Rust

The pattern is Integration's switch-over (#90; `src/lib/calculus/new-integration/`).

- **The build:** `tools/build-equation-wasm.mjs` builds `rezanova-equation-wasm` (plain and SIMD) and copies both into `src/lib/new-equation/generated/`, which is git-ignored. It runs before `dev`, `build`, `test:unit`, `test:ui` and `test:golden`.
- **The engine files** in `src/lib/new-equation/`:
  - **`engine-pool.ts`** is the app's pool on the shared loader (`EnginePool`, `compileEngine`, `engine.worker.ts`), with Equation's configuration (`src/lib/wasm-engine/equation.ts`). It is warmed when the workspace opens.
  - **`engine.ts`** turns Rust's answer into the page's `EquationResponse`. The page measures `elapsedMs`. When the engine's memory (its 1 GiB maximum) runs out, the answer is the stop "Stopped: the engine ran out of memory." (titled "Stopped", as Equation's work and memory limits are). A crash becomes "Internal error, please report: … (build)", and a request the module refuses becomes an error with the module's reason.
  - **`engine-node.ts`** runs the same module in Node for tests, goldens and tools.
- **`runtime.ts`** keeps the OOE job. The run goes through the pool, and Stop aborts it. A preview is shown only while its revision is current. The schema-7 validator approves every document, and there is no TypeScript fallback.
- **The page shows Rust's own time and work units.** The user's limits (work and allocation) apply to Rust's meter.
- **The page-isolation test:** a test follows the page's imports and fails if any reaches the TypeScript engine (as `page-isolation.test.ts` does for Integration).

## 5. The TypeScript engine retired

- **Deleted:** `src/lib/symbolic-engine/equation/` (`core/`, `presentation/`, `result.ts`, `result-read.ts`, `service/`), with their tests.
- **Kept:** `numeric/complex-sampling/` (§2).
- **Tools that only run TypeScript retire.** Their results stay as records: the PORT1–PORT4 vectors, W0C-1 spec §10, the seam-1 report and SPIKE1's `expected.json`.
- **The tools that check Rust stay:** `engine-check.ts`, `wasm-parity.mjs`, `response-meaning.ts`, the Chromium check and `build-engine.mjs`.
- **Retired with it** (each ran or compared against the TypeScript engine):
  - `tools/equation-port/`: the referee (`referee.ts`) and its recorders (`pipeline.ts`, `decisions.ts`, `outcomes.ts`, `responses.ts`, `printer-cases.ts`, `corpus-polynomials.ts`), the polynomial harvest (`harvest.mjs`, `harvest-runner.ts`, `polynomials.txt`), and the benchmark (`bench/`, `npm run bench:equation-port`, and the native side `crates/rezanova-equation/examples/bench.rs`). W0C-1 spec §10 keeps the benchmark's figures.
  - `tools/equation-parity/run.mjs`, `runner.ts` and `report.mjs` (the corpus runner behind the capability ledger). W1's benchmark harness with ladder grading replaces them; `corpus.json` and `mine-corpus.mjs` stay.
  - `tools/equation-slow-case-probe.mjs` and its runner.
  - Seam 1 (`tools/input-parity/compare.ts`, `npm run report:input-seam1` and `update:input-seam1`, and its test `src/lib/new-equation/bridge/seam1.test.ts`): it compared the Compute Engine reading with the binder's through the TypeScript readers. Its last report stays (`docs/architecture/input/seam1-report.md`, `tools/input-parity/report.json`).
  - SPIKE1's TypeScript side (`tools/spike1/build.mjs`, `expected.mjs`, `node-child.mjs`, `run-node.mjs`, `run-chromium.mjs`, `op-bench.mjs`, `report.mjs`, `serve.mjs` and the bench page): its measurements are in `benchmarks/spike1/`.
- **What takes their place:**
  - **The page's reading stays pinned:** `src/lib/new-equation/bridge/page-reading.test.ts` reads every corpus row through the binder and the bridge and requires exactly the `page/…` requests both engines answered alike (§3). The input module's build identity is left out. `AGENTS.md`'s seam-1 rule points to it.
  - **The stored problem's proof** (`src/lib/new-equation/problem-record.test.ts`, W0B-2) places the record as the engine does. Rust's `stored/…` response vectors cover the size limit and malformed records.
  - **The tools that check Rust stay:** `engine-check.ts`, `wasm-parity.mjs`, `response-meaning.ts`, the Chromium check and `build-engine.mjs`. So does SPIKE1's WebAssembly parity (`tools/spike1/wasm-parity.mjs`, on its recorded `expected.json`).
- **Two W0C-1 §9 rows close:**
  - **History reading TypeScript-written documents** (L1257's complex binder): no Equation document written by TypeScript is stored anywhere. Drafts keep only rows and limits, and History holds no Equation answers.
  - **A request whose rows are not an array:** the page checks every request before it runs, and Rust answers any such request with "Invalid request".

## 6. Results

### The parity report (all 3,080 runs)

The corpus has 1,540 rows, each run over ℝ and ℂ: 3,080 runs. Every run is accounted for below. "Byte for byte" means Rust's response (document, display rows, notes and preview) equals TypeScript's in the referee mode, natively with both digit sizes and in both WebAssembly builds, and by meaning in the product mode.

| Runs | How they were read | Result |
| --- | --- | --- |
| 2,904 reach the solver | the old test reader (W0C-1) | **byte for byte,** 2,838 in the ordinary file and the 66 parked ones checked once (W0C-1 spec §10). One run, L1257 over ℂ, is equal by meaning (a V8 float guess, W0C-1 spec §9) |
| 176 (88 rows) | the old test reader cannot read them (`x=`, `~=`, `x=\sqrt[3]`, …) | no request in either engine |
| 2,764 | **the page's reading** (binder, bridge, problem record): 1,415 rows the binder reads, over ℝ and ℂ, the 66 parked runs left out; 125 rows are blocked or refused by the binder or the bridge and make no request | **byte for byte,** with one run equal by meaning: `page/L1257/complex`, the same problem as L1257 over ℂ |

**Outcomes,** the same in both engines (byte-identical responses):

| Outcome | Old reader, ordinary (2,838) | Parked (66) | Page reading (2,764) |
| --- | ---: | ---: | ---: |
| solved | 1,603 | 51 | 1,602 |
| empty | 109 | 0 | 110 |
| incomplete | 634 | 4 | 630 |
| unsupported | 244 | 0 | 243 |
| stopped (work limit) | 1 | 11 | 1 |
| refused while reading the rows ("Check the rows") | 247 | 0 | 178 |

No run is worse on the ladder in Rust, and no run is better: wherever TypeScript stopped, Rust stops with the same document. In the product mode, 4 parked CAD runs give a typed refusal where TypeScript stopped, counted equal (W0C-1 spec §14).

**The vectors** (`responses.tsv`): 5,685 lines, 5,683 byte for byte and 2 by meaning, pinned in `responses-tally.txt`. Work, allocation and the outputs' digest are pinned in `responses-outputs.txt` (33,676,610,845, 2,520,064,620, `5f796a71df28dfdf`). PORT1–PORT4's lines are unchanged.
