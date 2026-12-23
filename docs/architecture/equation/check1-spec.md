# EQUATION-CHECK1: an honest checker

Date: 2026-12-23. Status: **design, waiting for the owner's approval. No engine or page code is written yet.** It is the first of two Equation gates before W3 ([roadmap](equation-phase2-roadmap.md)).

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

The evidence is in the [evaluation of Gemini's review](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/review-evaluation.md).

**Goals**
- "Verified exactly" always means proven.
- A correct answer is never called wrong.
- The check never needs more memory because the problem has more letters.

**Not goals:** tidier answers, large answers (both EQUATION-TIDY2); proofs for degree 3 and above with several letters (W3); phones; Integration.

## 2. The owner's decisions (2026-12-23)

1. **"Verified exactly" needs a proof.** Where every case only passed an exact test, the page says "Tested, not proven".
2. **"Not checked", with the exact reason,** where no method applies. "Verification failed" is kept for a concrete contradiction.
3. **The stored format gets one word:** `tested`, beside `independent` and `not-applicable`, in schema 7.
4. **What this gate can prove:** degree 2 with any number of letters, one exponential or logarithm of the unknown (the diode), and one-letter equations of any degree.
5. **Order:** this gate, EQUATION-TIDY2, GUIDE-LINKS1, then W3.
6. **Standing:** fixes are general; partial results are never shown; a stop shows its exact reason.

## 3. The four statuses

| Status | When | On the page |
|---|---|---|
| Verified | every case is proven, and together they cover every value | ✓ Verified exactly |
| Tested | every case passed an exact test at one or more points inside it; at least one has no proof | Tested, not proven |
| Not checked | no method applies, or the check stopped | Not checked, with the reason |
| Failed | exact values where the answer and the problem disagree | Verification failed, with those values |

**Every rejection message in the checker** is sorted into "contradiction" or "no method". The sorted list becomes part of this document. A message may stay under "Failed" only if it comes with exact values, or from a broken certificate of our own; the second kind is named as an internal fault. The engine has 233 messages with the failure code today; part of them are outside the checker and stay.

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

**One kind did not finish:** ax² = b + c + … with a > 0 and 10 letters ran past 60 s, and I did not run it with 12. There the *solver* is slow, because it asks CAD about many letters while applying a > 0. Part 2 treats it.

Inputs and results are in the [measurements](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/measurements.md).

## 6. The work, in five parts

### Part 1. The better route first
The old route tries the unknowns in a fixed order. When its equation contains an irreducible factor of odd degree 3 or more that is not of the form c·yⁿ + r, the route is certain to refuse at the end. It will now refuse before the work. The general route, which already picks its free unknown by degree, then runs.
- **Done when:** the six ways of naming the letters of the 46-second system all finish within the same small work limit, and no recorded answer changes.

### Part 2. One prover, cheapest method first
"Can these conditions hold together?" is answered by, in order:
1. **Signs.** Factor every condition; find which signs each letter and factor can have; if no combination fits, they cannot hold together.
2. **An exact example.** Look for exact values that satisfy all conditions, in a fixed order. One is enough for "yes".
3. **CAD,** as today, under its own work limit.
4. Otherwise "cannot decide".

The solver uses it when applying assumptions; the checker uses it to compare the full and the shortened answer. The grid is deleted.
- **What the checker proves:** each full case is impossible under the assumptions, or implies a shortened case with the same solutions; and cases with different solutions never hold together. A condition that could be undefined must also be proven defined.
- **Done when:** the diode is verified in the browser, and sums and squares with 1 to 10 letters finish under one fixed limit of work and memory.

### Part 3. Proof of a full list of cases
1. **Coverage:** the sign table shows that every combination of signs falls in a case.
2. **Each case,** for the shapes in decision 4:
   - **degree 2 or less:** by the identity 4a(ax² + bx + c) = (2ax + b)² − (b² − 4ac), with the signs of a and of b² − 4ac fixed by the case;
   - **one exponential or logarithm:** e^(αx+β) takes every positive value exactly once when α ≠ 0, and the same for the logarithm;
   - **one letter, any degree:** the checker finds the critical values of the letter itself. Between two of them the number of real roots cannot change, so one exact test in each gap and at each critical value is a proof.
3. **Otherwise** each case gets at least one exact point inside it, found by the prover, and the status is "Tested". If a case has no known point, the status is "Not checked" and names the case.
- **Done when:** the planted bugs of the evaluation are caught, with exact values in the message.

### Part 4. Systems
1. **"No solution" beside infinitely many complex ones:** CAD decides the statement "there exist real values that satisfy the system". It answered false for all seven different systems of the handoff in at most 0.04 s.
2. **Pieces with constraints:** a piece must satisfy the equations where its constraints hold, not everywhere.
3. **Forgotten points:** each unknown of a piece is solved from one equation with the later unknowns as letters. That is a list of cases, so Part 3 proves it, including that nothing is missing.
- **Done when:** the nine correct systems are accepted, and y² = x²(x − 1) without (0, 0) is refused.

### Part 5. The page, the format and the Guide
- `tested` in the result format, in Rust and TypeScript, with its test records.
- The four statuses and their sentences on the page; exact values shown for a failure.
- The Guide's article on verification, with worked examples run on the real engine.
- Playwright pictures of each status at desktop size, and the usual narrow check.

## 7. Tests that keep it fixed

- **Growth:** every kind of check with 1 to 10 letters under a fixed limit.
- **Right answers never called wrong:** the nine systems, Gemini's five solvable tests, and the whole benchmark.
- **Wrong answers never verified:** one case, condition, point or sign changed in a right answer, over the benchmark; and the planted solver bugs.
- **Letter names:** each benchmark system with its letters renamed gives the same answer within the same limit.
- **Benchmark:** the 13 small problems with several letters join it, since only 6 of its 278 ordinary problems have several letters.

## 8. Risks

| Risk | What we do |
|---|---|
| Solver and checker share one prover, so one bug could mislead both | The checker recomputes the sign table itself and re-evaluates every example point. For CAD it uses another order of the letters |
| Some answers change from "Verified" to "Tested" | Expected and honest. You get the full list before the records change |
| CAD is slow with many letters | It runs last and under its own limit. Running out gives "Tested" or "Not checked", never a crash |
| The solver stays slow at 10 letters | Measured first in Part 2. If signs and examples do not fix it, I come back to you before going on |

## 9. After approval

A written plan with the exact files, tests and steps goes to the dossier. The build follows in the five parts above, pushed after each one. No pull request until the owner asks.
