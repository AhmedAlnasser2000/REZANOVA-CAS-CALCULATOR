# EQUATION-CHECK1 implementation plan

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

**Goal:** "Verified exactly" always means proven, a correct answer is never called wrong, and the check's memory does not grow with the number of letters.

**Spec:** `docs/architecture/equation/check1-spec.md`, approved by the owner on 2026-12-23.

**How it is built:** inline in this session, tests first, one commit and push per task on `claude/equation-check1`. No pull request until the owner asks.

**Shape:** every checker returns `Evidence` (`Proven` or `Tested`) in place of `()`. A checker without a method returns the new code `NotChecked`; `VerificationFailed` is left for contradictions. One prover answers "can these conditions hold together?" for the solver and the checker. The page learns about it only in the last task, so the recorded outputs change once.

## Constraints for every task

- No outside crates; `#![forbid(unsafe_code)]`; a file stays under 1,300 code lines; the licence header; every operation metered through `Ctx`.
- Work limits only (`Ctx::capped`), never time limits.
- No heuristic result: an order of trials may choose speed, never the answer.
- The recorded vectors (`crates/rezanova-equation/tests/vectors/`) and the benchmark's grades change only after the owner has seen the list. Tasks 1 to 5 change none.
- Never run: the crusher cases, the parked slow runs, `npm run test:gate`, Notebook's or Integration's full suites.
- Checks before each push: the crate's unit tests, the new tests, clippy and formatting for the crate, the policy tool, the memory check. The vectors and benchmark lanes once per task, in the background.

## What is most likely to go wrong

| Input or condition | Expected | Pinned in |
|---|---|---|
| A case condition undefined at some letters (b/a > 0 at a = 0) | the undefined values are covered by another case or the proof fails | Task 2 |
| A condition with a root in it (b < 2√(−3a³)/9) reaching the sign prover | treated as an unknown sign, never as a proof | Tasks 2, 3 |
| A case that can never happen | harmless: it blocks neither the proof nor the status | Task 3 |
| An answer point removed because it makes a denominator zero (1/f = 1/u + 1/v) | the removal is proven, not only the points kept | Task 3 |
| A limit reached inside a proof | the status falls to "Tested" or "Not checked"; the answer stays | Tasks 2 to 5 |

## Task 1. Evidence, the inventory, planted errors, and the better route first

**Files:** create `src/core/evidence.rs`, `src/harness/planted.rs`, `tests/planted.rs`; change `src/core/execution.rs`, `src/core/decide.rs`, the 15 checker files (return type only), `src/core/systems/polynomial.rs`, `src/service/service.rs`; tests in `src/core/systems/tests.rs`.

**Produces**
- `pub enum Evidence { Proven, Tested }` with `and(self, Evidence) -> Evidence` (`Tested` wins).
- `Code::NotChecked`, written `not-checked: <reason>` by the service.
- `Ctx::refute(&mut self, values: String)` and `Ctx::refutation(&self) -> Option<&str>`: the exact values of a contradiction, kept beside the fixed reason.
- `verify_equation_outcome(…) -> Res<Evidence>` and the same for every checker below it.
- `harness::planted::changes(store, set) -> Vec<(String, SolutionSet)>`: every end, point, condition, value and constraint moved by ±1/1000, and every case, point or cell removed.

**Steps**
- [x] Test `an_odd_irreducible_equation_is_refused_before_the_work`: the six letter orders of x + 9y = 6z, 6x + y = 9/(xy), x ≠ z − y, y ≠ 0 each finish under 5,000,000 units with today's recorded text (today two of them take 9.2 billion, so the test stops at a limit and fails).
- [x] In `triangular`, before `decide_parametric_problem`: factor each hard equation over ℚ; refuse with today's words when a factor has odd degree ≥ 3 in the target and is not c·yⁿ + r with r free of the target.
- [x] The evidence type and the return types. Classify each checker's successful ends by the spec's table (§3); write the inventory of the 15 files into the spec.
- [x] `tests/planted.rs`: over the benchmark's requests, no planted change may come back `Proven`. A list `EXPECTED_TODAY` names the kinds that still pass; it must be empty at the end of Task 5.
- [x] Sort the checker's rejection messages into contradiction and no method; `NotChecked` for the second kind; the list goes into the spec.

## Task 2. One prover, and the grid deleted

**Files:** create `src/core/parameters/signs.rs`, `src/core/parameters/prover.rs`, `src/core/parameters/prover_tests.rs`; change `src/core/parameters/assume.rs`, `src/core/cad/feasible.rs` (return the point, not only yes).

**Produces**
- `signs::SignTable::new(store, &[&[Condition]]) -> Res<Option<SignTable>>`: the irreducible factors of all conditions, each condition as a signed product of them; an expression that is not a quotient of polynomials becomes a factor of its own with every sign possible.
- `signs::SignTable::contradiction(&self, …) -> Res<bool>`.
- `prover::Held { Never, At(Values), Unknown }` and `prover::can_hold(store, &[Condition], Domain) -> Res<Held>`: signs, then an exact example, then `feasible` under `CAD_CAP` units through `Ctx::capped`.
- `prover::implies(store, given: &[Condition], c: &Condition, Domain) -> Res<bool>`: `given` with the negation can never hold, and `given` with an undefined `c` can never hold.

