# W3a implementation plan: letters in systems, constants beside letters, conditions as signs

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

Approved by the owner on 2026-12-24 (ExitPlanMode).

**Design:** `docs/architecture/equation/w3a-spec.md` (on `claude/w3-planning`, `faf78f5dc`). This plan builds it; the design says what and why.

## Context

The W3 measurement (204 problems) showed that quantifiers over polynomials are strong, but **letters are the gap**: 77 of 109 problems with letters are refused. The refusals come from:
- `systems/solve.rs:90`: "a nonlinear system with parameters";
- `parameters/specialize.rs:56`: constants (π, e, √2) beside letters;
- `cad/cases.rs:264`: bounds of degree ≥ 3;
- conditions that depend on the order of the letters.

The two experiments showed the existing decomposition answers most of these once they are routed to it: 20 of 25 refused systems, and all 26 hand rewrites.

The owner split W3 into four gates, letters first. W3a is the first, and must leave:
- systems with letters answered;
- constants beside letters answered;
- conditions written as signs of polynomials (numbered roots where signs cannot separate two cases);
- symmetric unknowns reduced to one polynomial;
- answers that never depend on the names of the letters.

**Owner's decisions for this plan (2026-12-24, in plan mode):**
1. **One pull request**, branch `claude/w3a`, pushed after each task. The freeze-test fix (`claude/freeze-test-fix`) rides it. The PR is opened only on the owner's word.
2. **New methods run only where today's routes refuse or stop.** This covers linear unknowns first, hidden linear equations, symmetric unknowns, conditions as signs and constants. A problem answered today keeps its answer.
   - The one exception is the ≤ 14 CAD-route problems with two or more letters, whose conditions change form (design decision 5).
   - Refusals that become answers are listed too.
   - Everything changed goes on one list for approval.
3. **(y+1)x = s, (x+1)y = s keeps today's 5 cases.** The design's §3 row is corrected to "unchanged", and the problem becomes a test that today's answer is kept. Shortening answered problems waits for W5.

**My calls, recorded:**
- **Conditions with one letter stay as they are.** Task 3 applies to two or more letters.
- **The document extension** (design §6) is approved as part of this plan.
- **The triangle problem is measured, not fixed.**

## Before Task 1: records and branch

- On `claude/w3-planning`:
  - record the approval and the three decisions above: `.memory/decisions.md`, `current-state.md`, the journal entry (Opus 5.5) and the spec's status line;
  - correct the §3 row and add "§5: new methods run only where today refuses";
  - push.
- Create `claude/w3a` from `claude/w3-planning` (it already holds `main` at `1089c5bfb` and `claude/freeze-test-fix`), so the design, its records and the freeze test's correction ride the PR.
- Open the gate's dossier `.memory/sessions/2026-12/2026-12-24/2026-12-24__w3a/` with `plan.md` (this plan) and a journal entry for the new branch.

## Task 1: systems with letters through the decomposition

**Files** (under `crates/rezanova-equation/src/core/`):
- `systems/solve.rs`: the refusal at :90 becomes a hand-off;
- `cad/cases.rs`: `decide_parameters_by_cad` (:242) and `join_opposites` (:137);
- `crates/rezanova-equation/src/result_read.rs`: the indexed root (:340);
- tests in `cad/suite_tests.rs` and `systems/tests.rs`.

**Steps:**
1. **Route.** A nonlinear system with letters that today hits the refusal at `systems/solve.rs:90` goes to `cad::cases::decide_parameters_by_cad`, with the letters as the outer variables. Only the refusal path changes, so answered systems keep their route (decision 2).
2. **`join_opposites`.** Each case's key is computed once and stored with the case; a join recomputes only the joined case's key. A test proves the ellipse and line (x²/a² + y²/b² = 1, y = mx + c) finishes within the work limit with a correct answer.
3. **Reader** (`result_read.rs`). An `IndexedBinder` outside a cell may name its coordinate's variable among several targets; `indexed_value` takes that variable. Test: xy = a, x² + y² = b gets "Verified exactly".
4. **Measure** the triangle problem (Yang–Xia T4): where the work goes, recorded in the dossier. No change to how work is charged.

