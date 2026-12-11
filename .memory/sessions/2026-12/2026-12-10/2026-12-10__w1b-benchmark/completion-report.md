# Completion report — W1b the Equation benchmark

Date: 2026-12-10. Specification: `docs/architecture/equation/w1-spec.md` (§4, §6).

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

W1's second part (plan approved, user decisions 2026-12-10):
- drop the old OpenStax benchmark;
- build a new one of about 300 cases around the roadmap, every answer derived independently of the engine;
- a native harness grading on the ladder, with a WebAssembly check;
- the user's review of the whole set at once before the pull request.

Before building, the user chose the cross-check by open systems (Giac, SymPy, Maxima, PARI/GP, QEPCAD B; Mathematica not used for its licence), stops as gaps, the 10 s split between every pull request and the weekly run, the split of cases, rung-only grading for answers schema 7 cannot write, and a format sample of about 20 cases first. After the first grades the user asked for an honest view ("our equation solving is too strong, isnt it? be sincere"). The agent said the cases flattered the engine, and the user asked for adversarial cases "to break CAS systems".

## What was built

- **The case set:** 344 cases in `benchmarks/equation/cases.jsonl`, 40 of them adversarial, 56 parked slow runs and 3 group A cases. Every answer was derived by hand, and numeric values come from exact rational bisection in the agent's own script.
- **The requests:** `benchmarks/equation/requests.jsonl`, read through the binder and the bridge as the page reads them, with a check that they still equal that reading.
- **The harness:** `crates/rezanova-equation/tests/benchmark.rs`.
  - It reads each answer's rung from the document, grades it, and pins the grades in `grades.tsv`.
  - It writes `report.md` with the native times and the cross-check section, which carries the black-box statement in bold.
- **The WebAssembly check:** `tools/equation-benchmark/wasm-check.ts` grades the same cases in the plain and SIMD builds.
- **The cross-check:** `tools/equation-benchmark/crosscheck.py` and `autoverdict.py`, with outputs and verdicts in `crosscheck.jsonl` and `crosscheck-verdicts.tsv`. They never grade.
- **CI:**
  - the harness runs in `rust-core`'s optimized lane;
  - `npm run test:equation-benchmark` runs in `e2e-linux`;
  - the weekly job `equation-benchmark-weekly` runs the two slow cases.
- **Dropped:** `benchmarks/equation-corpus/` and its three tools.

## Results

| pass | weaker form | gap | review | fail | parked |
| --- | --- | --- | --- | --- | --- |
| 222 | 24 | 38 | 3 | 1 | 56 |

- **The fail:** x² + y² = −1 with two targets ends in an internal error the verifier caught, where the answer is "No solution".
- **The findings:** display forms (√(−1), "x = 0, y ∈ ℝ, y = 0", the simplifier's (1 − a)/(1 − a²)), two gaps in parts already done, and two recorded parked answers that look wrong. Details are in `whole-set-review.md` and the spec's §6.
- **The cross-check:** 396 agree, 29 partial, 75 cannot, 6 disagree (each the tool's error), 482 unread.
- **Approved:** the user approved the whole set at once ("yes i approve"). The 62 `proposed` markers were then removed.

## Left open

- **W1c is not built:** the olympiad set was lost (user, 2026-12-11), so W1 ends with this part. W2 is next.
- **Open questions:**
  - when to fix the fail;
  - who sorts the points of parameter answers;
  - the two recorded parked answers (SLOWRUNS1);
  - E1's use of Mathematica's examples and comparisons with other systems (W6).
