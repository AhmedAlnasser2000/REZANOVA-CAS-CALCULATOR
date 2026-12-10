# W0C-2 PARITY1: the Equation page on Rust, the TypeScript engine retired

Date: 2026-12-09. Status: **approved by the user (2026-12-09); built (2026-12-09); merged 2026-12-10 (#94, squash `f339daac`). Wave 0 is complete.** It is the last gate of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It follows W0C-1 ([port specification](w0c1-port-spec.md)), whose four parts are merged (#84, #86, #87, #89, #93).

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
| The golden step | **It builds the input, Integration and Equation modules first.** `ci-linux` has been red on every `main` push since #91, because the golden step needs Integration's module (since #90) and nothing builds it before that step (#90's own run passed only because its seam-impact step happened to build it). PARITY1 adds the same need for Equation's module. No Integration code changes. |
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

- **The build:** `tools/build-equation-wasm.mjs` builds `rezanova-equation-wasm` (plain and SIMD) and copies both into `src/lib/new-equation/generated/`, which is git-ignored. It runs before `dev`, `build`, `test:unit`, `test:ui` and `test:golden`, and before the two seam-impact scripts whose tests reach the Equation module: `test:app-runtime-contracts` (the page's runtime test) and `test:display-contracts` (the print-hygiene test replays the golden executions; it now builds the input, Integration and Equation modules, as the golden step does, since it also needed Integration's module after #90). CI runs both from its seam-impact step before anything else builds a module.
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

**The vectors** (`responses.tsv`, after the slow runs' re-key below): 5,695 lines, 5,693 byte for byte and 2 by meaning, pinned in `responses-tally.txt`. Work, allocation and the outputs' digest are pinned in `responses-outputs.txt` (93,253,224,282, 2,608,760,081, `c4b89548fc61f78e`). They are the same natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly builds. PORT1–PORT4's lines are unchanged, and PORT1's and PORT2a's digests too.

### The page on Rust

- **The engine checks** (`npm run test:equation-engine`):
  - Node, the plain and SIMD product modules: every ordinary response by meaning, 0 better, each document approved by the schema-7 validator, and every preview exactly where the referee gave one (3,465 before the re-key).
  - Chromium, through the pool and real workers: 5,685 responses in 139 s.
- **The page itself:**
  - Playwright's Equation specs on the built app pass (8 tests).
  - A WebKitGTK 2.52 smoke, the desktop app's engine: the page loads the SIMD module, shows the decided answer as "Not checked yet", then the checked answer (x = ln 2 ≈ 0.693147, verified exactly, "76 ms · 38422 work units").
- **The golden corpus** (`npm run test:golden`, which now builds the input, Integration and Equation modules): 16 of 16. Its two Integration cases had failed on every `main` push since #91. With the golden step green, `ci-linux` reaches the unit tests again; the first run here showed a Graphing test (`analyze.test.ts`, a real-clock 500 ms budget made strict by #91) failing under load, reported on the pull request with a proposed one-line patch, not changed here (Graphing's code).
- **The bundle:**
  - The TypeScript engine leaves the app (it ran in its own worker). The two Equation modules (4.99 MB plain, 4.89 MB SIMD) are fetched by the engine worker, never by the page itself.
  - Eager JavaScript is 2,378.09 kB against `main`'s 2,377.03 kB, built the same way. The bundle budget check (`npm run test:bundle-size`, not a CI step) fails on both, above its 2,148 kB: the excess predates this gate.

### The slow runs, re-keyed

By the slow-runs plan, on the recorded WebAssembly times (W0C-1 spec §10):
- **10 return to the ordinary file,** as their recorded lines: E7 over ℂ, L76, L1122, L1313 and L1467 over ℝ, L927 and L966 over ℂ, and group A (L473, L474 and L1008 over ℝ, still stopped on the work limit in both engines).
- **56 stay parked** (`responses-slow.tsv`): L430 over ℂ and ℝ, L1472, and PORT4's 53 (user: no run; keyed on TypeScript's times, all over 1 s).
- **The slow file's tally** is reduced by the 10 (all byte for byte): 52 exact and 4 refused where TypeScript stopped. Its outputs pin stays the 66 runs' of 2026-12-09: re-pinning it would mean running the parked runs, so the gate that next runs them re-pins it.
- **The ordinary lanes take about a minute longer:** group A runs to the work limit, about 60 billion work units in all.

### Mutation checks

6 of 6 caught. The first try at the first one survived: removing the Stop handler's own abort is redundant, since the run is aborted again when it finishes with the stop. The mutation was moved to the real fault, an engine run that never receives Stop.

| Mutation | Caught by |
| --- | --- |
| Stop never reaches the engine run (`runtime.ts` passes a fresh signal) | `runtime.test.ts`: the engine run is aborted on Stop |
| A stale preview shown (no revision check) | `runtime.test.ts`: a stale preview is dropped |
| The schema-7 check skipped | `runtime.test.ts`: a document the validator rejects is refused |
| A memory stop shown as a crash | `runtime.test.ts`: the memory stop is typed |
| The page importing a TypeScript engine file | `page-isolation.test.ts` |
| A `page/…` request changed | `page-reading.test.ts` |
