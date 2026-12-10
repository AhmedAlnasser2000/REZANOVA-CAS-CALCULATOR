# W1: housekeeping and measurement

Date: 2026-12-10. Status: **approved by the user (2026-12-10); W1a merged (#98, squash `eb3aa59c`, 2026-12-10); W1b in progress.** It is the first Phase 2 wave of the [Phase 2 roadmap](equation-phase2-roadmap.md), after Wave 0 (complete with W0C-2 PARITY1, #94).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. What W1 does

The roadmap's W1 row:
- delete the `unconfirmed` answer kind;
- fix the nested-absolute-value bug;
- the benchmark harness with ladder grading;
- olympiad cases as permanent tests (on every pull request up to 10 s each, weekly above);
- the parked slow runs entered from their recorded numbers, not run again, group A graded "gap".

The ladder is the roadmap's (Phase 2 handoff §4.10), strongest first:
1. exact answer, verified;
2. proof of impossibility;
3. exact representation (`RootOf`, holonomic object, series with exact terms);
4. certified numeric;
5. typed refusal, split into scope and resource;
6. wrong, always a fail.

Each case records a reference rung, the strongest known to be achievable. Grades: **pass**, **weaker form**, **gap**, **fail**. Time is measured and published, never a grade.

## 2. Decisions

**User, 2026-12-10:**
- **Three parts, one pull request each, squash-merged:** W1a housekeeping, W1b the new benchmark and its harness, W1c the olympiad tests and the slow runs' entries. Task branches `claude/w1a-housekeeping`, `claude/w1b-benchmark`, `claude/w1c-olympiad`, each from `main`.
- **`unconfirmed` is deleted everywhere,** schema 7's validator included (no route produces it; Equation stores no answers in History).
- **The old benchmark is dropped** (`benchmarks/equation-corpus`, 450 OpenStax cases recorded in the old engine's era; user: "drop old benchmarks, we will create a new benchmark"). The new benchmark is built for the new engine around the roadmap, about 300 cases in its first version.
- **References are independent of the engine:**
  - every case's expected answer and reference rung is derived from the mathematics (a closed form, a theorem, a cited result), never from the engine's output;
  - the user reviews the whole set at once before W1b's pull request (user: "Everything at once");
  - a pass needs an exact match with the expected canonical form; an answer in another form goes on a review list and is never passed automatically (user, on the old answers: "we have to be careful with our new benchmarks").
- **The harness runs natively in Rust, with a WebAssembly check** of the same grades. Time is published from the native run and never grades.
- **The parity corpus stays as regression vectors** (1,540 problems mined on 2026-10-14 from the old engine's baselines and test literals, the old engine's answers frozen byte for byte). It stays outside the benchmark and is never graded.
- **The olympiad set comes from the user again** (user: "i will give you the olympiads again").

**Rules carried over:** no heuristics without approval; Schanuel is never assumed ("no closed form" is claimed only from a proof or a cited result); our own code only; time never grades; the parked slow runs are not run until SLOWRUNS1.

## 3. W1a: housekeeping

**`unconfirmed`** (none of the 5,695 response vectors carries it):
- **Rust:** the solution-set variant, its kind name, set operations and printing (`crates/rezanova-equation/src/core/representation/solution_set/mod.rs`), the document writer (`result.rs`), the reader (`result_read.rs`), the set layout (`presentation/layout/sets.rs`).
- **TypeScript:** schema 7's validator (`src/lib/result-contract/current/equation-schema.ts`), the document type (`src/types/calculator/canonical-result-equation.ts`), the verification message (`src/lib/new-equation/verification.ts`).
- **Tests:** a document carrying `unconfirmed` is refused by the validator; every vector pin is unchanged.

**The nested-absolute-value bug:**
- |x − |x − 1|| = 1 over ℝ ran until the work limit after the port (200 million units in 12.8 s, so about 20 minutes at the page's limit). In October it ended in an internal error. The answer is {0} ∪ [1, ∞).
- **Today's method** (`crates/rezanova-equation/src/core/constraints/piecewise.rs`, from Phase 1): lazy sign-branching. The line is cut at the zeros of each absolute value's argument (and where it stops being defined); on each piece every |v| is v or −v, and the abs-free equation is solved there, inner bars recursively. For one unknown it is exact and complete.
- **The method of the fix is decided with the user once the root cause is known** (user, 2026-12-10: no new machinery without discussing it). The two candidates: a fix inside the lazy sign-branching, or the same mathematics restructured so that every switch point at every depth is computed first and each piece solved once (termination by construction). Turning bars into a polynomial system for CAD (t² = u², t ≥ 0) belongs to W3, not here.
- Focused tests carry answers derived by hand (nested on one side and both sides, inside an inequality, with a parameter).
- A parity vector the fix changes is listed with its reason and approved by the user before it is re-pinned.

## 4. W1b: the new benchmark and its harness

- **The old benchmark leaves:** `benchmarks/equation-corpus/` and its tools (`tools/equation-corpus-ledger-core.mjs`, `tools/validate-equation-corpus-ledger{,.test}.mjs`).
- **The case file** (`benchmarks/equation/cases.jsonl`): the id, the page's LaTeX rows, targets and domain; the family and the wave that targets it; the reference rung; the expected answer in the engine's canonical notation, accepted alternative forms, and the derivation or source. A validator tool checks the file.
- **The cases** (about 300): every Phase 1 family; each wave's targets (W2 factorization and radicals, W3 real QE and parametric systems, W4 complex, W5 kernels, floors and Galois, W6 ODEs and recurrences); the nested-absolute-value family; the 56 parked slow runs (entered from their recorded numbers, never run until SLOWRUNS1) and group A (graded "gap").
- **The requests:** a TypeScript tool reads each case as the page does (binder, bridge, problem record) and stores the requests; a test checks that they equal what the page reads.
- **The harness:** a native test binary in the `vectors` profile grades every non-parked case (pass, weaker form, gap, fail) by an exact canonical match; pinned grades fail on a step down or a wrong answer; a report gives each grade and the native time; a WebAssembly tool replays the benchmark in both builds and requires the same grades.
- **The review:** the whole set, with answers, rungs and first grades, at once, before the pull request.
- **CI:** the benchmark test in `rust-core`'s optimized lane.

**Decided before building (user, 2026-12-10):**
- **A cross-check by other systems, never a referee.** Giac/Xcas, SymPy, Maxima, PARI/GP and QEPCAD B run as separate programs on each case:
  - each result is recorded as agree, disagree or cannot solve, with the tool's version, answer, conditions and time;
  - a disagreement goes on the user's review list and is never settled by a vote;
  - grades never depend on the tools, and CI does not run them;
  - no tool's code is copied or linked, and their answers are data;
  - the report names each tool and version and says, in bold, that they were used only as black boxes through their public commands and no internals were inspected.
- **Mathematica is not used.** It was proposed for answers and timing; the user chose open tools after the licence was read: the free Wolfram Engine is for development, not for output (papers, reports) for commercial or organizational use, and its full terms could not be read from here.
- **A run that stops on the work limit is a gap** (rung 5, as group A). The pinned floor still fails a case that passed and now stops.
- **Time:** cases run with the page's limits. Up to 10 s per case runs on every pull request; longer cases run in the weekly workflow (as planned for the olympiad set). Time never grades.
- **The split of about 300:**

  | Group | Cases |
  | --- | --- |
  | Phase 1 families | ~110 |
  | Nested absolute values | ~10 |
  | W2 factorization and radicals | ~30 |
  | W3 real QE and parametric systems | ~30 |
  | W4 complex | ~20 |
  | W5 kernels, floors, Galois | ~25 |
  | W6 ODEs and recurrences | ~15 |
  | The parked slow runs and group A (entered from their recorded numbers, never run) | ~60 |
- **Answers schema 7 cannot write yet** (ODE solutions, recurrence closed forms, some complex families) are stored as written mathematics with their derivation and graded on the rung only (a gap while refused), until their wave defines the form.
- **The review:** the dossier keeps the full table as the record, and a private claude.ai review page filters by family, wave, rung, grade and cross-check disagreement. About 20 finished cases come first, only to settle the format and notation; approval stays with the whole set at once.

**Settled on the sample of 27 cases (user, 2026-12-10):**
- **A pass compares the page's exact text** (what the user sees), so a change in wording or layout is a review item, approved once.
- **A correct answer below the reference rung is a weaker form**, pinned: x⁴ − 10x² + 1 and x³ − 3x + 1 answered as roots of the polynomial (rung 3) rather than ±√2 ± √3 and 2cos(2kπ/9).
- **x² + 1 = 0 over ℂ shown as √(−1) and −√(−1) is a weaker form,** recorded as a display finding for W4.
- **The points of a parameter answer are written in alphabetical order;** the engine's own order shows as a review item until its presentation sorts them.
- **The rung is read from the document:** radicals and closed forms 1, "No solution" 2, roots of a polynomial 3, certified numerics 4, refusals and stops 5, anything else 6.

## 5. W1c: olympiad tests and the slow runs' entries

- **The olympiad set** from the user: an inequality is proved by showing its negation is empty (rung 2). Cases that do not pass yet are tested for "never wrong, never worse". Labels are checked against the official problem lists (the radical inequality recorded on 2026-11-16 as "IMO 2001 P5" is likely IMO 2001 P2).
- **Timing:** each case is timed natively on the CI runner. Up to 10 s: a new `olympiad` job on every pull request. Above: the weekly workflow. A test fails only for a wrong answer, a crash or a step down.
- **The slow runs' entries:** the 56 parked runs' recorded numbers and group A's "gap" grades in the benchmark report.

## 6. Results

### W1a (built 2026-12-10)

**The nested-absolute-value bug was in the verifier, not in the absolute values.**
- **What the trace showed:** for |x − |x − 1|| = 1 the lazy sign-branching found every piece in about 14,000 work units: the goal x − |x − 1| = −1 gives x = 0; the goal x − |x − 1| = 1 gives x = 1 and the whole interval (1, ∞). The solver's answer, {0} ∪ [1, ∞), was right.
- **The cause:** the answer is written as two intervals, [0, 0] (a point beside intervals) and [1, ∞). The generator verifier (`crates/rezanova-equation/src/core/generators/verify.rs`) sampled strictly inside every interval, [0, 0] included, and `rational_between(0, 0)` refined both ends until they separated, which they never do, doubling its precision until the work limit. TypeScript's `i.lo !== i.hi` compared objects, so it sampled [c, c] too and divided by zero: the October "internal error".
- **The fix (user: "Yes" to the two parts proposed, no new machinery):**
  - the verifier's sampler returns c for a one-point interval [c, c]: it already computes both ends' ids, and ids are interned, so equal values are one id and ordinary intervals cost no extra work (a first version compared every interval's ends exactly and added 21,768 work units over the 5,695 recorded runs; it was replaced);
  - both `rational_between` functions refuse equal ends at once instead of refining forever.
- **Not the same bug:** the other runs that stop on the work limit (group A: L473, L474, L1008; and L1192) spend their work in certified root isolation and Lambert W bounds (SLOWRUNS1).
- **Tests, with answers derived by hand:**
  - |x − |x − 1|| = 1 → {0} ∪ [1, ∞), shown on the page as x ∈ {0} ∪ [1, ∞); |x − |x − 3|| = 3 → {0} ∪ [3, ∞);
  - ||x| − 1| = 1 → {−2, 0, 2}; |x + |x|| = 0 → (−∞, 0]; |x| − |x − 1| = 1 → [1, ∞);
  - |x − |x − 1|| = |x − 1| (nested on both sides) → {0, 2/3, 2};
  - |x − |x − 1|| ≤ 1 → [0, ∞); |x − |x − 1|| < 1 → (0, 1);
  - with a parameter, |x − |x − a|| = a with a > 0 (answer {0} ∪ [a, ∞)): a typed refusal at once ("mixed or nested kernels of the target with parameters", the parametric gate's), never a stop. It is a "gap" for W1b's benchmark;
  - a sample between equal ends is refused; a claimed empty interval is rejected.
- **Every pin holds:** all 5,695 response vectors byte for byte, and the outputs pin (work, allocation and digest) unchanged with both digit sizes.

**`unconfirmed` deleted:** the Rust variant, its candidate type, kind name, normalization, key, writer, reader and layout; schema 7's validator, the document type and the verification message in TypeScript. Its fixture became a finite answer with the same parameterised indexed root. A document carrying the kind is refused by the validator ("Unknown set kind") and by Rust's reader ("an unknown set kind").

**Checks:** every gate passed (Rust on 64-bit and 32-bit digits, wasm32 and SIMD; both WebAssembly builds' parity; the engine in real workers; TypeScript's type check, lint, unit, UI and golden suites; the repository checks). Three mutations were caught: the validator accepting `unconfirmed`; Rust's reader accepting it; the fix removed, which the equal-ends guard turns into an immediate refusal rather than a run to the limit. Details: `.memory/sessions/2026-12/2026-12-10/2026-12-10__w1a-housekeeping/verification-summary.md`.
