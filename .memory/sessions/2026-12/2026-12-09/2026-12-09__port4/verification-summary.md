# Verification summary — Integration PORT4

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
- attribution_basis: live

## G0

- **Read-only:** neither run touched a tracked file; the capture wrapped the kernel's functions in memory as the tests loaded them (a Vite plugin in the scratch config), so no kernel file was edited or reverted. The scripts, coverage data and captured cases stay in `.task_tmp/port4-g0/`.
- **The measurement run:** 216 test files (the three slow cases never run), 211 pass and the five `*-measurements` files are skipped unless asked for; 1,787 tests, 45 minutes.
- **The capture run:** the same 216 files once more, 211 pass and the five measurement files skipped, 1,787 tests, 15 minutes; 17,446 distinct cases kept (47 problems), counted by gate in the spec's G0 section; `git status` afterwards lists only the records.
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.

## G1

- **Parity:** 334 typed integrals answered by TypeScript's page service once each (its own process, 3-minute ceiling; none reached it): Rust's documents and early answers identical on 331 natively and in the plain and SIMD WebAssembly builds (`page.tsv`, kind 21), better on 3 (TypeScript's integer cap), and the Compute Engine's own overflow handled on the page as before. The record corpora unchanged (175 + 3 better, 108), their full-result digests re-pinned for the failure reason.
- **Rust:** the crate tests (page, saved files, the exports); `npm run test:rust-core` passes: format, clippy (both digit sizes and both WebAssembly targets), the tests at both digit sizes, and the plain and SIMD modules (the product module imports only its memory and the preview listener and exports only the convention's functions; the harness module replays every vector file and the page vectors: 331 identical, 3 better).
- **The page:** `npx tsc -b`, ESLint on the changed files, the runtime, drafts, page-isolation, goldens (16, now on Rust), runtime-probe and UI tests; the regular unit lane (2,373 tests; one TypeScript-referee test fixed to check its preview with the page's two limits); the UI lane (47 files, 286 tests); `npm run build`; Playwright on the built app: the 11 New Integration specs and the persistence spec pass.
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.

## G2a

- **Parity:** 1,384 distinct captured calls (`port4-g2a.jsonl`): 1,188 identical, 2 better, 3 both stop, none worse, 184 deferred to G2b, 7 not replayed by kind; natively (`tests/vectors_port4_g2a.rs`, counts pinned in `records-digest.txt`) and inside the plain WebAssembly harness module (`tools/integration-port/wasm-parity.mjs`, kind 22, 199 ms, every other vector file unchanged).
- **Rust:** 17 new unit tests (fields, the one-extension ring against exact arithmetic on Q(√2)(√3), zero divisors and bad primes, the GCD over Q, a quadratic field, a two-level tower and with large coefficients, coprime and trivial inputs, tampered certificates); format; clippy with 64-bit and 32-bit digits and for wasm32; the two Integration crates' tests at both digit sizes (31 test binaries, 259 tests each; the WebAssembly crate's kind test now finds 23 unknown and 22 the G2a vectors); `npm run test:file-sizes`.
- **Measured:** three stress GCDs in the WebAssembly harness module and natively (spec, G2a result); scratch tools in `.task_tmp/port4-g2/bench/`.

## G2b

- **Parity:** G2a's vectors replay in full (1,372 identical, 2 better, 3 both stop, none deferred); G2b's 4,131 distinct captured calls (`port4-g2b.jsonl`): 4,101 identical, 10 better, 10 both stop, none worse, 10 counted by kind; natively (`tests/vectors_port4_g2b.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kind 23, about 1.65 s; kind 22, about 0.54 s).
- **Rust:** 27 more unit tests (Kronecker products against schoolbook over Q, a monic and a non-monic field, byte-boundary values; resultants against Sylvester determinants; norms over Q(√2) and Q(x)(√x); Trager's factorization, levels over algebraic fields, tampering; matrices with a singularity certificate; derivatives; TypeScript's Hermite cases; subresultant specialization); format; clippy with 64-bit and 32-bit digits and for wasm32; the two Integration crates' tests at both digit sizes (32 test binaries, 280 tests each); `npm run test:file-sizes`; `npm run test:memory-protocol`.
- **Measured:** the stress GCDs with Kronecker products natively (spec, G2b result); scratch tools in `.task_tmp/port4-g2/bench/`.


## G3

- **Parity:**
  - G0's capture: 1,520 of 1,520 distinct calls identical (`port4-g3.jsonl`).
  - TypeScript's recorded solves: 2,395 of 2,395 distinct calls identical (`port4-g3r.jsonl`). TypeScript solved G0's 47 saved problems once each, in its own process with the 180 s ceiling; 8 of them reach G3.
  - Both checked natively (`tests/vectors_port4_g3.rs` and `tests/vectors_port4_g3r.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kinds 24 and 25, about 80 ms and 2.8 s), with every earlier vector file unchanged.
- **The ceiling incident:** the first recording run killed only `vite-node`'s launcher, and two problems ran past 180 s. The runner now kills the process group, and both problems re-ran alone within the ceiling (129 s and 175 s).
- **Rust:**
  - 27 new unit tests;
  - format;
  - clippy with 64-bit and 32-bit digits and for wasm32;
  - the two Integration crates' tests at both digit sizes (34 test binaries, 308 tests each);
  - `npm run test:file-sizes` and `npm run test:memory-protocol`.
- **Measured:**
  - root finding against TypeScript's field-element loop, both in Rust (spec, G3 result): 12× on F_101 and about 1,050× on F_10007;
  - the recorded calls replay in 2.0 s natively, spread across kinds;
  - scratch tools in `.task_tmp/port4-g3/bench/`.

## G4

- **Parity:**
  - G0's capture and the referee (TypeScript answering once each of the 214 inputs G0 kept only as "rich", its own process, 180 s ceiling): 694 distinct calls, 399 identical, 1 better, 1 both stop, 293 row units outside the evidence scope (`port4-g4.jsonl`).
  - TypeScript's second recorded solve of G0's 47 saved problems (the owner's one extra run; every boundary of G4–G12 recorded; all 47 within the ceiling, the slowest 160 s): 987 distinct G4 calls, 881 identical, 6 TypeScript verifiers and 100 row units outside the scope not replayed (`port4-g4r.jsonl`).
  - Both checked natively (`tests/vectors_port4_g4.rs`, `tests/vectors_port4_g4r.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kinds 26 and 27), every earlier vector file unchanged.
- **Rust:** 11 new unit tests; format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the workspace tests at both digit sizes; the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`); ci-linux's static validators and lint.
- **Measured:** the inverse producers (owner decision: measure at G4): one-pass Gauss–Jordan fastest on G4's 48 presentations (6 µs at 4×4), on Q(∛2, √2, √3, √5) (21 ms at 24×24) and on the dense 24×24 of a splitting field (49.5 ms against 55 ms for the CRT adjugate, 63 ms for Dixon); the splitting field of x⁴ − x − 1 (degree 24, Rust only): presentations in milliseconds, factoring over the degree-12 field 75 s, almost all in factoring the degree-48 norm over Q (75.4 s; norms 0.14 s, square-free tests 0.8 s, GCDs 6 ms), over the degree-24 field not finished within 30 minutes; scratch tools in `.task_tmp/port4-g4/bench/`.
- **Outside review:** Gemini's reply checked item by item against the code, the profile and the literature (`.task_tmp/port4-g4/gemini-g4-review-check.md`): its two "critical" checker points already hold; its diagnosis of the slow factorization (the norms) was wrong; the useful leads (known roots in the splitting loop, factoring in a p-adic completion after Belabas 2004 and Belabas–van Hoeij–Klüners–Steel 2009, smaller Trager items) go to the factoring gate planned next.


## G4b1

- **Parity:** every vector file replays unchanged, natively and in the plain and SIMD WebAssembly harness modules (`npm run test:rust-core`): G2b's factorizations, G4's capture and recording (all 65 recorded splitting fields through the known-roots route), PORT3's factorizations and proofs; no pinned proof held the retired lattice evidence. Each step of x⁴ − x − 1's splitting equals Trager's full route (factors, order, unit) and its evidence checks (scratch `bench/src/bin/splitk.rs`).
- **Rust:** 6 new unit tests (`knapsack` 3, `square_free` 1, `nf_present` 1, `nf_split` 1); format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the workspace tests at both digit sizes; ci-linux's static validators and lint.
- **Measured (native, release):** the degree-48 norm's certified factorization 73.2 s → 16 ms (check 0.35 s → 2.9 ms); x⁴ − x − 1 over the degree-12 field 75 s → 0.17 s, over the degree-24 field unfinished after 28 minutes → 2.2 s; the degree-96 norm's ordered factorization 345 s → 0.19 s; the whole degree-24 splitting over 30 minutes → 2.0 s; scratch tools in `.task_tmp/port4-g4/bench/` (`norm48`, `norm96`, `split24`, `splitk`).

## G4b2 (not built; owner, 2026-12-10)

- **Measured before the decision:** Belabas's §3.11.2 benchmark through Rust's Trager route after G4b1, every factorization verified: Q(√2) 26.7 s, Q(∛3) 314.6 s, Q(ζ₅) stopped at 30 minutes (Belabas 2004: 7.9 s, 20.6 s and 45.0 s by Trager's route). The bottleneck on these high-degree inputs over small fields is not yet located; recorded as an open finding in the spec's G4b section.

## G5a

- **Parity:** G0's capture (25 domain calls and 4 closure tables) and the G5 referee (TypeScript answering 126 cases once each, its own process, 180 s ceiling, the slowest 79 ms): 138 distinct vectors, 137 identical, whole proof objects with their function factors and failures by code and reason, Rust's own verifier accepting each answer; TypeScript's closure table not replayed (`port4-g5.jsonl`). Checked natively (`tests/vectors_port4_g5.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kind 28), every earlier vector file unchanged.
- **Rust:** 21 new unit tests (Cantor 8, balanced 9, domains 4); format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the workspace tests at both digit sizes; the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`); ci-linux's static validators and lint.
- **Measured:** the vectors replay in 80 ms (native, release), against 897 ms of TypeScript computation for its 126 cases.
- **Literature:** 11 sources read in full, every checkable example recomputed (`.task_tmp/port4-g5/literature-notes.md`, `checks/`); Müller–Reitsma's Example 5.3 misprints its x⁶ coefficient (the order 41 needs 407097961). Gemini's review was checked item by item (`.task_tmp/port4-g5/gemini-g5-review-check.md`).

## G5b

- **Parity:** G0's 32 captured Pell calls and the G5b referee (TypeScript answering 72 cases once each, its own process, 180 s ceiling, all within it, the slowest 37.8 s): 89 distinct vectors, 81 identical (whole decisions, each step included, refusals by code and reason), 4 better (TypeScript's integer or degree limit), 2 both stop, 2 ownership refusals not replayed (`port4-g5b.jsonl`). Checked natively (`tests/vectors_port4_g5b.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kind 29), every earlier vector file unchanged (`port4-g5.jsonl` byte for byte).
- **Rust:** 8 new unit tests (Pell 6, domains 2); format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the workspace tests at both digit sizes; the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`); ci-linux's static validators and lint.
- **Measured:** the producer's per-step norm identities (TypeScript's whole verifier inside its producer) took 15 s of 15.1 s on x⁴ + x + 1 up to degree 40; checking it at the unit only (the rest implied by induction, Merkert (6.10)–(6.11)) brings it to 0.26 s. Merkert's recurrence for sₙ₊₁: no gain (272 ms against 258 ms), not adopted. The 89 vectors replay in 3.6 s against 115 s of TypeScript computation; scratch tools in `.task_tmp/port4-g5/bench/` (`pellprof`, `gemcases`, `pelltimes`).
- **Outside review:** Gemini's G5b reply checked item by item (`.task_tmp/port4-g5/gemini-g5b-review-check.md`): its truncation warning does not apply, its guardrails already hold, its induction is correct, its cases were recomputed and used (the order-41 point sent to infinity gives a degree-41 unit).

## G6: workspace-scoped verification for every agent (owner, 2026-12-10)

- **Rust core runner:** `tools/rust-core-scope.test.mjs`, 6 tests: the dependency closure, the file mapping, the step narrowing, the options, and two guards. The guards require that every file outside `crates/` read by crate code is listed (they find Input's corpus and the spike's cases) and that every script the runner calls is classified.
- **Scope printed** on this branch (`--print-scope`): every crate, because this gate edits the runner.
- **Integration-only scope, timed once:** 19 of 33 steps, all passing, 11.4 min against 20–25 min for the whole set (`.task_tmp/port4-g6-scope/integration-only.log`).
- **Full run:** every crate, once, because the runner changed (`.task_tmp/port4-g6-scope/full.log`).
- **TypeScript:** `test:affected -- --list` only (no test file run, per the PORT4 freeze). On this branch every file is selected, since the gate edits `package.json`. Against G5b's commit, in a throwaway worktree since removed, 5 of 327 files are selected.
- **Validators:** CI-gate alignment, agent workflow and memory protocol pass; the static validators, file sizes and lint are run once on the final files.

## G7: Jacobian orders over finite fields (numbered G6 before 2026-12-11)

- **Parity:** G0's 55 captured calls and the G7 referee (TypeScript answering 115 cases once each, its own process, 180 s ceiling; 10.4 s of computation for 114, the slowest 5.2 s; one Pell case over F_25 up to degree 200 stopped at the ceiling): 145 distinct vectors, 143 identical (whole proof objects, steps, function factors, orders with their bounds, multiples and exclusions, refusals by code and reason), 1 better (the ceiling case), 1 closure table not replayed (`port4-g7.jsonl`). Checked natively (`tests/vectors_port4_g7.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kind 30). G3's recording (2,395 calls, its 12 divisor orders now through the keyed search) and G5's vectors unchanged.
- **Rust:** 27 new unit tests (domains and Pell 9, orders 6, bridges 7, class keys 5); format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes; the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped to the Integration crates per G6's policy); ci-linux's static validators and lint once on the final files.
- **Measured (native, release, best of three):** TypeScript's 12 recorded divisor orders 278.9 ms → 66.7 ms with identical proofs; larger curves 3.5× to 16.8× (g = 1, q = 1009: 1,535 ms → 91 ms); scratch bench in `.task_tmp/port4-g7/bench/`.

## G8: function fields over Q(x), integral bases and the constant field

- **Parity:** G0's 1,063 captured calls, the recording's 47 certifications and 1,882 more calls entered from later gates, and the G8 referee (TypeScript answering 55 cases once each, its own process, 180 s ceiling: the 38 distinct captured certifications kept only as "rich", 13 stress curves from the outside review, 4 of ours): `port4-g8.jsonl` 898 distinct vectors, 893 identical (answers and failures by code and reason; certifications compared whole by the digest of their normalized record), 2 better (TypeScript refused on its integer cap, 0.57 s in Rust; TypeScript stopped at 180 s, 6.5 s in Rust), 1 where both stop (a test's small budget), 2 verifiers; `port4-g8r.jsonl` 734 distinct, 730 identical, 4 verifiers and accessors. Every Hermite form step for step (316 identical only inside TypeScript's rational GCD scope, an input the capture did not record). The independent checks (both charts' discriminants, the genus, Trager's divisibility tests, the rounds' known outcomes, the idealizer's denominators) pass on all 162 certified levels. Left out of the committed vectors: 8b, where TypeScript stops at the ceiling and Rust at the case's work budget (72 s; 847 s without a budget, constant field Q).
- **The referee's runs:** the first two runs were broken by the referee script, not by TypeScript (its answers waited behind the loop, then large answers were cut in the pipe), so their stops were wrong; both were discarded, and the third run writes each answer to the file itself. Two orphaned TypeScript processes from the first runs were killed.
- **Measured (native, release, best of three):** the referee's 52 answered cases 197.9 s in TypeScript, 1.76 s in Rust (about 110×; 9× to 470× per case); the 22 distinct recorded certifications 870 ms, the verifier 818 ms more, factoring the 44 models over Q(x) (TypeScript's admission) 18 ms; the constant space's solve at most 0.2 ms a case; the seed screen never rejected a seed. Scratch bench in `.task_tmp/port4-g8/bench/`.
- **Rust:** 8 new unit tests; format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes; the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped against `origin/main`): 19 steps passed in 15.3 min; inside both WebAssembly builds the new vectors replay with the native counts (`port4-g8.jsonl` 893 2 1 in 11.2 s plain and 11.5 s SIMD, `port4-g8r.jsonl` 730 0 0 in 2.6 s), every earlier vector file unchanged.
- **Rust:** 11 new unit tests; format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes (G10's parity tests 65 s in debug); the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped against `origin/main`): 19 steps passed in 24.8 min; inside both WebAssembly builds the new vectors replay with the native counts (`port4-g10.jsonl` 1301 0 0 in 15.2 s plain and 15.3 s SIMD, `port4-g10r.jsonl` 789 0 0 in 12.0 s and 12.5 s), every earlier vector file unchanged.
- **Validators:** the 20 ci-linux static validators pass (the memory protocol once more after the last record edits); lint passes with the one Graphing warning already on `main` (`src/app/graphing/useGraphWorkspaceController.ts:739`, not this gate's).
- **Literature:** van Hoeij 1994, Stainsby 2015, Poteaux–Weimann 2024 and 2026, and Trager's thesis 1984 (83 pages, the owner's upload), read in full (`.task_tmp/port4-g8/literature-notes.md`); Gemini's review checked item by item (`.task_tmp/port4-g8/gemini-g8-review-check.md`).

## G9: the curve over its exact constants

- **Parity:** G0's 2,439 captured calls, the recording of the 47 saved problems (their G9 calls with whole proof objects) and the G9 referee (TypeScript answering 102 cases once each, its own process, 180 s ceiling; none reached it): `port4-g9.jsonl` 2,396 distinct vectors, 2,386 identical (answers and failures by code and reason; curves and base changes compared whole by the digest of their normalized record), 4 better (TypeScript stopped on its 2048-bit integer cap: 1c-heavy, 1d-heavy and the ABCL curve while building their constant fields, the base change of 1a′ to Q(√2, i); Rust answers in 0.55 s, 3.2 s, 11.3 s and 1.9 ms), 6 verifiers; `port4-g9r.jsonl` 2,485 distinct, 2,470 identical, 15 verifiers. Every Hermite form step for step (581 identical only inside TypeScript's rational GCD scope). The adopted checks pass: ideal norms multiply on all 449 products and inverses, discriminant transitivity on both charts of every certified curve.
- **The capture's base-changed curves:** G0's capture names them by their owner only (the base-change call was not captured); a first replay certified those towers directly and disagreed on 35 vectors (another basis) and took 24 minutes. All 68 start from C = Q, where the change is determined, so the vectors tool rebuilds it; all identical since.
- **The referee's run:** one case was the referee's own error (its plan built (x, y)·O on 2b from θ's powers, not an ideal there; TypeScript refused it before the call); the corrected case was added and answered once. Before the run, eight smoke cases on a curve outside the set (y² = x³ + 2) checked the plumbing end to end.
- **Measured (native, release, best of three):** 99% of every slow G9 case was fraction reduction over C(x) by Euclid's GCD; with G2a's modular GCD (owner's decision) the ABCL trace-form inverse 10.9 s → 254 ms, the slowest Riemann–Roch space 8.74 s → 104 ms, the replays 30.1 s → 18.3 s and 24.6 s → 7.0 s, every vector identical before and after; the smallest operations 20–35% slower (below a millisecond). The referee's curves 32.8 s in TypeScript, 0.68 s in Rust certifying from scratch (about 48×); TypeScript's model calls replay the curve's certification (78.2 s for 60), Rust's take 4.4 ms on certified curves. Scratch bench in `.task_tmp/port4-g9/bench/`.
- **Rust:** 10 new unit tests (one ignored); format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes (G9's parity tests 122 s in debug, the ABCL curve's constant field most of it); the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped against `origin/main`): 19 steps passed in 23.4 min; inside both WebAssembly builds the new vectors replay with the native counts (`port4-g9.jsonl` 2386 4 0 in 28.7 s plain and 28.5 s SIMD, `port4-g9r.jsonl` 2470 0 0 in 9.0 s and 9.1 s), every earlier vector file unchanged. A first scoped run stopped at clippy on 15 findings that the colour codes had hidden from a filtered local check; all fixed before the passing run.
- **Rust:** 11 new unit tests; format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes (G10's parity tests 65 s in debug); the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped against `origin/main`): 19 steps passed in 24.8 min; inside both WebAssembly builds the new vectors replay with the native counts (`port4-g10.jsonl` 1301 0 0 in 15.2 s plain and 15.3 s SIMD, `port4-g10r.jsonl` 789 0 0 in 12.0 s and 12.5 s), every earlier vector file unchanged.
- **Validators:** the 20 ci-linux static validators pass (the memory protocol once more after the last record edits); lint passes with the one Graphing warning already on `main` (`src/app/graphing/useGraphWorkspaceController.ts:739`, not this gate's).
- **Literature:** Cheng–Labahn 2007 (18 pages), Q. Cheng 2026 (22 pages), Abelard–Berardini–Couvreur–Lecerf 2022 (45 pages, the owner's upload), read in full; one mis-identified paper dropped after 10 pages (`.task_tmp/port4-g9/literature-notes.md`); Gemini's review checked item by item (`.task_tmp/port4-g9/gemini-g9-review-check.md`).

## G10: places, valuations, divisors, Riemann–Roch on divisors, local expansions, good reduction and hyperelliptic classes

- **Parity:** G0's 795 captured calls (393 distinct with comparable answers), the recording of the 47 saved problems (1,966 G10 calls with whole proof objects) and the G10 referee (TypeScript answering 934 cases once each, its own process, 180 s ceiling; none reached it): `port4-g10.jsonl` 1,301 distinct vectors, all identical (answers and failures by code and reason; answers above 16 KB by the digest of their normalized record); `port4-g10r.jsonl` 801 distinct, 789 identical and 12 verifiers. Every record step for step (152 identical only inside TypeScript's rational GCD scope). The adopted checks (the norm identity on every principal divisor, the genus from the two discriminants on every canonical divisor, Hess's weight identity on every Riemann–Roch space) ran 721 times, none failing.
- **The referee's run (51.8 min, then 2.2 min for the review's cases):** the 382 captured calls G0 kept only as "large", re-asked as captured (on base-changed curves the change rebuilt from the captured owner; the captured constant field and its rings bound to the curve's own, since TypeScript checks a ring by identity); 450 plans; the outside review's 102 stress cases. 22 TypeScript refusals kept as refusal vectors (divisors of nonzero degree asked of the class routes, a degree-zero RR request); 26 plans named a second place where a prime has one (no call). Before the run, 29 smoke cases (one per kind) checked the plumbing end to end. The answers file exceeded one Node string (581 MB), so the vectors tool reads it line by line.
- **Measured (native, release):** the referee's 886 timed cases take 1,437 s in TypeScript (its calls without their inputs) and 9.4 s in Rust (best of three, rebuilding the inputs): about 153×; TypeScript's slowest (good reduction on y⁵ = x²(x − 1)³, 84.7 s) takes 0.10 s. Rust's slowest is 0.46 s (good reduction on 4c, 0.45 s of it the curve's geometry), so the review's two speedups were not built (owner: "After measuring"). Both vector files replay in 22.5 s. Scratch bench in `.task_tmp/port4-g10/bench-rust.tsv`.
- **Literature:** Guàrdia–Montes–Nart 2013 and 2010, Nart 2014, Bauch 2015 and 2016, Alberich-Carramiñana–Guàrdia–Nart–Poteaux–Roé–Weimann 2025, Derickx–Terao 2026: 172 pages read in full (`.task_tmp/port4-g10/literature-notes.md`); Gemini's review checked item by item (`.task_tmp/port4-g10/gemini-g10-review-check.md`), its stress claims confirmed by TypeScript and Rust.
- **Rust:** 11 new unit tests; format; clippy with 64-bit and 32-bit digits and for wasm32 (plain and SIMD); the two Integration crates' tests at both digit sizes (G10's parity tests 65 s in debug); the plain and SIMD WebAssembly parity runs (`npm run test:rust-core`, scoped against `origin/main`): 19 steps passed in 24.8 min; inside both WebAssembly builds the new vectors replay with the native counts (`port4-g10.jsonl` 1301 0 0 in 15.2 s plain and 15.3 s SIMD, `port4-g10r.jsonl` 789 0 0 in 12.0 s and 12.5 s), every earlier vector file unchanged.
- **Validators:** the 20 ci-linux static validators pass; lint passes with the one Graphing warning already on `main` (`src/app/graphing/useGraphWorkspaceController.ts:739`, not this gate's). The golden validator, which builds the WebAssembly modules, first failed: `alg_local::precision_size` compared a `usize` with 1 << 53, which overflows where `usize` has 32 bits (clippy for wasm32 only type-checks, so it passed); the bound is now compared in `u64` (the same reason on failure), the golden validator passes, and the scoped Rust core run started before the fix was stopped and run again on the fixed code.
