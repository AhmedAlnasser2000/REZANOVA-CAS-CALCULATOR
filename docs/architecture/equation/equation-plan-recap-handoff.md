# Equation — Plan Recap: Wave 0 and Phase 2

Date: 2026-12-02. Status: **a summary of the decided plan, with the order checked for dependencies and seams.** It is written to be saved and shared, including with an outside reviewer who has not seen the repository.

The authoritative records are:
- the [Equation roadmap](equation-reconstruction-roadmap.md);
- the [math input language specification](../input/math-input-language-spec.md);
- the [units, dimensions and uncertainty specification](../input/units-dimensions-spec.md);
- the [page features plan](equation-page-features.md).

## 1. Ground rules

1. **Exact and verified:** every answer is checked independently.
2. **No partial answers:** a complete answer, a proof of impossibility, or a typed refusal.
3. **No caps:** runs end only at typed work, memory or Stop limits. Timing figures are targets, never limits.
4. **No heuristics or silent guessing** without the user's approval. Inferences are visible, switchable defaults, and there is no AI in the editor.
5. **No shared or copied math logic between workspaces.** The exceptions are the input language (with its unit registry and dimension check), big integers, and Integration read-only.
6. **Our own code only:** no outside math libraries, even in tests; files under 1,000 lines.

## 2. Where we are

- **Phase 1 is done:** 17 stages and about 25,800 lines of TypeScript. On a 1,540-problem corpus (3,080 runs over ℝ and ℂ) there are no wrong answers, crashes or internal errors.
- **Development is active until 2026-12-13,** then pauses.
- **`ci-linux` is red on `main`** because of Integration test timeouts. That is for the Integration owner.

## 3. Wave 0: before Phase 2 (Rust first, WebAssembly first)

| Step | What | Needs |
| --- | --- | --- |
| 0a-1 | **Big integers, step 1:** the complete simple set (schoolbook, Knuth with a precomputed reciprocal, Euclid and Lehmer, Newton roots, Montgomery, simple decimal conversion) | — |
| 0a-2 | **Speed spike:** univariate factorization at degrees 20/50/100, CAD-lifting signs, and sparse Gröbner reduction, timed in TypeScript, WebAssembly and native. **Checkpoint:** if WebAssembly is under 1.5× faster on the medium and heavy cases, pause and diagnose | 0a-1 |
| 0a-3 | **Big integers, step 2:** Karatsuba, Toom-3, a three-prime NTT, Burnikel–Ziegler, half-GCD, divide-and-conquer decimal conversion; tested against step 1 and JavaScript's BigInt | 0a-1 |
| 0a-4 | **The math input language in Rust** (lossless parser, binder, acceptance cases), reserving unit and uncertainty tokens and the unit-registry and kind-table formats | 0a-1 |
| 0a-5 | **MathLive extension prototype:** the overlay layer, and meanings stored inside tokens (checks for Backspace and for typing next to a marked letter) | — |
| 0b | **Page wiring:** declaration rows, Names chips, the lightbulb, the meaning menu, the binder-level problem-checker rules, the `problemContext` contract extension, the phantom-bracket workaround (every fence type), and the keypad's log key as log₁₀ | 0a-4, 0a-5 |
| 0c | **Port Equation's Phase 1 core to Rust.** Parity means the same mathematics on all 3,080 runs and never worse on the ladder. The TypeScript engine is the referee, then retired; Graphing's link to the complex-sampling module is dropped at that point | 0a-3, 0b |

## 4. Phase 2: written once, in Rust

