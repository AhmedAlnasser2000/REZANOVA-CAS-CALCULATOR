# PORT4: the fourth Rust slice of Integration (the algebraic side)

Date: 2026-12-09. Owner: Claude (Opus 5.5). Status: **G0 and G1 merged (#90); G2–G7 merged (#103); G8 merged (#105); G9 and G10 merged (#109); G11–G13 in pull request #111; G14, G15a, G15b, G15c and G15d on `claude/port4-g14` (each reported before its commit); G15e–G17 later, comparing results rather than TypeScript's steps (owner, 2026-12-12)** (owner decisions of 2026-12-09 to 2026-12-12). One commit per gate; pull requests by group (§3, Delivery).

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
  - **By gate:** G2 9,280; G3 2,196; G4 915; G5 61; G7 55; G8 1,063; G9 2,439; G10 795; G11 526; G12 none; G13 116.
  - **Functions only reached with proof objects** (596 of the 778 called; all 74 of G12's, which take elliptic models) get their cases from TypeScript solving the 47 problems once each with in-process recording, and from the test sources, as decided.
  - **Kept outside git:** the cases by gate, the summary and the tooling, in `.task_tmp/port4-g0/capture/`.
- **The gates (owner, 2026-12-09),** each in dependency order (no gate imports a later one), each planned at its start; at every gate TypeScript's machinery is studied first, then the advanced literature is searched and read for stronger machinery, applied to Rust only (TypeScript stays frozen; Rust-only capabilities are stated; where TypeScript answers, Rust's answer stays byte-identical; replacing a route is the owner's call):

  | Gate | Subject | Files | Code lines |
  | --- | --- | ---: | ---: |
  | G1 | The switch-over (ui) | — | — |
  | G2 | Algebraic numbers: number-field arithmetic | 20 | 1,994 |
  | G3 | Curves over finite fields: arithmetic, places, divisors | 21 | 1,332 |
  | G4 | Algebraic numbers: presentations, embeddings and splitting | 11 | 797 |
  | G5 | Cantor, balanced and Pell arithmetic over Q | 8 | 840 |
  | G6 | Workspace-scoped verification for every agent (owner, 2026-12-10) | — | — |
  | G7 | Curves over finite fields: Jacobian orders (good reduction) | 10 | 797 |
  | G8 | Function fields: orders, integral bases, constants | 8 | 737 |
  | G9 | Algebraic curves and their models | 15 | 1,669 |
  | G10 | Places, divisors and Riemann–Roch | 22 | 1,676 |
  | G11 | Differentials, residues, Hermite and the genus-zero route | 22 | 1,812 |
  | G12 | Genus one and torsion | 19 | 1,255 |
  | G13 | The algebraic decision | 11 | 753 |
  | G14 | The slow cases closed (owner, 2026-12-13: closing only; speed work and Blake's methods revisited just before wiring) | — | — |
  | G15 | Verification and Rust proof kinds | | |
  | G16 | The canonical records and the parity report | | |
  | G17 | Smaller residue fields: the Galois group and the trace-only route (owner, 2026-12-13) | | |

- **Delivery (owner, 2026-12-09):** each gate is committed once verified; the owner gets a full report with results and gains at each group's end, before its pull request: the switch-over alone right after G1, then G2–G7, G8–G10, G11–G13 and G14–G16.

### G1: the switch-over (ui)

New Integration's page answers with Rust through W0C-1's shared loader, and no TypeScript kernel module stays on the page.

- **Owner decisions (2026-12-09):**
  - **Rust does the whole job** after the parse: it reads the parsed integral (the lowering), solves and checks, and builds the page's answer document (the projection), byte for byte with today's, as Equation's module does. The page keeps the Compute Engine parse of the typed source (the input step) and its own presentation of documents (UI).
  - **The early answer stays:** Rust hands the unchecked answer over through the loader's preview channel, then the checked answer replaces it.
  - **"Verification details"** shows the time, Rust's own work and memory counts and Rust's list of checks; the user's limits apply to Rust's meter.
  - **Failures:** Rust only. A limit shows as a stop, a crash as "Internal error, please report"; TypeScript never runs on the page and stays in the repo as the referee.
  - **Saved files** carry Rust's own proof. Files from before the switch (TypeScript's version 2) are refused with a plain message, never opened, checked or carried forward.
  - **The limits panel** keeps Work and Cumulative allocation; Integer bits and Polynomial degree are removed (Rust has no such caps, owner 2026-12-03). Older drafts with four limits are discarded on load.
- **Rust (`rezanova-integration`, a `page` module):**
  - **Reading:** the parsed tree's checks (size, depth, one explicit integral, the variable) and the lowering of rational arithmetic, integer powers and exponentials of rational arguments, with TypeScript's messages, into the problem record that PORT1–2's solver takes.
  - **Documents:** the answer, non-elementary and error documents, ported from TypeScript's record projection (`projectResultRecord`) with its tree builders and LaTeX printers, on the shared `rezanova-contract` JSON and schema-7 builder. The early answer is the candidate's primary part, handed over before the check.
  - **Saved files:** version 3, with the request and Rust's proof; opening or checking one reads the source again, replays the proof (proof kinds 1 and 2 and the non-elementary proof) and rebuilds the document; version 2 is refused.
- **The module (`rezanova-integration-wasm`):** the loader's convention: imported memory (the loader sets a 1 GiB maximum, as Equation's), `rint_build` (a hash of the sources), `rint_out_of_memory`, the `rint_preview` import, and `rint_solve` taking the page's request. The record-level entry moves to the harness build.
- **The page:** a loader configuration (`rint`, `solve`, 1 GiB); a build step copying the plain and SIMD modules into the app; the job runner calling the loader's pool instead of New Integration's TypeScript worker; the saved file arriving with the answer; drafts under a new key; the limits panel; Golden and probe callers on Rust.
- **Evidence:**
  - **Byte for byte:** every source of PORT1's and PORT2's corpora (289) and the lowering's edge cases, answered once each by TypeScript's page service (its own process, 3-minute ceiling), against Rust's documents and early answers, natively and in both WebAssembly builds; TypeScript's schema-7 validator checks every Rust document.
  - **Isolation:** a test that the page's imports reach no TypeScript kernel file.
  - **Playwright on the real app:** a rational, an exponential and a non-elementary answer with the early answer first; a stop on the limits; saving and reopening a file; an older file refused; an older draft discarded.
- **Literature:** G1 moves no mathematics, so it has no literature step (the research applies from G2).
- **Result (2026-12-09):**
  - **Built:** the `page` module of `rezanova-integration-wasm` (`read`, `math`, `document`, `saved`, and the harness's `vectors`); the kernel's answer hook (the early answer, written before the check, the bytes unchanged) and `verify_problem` (replay against the saved problem, TypeScript's correspondence check for another way of writing the integral, the page problem's restrictions); the failure reason after `usage` in result records (outside every compared part; the full-result digests re-pinned, the counts unchanged); the module on the loader's convention (`build.rs` with the source hash and imported memory, the watched allocator, `rint_build`, `rint_out_of_memory`, the `rint_preview` import; `rint_record` and vector kind 21 in the harness build). On the page: `src/lib/wasm-engine/integration.ts`, `engine.ts`, `engine-pool.ts`, `engine-node.ts` (tests, goldens, tools), `preview.ts`, the rewritten runtime, the limits, drafts version 2, `tools/build-integration-wasm.mjs`; TypeScript's old worker deleted; the referee keeps its four limits (`TYPESCRIPT_INTEGRATION_LIMITS`).
  - **Byte for byte:** TypeScript's page service answered 334 typed integrals once each (`tools/integration-port/page-cases.ts`, none reached the ceiling): Rust's documents and early answers are identical on 331, natively and in both WebAssembly builds; on the other 3 TypeScript stopped at its integer-size cap while checking and Rust answers. The one case where the Compute Engine's parse overflows its call stack fails on the page as before, with the same document.
  - **Saved files:** solve, open (replay, no solving), check against an equal integral written otherwise (accepted) or another integral (refused: "saved integrand differs from current problem"), a tampered proof and an older file refused.
  - **Speed** (the same 333 cases; TypeScript cold in a fresh process, as the old page ran each job; Rust on a fresh instance, as the loader's pool runs it, best of three): 387 s against 5.8 s (2.8 s of it the Compute Engine parse), 79× on the 298 answers, median 57× per case; the slowest TypeScript case, 35.4 s, takes Rust 0.10 s. The SIMD build is as fast as the plain one here.
  - **The page:** no TypeScript kernel file in its imports (a test follows them); Playwright on the built app: 11 New Integration specs (answers, the early answer then the check, Stop, limits, saved files, the older file refused, background tabs), 17 s against 3.2 minutes before.

### G2: algebraic numbers, number-field arithmetic (backend)

- **Scope:** G0's 20 files (1,994 code lines); 9,280 captured calls, plus the hand-made edge cases read from the test sources. Captured sizes: fields mostly of degree 1–4 (at most 7), towers of 1–2 levels (one 8-level construction-height tower), polynomials mostly of degree ≤ 8 (at most 40).
- **Literature (read in full, notes in `.task_tmp/port4-g2/literature-notes.md`):** Ansari–Monagan (CASC 2023, 2024, 2025, and the thesis's §3.5 and ch. 8), Monagan–van Hoeij (multiple extensions), Kluesner–Monagan (zero divisors by Hensel lifting), Belabas–van Hoeij–Klüners–Steel (factoring over global fields), Bostan–Flajolet–Salvy–Schost (special resultants), van der Hoeven–Lecerf (accelerated towers), Labahn–Neiger–Zhou (polynomial Hermite form).
- **Decisions (owner, 2026-12-09):**
  - **The tower modulo a prime:** one simple extension per prime, from a primitive element (Ansari–Monagan), instead of TypeScript's ring per level.
  - **Resultant proofs:** the monic Euclidean remainder sequence (URES), rebuilt from prime images and checked exactly by its division identities; the resultant follows by formula; Chinese remaindering is never the authority.
  - **Factoring:** Trager's route kept (TypeScript's factors and order), every step on the new machinery; direct p-adic factoring over the field stays on file for G14.
  - **Delivery:** G2a (fields, prime images, GCD) and G2b (resultants, norms, factorization, matrices, the polynomial Hermite form, derivatives), each committed once verified.
- **Method (Rust only; answers identical to TypeScript's):**
  - **Primes and images:** deterministic primes below 2³¹, largest first, so that a product fits a 64-bit word (native in WebAssembly, where a 128-bit remainder is a library call); a deterministic primitive element per (tower, prime), accepted when its change-of-basis matrix is invertible modulo p, kept with its inverse; a single extension needs none. A zero divisor or a bad prime skips the prime as a typed failure.
  - **GCD:** Brown's dense modular method with the lowest degree kept, MQRR, and each reconstruction checked against the next prime's image before the exact division; TypeScript's certificate kind kept (exact division plus one prime's degree evidence), whose Rust evidence records the prime and the primitive-element trial, so that a verifier rebuilds the same ring.
  - **Resultants:** images grouped by degree sequence before combining; the remainder sequence reconstructed and checked exactly, cheapest identity first; the non-normal formula res(A, B) = (−1)^(deg A·deg B) lc(B)^(deg A − deg R) res(B, R), ending in c^(deg) for a constant remainder; a non-constant last remainder proves the resultant zero and gives the GCD. Resultants with polynomial coefficients (Trager's norms) by exact evaluation at points within the proven degree bound, each with its own proof, then interpolation, as TypeScript's two-variable resultant does.
  - **Factoring:** TypeScript's shift order (0, 1, 2, …); a shift is accepted on one good prime's square-free norm image and rejected only after the exact proof; factors recovered by GCDs with the found factors divided out, the last taken as the remaining quotient; degrees and the product checked exactly.
  - **Hermite form over E[x]:** TypeScript's elimination order, ported exactly (owner, G2b below): the reduced form is unique, but TypeScript's answer also carries the transformation, whose zero rows are the kernel basis later gates use, and it depends on the elimination path.
  - **Everything deterministic,** so a problem always gives the same saved proof and the same work count; Rust's stops compared with TypeScript's on every captured case.

- **G2a result (2026-12-09):**
  - **Rust:** `algebraic` (towers over Q and Q(x) of any height; a level is admitted with the base's irreducibility certificate, PORT1's over Q and PORT3's over Q(x), or as a linear level at any height; levels of degree two or more over an algebraic level wait for Trager's factorization in G2b), `nf_prime` (primes, tensor coordinates, the one-extension ring), `nf_gcd` (the GCD with its certificate and verifier, and the rational modular GCD), MQRR in `modular`; 17 unit tests.
  - **Parity:** the 1,384 distinct captured calls of G2a's functions (`tests/vectors/port4-g2a.jsonl`, written from the capture by `tools/integration-port/vectors-port4-g2a.mjs`, no TypeScript run): 1,188 identical (answers and failures), 2 better (TypeScript stopped on its bit or degree cap, which Rust does not keep), 3 where both stop on the work or allocation budget, none worse; 184 deferred to G2b (their towers need Trager's factorization); 7 not replayed by kind (one foreign value TypeScript's owner registry refuses, one certificate in TypeScript's evidence format, five bases both kernels' number-field routines decline). The same counts inside the WebAssembly harness module (kind 22, 199 ms), pinned in `records-digest.txt`.
  - **Measured (WebAssembly, best of five):** a GCD of degree 12 with 200-bit coefficients over a degree-16 field in 291 ms, degree 30 with 400-bit coefficients over a degree-4 field in 157 ms, degree 20 with 1,500-bit coefficients over Q(√3) in 64 ms. Natively, on the degree-16 case, the two exact divisions take 94 of the 119 ms of producing and the two exact products 95 of the 97 ms of checking: exact arithmetic over the field dominates, the work modulo primes is about a fifth. A floating-point reduction for the word products measured the same as the native remainder, and 62-bit primes were not built: at these sizes they could save only part of that fifth.
  - **Moves to G2b, where it pays:** fast exact arithmetic over number fields (polynomials with cleared denominators multiplied in one large-integer product by Kronecker substitution), and with it cofactor reconstruction, so that the GCD's producer checks its quotients by one fast product instead of two divisions; G2b's norms and resultants need the same arithmetic.

- **G2b decisions (owner, 2026-12-09):**
  - **Exact arithmetic:** Kronecker substitution for polynomials over number fields (denominators cleared, one big-integer product with the existing fast multiplication, reduction by the minimal polynomial), simple extensions first; with it the GCD's quotients are rebuilt from prime images and checked by one product.
  - **Norms:** over Q-based and Q(x)-based fields alike, evaluation at enough points, each point's resultant proven by the remainder sequence, then interpolation within the proven degree bound.
  - **Hermite form:** TypeScript's elimination order ported exactly (the transformation's kernel rows depend on it).
  - **Small matrices:** Gauss–Jordan over the field, the inverse checked exactly.
- **G2b method details (Claude, after reviewing a second opinion the owner shared):**
  - **Kronecker substitution:** one common denominator per polynomial; the two variables (x outer, the generator inner, 2d − 1 slots per power of x) packed into one integer whose digit width B satisfies 2^(B−1) > the largest product coefficient; balanced-digit unpacking with the carry; reduction by a monic integral defining polynomial (a non-monic one is made monic by scaling the generator once); the size below which plain integer schoolbook stays faster is measured, not guessed.
  - **The GCD's maximality** stays proven by the existing degree evidence (one prime's Bézout identity of ā and b̄, its GCD of the candidate's degree, lc(b̄) a unit); the faster arithmetic replaces only the divisibility check (G·Q_A = A, G·Q_B = B by one product each).
  - **Norms:** points are values of the polynomial's variable only (over Q(x)-based fields the coefficients stay in the field, so x is never evaluated); points where a degree drops are skipped as TypeScript does (with a monic defining polynomial a drop is harmless, so this is a safety margin); the verifier evaluates the interpolated norm at every point and checks its degree bound, as TypeScript's does.
  - **Hermite form:** the evidence stays the list of elementary operations (swaps, additions of a polynomial multiple of another row, scalings by a nonzero constant), replayed on the matrix and on the identity; the transformation is therefore unimodular by construction, which makes its zero rows a complete kernel basis.
  - **Matrices:** where TypeScript finds no inverse, Rust also certifies the singularity with a nonzero kernel vector (A·v = 0), a Rust-only strengthening; pivots are chosen for small entries where that is measured to help (the inverse is unique, so the choice cannot change answers).

- **G2b result (2026-12-09):**
  - **Rust:** `nf_kron` (Kronecker products), `nf_modular` (the modular machinery shared since G2a), `nf_resultant` (resultants proven by the monic remainder sequence: modular over number fields, direct over extensions of Q(x)), `nf_norm` (two-variable resultants by proven points, and norms), `nf_proof` (the proof records as plain data), `alg_factor` (Trager's factorization in TypeScript's order, and levels over algebraic fields), `alg_matrix`, `alg_derivative`, `poly_module` (TypeScript's Hermite elimination), `subresultant_specialization`; the GCD now rebuilds its quotients and checks them by Kronecker products over Q and simple extensions. 27 more unit tests, including TypeScript's Hermite cases.
  - **Parity:** G2a's vectors now replay in full (1,372 identical, 2 better, 3 both stop, none deferred: the 184 towers built by Trager's factorization agree with TypeScript, its refusal of a reducible relation included). G2b's 4,131 distinct captured calls (`port4-g2b.jsonl`): 4,101 identical, 10 better (TypeScript's bit and degree caps, or a stop on a height check Rust does not meter), 10 where both stop, none worse; 10 counted by kind (foreign owners, TypeScript's proof-size bounds, a base the routines decline, one answer kept only by kind). The same counts inside the WebAssembly harness module (kind 23).
  - **Measured (native, release):** the stress GCDs with Kronecker products: degree-16 field 119 → 17 ms producing and 97 → 2.4 ms checking; degree 4, 64 → 19 and 45 → 1.3 ms; Q(√3) with 1,500-bit coefficients 36 → 27 and 8.6 → 0.8 ms. The modular stage now dominates: on the last case the reconstruction attempts take 14 of 26 ms and the images' Euclidean algorithm 6.5 ms.
  - **TypeScript files not ported as such:** the nested modular rings and their frames (`nested-modular-ring`, `number-field-modular-ring`, `number-field-modular-image`, `modular-coefficient-polynomial`, `modular-arithmetic-frames`) are replaced by the one-extension ring (G2a's decision); the Sylvester LU modulo p (`modular-coefficient-matrix`) by the remainder-sequence proof (G2 decision); `algebraic-proof-reuse` is TypeScript's immutability and cache plumbing, replaced by Rust ownership; `number-field-artifact` is TypeScript's saved evidence format, whose Rust counterpart is G15's; `algebraic-reduction-errors` (the rejected-reduction error) is ported with its callers in G3.

### G3: curves over finite fields, arithmetic, places and divisors (backend)

- **Scope:** G0's 21 files (1,332 code lines): the finite fields and their polynomials (`positive-*`), the reduced curve, its orders and ideals, maximality, places, divisors, Riemann–Roch and divisor classes (`reduced-*`); 2,196 captured calls over 29 functions. Captured fields: F_p with p in {2, 3, 5, 7, 11, 101} and small extensions; reduction primes come from a search that starts at n + 1 and stops at the first good prime.
- **Literature (read in full, notes in `.task_tmp/port4-g3/literature-notes.md`):** Mulders–Storjohann (weak Popov), Derickx–Terao 2026 (class groups and gonality over finite fields), Hess 2002 (Riemann–Roch), Bauch 2016 (lattices over polynomial rings), Darkaoui–Weimann 2026 (Riemann–Roch for singular curves), Macri–Jacobson–Scheidler 2026 (Jacobian arithmetic), van der Hoeven–Lecerf (factoring over large finite fields), Neiger–Vu 2017 (canonical bases of relation modules), Le Gluher–Spaenlehauer 2020 (geometric Riemann–Roch), Bauch 2015 (integral bases by Montes), Abelard 2020 (complexity of integral bases), Khuri-Makdisi 2004 and 2007 (linear-algebra Jacobians), Böhm–Decker–Laplagne–Pfister (integral bases by Hensel lifting). Four papers behind bot checks await the owner.
- **Decisions (owner, 2026-12-09):**
  - **Factoring over F_q:** TypeScript's Berlekamp kernel kept; for each kernel vector only the field values it takes are found, by equal-degree root finding (Rabin; Cantor–Zassenhaus; without random numbers, by the follow-up decision below), sorted by TypeScript's element index, and only those GCDs taken: TypeScript's factors in TypeScript's order, about r GCDs instead of q.
  - **Maximality of a reduced order:** Trager's corollary: one radical and one idealizer for Q, the product of the discriminant's repeated primes, from a square-free decomposition (no factoring); the radical computed as a module modulo Q by the Hermite form. Valid because TypeScript already requires characteristic > n; the verdict is TypeScript's.
  - **Riemann–Roch checker:** the producer repeats TypeScript's reduction steps (the reduced basis is not canonical), recomputing only the changed row; the checker verifies reduced = T·basis with det T a nonzero constant and an invertible leading matrix (Hess's theorem), without replaying or storing the steps.
  - **Field arithmetic:** prime fields in 64-bit words (p < 2³¹, guarded), extensions nested as in TypeScript so element indices and order match directly.
  - **Delivery:** one commit for G3, verified before it; the group report and pull request stay after G7.
- **Outside review (Gemini, 2026-12-09; checked against TypeScript's source by Claude):**
  - **Its two pre-coding checks, done:** TypeScript's splitting loop is exhaustive (every field element, every component, no break at the first split), so within each square-free part its order is the lexicographic sort by kernel values, as root finding gives; the infinity chart's maximality is tested over the whole of F_q[u] (TypeScript factors the full discriminant), so Rust's Q takes every repeated prime on both charts; testing u alone, as the review suggested, would accept reductions TypeScript rejects and was declined.
  - **Adopted:** characteristic-2 splitting by Tr(c·T), never Tr(T + a); Rabin's three-way split for odd q; the checker re-derives the prime divisors of each factor's degree for the Rabin evidence; the discriminant's square-free decomposition handles a zero derivative by p-th roots (y² = x³ over F_3 has discriminant x³ with derivative zero), certified by one Bezout identity for the product of its parts; the radical's completeness from G2b's unimodular Hermite transformation; a zero discriminant rejected, Q = 1 maximal at once; the Riemann–Roch checker verifies T·T⁻¹ = I with polynomial entries, recomputes each row's coordinates and weights against the certified infinity lattice, and checks L·L⁻¹ = I (no Popov cross-check); field elements as flat buffers, products accumulated before one reduction, plain 64-bit remainders (Barrett only if measured); incremental rank tests in the place seed search (same accepted seed, the characteristic polynomial at once); TypeScript's failure reproduced when a residue algebra has no cyclic element (p ≤ n).
  - **Declined or deferred:** a size threshold switching to evaluation at every field element; the hyperelliptic (Mumford) shortcut for class equality (G5 and G7 own Cantor arithmetic); early-exit principality unless TypeScript's answer allows it; the review's claim that the divisor-order search is linear (TypeScript already searches by baby and giant steps, but compares every pair through a full equality test).
- **Follow-up decisions (owner, 2026-12-09):**
  - **Root finding without randomness:** odd characteristic takes Rabin's three-way split with shifts a = 0, 1, 2, … in index order (each pair of roots separates within (q − 1)/2 shifts, by the quadratic-character sum); characteristic 2 takes Tr(c·T) with c stepping through a basis of F_q over F_2 (at most log₂ q rounds, by the trace form's nondegeneracy). No generator, no size threshold.
  - **Divisor orders:** TypeScript's search is ported as it is, each equality test faster; a unique class key with a hashed baby-step giant-step (Shanks; Sutherland) is decided at G7.

- **G3 result (2026-12-09):**
  - **Rust:** `fq_poly` (TypeScript's Bezout, powers modulo a polynomial, Rabin's evidence with its whole Frobenius chain), `fq` (finite fields: word-size F_p, nested extensions admitted on Rabin's evidence, flat coordinates in TypeScript's element-index order), `fq_factor` (factorization in TypeScript's order: its square-free and inseparable recursion and Berlekamp kernel, each kernel vector split by deterministic root finding), `fq_lattice` (common denominators, lattices, coordinates, preimages, the local Hermite form over F_q[u]_(u)), `fq_hess` (Hess's reduction in TypeScript's steps, checked by the certificate), `reduced_curve` (the curve algebra, chart orders, ideals), `reduced_normality` (maximality by Trager's corollary), `reduced_place` (places by TypeScript's cyclic-element search), `reduced_model` (the smooth model and genus), `reduced_divisor` (divisors, valuations, principal divisors), `reduced_rr` (Riemann–Roch and principality), `reduced_class` (classes, equality, principality with factored witnesses, divisor orders, the integer helpers); the rejected-reduction error as `Code::Rejected`.
  - **Parity, the capture** (`port4-g3.jsonl`, written by `tools/integration-port/vectors-port4-g3.mjs` from G0's capture, no TypeScript run): 1,520 of 1,520 identical: 314 Bezouts (over F_q and F_q(x)), 132 irreducibility proofs (one refusal with TypeScript's reason), 122 factorizations (factors, order, multiplicities and the whole Rabin evidence), 180 Hermite forms and 182 lattices (operations step for step), 129 preimages, 25 local modules, 55 denominator chains, 114 reciprocals, 40 orders at zero, 109 polynomial orders, 43 powers, 9 p-th roots, and the integer helpers (66, forged proofs refused with TypeScript's reasons). Not replayed: TypeScript's arithmetic frames and ownership predicates (no Rust counterpart), and the place and divisor calls whose curves the capture kept without their orders (covered by the recording below).
  - **Parity, the recording** (`port4-g3r.jsonl`, written by `tools/integration-port/vectors-port4-g3r.mjs`): TypeScript solved G0's 47 saved problems once each (`integrateAlgebraic`, its own process, 180 s ceiling) with G3's entry points recorded in memory, each proof object written as the plain inputs Rust rebuilds it from; 8 problems reach G3, all within the ceiling. 2,395 of 2,395 distinct calls identical: 30 orders, 27 maximality verdicts (6 rejections, Trager's corollary agreeing with TypeScript's per-prime test every time), 12 models, 89 Hess spaces (reduced bases and transformations), 1,702 ideal constructions, products, inverses and powers, 47 place decompositions (seeds, relations, factor order, ideals), 162 divisors, 150 valuations, 22 Riemann–Roch spaces, 22 class reductions, 69 class sums, 51 class equalities, 12 divisor orders (search multiple, order and factorization).
  - **The ceiling:** the first recording run killed only `vite-node`'s launcher at 180 s, so two problems ran past the ceiling under contention (four problems at once beside the Rust builds); the runner now kills the whole process group, and the two re-ran alone in 129 s and 175 s, so every record comes from a run within the ceiling.
  - **WebAssembly:** the same counts inside the plain and SIMD harness modules (kinds 24 and 25: 1,520 in about 80 ms, 2,395 in about 2.8 s), every earlier vector file unchanged; pinned in `records-digest.txt`.
  - **Measured (native, release):**
    - **Factoring:** root finding against a literal port of TypeScript's loop over every field element. Both run in Rust on the same Berlekamp kernel, so the gain is the algorithm's alone, and Rust's time also includes the square-free part. Each field takes three square-free polynomials, of degrees 6, 10 and 16:

      | Field | Root finding | TypeScript's loop | Gain |
      |---|---|---|---|
      | F_101 | 1.7 ms | 20.5 ms | 12× |
      | F_1009 | 2.0 ms | 221 ms | 110× |
      | F_10007 | 2.1 ms | 2,200 ms | about 1,050× |
      | F_101² | 9.2 ms | 6,332 ms | about 690× |
      | F_7³ | 8.8 ms | 281 ms | 32× |

      TypeScript's loop grows with the field's size q; root finding grows with its logarithm.
    - **The recorded calls:** they replay in 2.0 s. Each call rebuilds its curve, orders and ideals from the record. The time is spread across kinds:
      - ideal products: 387 ms (706 calls);
      - class sums: 354 ms (69);
      - divisor orders: 253 ms (12, TypeScript's all-pairs search, upgraded at G7);
      - divisors: 195 ms;
      - valuations: 180 ms;
      - ideal constructions: 167 ms;
      - the rest: under 100 ms per kind.
    - **No comparison with TypeScript's own time on these calls:** the recording timed problems, not calls, and the solves are not re-run.
  - **Checks:**
    - format;
    - clippy with 64-bit and 32-bit digits and for wasm32;
    - the two Integration crates' tests at both digit sizes (34 test binaries, 308 tests each);
    - the plain and SIMD WebAssembly parity runs;
    - `npm run test:file-sizes` and `npm run test:memory-protocol`.
  - **TypeScript files not ported as such:** `positive-arithmetic-frames` (TypeScript's arithmetic as resumable frames) is replaced by direct arithmetic on flat coordinates; `positive-field-evidence`'s construction check is made by the `Fq` constructors, which admit an extension only with its verified Rabin evidence; `positive-module` (the Hermite form over F_q[x]) runs on G2b's `poly_module` with the finite field as coefficients; TypeScript's ownership predicates (which ring or field created a value) have no counterpart, Rust's types carry it; `algebraic-reduction-errors` is `Code::Rejected` (G2's carry-over).
  - **Unit tests:** 27 (fields, Rabin's evidence, factoring with a literal port of TypeScript's loop compared on more than 100 polynomials over F_2, F_3, F_5, F_7, F_4 and F_9, lattices, the local form, maximality on smooth, cusp and node models, places, the model, principal divisors, Riemann–Roch dimensions, and a point of order 13 on y² = x³ + 3 over F_7), forged evidence refused.

### G4: algebraic numbers: presentations, embeddings and splitting (backend)

- **Scope:** G0's 11 files (797 code lines). 915 captured calls over 12 functions:
  - 485 row-content units;
  - 57 rational reductions modulo a prime and 13 number-field reductions;
  - 31 minimal polynomials over a subfield;
  - 184 coordinate views over Q and Q(x);
  - 13 presentations over Q;
  - 20 splittings;
  - 110 value codecs;
  - 2 invariants.

  For 324 of these calls the capture kept only the word "rich", not the answer. The functions that take proof objects (presentations over Q(x), relative fields, embeddings, the reduction of algebraic constants, the verifiers) were not captured.

  Captured sizes: number fields of degree at most 6 (heights up to 32, mostly linear levels), towers of degree at most 4 over Q(x), and splitting inputs of degree at most 4 over fields of degree at most 2.
- **Literature (read in full, notes in `.task_tmp/port4-g4/literature-notes.md`):**
  - van der Hoeven–Lecerf (generic bivariate resultants; Directed evaluation);
  - Poteaux–Schost (modular composition modulo triangular sets, primitive representations by traces);
  - Birmpilis–Labahn–Storjohann 2019 (deterministic integer system solving);
  - Storjohann 2015 (exact matrix inversion);
  - Fieker–Sutherland 2022 (splitting fields from Galois groups);
  - Altman 2025 (deterministic factorization modulo many primes);
  - from the owner's uploads: Rouillier 1998 (the rational univariate representation), Shoup 1994 (minimal polynomials and parametrizations by projections), Hartgerink 2026 and Koç 1997 (two restatements of Dixon's p-adic solving), Renault–Yokoyama 2006 and 2008 (modular splitting fields).

  Dixon's 1982 paper could not be obtained (a bot check here, and the owner could not get it either); its method is cited through the two restatements, and nothing is claimed from Dixon's own text.
- **Decisions (owner, 2026-12-10):**
  - **Parity source:** TypeScript answers each captured G4 input once (its own process, 3-minute ceiling). It also solves G0's 47 saved problems one more time, recording the entry points of every remaining gate (G4, G5 and G7–G13) in that single run, so no later gate needs another TypeScript run.
  - **Primitive elements:** each seed is judged by θ's characteristic polynomial, from power sums by Newton's identities, and a certified square-free test. That test passes exactly when TypeScript's power matrix V is invertible (the Hankel matrix of power sums is W = V·Q·Vᵀ, Q the tower basis's trace form, and det W = disc(χ_θ)), so the accepted seed is the same. Only the accepted seed's matrix is inverted, and the inverse is checked by A·A⁻¹ = I.
  - **Presentation fields admitted by construction:** the tower's irreducibility evidence, θ's primitivity and χ(θ) = 0 together prove χ irreducible, so nothing is factored over Q or Q(x). The defining polynomial is TypeScript's.
  - **Minimal polynomials over a subfield:** the degree is found first, then two exact solves: the relation, and one inconsistency certificate at degree d − 1, which alone proves minimality. TypeScript's per-degree elimination list is its evidence format and is not kept. The polynomial is TypeScript's.
  - **Matrix inverses (bringing G2b's revisit forward from G8):** G4's power matrices are the first above G2b's sizes (up to 24×24 for the splitting fields of quartics, 48 over a quadratic field). G4 measures four producers of the same unique inverse on its own matrices and uses the fastest:
    - Gauss–Jordan in one pass on [A | I]: pivots depend only on A, so the inverse and the first column's record (the determinant) are TypeScript's;
    - the trace form V⁻¹ = Q·Vᵀ·W⁻¹, with W⁻¹ from Euler's dual basis in Rouillier's Horner form, reusing G4's power sums;
    - Dixon's p-adic lifting with rational reconstruction;
    - the adjugate by Chinese remaindering, with the determinant known in advance (det(V)² = disc(χ_θ)/det Q).

    Every inverse is checked by A·A⁻¹ = I, and the measurements go in G4's report.
- **Fixed by parity (no decision):**
  - TypeScript's splitting route stays: Trager's factorization at each step, the first nonlinear factor, the absolute presentation.
  - The literature's routes that never factor (Galois groups, modular splitting fields, directed evaluation) would give other presentations of the same field. They are route replacements, recorded for a later owner decision.
- **Rust-only without a decision:**
  - planned and not used: deriving an adjoined factor's Bézout identity from its parent polynomial's (van der Hoeven–Lecerf, Lemma 4.1) needs that parent identity, and neither kernel has one for the splitting input (the factorization's identities are its norms'); the level computes its own, as in G2;
  - TypeScript's seeds θ = Σ seedⁱ·gᵢ are Rouillier's family of separating forms, so some seed at most (s − 1)·D(D − 1)/2 is primitive (s generators, degree D; one more over Q(x), whose seeds start at 1); Rust checks this bound, and passing it is an internal error, never a budget stop;
  - the square-free test is certified by one prime image of χ_θ (square-free modulo p > D, p dividing no denominator, proves disc(χ_θ) ≠ 0); the exact GCD over Q runs only when the image is not square-free, so a rejection is always exact;
  - inverses are compared, never TypeScript's per-column elimination records (as in G2b);
  - the value codec (TypeScript's saved-evidence format) goes to G15.
- **Delivery:** one commit, after the report.
- **G4 result (2026-12-10):**
  - **Rust:**
    - `alg_embed`: TypeScript's embedding chains (identity, base, lift, extension checked against the defining relation), mapping between towers;
    - `nf_present`: primitive presentations over Q and Q(x), as decided: θ's characteristic polynomial from power sums by Newton's identities, square-freeness certified by one prime image (the exact GCD only when no image is square-free), one inverse for the accepted seed, and the new field admitted by construction (`Presented`, checked without factoring);
    - `nf_relative`: relative fields, and minimal polynomials over a subfield (degree from a modular rank, then the relation and one inconsistency certificate);
    - `nf_reduce`: integral presentations, reductions modulo a prime on G3's factoring (`Code::Rejected` for bad primes), the row unit, a value's trace and norm;
    - `nf_split`: splitting fields by TypeScript's route;
    - in `algebraic`: tensor bases, coordinates and their inverse, generators, and the `Presented` level; in `alg_matrix`: the one-pass inverse.
  - **Parity, the capture and the referee** (`port4-g4.jsonl`, written by `tools/integration-port/vectors-port4-g4.mjs`): TypeScript answered the 214 captured inputs whose answers G0 kept only as "rich" once each (`.task_tmp/port4-g4/referee/`, its own process, 180 s ceiling; all answered, the slowest in under 1 s). 694 distinct calls: 399 identical (coordinates over Q and Q(x), 13 presentations with their inverses and embeddings, 20 splitting fields step by step, minimal polynomials over a subfield, reductions and their rejections with TypeScript's reasons, row units, invariants), 1 where TypeScript stopped on a limit and Rust answers, 1 where both stop, and 293 row units asked outside the rational GCD's evidence scope, where TypeScript answers no unit.
  - **Parity, the recording** (`port4-g4r.jsonl`): TypeScript solved G0's 47 saved problems once more (the owner's one extra run, 2026-12-10), recording every gate boundary of G4, G5 and G7–G13 (`.task_tmp/port4-g4/record/`: a gate stack, calls recorded only where a gate is entered from outside, every argument and answer kept whole as an object store, 5.9 MB). All 47 finished within the 180 s ceiling (the slowest 160 s; four at a time, the two slowest alone), so later gates need no TypeScript run. 987 distinct G4 calls: 881 identical (86 presentations over Q(x) with their generator coordinates, 45 splitting fields, 59 minimal polynomials over a subfield, 21 relative fields and 79 relative coordinates, 22 reductions and 94 reduced constants, 230 presentation values and 125 primitive coordinates, coordinates and row units), 6 TypeScript verifier calls and 100 row units outside the evidence scope not replayed. Some conversions receive a presentation G8 builds by moving a parent's presentation to a linear level (`transportLinearConstants`); those vectors carry the presentation they were given.
  - **WebAssembly:** the same counts inside the plain and SIMD harness modules (kinds 26 and 27: `port4-g4.jsonl` in 325 ms and `port4-g4r.jsonl` in 1,340 ms; with SIMD 322 ms and 1,329 ms), every earlier vector file unchanged; pinned in `records-digest.txt`.
  - **Measured (native, release):**
    - **The inverse (owner decision, 2026-12-10: measure at G4):** four producers of the same inverse, each checked against the others' answer, on G4's own 48 presentations (at most 4×4: the captured fields have degree at most 4) and on a 24×24 power matrix of Q(∛2, √2, √3, √5):

      | Producer | n = 4 (each) | n = 24 |
      |---|---|---|
      | Gauss–Jordan, one pass on [A \| I] | **6 µs** | **21 ms** |
      | Dixon's p-adic lifting | 12 µs | 31 ms |
      | Chinese-remainder adjugate | 14 µs | 26 ms |
      | the trace form W⁻¹·Aᵀ·Q | 58 µs | 78 ms |
      | G2b's column-by-column Gauss–Jordan | 60 µs | 346 ms |

      On the dense 24×24 of a splitting field's presentation (entries up to 37 digits) the order holds: 49.5 ms, against 55 ms for the adjugate and 63 ms for Dixon. The one-pass elimination is fastest at every size measured, so G4 uses it (TypeScript's pivots, so the same inverse and determinant record); it is 10× and 16× faster than G2b's column-by-column port, which every caller of `alg_matrix` can now share.
    - **The presentation at degree 24:** 81 ms, the inverse included; seeds are judged without a matrix.
    - **The vectors:** `port4-g4.jsonl` replays in about 0.4 s and `port4-g4r.jsonl` in about 1.3 s.
    - **A splitting field of degree 24 (Rust only; no captured case comes near it):** x⁴ − x − 1 (Galois group S₄) by TypeScript's route: the presentations take milliseconds (n = 4, 12 and 24 in 0.2 ms, 6 ms and 250 ms), but factoring the quartic over the degree-12 field takes 75 s, and over the degree-24 field it had not finished after about 28 minutes (the run's 30-minute limit). At degree 12 almost all of it is factoring the degree-48 norm over Q (75.4 s, into degrees 24, 12 and 12, PORT3 G1b's factorization); the norms take 0.14 s, their square-free tests 0.8 s, the GCDs 6 ms. Inside that factorization (a second run, 75.8 s in all): modulo 7 the norm splits into 16 factors of degree 3, so the knapsack lattice is used; finding and certifying the factors take 73.2 s (Hensel lifting and one lattice over all coefficients at once), checking the certificate 0.35 s, TypeScript's order and the route the rest.
  - **Outside review (Gemini, 2026-12-10; checked by Claude against the code, the profile above and the literature, `.task_tmp/port4-g4/gemini-g4-review-check.md`):** its two "critical" checker points already hold (the `Presented` check recomputes θ's powers; the modular square-free test skips primes at denominators); its diagnosis of the slow factorization (the norms) was wrong, as the profile shows; its claim that dense matrices favour Dixon is not borne out; one suggestion is wrong as stated (seed 0 can be primitive when the upper levels are linear). Its useful leads go to G4b, the factoring gate the owner placed right after G4 (2026-12-10): known roots in the splitting loop, factoring in a p-adic completion (Belabas 2004; Belabas, van Hoeij, Klüners and Steel 2009), and smaller items on Trager's route.
  - **Checks:**
    - format;
    - clippy with 64-bit and 32-bit digits and for wasm32;
    - the two Integration crates' tests at both digit sizes;
    - the plain and SIMD WebAssembly parity runs;
    - ci-linux's static validators and lint.
  - **TypeScript files not ported as such:** `algebraic-normalized-value` (TypeScript's saved-evidence codec) goes to G15; `algebraic-embedding`'s and `relative-number-field`'s private registries (which object created a value) are Rust's types; `algebraic-presentation`'s per-operation plan cache is not needed (coordinates are computed directly); the verifiers are TypeScript's own checks (G15).
  - **Unit tests:** 11 (the first primitive seed and its relation, an exact rejection, splitting fields of degree 2 and 6, a relative field and its coordinates, a certified minimal polynomial, reductions split, inert and rejected, the integral presentation, a row unit, a trace and norm, a refused embedding, a presentation over Q(x)).

### G4b: factoring at scale (backend; inserted by the owner, 2026-12-10)

- **Why:** G4's stress test, the splitting field of x⁴ − x − 1 (Galois group S₄, degree 24), took 75 s at degree 12 and had not finished after about 28 minutes at degree 24. Almost all of it was Rust's certified factorization over Q of Trager's norms (73.2 s for the degree-48 norm: 16 modular factors of degree 3 modulo 7, Hensel lifting to 2B², then one exact LLL of rank 64 over all coefficients at once). No captured case comes near these sizes, but G5 onwards factor over number fields too.
- **Owner decisions (2026-12-10):**
  - a gate of its own right after G4, before G5, in two commits (G4b1, G4b2), each reported first;
  - scope: factoring over Q at scale, Trager's smaller items, known roots in the splitting loop, factoring over number fields directly;
  - the one-lattice evidence retired, not kept beside its replacement; saved files go to version 4 once for this pull request;
  - no separate Gemini handoff: the G4 reply's leads are the outside input;
  - Encarnación's block constraints recorded, not built (see the G4b1 result).
- **Literature (read in full; notes 14–25 in `.task_tmp/port4-g4/literature-notes.md`):**
  - Belabas–van Hoeij–Klüners–Steel 2009 (the all-coefficients version is "slow and thus not interesting");
  - Hart–van Hoeij–Novocin 2011 and their complexity draft (FLINT's design: a few logarithmic-derivative columns at a time, early termination);
  - van Hoeij 2002, the published version (Lemmas 2.6–2.9: any cut digit above the bound is valid; W ⊆ L at every step is all that correctness needs);
  - Belabas 2004 (Strategy B; the relative algorithm for G4b2);
  - Encarnación 1997 (block constraints on Trager's norms);
  - van Hoeij–Novocin 2010 and Novocin's thesis 2008 (gradual sub-lattice reduction, exact and proved);
  - Klüners' survey; van Hoeij's ISSAC 2013 tutorial;
  - a live search for newer work found nothing that improves on these for Q or number fields; its two hits (arXiv 1912.11837, 2410.15880) are uncertified and exponential, so they are dropped.
- **G4b1 result (2026-12-10):**
  - **Rust:**
    - `knapsack` (new): van Hoeij's recombination fed gradually. One column per step, holding a window of p-adic digits of one coefficient of the logarithmic derivatives (any window above the coefficient's bound is valid). Each step is reduced (integral LLL) and cut exactly by Gram–Schmidt, keeping every true factor's vector. The recombination is solved when the kept rows' first r columns fall into classes whose products divide f, all but one recovered and the last by division. Hensel lifting starts at about 3.5 bits per modular factor above the smallest bound and doubles only when the windows run out. The evidence is the chain of steps (window, unimodular V, rows kept), which the verifier rebuilds and checks. Zassenhaus below 11 modular factors is unchanged;
    - `univariate`: the knapsack path delegates to `knapsack`, and the 2B² precision demand stays only for Zassenhaus;
    - `square_free`: one prime image settles a square-free input over Q before Musser's algorithm. It is used by the ordered factorization over Q and by TypeScript's point choice in the order replay, where exact GCDs over Q of degree 96 had taken minutes;
    - `alg_factor`: the norm's square-freeness is certified by the modular GCD's witness (one prime's Bézout identity over number fields), not the exact Bézout identity over Q. Shift 0 is skipped when the polynomial lies over the field below, since its norm is then a power and TypeScript rejects that shift too;
    - `nf_split` and `nf_proof`: known roots, the owner's decision. After the first step, the roots found so far are divided out and only the rest is factored by Trager's route (route `Deflated`, checked by its own verifier arm). TypeScript's factors and order are kept: its shift, then the order of the factors' norms' leaves, the norm of a linear factor being its root's characteristic polynomial (`nf_present::characteristic_polynomial`);
    - proof format: the certificate's lattice item is the chain of steps; saved files are version 4 (version 3 gets the older-version message).
  - **Measured (native, release):**

    | Case | Before G4b1 | G4b1 |
    |---|---|---|
    | The degree-48 norm's certified factorization over Q (16 modular factors) | 73.2 s | 16 ms |
    | Its certificate's check | 0.35 s | 2.9 ms |
    | x⁴ − x − 1 over the degree-12 field (step 2 of its splitting) | 75 s | 0.17 s |
    | x⁴ − x − 1 over the degree-24 field (step 3), by Trager's route | not finished in 28 min | 2.2 s |
    | The ordered factorization of the degree-96 norm (TypeScript's order) | 345 s | 0.19 s |
    | The whole splitting (`split`, four steps, degree 24) | over 30 min | 2.0 s |

    Inside the 345 s, two exact GCDs over Q dominated: Musser's first GCD of the degree-96 norm (160 s) and TypeScript's point choice testing degree 96, 72 and 48 again. The degree-96 norm's certified factorization (32 modular factors) takes 0.18 s with Hensel lifting, and its check 27 ms. With known roots, step 3's remaining second is eight characteristic polynomials of degree 24 (about 124 ms each, from growing rational coordinates); a modular characteristic polynomial could shorten it later.
  - **Encarnación's block constraints (owner: recorded, not built):** the lattice part of factoring now takes milliseconds, and the constraints could remove at most s − 1 lattice dimensions, so they cannot pay measurably here. They stay a candidate wherever Trager's route meets norms with many modular factors over Q again, for example in G4b2's choice between Trager's route and the direct method.
  - **Parity:** every vector file replays unchanged, natively and in the WebAssembly harness: G2b's factorizations; G4's capture and recording, including all 65 recorded splitting fields through the known-roots route; PORT3's factorizations and proofs. No pinned proof held the retired lattice evidence. Each step of x⁴ − x − 1's splitting gives Trager's full route's factors, order and unit, and its evidence checks.
  - **Unit tests:** 6 new:
    - an irreducible Swinnerton-Dyer polynomial (S₅, at least 16 modular factors) proved irreducible;
    - two Swinnerton-Dyer factors recombined, with tampering refused (a dropped step, a cut row kept back, a non-unimodular transformation, merged factors);
    - a window below its bound refused;
    - the prime-image square-free test over Q;
    - characteristic polynomials by power sums;
    - x³ − 2 split with known roots against Trager's full route, with tampering refused.
  - **Checks:**
    - format;
    - clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD);
    - the workspace tests at both digit sizes;
    - the plain and SIMD WebAssembly parity runs (in the plain module, `port4-g2b.jsonl` 4,101 identical in 2.1 s, `port4-g4.jsonl` 399 in 0.38 s, `port4-g4r.jsonl` 881 in 1.6 s; every earlier file unchanged);
    - ci-linux's static validators and lint;
    - the version-4 change to `runtime.test.ts` is checked in the pull request's CI (no TypeScript test runs after G0).
- **G4b2: not built (owner, 2026-12-10); recorded for later.** G4b closes with G4b1.
  - **The first measurement:** Belabas's §3.11.2 benchmark, run through Rust's Trager route after G4b1. It factors Φₙ(X + Y) for every n ≤ 100, with every factorization verified (scratch `bench/src/bin/belabas.rs`):

    | Field | Rust's Trager route, all n ≤ 100 | Slowest n | Belabas 2004, 1 GHz Athlon (Trager / direct) |
    |---|---|---|---|
    | Q(√2) | 26.7 s | 97: 3.6 s | 7.9 s / 1.8 s |
    | Q(∛3) | 314.6 s | 97: 56.5 s | 20.6 s / 2.4 s |
    | Q(ζ₅) | stopped at 30 min | | 45.0 s / 3.4 s |

  - **The open finding:** on high-degree polynomials over small fields (norms of degree 192 to 288), Rust's Trager route has a bottleneck that G4b1's splitting-field profile did not show. It is not yet located among the norm, its square-free test, the factorization over Q, the GCDs over K and the square-free decomposition over K (scratch `bench/src/bin/tragerprof.rs` times each). No captured case comes near these inputs. Any later gate that factors them starts by profiling this.
  - **What G4b2 would be:** Belabas 2004 §3 over G4's presented fields, on G4b1's gradual machinery:
    - an unramified prime ideal (G3's F_q gives O_K/p);
    - Hensel lifting in the completion;
    - exact rational bounds through the trace form;
    - reconstruction by a reduced basis of p^a, with r_max computed exactly (Lemma 3.8);
    - the relative knapsack with truncation;
    - the choice against Trager's route by a measured crossover, and TypeScript's order replayed through the factors' norms.

    Encarnación's block constraints (recorded at G4b1) belong to the same later decision.

### G5: Cantor, balanced and Pell arithmetic over Q and number fields (backend)

- **Scope:** G0's 8 files (840 code lines): Cantor's arithmetic on ramified models y² = h (deg h = 2g + 1), the balanced divisor arithmetic on split models (deg h = 2g + 2), their registered curve domains over Q and number fields, Mazur's list of rational elliptic orders, and the polynomial Pell solver. 61 captured calls: 6 Cantor domains, 19 balanced domains, 4 closure tables over a polynomial ring, 32 Pell solves. None of G0's 47 saved problems reaches this code; it runs only inside G7, G10 and G12.
- **Literature (read in full, notes in `.task_tmp/port4-g5/literature-notes.md`, every checkable example recomputed in `checks/`):**
  - Cantor 1987;
  - Galbraith–Harrison–Mireles Morales 2008, Mireles Morales's thesis 2008, Sutherland 2019 (balanced divisors);
  - Lindner–Imbert–Jacobson, ISSAC 2020 poster (NUCOMP's measurements);
  - Platonov 2014, Daowsud–Schmidt 2018 (corrected 2022), Zannier 2019, Masser–Zannier 2015 with Flynn's appendix, Merkert's thesis 2017 (Pell equations and continued fractions);
  - Müller–Reitsma 2023 (torsion in genus 3).

  Cantor, Platonov, the ISSAC poster and Müller–Reitsma came from the owner's uploads (the sites refused automated access). Müller–Reitsma's Example 5.3 prints the x⁶ coefficient as 40709761; the point has order 41 only with 407097961, and the Rust tests use the corrected curve.
- **What the reading confirmed:** TypeScript's routes are the published ones, step for step: Cantor's composition and classical reduction; Galbraith–Harrison–Mireles Morales's balanced normalization (ordinary flips, then flips at infinity), with the inverse's weight as Sutherland corrects it (footnote 4: the printed m₁ is n₁); and the plain continued fraction of √h, whose first constant-norm convergent is the least unit (Platonov Theorem 8.2, Merkert Theorem 6.3).
- **Decisions (owner, 2026-12-10):**
  - **Parity source:** G0's 61 captured calls, the hand-made cases of G5's TypeScript tests in Rust's own tests, and TypeScript answering, once each in its own process with the 3-minute ceiling, additions, multiples, inverses and normalizations built from the captured domains, the test curves, the papers' examples and the outside review's curve.
  - **NUCOMP not adopted:** its only measurement shows no gain below genus 5, G5's curves have genus 1 to 3, and it takes different steps, which would change the function factors G7 and G10 consume. Revisit at genus 5 or more.
  - **Two commits:** G5a (Cantor and balanced arithmetic, the domains, Mazur's list) and G5b (the Pell solver). Rust returns TypeScript's exact objects, steps included, since later gates consume them. The arithmetic is written once, generic over the coefficient field, for G7's reuse over finite fields.
- **Not adopted, with sources (recorded):** a multi-modular continued fraction (Merkert Theorem 8.1: a non-Pellian h has bad reduction at every prime); fraction-free returned objects (the answers are TypeScript's unnormalized convergents); certificates of non-Pellianity by reduction modulo two primes (Merkert Remark 8.29), recorded for G10 and G12.
- **Rust-only, to measure at G5b:** the continued fraction's partial quotients from one division of the fixed 2A by sₙ, and s_{n+1} = s_{n−1} + aₙ(tₙ − tₙ₊₁), with no squaring and no exact division (Merkert Theorem 6.1); the same convergents, so the answers stay TypeScript's.
- **G5a result (2026-12-10):**
  - **Rust:**
    - `cantor`: Mumford pairs and their norm quotients, Cantor's composition with both Bézout identities, the classical reduction, addition, signed multiples by binary digits, and the function factors (Miller's functions in factored form), generic over any field, each with its verifier;
    - `balanced`: the balanced model and its two places at infinity from a supplied root of the leading coefficient, balanced divisors (u, v, n), the ordinary and infinity flips, normalization, addition, the inverse and signed multiples, with their verifiers and function factors;
    - `hyper_domain`: the registered Cantor and balanced domains over Q and number fields (the coefficients and the tower checked, the square-free model and its Bézout identity), and Mazur's list.
  - **Parity** (`port4-g5.jsonl`, written by `tools/integration-port/vectors-port4-g5.mjs`): TypeScript answered 126 referee cases once each (`.task_tmp/port4-g5/referee/`, its own process, 180 s ceiling; all answered, the slowest in 79 ms). 138 distinct vectors: 137 identical: 40 domains (13 Cantor and 27 balanced, over Q, Q(√2) and Q(i)), 12 pairs, 8 Cantor additions and 18 multiples up to order 41 in genus 3, 19 balanced normalizations, 8 additions, 8 inverses and 24 multiples up to order 91 in genus 3; 15 of them are refusals (wrong degree, a repeated factor, a wrong root, a malformed pair or weight). Every proof object is compared whole (compositions with both Bézout identities, each reduction and flip, each doubling and addition step) with its function factors, and every failure by its code and reason; Rust's own verifier also accepts each answer. The one vector not replayed is TypeScript's closure table over a polynomial ring, which Rust's generic arithmetic replaces.
  - **WebAssembly:** the same counts inside the plain and SIMD harness modules (kind 28: 113 ms, with SIMD 119 ms), every earlier vector file unchanged; pinned in `records-digest.txt`.
  - **Measured (native, release):** the 138 vectors replay in 80 ms, Rust also verifying every answer; TypeScript took 897 ms for its 126 cases (computation only).
  - **Unit tests:** 21 (Cantor 8, balanced 9, domains 4): the TypeScript tests' cases, known elliptic orders 5, 6 and 8, Müller–Reitsma's orders 41 and 91, the outside review's genus-3 curve of order 5, signed families, cancellation, zero and the neutral input, function products, altered evidence refused, malformed requests with TypeScript's reasons, and the Q(√2) domains.
  - **TypeScript files not ported as such:** `hyperelliptic-cantor`'s closure table over a polynomial ring (Rust's generic arithmetic); the domains' registries and per-operation proof caches (Rust's types).
- **G5b result (2026-12-10):**
  - **Rust:** `pell`, the bounded Pell solver over any field: the polynomial part a₀ of √h, the continued fraction with every step kept, the first constant norm or the degree cut, and TypeScript's verifier (its division check worded for number fields, and for G7's finite fields). In `hyper_domain`, the entry over number fields (`solve_pell`, `verify_pell`) with TypeScript's request checks.
  - **Rust-only: the producer's own check.** TypeScript's producer runs its whole verifier. That includes each step's norm identity pₙ² − h·qₙ² = Nₙ, checked coefficient by coefficient, which dominates on long expansions (15 s of 15.1 s for x⁴ + x + 1 up to degree 40). These identities follow by induction from what is checked at every step (sₙ ≠ 0, tₙ₊₁ = aₙsₙ − tₙ, sₙsₙ₊₁ = h − tₙ₊₁², the convergent recurrences), as in Merkert's thesis, (6.10)–(6.11). The induction was checked line by line, and Gemini's reply gives the same one. So Rust's producer checks the norm identity at the unit only, while the standalone verifier keeps every check. The answers do not change.
  - **Measured and not adopted:** Merkert's Theorem 6.1 recurrence for sₙ₊₁ gives the same values but no gain (272 ms against 258 ms on x⁴ + x + 1 up to degree 40): the expansion is not where the time goes.
  - **Parity** (`port4-g5b.jsonl`, written by the same tool): G0's 32 captured Pell calls, and TypeScript answering 72 referee cases once each (its own process, 180 s ceiling; all within it, the slowest 37.8 s, 115 s in all). The referee cases:
    - Platonov's 26 examples;
    - the degree-29 curve at bounds from 0 to 2⁶⁰;
    - the outside review's cases from G5 and G5b;
    - the Daowsud–Schmidt and Flynn families (units of degree 11);
    - Masser–Zannier's cases, one over Q(i);
    - Merkert's Examples 3, 5 and 7;
    - expansions without a unit over Q, Q(√2) and Q(i);
    - Müller–Reitsma's order-41 point sent to infinity by x = 1/u, a genus-3 unit of degree 41;
    - refusals.

    The result, 89 distinct vectors:
    - 81 identical: every decision compared whole, each step included, and each refusal by its code and reason;
    - 4 where TypeScript stopped on a limit and Rust answers: its 2,048-bit integer limit on three expansions without a unit up to their bound, and its degree limit on one captured call;
    - 2 where both stop: captured budgets of one unit;
    - 2 TypeScript refusals of a ring it did not register, which Rust's types rule out, not replayed.
  - **WebAssembly:** the same counts inside the plain and SIMD harness modules (kind 29: 6.9 s, with SIMD 7.0 s), every earlier vector file unchanged; pinned in `records-digest.txt`.
  - **Measured (native, release):** the 89 vectors replay in 3.6 s. Of that, 3.1 s goes to two expansions TypeScript could not finish within its integer limit (x⁴ − x³ + x and x⁴ + x + 1 up to degree 40: 2.9 s and 0.27 s).

    | Case | TypeScript | Rust |
    |---|---|---|
    | x⁶ + x + 1, no unit up to degree 30 | 37.8 s | 26 ms |
    | Merkert's Example 7, up to degree 30 | 18.2 s | 18 ms |
    | the degree-41 unit | 13.8 s | 101 ms |
    | Platonov's degree-35 unit | 6.0 s | 40 ms |
    | the degree-29 unit | 433 ms | 5.2 ms |

    The standalone verifier keeps TypeScript's cost (14 s for x⁴ + x + 1 up to degree 40), a matter for G15 (Rust's own proof checks).
  - **Outside review (Gemini, 2026-12-10; checked in `.task_tmp/port4-g5/gemini-g5b-review-check.md`):**
    - its "critical" 32-bit truncation of the bound does not apply: the bound is a big integer throughout;
    - its other guardrails already hold;
    - its induction for the norm identity is correct;
    - its cases were recomputed and used, and the degree-41 unit comes from its recipe;
    - its smaller recurrences and a common-denominator representation were not built, since the expansion is not the cost;
    - Blake's 2026 papers on radical extensions are recorded for G14.
  - **Unit tests:** 8: Pell 6 (the degree-29 unit and its logarithmic numerator, bounded absence and the request it binds, Platonov's examples, altered evidence, a repeated factor, both division wordings) and domains 2 (a unit over Q(√2) with its constant norm, refusals with TypeScript's reasons).
  - **TypeScript files not ported as such:** `polynomial-pell`'s closure table (Rust's generic code) and its per-operation proof cache (Rust's types).

### G6: workspace-scoped verification for every agent

- **The decision (owner, 2026-12-10):** "reinforce the policy of testing for all agents working on repo, no full suite runs everytime … only run the targeted workspace that is changing, never wait for others!"
  - It became its own enforcement gate before Integration's Jacobian orders, which became G7; every later gate moved up by one. Records written before 2026-12-11 number them one lower.
  - The owner also chose a TypeScript command, not only the Rust core's.
- **Why:** `npm run test:rust-core` checked every crate at both digit sizes, 20–25 minutes per gate. Most of that time went on crates PORT4 never touches:
  - Equation's vectors (about 2 minutes per digit size);
  - Input's sweeps (about 45 seconds per digit size);
  - their builds.
  Only `rezanova-integration-wasm` depends on `rezanova-integration`.
- **Built:**
  - **AGENTS.md (Resource-Safe Verification Policy):**
    - run only the touched workspace; a shared module (big integers, input, contract, display, the native editor later) also runs its dependents;
    - never wait for, or hold a commit on, other workspaces' checks or any long suite;
    - the full sets run once, in the pull request's CI.
  - **`tools/rust-core-scope.mjs`:**
    - The scope is the crates changed against the merge base with `origin/main` (committed, modified and untracked files) and every crate that depends on them, read from the manifests.
    - The workspace's own files (`Cargo.toml`, `Cargo.lock`, the toolchain, the format settings) and the runner put every crate in scope.
    - A file outside `crates/` that a crate's checks read is listed in `EXTERNAL_INPUTS`: the spike's cases, Input's parity corpus, each module's parity script.
    - The runner's step list is classified, not edited:
      - rustc, formatting and the policy always run;
      - a `--workspace` step gets one `-p` per crate in scope;
      - a `-p` list keeps the crates in scope;
      - a node step belongs to the crate whose WebAssembly file it reads, or whose script it is;
      - an unknown step always runs and is named.
    - So `main`'s Graphing kernel steps are scoped by the same rules, with no edit at merge.
  - **`tools/run-rust-core.mjs`:** the plan before the loop, with `--all`, `--print-scope` and `--base <ref>`. CI's `rust-core` job runs `--all`.
  - **`tools/rust-core-scope.test.mjs`, 6 tests:**
    - the dependency closure;
    - the file mapping;
    - the step narrowing;
    - the options;
    - two guards: every file outside `crates/` that crate code reads must be listed, and every script the runner calls must be classified. These are what keep a new check from silently leaving the scope.
  - **`npm run test:affected` (`tools/run-affected-tests.mjs`):**
    - Vitest's own impact selection since the merge base, for the unit (4 workers) and UI (2 workers) configs, after the same WebAssembly builds as `test:unit`;
    - `--list` prints the files without running them;
    - a change to `package.json` or a Vitest or Vite config selects every test, as Vitest decides.
- **Measured (2026-12-11, the steps the scoped runner selects for an Integration-only change, run once with warm caches):**
  - **11.4 minutes against 20–25** for the whole set; 19 of 33 steps run.
  - Policy, format and the four clippy runs: 1.5 s.
  - The two Integration crates' tests: 4.5 min (64-bit digits) and 5.3 min (32-bit digits).
  - The plain and SIMD module parity runs: 47 s and 48 s; the module builds were cached.
  - The narrowed commands work as cargo commands, including the 32-bit-digit tests on the two crates alone.
  - TypeScript: listed against G5b's commit, `test:affected` selects 5 of 327 unit and UI test files: the ones that load the Integration module through `src/lib/wasm-engine/integration.ts`.

### G7: curves over finite fields, Jacobian orders (backend)

- **Scope:** G0's 10 files (797 code lines):
  - the finite-field Cantor and balanced domains and the Pell entry over F_q (`positive-cantor`, `positive-balanced-cantor`, `positive-pell`);
  - TypeScript's hashed order search and the Cantor and balanced class orders (`finite-class-order-search`, `positive-cantor-order`, `positive-balanced-order`);
  - the reduced-curve bridges (`reduced-cantor-order`, `reduced-balanced-model`, `reduced-balanced-order`, `reduced-infinity-pell-order`).
  - Also G3's deferred divisor-order upgrade.
  - G0 captured 55 calls (domains and Pell only). G0's 47 saved problems never reach this gate's functions.
- **Literature (read in full; notes in `.task_tmp/port4-g6/literature-notes.md`, the folder keeping G0's number):**
  - Macri–Jacobson–Scheidler 2026 (arXiv 2605.15323, 19 pages; WAIFI 2026, 18 pages);
  - Khuri-Makdisi 2004 (25 pages);
  - Hess 2002 (21 pages);
  - Macri's thesis 2025 (183 pages);
  - Derickx–Terao 2026 (22 pages);
  - McGuire's 1994 review of Stichtenoth (10 pages).

  Hess and Macri came from the owner's uploads (both sites refused automated access).
  - **The key.** Hess's maximally reduced divisors (§8) along a rational place A, with Macri's Proposition 3.8.2 and Algorithm 4.1:
    - every degree-zero class has exactly one representative D̃ − r·A, with D̃ ≥ 0 and r least;
    - at that r, ℓ(D + r·A) = 1 and 0 ≤ r ≤ g.
  - **A correction to Hess's Proposition 8.2.** The proposition is stated for any A of degree one, but uniqueness needs A effective. The G7 notes give a genus-two counterexample with a non-effective A; Gemini's reply confirmed it.
- **Outside review (Gemini, 2026-12-11; checked item by item in `.task_tmp/port4-g6/gemini-g7-review-check.md`):**
  - **Adopted:**
    - the zero class and genus 0 through the ordinary path;
    - a test that D and D + div(h) have equal keys.
  - **Corrected:**
    - two misattributed citations (arXiv 2609.25740 is about Goppa codes; "Engin–Şenel 2023" was not found);
    - "strictly best", which overclaimed.
  - **Recorded:**
    - Derickx–Terao and Katz 1981 for G12;
    - Darkaoui–Weimann for G10.
- **The plan (owner, 2026-12-10):**
  - G3's divisor-order proof stays identical, its search multiple included;
  - a unique class key and a hashed search;
  - TypeScript's pairwise search kept only where no key exists;
  - parity from the capture and TypeScript answering once each;
  - the bridges checked by Rust's own tests.
- **Rust:**
  - **`fq_hyper`:** the finite-field Cantor and balanced domains and the Pell entry, with TypeScript's checks and wording. They run G5's generic arithmetic; the generic extended Euclid equals TypeScript's `positiveBezout` on nonzero inputs (least-degree cofactors), tested on 900 random pairs.
  - **`fq_order`:** TypeScript's hashed search on the unique Mumford and balanced representatives, the least order by prime reduction, the principal function, and checked prime exclusions.
  - **`reduced_place`:** gains `verify_place` and `evaluate_integral` (TypeScript's `verifyReducedPlace` and `evaluateReducedPlaceIntegral`); `reduced_divisor` gains `verify_divisor`.
  - **`reduced_hyper`:** the Cantor and balanced bridges. Each place is carried to the model's group: split and ramified places by their y-residue, inert places as the zero class with the prime as their function, the infinities by their weights. Every step's function is kept, so order · divisor = div(Π f^e) is a checked witness.
  - **`reduced_pell`:** the order of c·(∞⁺ − ∞⁻) from the least Pell unit, as d/gcd(d, c).
  - **`class_key`:** G3's upgrade.
    - **The key and its arithmetic:**
      - the key is I(D̃)⁻¹: a canonical Hermite basis on the finite chart, and at infinity the canonical local form of u^r·I(D̃)⁻¹;
      - a sum multiplies the two inverses, then reduces from the top down;
      - each new key is the Riemann–Roch lattice shifted by f⁻¹, so no ideal is inverted.
    - **The order:** baby steps until a key repeats, then giant steps until one meets a baby step. That gives the exact order m.
    - **The search multiple:** TypeScript's first match depends on m and its step s alone: m·⌊s/m⌋ when m ≤ s, and m otherwise. A giant step j meets baby step k exactly when m divides j·s − k.
    - **Without a rational place,** TypeScript's search runs as it is (`pairwise_order`).
- **Parity:**
  - **The vectors** (`port4-g7.jsonl`, written by `tools/integration-port/vectors-port4-g7.mjs`):
    - G0's 55 captured calls;
    - TypeScript answering 115 referee cases once each (`.task_tmp/port4-g7/referee/`, its own process, 180 s ceiling). They were built from the TypeScript tests and further curves over F_3 to F_101, F_9, F_25 and F_27, in genus one to three, with refusals.
  - **The result, 145 distinct vectors:**
    - 143 identical: every proof object, step and function factor; the orders with their bound, multiples and exclusions; each refusal by its code and reason;
    - 1 where TypeScript stopped at the ceiling and Rust answers: Pell over F_25 up to degree 200;
    - 1 TypeScript closure table, not replayed.
  - **TypeScript's time:** 10.4 s of computation for the other 114, the slowest 5.2 s (a genus-three order over F_101). Rust replays all 145 in 0.26 s, verifiers included.
  - **G3's recording:** 2,395 of 2,395 calls still identical, the 12 divisor orders now through the keyed search.
  - **WebAssembly:** the new vectors are kind 30, pinned in `records-digest.txt`.
- **Measured (native, release, best of three; both searches give the identical proof):**

  | Case | Keyed search | TypeScript's search | Gain |
  |---|---|---|---|
  | TypeScript's 12 recorded divisor orders | 66.7 ms | 278.9 ms | 4.2× |
  | g = 1, q = 31, order 38 | 18.5 ms | 125.3 ms | 6.8× |
  | g = 1, q = 101, order 23 | 20.6 ms | 72.5 ms | 3.5× |
  | g = 1, q = 1009, order 1010 | 91.2 ms | 1,534.8 ms | 16.8× |
  | g = 2, q = 7, order 59 | 26.8 ms | 122.1 ms | 4.5× |
  | g = 2, q = 31, order 28 | 44.6 ms | 211.4 ms | 4.7× |
  | g = 3, q = 7, order 344 | 123.8 ms | 1,036.0 ms | 8.4× |
  | g = 2, q = 101, order 10,546 | 390.3 ms | not run | — |
  | g = 3, q = 31, order 14,834 | 873.9 ms | not run | — |

  The gain grows with the order: TypeScript compares about m + s pairs, the keyed search adds about 2s classes.
- **Not built (owner, 2026-12-11: G7 committed without them, kept for later):**
  - **A binary search over r:** at genus ≤ 3 it never needs fewer Riemann–Roch spaces than the top-down search (counted).
  - **The one-reduction key at a totally ramified infinity** (Hess's Theorem 7.1; the outside review's §4.2): one reduction would give every ℓ(D + r·A), but it trades the top-down search's one empty-space test for the n + 1 valuations at A that it needs, each about a Riemann–Roch space's cost by G3's timings; no gain expected at n = 2 and genus one to three. Worth measuring at larger n or genus.
  - **The early exit:** a space known to be nonzero could stop at its first row of weight ≤ 0, but only the second space of a sum is such a space, and the shortcut would skip the space's checker.
  - Profiling was not possible on this machine (perf blocked by the kernel's setting), so these are estimates, not measurements.
- **Unit tests:** 27:
  - **domains and Pell (9):** TypeScript's cases; refusals with TypeScript's reasons; the Bézout equality;
  - **orders (6):** orders 1 to 4, 17 and 29; forged proofs refused; the hashed search returning the order at every point of four curves;
  - **bridges (7):**
    - orders 2 and 3;
    - an inert place and a degree-two split place;
    - both infinities;
    - every principal witness checked against its divisor;
    - the orders against G3's search and against each other: order 13 at every rational point of y² = x³ + 3 over F_7, 17 in genus two over F_3, 29 over F_7 and F_11;
  - **class keys (5):**
    - equal keys exactly for equal classes, against Riemann–Roch principality on four curves;
    - D and D + div(h);
    - the keyed proof equal to TypeScript's search on odd and even models, with the key's place at infinity or finite;
    - a pointless genus-two curve over F_3 keeping TypeScript's search;
    - the first-match formula against TypeScript's loops for every bound up to 400.
- **TypeScript files not ported as such:** the domains' registries and proof caches (Rust's types); `positiveCantorArithmetic`'s closure table (the generic arithmetic).
- **Harness:** G5's answer writers are now shared, generic over the coefficient field (`harness/hyper_shape.rs`); G5's parity is unchanged.

### G8: function fields over Q(x), integral bases and the constant field (backend)

- **Scope:** G0's 8 files (737 code lines): `algebraic-integral-model`, `algebraic-order`, `algebraic-integral-basis`, `algebraic-constant-space`, `algebraic-constant-field`, `algebraic-conditions`, `algebraic-function-power`, `polynomial-module`. G0 captured 1,063 calls; the recording of G0's 47 saved problems holds their 47 certifications and 1,882 more calls entered from later gates (Hermite forms, conditions, reciprocals, powers).
- **Literature (read in full; notes in `.task_tmp/port4-g8/literature-notes.md`):**
  - Trager's thesis 1984 (83 pages; the owner's upload): Round 2 over K[x] and its improved loop (ch. 2), the exact constant field and absolute irreducibility (ch. 3);
  - van Hoeij 1994 (integral bases from Puiseux expansions);
  - Stainsby 2015 (arXiv 1506.01904; MaxMin on OM data);
  - Poteaux–Weimann 2024 (arXiv 2405.13577) and 2026 (arXiv 2607.02153): fast OM, MaxMin and CRT.
  - **TypeScript against Trager:** Round 2 in his sense, not his improved loop: one prime per round with the whole new discriminant refactored, trace kernels over each residue field, and a full Round 2 over Q[u] at infinity. Theorem 2 settles that the trace radical is the radical in characteristic 0.
- **Outside review (Gemini, 2026-12-11; checked item by item in `.task_tmp/port4-g8/gemini-g8-review-check.md`):**
  - **Confirmed and adopted:**
    - a Round 2 step depends only on the order and the new module (TypeScript's d is monic, so its non-monic caveat never arises);
    - failed primitive-element seeds rejected at a rational point (evaluation is injective on K°);
    - test-time checks: both charts' discriminants prime by prime, the genus a non-negative integer, Trager's divisibility tests on [K°:Q], the known outcome of repeated primes, the idealizer's denominator 1 or p;
    - 13 stress curves for the referee: all 12 claimed discriminants match exact computation, and the genus, constant-field and index claims were checked by hand; one correction (case 4's infinity index is u⁴ under TypeScript's scaling by u³, not u).
  - **Recorded for the later route (mathematics right, the records would change at the time):** a certified multimodular kernel, constants from a basis normal at infinity, skipping the solve when K° = Q is certified, the minimal polynomial over Q, the kernel moved between rounds, Trager's joint radical.
  - **Dropped:** the transition-matrix discriminant check (it holds for any two bases), unsupported speed thresholds and cost formulas.
  - All cited papers exist as cited (arXiv, Crossref); none is used in G8.
- **Decisions (owner, 2026-12-11):**
  - parity from the capture, the recorded certifications and a TypeScript referee of harder curves; one commit; G8 on its own branch (`claude/port4-g8`);
  - Round 2 ported step for step; the faster published routes (MaxMin with fast OM, van Hoeij's Puiseux method, Trager's improved loop) recorded for G14 or later;
  - **linear solves compared by their unique results** (reduced echelon form, rank, pivots, solution, nullspace; consistent systems only), as G2b and G4 compare inverses by value; Hermite forms stay step for step;
  - **integral models admitted by transport** (below).
- **Rust:**
  - **`alg_model`:** Q(x) values in TypeScript's form (numerator, monic denominator) over PORT3's elements; the LCM chain with its Bézout steps; x → 1/u; the integral model on each chart. The model's field is admitted by transport (`Irreducibility::Transported` in `algebraic`): the presentation's relation moved by the identity or x → 1/u, then scaled by d, is irreducible exactly when the presentation's is, so nothing is factored over Q(x), where TypeScript factors again.
  - **`alg_order`:** orders with their multiplication tables, traces checked by Newton's identities, the trace form and the discriminant; inverses and determinants from one Gauss–Jordan pass each (`alg_matrix::invert_determinant`, the determinant as the product of the pivots).
  - **`alg_basis`:** TypeScript's Round 2: per round the discriminant's factorization; per repeated prime the residue field, the trace kernel, the radical's and the idealizer's Hermite forms (TypeScript's elimination), the new order and the inclusion with its index. Each step is checked once (TypeScript's producer checks every attempt twice); the verifier is separate. The module wrapper over Q[x] applies the row unit only inside TypeScript's rational GCD scope, an input of the call.
  - **`alg_space`:** the constant space as one linear system over Q, TypeScript's bounds and remainders.
  - **`alg_constants`:** every height from Q(x) up; degree-one levels transported from their parent; the primitive element's seeds screened at a rational point, then TypeScript's rank solve, coordinates, descent over Q(x) (row for row: the product of the denominators, the support highest exponent first) and solve, number field, parent coordinates and conditions.
  - **`alg_conditions`:** the provenance conditions over Q or Q(x) (paths count Q(x) as height one), and powers.
- **Parity:**
  - **The vectors** (written by `tools/integration-port/vectors-port4-g8.mjs`; certifications, and any answer above 64 KB, kept as the FNV-1a 64 digest of their normalized JSON, as `tests/records.rs` pins full results):
    - `port4-g8.jsonl`, 898 distinct: G0's 1,063 captured calls (429 Hermite forms, 145 polynomial scalars, 60 integral models, 42 reciprocals, 21 LCM chains, 97 source lists, 43 powers, 3 condition lists, 2 certifications kept whole), and the G8 referee's 54 cases;
    - `port4-g8r.jsonl`, 734 distinct: the recording of the 47 saved problems (22 distinct certifications, 389 Hermite forms, 271 condition lists, 25 source lists, 12 reciprocals, 11 powers).
  - **The referee:** TypeScript answering 55 cases once each (its own process, 180 s ceiling): the 38 distinct captured certifications whose answers G0 kept only as "rich", the 13 stress curves of the outside review and four of ours (a degree-one level, y⁵ = x²(x − 1)³, the Fermat cubic, Trager's y⁴ − 2x²). 52 answered, 1 refused on TypeScript's integer cap, 2 stopped at the ceiling.
  - **The result:**
    - `port4-g8.jsonl`: 893 identical (answers and failures by code and reason), 2 better (6b, (y² − x³ − 1)³ − 2x³: TypeScript refused on its integer cap, Rust answers in 0.57 s; 7a, (y − x)⁴ − 2(x² + 1)⁴: TypeScript stopped at 180 s, Rust answers in 6.5 s), 1 where both stop (a test's small budget), 2 verifiers not replayed;
    - `port4-g8r.jsonl`: 730 identical, 4 verifiers and accessors not replayed;
    - every Hermite form step for step; 316 identical only inside TypeScript's rational GCD scope, an input the capture did not record (the harness replays outside, then inside);
    - the independent checks pass on all 162 certified levels.
  - **Left out of the committed vectors:** 8b (the tower y² = x³ − x, z² = y + x): TypeScript stopped at 180 s; Rust stops at the case's work budget (20 × 10⁹) after 72 s; without a budget it answers (constant field Q) in 847 s. Neither side answers within the case, so it compares nothing, and its 72 s would be paid by every replay.
  - **WebAssembly:** the new vectors are kinds 31 and 32, pinned in `records-digest.txt`.
- **Measured (native, release, best of three; TypeScript's times from the referee, its own process):**
  - **The referee's 52 answered cases:** Rust 1.76 s in all, TypeScript 197.9 s (about 110×). The captured certifications 20× to 160× (y² = x³ − 2: 112 ms → 1.9 ms); the stress curves 70× to 470× (5i, Q(i) in genus one: 64.6 s → 138 ms); the height-eight towers 9× to 18×, their time in the degree-one levels.
  - **The 47 recorded problems' 22 distinct certifications:** 870 ms in Rust, most of it the two height-31 towers (451 ms and 275 ms, almost all of it their 29 degree-one levels).
  - **Each step checked once:** the full verifier costs 818 ms on those 22, which a producer verifying itself (as TypeScript's does) would add.
  - **Admission by transport:** factoring the 44 models over Q(x) would cost Rust 18 ms on those 22 (2%).
  - **The linear solves:** the constant space's system takes at most 0.2 ms a case, so the faster solve routes the decision permits are not built: the time is not there.
  - **The seed screen:** never rejected a seed on any input (seed 1 worked throughout, constant fields of degree 3 and 4 included); it stays as an exact, cheap guard.
- **Not built (recorded for G14 or later):**
  - **The faster solve routes the decision permits:** a certified multimodular trace kernel, the constants from a basis normal at infinity, skipping the constant space's solve when K° = Q is certified, the minimal polynomial over Q. The solves are not where the time is (above).
  - **The faster integral-basis routes:** Trager's improved loop (all primes at once, only the power of u at infinity), Stainsby's MaxMin with Poteaux–Weimann's fast OM, van Hoeij's Puiseux method. They change the records, so they are route replacements for the owner. 8b shows where they would pay: its finite closure takes 0.2 s (2 rounds), its infinity closure about 850 s (17 rounds, 51 attempts), where TypeScript scales the generator by the LCM of the denominators (u⁶ there) and then removes the large power of u from the discriminant one idealizer step per round, after a full Round 2 over Q[u] that repeats the finite primes.
  - **The degree-one levels of tall towers** (most of the height-31 towers' time, in Rust as in TypeScript): each level recomputes its conditions and derivatives through every level below; a later gate could share them, keeping each level's record.
- **Unit tests:** 8 (models and orders on y² = x; Round 2 on TypeScript's three curves and a refused extra round; their constant spaces with zero derivatives and a forged one refused; the constant fields Q, Q(√2), Q(√2, √3) and Trager's y⁴ − 2x² with a forged combination refused; construction paths counting Q(x) as height one; powers).
- **TypeScript files not ported as such:** `algebraic-proof-reuse` and the recursive frames (Rust's ownership and loops); the descent over Q(x) is G8's own port of `recursive-coefficient-system` for that base, row for row, since PORT3's `coefficients` clears by the LCM and its rows may differ by polynomial factors (harmless where only the solution was compared, not here).
- **Harness:** the referee and recording answers are compared through one normalized JSON form (`harness/port4_g8.rs` writes Rust's records in the tool's shape); `replay_report` and `answer_text` list every disagreement and Rust's answer to one vector, for diagnosis.

### G9: the curve over its exact constants: lattices, ideals, Riemann–Roch spaces, residue algebras, models, base change (backend)

- **Scope:** G0's 15 files (1,669 code lines): `algebraic-curve-coordinates`, `algebraic-curve-lattice`, `algebraic-curve`, `algebraic-curve-base-change`, `algebraic-hess-lattice`, `algebraic-fractional-ideal`, `algebraic-residue-algebra`, `algebraic-coefficient-system`, `algebraic-constant-quotient`, `algebraic-global-functions`, `quadratic-curve-presentation`, `elliptic-curve-model`, `hyperelliptic-curve-model`, `ramified-hyperelliptic-model`, `rational-curve-parametrization`. G0 captured 2,439 calls (old gate 8); the recording of the 47 saved problems holds their G9 calls with whole proof objects.
- **What G9 is:** the curve K over its exact constant field C (a number field, certified by G8), seen as a degree-n extension of C(x) through G8's presentation primitive θ (N = n·[C:Q]); the N×N coordinate matrix over Q(x) inverted once; G8's maximal orders rewritten as C[x] and C[u] lattices (an LCM chain with Bézout steps, then a Hermite form, a basis and an inverse); Hess's Riemann–Roch reduction; ideals (products, inverses, intersections); residue algebras O/pO factored by Trager over the residue field; coefficient systems and L(0) = C; the quadratic, Weierstrass, split and ramified hyperelliptic models and rational parametrizations; the base change C → C′ and the constant quotient back.
- **Literature (read in full; notes in `.task_tmp/port4-g9/literature-notes.md`):**
  - reused from G3 and G8: Hess 2002, Mulders–Storjohann, Bauch, Neiger–Vu, Darkaoui–Weimann 2026, Le Gluher–Spaenlehauer, Khuri-Makdisi, Trager 1984; from G2a: Monagan–van Hoeij's modular GCD over number fields with MQRR (the fraction reduction below);
  - new: Cheng–Labahn 2007 (modular polynomial-matrix normal forms; 18 of 18 pages), Q. Cheng 2026 (arXiv 2606.26993, two-element ideal arithmetic; 22 of 22), Abelard–Berardini–Couvreur–Lecerf 2022 (Riemann–Roch spaces via Puiseux expansions, J. Complexity 73; the owner's upload; 45 of 45);
  - one paper fetched under a wrong identification (arXiv 2208.12725, Berardini–Couvreur–Lecerf's Brill–Noether proof) dropped after 10 of 30 pages.
  - **TypeScript against the literature:** Hess's reduction as Hess states it (the first reduced-echelon nullspace vector, then the target of largest weight; weights −(minimum order at u = 0)); ideals as full-rank C[x]-lattices in Hermite form, products from n² generators, inverses as a preimage checked by I·I⁻¹ = O; residue algebras by a moment-curve primitive search (seeds s = 1, 2, …). The faster published routes (modular normal forms, two-element ideals, Puiseux Riemann–Roch) change the records and are recorded below.
- **Outside review (Gemini, 2026-12-11; checked item by item in `.task_tmp/port4-g9/gemini-g9-review-check.md`, the curve claims computed with Rust):**
  - **Confirmed and adopted (owner: "Adopt all four"):** Hess's degree identity Σwᵢ = g + n − 1 − deg D with ℓ(D) = Σ max(0, 1 − wᵢ) (unit tests on the two genus-two curves); ideal norms multiply (N(a·b) = N(a)·N(b), N(a)·N(a⁻¹) = 1; checked on every product and inverse vector); discriminant transitivity between G8 and G9 (the norm to Q(x) of G9's C[x] discriminant against G8's, monic, both charts; checked on every curve the replay certifies); the residue-seed guard (at most n(n−1)²/2 failing seeds, so the search stops with a typed failure past n(n−1)²/2 + 1).
  - **Confirmed by computation:** every stress curve's constant field, genus, places and models but 4c (below); the regular-extension theorem behind the base change (Trager 1984 ch. 3, read at G8).
  - **Wrong for TypeScript's route:** 4c (x·y³ + y² − y + x + 2 "has a linear-in-x parametrization"): TypeScript clears θ's relation by the product of the denominators, so its coefficients are quadratic in x and it finds none; Rust agrees.
  - **The two speedups, measured first (owner: "After measuring"):** neither is where the time was (below), so neither is built: after the GCD route the slowest Riemann–Roch space takes 104 ms and the N×N coordinate inverse 0.4 ms on the largest curve.
  - **Recorded for G14 or later:** the codifferent inverse, two-element ideals, modular Popov/Hermite forms, Chen–Du–Kauers's lazy Hermite reduction (a lead for G11), Puiseux places (for the gate that brings Puiseux expansions).
  - **Dropped:** the characteristic-polynomial primitivity test (the review's own counts show the rank test is cheaper for n ≤ 8).
  - All cited papers exist as cited (arXiv 2602.08027, 1311.4683, 2111.13025, 2102.06538 searched live).
- **Decisions (owner, 2026-12-11):**
  - parity from the same three sources as G8: G0's capture, the recording of the 47 saved problems, and a TypeScript referee of harder curves (each case once, 180 s ceiling; "All, stops recorded");
  - TypeScript's route step for step; the faster routes recorded for G14 or later;
  - **the base change admitted by theorem, at both levels:** γ's relation m over Q(x) is irreducible because it is over Q (Gauss); θ's relation over C′(x) because K/C(x) is regular when C = K°, which G8 certifies (`Irreducibility::Regular`, checked by the base change itself through a `Deferred` callback), where TypeScript factors over C′(x) again;
  - the outside review's four checks adopted; its speedups only after measuring;
  - **after measuring, fractions over C(x) reduced by G2a's modular GCD** ("Modular GCD"), and the ABCL curve kept in the committed vectors ("Keep it").
- **Rust:**
  - **`alg_lattice` and `alg_hess`:** G3's lattices and Hess's reduction made generic over the constant field (a `Rules` trait: Bézout steps, their check, the row unit, the reasons); G3's `fq_lattice` and `fq_hess` delegate (rules `Positive`), and G3's vectors replay unchanged. Hess's checker verifies without replaying.
  - **`alg_curve`:** the curve setting (native constants from G8, or C′ after a base change), the expanded basis θⁱ·cʲ and its N×N inverse, the chart orders as lattices with their tables, traces, trace form and discriminant; certification and its verifier. TypeScript's rational GCD evidence scope is an input of the call (the number-field row unit is the LCM of the denominators over the content). Its fields C(x) and C(u) reduce fractions by the modular GCD (`curve_field`).
  - **`alg_ideal`:** ideals, products, inverses (preimage of the n²×n matrix, checked by I·I⁻¹ = O), intersections, power bases.
  - **`alg_residue`:** residue algebras O/pO (seeds with the guard, the relation, Trager's factorization over the residue field), coefficient systems, L(0) = C, global functions and coordinates.
  - **`alg_models`:** the quadratic presentation and basis, the Weierstrass model (the non-monic cubic scaled by δ), the split and ramified hyperelliptic models (with G5's Cantor domain), rational parametrizations (degree one, or linear in x by the product of the denominators, as TypeScript).
  - **`alg_base_change`:** Q(x)(γ) lifted, then θ, both admitted as regular extensions; orders transported and re-certified.
  - **`alg_quotient`:** the constant quotient through a relative number field (weights, maps, conversions).
  - **Shared:** `Irreducibility::Regular` and `Deferred` in `algebraic` (a regular level's check supplied by the caller; `alg_factor` refuses a regular level without one); an optional reduction route in `rational_function::FractionField` (`with_gcd`; fields built with `new` keep Euclid's GCD, so no earlier gate's code path changes); `nf_gcd::modular_gcd`, the modular GCD without the producer guard, so that fraction arithmetic stays allowed during replay as Euclid's is.
- **Parity:**
  - **The vectors** (written by `tools/integration-port/vectors-port4-g9.mjs`; curves, base changes and any answer above 64 KB kept as the FNV-1a 64 digest of their normalized JSON):
    - `port4-g9.jsonl`, 2,396 distinct: G0's 2,439 captured calls (2,296 distinct: 578 ideals, 493 lattices, 293 reciprocals, 292 LCM chains, 159 residues, 133 orders at zero, 76 unit ideals, 58 coefficient systems, 48 combinations, 41 native constants, 30 preimages, 27 evaluations, 56 models, 6 global spaces, 6 verifiers) and 100 from the referee;
    - `port4-g9r.jsonl`, 2,485 distinct: the recording of the 47 saved problems (22 curve certifications, 540 containments, 426 products, 330 order coordinates, 214 equalities, 175 order natives, 151 ideals, 133 LCM chains, 133 power bases, 60 residue algebras, 50 unit ideals, 48 lattices, 40 Hess spaces, 23 inverses, 12 base changes, 56 constant-quotient calls, 52 coefficient systems and combinations, 5 reciprocals, 15 verifiers).
  - **Base-changed curves in the capture:** G0's capture names a base-changed curve by its owner Q(x)(γ)(θ) only; the base-change call itself was never captured. All 68 such vectors start from C = Q (θ's relation lies in Q(x)), where the change is determined (the source Q(x)(y) with θ's relation, C′ = Q(γ), Q's one embedding), so the tool rebuilds it and Rust replays the base change. Certifying the changed tower directly gives another basis.
  - **The referee:** TypeScript answering 102 cases once each (its own process, 180 s ceiling): 20 curves (the review's stress curves 1a′, 1b, 1c, 1c-heavy, 1d, 1d-heavy, 2a, 2b, 3, 4a, 4b even and odd, 4c, the 1a tower; the ABCL degree-seven curve; Trager's y⁴ − 2x², the Fermat cubic, y⁵ = x²(x − 1)³, y² = x, y³ + xy + 1), the five models on 12 of them, 9 Riemann–Roch spaces, 6 residue algebras, 4 ideal inverses, 1 product and 2 base changes. None reached the ceiling. TypeScript stopped on its integer cap (2048 bits) building the constant fields of 1c-heavy, 1d-heavy and the ABCL curve (so also the ABCL residue algebra, which compares nothing) and in the base change of 1a′ to Q(√2, i). One case was the referee's own error: its plan built (x, y)·O on 2b from θ's powers instead of the order's basis, which is not an ideal there, and TypeScript rightly refused it before the call; the corrected case was added and answered once.
  - **The result:**
    - `port4-g9.jsonl`: 2,386 identical (answers and failures by code and reason), 4 better (TypeScript stopped on its integer cap, Rust answers: 1c-heavy 0.54 s, 1d-heavy 3.1 s, the ABCL curve 11.4 s, of which 10.7 s is G8's constant field, the base change to Q(√2, i) 1.9 ms), 6 verifiers not replayed;
    - `port4-g9r.jsonl`: 2,470 identical, 15 verifiers not replayed;
    - every Hermite form step for step; 581 identical only inside TypeScript's rational GCD scope, an input the capture did not record (the harness replays outside, then inside);
    - the adopted checks: ideal norms multiply on all 449 products and inverses; discriminant transitivity on both charts of every curve the replay certifies.
  - **WebAssembly:** the new vectors are kinds 33 and 34, pinned in `records-digest.txt`.
- **Measured (native, release; TypeScript's times from the referee, its own process):**
  - **Where the time was:** 99% of every slow G9 case was reducing fractions over C(x) by the Euclidean GCD: the ABCL curve's 7×7 trace-form inverse 11.3 of 11.4 s, the slowest Riemann–Roch space (27 steps) 8.84 of 8.88 s. With G2a's modular GCD (the owner's decision): the trace-form inverse 10.9 s → 254 ms on the finite chart and 1.44 s → 90 ms at infinity, that space 8.74 s → 104 ms; the whole replays 30.1 s → 18.3 s (`port4-g9.jsonl`) and 24.6 s → 7.0 s (`port4-g9r.jsonl`), the rest mostly G8's constant fields (the ABCL curve's 10.7 s). Every vector identical before and after.
  - **The referee's cases** (Rust best of three, the curve certified before; TypeScript's timed call as the referee ran it): TypeScript's G9 entry points first replay their inputs' certification (a curve certification re-checks the constant field; each model call replays the curve's), which Rust's owned, once-checked certificates do not need, so the fair comparison counts Rust's certification from scratch: the 17 curves both answer 32.8 s in TypeScript, 0.68 s in Rust (about 48×; 1b 11.9 s → 136 ms, y⁵ = x²(x − 1)³ 5.8 s → 144 ms); ideal inverses about 40×, the product 27×, residue algebras 76×, the base change to Q(i) 246×, Riemann–Roch spaces 5× (TypeScript 1–2 ms each); the 60 model calls 78.2 s in TypeScript, almost all of it the replayed curve certification, 4.4 ms in Rust on certified curves. The four TypeScript stops in Rust: 1c-heavy 0.55 s, 1d-heavy 3.2 s, the ABCL curve 11.3 s (10.7 s of it G8's constant field, its G9 step 0.42 s), the base change to Q(√2, i) 1.9 ms.
  - **The GCD route's cost on small cases:** the smallest operations became 20–35% slower (all below a millisecond, the Riemann–Roch spaces 2.7 → 3.6 ms in all), against the 16× to 84× on the cases that took seconds. Scratch bench in `.task_tmp/port4-g9/bench/`.
- **Not built (recorded for G14 or later):**
  - **The review's two speedups** (incremental infinity coordinates in Hess's loop, a faster coordinate inverse): measured, not where the time is (above).
  - **The faster routes that change the records:** modular or Popov normal forms (Cheng–Labahn, Neiger–Vu), two-element ideals with the codifferent inverse (Q. Cheng), Puiseux Riemann–Roch (Abelard–Berardini–Couvreur–Lecerf), Darkaoui–Weimann, Berthomieu–Neiger–Passe 2026. They are route replacements for the owner.
  - **G8's arithmetic:** the ABCL curve's constant field (10.7 s) is now most of the replay; G8's Q(x) values could take the same kind of route, a G8 change.
- **Unit tests:** 10, one ignored (the elliptic and Trager curves over their exact constants in both scopes, with a forged trace refused; ideals of an elliptic curve; residue algebras, coefficient systems and constants; the review's stress curves, places over x of the singular curves, Riemann–Roch dimensions on the genus-two curves with Σw = 3 − 2m, the models of the review's curves; y² = x³ − x from Q to Q(i) with forged images refused; values of the base change as polynomials in i; ignored: the ABCL degree-seven curve).
- **Harness:** `harness/port4_g9.rs` replays outside, then inside TypeScript's rational GCD scope; certified curves and base changes cached by tower and scope; `replay_report`, `answer_text`, `Replayer` and the ignored `report_g9`, `timing_g9`, `probe_g9` and `bench_g9` tests for diagnosis and measurement.

### G10: places, valuations, divisors, Riemann–Roch on divisors, local expansions, good reduction and hyperelliptic classes (backend)

- **Scope:** G0's 22 files (1,676 code lines; G0's old "G9"): `algebraic-place`, `algebraic-valuation`, `algebraic-ideal-power`, `algebraic-divisor`, `algebraic-riemann-roch`, `algebraic-rr-constant-projection`, `algebraic-principality`, `algebraic-rr-principality`, `algebraic-local`, `algebraic-covered-uniformizer`, `algebraic-canonical-geometry`, `algebraic-curve-geometry`, `algebraic-factored-function`, `algebraic-good-reduction`, `algebraic-place-integral-model`, `hyperelliptic-cantor-place`, `hyperelliptic-cantor-divisor`, `hyperelliptic-cantor-principality`, `hyperelliptic-balanced-place`, `hyperelliptic-balanced-divisor`, `hyperelliptic-pell-unit`, `hyperelliptic-infinity-principality`. G0 captured 795 calls (382 kept only as "large"); the recording of the 47 saved problems holds 1,966 G10 calls with whole proof objects (46 problems). Neither reaches the hyperelliptic class routes.
- **What G10 is:** the places of the curve over a prime of C[x] or C[u] (the residue algebra O/pO factored by Trager, each residue field, the residue map's kernel and the place ideal; Σ e·f = n and Π Pᵢ^eᵢ = pO checked), valuations (the norm and denominator orders, then the place's powers until the integral numerator leaves them), divisors combined by place equality, principal divisors (the denominator and the norm factored over C, every support prime decomposed, degree zero), Riemann–Roch spaces of divisors (ideal powers on both charts, G9's Hess reduction), the constant projection and principality by both rules, local parameters and expansions to a precision, the canonical divisor and the genus, the curve's geometry (L(0) = C), factored functions, good reduction at a prime of C (number reductions, the reduced orders' maximality, the reduced model and its genus) and place integral models; on hyperelliptic curves, divisor classes by Cantor's arithmetic on the odd model, the balanced arithmetic on the even model and Pell units for c·(∞⁺ − ∞⁻).
- **Literature (read in full; notes in `.task_tmp/port4-g10/literature-notes.md`):** Guàrdia–Montes–Nart FoCM 2013 (30 pages) and Acta Arith. 2010 (22), Nart 2014 (21), Bauch 2015 (12) and 2016 (32), Alberich-Carramiñana–Guàrdia–Nart–Poteaux–Roé–Weimann FoCM 2025 (33), Derickx–Terao 2026 (22): 172 pages, all on arXiv. **TypeScript against the literature:** valuations by successive ideal powers and local parameters by the first ideal-basis element of valuation one, where the OM line (valid over C(x) by ACGNPRW 2025) reads valuations from Newton polygons and gives pseudo-generators directly; both change the records (the power lists and the parameter's index are in TypeScript's proofs).
- **Outside review (Gemini, 2026-12-12; checked item by item in `.task_tmp/port4-g10/gemini-g10-review-check.md`, its arithmetic computed and its stress claims asked of TypeScript and Rust):**
  - **Its "mandatory" fixes are already in place, so nothing changed:** the reduced model demands L(0) of dimension one (ruling out a constant-field jump and a reducible reduction) and the multiplication tables' reductions are checked; the balanced transport's weight below range is normalized by G5's flips (TypeScript's own answer on y² = x⁶ + 1 at x² + 1: n = −1 → 0 by one infinity flip); the Pell unit's orientation (equal leading coefficients) is part of the unit's check. The torsion-injection condition (Katz 1981) concerns G11–G12.
  - **Adopted (owner: "Adopt all"), records unchanged:** the norm identity Σ_{P|p} f_P·v_P(f) = v_p(N(f)) at every support prime and at infinity on every principal divisor (`alg_divisor::check_norm_identity`); the genus from the two charts' discriminants against the canonical divisor's (`alg_geometry::check_canonical_genus`); Hess's weight identity Σw = g + n − 1 − deg D with ℓ(D) = Σ max(0, 1 − w) on every Riemann–Roch space (`alg_rr::check_weight_identity`); ℓ(W) = g and Riemann's theorem in the unit tests.
  - **Its two speedups, after measuring (owner: "After measuring"):** not built. Rust's slowest referee case takes 0.46 s (good reduction on 4c), 0.45 s of it the curve's geometry; neither membership tests nor the reduction are where the time is. Valuations by one anti-uniformizer per place change the records: no longer bound to G14 under the parity of G11 on (below).
  - **Its stress cases** (Pell units of least degree 2 to 6, classes of order 3, 2, 5 and 6 and a principal combination on odd models, a norm-cancelling principal divisor, Riemann–Roch spaces with negative coefficients at ramified places, expansions at e = 2, 3 and f = 2, good reduction first at 11 and at 5): every claim confirmed by TypeScript's answers and replayed identically in Rust; the case over Q(i) is not expressible in the referee's plans (a place's prime with constants beyond Q).
  - Blake arXiv 2608.29482 (read in full at G0): the review's summary is partly off (the parallel Risch heuristic, deciding by divisor classes for curves); Platonov–Fedorov 2024 exists (abstract only), not needed.
- **Decisions (owner, 2026-12-11 and 2026-12-12):** one pull request for G9 and G10; parity from the same three sources; TypeScript's route step for step for G10; the outside review first; the four checks adopted; the speedups after measuring; **from G11 on, parity compares results, not steps** (the "middle option": values, divisors, dimensions and spaces, genus, decisions and the final antiderivative stay compared with TypeScript; internal steps are guarded by verifiers, the adopted checks and equivalence tests for answers with several valid forms).
- **Rust:**
  - **`alg_place`** (L19): decompositions over a prime of either chart, each place's residue field (by factoring again, as TypeScript), kernel, ideal, e, f and degree; place equality; values at a place.
  - **`alg_valuation`** (L20): polynomial orders with their Bézout certificates; valuations with the norm matrix's inverse and determinant, the place's powers until non-membership, bounded by v_p(N)/f. **`alg_ideal`** gains powers of ideals (binary powering, the inverse for negative exponents).
  - **`alg_divisor`** (L21): divisors, sums, multiples, equality; principal divisors.
  - **`alg_rr`** and **`alg_local`** (L22): Riemann–Roch on divisors, coordinates, the constant projection, principality (both rules); local parameters, covered uniformizers and local expansions.
  - **`alg_geometry`** (L23): the canonical divisor and genus, the curve's geometry, factored functions.
  - **`alg_reduction`** and **`alg_hyper_class`** (L24): good reduction and place integral models; Cantor, balanced and Pell classes with TypeScript's verifiers (`alg_hyper_class::verify`).
  - Every TypeScript producer's record has its verifier in Rust; TypeScript's producers re-verify their records, Rust's check each step once.
- **Parity:**
  - **The vectors** (`tools/integration-port/vectors-port4-g10.mjs`; a place named by its prime, chart and index and kept in full only in its decomposition, a divisor by its entries, finite-field values by their coefficients over F_p, the hyperelliptic records in G5's shapes; answers above 16 KB kept as the FNV-1a 64 digest of their normalized JSON, against G9's 64 KB, so the two files take 4.6 MB):
    - `port4-g10.jsonl`, 1,301 distinct: 393 from G0's captured calls with comparable answers (335 polynomial orders, 33 divisors, 25 decompositions; one refusal of TypeScript's proof-size bounds, which Rust does not take, left out) and 908 from the referee (170 principal divisors, 154 decompositions, 49 geometries and 37 canonical divisors, 42 good reductions, 39 expansions, 32 powers, 20 Riemann–Roch spaces and 9 rr-principalities, 18 valuations, 11 local parameters, and 327 on the hyperelliptic routes: 43 Cantor transports, 46 classes, 68 principalities; 9 balanced models, 32 transports, 34 classes, 50 principalities; 11 Pell units, 34 infinity principalities);
    - `port4-g10r.jsonl`, 801 distinct: the recording (315 place equalities, 83 divisors, 78 expansions, 56 integral models, 49 scalar reductions, 42 local parameters, 35 principal divisors, 33 Riemann–Roch spaces, 32 projections, 25 geometries, 23 rr-principalities, 12 good reductions, 6 scales, 12 verifiers).
  - **The referee:** TypeScript answering 934 cases once each (its own process, 180 s ceiling; none reached it): the 382 captured calls G0 kept only as "large", re-asked as captured (35 on base-changed curves, the change rebuilt from the captured owner); 450 plans (the hyperelliptic routes on four odd and four even curves, and the core routes on nine harder curves: the tacnode, the cusp-and-branch curve, ABCL's degree-seven curve, the Fermat cubic, Trager's y⁴ = 2x², 4c, the plane quartic, the Picard curve and y⁵ = x²(x − 1)³); and the review's 102 stress cases. 22 were TypeScript refusals kept as refusal vectors; 26 plans named a place that does not exist (no call).
  - **The result:** `port4-g10.jsonl` 1,301 identical (answers and failures by code and reason), `port4-g10r.jsonl` 789 identical and 12 verifiers not replayed; every record step for step (152 identical only inside TypeScript's rational GCD scope); the adopted checks ran 721 times on the way, none failing.
  - **WebAssembly:** the new vectors are kinds 35 and 36, pinned in `records-digest.txt`.
- **Measured (native, release; TypeScript's times from the referee, its own process, each call timed without building its inputs; Rust's best of three, rebuilding its inputs):** the referee's 886 timed cases take 1,437 s in TypeScript and 9.4 s in Rust (about 153×): expansions 275 s → 1.45 s, good reduction 213 s → 0.82 s, principal divisors 193 s → 1.22 s, curve geometry 123 s → 0.76 s, the captured calls 342 s → 2.40 s. TypeScript's slowest, good reduction on y⁵ = x²(x − 1)³ (84.7 s), takes 0.10 s in Rust. Rust replays both files (2,102 vectors, the checks included) in 22.5 s.
- **Unit tests:** 11 (places over x, a cubic and infinity with a forged ramification refused; polynomial orders and valuations with a forged value and a non-prime refused; divisors and principal divisors with the norm identity and a forged valuation swap refused; Riemann–Roch dimensions with the weight identity, principality by both rules; local parameters and expansions; the genus of five curves with the adopted checks, ℓ(W) = g and Riemann's theorem; factored functions; good reduction and integral models; Cantor, balanced and Pell classes with the witness's divisor equal to D and TypeScript's verifiers refusing forged records).
- **Harness:** `harness/port4_g10.rs` (with `codec.rs` and `hyper.rs`) replays outside, then inside TypeScript's rational GCD scope, rebuilding each vector's places, divisors, models and reductions outside its limits; `replay_report`, `answer_text`, `Replayer` and the ignored `report_g10`, `answers_g10`, `timing_g10` and `bench_g10` tests for diagnosis and measurement.

### G11: differentials, Hermite and infinity reduction, exactness, residues and their relations, primitives and the genus-zero route (backend)

- **Scope:** G0's 22 files (1,812 code lines; G0's old "G10"): `algebraic-differential`, `algebraic-pole-coverage`, `algebraic-differential-reduction`, `algebraic-hermite`, `algebraic-infinity-reduction`, `algebraic-exact-differential`, `rational-curve-exact-differential`, `algebraic-differential-residues`, `algebraic-residue-data`, `algebraic-residue-splitting`, `algebraic-residue-relations`, `algebraic-covered-residues`, `algebraic-integral-residue`, `algebraic-primitive`, `algebraic-native-primitive`, `algebraic-rational-primitive`, `algebraic-elementary-evidence`, `algebraic-native-elementary`, `primitive-verification`, `genus-zero-parameter`, `genus-zero-constant-extension`, `genus-zero-integration`. G0 captured 526 calls (265 kept only as "large"); the recording of the 47 saved problems holds 571 G11 calls with whole proof objects.
- **What G11 is:** f·dx on the curve: its divisor and the places where it can have poles; Trager's integral-basis Hermite reduction of the finite poles; the reduction of the poles at infinity to simple poles, or the proof that none exists (then the integral is not elementary, by Liouville); exactness; the residues of the simple-pole remainder, their minimal polynomials, the residue polynomial and the residue theorem; the residues over their splitting field and their rational relations, whose degree-zero divisors G12–G13 decide; trace-log and native primitives with their derivatives; the elementary evidence (a primitive counts only by differentiating back); genus zero: a parameter t with K = C(t) and the integral through PORT1's rational integrator; PORT1's root-log primitives carried onto a curve.
- **Parity compares results, not TypeScript's steps (owner, 2026-12-12):** kinds and decisions, remainders, residues by place with their minimal polynomials, residue polynomials, split constants and roots, relation bases and divisors, norms, derivatives and conditions exactly; field parts up to a constant (the derivative of the difference must vanish); internal steps guarded by verifiers and the adopted checks.
- **Literature (read in full; notes in `.task_tmp/port4-g11/literature-notes.md`):** Trager's thesis ch. 4–6 (pp. 40–70), Chen–Kauers–Koutschan 2016 (8 pp.), Chen–Du–Kauers 2021 (20) and 2023 (9), Du–Gao–Guo–Li 2023 (9), Schultz's "Trager's algorithm revisited" (32), Bronstein's ISSAC '98 tutorial (35) and INRIA RR-3562 (17), van Hoeij 1997 (19), Sendra–Winkler 1997 (17), Miller 2012 (49), Bertrand 1994 (5), Katz 1981 (22); the last five the owner's uploads. **Against TypeScript:** Schultz's polynomial system replaces Riemann–Roch of the bound divisor plus local expansions at infinity; residues are values of functions at places (Trager p. 57, Schultz §4.4), no expansions; exactness follows from the reduction (a simple-pole remainder is never dG); van Hoeij's canonical divisor and Sendra–Winkler's anticanonical divisor bound the genus-zero constant extension by two. **Not adopted:** Chen–Kauers–Koutschan and Chen–Du–Kauers's polynomial reduction (it decides integrability in the field but not the simple-pole form at infinity, so it would replace exactness, not the infinity reduction); Du et al. 2023 (randomized); Miller 2012 (a heuristic search); Bronstein's lazy Hermite (G8 already gives the basis). Bertrand 1994 and Katz 1981 bear on G12–G13 (Mumford-pair residue divisors; torsion injects at good primes when e < p − 1).
- **Outside reviews (two, 2026-12-12; judged on results only; checked item by item in `.task_tmp/port4-g11/review-check/findings.md`):** every stated stress case verified by exact differentiation (13 + 18 cases and 64 family members); Schultz's printed infinity system has Mᵢⱼ where Mⱼᵢ is meant, and his p. 7 example is wrong as printed (∫(x + y)/(x² + x) dx on y² = x² + x is 2 log(x + 1 + y)), both confirmed; Trager's resultant gives Res_P/e_P (as Trager's thesis states); relation bases must follow TypeScript's pivots for class orders to match. Dropped with reasons: per-factor splitting credited to Kauers 2008 (a heuristic), "diagonal connection for any compositum" (basis-dependent), Blake 2026's parallel Risch (an ansatz over simple radicals), a conic sign test and an integer-factoring "equivalence" (no output change), and four heavier optional checks. Parked: a smaller-field log part by a rational projector (it changes the divisors, hence class orders), Darkaoui–Weimann 2026 (Riemann–Roch for G10), Chen–Cox–Wang 2026 and Combot 2021/2023 (G12 on).
- **Decisions (owner, 2026-12-12):**
  1. Poles at infinity by Schultz §4.3's polynomial system on G9's normal integral basis, **solved layer by layer** (decision 10): θ = x·d/dx, B₀ the leading matrix (eigenvalues −j/e, so kI + B₀ is invertible for k ≥ 1), c·(kI + B₀) = q for k = N, …, 1; a coordinate cᵢ ≠ 0 with δᵢ > k has no polynomial correction and proves that no reduction exists. Schultz's full system stays in the tests as the oracle.
  2. Residues by evaluation at G10's places (finite e·(A/b′)(P), infinity −e·(x·h)(P)); TypeScript's residue theorem; Trager's resultant as an extra check (its nonzero roots are Res_P/e_P).
  3. Exactness decided by the reduction: exact iff it succeeds with remainder zero.
  4. Genus zero over the smallest field found: a known place of degree one, else of odd degree (D = P + m·K, t = u/v), else a place of degree ≤ 2 in div(f) − K for f in L(−K) (Sendra–Winkler; never more than a quadratic extension).
  5. Hermite split: v = v₁v₂ with v₁ = gcd(v, E); modulo v₂ one inverse for all coordinates, modulo v₁ the operator's strongly connected blocks; identical results (the solution is unique).
  6. Referee: the recorded answers plus a targeted referee on the changed methods.
  7. The outside reviews first, after the owner's uploads.
  11. The genus-zero log part built both ways and measured (53 genus-zero inputs, release): with logs, TypeScript's parameter route 5.93 s and a review's direct construction on the curve 39.34 s (faster in 3 of 36); exact inputs 2.72 s against 0.035 s (no parametrization); the direct construction's fields smaller in 3, never larger. **Chosen: the hybrid with grouped logs:** an exact input by the reduction alone; otherwise the parameter route with the residual's log part grouped by residue value (Rothstein–Trager over C′: R(z) = res_t(D, A − z·D′) factored over C′, one root extension per factor, argument gcd(D, A − αD′)), so the fields are the residues' own (TypeScript takes one root extension per factor of the denominator: on y² = x, ∫2x/(x² − 2) dx ends over a field of degree 4, the grouped form over Q). Measured: 6.11 s for the 53 (TypeScript's route 8.66 s, the direct one 39.37 s); exact inputs 0.039 s; two answers over smaller fields (degree 2 and 4 → 1); one stays quadratic (a pointless conic, where the parameter itself needs the extension). The direct construction left production.
- **Rust (7 modules, 3,633 code lines after formatting, the largest 809; each under the cap):**
  - **`alg_differential`** (L25): the differential's certificate (div f + div dx), the primitive's pole bound, pole coverage, the integration conditions.
  - **`alg_hermite`** (L25): connections of a basis; Trager's Hermite reduction with the split (one inverse modulo v₂; strongly connected blocks modulo v₁; Chinese remainders; the full congruence checked), every step verified.
  - **`alg_infinity`** (L26): the normal basis and its leading matrix B₀ from G10's L(0); the reduction at infinity layer by layer with its obstruction witness; the differential's reduction; exactness; the pole-bound check.
  - **`alg_diff_residue`** (L27): residues by evaluation (direct and at a pole coverage's places), minimal polynomials, the residue polynomial, the residue theorem, Trager's resultant as the characteristic polynomial of A/b′ on O/pO (Hessenberg), the regular-input check.
  - **`alg_residue_split`** (L28): the splitting field (G4), the curve moved there (G9) with its residues by evaluation and their descent to roots; the rational relations with TypeScript's pivots, coordinates, the least common denominator and the degree-zero divisors.
  - **`alg_primitive`** (L29): constant extensions (relative field, base change) and root extensions; trace-log terms (each factor's conversion, inverse and norm); primitives and their derivatives in the quotient; native primitives; the elementary evidence.
  - **`alg_genus_zero`** (L30): the parameter (degree-one, odd-degree with t = u/v, the anticanonical fallback of degree ≤ 2), x and the basis recovered and checked; the hybrid integration with grouped logs; exactness on rational presentations; PORT1's root-log primitives on a curve.

- **Parity:**
  - **The vectors** (`tools/integration-port/vectors-port4-g11.mjs`, results only: kinds and decisions, remainders, residues by place with their minimal polynomials, residue polynomials, split constants with each residue's root, relation bases with their degree-zero divisors as sorted entries, primitives' norms and conditions, derivatives; field parts kept whole and compared up to a constant by Rust; answers above 16 KB as the FNV-1a 64 digest of their normalized JSON):
    - `port4-g11.jsonl`, 650 distinct: 236 from G0's captured calls with comparable answers (three object-identity refusals of a value from another field instance, which Rust's values cannot express, left out) and 414 from the referee (90 exactness decisions, 84 reductions with their residues, 62 differentials, 35 reductions at infinity, 34 residue sets, 23 pole coverages, 23 splits, 22 relation sets, 21 genus-zero candidates and 14 parameters, the rest Hermite, connections, primitives and covered residues);
    - `port4-g11r.jsonl`, 252 distinct: the recording (42 primitive derivatives, 35 reductions, 35 condition sources, 31 splits, 31 relation sets, 28 primitives, 26 assemblies, 20 exactness decisions, 4 verifiers).
  - **The referee:** TypeScript answering 422 cases once each (its own process, 180 s ceiling): the 265 captured calls G0 kept only as "large", re-asked as captured, and 157 plans from the outside reviews' stress cases (the reduction, exactness, the residues' splitting and relations, the genus-zero candidate). 670 cases were queued; the run was stopped at 422 by the owner's rule (2026-12-12): only important cases go to the referee, never filler (the reviews' families), and a case whose exact answer is known is checked in Rust instead. TypeScript stopped at the ceiling on 5 (one captured reduction; review A's (y³ − 2)x + y² + 1 = 0 reduction, split and relations; review B's G011 relations) and could not build 4 plans (its integer cap); Rust answers all of them.
  - **The result:** `port4-g11.jsonl` 637 identical and 13 better (12 where TypeScript stopped on a work limit, one where Rust's search finds a parameter over C itself where TypeScript extends C); `port4-g11r.jsonl` 248 identical and 4 verifiers. The adopted checks (residues vanish where the integrand is regular; the field part's poles are exactly the bound) ran 224 times on the way, none failing.
  - **The reviews' cases in Rust:** all 131 review pairs (both reviews' cases and review B's families) against their exact answers (`review_g11`: no reduction, exact, logs, or a holomorphic remainder; on genus zero an elementary answer checked by differentiation): 131 agree, in 7.5 s.
  - **WebAssembly:** the new vectors are kinds 37 and 38, pinned in `records-digest.txt`.
- **Measured (native, release; TypeScript's times from the referee, each call timed without building its inputs; Rust's best of three, rebuilding its inputs and without the adopted checks):** the referee's 413 timed cases take 3,879.8 s in TypeScript and 4.42 s in Rust (about 880×): reductions 1,698 s → 0.52 s, exactness 629 s → 0.44 s, infinity 388 s → 0.19 s, splits 309 s → 0.20 s, differentials 293 s → 0.93 s, residues 225 s → 0.08 s, relations 139 s → 0.16 s, genus-zero candidates 124 s → 1.01 s. TypeScript's slowest (a family reduction, 163.8 s; G011's split, 136.1 s; a captured infinity reduction, 134.4 s) take 9 ms, 42 ms and 73 ms; Rust's slowest is 0.20 s. Scratch bench in `.task_tmp/port4-g11/measure/`.
- **Unit tests:** 16 (the differential's divisor, bound and pole coverage with a forged order refused; Hermite on a cubic radical with a repeated factor split both ways and every step equal to TypeScript's dense system, a forged coefficient refused; the layer-by-layer reduction against Schultz's full system, a forged witness refused, finite and infinite high poles together, exactness both ways, the pole-bound check refusing a forged pole; residues by evaluation at a branch place and at infinity, an irrational pair with residue polynomial (Z² − 8)(Z² − 2), the regular-input check, covered residues, Hessenberg's characteristic polynomial; splitting to Q(√2) with a rank-one relation; native and trace-log primitives over Q(√2) with a forged norm refused; genus zero: the pointless conic by the quadratic fallback, conics without points at infinity, odd-degree curves with logs over cube roots, exactness on a rational presentation, PORT1's root-log primitive on a curve, grouped logs keeping rational residues over Q).
- **Harness:** `harness/port4_g11.rs` replays by results (a field part up to a constant; failures by code; a Rust-only parameter as a gain), runs the adopted checks on every reduction, and holds `review_case`, `measure_genus_zero` and `time_line` for the ignored `report_g11`, `answers_g11`, `review_g11`, `measure_genus_zero_g11` and `timing_g11` tests.

### G12: divisor specialization and torsion of degree-zero divisors (backend)

- **Scope:** G0's 19 files (1,255 code lines; G0's old "G11", genus one and torsion): `algebraic-divisor-specialization`, `algebraic-divisor-good-reduction`, `algebraic-divisor-torsion`, `ramified-divisor-torsion`, `balanced-divisor-torsion`, `hyperelliptic-infinity-torsion`, `elliptic-divisor-torsion`, `elliptic-miller`, `elliptic-place`, `elliptic-group`, `elliptic-arithmetic-model`, `elliptic-rational-order-filter`, `genus-one-presentation`, `genus-one-coordinates`, `genus-one-coordinate-arithmetic`, `genus-one-divisor-class`, `genus-one-place`, `genus-one-torsion`, `genus-one-dispatch`. G0's capture holds no G12 call; the recording of the 47 saved problems holds 32 (16 specializations, 8 torsion decisions on the general route, 8 verifiers).
- **What G12 is:** whether a degree-zero divisor D of the curve over C has finite order in the class group, its order N and a function with divisor N·D (the log term's argument at G13). TypeScript takes two good reductions of different characteristic, N = lcm(m₁, m₂) of the reduced orders, and one principality test of N·D over C: Riemann–Roch of L(−N·D) on the general route (size ~N·deg D); Cantor, balanced or Pell arithmetic, with a third reduction as a filter, on hyperelliptic models; Miller's functions on a Weierstrass model, or a genus-one presentation from L(2O) and L(3O), with Mazur's list, over Q.
- **Parity compares results, not TypeScript's steps (owner, 2026-12-12):** a specialization by its special divisor (places by prime and index over F_q, coefficients, degree); a torsion decision by torsion or not and the order; TypeScript's witness by its divisor (Rust checks Σ e·div g = N·D over its factors; Rust's own witness passes Rust's verifier).
- **Literature (read in full; notes in `.task_tmp/port4-g12/literature-notes.md`):** Combot, ISSAC 2021 (8 pp.: JacobianReduce, log₂ N reductions of bounded size), Blake Part III (40: §9.17, §9.19 and its 13/13/17 coincidence), Blake on Charlwood's integrals (18), Blake's generalisation of Goursat (27), Miller 2004 (27), Masser–Zannier 2020 (87), Combot ISSAC '26 (9), Khuri-Makdisi 2007 (27), Sadek–Suluyer 2410.14454 (10) and 2410.14455 (16), Lupoian–Rawson (14), Miller 1986 (7); reused from earlier gates: Katz 1981 with its appendix, Hess 2002, Macri–Jacobson–Scheidler 2026, Cantor 1987, Trager 1984 ch. 6. **Against TypeScript:** Katz's appendix (reduction is injective on all torsion at a good prime with e < p − 1) gives the order itself at one prime, so a second prime refutes at once; Combot's and Hess's doubling with reduction tests N·D in ~log₂ N steps of bounded size. **Not adopted:** Combot's third-prime confirmation (probabilistic), Lupoian–Rawson's numerical 3-torsion search (heuristic, another question), the Sadek–Suluyer families (not algorithmic).
- **Outside reviews (two, 2026-12-12; judged on results only; checked in `.task_tmp/port4-g12/review-check/findings.md`, 43 exact checks):** adopted inside the decisions: the point count only at the first prime, later primes testing [m]D̄ = 0 and [m/ℓ]D̄ ≠ 0; Katz admissibility automatic for accepted primes and demanded explicitly; the witness contract; balanced doubling on split infinity rather than infrastructure steps (Jacobson, Rezai Rad and Scheidler 2014). Recorded for G13–G14: the integrand-driven unit recurrence (verified on Schultz's order-29 curve), the R + 1 paired test, batch screening of residue divisors, verification of factored witnesses by Σ eₖ dgₖ/gₖ. Dropped: a non-torsion example whose claimed orders were wrong (4, 8, 5, not 4, 16, 12), two citations that do not exist.
- **Decisions (owner, 2026-12-12):**
  1. **Katz's primes:** good primes with e < p − 1 (every accepted prime: C's relation square-free modulo p, so e = 1, and p > n ≥ 2). The first prime's reduced order m; two more primes of new characteristics check [m]D̄ = 0 and [m/ℓ]D̄ ≠ 0 for each prime ℓ | m; a failure proves D is not torsion; otherwise m is the only possible order.
  2. **Doubling with reduction** for the test of m·D over C, run only after the screens: Hess's reduction along an anchor on general curves; Cantor's and the balanced arithmetic on hyperelliptic models (D's reduced class times m by G5's binary multiple; c·(∞⁺ − ∞⁻) is a balanced divisor, replacing TypeScript's bounded Pell solve).
  3. **Genus one over any number field;** Mazur's list over Q kept as a check on the candidate (outside the list, not torsion).
  4. **The referee:** 12 important cases, one torsion and one non-torsion per route, each once under the 180 s ceiling, never waited on.
  5. **The witness factored** (Miller's straight-line form), compared by divisor; one log or a sum of logs is G13's decision.
  6. **Genus one by the doubling along O** (during the build): Hess's reduction along a degree-one place in genus one is the chord–tangent law, on any model and over any number field, needing no degree-one origin; TypeScript's Weierstrass route (presentation, coordinates, class → point, Miller, the rational filter) is not ported.
- **Rust (5 modules and two additions, 1,286 code lines after formatting, the largest 402 (`alg_class_double`); 49 lines added to `alg_hyper_class`; each under the cap):**
  - **`alg_specialize`** (L31): each place's ideal reduced, its base prime keeping its degree and square-free modulo the prime, the special places (G3) with the reduced ideal's valuations, the complete factorization of the reduced ideal and the degree; the divisor as Σ c·(special divisor). The build checks each hypothesis (a failure is a rejection, so the search moves on); the verifier recomputes on its own (TypeScript re-verifies inside each build).
  - **`alg_torsion_order`** (L32): the first good prime (its specialization accepted inside the search) and the reduced order (G7's keyed search); two screens by double-and-add on unique class keys (G7) or on G3's class representatives; Katz admissibility demanded; Mazur over Q in genus one.
  - **`alg_class_double`** (L32): the anchor A = g·B for a degree-one place B at infinity, else ⌈g/n⌉·(x)_∞; E_j ~ A + jD kept as the finite chart's ideal Π P^(−e) and the coefficients at the places at infinity; one Riemann–Roch space of degree deg A per step (L(E_a + E_b − A) ≠ 0 since deg ≥ g); J_{a+b} = J_a·J_b·f⁻¹ and valuations at infinity only (nothing factored over C); N·D principal iff L(E_N − A) ≠ 0; the factored witness h⁻¹·Π gₖ^(−eₖ); the verifier checks every step's identity.
  - **`alg_torsion`** (L33): the general decision (degree, zero, screens, Mazur, the doubling at the candidate) and its verifier.
  - **`alg_hyper_torsion`** (L33): the hyperelliptic routes (D's class by G10, the screens, m·[D] from the reduced class), with `multiply_cantor_class` and `multiply_balanced_class` added to G10's `alg_hyper_class`.
- **Parity:**
  - **The vectors** (`tools/integration-port/vectors-port4-g12.mjs`, results only):
    - `port4-g12r.jsonl`, 19 distinct from the recording's 32 calls: 11 specializations, 7 torsion decisions (orders 2, 3 and 2; four not torsion), 1 verifier;
    - `port4-g12.jsonl`, 12 distinct from the referee.
  - **The referee:** TypeScript answering the 12 cases once each (its own process, 180 s ceiling): it stopped at the ceiling on both general-route cases (y³ = x⁴ + 1 and y³ = x⁴ + 5x³ + 1, genus 3: its lcm of two reduced orders found by its pairwise search, then Riemann–Roch of N·D) and answered the other 10 (ramified, balanced, infinity, elliptic and genus one, one torsion and one non-torsion each) in 0.24–30.4 s. Every case also has its exact answer checked in Rust (`alg_torsion` and `alg_hyper_torsion` tests).
  - **The result:** `port4-g12r.jsonl` 18 identical and 1 verifier; `port4-g12.jsonl` 10 identical and 2 better (TypeScript's stops: Rust answers order 4 and not torsion, as the exact answers say). Rust's verifier ran on every answer; every TypeScript witness has divisor N·D.
  - **WebAssembly:** the new vectors are kinds 39 and 40, pinned in `records-digest.txt`.
- **Measured (native, release):** the referee's 10 answered cases take 188.7 s in TypeScript and 1.57 s in Rust (about 120×; Rust's figure includes building the curve, Rust's verifier and the check of TypeScript's witness by divisors); the two cases TypeScript stopped on at 180 s take 0.45 s and 0.25 s; the 18 recorded results 1.37 s. Schultz's order-29 divisor ∞⁺ − ∞⁻ (TypeScript's slow case `algebraic-torsion-order29`, 17.7–39.6 min per file on CI, never run again) is decided in 0.80 s on the general route, its verification and the witness's divisor check included, and on the balanced route too.
- **Unit tests:** 14 (specialization at 3 and 5 with a place over x² + 1 splitting into a degree-2 place and a ramified one, forged coefficients and rows refused, x² − 5 at 5 a rejection; the screens: 3-torsion at 5, 7, 11, a point of infinite order refuted at the second prime, class keys and class representatives agreeing on multiples; the doubling against one Riemann–Roch test of N·D for every N up to 4–7 on two elliptic curves, y² = x⁵ + 1 and y² = −x⁶ + 2 (no rational place at infinity), each witness's divisor N·D, forged steps and witnesses refused; the decisions: orders 3, 5, 4, 3 and 29, four non-torsion cases, nonzero degree, zero, Mazur's check with a forged refutation refused; the hyperelliptic routes on the referee's six curves and Schultz's curve).
- **Harness:** `harness/port4_g12.rs` replays by results (TypeScript's witness by its divisor; failures by code; a TypeScript stop where Rust answers counts as better), runs Rust's verifiers on every answer, and holds `answer_text` for the ignored `answers_g12` and `timing_g12` tests.

### G13: the algebraic decision (backend)

- **Scope:** G0's 11 files (753 code lines; G0's old "G12"): `algebraic-decision`, `algebraic-logarithmic-construction`, `algebraic-principal-multiple-dispatch`, `algebraic-geometric-logarithms`, `algebraic-geometric-decision`, `algebraic-lazy-decision`, `algebraic-covered-relations`, and four test-only files (`exponential-rational-residue-algebra`, `exponential-rational-selection`, `exponential-sum-types`, `rational-logarithmic-membership`, imported only by their own tests; not ported). G0's capture holds 116 calls (89 kept only as "large", 32 distinct integrals); the recording of the 47 saved problems holds 47 solves (34 elementary with log orders 1, 2 and 3, 6 nonzero holomorphic remainders, 5 non-torsion residue divisors, 1 infinity obstruction, 1 object-identity refusal).
- **What G13 is:** whether ∫h dx is elementary on a curve over its exact constants, with the antiderivative. TypeScript has three decisions: the legacy one (G11's reduction, the residues and their relations, per divisor Riemann–Roch principality then the general torsion route, one expanded witness per log); the geometric one (a dispatcher chooses the torsion route; witnesses kept factored); the lazy one (genus zero to G11's route; any pole of order ≥ 2 to the geometric decision; simple poles only to the residues directly, a nonzero remainder certified holomorphic by its pole coverage and L(0) = C).
- **Parity compares results (owner, 2026-12-12):** the kind, the reason, and an elementary answer's field part up to a constant (the field part is unique up to a constant; with both answers differentiating back to the integrand, the antiderivatives agree up to a constant).
- **Literature (read in full; notes in `.task_tmp/port4-g13/literature-notes.md`):** Gao–Yeo 2025 (28 pp.), Blake 2020 (12), and from the owner's uploads Davenport's ICMS 2016 slides (34) and the Axiom bibliography (103); reused: Trager 1984, Rosenlicht 1968 and 1972, Risch 1970, Katz 1981, Hess 2002, Masser–Zannier 2020. Bertrand 1995 and Davenport's LNCS 102 were not obtained. No published method fixes the residue basis or the shortest log form (Davenport's slides, p. 23, list both as open).
- **Outside review (one, 2026-12-12; judged on results only; checked in `.task_tmp/port4-g13/review-check/findings.md`, its six cases checked exactly by differentiation modulo each curve):** adopted inside the decisions: its six cases as Rust tests; a canonical scale for each log argument; F′/F from the factored witness (recorded at G12). Recorded, not built (owner, 2026-12-13): the modular early refutation of a nonzero remainder (sound, but it cannot tell a non-torsion divisor from a nonzero remainder, so TypeScript's exact reasons would be lost). The smaller residue fields: a new gate G17 (owner, 2026-12-13): when the conjugate residues' only rational relation is their sum (always so under a 2-transitive Galois group), one root's field suffices, through the divisors d·Eⱼ − Σₘ Eₘ; it needs the Galois group, not in the repository, and reworks G11's split. Not adopted: a size threshold above which F stays factored (an arbitrary cut-off; TypeScript expands order 29 itself), natural splits of F (they change the log terms; partly a subset search), an HNF/LLL/SNF residue basis (its invariant factors turn orders (2, 3) into (1, 6), the opposite of its claim; G11 keeps TypeScript's pivots). Dropped: two citations that could not be found.
- **Decisions (owner, 2026-12-12 and 2026-12-13):**
  1. **One Rust decision in the lazy shape,** compared by results with all three TypeScript entry points: genus zero to G11's route; simple poles only to the residues directly; else G11's full reduction; each divisor's torsion by G12's hyperelliptic routes when the curve over C′ has such a model, else the general route.
  2. **One log per relation component,** its argument F expanded and scaled (the same answer whichever torsion route ran; TypeScript's legacy form); the factored witness kept as evidence.
  3. **The referee:** the 32 distinct "large" integrals, once each under the 180 s ceiling, never waited on; exact-answer cases checked in Rust.
  4. **Small items:** the four test-only files not ported; all residue divisors screened on shared good primes, stopping at the first refuted one; the integrand-driven Pell unit left to G14.
  5. **After the outside review:** the modular early refutation recorded, not built; smaller fields a new gate after G16 (G17).
- **Rust (2 modules and three additions; 719 code lines in the modules after formatting, each under the cap):**
  - **`alg_log_term`** (L34): the residue divisors screened together (`shared_torsion_orders`, added to G12's `alg_torsion_order`: one good Katz prime for all, each divisor's reduced order, then each further prime screening every divisor in order until one is refuted); each candidate tested over C′ in order (`decide_torsion_at` and `hyper_torsion_at`, added to G12's routes); the witness expanded and scaled to F, whose first nonzero coordinate over C′(x) has numerator and denominator of equal leading coefficients (unique on K′×/C′×; the review's leading coefficient at a place needs a place of degree one, which a curve need not have); the weight cᵢ/(m·Nᵢ); Σ wᵢ·Fᵢ′/Fᵢ in K′, each Fᵢ′/Fᵢ as Σ eₖ·gₖ′/gₖ over the witness's factors, and its descent to K through G11's constant quotient. Each term holds F as s⁻¹·Π gₖ^eₖ with s⁻¹ its constant unit (trace-log terms over C′ ≠ C, native terms over C); the answer shows F expanded. Inverting an expanded F costs far more: one argument over a degree-six field took 7.6 s that way and 0.02 s from its factors.
  - **`alg_decision`** (L35): the pole coverage (G11, orders of the differential); genus zero by G11's route; a pole of order ≥ 2 by G11's reduction (the infinity obstruction when the principal parts at infinity stay); else the covered residues; the split and relations (G11); the log part; ω = r − Σ log derivatives: zero, the answer checked by differentiating it back; nonzero, its pole coverage without poles and L(0) = C. The verifier re-runs each step's verifier (coverage, reduction, residues recomputed, relations, the log part with G12's torsion verifiers) and the final derivative or the remainder's coverage.
- **Parity:**
  - **The vectors** (`tools/integration-port/vectors-port4-g13.mjs`, results only):
    - `port4-g13.jsonl`, 56 distinct: 24 from the capture (the three object-identity refusals left out) and 32 from the referee;
    - `port4-g13r.jsonl`, 35 distinct from the recording's 46 comparable solves (26 elementary, 4 nonzero holomorphic remainders, 4 non-torsion residue divisors, 1 infinity obstruction).
  - **The referee:** TypeScript answered all 32 integrals once each (its own process, 180 s ceiling), in 0.03–50.9 s each, 307.9 s in all.
  - **The result:** `port4-g13.jsonl` 54 identical and 2 better (two captured calls from TypeScript's own test of exhaustion, run there under tiny work and allocation limits; Rust runs without TypeScript's limits, as at G11); `port4-g13r.jsonl` 35 identical. Rust's verifier ran on every answer.
  - **WebAssembly:** the new vectors are kinds 41 and 42, pinned in `records-digest.txt`.
- **Measured (native, release; each figure includes building the curve, the decision and Rust's verifier):** the referee's 32 integrals take 307.9 s in TypeScript and 3.71 s in Rust (about 83×). The slow cases' integrals (never run again; their recorded CI times per test): Schultz's order-29 integral (`algebraic-decision-order29`, 1,121–1,263 s) 0.33 s; Schultz's rationally dependent residues (`algebraic-decision-divisors`, 970 s) 0.82 s; the non-torsion third kind (779 s) 0.10 s; orders 2 and 3, 0.12 and 0.18 s (TypeScript's tests also encode and replay their answers, G15's part). The R + 1 pair (a nonzero holomorphic remainder beside order 29) 0.37 s; the review's cases 0.23–4.3 s (the degree-six residues 4.3 s).
- **Unit tests:** 9 (the decisions: orders 3 and 2 over Q(√−3); order 5 and the holomorphic remainder dx/y in genus two; the Klein quartic, order 7, and the Fermat quartic, order 4, neither hyperelliptic; two log terms of order 3 over a degree-six field; the slow cases' integrals (orders 2, 3 and 1 over a quadratic field, a non-torsion third kind); Schultz's order 29 and the R + 1 pair; an infinity obstruction and genus zero; the log part: forged arguments, weights, exponents, remainders and obstructions refused; a refuted divisor; the scaled argument unique and equal to the expanded witness's) and an ignored per-case timing.
- **Harness:** `harness/port4_g13.rs` replays by results (the field part up to a constant; failures by code; a TypeScript stop where Rust answers counts as better), runs Rust's verifier on every answer, and holds `answer_text` for the ignored `answers_g13`, `timing_g13` and `report_g13` tests.

### G14: the slow cases closed (records)

- **What G14 was:** the fix of the three slow TypeScript files (`algebraic-torsion-order29`, `algebraic-decision-order29`, `algebraic-decision-divisors`; 17.7, 19.4 and 39.6 minutes per file on CI), by Blake's methods. G0's table gave it no TypeScript files of its own.
- **Already fixed in Rust by G12–G13's methods** (Katz's primes, doubling with reduction, the one decision), not by Blake's. Every test of the three files has its counterpart among Rust's unit tests; the TypeScript times are the records (never re-run; `.memory/open-questions.md`, CI run 47042458180), the Rust times native and release, each including building the curve and Rust's verifier:

  | Test (file) | TypeScript on CI | Rust |
  | --- | --- | --- |
  | The order-29 infinity class (`algebraic-torsion-order29`) | 987 s | 0.80 s (G12) |
  | Schultz's order-29 integral (`algebraic-decision-order29`) | 1,121–1,263 s | 0.33 s (G13) |
  | Schultz's rationally dependent residues (`algebraic-decision-divisors`) | 970 s | 0.82 s (G13) |
  | The non-torsion third kind (`algebraic-decision-divisors`) | 779 s | 0.10 s (G13) |
  | Orders 2 and 3 (`algebraic-decision-divisors`) | (within the file's 2,033 s) | 0.12 s and 0.18 s (G13) |

  What those tests do beyond the decision (encoding, decoding and replaying the answer) is G15's.
- **Decisions (owner, 2026-12-13):**
  1. **G14 only closes the slow cases.** The integrand-driven Pell unit, the faster routes recorded "for G14 or later" (direct p-adic factoring over the field; MaxMin with fast OM, van Hoeij's Puiseux method and Trager's improved loop for integral bases; the codifferent inverse; two-element ideals; modular Popov/Hermite forms; Chen–Du–Kauers's lazy Hermite reduction; Puiseux places) and Blake's parallel integration over radicals and mixed towers are revisited after G16 and the remaining gates (such as the mixed decisions), just before wiring. Measurements so far put Rust's cost in building the curve (G8–G10).
  2. **TypeScript's slow tests are left alone for good and never made fast** (all of them: the three files and the other slow tests on record): the three files keep their own workflow, "Integration slow cases", by hand only and never run by the port; the raised limits of the other slow tests stay. The decisive difference was already measured in Rust.
- **No code:** the spec, the roadmap's SLOW-CASES row, the open question and the records.

### G15a: proofs of algebraic answers: elementary, a holomorphic remainder, an infinity obstruction (backend)

- **What G15 is:** every algebraic answer gets a saved proof that a separate checker (replay) accepts or refuses, with every producer refused: no search, no factoring, no solver; only multiplication, trace and determinant formulas, Bézout identities, matrix products, polynomial identities, evaluation and differentiation. G15a holds the format, elementary answers and two of the three negative reasons; G15b places and residues; G15c reductions, class orders and the non-torsion reason.
- **TypeScript (studied, not ported; `.task_tmp/port4-g15/ts-study.md`):** five versions of its decision artifact and separate artifacts for torsion decisions, good reductions, curves, places and divisors (about 2,600 lines of algebraic formats); decoding re-runs much of its verifier. Rust's formats are its own; old artifacts are refused (PORT-DESIGN1 §5).
- **Literature (read in full; notes in `.task_tmp/port4-g15/literature-notes.md`):** McConnell, Mehlhorn, Näher and Schweitzer, "Certifying algorithms" (2011; pp. 1–85, the rest references); Dumas, arXiv 1806.11293 (21 pp.); Baanen, Chavarri Villarello and Dahmen, CPP 2025, arXiv 2409.18030 (17 pp.); Abbott, ICMS 2020, arXiv 2005.04633 (11 pp.); Chavarri Villarello and Dahmen, arXiv 2607.26230 (39 pp.); reused: Blake Parts II and III, Katz 1981, Hess 2002, Trager 1984, Masser–Zannier 2020, Pratt 1975.
- **Outside review (one, 2026-12-13; leads only, checked in `.task_tmp/port4-g15/review-check/findings.md`):** its counterexample checked exactly: on y⁴ − 2xy² + 2x² − x the power basis is maximal, disc = 256x³(x − 1)²(2x − 1), and the trace form has rank 1 modulo x and 2 modulo x − 1, so one invertible minor modulo x(x − 1) cannot exist. Adopted: a radical certificate that works over a squarefree block whose residue ranks differ (below; it needs no minors, so the block need not split, though the producer splits it when a pivot is a zero divisor); Appendix A's form as the always-existing one; the infinity chart's local ring; the primality fix (deg m = f and the ideal's closure, for G15b); pole completeness and good-reduction checks (G15c); r separable and every factor a unit. Its lattice irreducibility certificate is already Rust's knapsack chain (PORT3 G1b, G4b1). One citation corrected (Belabas, van Hoeij, Klüners and Steel, JTNB 21 (2009), DOI 10.5802/jtnb.655).
- **Decisions (owner, 2026-12-13):**
  1. **"Not elementary" is fully strict:** the proof carries certified geometry, and replay runs no producer.
  2. **Elementary proofs hold the answer plus inverses:** replay multiplies F back and differentiates the answer back to the integrand.
  3. **Small items:** kinds 11 (elementary) and 12 (not elementary, the reason inside); proofs only for decision answers; today's bounds (16 MiB, 100,000 nodes); every Rust answer from G13's vectors round-trips (encode, decode, replay, re-encode to the same bytes), forged copies refused, replay timed against TypeScript's recorded CI times; no referee.
  4. **Sub-gates:** G15a, G15b, G15c (above); G15d split from G15c (owner, 2026-12-14: route C modulo 𝔭² on G15c's base, then at any level in Khuri-Makdisi form); G15e the residue pairing and certified Coleman integration (owner, 2026-12-14, one gate in the same pull request).
  5. **Irreducibility, in this order:** degree patterns modulo primes, the large-prime-factor witness with Pratt's prime certificates, then the existing certificate (Zassenhaus's excluded subsets up to 10 modular factors, the knapsack chain above). Rust's existing certificates are carried as they are (over Q, over Q(x) by Lecerf's, over towers by Trager's norms); the two shortcuts are added as shorter proofs.
  6. **G15a carries the irreducibility certificates and the curve checks** (C's minimal polynomial over Q, F over C(x)); the review before building.
- **What a proof holds:** the tower over Q(x) with each level's admission evidence (rebuilt and checked level by level, so K is a field); h; C = Q[γ]/(μ) with its admission and c ∈ K (μ(c) = 0, c′ = 0); then
  - **kind 11:** g and the log terms Tr(w·log F)/deg r over K[β]/(r) = K ⊗_C C′: r ∈ C[β] monic with its Bézout identity with r′, w and a unit s of C[β]/(r) (s with its inverse), the factors fᵢ ∈ K[β]/(r) with exponents and inverses, and F = s⁻¹·Π fᵢ^eᵢ as shown. Replay checks every inverse, multiplies F back, and differentiates g + Σ terms (a term's derivative Tr(w·Σ eᵢfᵢ′fᵢ⁻¹)/deg r, the trace by Newton's sums of r) back to h. K[β]/(r) is a product of fields, so the terms are elementary whether or not r is irreducible; native terms over C have r = β.
  - **kind 12,** with the curve: θ ∈ K and the inverse of θⁱcʲ's matrix over Q(x) (so μ is c's minimal polynomial and θ's relation over C(x) is its minimal polynomial: decision 6 needs nothing more), each chart order by its basis and inverse (tables recomputed: closed under multiplication, 1 ∈ O, traces by Newton's identities) with its maximality certificate, and the reason:
    - **a nonzero holomorphic remainder:** g and the log terms, φ = h − (g′ + Σ terms′) ≠ 0, Tr(φ·eⱼ) ∈ C[x] for O_fin and Tr(−x²φ·eⱼ) ∈ C[u]_(u) for O_∞ (φ·dx in the codifferents). For any weights and arguments, an elementary integral would make φ·dx a holomorphic logarithmic differential, zero by its residues; so no torsion claim, relation, place or L(0) = C is needed;
    - **an infinity obstruction:** g and r with h = g′ + r; D squarefree (Bézout) with D·r ∈ O_fin (simple finite poles); a normal basis η (unimodular against O_fin; x^(−δᵢ)ηᵢ unimodular against O_∞ over C[u]_(u)); replay computes k₀ = max(0, maxᵢ deg[x·r]ᵢ + δᵢ) and the system for G = Σ pⱼηⱼ with deg pⱼ ≤ k₀ − δⱼ and x·(r − G′) ∈ O_∞, and checks c with cᵀA = 0 and cᵀb ≠ 0 (Liouville; Trager 1984, ch. 5; Schultz 2015, §4).
- **The maximality certificate** (fully strict, no factoring): disc = κ·Π sₘ^m with one Bézout identity for the product of the parts, and blocks π whose product is Π_{m≥2} sₘ (at infinity only u). Per block, R/π a product of fields of characteristic 0: H with H·Z = π·I (πO ⊂ I_π ⊂ O); T·H ≡ 0 (mod π); S and U with H·S + U·T ≡ I (mod π), so I_π is the trace form's kernel, the radical; Z·Mⱼ·H ≡ 0 (mod π), so I_π is an ideal; L with L·A ≡ I (mod π) for the n²×n matrix of multiplications on I_π/πI_π, so the multiplier ring of I_π is O (Pohst–Zassenhaus; Trager's Corollary 2; Baanen et al., Thm 5.1, localized at each prime). The producer eliminates over R/π and splits a block at a pivot that is a zero divisor.
- **Strictness fixes found by replay:** d/dx on Q(x) was marked a producer for PORT3's towers; at height one it needs no evidence (`derive_x`). Lecerf's bivariate checker computed a kernel by solving a linear system; its evidence now carries a rank witness (rows, columns and the minor's inverse, so rank D_F ≥ s − count by one product; the given factors bound the kernel from below). Lecerf's line and multivariate evidence (three or more variables, not reached by algebraic curves) still solve; noted for the mixed decisions.
- **Rust (code lines after formatting; each file under the cap):** `alg_proof` (L36, 323), `alg_maximal` (L37, 415), `alg_obstruction` (L38, 372), `alg_certificate` (L39, 334), `irreducible` (L3, 407; Rabin's test moved here), `proof/algebraic` (681); a proof source for curves and `proof_coordinates` in `alg_curve`; `Lattice::from_basis`; `Certified.shortcut`; the rank witness in `lecerf` and `mv_factor`.
- **Results:**
  - **Round trips over G13's vectors** (`harness/port4_g15a.rs`, distinct problems): `port4-g13.jsonl` 23 elementary, 4 holomorphic, 1 infinity proved (4 non-torsion wait for G15c); `port4-g13r.jsonl` 26, 4, 1 (4). Each proof exported, replayed with every producer refused, re-encoded to the same bytes, refused for another problem and as a forged copy. 18,562 bytes in all for the first file, the largest 2,695 bytes; well inside the bounds.
  - **Irreducibility in the proofs:** 18 univariate images certified by degree patterns, 3 by large-prime witnesses with Pratt certificates, 10 by the full certificate (images with several factors, where no shortcut applies).
  - **Replay times** (native, release; decoding, rebuilding the tower and every check):

    | Integral (TypeScript file) | TypeScript on CI (decision, encoding and replay) | Rust replay |
    | --- | --- | --- |
    | Schultz's order-29 integral (`algebraic-decision-order29`) | 1,121–1,263 s | 7.2 ms |
    | R + 1, a holomorphic remainder (`algebraic-decision-order29`) | (within the file) | 8.2 ms |
    | Schultz's rationally dependent residues (`algebraic-decision-divisors`) | 970 s | 10.9 ms |
    | Orders 2 and 3 (`algebraic-decision-divisors`) | (within the file's 2,033 s) | 0.7 and 0.8 ms |
    | The review's cases (orders 3 and 2; 5; Klein; Fermat; degree six) | — | 1.0–99 ms |
    | An infinity obstruction; genus zero | — | 1.5 and 0.6 ms |

    The non-torsion third kind (779 s) is G15c's. G13's 28 distinct problems replay in 223 ms in all.
  - **WebAssembly:** kinds 43 and 44 (the round trips over both files), pinned as `port4-g15a` and `port4-g15ar` in `records-digest.txt`.
- **Unit tests:** the answer part (G13's answers over C′ ≠ C differentiate back; φ equals G13's ω); maximality on both charts of five curves (the review's example splits its block; forged certificates refused); the obstruction for x·dx/y on y² = x³ + 1 (a forged witness and another integrand refused; holomorphy of dx/y); whole proofs of every G15a reason replayed with producers refused, as bytes, and refused for another problem; the shortcuts (Abbott's examples, x⁴ + 1 by a witness, Pratt's certificate of 2⁶¹ − 1, a composite refused); the rank witness (with producers refused; a forged inverse refused); and ignored timings.

### G15b: certified places, residues and residue divisors (backend)

- **What G15b is:** the certified input of G15c's non-torsion proof. For r·dx with at most simple poles, the residue divisors Dⱼ (Risch; Trager 1984, ch. 5: if ∫r dx is elementary, every Dⱼ is torsion) are certified on the curve over C′, with every producer refused in the check. G15b has no proof kind of its own; its certificate is a piece of kind 12.
- **TypeScript (studied):** `algebraic-place-wire.ts`, `algebraic-residue-wire.ts` and `algebraic-divisor-wire.ts` save a place as its residue algebra (a cyclic element by seed, its powers, inverse, relation and factorization) with the factor's index, kernel, ideal, ramification and degree, and the residue splitting and relations with their elimination evidence; decoding re-runs the verifiers.
- **Literature (read in full; notes in `.task_tmp/port4-g15/literature-notes.md`, batch 3):** Cohen, GTM 138, §4.8 (pp. 193–204: Thm 4.8.13, Kummer–Dedekind, whose index condition enters only as O = Z[θ] + Pᵢ; Thm 4.8.8 and Thm 4.8.20, ramified primes; Prop. 4.8.19, the codifferent); Hess 2002 (21 pp.: Thm 5.1, Cor. 5.5, Example 6.3, the appendix on complementary ideals). Stichtenoth's §III.6 was not obtained (the upload was McGuire's review of the book, IMS Bulletin 33, 1994; the book is paywalled); Trager 1984, ch. 3, Thm 1 covers K ⊗ C′ being a field.
- **Outside review (one, 2026-12-13; checked in `.task_tmp/port4-g15/review-check-g15b/findings.md`):** every claim of the plan confirmed; the cyclic-seed search bounded (s ≤ n(n − 1)²/2 + 1, checked); a reported missing check (distinct ψᵢ) already enforced by the factorization checker; the idempotent route proposed and adopted (decision 14); several citations corrected (Hess's theorem numbers; Blake's initial).
- **Decisions (owner, 2026-12-13/14):**
  1. G15b is its own gate; no referee; round trips of every G13 problem's residue divisors.
  2. **Places:** idempotents for the poles coprime to the discriminant (unramified; no factoring over C′), Kummer–Dedekind on a generator of the residue algebra for ramified poles and a ramified infinity.
  3. **Output:** each component's ideal certified once by a basis (containment both ways), each Dⱼ as whole-number counts on the components; G15c combines after reducing at its Katz primes.
  4. An outside review before building, detailed where needed; Trager 1984, ch. 3, Thm 1 cited where Stichtenoth was planned.
- **What the certificate holds and replay checks:**
  - **The poles:** D monic and squarefree (Bézout with D′) with D·r ∈ O_fin, x·r ∈ O_∞; D = D_u·D_r with D_u coprime to disc(O_fin) (Bézout).
  - **C exact:** a normal basis (G15a's unimodularity certificates) with exactly one zero weight: dim L(0) = 1 (Hess, Thm 5.1 with D = 0), so K ⊗ C′ is a field and the orders moved to C′ are its maximal ones (G15a's identities hold over C′[x]).
  - **C′:** its tower with its admission, and ι(γ) with μ(ι(γ)) = 0. The orders' tables are moved coefficient by coefficient; everything else is coordinate vectors over C′[x] and C′[u].
  - **Classes (over D_u, and at infinity when u ∤ disc(O_∞)):** per residue value c an idempotent e_c with Σ e_c ≡ 1, e_c² ≡ e_c, e_c·e_c′ ≡ 0 and (A − c·D′)·e_c ≡ 0 modulo D_u (at infinity g = −x·r in place of A/D′): the places where A/D′ = c, each of residue c.
  - **Primes (each factor p′ of D_r over C′ by Trager's evidence, and u when ramified):** k = C′[x]/(p′) admitted; τ = (1, s, s², …) with W⁻¹ (W·W⁻¹ = I); χ̄ read from W⁻¹·τ̄ⁿ; χ̄ = Π ψᵢ^eᵢ certified over k; D′'s inverse in k; per factor the place pO′ + ψᵢ(τ)O′, its residue eᵢ·(A/D′)(Pᵢ) evaluated through W⁻¹ modulo ψᵢ and equal to its value in C′, and its degree deg p′·deg ψᵢ.
  - **Ideals:** each component by a basis B with X·B = G and Y·G = B for its two-element generators G; its degree over C′ from det B.
  - **Relations:** the first independent residues as the Q-basis (an invertible minor of their coordinates with its inverse, Lecerf's rank witness reused), every residue's coordinates checked in C′, a common denominator M, and each Dⱼ = Σ M·m·(component) of degree zero (checked).
- **Rust (code lines after formatting; each under the cap):** `alg_places` (L40, 550), `alg_residue_divisors` (L41, 505), `proof/residues` (234); `proof/alg_wire` (385) holds the tower, value and Trager-evidence encoders, now generic over Q(x) and Q and shared with G15a's `proof/algebraic` (373); G15a's normal basis made its own certificate (`NormalCertificate`).
- **Results:** over G13's files, 13 problems reach their residues (elementary answers with logarithms, holomorphic remainders, non-torsion divisors), with 42 components (24 at ramified places, by Kummer–Dedekind) and 9 residue divisors, in both `port4-g13.jsonl` and `port4-g13r.jsonl`; about 21 KB of certificates in all. Every certificate is checked with every producer refused, encoded, decoded, checked again and re-encoded to the same bytes; a forged coordinate and another remainder are refused. The run takes 3.7–3.9 s per file, decisions included. WebAssembly kinds 45 and 46, pinned as `port4-g15b` and `port4-g15br`.
- **Unit tests:** the residue divisors of G13's integrals (orders 3 and 2 over Q(√−3), a ramified pole for order 2, order 3, the non-torsion third kind, Schultz's dependent residues, the Klein and Fermat quartics, Schultz's order 29 in genus two) certified and checked with producers refused, forged copies refused; the degree-six residue field as an ignored test (2.5 s in release).

### G15c: certified non-torsion: a prime and its reduction, classes over F_q, two primes and torsion bounds (backend)

- **What G15c is:** kind 12's third reason. h = g′ + r with r·dx of at most simple poles (G15b); if ∫h dx were elementary every residue divisor Dⱼ of a Q-basis would be torsion (Risch; Trager 1984, ch. 5), so one Dⱼ shown not torsion proves ∫h dx not elementary. Every G13 answer now has a proof.
- **TypeScript (studied):** `algebraic-good-reduction.ts` (p > n, reduced bases, maximality, the genus kept, the charts glued) and `algebraic-divisor-torsion.ts` (two reductions of different characteristics, lcm(m₁, m₂), principality over C).
- **Literature (notes in `.task_tmp/port4-g15/literature-notes.md`, batch 4):** Katz, Invent. Math. 62 (1981), the appendix (pp. 501–502, read with the introduction): Lemma, p. 502, reduction injective on torsion when e < p − 1 (the Néron model; no good-reduction hypothesis), its proof by the formal group's logarithm. Mazur, Publ. Math. IHÉS 47 (1977), the Introduction (pp. 33–40): Thm (7′), p. 35, a rational point of order m has m ≤ 10 or m = 12. Derickx, Etropolski, van Hoeij, Morrow, Zureick-Brown, Algebra & Number Theory 15 (2021) (24 pp., in full): Thm A (cubic fields) and Thm 1.3 (quadratic fields, Kenku–Momose 1988 and Kamienny 1992), p. 2; §4.1 uses Katz's appendix as G15c does. Two open notes for the reduction of the Jacobian (Akeyr's Leiden lecture: BLR Prop. 1.2/8; Kass's notes: Pic⁰ of a smooth proper curve an abelian scheme); BLR §1.2, §8.1, §9.4–9.5, Kenku–Momose and Kamienny come from the owner.
- **Outside review (one, 2026-12-14; checked in `.task_tmp/port4-g15/review-check-g15c/findings.md`, every example rechecked exactly):** real gaps closed (p certified prime; the reduced discriminant nonzero; at infinity each denominator's constant term a unit at 𝔭; the charts glued over the local ring, by reducing the normal basis over C itself); simplifications adopted (route A without exact orders; route B without Katz; the components' specialization without the reduced generator relations; the end by evaluation rank; φ a simple factor instead of p ∤ disc(μ′)); route C replaced by a one-prime test modulo 𝔭², proved sound in the check (G15d).
- **Decisions (owner, 2026-12-14):**
  1. All three routes: A (two primes), B (a torsion bound), C (one prime, modulo 𝔭², G15d).
  2. Route B over quadratic and cubic fields too (N = 720720), besides Q (N = 2520).
  3. G15c and G15d are separate gates in the same pull request.
- **What the reason holds and replay checks:**
  - **g, r and G15b's certificate** (h = g′ + r by differentiation; the residue divisors checked as in G15b), the index j.
  - **A prime of C′:** p < 2³¹ prime, p > max(n, 2), p ∤ s (C′'s scale); φ monic over F_p with Rabin's evidence (F_q = F_p[β]/(φ)), μ̃ ≡ φ·ψ and gcd(φ, ψ) = 1: φ a simple factor, so the local ring at 𝔭 is a discrete valuation ring with e = 1 < p − 1 (Katz's condition). C → C′ → F_q by ι and γ′ ↦ β/s; a datum whose denominator vanishes at 𝔭 refuses the prime.
  - **The reduced curve, from the proof's own data:** both orders' tables reduced; G15a's maximality certificates re-checked over F_q[x] and at u (`alg_maximal` made generic over the field; p > n keeps the trace kernel the nilradical); the normal basis's coordinate matrices and inverses reduced (at infinity every denominator a unit at u = 0), so η̄ is a normal basis of both reduced charts with the same weights: the model glues over the local ring at 𝔭, its special fibre is smooth with L(0) = F_q, the genus unchanged; X has good reduction, and reduction on Pic⁰ is the reduction of a divisor's ideals.
  - **Classes over F_q in η-coordinates (anchor A = r·(x)∞):** an ideal by an upper-triangular basis (at infinity with diagonal u^dᵢ, kept modulo u^Σdᵢ); membership column by column. A component's ideal from integral rows ℓ = U·B of G15b's ideal (det ℓ of its degree: ℓ is a basis), reduced into η, in the given triangular basis with the degree kept (the specialization). A product by memberships and degrees. The relation "div g + Σ Yₜ + k·A ≥ X" by g times the products of the Yₜ's rows in X on both charts, with equal degrees (so equality). The chain: E₁ ~ A + D̄ through div f₀ + D⁺ + A ≥ E₁·D⁻; steps Eₐ + E_b − A + div g = E_c; every Eₖ of degree n·r; the multipliers tracked to N.
  - **The end:** L(A − E_N) as the kernel of L(A) → O_fin/I(E_N) ⊕ O_∞/I∞(E_N) (basis xʲηᵢ, j ≤ r − δᵢ): a nonzero kernel vector (N·D̄ principal) or an invertible maximal minor with its inverse (not principal).
  - **Route A:** N·D̄ⱼ principal at the first prime, not at the second, the same N. **Route B:** genus one, [C′ : Q] ≤ 3, N = 2520 or 720720, N·D̄ⱼ not principal.
- **The producer:** N and the primes from G13's refuting screen (N = m₁ when [m₁]D̄ ≠ 0 at the screen; N = m₁/ℓ, principal at the screen, when [m₁/ℓ]D̄ = 0 there); route B searches the primes from n + 1 up. Everything else by linear algebra over F_q on the certificate's own reduced curve: Riemann–Roch spaces as kernels (g = f′/h with h the determinant of Eₐ·E_b, so no ideal is inverted), E₁ by the colon (X : D⁻), the components' integral bases by p-adic saturation (the place (3, 5) has Hermite basis 1 − y/5 over Q, yet reduces well at 5: saturation gives (x − 3, 0), (−5, 1)). Over C′ of degree above one the producer takes G15b's basis as it is (the checker is general); saturation there waits for G15d's local arithmetic.
- **Rust (code lines after formatting; each under the cap):** `alg_katz` (L42, 374), `alg_fq_class` (L43, 749), `alg_fq_chain` (L44, 889), `alg_non_torsion` (L45, 295), `proof/non_torsion` (269); `alg_maximal`'s checker generic over the field; the normal basis's matrices and G15b's C → C′ map shared.
- **Results:** in `port4-g13.jsonl` and `port4-g13r.jsonl` alike, the 4 non-torsion answers proved by route A and by route B (8 proofs, 66 doubling steps, about 29 KB), each exported, replayed with every producer refused, re-encoded to the same bytes, and a forged copy refused (route A's primes swapped; route B claiming principality); 3.7–3.9 s per file. Each route-A proof is 3.0–3.4 KB and replays in 3.2–3.6 ms; TypeScript took 4.7–50.9 s to decide these four integrals when they were captured, with no proof. G15a's round trips now prove all 32 (35) answers per file, non-torsion included. WebAssembly kinds 47 and 48, pinned as `port4-g15c` and `port4-g15cr`.
- **Unit tests:** p-adic saturation; the torsion exponents against every element order of Mazur's, Kenku–Momose–Kamienny's and Derickx et al.'s lists; truncated series; canonical remainders; exact diagonals at infinity.

### G15d: certified non-torsion from one prime modulo 𝔭^r: Galois rings and Khuri-Makdisi subspaces (backend)

- **What G15d is:** route C, the third way to prove a residue divisor D not torsion: at one Katz prime 𝔭, O(N·D) trivial on the special fibre and not on 𝒳ᵣ = 𝒳 ⊗ R/p^r for some r ≥ 2. Sound by Katz's injectivity and the closure of principal divisors; complete because J₁ is separated (r rises until the test shows).
- **TypeScript (studied):** `algebraic-rr-principality.ts` (principality over C by L(−N·D)); there is no p-adic route in TypeScript.
- **Literature (notes in `.task_tmp/port4-g15/literature-notes.md`, batches 5–6):** Khuri-Makdisi, Math. Comp. 73 (2004), arXiv math/0105182v3 (25 pp., in full): Lemma 2.2 (multiplication onto when both degrees ≥ 2g + 1), Lemma/Alg. 2.3 (division by a base-point-free space), Thm 3.6, 3.10, Prop. 4.3, §5 medium model; Khuri-Makdisi, Math. Comp. 76 (2007) (in full); Mascot, arXiv 1808.03939v3 (in full): §2.1 the medium model, Alg. 3 add-flip, Def. 2.10 add-flip chains, Thm 2.23 (kernels over O/ϖ^e without precision loss). Citations pinned (decision 25): Raynaud, Publ. Math. IHÉS 38 (1970), §8.0–8.1 (pp. 63–66), Thm 8.1.4 (a), p. 65; Kleiman, *The Picard scheme*, arXiv math/0504020, §2 (pp. 16–22: Ex. 2.3, Thm 2.5) and §5 from Prop. 5.19 (pp. 47–52: Ex. 5.23, Rem. 5.26); Kenku–Momose, Nagoya Math. J. 109 (1988) (in full): Thm (0.1) and its list, pp. 125–126; Kamienny, Invent. Math. 109 (1992) (in full): Thm 3.1, p. 223; Stacks Project tags 0D4E (Lemma 36.32.4), 0EX3 (Lemma 32.19.1), 062Y (Lemma 31.19.9). BLR §9.4–9.5 are covered by Raynaud and Kleiman.
- **Outside reviews (two, 2026-12-14; checked in `.task_tmp/port4-g15/review-check-g15d*/findings.md`, every example recomputed):**
  1. The first (lifted ideal chain) found a real hole: lifted ideals at infinity kept modulo u^P, while over GR only u^(rP)·O lies in them; a forged certificate on y² = x⁴ + 1 at p = 5 "proved" a 2-torsion divisor non-torsion (recomputed). It also confirmed the Hensel factor φ̃ᵣ | μ̃ (counterexample T² − 2 at 7: t − 3 is not, t − 10 is), the ψ-trick saturation with the bound j = ⌈k/r⌉, the end test, and level-3 vectors.
  2. The owner then chose Khuri-Makdisi subspaces for route C. The second review confirmed the design, gave exact level-2 vectors (every matrix recomputed identically by our own implementation and by the Rust tests), and found two gaps, both closed: the components' ideals must be derived by replay from certified data, and the all-products check needs degree ≥ 2g + 1 (replaced by chosen products). Its start was replaced by ours (below).
- **Decisions (owner, 2026-12-14):** any level p^r (26); every Katz prime, through Galois rings (27); default route A when G13's screen refuted, else C, the harness proving every route (28); saturation over C′ of any degree and an outside review (29); the residue pairing and Coleman integration both, as one later gate G15e (30, 32); route C in Khuri-Makdisi form, no ideal chain (31); build after the second review (33).
- **What the reason holds and replay checks:**
  - **The level:** the Katz prime (G15c's checks at the same prime), r ≥ 2, φ̃ᵣ ≡ φ (mod p) monic and ψ̃ᵣ with μ̃ ≡ φ̃ᵣψ̃ᵣ (mod p^r); GR(p^r, f) = (Z/p^r)[t]/(φ̃ᵣ) with big-integer coordinates (no level too large); C′ → GR by γ′ ↦ t/s, an element with p in its coordinates' denominators first multiplied by ψ̃ᵣ(sγ′)^⌈k/r⌉ (one lift in numerator and denominator).
  - **The curve modulo p^r:** the finite order's table and G15b's normal basis reduced, inverse over GR[x], and the η-table keeping deg T_abc ≤ δₐ + δ_b − δ_c, so L(m·(x)∞) has the basis xʲηᵢ over GR.
  - **Subspaces in systematic form** (pivots strictly increasing, the identity on them, a block elsewhere): a free direct summand; membership by one matrix product; the quotient's coordinates by the residue. Three operations: a product by chosen products and an inverse over F_q of their pivot rows (the product space equals their span, contained in the true one; equal ranks of direct summands ⇒ equal by Nakayama); a division by a generating set ({η₀, x^(r₀)·η₀} for O(D₀), else a full basis); one function's image (its residual divisor relative Cartier since f̄ ≠ 0). Every space has degree ≥ 2g + 1 (d₀ = n·r₀ ≥ 2g + 1), so its true H⁰ is free, commutes with base change and is a direct summand.
  - **The start (our design):** n·D = Σ c_P·z_P with z_P = n·P − d_P·(x)∞ of degree zero; E_P = n·P + (r₀ − d_P)·(x)∞ (r₀ ≥ d_P) gives the point W_(E_P) = L((r₀ + d_P)·(x)∞ − n·P). Its certificate is over C′: vectors with 𝔭-integral coordinates, each in I(P)ⁿ exactly (coefficients on the products of n rows of G15b's basis; polynomials, or at infinity fractions with a unit at u = 0), whose reductions modulo p^r are a systematic basis. No closure ideal modulo p^r, no precision at infinity, no ideal saturation; d₀ independent of the multiplicities.
  - **The chain:** values 0 (the origin V(r₀)), the points, then add-flips (Mascot's Alg. 3, deterministic: f the first basis vector), each value tracking its coefficients on the components (−(a + b)); the last must be ±N·(c_P), N ≥ 1.
  - **The end test:** Φ: V(r₀) → (V(2r₀)/W_F)², v ↦ (res(v·η₀), res(v·x^(r₀)η₀)), its kernel H⁰(O(D₀ − F)); F₀ with F̄₀ ≠ 0 and Φ(F₀) ≡ 0 (mod p^(r−1)), κ = Φ(F₀)/p^(r−1) mod p, and λ over F_q with λ(Φ̄(V̄(r₀))) = 0, λ(κ) ≠ 0. Then O(N·n·D) is trivial modulo p^(r−1) and not modulo p^r; with r ≥ 2 the test also shows N·n·D̄ principal, so N needs no separate certificate.
- **The producer:** the prime and N from G13's first prime and order (any non-torsion outcome); r₀ = max(⌈(2g + 1)/n⌉, d_P); each point's space over C′ as the kernel of the membership conditions (w·adj(H) modulo det H, H the Hermite form of I(P)ⁿ; at infinity the low coefficients of the series), saturated at 𝔭 over C′ of any degree (reductions through the ψ-trick, residues lifted by β ↦ sγ′, division by p), then the systematic form at 𝔭 and exact coefficients; the Hensel factors by linear lifting with G15c's Bézout identity; at each level r = 2, 3, … up to 8 the chain by unit-pivot linear algebra over GR (every rank holds modulo p), N·c_P by double-and-add, and the end test's λ when it exists.
- **Rust (code lines; each under the cap):** `gr` (L46, 273), `alg_lift_curve` (L47, 246), `alg_subspace` (L48, 611), `alg_route_c` (L49, 400, with its producer `alg_route_c/produce` 449), `proof/route_c` (161), the harness `port4_g15d` (121); `alg_non_torsion` (360) gains `Route::Lift`, `Prefer::Lift` and the default A-else-C.
- **Results:** in `port4-g13.jsonl` and `port4-g13r.jsonl` alike, all 4 non-torsion answers proved by route C at level 2 (18 add-flips, 22,328 bytes for the four proofs), each exported, replayed with every producer refused, re-encoded to the same bytes, and two forgeries refused (λ set to zero; an add-flip's result moved by p^(r−1)). WebAssembly kinds 49 and 50, pinned as `port4-g15d` and `port4-g15dr`.
- **Unit tests:** the Galois ring's laws, inverses and digits, and the lift check (t − 3 refused, t − 10 accepted modulo 49); the Hensel factors (t − 10 modulo 49, t − 108 modulo 343); the second review's level-2 chain on y² = x³ + 17 at p = 5 matrix by matrix and its own end-test certificate; our start certifying y² = x³ + 17 and refusing the 6-torsion point of y² = x³ + 1; forged entries, pivots, inverses and functionals refused.

### G15e–G17

G15e: the residue pairing and certified Coleman integration, one gate (owner decisions 30 and 32 of 2026-12-14), each method's literature read in full first, with its own outside review; it also takes route C's Rust test of the level climb (y² = x³ + 17 at p = 7, level 3; owner, 2026-12-15). As in G0's table (G17 added by the owner, 2026-12-13); each planned at its start. Speed work and Blake's methods are not planned in them (owner, 2026-12-13: revisited just before wiring). **Parity compares results, not TypeScript's steps** (owner, 2026-12-12; G10's Decisions). **The referee runs only the cases that matter** (owner, 2026-12-12): never filler; cases with a known exact answer are checked in Rust.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