**Tests:**
- the measurement's group of refused systems (exact expected answers): x + y = s, xy = p from §3, and xy = a, x² + y² = b;
- the 5 of 25 that Experiment 1 could not answer still refuse with their exact reason (nothing partial).

## Task 2: linear unknowns first, and symmetric unknowns

**Files:**
- new `core/systems/linear_unknowns.rs`: the branches g ≠ 0 / g = 0 ∧ h = 0, the order, the degree guard;
- new `core/systems/symmetric.rs`: detection, the elementary symmetric rewrite, the orderings;
- hooks in `systems/solve.rs` on the refusal path only.

**Reuse:**
- W2e's certified Gröbner basis (`systems/signature.rs`, `systems/cover.rs`) for the hidden linear equations;
- the existing polynomial types (`parameters/mpoly.rs`);
- the decomposition for what remains.

**Rules** (design §5, Task 2):
- **Substitution.**
  - A row of degree k is multiplied by g^k, or by g^(k+1) when k is odd and the row is an inequality.
  - Unknowns whose coefficient is a number come first, then those with letter-only coefficients (fewest factors, then lowest degree).
  - A substitution that raises another row's degree is left to the decomposition.
  - It is used under ∃ too; under ∀ it waits for W3c.
- **Symmetric blocks.**
  - Blocks of at most 4 unknowns, and only rows that are symmetric one by one.
  - Detection takes two checks: a transposition and a cycle.
  - The unknowns are the roots of T^k − e₁T^(k−1) + … ± e_k. Real roots are decided by root-counting polynomials. The answer lists the distinct orderings.
  - Under ∃ over the whole block, only the condition is kept.

**Tests:**
- the Vieta system gets exactly the §3 answer, with d = (ab − 9c)/(2(a² − 3b));
- ∃x∃y∃z with x + y + z = 0, x² + y² + z² = 1, xyz = a gives |a| ≤ √6/18;
- Gemini's problems 1, 2 and 9;
- planted mistakes, each caught: a linear branch without g ≠ 0, and a symmetric block with one row that is not symmetric (in `tests/planted.rs`);
- w2-sys-001 and (y+1)x = s keep today's answers byte for byte (decision 2).

## Task 3: conditions as signs, and values on more of the letters