| Wave | Content | Needs |
| --- | --- | --- |
| **W1** | Housekeeping (delete `unconfirmed`, fix the nested-absolute-value bug); the benchmark harness with outcome-ladder grading; olympiad cases as permanent tests | 0c |
| **W2: algebra and CAD speed spine** | Native factorization (several variables with Monagan–Tuncer; number fields with Trager plus relative van Hoeij; LLL recombination); multi-modular F4 with the Gröbner walk (exact check at the end); Strzebonski's exact zero test; homogeneity by cases; verifier variable orders; virtual substitution | W1 (to measure) |
| **W3: real QE and parametric systems** | A single-cell core for CAlC-1 (true/false) and NuCAD (fallback and cross-check); one `RootOf` design; witness certificates; option A (Generic RUR, the discriminant variety, KSW comprehensive Gröbner systems; the saturation split for positive dimension) | W2 |
| **W4: complex numbers and certified numerics** | C1–C7, QE over ℂ, composed sums, unwinding numbers, contour-proven complex roots; ball arithmetic; certified pavings with guardrails; the decomposition for problems transcendental in the first variable | W2, W3 |
| **W5: kernels, families, Galois work, presentation** | Implicit-root interval ends; floors T1 and the single-floor rewrite; radicals and Galois groups R1–R3 (subfields first, abelian roots as cosines, BFHT → Blömer → Landau, two-half proofs); the radical display setting ("when short"); the page features (Problems panel, palette, linked answers, folding, try values, progress, errors that teach, accessibility); Plot in Graphing once Graphing supports it | W3 (T1's root-valued conditions), W2 (number-field factorization) |
| **U1: units** | Dimension deduction (exact linear algebra), conversion to coherent SI, the answer-unit chip, temperature points and Δ°C, the kinds table, the unit checker rules | 0a-4 (tokens), W5 (presentation) |
| **U2: logarithmic units** | dB, dBm, Np, B and pH; levels versus gains; power versus field | U1 |
| **U3: measurement uncertainty** | The uncertainty token and kinds; whole-system GUM propagation (labelled estimate); exact bounds ranges; the exact k-σ ellipsoid range; the second-order note; correlations, with CODATA constants rewritten through independent ones | U1; W2 (F4, RUR); W3 (CAD/QE, CAlC-1, NuCAD); W4 (pavings, balls) |
| **W6: last** | The verification report and benchmarks (Kamke, Mathematica, SageMath, olympiad); then ODEs and recurrences (holonomic layer, core pFq, d'Alembertian solutions), using Integration's integrals read-only and re-checking them by differentiating | everything above; the Integration access decision |

**The order is W1 → W2 → W3 → W4 → W5 → U1 → U2 → U3 → W6** (user decision, 2026-12-02):
- uncertainty cannot come earlier, because it needs W2–W4's machinery;
- the units waves before W6 give the ODE work units from the start.

## 5. Seams found while checking the order

1. **Parser versus engine during 0b–0c.** From 0b the new Rust parser feeds the TypeScript engine until the port is done. The 3,080-run parity in 0c must compare the two engines **on the same parsed problems**. The new parser needs its own comparison against today's reading of the corpus, so a change in reading is never blamed on the engine, or the other way round.
2. **Integration from Rust.** Integration's engine is TypeScript, while Equation's ODE work in W6 runs in Rust. How Equation calls it read-only is settled before W6. Not urgent: the user is still developing Integration until then.
3. **Graphing's complex sampling (resolved 2026-12-02).** Equation no longer waits. The link is dropped when the TypeScript engine is retired. If Graphing's complex features break, the user handles Graphing later.
4. **`ci-linux` red on `main`.** Required checks block every pull request until the Integration timeouts are fixed.
5. **Plot in Graphing** depends on Graphing supporting the answer kinds (the requirements are in the page features plan, §7).

## 6. Old engine code still in the repository

**What was deleted.** Retiring the old engines in October (Stage 17 PR B, 2026-10-15) deleted only the old Equation workspace and engine, and their tests.

**What was kept.** The workspaces "Unavailable: being rebuilt" kept their code (user decision, 2026-10-14/15):
- Calculate;
- Calculus (old guided routes);
- Trigonometry;
- Geometry;
- Statistics;
- Matrix and Vector (`src/lib/linear-algebra`, about 1.1 MB);
- Table.

**Why it was kept:**
- each of those workspaces is rebuilt later;
- the launcher still shows them, locked;
- their History and replay contracts keep compiling.

Their tests left CI, but the files stayed. Their calls into the deleted Equation engine return the typed stop "Unavailable: this workspace is being rebuilt".

**Checked 2026-12-02:**
- **Unused by open workspaces:** none of `linear-algebra`, `trigonometry`, `geometry`, `statistics`, `algebra`, the old `calculus` engine, `engine` or `kernel` is imported by the open workspaces (Equation, Integration, Graphing, Notebook). This code is dormant until each rebuild.
- **Still in use:** `symbolic-engine` and `numeric` (Integration's engine, and the shared pieces Graphing uses).

**Under the no-copying rule,** a rebuild uses the old code as a description of behaviour only, never as code to copy. None of it is part of the Rust port, which covers Equation only. **Decided (user, 2026-12-02): unhook, not delete.** Gate W0-PREP (built 2026-12-02, [specification](w0-prep-unhook-spec.md)) replaced the locked workspaces' runtime hooks in `AppMain` with typed inert stand-ins and made Calculate's workspace lazy, so the dormant code no longer loads at startup; a CI guard keeps it out. The code stays for the rebuilds. The working sequence is the [Phase 2 roadmap](equation-phase2-roadmap.md).

## 7. Not in Phase 2 (Phase 3)

- Matrix equations, including matrices whose entries have different units.
- Deflation and topological degree.
- Floor tiers T2–T4.
- PDEs, and special functions beyond core pFq.
- Stochastic, delay, fractional and integral equations.
- Results conditional on Schanuel's conjecture stay off.

## 8. Open decisions and "place to be decided"

- **Open:**
  - how Equation reaches Integration for ODE integrals;
  - each contract extension, approved when built.
- **Place to be decided:**
  - the OOE resource design (to be tested on a local machine);
  - screen-reader support;
  - floor tier T5 (sums of floors);
  - global History for Equation (export, open, verify);
  - step-by-step explanations.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
