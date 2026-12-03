# Equation — Phase 2 Roadmap (with Wave 0)

Date: 2026-12-02. Status: **the working roadmap for Wave 0 and Phase 2, in order.** Each gate is planned in detail (a specification) before it is built.

This file is the sequence. The decisions and their reasons stay where they were recorded:
- [the main Equation roadmap](equation-reconstruction-roadmap.md) (Phase 2 decisions, native core, ledger);
- [the math input language](../input/math-input-language-spec.md);
- [units, dimensions and uncertainty](../input/units-dimensions-spec.md);
- [the page features plan](equation-page-features.md);
- the shareable [plan recap](equation-plan-recap-handoff.md).

## Rules for every gate

- **Answers:** exact and verified; no partial answers; no caps (only typed work, memory and Stop limits).
- **Methods:** no heuristics without the user's approval. Choosing among complete methods is not a heuristic.
- **Code:** our own code, no outside math libraries even in tests; files under 1,000 lines.
- **Sharing:** no shared or copied math between workspaces, except the input language (with its unit registry and dimension check), big integers, and Integration read-only.
- **Each gate:** a specification first, approved by the user; then focused tests; evidence recorded in memory; one pull request per gate (or per part), squash-merged.
- **The outcome ladder grades every benchmark:** pass, weaker form, gap, fail. Time is measured, never a grade.

## Wave 0: Rust first, WebAssembly first