**Steps**
- [x] Tests from the measured problems: the diode with nine letters; sums, squares and exponentials with 1 to 10 letters under one fixed limit; b/a > 0 is not implied by b > 0; a condition with a root gives `Unknown`, never `Never`.
- [x] The sign table and the prover, from the scratch copy's experiment.
- [x] `prune` and `tidy_conditions` ask the prover for conditions with several letters.
- [x] `verify_assumed_outcome`: every full case is impossible, or implies a kept case with the same set; a kept case implies the full case it came from, or no full case with another set can hold with it. The grid goes.
- [x] Measure ax² = b + c + … with a > 0 and 10 letters. If it does not finish under the limit, stop and ask the owner.

## Task 3. Proof of a list of cases

**Files:** create `src/core/parameters/cover_cases.rs` (coverage), `src/core/parameters/prove_case.rs` (one case), `src/core/parameters/surd.rs` (u + v·√R with rational functions), tests beside them; change `src/core/parameters/verify.rs`.

**Produces**
- `cover_cases::covers(store, &[Case], Domain) -> Res<Coverage>` with `Coverage { Proven, Gap(Values), Overlap(Values), Unknown }`.
- `prove_case::prove(store, &RelationProblem, &Case) -> Res<bool>`: degree 2 or less by 4a·p = (2ax + b)² − D, and one exponential or logarithm of the unknown.

**Steps**
- [x] Tests: the 43 case lists of the measurements are covered; the diode once e^(0·q/(kT)) is simplified; (a − 5)x = b, (a² − 2)x = b and (ac − 7)x = b with "no solution" turned into "all real numbers" are refused with exact values; one missing case gives `Gap` with exact values.
- [x] Coverage by the sign table; rows that signs or the prover exclude are left out.
- [x] The case proof: the leading coefficient's and the discriminant's sign from the case, every claimed end or point a root as an identity, the order of two ends, and each excluded value kept out or proven absent.
- [x] The fallback: one exact point inside each case from the prover, compared as today; no point gives `NotChecked`, and the message names the case.

## Task 4. Regions, one letter of any degree, and degree 3 and above (Part 5 of the spec)

**Files:** create `src/core/cad/boundaries.rs` and its tests; change `src/core/cad/verify.rs`, `src/core/parameters/verify.rs`.

**Produces:** `boundaries::prove(store, &RelationProblem, &SolutionSet) -> Res<Evidence>`: walks a decomposition in the answer's own order; every end and condition is a computed boundary in every cell, satisfies its polynomial identically, and is defined over the cell; one exact test per cell.

**Steps**
- [x] Measure the identity step first on the 13 problems of the measurements and the 17 of the benchmark. If the total is more than twice the trial's, stop and ask the owner.
- [x] Tests: the 232 changed answers are refused with exact values; an end that is right at the sample only (an added multiple of x − x₀) is refused; the right answers are `Proven`.
- [x] One letter with a polynomial problem goes through the same walk.

## Task 5. Systems (Part 4 of the spec)

**Files:** change `src/core/systems/verify_split.rs`, `verify.rs`, `verify_nonlinear.rs`, `positive.rs`; create `src/core/systems/real_points.rs`.

**Steps**
- [x] Tests: the nine correct systems of the handoff are accepted; y² = x²(x − 1) without (0, 0) and y² = (x − 5)²(x − 6) without (5, 0) are refused with the point.
- [x] "No real solution": the statement "there are real values that satisfy the system" decided by the decomposition, under a limit.
- [x] A piece satisfies each equation where its constraints hold.
- [x] Each dependent unknown's equation is a list of cases in the later unknowns, proven by Task 3 or Task 4.
- [x] `EXPECTED_TODAY` in `tests/planted.rs` is empty.

Built 2026-12-23 with Task 4's proof instead of two routes of its own (`cad/prove_region.rs` reads a system's pieces and points; no `real_points.rs`). The list `EXPECTED_TODAY` became the pinned table `tests/vectors/planted.tsv`, in which no wrong answer is proven.

## Task 5b. The common kinds (decision 7, Part 7 of the spec)

- [x] Closed forms put back exactly; repeating answers; families with one integer over ℂ; root sets over ℂ; constants over ℂ; rows that only exclude values.
- [x] Gemini's second review evaluated; its wrong answers are tests.
- [x] The owner agrees to the final list of changed records (2026-12-23: "approve, proof later like next gate if relevant and possible or later").

## Task 6. The page, the format, the Guide, and the close

**Files:** change `src/result.rs`, `src/result_read.rs`, `src/lib/result-contract/current/equation-schema.ts`, `src/types/calculator/canonical-result-equation.ts`, `src/lib/new-equation/verification.ts`, `src/app/new-equation/NewEquationAnswer.tsx`, `src/app/runtime/useNewEquationRuntime.ts`, their tests, the Guide's article on verification, `benchmarks/equation/`.

**Steps**
- [x] `tested` in the format, Rust and TypeScript, with tests that refuse it on a non-answer.
- [x] The four statuses and the 13 sentences, each checked against its checker.
- [x] The list of answers that change from Verified to Tested goes to the owner. **Stop until the owner agrees,** then re-record.
- [x] The several-letter problems join the benchmark (14, with answers derived by hand); the growth and letter-name tests run over it.
- [x] The Guide's article with examples run on the real engine; Playwright pictures of each status; the completion report and verification summary.
