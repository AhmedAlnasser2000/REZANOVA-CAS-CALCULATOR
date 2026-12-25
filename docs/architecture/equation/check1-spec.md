# EQUATION-CHECK1: an honest checker

Date: 2026-12-23. Status: **approved by the owner on 2026-12-23; built and merged on 2026-12-24 (PR 157)** ([plan](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/plan.md)). It is the first of two Equation gates before W3 ([roadmap](equation-phase2-roadmap.md)).

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live

## 1. Why

The solver's answers were right in everything we tested. The steps around it are not:

| Fault | Example |
|---|---|
| Work is thrown away | x + 9y = 6z with 6x + y = 9/(xy): 99.99% of 9.16 billion units goes to one discarded attempt |
| The check runs out of memory | the diode equation, nine letters |
| "Verified exactly" over a case that was never tested | (a² − 2)x = b |
| Correct answers rejected | x² + y² = −1; y² = x²(x − 1) |
| A forgotten point would pass | y² = x²(x − 1) without (0, 0), shown with a planted bug |
| A wrong end would pass | x² + y² < 4 answered with x up to 1.999 instead of 2, shown with a planted bug |

The evidence is in the [evaluation of Gemini's review](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/review-evaluation.md) and, for the last row, in the [measurements](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/measurements.md) (§5).

**Goals**
- "Verified exactly" always means proven.
- A correct answer is never called wrong.
- The check never needs more memory because the problem has more letters.

**Not goals:** tidier answers, large answers (both EQUATION-TIDY2); answers the solver does not find today, such as x⁵ + ax + b = 0 (W3); phones; Integration.

## 2. The owner's decisions (2026-12-23)

1. **"Verified exactly" needs a proof.** Where every case only passed an exact test, the page says "Tested, not proven".
2. **"Not checked", with the exact reason,** where no method applies. "Verification failed" is kept for a concrete contradiction.
3. **The stored format gets one word:** `tested`, beside `independent` and `not-applicable`, in schema 7.
4. **What this gate can prove:** degree 2 with any number of letters, one exponential or logarithm of the unknown (the diode), and one-letter equations of any degree. **Added the same day,** after the owner's papers led to the last fault of §1: regions and inequalities in several unknowns, and degree 3 and above with several letters, wherever the solver answers them (Part 5).
5. **Order:** this gate, EQUATION-TIDY2, GUIDE-LINKS1, then W3.
6. **Standing:** fixes are general; partial results are never shown; a stop shows its exact reason.
7. **The common kinds are proven before anything is re-recorded** (added after Part 5, from the list of recorded answers that would change): of 1,777 different answered problems, 427 would say "Tested, not proven", among them sin x = 1/2, eˣ = −3 over ℂ, ln(x − 1) = 4 and x⁵ + ax + 1 = 0 over ℂ ([list](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/changed-records.md)). Repeating answers over ℝ, families over ℂ, all roots of a polynomial with letters over ℂ, and closed forms get proofs in this gate (Part 7). The owner then sees the final list.

## 3. The four statuses

| Status | When | On the page |
|---|---|---|
| Verified | every case is proven, and together they cover every value | ✓ Verified exactly |
| Tested | every case passed an exact test at one or more points inside it; at least one has no proof | Tested, not proven |
| Not checked | no method applies, or the check stopped | Not checked, with the reason |
| Failed | exact values where the answer and the problem disagree | Verification failed, with those values |

**What counts as a proof.** Two things must be shown by exact steps: every claimed solution is one, and none is missing. The engine's checkers do this in three ways today:

| Way | Where | Status |
|---|---|---|
| A proof of its own | finite and linear systems, certified numeric roots, splits of systems | Verified |
| An exact method that covers every value runs again, and every point is put back into the problem | one unknown without letters | Verified. It uses the solver's own code, see §8 |
| Exact tests at chosen points only | several letters, regions, families of solutions, free unknowns, exponentials in systems | Tested, unless Parts 2 to 5 prove it |

The table for each of the 15 checker files, and the sorted messages, are in §11.

**Every rejection message in the checker** is sorted into "contradiction" or "no method". A message may stay under "Failed" only if it comes with exact values, or from a broken certificate of our own; the second kind is named as an internal fault. The engine has 233 messages with the failure code today; part of them are outside the checker and stay.

**The sentence under the headline** says what was done. Today's "Each case was checked exactly at parameter values covering every case" is false for some answers. All 13 sentences are checked against the code that produces them.

## 4. Approaches considered

- **A. Prove with the tools we have, cheapest first (chosen).** General, needs no new theory, and it is already measured (§5).
- **B. The solver writes a full proof and a small checker confirms it.** The better design in the long run. It touches every solver route, so it belongs to W3, which already lists certificates. This gate prepares it: each proof step here is small enough to become such a certificate.
- **C. Better test points only.** Quick, and it would remove the crash, but it proves nothing, so "Verified" would still be too strong.

## 5. What the measurements show

Scratch copy of the engine, native build, single runs.

| Question | Result |
|---|---|
| Can proofs replace the memory-hungry grid? | Yes in all 30 problems with assumptions that finished: the diode, seven more physics formulas, and sums of 4 to 12 letters among them. The diode's whole run takes 1.1 s; today its check dies at 1 GiB |
| Which method did the work? | Signs of factors in almost every step; the heavy method (CAD) was needed in one problem |
| Can we prove that the cases cover every value? | Yes for 42 of 43 case lists, with 3 to 81 rows of signs. The diode's list fails only because it holds an unsimplified e^(0·q/(kT)) |
| Does stopping the wasted attempt early change answers? | No, on 50 small systems; 10 of them took over 1 s before, none over 0.2 s after |
| Are ends of regions and of cases really checked? | Not today. One end, point or condition was moved by 1/1000 in 13 problems with several unknowns or letters: 134 of 232 changed answers passed, in 11 of the 13 problems |
| Does Part 5 close that? | Yes in the trial: all 232 were caught, and all 13 right answers and the benchmark's 17 problems of this kind were accepted. It costs 11% to 40% of a benchmark run's work (at most 0.03 s in all) and 71% for ax³ + bx + c = 0 with three letters (0.34 s in all) |

**One kind did not finish:** ax² = b + c + … with a > 0 and 10 letters ran past 60 s, and I did not run it with 12. There the *solver* is slow, because it asks CAD about many letters while applying a > 0. Part 2 treats it.

Inputs and results are in the [measurements](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/measurements.md).

## 6. The work, in six parts

### Part 1. The better route first
The old route tries the unknowns in a fixed order. When its equation contains an irreducible factor of odd degree 3 or more that is not of the form c·(y + s)ⁿ + r, the route is certain to refuse at the end. It will now refuse before the work. The general route, which already picks its free unknown by degree, then runs.
- **Done when:** the six ways of naming the letters of the 46-second system all finish within the same small work limit, and no recorded answer changes.

### Part 2. One prover, cheapest method first
"Can these conditions hold together?" is answered by, in order:
1. **Signs.** Factor every condition; find which signs each letter and factor can have; if no combination fits, they cannot hold together.
2. **An exact example.** Look for exact values that satisfy all conditions, in a fixed order. One is enough for "yes".
3. **CAD,** as today, under its own work limit.
4. Otherwise "cannot decide".

The solver uses it when applying assumptions; the checker uses it to compare the full and the shortened answer. The grid is deleted. **Built 2026-12-23:** `core/parameters/signs.rs` and `prover.rs`. Each expression is factored once per run, and an example first solves an equation for a letter that has no condition of its own; without these two, ax² = b + c + … with 10 letters and only a > 0 took ten times the work.
- **What the checker proves:** each full case is impossible under the assumptions, or implies a shortened case with the same solutions; and cases with different solutions never hold together. A condition that could be undefined must also be proven defined.
- **In reserve:** three more cheap rules from Dolzmann and Sturm (1997): two factors that differ by a constant have a known order (a − 2 > a − 5); a sum of terms of one sign is zero only if each term is; and other conditions may be reduced by the case's own equations. None of the measured problems needs them, eight with related conditions included. A rule is added only with a problem that needs it.
- **Done when:** the diode is verified in the browser, and sums and squares with 1 to 10 letters finish under one fixed limit of work and memory.

### Part 3. Proof of a full list of cases
1. **Coverage:** the sign table shows that every combination of signs falls in a case.
2. **Each case,** for the shapes in decision 4:
   - **degree 2 or less:** by the identity 4a(ax² + bx + c) = (2ax + b)² − (b² − 4ac), with the signs of a and of b² − 4ac fixed by the case;
   - **one exponential or logarithm:** e^(αx+β) takes every positive value exactly once when α ≠ 0, and the same for the logarithm;
   - **one letter, any degree:** the checker finds the critical values of the letter itself: where the leading coefficient, the discriminant or an excluded denominator is zero, and where two of the equation's factors share a root. Between two of them the number of real roots cannot change and no root crosses another (Lazard and Rouillier 2007, Proposition 6), so one exact test in each gap and at each critical value is a proof. The critical values themselves are always tested; that theorem says nothing about them.
3. **Otherwise** each case gets at least one exact point inside it, found by the prover, and the status is "Tested". If a case has no known point, the status is "Not checked" and names the case.
- **Done when:** the planted bugs of the evaluation are caught, with exact values in the message.

**Built 2026-12-23** (`core/parameters/cover_cases.rs`, `prove_case.rs`, `surd.rs`):
- **Coverage.** Every combination of the factors' signs must fall in a case; one that falls in none, or in two with different sets, goes to the prover. If it can happen, its exact values are the contradiction.
- **Degree 2 or less** is proven by the sum and the product of the claimed solutions (e + f = −b/a, e·f = c/a), which is the identity above in another form. Excluded denominators, inequalities, and ends that meet inside a case are covered, over ℝ and, for equations, over ℂ.
- **A sign the case leaves open** ("c ≥ 0") splits the case into its signs for the proof only.
- **The prover learned three things** the cases needed: it names roots, exponentials and logarithms by letters of their own with what is known of them (r² = a, r ≥ 0); it uses an equation that gives a letter outright (c = 1); and over ℂ it decides "never" by writing 1 as a combination of the conditions, with the combination checked.
- **Not proven here, so "Tested":** √(ax + b) = c, |x − a| = b, sin x = a and exponential inequalities with letters. One letter of any degree is built with Part 5, which finds the same critical values.
- **One change in what is asked for:** a case that no example reaches is now "Not checked" and named. Before, it was skipped in silence.

### Part 4. Systems
1. **"No solution" beside infinitely many complex ones:** CAD decides the statement "there exist real values that satisfy the system". It answered false for all seven different systems of the handoff in at most 0.04 s.
2. **Pieces with constraints:** a piece must satisfy the equations where its constraints hold, not everywhere.
3. **Forgotten points:** each unknown of a piece is solved from one equation with the later unknowns as letters. That is a list of cases, so Part 3 proves it, including that nothing is missing.
- **Done when:** the nine correct systems are accepted, and y² = x²(x − 1) without (0, 0) is refused.

**Built 2026-12-23** (`core/cad/prove_region.rs`, `core/systems/verify.rs`, `verify_split.rs`, `verify_nonlinear.rs`), after Part 5 and with its proof, which replaces step 1's statement and step 3's lists of cases:
- **One proof for the whole answer.** The pieces and points of a system over ℝ are read in an order in which every unknown is given by the ones before it (up to five unknowns, every order tried). The rows are decomposed in that order, and every cell is tested as in Part 5. "No solution" is the answer without pieces. So a forgotten point, a wrong piece and a wrong "No solution" are refused with their values.
- **Single points need no polynomials.** A point changes the answer at one cell only, so its coordinates are compared with the boundaries over it. With its polynomials in the decomposition, x² + y² = 1 with xy + yz + zx = 11 passed 3 billion units without an end; now its proof takes 5.7 million (0.1 s). A single point where the rows are false is refused directly.
- **Pieces with constraints** satisfy the equations where the constraints hold. Where that is not shown, the message is "Not checked", and a failure needs a point.
- **"A finite answer for an infinite system"** is a failure over ℂ only. Over ℝ it says that this method does not apply.
- **Not proven, and so "Tested":** more than five unknowns with infinitely many solutions; pieces that need different orders; a proof that reaches 40 million units; answers with infinitely many solutions over ℂ.
- **Measured:** the right answers of the 12 systems added to the list (`system-…`), of the 3 in the benchmark (`adv-system-…`) and of the nine that used to be called wrong are proven. Over 356 problems and 4,000 changed answers, 3,868 are refused, 104 say the same as the right answer, 20 stop at the test's limit and 8 are "Tested" (the 8 of Part 5). No wrong answer is proven. The table is pinned in `tests/vectors/planted.tsv`, and the test runs in the vectors lane.

### Part 5. Regions, and degree 3 and above with several letters
Today a second decomposition, in another order of the letters, samples the answer once per cell. The ends that the *answer* claims are not among its boundaries, so an end that is slightly wrong falls between two samples.

The checker will also walk the cells in the answer's own order:
1. **Every end is a boundary.** In each cell, each end and each condition of the answer must land exactly on a boundary that the checker computed from the problem.
2. **All along the cell, not only at its sample.** The end satisfies the boundary's polynomial identically, and it is defined and continuous over the cell. Boundaries never meet inside a cell, so the end stays on the same one.
3. **One exact test per cell** then proves the whole cell, because neither the problem nor the answer changes inside it.

The second decomposition stays as independent evidence. If step 2 cannot be decided, the status is "Tested".
- **Measured so far:** steps 1 and 3. Step 2 is built and measured first; if it costs much more than the trial, I come back to you.
- **Done when:** every shifted end, point and condition is refused with exact values, over the whole benchmark.

**Built 2026-12-23** (`core/cad/answer_polys.rs`, `prove_region.rs`), with a stronger form of steps 1 and 2:
- **The answer's own polynomials join the decomposition.** Each end, coordinate, condition, divisor and even radicand of the answer is a root of a polynomial, found by eliminating its roots. A decomposition that holds these polynomials too has cells on which nothing changes, neither in the rows nor in the answer. So one exact test per cell is a proof, and no separate check along the cell is needed.
- **Cheap when the answer is right.** The rows are decomposed alone first. If that already holds the answer's polynomials, which is the usual case, the proof is complete. Only otherwise are they decomposed together.
- **Not proven:** an end whose polynomial vanishes over a whole cell; more than three parameters on the parameters' route; a proof that reaches 40 million units. The answer is then "Tested".
- **Products** with several letters are proven factor by factor (Part 3), without multiplying them out.
- **Cost:** x³ + ax + b = 0 takes 345,000 extra units (the trial took 1,383,000) and x³ + ax² + bx + c = 0 about 3 million. Over all recorded answers the total work is 0.13% above the old pin.
- **Measured over 356 problems and 4,000 changed answers:** 3,873 refused, 99 the same answer in another form, 20 stopped at the test's limit, and 8 "Tested". The 8 are x³ + ax² + bx + c = 0 with one condition moved, where the proof reaches its limit. No wrong answer is proven.

### Part 6. The page, the format and the Guide
- `tested` in the result format, in Rust and TypeScript, with its test records.
- The four statuses and their sentences on the page; exact values shown for a failure.
- **Built:** the page reads the engine's own verdict (`check` in the response), never the text of an error. Each kind of answer has two sentences, one for "Verified exactly" and one for "Tested, not proven" (`src/lib/new-equation/verification.ts`). They are tested on the real engine, one problem per kind. A failure without values says that the fault may also be in the check itself.
- The Guide's article on verification, with worked examples run on the real engine.
- Playwright pictures of each status at desktop size, and the usual narrow check.

### Part 7. The common kinds (decision 7)

**Built 2026-12-23,** before the records change. Of 1,777 different recorded problems with an answer, 427 would have said "Tested, not proven"; now 82 do.

- **Closed forms** (`core/representation/closed_zero.rs`). A value put back into its row is shown to be exactly zero by the engine's own identities, and by rules for logarithms, Lambert W, powers such as 10^(ln 7/ln 10), absolute values, and sines of inverse functions. One-sided: when no rule applies, it says nothing.
- **Repeating answers over ℝ, and families with one integer over ℂ** (`core/periodic/repeats.rs`). When every row repeats after m steps of the family, the members k = 0, …, m − 1 are all of them, and each is put back exactly. That none is missing rests on the exact method running again, as for one unknown without letters.
- **Every root of a polynomial with letters, over ℂ** (`core/parameters/prove_roots.rs`). The equation is divided by each claimed polynomial and value. The proof is complete when a constant is left that is not zero in the case, and no claimed zero is an excluded one.
- **Rows that only exclude values,** such as a − c ≠ 0 (`core/systems/verify_unequal.rs`): the rows and the conditions have the same irreducible factors.
- **Constants over ℂ,** such as x = e − 1: put back exactly.

**What stays "Tested":** functions inside functions, letters under a root or a sine, a repeating answer without one value, roots given by digits, and letters over ℂ with roots in the conditions ([list](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/changed-records.md)).

**The second outside review** ([evaluation](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/review-evaluation-2.md)) tried to get wrong answers past the check. None passes. Its first example uncovered a fault in the elimination of roots inside roots, now fixed; its growth example led to a search that stops when a case is settled. All its examples are tests (`core/review_tests.rs`).

**Checked:** 467 unit tests; over 356 problems and 4,000 changed answers no wrong answer is proven, and 351 right answers are proven (320 before). With the 14 new benchmark problems: 370 problems, 4,644 changed answers, 365 proven.

## 7. Tests that keep it fixed

- **Growth:** every kind of check with 1 to 10 letters under a fixed limit.
- **Right answers never called wrong:** the nine systems, Gemini's five solvable tests, and the whole benchmark.
- **Wrong answers never verified:** one case, condition, point or sign changed in a right answer, over the benchmark; the planted solver bugs; and every end, point and condition of every benchmark answer moved by 1/1000 in both directions.
- **Letter names:** each benchmark system, and each problem with two letters or more, is solved again with its letters reversed and moved on by one, within the same limit and as strongly proven (`letter_names_do_not_change_an_answer`). Two problems outside the benchmark are refused when reversed: x³ + ax + b = 0 is answered and x³ + bx + a = 0 is not, because a case bounded by a root of degree 3 in the earlier letters has no written form. A limit of the solver, not of the check; for W3.
- **Benchmark:** 14 problems with several letters join it (`letters-001` to `letters-014`: 13 small ones and the nine-letter diode), since only 6 of its 278 ordinary problems have several letters. Their answers were derived by hand first, and the engine's agree at every small value of the letters. All 14 are proven, and none of their changed answers is. Graded by the owner on 2026-12-24: 6 pass, 8 weaker form.

## 8. Risks

| Risk | What we do |
|---|---|
| Solver and checker share one prover, so one bug could mislead both | The checker recomputes the sign table itself and re-evaluates every example point. For CAD it uses another order of the letters |
| Some answers change from "Verified" to "Tested" | Expected and honest. You get the full list before the records change |
| For one unknown without letters, the check runs the solver's own exact method again, so one bug could pass twice | Every point is also put back into the problem. A second way of counting roots is noted for W3 |
| Part 5 trusts our own decomposition | The second decomposition in another order stays beside it |
| Part 5 is measured on small problems; the heavier decomposition problems were not run | It has its own work limit. Running out gives "Tested", never a crash |
| CAD is slow with many letters | It runs last and under its own limit. Running out gives "Tested" or "Not checked", never a crash |
| The solver stays slow at 10 letters | Measured first in Part 2. If signs and examples do not fix it, I come back to you before going on |

## 9. After approval

A written plan with the exact files, tests and steps goes to the dossier. The build follows in the six parts above, pushed after each one. No pull request until the owner asks.

## 10. What the owner's papers changed

Six papers arrived on 2026-12-23; what each gives is in the [source list](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/sources.md).

- **This gate:** Part 5 is new. Part 3 names the critical values exactly. Part 2 has three rules in reserve.
- **W3:** how to join the proofs of single cases into one (Eifler's thesis), cases that cover everything by construction (Kapur, Sun, Wang), and cubics with several letters without radicals (Weispfenning 1994).
- **EQUATION-TIDY2:** the rules for merging and shortening conditions (Dolzmann, Sturm).

## 11. What each checker shows today

After Part 5 of the plan. "Proven" and "tested" are what an accepted answer carries. The table is the code's own: `core/evidence.rs` and the end of each checker.

| Checker | For | Accepting means |
|---|---|---|
| `decision/verify.rs` | one unknown without letters | proven: the exact method covers every value and runs again; every point is put back |
| `cad/verify.rs` | regions, several unknowns with inequalities, degree 3 and above with several letters | proven by `cad/prove_region.rs` (Part 5) or tested; a statement that is true or false: proven, two decompositions decide it for every value |
| `logic/decide.rs` | rows joined by ∧, ∨, ¬ | as good as the weakest of its parts |
| `systems/verify.rs` | systems | linear with a full or contradictory rank, and polynomial with finitely many solutions: proven; certified numeric points with a proven cover: proven; over ℝ every other answer is proven cell by cell (Part 4) where that proof is reached, and otherwise tested |
| `systems/verify_zero_dim.rs` | points of a finite system | a step of the proof above |
| `systems/verify_nonlinear.rs` | finite and infinite polynomial systems | the count of solutions is a step of the proof above; the samples of an infinite answer are tests |
| `systems/verify_split.rs` | a system split into pieces | the split is proven; the pieces are proven by `cad/prove_region.rs` (Part 4) or tested |
| `parameters/verify.rs` | one unknown with letters | proven (Parts 3, 5 and 7) or tested |
| `parameters/constants.rs` | π, e, ln 2 … in the coefficients | proven when every closed form is put back exactly; otherwise tested |
| `parameters/assume.rs` | assumptions | proven: the shortened answer equals the full one wherever the assumptions hold (Part 2). The whole answer is as good as the full answer's own cases |
| `periodic/complex_verify.rs` | closed forms over ℂ | proven for finitely many points, each decided exactly, and for a family with one integer whose rows repeat (Part 7); other families tested at a few members |
| `generators/verify.rs` | exp, ln, sin, roots, absolute values … | proven for points, intervals and answers that repeat on the whole line, when every point is put back exactly (Part 7); other families tested at a few members |
| `real_restriction.rs` | the constant i in Real mode | as good as the complex answer it comes from |
| `numeric/cover.rs` | certified numeric roots of one equation | proven when the cover shows that nothing is missing; otherwise tested |
| `numeric/cover_box.rs` | certified numeric points of a system | a step of the proof above |

**"No method"** (43 places, shown as "Not checked" with the reason). Every other message in these files names a contradiction or a broken certificate of our own.

| Checker | Messages |
|---|---|
| `decision/verify.rs` | leaf is not decidable by this slice |
| `cad/verify.rs` | a row could not be evaluated exactly at a sample; a quantifier in a decomposition answer; a decomposition answer is never this kind of set; a cell end did not evaluate exactly; a point of a decomposition answer is not exact; the problem is not polynomial; a sample statement is not polynomial |
| `logic/decide.rs` | a disjunct is not decided |
| `systems/verify.rs` | the problem has no polynomial atoms; an atom is not exactly evaluable at a point; unexpected set for a system |
| `systems/verify_nonlinear.rs` | the system is too wide for the recipe; an exponent overflows; expected a finite set; a value with a certified numeric root is not decided exactly; a value has no zero test; unexpected set for a system with kernels; unexpected piece; pieces share no free target; a sample is not decidable |
| `systems/verify_split.rs` | the verifier cannot write the decomposed answer's parts; a decomposed answer has one case |
| `parameters/verify.rs` | a sample is not decidable; a case is never sampled; a condition is not evaluable at a sample |
| `parameters/constants.rs` | a value cannot be enclosed; unexpected set kind |
| `periodic/complex_verify.rs` | unexpected set kind over ℂ; leaf is not decidable by this slice |
| `generators/verify.rs` | leaf is not decidable by this slice; leaf atoms are not decidable; a periodic set for a relation without a matching period |
| `real_restriction.rs` | the complex problem is not decided; the real members cannot be separated |
| `numeric/cover.rs` | a range bound is not a real number |
| `numeric/cover_box.rs` | the system has no derivative here; an exact claimed solution is not isolated by the Krawczyk test; the search box is unbounded; an unclaimed solution may lie on a range boundary; the cover cannot exclude a part of the box (a tangent solution) |
