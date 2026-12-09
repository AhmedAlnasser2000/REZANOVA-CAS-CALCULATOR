# PORT4: the fourth Rust slice of Integration (the algebraic side)

Date: 2026-12-09. Owner: Claude (Opus 5.5). Status: **G0 done (the scope measured, the gates decided, the tests' cases captured); G1, the switch-over, next** (owner decisions of 2026-12-09). One commit per gate; pull requests by group (§3, Delivery).

PORT4 is the last port slice in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1). It follows the approved [PORT-DESIGN1](integration-port-design1-spec.md) and builds on [PORT1](integration-port1-spec.md), [PORT2](integration-port2-spec.md) and [PORT3](integration-port3-spec.md). Afterwards the TypeScript kernel can leave the app; deleting it is the owner's call.

## 1. Decisions (owner, 2026-12-09, and earlier ones that name PORT4)

- **PORT4 carries the switch-over** (2026-12-09): the app's rational and exponential answers move to Rust through the shared WebAssembly loader of W0C-1 (`src/lib/wasm-engine/`), the step PORT1's G6 and PORT2's switch-over were waiting for. It comes **right after G0**, as PORT4's first building gate: it does not depend on the algebraic work, and it proves the loader path before the algebraic gates.
  - Integration's module adopts the loader's convention: it imports its memory (the loader sets each workspace's maximum), names its build `rint_build`, and records a failed allocation (`rint_out_of_memory`) so that a memory stop is told apart from a crash.
  - The loader gets Integration's configuration (the `rint` prefix, `solve`, the memory maximum), and New Integration's page calls it; Playwright on the real app is the evidence.
- **The slow cases are never run again** (2026-12-09, the owner's final word): the three slow-case files (`algebraic-decision-divisors`, `algebraic-decision-order29`, `algebraic-torsion-order29`) are not run at G0 nor at their own fix gate. Their TypeScript measurements are on record (`.memory/open-questions.md`: per test in CI run 47042458180, 1,121–1,263 s, 987 s, 970 s and 779 s; per file in run 47163805335, 39.6, 19.4 and 17.7 minutes), and the fix gate compares Rust against those records. The code only they reach is found from the import graph and their test sources; their cases run in Rust. G0 measures the other 216 kernel test files, `construction-height-transcendental` included.
- **No TypeScript test file runs after G0** (2026-12-09): the heavy kernel files are treated like the slow cases once G0 is done. G0 runs the 216 files twice: the measurement, then one capture run with temporary recording hooks (never committed) that saves every case the tests feed PORT4's entry points. After G0, timing comparisons use CI's recorded times (`tools/integration-heavy-durations.json`), and TypeScript only answers single captured cases for parity, once each, in its own process under the 3-minute ceiling and the app's limits (a stop is recorded against Rust, as in PORT3's G6).
- **The slow cases are fixed inside PORT4** (2026-12-04); until then they are ignored, never disabled or removed. Sam Blake's 2026 papers on parallel integration over simple radical extensions (Part I, arXiv 2608.29482; Part II, mixed towers, arXiv 2609.13643) are read in full at PORT4's start, for that fix (2026-12-03/04).
- **The algebraic-number arithmetic PORT1 deferred** (15 files that PORT1–3 never ran) is PORT4's, where it first runs (PORT3, 2026-12-04).
- **As in every slice:** answers identical to the TypeScript referee's (canonical records for classes the app has not adopted; schema-7 documents for adopted ones), never worse on stops; Rust's own proof formats; work and allocation budgets only; no Arb or FLINT unless needed and permitted; the big-integer crate extended only with the owner's OK.

## 2. What PORT4 carries

The kernel parts of Phase 1's stages 7 and 8 and their lifecycle: algebraic fields, integral bases, places and divisors, Riemann–Roch, finite fields and torsion, the algebraic decision, the genus-0 and genus-1 routes, Cantor's, the balanced and Pell routes, and deep construction (construction height), with multiple-case performance. PORT-DESIGN1's import graph gave 215 files (about 15,340 code lines); G0 measures what runs.

## 3. The gates

Gates are checkpoints, each verified and recorded in the dossier before the next starts; the pull requests come by group (Delivery, below). Each gate is planned before it starts, and the owner's choices are asked at that gate.

### G0: scope by execution (backend)

- **Method,** as in PORT1–3:
  - run every kernel test except the three slow cases (216 files) under Node's V8 coverage (Vitest with worker threads), in the background;
  - count a file as executed only when one of its own functions ran, not when it was only loaded;
  - subtract what PORT1, PORT2 and PORT3 ported, and the saved formats (Rust keeps its own);
  - port only what the path executes.
- **The capture run** (owner, 2026-12-09): the same 216 files once more with temporary recording hooks (never committed), saving every algebraic problem the tests decide (the curve and the integrand, through TypeScript's own codec) and every call whose inputs are plain numbers and polynomials. Each gate's in-between cases come later from TypeScript solving each saved problem once (its own process, 3-minute ceiling), with in-process recording; the tests' hand-made edge cases are read from their sources into Rust's own tests. No test file runs after it.
- **Also at G0:** Blake's two papers, read in full, with notes for the slow-case fix; the layers of the measured scope, from which the gates are cut.
- **Output:** the scope list (files, code lines, executed functions), its layers and import cycles, and the proposed gates, reported for the owner's decisions.
- **Result (2026-12-09, on `1435dbdb`):**
  - **The run:** 216 test files (the slow cases excluded), 1,787 tests passing, 45 minutes; the five `*-measurements` files are skipped unless asked for.
  - **To port: 168 files, 13,673 code lines:** 152 of PORT4's slice (11,877 lines), the 15 algebraic-number files PORT1 deferred (1,737), and `exponential-sum-types` (59).
  - **Already in Rust and run again:** 153 files. **Saved formats run, not ported:** 106 files (5,824 lines). **Never run:** two type-only files and `decision-candidate`.
  - **Construction height has no kernel files of its own:** its 15 test files drive the existing modules on deep towers, and become Rust test cases.
  - **The layers:** 29 import layers with three import cycles (13 files: the positive-characteristic fields and reduced curves; 9: the algebraic field with its modular GCD, resultant and norm; 2: the curve and its base change).
- **The capture (2026-12-09, on `1435dbdb`):**
  - **The run:** the same 216 files once (211 pass, the five measurement files skipped; 1,787 tests; 15 minutes). A Vite plugin in the scratch config wrapped every exported function of the 167 files to port as the tests loaded them (807 functions), so no kernel file was edited or reverted.
  - **Kept:** 17,446 distinct calls whose inputs are plain data (numbers, polynomials, fractions and field elements over Q, Q(x), number fields and finite fields, curves by their field chain, the limits and bounds), each with TypeScript's outcome: the answer when small, "rich" when it holds evidence, or its error. They come from the 115 test files that reach PORT4's code.
  - **The problems:** 47 distinct (curve, integrand) pairs over 126 decision calls: genus 0, genus 1 (a² = x³ − x + 1, a² = 2 − x³, a² = 2x² − x⁵), higher genus (a² = x⁷ − 1), a cubic curve, and the deep construction-height towers. Every decision call the tests make was kept.
  - **By gate:** G2 9,280; G3 2,196; G4 915; G5 61; G6 55; G7 1,063; G8 2,439; G9 795; G10 526; G11 none; G12 116.
  - **Functions only reached with proof objects** (596 of the 778 called; all 74 of G11's, which take elliptic models) get their cases from TypeScript solving the 47 problems once each with in-process recording, and from the test sources, as decided.
  - **Kept outside git:** the cases by gate, the summary and the tooling, in `.task_tmp/port4-g0/capture/`.
- **The gates (owner, 2026-12-09),** each in dependency order (no gate imports a later one), each planned at its start; at every gate TypeScript's machinery is studied first, then the advanced literature is searched and read for stronger machinery, applied to Rust only (TypeScript stays frozen; Rust-only capabilities are stated; where TypeScript answers, Rust's answer stays byte-identical; replacing a route is the owner's call):

  | Gate | Subject | Files | Code lines |
  | --- | --- | ---: | ---: |
  | G1 | The switch-over (ui) | — | — |
  | G2 | Algebraic numbers: number-field arithmetic | 20 | 1,994 |
  | G3 | Curves over finite fields: arithmetic, places, divisors | 21 | 1,332 |
  | G4 | Algebraic numbers: presentations, embeddings and splitting | 11 | 797 |
  | G5 | Cantor, balanced and Pell arithmetic over Q | 8 | 840 |
  | G6 | Curves over finite fields: Jacobian orders (good reduction) | 10 | 797 |
  | G7 | Function fields: orders, integral bases, constants | 8 | 737 |
  | G8 | Algebraic curves and their models | 15 | 1,669 |
  | G9 | Places, divisors and Riemann–Roch | 22 | 1,676 |
  | G10 | Differentials, residues, Hermite and the genus-zero route | 22 | 1,812 |
  | G11 | Genus one and torsion | 19 | 1,255 |
  | G12 | The algebraic decision | 11 | 753 |
  | G13 | The slow-case fix (Blake's methods; compared with the recorded TypeScript times) | | |
  | G14 | Verification and Rust proof kinds | | |
  | G15 | The canonical records and the parity report | | |

- **Delivery (owner, 2026-12-09):** each gate is committed once verified; the owner gets a full report with results and gains at each group's end, before its pull request: the switch-over alone right after G1, then G2–G6, G7–G9, G10–G12 and G13–G15.

### G1: the switch-over (ui)

Planned at its start: Integration's module on the shared loader, New Integration's page calling Rust for rational and exponential answers, schema-7 documents byte-identical with today's, Playwright on the real app.

### G2–G15

As in G0's table; each planned at its start.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