| Gate | Content | Needs | Done when |
| --- | --- | --- | --- |
| **W0-PREP** ✅ | **Unhook the locked workspaces from startup** (user decision, 2026-12-02): typed inert stand-ins replace the locked workspaces' runtime hooks in `AppMain`; `CalculateWorkspace` is lazy; the defaults moved to `defaults.ts` files; the startup-closure guard is a CI gate. The code is kept. [Specification](w0-prep-unhook-spec.md) | — | **Done 2026-12-02:** eager JavaScript 3,082 → 2,853 kB raw (839 → 785 kB gzip); the main app chunk 886 → 657 kB; all built JavaScript 7,938 → 6,198 kB; open pages unchanged |
| **W0A-1 BIGINT1** ✅ | `rezanova-bigint`, step 1: inline small values; schoolbook multiplication; Knuth division with Möller–Granlund reciprocals; Euclid and Lehmer GCD, extended GCD, modular inverse; Newton roots and perfect powers; Montgomery arithmetic; simple decimal conversion; exactly rounded float conversion; the size-based cost model; 32-bit digits in WebAssembly, 64-bit natively. Toolchain pinned to Rust 1.100.1 in `crates/`. [Specification](w0a1-bigint1-spec.md) | — | **Done 2026-12-02:** native tests for both digit sizes, the pitfalls asserted (Knuth's add-back proven to run), 145,791 checks of the WebAssembly build against JavaScript BigInt; the `rust-core` CI job |
| **W0A-2 SPIKE1** ⏸ | Speed spike: univariate factorization over ℚ (degrees 20/50/100), CAD-lifting subresultants and signs, sparse Gröbner reduction in 3–4 variables; plus a Graphing workload (user decision, 2026-12-02, recorded after the measurement below; not yet run): outward-rounded double-precision interval evaluation of a compiled expression tape over a few thousand viewport cells, with many small calls across the boundary and one batched call; timed in TypeScript, WebAssembly and native (median, 95th percentile, memory, crossing cost). Faithful ports seed `crates/rezanova-equation`; harness `crates/rezanova-spike`. [Specification](w0a2-spike1-spec.md), [report](w0a2-spike1-report.md) | W0A-1 | **Measured 2026-12-02:** all 14 cases byte-identical to TypeScript on every engine. Speed-up with crossing (Chromium 158 / Node 24): factorization 2.22× / 2.49×, Gröbner 3.36× / 5.39×, CAD **1.18×** / 1.67×. **Checkpoint paused:** CAD is below 1.5× on Chromium because its exact-zero sign cases are dominated by 8K–64K-bit multiplications, where V8's subquadratic BigInt beats step-1 schoolbook in WebAssembly (no porting inefficiency found). **User decision (2026-12-02):** BIGINT2 next, and its acceptance gains the CAD checkpoint. A faster exact-sign refinement (W0A-6) is planned separately. JavaScriptCore figures come from the user's local run |
| **W0A-3a BIGINT2 part 2a** ✅ | Step 2, multiplication: Karatsuba (subtractive, scratch-based), Toom-3 (Bodrato), the unbalanced Toom-32 and Toom-42, block splitting, an exact three-prime NTT with Garner; thresholds measured per digit size (`tools/bigint-tune.mjs`); zero digits at the bottom set aside before a tier is chosen. User decisions 2026-12-02: two parts, measured thresholds, unbalanced Toom variants, stop and report if CAD stays below 1.5×. [Specification](w0a3-bigint2-spec.md) | W0A-1 | **Done 2026-12-02:** every tier tested against step 1 and JavaScript's BigInt at its crossovers (146,670 WebAssembly checks); all 14 spike cases byte-identical. **SPIKE1 CAD checkpoint re-measured: 1.65× on Chromium (was 1.18×), 2.47× on Node; every kernel ≥ 1.5×** |
| **W0A-3b BIGINT2 part 2b** ✅ | Step 2, the rest: Burnikel–Ziegler division with a Newton/Barrett tier, Möller's half-GCD over a digit-level Lehmer basecase (gcd and the extended gcd behind the modular inverse), divide-and-conquer decimal conversion, zero digits of the divisor set aside, allocation-free Toom; thresholds measured the same way (a tier never ahead in range is never chosen). User decisions 2026-12-02: Burnikel–Ziegler plus Newton/Barrett, half-GCD for both, the extras, SIMD in its own part. [Specification](w0a3-bigint2-spec.md) §7–§12 | W0A-3a | **Done 2026-12-02:** every tier tested against step 1 and JavaScript's BigInt at its crossovers (146,949 WebAssembly checks; `ext_gcd` equals Euclid's pair exactly); all 14 spike cases byte-identical. **SPIKE1 checkpoint re-measured: CAD 1.76× on Chromium and 2.65× on Node; every kernel ≥ 1.5× (Gröbner 6.85× / 10.35×); S₅ 0.99× / 1.71×.** `gcd` is 2.9–4.4× faster than after 2a in WebAssembly. The CAD exact-zero cases are unchanged (W0A-6) |
| **W0A-3c BIGINT2 part 2c** ✅ | Step 2, WebAssembly SIMD: a second WebAssembly build (simd128) chosen at load time (`WebAssembly.validate`), with results identical either way and no `unsafe`. The SIMD basecase for multiplication and squaring was built and dropped (0.52–0.66× of the scalar one); the transform's four-lane butterflies were kept (1.55–1.90×). User decisions 2026-12-02: the three kernels, each kept only where at least 15% faster in Chromium and in Node; the SIMD build's own thresholds; loader in the spike and checks only (the product's comes with W0C). After the measurements, a hybrid set: the SIMD build's own transform crossover, the plain build's constants elsewhere. [Specification](w0a3-bigint2-spec.md) §13–§19 | W0A-3b | **Done 2026-12-02:** the four-lane transform pays from 1,922 digits (7,384 plain), making large products 1.2–1.85× faster; 146,958 and 147,132 WebAssembly checks of the two builds; all 14 spike cases byte-identical in both. **Final SPIKE1 re-measure with the SIMD build: CAD 1.91× on Chromium and 2.61× on Node; every kernel ≥ 1.5× (Gröbner 6.46× / 9.72×); S₅ 0.89× / 1.38×.** In one process the spike cases run at 0.97–1.02× of part 2b's build |
| **W0A-4 INPUT1** ✅ (4a ✅, 4b-1 ✅, 4b-2a ✅, 4b-2b ✅, 4c-1 ✅, 4c-2 ✅) | `rezanova-input`: lossless surface tree, parser, two-pass binder, built-in registry, meanings stored inside tokens; reserved unit and uncertainty tokens; unit-registry and kind-table formats; binder-level problem-checker rules. User decisions 2026-12-03: the gate proves the reading only (editor behaviour to W0A-5/W0B-1, solved answers to W0C and later, each case listed with its owner); three parts, one pull request each (4a reader, 4b binder, 4c contract, WebAssembly build and comparison); seam 1 is structural, both readings lowered to one canonical exact form with every difference explained by a named rule. [Specification](../input/w0a4-input1-spec.md) | W0A-1 | the specification's acceptance cases pass; the new parser is compared with today's reading on the corpus (seam 1). **4a done 2026-12-03:** the lexer, the lossless surface tree and canonical LaTeX, declaration rows, the reserved unit and uncertainty tokens and record formats; 1,486 of the 1,540 corpus rows read and round-trip, the other 54 are pinned typed errors; every §12 math input gives its expected tree; nesting bounded at 32 levels with a typed error (256 at Phase 2's close-out). **4b-1 done 2026-12-03** (4b in two parts, user decision): the binder's core: symbols with kinds, origins, guards and targets; the visible defaults as readings with switches; declaration rules with one-click fixes; §12 groups 1, 2, 3 and 6 at reading level; every readable corpus row binds. **4b-2a done 2026-12-03** (4b-2 in two parts, user decision): inference across rows (functions from primes and dots, with their variable from the problem, else x; sequences from subscripts; differential forms), Leibniz and partial derivatives, superscripts on function heads, registry signature matching, the two-readings rules; §12 groups 4 and 5 at reading level. **4b-2b done 2026-12-03:** §15's angles (° as π/180, D°M′S″, the radians chip on bare numbers, the degree rules) and the rest of the binder-level checker catalogue (structure, names, the problem as a whole, pasted LaTeX), with the typo catch as a fix on the unused warning (user decision); §12 group 8 at reading level; nothing left pending. **4c-1 done 2026-12-03** (4c in two parts, user decision): the bound-problem contract (versioned JSON, positions in UTF-16), the WebAssembly boundary `rezanova-input-wasm` and its Node check (every corpus row binds as native, byte for byte); **4c-2 done 2026-12-03:** seam 1 compares the new reading with Compute Engine's through the TypeScript engine's expression store (user decisions): on the 1,540 rows, 1,397 read the same, 110 neither, 9 differ by a rule whose switch or fix closes the difference, and 24 are read by one side only, each named; none is unexplained, and the report is pinned (`docs/architecture/input/seam1-report.md`); it found one binder bug, fixed (`\sin(x)^2` is (sin x)²) |
| **W0A-5 MATHLIVE1** | Our MathLive extension package: the overlay layer (underlines, bulbs, popups), in-token meanings (Backspace and typing-after checks), and a reproduction of the phantom bracket for every fence type | — | the prototype works on the pinned MathLive; the upstream report is filed |
| **W0A-6 SIGNREFINE1** | A faster exact-sign refinement for CAD sign evaluation (user decision, 2026-12-02, from the SPIKE1 checkpoint). It replaces the bisection that gains one bit per full-precision polynomial evaluation with a refinement that gains more per step, for example quadratic interval refinement or interval-checked Newton steps. It is an engine algorithm change, to be specified and approved separately | W0A-3b | exact signs unchanged (parity on the spike and the corpus); the spike's CAD zero cases re-measured; placement relative to W0C-1's CAD part set when it is planned |
| **W0A-7 BIGINT3** ✅ | Toom-4 between Toom-3 and the transform, and the truncated transform, in both WebAssembly builds and natively. User decisions 2026-12-02 (after the outside review of BIGINT2, [review outcome](w0a3-bigint-review-outcome.md)): Toom-4 and its squaring plus the truncated transform; part 2b's keep rule; a confirmation-window crossover rule for this gate's sweeps; the truncated transform below a measured fill of the power of two (it missed the planned bar just below powers of two). [Specification](w0a7-bigint3-spec.md). Recorded for later, when profiling shows integer time is hot: 62/63-bit primes for the native transform, transform reuse in long-by-short products, unbalanced Toom-43/53/63, faster decimal input, reduced-radix long-by-short, 64-bit digits in WebAssembly once wide arithmetic ships | W0A-3c | **Done 2026-12-02:** Toom-4 from 625 digits in WebAssembly and 781 natively (now the top native tier); the truncated transform up to 940 / 880 / 995 thousandths of a power of two (plain / SIMD / native); 147,179 and 147,412 WebAssembly checks; all 14 spike cases byte-identical. Large products 1.04–1.10× and SIMD long-by-short 1.23–1.49× faster than after 2c; every spike case at 0.98–1.04× of 2c in one process. **SPIKE1 checkpoint still passes: CAD 1.79× on Chromium, 2.48× on Node** |
| **W0B-1 WIRING1** | The page: declaration rows and `[+ where]`/`[+ unit]` slots, Names chips, the lightbulb, the meaning menu, the Problems panel with binder rules, completion (two letters; one after a number; Tab inserts), the keypad's log₁₀ key, the phantom-bracket workaround | W0A-4, W0A-5 | Playwright evidence on the real app, keyboard-only included |
| **W0B-2 CONTRACT1** | The `problemContext` contract extension: declarations, bound symbols and their origins, binding notes, the stored meanings | W0A-4 | approved by the user; History replay is exact |
| **W0C-1 PORT1…n** | `rezanova-equation`: the Phase 1 core ported in parts (representation and arithmetic, polynomials, solving routes, CAD, certified numerics, verifier), in the worker with Stop, the memory maximum, crash reporting and deterministic ticks | W0A-3c, W0B-2 | each part passes its share of the corpus |
| **W0C-2 PARITY1** | All 3,080 runs give the same mathematics, never worse on the ladder, compared on the same parsed problems. The TypeScript engine is retired, and Graphing's link to the complex-sampling module is dropped | W0C-1 | parity report; TypeScript engine removed |

## Phase 2 waves (in Rust)

| Wave | Gates (planned in detail when reached) | Needs |
| --- | --- | --- |
| **W1: housekeeping and measurement** | Delete `unconfirmed`; fix the nested-absolute-value bug; the benchmark harness with ladder grading; olympiad cases as permanent tests (per pull request up to 10 s each, weekly above) | Wave 0 |
| **W2: algebra and CAD speed spine** | Native factorization (several variables, Monagan–Tuncer; number fields, Trager plus relative van Hoeij; LLL recombination); multi-modular F4 with the Gröbner walk and exact checks; Strzebonski's exact zero test; homogeneity by cases; verifier orders; virtual substitution | W1 |
| **W3: real QE and parametric systems** | The single-cell core for CAlC-1 and NuCAD; one `RootOf` design; witness certificates; option A (Generic RUR, the discriminant variety, KSW; the saturation split) | W2 |
| **W4: complex numbers and certified numerics** | C1–C7; QE over ℂ; composed sums; unwinding numbers; contour-proven complex roots; ball arithmetic; certified pavings with guardrails; the transcendental-first-variable decomposition | W2, W3 |
| **W5: kernels, families, Galois work, presentation** | Implicit-root interval ends; floors T1 and the single-floor rewrite; R1–R3 radicals and Galois groups; the radical display setting; the page features (palette, linked answers, folding, try values, progress, errors that teach, accessibility); Plot in Graphing when Graphing supports it | W2, W3 |
| **U1: units** | Dimension deduction, conversion to coherent SI, answers keeping units inside, the answer-unit chip, temperature points and Δ°C, kinds, the unit checker rules | W5 |
| **U2: logarithmic units** | Levels and gains; power and field dB; pH | U1 |
| **U3: measurement uncertainty** | The token and kinds; whole-system GUM propagation; exact bounds ranges; the k-σ ellipsoid range; the second-order note; correlations and CODATA rewriting | U1, W2–W4 |
| **W6: last** | The verification report and benchmarks (Kamke, Mathematica, SageMath, olympiad); then ODEs and recurrences (holonomic layer, core pFq, d'Alembertian solutions), with Integration's integrals read-only and re-checked | everything above; the Integration access decision |
| **Close-out: deep nesting** | After every other wave (user decision, 2026-12-03): `rezanova-input`'s nesting bound rises from 32 to 256 levels and every WebAssembly module gets an 8 MiB stack; the engine's own call-stack ceiling is measured once in Node and Chromium, page and worker; every crate that walks a user's tree (reader, binder, solver, Graphing and Integration kernels) is tested once at 256 levels, and the loader's crash recovery once more. Tested once here, not in every gate ([INPUT1 spec](../input/w0a4-input1-spec.md) §1, §8) | W6 |

## Not in Phase 2

These go to Phase 3:
- matrix equations (including matrices whose entries have different units);
- deflation and topological degree;
- floor tiers T2–T4;
- PDEs, and special functions beyond core pFq;
- stochastic, delay, fractional and integral equations.

These are place to be decided:
- the OOE resource design;
- screen readers;
- floor tier T5;
- global History;
- step-by-step explanations.

## Open before the gates that need them

- **How Equation's Rust ODE work calls Integration** (before W6).
- **Each contract extension,** approved when its gate is specified.

## Next step

W0-PREP, W0A-1 BIGINT1, W0A-2 SPIKE1 and **W0A-3 BIGINT2** (parts 2a, 2b and 2c: fast multiplication; division, GCD, conversion; the WebAssembly SIMD build) are built.
- **The final SPIKE1 checkpoint passes before W0C:** with the SIMD build, CAD is 1.91× on Chromium (1.18× at W0A-2) and 2.61× on Node, and every kernel is at least 1.5× ([BIGINT2 specification](w0a3-bigint2-spec.md) §17).
- **The outside review of BIGINT2 is answered** ([review outcome](w0a3-bigint-review-outcome.md)), and **W0A-7 BIGINT3** (Toom-4 and the truncated transform) is built ([specification](w0a7-bigint3-spec.md)).
- **W0A-4 INPUT1 is built** (user decisions 2026-12-03, [specification](../input/w0a4-input1-spec.md)): parts 4a (the reader), 4b-1 (the binding core), 4b-2a (inference and two readings), 4b-2b (angles and the checker), 4c-1 (the contract and the WebAssembly boundary) and 4c-2 (seam 1, the comparison with today's reading).
- **Next:** W0A-5 MATHLIVE1 (no open prerequisites) and W0B-2 CONTRACT1 (W0A-4 is built); W0B-1 WIRING1 follows W0A-5, and W0C-1 waits on W0B-2. Until W0B-1 retires the Compute Engine reading, every input-language pull request runs `npm run report:input-seam1`.
- **Still separately planned:** W0A-6 SIGNREFINE1. The CAD exact-zero cases are still below parity on Chromium (0.67–0.76×).
- **JavaScriptCore:** the user's run follows [the local-run handoff](w0a2-spike1-local-run.md).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
