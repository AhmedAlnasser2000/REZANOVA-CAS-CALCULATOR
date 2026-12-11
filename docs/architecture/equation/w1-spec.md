# W1: housekeeping and measurement

Date: 2026-12-10. Status: **approved by the user (2026-12-10); W1a merged (#98, squash `eb3aa59c`, 2026-12-10); W1b built, its 344 cases approved by the user (2026-12-10); W1 ends with W1b's pull request. W1c is not built: the olympiad set was lost (user, 2026-12-11).** It is the first Phase 2 wave of the [Phase 2 roadmap](equation-phase2-roadmap.md), after Wave 0 (complete with W0C-2 PARITY1, #94).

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

**Not built (user, 2026-12-11):** the olympiad set was lost (user: "gemeni lost the olympiad cases"), so W1 ends with W1b. What W1c would have added beside the olympiad cases is already in W1b: the 56 parked runs are benchmark cases with their recorded answers, group A is graded "gap", and cases over 10 s run weekly. Olympiad cases stay in the roadmap's W6 benchmarks. The plan as it stood:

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

### W1b (built 2026-12-10, the whole set approved by the user)

**The benchmark** is in `benchmarks/equation/`:

| File | Holds |
| --- | --- |
| `cases.jsonl` | 344 cases, one per line, each answered by hand |
| `requests.jsonl` | each case's request as the page reads it, or the page's refusal |
| `grades.tsv` | the pinned grade and rung of every case |
| `report.md` | each case's grade, rung, native time and the page's text, the tally by wave, and the cross-check |
| `crosscheck.jsonl`, `crosscheck-verdicts.tsv` | the other systems' programs, outputs and verdicts |

- **A case** has its id, the page's LaTeX rows, targets and domain, the family and wave, the reference rung, and the derivation or source. It also has:
  - the expected text in the page's notation (`form: schema7`), or the written mathematics with `form: pending` when schema 7 cannot write the answer yet;
  - lists of accepted `alternatives`, `weaker` forms and known `wrong` texts;
  - `group` A or `parked` with the recorded answer of a parked slow run;
  - optional per-tool programs for the cross-check, `lane: weekly`, and `proposed` (a form the agent proposed after seeing the engine's answer, until the user approves it).
- **The tools** in `tools/equation-benchmark/`:
  - `validate-cases.mjs` checks the fields, the ids, rung against answer kind, and the order of the requests and grades;
  - `requests.ts` reads every case through the binder, `lowerProblem` and the problem record as the page does, and `--check` requires the stored requests to equal that reading;
  - `crosscheck.py` and `autoverdict.py` run the other systems;
  - `wasm-check.ts` grades the cases in both WebAssembly builds.
- **The harness** `crates/rezanova-equation/tests/benchmark.rs`, in the `vectors` profile, answers every case that is not parked with the page's limits and product mode.
  - **The rung is read from the document.** A primary outcome `empty` is rung 2. `undecided`, `unsupported`, `incomplete` and `stopped` are rung 5. For `solved`, the strongest root counts: an isolated (certified) root is rung 4, an indexed root or an algebraic root without a closed form is rung 3, anything else is rung 1. An error document that stopped or asks to check the rows is rung 5; any other error is rung 6.
  - **The grade order:** rung 6 or a known wrong text is a fail. Rung 5 is a pass where the reference is a refusal, otherwise a gap. The expected text or an alternative at the reference rung is a pass. A weaker form is a weaker form. Anything else is review.
  - **The pin:** the grades must equal `grades.tsv`, so a step down, a wrong answer or a change in the page's text fails. A better grade also fails until its pin is reviewed.
  - **Time** is measured with the native run and written to the report; it never grades.
- **CI:**
  - `rust-core`'s optimized lane runs the harness (`tools/run-rust-core.mjs`);
  - `e2e-linux` runs `npm run test:equation-benchmark` (the validator, the requests check, and both WebAssembly builds' grades);
  - the weekly workflow runs the cases marked `lane: weekly` (`equation-benchmark-weekly`).

**The cases:**

| Group | Cases |
| --- | --- |
| Phase 1 families | 121 |
| Nested absolute values | 10 |
| W2 factorization, radicals, CAD | 29 |
| W3 real QE and parametric systems | 29 |
| W4 complex | 16 |
| W5 kernels, floors, Galois, implicit roots | 25 |
| W6 ODEs and recurrences | 15 |
| Group A | 3 |
| The parked slow runs | 56 |
| Adversarial (user: "any nasty tough cases to break CAS systems") | 40 |

The adversarial cases are traps of the classes catalogued by Wester (1999) and Stoutemyer (1991), written for this benchmark, not copied: extraneous roots, domains, branch cuts, isolated points, degenerate parameters, hidden exact zeros, cancellation, near-double roots, Wilkinson's polynomial, huge degrees, transcendental traps.

**The grades:**

| Wave | pass | weaker form | gap | review | fail | parked |
| --- | --- | --- | --- | --- | --- | --- |
| Phase 1 (with the adversarial cases) | 153 | 6 | 7 | 1 | 1 | 0 |
| W2 | 27 | 4 | 0 | 0 | 0 | 0 |
| W3 | 23 | 0 | 4 | 2 | 0 | 29 |
| W4 | 8 | 6 | 6 | 0 | 0 | 25 |
| W5 | 11 | 8 | 6 | 0 | 0 | 2 |
| W6 | 0 | 0 | 15 | 0 | 0 | 0 |
| **All** | **222** | **24** | **38** | **3** | **1** | **56** |

- **The fail:** x² + y² = −1 over ℝ with targets x and y (`adv-system-002`) ends in "verification-failed: a finite answer for an infinite system". The answer is "No solution". The verifier caught it, and nothing wrong was shown. It is a bug to fix (open questions).
- **On review:** three parameter answers whose points are not in alphabetical order (`p1-param-003`, `w3-par-004`, `w3-par-006`).
- **Weaker forms:**
  - roots of a polynomial where radicals or a trigonometric form exist (x⁴ − 10x² + 1, x³ − 3x + 1, the cyclic quintic);
  - √(−1)-style complex roots (a W4 display finding);
  - x² + y² = 0 shown as "x = 0, y ∈ ℝ, y = 0" (a W3 display finding).
- **Gaps:**
  - two in parts already done: log₂(x) + log₂(x − 2) = 3 (a Phase 1 gap), and |x − |x − a|| = a with a > 0 (the parametric gate's refusal, W1a);
  - floors and ceilings are not in the input language (W5); ODEs and recurrences are refused (W6);
  - the domain and branch traps ln(x²) = 2 ln x, arcsin(sin x) = x, sin(arcsin x) = x and √(z²) = z over ℂ are refused;
  - group A stops on the work limit (SLOWRUNS1).
- **Strengths the adversarial cases showed:**
  - log_x 4 = 2;
  - the isolated point of (x − 1)²(x − 2) ≥ 0;
  - √(x²) = x;
  - hidden exact zeros;
  - the quadratic built to cancel;
  - the near-double root;
  - the expanded Wilkinson polynomial.
- **Time:**
  - **On every pull request** 286 cases are graded. The page refuses 19 before the engine (rung 5); the other 267 run natively, in a few seconds in all.
  - **The weekly lane:**
    - sin x / x = 1 runs to the work limit in about 13 minutes;
    - x¹⁰⁰¹ − x = 0 stops after about 39 s, although it factors as x(x¹⁰⁰⁰ − 1).
  - A case run right after the 13-minute one is slower natively, for x/x = 1 about 6.7 s against 4 ms in WebAssembly. It is a measurement effect of the run's order, not a grade.
- **WebAssembly:** the plain and SIMD builds grade the 267 cases they run exactly as native does.
- **Recorded parked answers that look wrong** (L605, L57) wait for SLOWRUNS1.

**The cross-check:**
- **The tools:** Giac/Xcas 1.9.0.93, SymPy 1.14.0, Maxima 5.46.0, PARI/GP 2.15.4 and QEPCAD B 1.74. QEPCAD B runs only for inequalities and quantifiers, and PARI/GP only for one polynomial equation in one unknown.
- **Black boxes only:** each ran as a separate program through its public commands; no internals were inspected, and no code was copied or linked. The report says so in bold.
- **The verdicts** on the 988 outputs: 396 agree, 29 partial, 75 cannot, 6 disagree, 482 unread.
  - Every disagreement is the tool's error: SymPy on nabs-002 and p1-log-004; Maxima on p1-log-001, p1-log-004 and adv-domain-008; Giac on adv-system-003.
  - A verdict marked `auto:` comes from a numeric comparison with the hand-derived answer.
  - The user approved the verdicts, the unread ones included.

**The review:** the 27-case format sample first (`sample-review.md`), then the whole set on a private review page and in `whole-set-review.md`. The user approved everything at once: the cases, the 62 proposed forms, the three review items, the findings, the weekly lane and the cross-check.

**Checks:** see `.memory/sessions/2026-12/2026-12-10/2026-12-10__w1b-benchmark/verification-summary.md`.

### W1c

Not built: the olympiad set was lost (user, 2026-12-11). **W1 is complete** with W1b's pull request.