**Files:**
- new `core/cad/conditions.rs`: grouping cells, SIMPLECAD dropping, the covering, the candidates, closure;
- `cad/cases.rs`: replaces the bound-per-letter path for two or more letters; the degree-≥ 3 refusal at :264 goes;
- new `core/cad/boundary_values.rs`: subresultants and Yun on boundaries, the fewest-vanishing-denominator choice;
- `parameters/same_cases.rs` / `tidy/cases.rs`: the join both ways (reuse EQUATION-TIDY2's comparison).

**The document extension** (design §6), all together:
- Rust: `ConditionKind` gains `RootBound { letter, polynomial, index, relation }` (`core/representation/relation.rs`), with its JSON writer and reader in `result_read.rs` and the checker proving it like a region's numbered-root end (`cad/prove_region.rs`).
- TypeScript:
  - `CONDITIONS` and the key check in `src/lib/result-contract/current/equation-schema.ts`;
  - the type in `src/types/calculator/canonical-result-equation.ts`;
  - the page's text for the new condition: "b > the largest root of 256b³ − 27a⁴ in b".
  - Documents without the new kind are unchanged.

**Rules** (design §5, Task 3):
- **Candidates, in this order:** the problem's polynomials in the letters alone; projection factors, lowest degree first; root-counting polynomials (Yang–Xia); a numbered root.
- **Closure:** a candidate outside the decomposition is added to it and the decomposition is refined. A cell cut short by early truth is divided further where a condition needs it.
- **Display:** a sign condition linear in one letter is written as a bound.
- **Joins** need equality both ways.

**Tests:**
- x³ + ax + b gets exactly the 4 cases in §3;
- x³ + bx + a gets the same, swapped;
- x⁵ + ax + b, and (x⁵ + a)/(x − m);
- ax + by = a, bx + ay = b is unchanged;
- T1–T3 and T5 get the papers' answers;
- the letter-name test in `tests/planted.rs` (`renamed`, :669) is extended to every benchmark problem with letters;
- planted mistakes: a sign condition used on a cell where it changes sign; a join that holds one way only.

## Task 4: constants beside letters

**Files:**
- `core/parameters/specialize.rs`: the refusal at :56 becomes a hand-off;
- `core/parameters/constants.rs`: the joint rational box, using its existing certified interval evaluation;
- `cad/cases.rs`: constants as the outermost letters;
- the checker re-locates the box.

**Rules:**
- **A transcendental constant** becomes the outermost letter.
- **The joint box** narrows until no projection polynomial can vanish on it, proved by certified intervals. A polynomial that vanishes at the constants means a stop at the work limit, with its reason; Schanuel's conjecture is never assumed.
- **Known identities** (ln 4 = 2 ln 2) are applied first.
- **An algebraic constant** becomes a letter with its equation and sign.
- **Constant-only factors** leave the conditions.
- **Real problems only.**

**Tests:**
- A = πr², for r, gets the §3 answer;
- (ln 4 − 2 ln 2)x = a keeps today's answer;
- a problem with π and e together;
- a constructed vanishing polynomial stops at the work limit with its reason;
- planted mistake: a constant replaced by its rational sample is caught.

## Task 5: benchmark, recorded answers, Guide, close

1. **Benchmark** (`benchmarks/equation/cases.jsonl`, `requests.jsonl`, `grades.tsv`):
   - W3a's cases with hand-derived answers, from groups A, C and E, T1–T5, and Gemini's problems 1, 2 and 9;
   - this list is for approval.
2. **Recorded answers** (`crates/rezanova-equation/tests/vectors/`):
   - measure the changed entries early: the ≤ 14 CAD-route problems (28 entries), the refusals that become answers among the 322 + 14, and nothing else (decision 2);
   - write the grouped list to the dossier and send it to the owner (SendUserFile);
   - re-record only after approval.
3. **Replays:** native at 64- and 32-bit digits, both WebAssembly builds, and the app's loader, with equal work totals except as listed.
4. **Guide:** `src/lib/guide/content/article-new-equation.ts` gets systems with letters, conditions as signs, constants beside letters and symmetric systems. Then the Guide's control census, source scan and stable section IDs.
5. **Records:**
   - the spec's status;
   - the roadmap row (`equation-phase2-roadmap.md`);
   - decisions, current state, journal, dossier evidence;
   - the PR body from `.github/pull_request_template.md`, opened only on the owner's word.

## Verification (per task, then all before the PR)

**Engine:**
- `cargo test -p rezanova-equation --lib` (64-bit digits) and the 32-bit-digit lane;
- the vectors lane with `-- --ignored --skip slow_`;
- `tests/planted.rs`, including the letter-name test.

**WebAssembly:**
- both builds (plain and SIMD) replay the vectors;
- the loader check through the app.

**App:**
- `node node_modules/@typescript/native/bin/tsc -b`, eslint, and vitest on the result-contract and Equation page files;
- Playwright `--project=chromium --trace off` on the Equation specs, and the freeze test with `CI=1`, against one preview server.

**Repository:**
- `npm run -s test:memory-protocol` before every commit;
- file sizes (1,300 lines), the dead-code check, the compartment gate, and the Guide checks.

**Never run:** the crusher cases, the parked slow runs, Notebook's or Integration's full suites, `npm run test:gate`. The full CI runs in the PR.

**End to end:** the §3 table's problems typed on the Equation page each show "Verified exactly" with the approved text.

## Risks that stop the build and come to the owner

- A need for the shared design of algebraic numbers (W3d).
- A changed recorded answer outside decision 2's scope.
- A work charge that points to a charging fault: recorded for the gate of the uncharged shifts.
