# W3a: letters in systems, constants beside letters, and conditions as signs

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24 (decisions 9 to 11 below); finished on `claude/w3a` on 2026-12-26, with `main` (`8563254c1`) brought in and everything replayed (decision 38); its pull request waits for the owner's merge.** The results are in the dossier's `completion-report.md`. The implementation plan is `plan.md` in `.memory/sessions/2026-12/2026-12-24/2026-12-24__w3a/`.

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Why

Today's solver answers quantifiers over polynomials well, but refuses most everyday problems with letters (measured on 204 problems, [measurement](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__w3-planning/measurement.md)):

| Problem | Today |
|---|---|
| x + y = s, xy = p | refused: "a nonlinear system with parameters" |
| x² + y² = r², y = mx + c | refused |
| v = u + gt, s = ut + gt²/2, for u and t | refused |
| x + y + z = a, xy + yz + zx = b, xyz = c | stops at the work limit after 105 s |
| x³ + bx + a = 0 | refused, although x³ + ax + b = 0 is answered |
| A = πr², for r | refused: "transcendental constants … together with parameters" |
| x³ + ax + b = 0 | answered, in 6 cases with radical bounds where 4 cases with signs are enough |

Of 32 systems with letters, 5 are answered. Of 16 problems with π or √2 beside letters, 1 is answered.

**Goals**
- Systems with letters are answered completely, every boundary case included.
- Constants such as π, e and √2 can stand beside letters.
- The names of the letters never decide whether a problem is answered.
- Conditions with two or more letters are signs of polynomials, as textbooks write them.
- Every answer keeps the checker's four statuses, and the new answers are proven ("Verified exactly") wherever today's proofs reach.

**Not goals:** letters inside roots, logarithms, absolute values, exponentials and sines (W3b); quantifiers with ⇒ and the faster quantifier methods (W3c); certificates written by the solver (W3d); letters over ℂ (W4); the conditions of problems with one letter, which stay as they are.

## 2. The owner's decisions (2026-12-24)

1. **W3 has four gates, letters first:** W3a systems with letters, W3b letters inside functions, W3c quantifiers, W3d proofs and groundwork.
2. **W3a holds systems, constants and letter names.** The names of the letters must not decide an answer. The recorded answers this changes are approved from a list.
3. **Gemini's order is not taken.** Its five gaps in the plan's wording are fixed here and in W3b ([evaluation](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__w3-planning/review-evaluation.md)).
4. **W3a also reduces symmetric unknowns** to one polynomial.
5. **Conditions: signs, else numbered roots.** Signs of the problem's own polynomials and of its root-counting polynomials; where they cannot separate two cases, a numbered root as a bound.
6. **The freeze test's correction** (`claude/freeze-test-fix`) travels in W3a's pull request.
7. **An outside review for each later gate** (W3b, W3c, W3d); the general handoff covered W3a.
8. **Standing:** fixes are general; nothing partial is shown; a stop shows its exact reason; no heuristic decides an answer; recorded answers change only after the owner has seen the list.
9. **One pull request** (in plan mode, "One PR (Recommended)"), pushed after each task.
10. **The new methods run only where today's routes refuse or stop** ("Only where refused (Recommended)"). A problem answered today keeps its answer, except the conditions of at most 14 problems with two or more letters (decision 5). Not chosen: running them everywhere they help, with a longer list.
11. **(y + 1)x = s, (x + 1)y = s keeps today's 5 cases** ("Keep 5 cases (Recommended)"). Shortening problems answered today waits for W5.

**Added on 2026-12-25, during the build:**

12. **The answer document's extension (§6) is built now** ("Build it now"), with the owner's choices: a **new condition kind** ("New condition kind (Recommended)": letter, relation, index and polynomial; old documents unchanged); used **only where signs fail** ("Only where signs fail (Recommended)"); written **"If b > r₁:"** with the line "r₁: the largest real root of … = 0" under the answer ("b > r₁, root listed (Recommended)"); and tested **both ways** ("Both options possible?"): with real problems that need it, and with built documents (written, read back and proven, planted wrong bounds refused, and a test-only switch that forces it on x³ + ax + b).
13. **Hidden linear equations from a certified Gröbner basis are built now** ("Build it now"), on the refusal path only.
14. **The outer-power step keeps today's bounds** ("Keep refusal (Recommended)"): u(x)ⁿ = b pairs the cases of u = w with those of u = −w without removing pairs that contradict each other, so with sign conditions on two letters ((z⁴ + z + 1)/(z − m))² = b took 54 s and its check stopped at the work limit. Its inner problems keep today's bounds, and that problem keeps its typed refusal; pairing with pruning is left for a later gate.
15. **Stored forms without clutter** (owner, 2026-12-25): every condition W3a writes is multiplied out, with no −(…) around a sum and no extra parentheses; the shared tidy step that put a case's own equations into its other conditions is fixed the same way ("Take the fix (Recommended)"), which flips how 7 answered problems store one equation (0 = X → X = 0) with their text unchanged.
16. **A proof may take 150 million units of work** (was 40 million; "Raise to 150M (Recommended)"). The four cases of x³ − ax² + bx − 1, answered by the root-counting polynomials where today's bounds refuse, are then proven (they take between 80 and 150 million); z⁴ + z + 1 = b⁴ and Vieta's system stay tested. A check that fails runs up to about 4× longer before it stops. Not chosen: 400 million (also proves z⁴ + z + 1 = b⁴, a recorded answer, with a failed check up to 10× longer: Vieta's took about 25 s) and keeping 40 million.

**Added on 2026-12-25, after Gemini's review of the progress handoff** (`w3a-progress-handoff.md`; evaluation in the dossier's `review-evaluation.md`):

17. **The order of the letters comes from the polynomials, not the names** ("2. Checker + new problems (Recommended)"): the checker always, and the solver on the problems W3a newly answers (refused before). Answers given before W3a keep their recorded form (decision 10). Not chosen: the checker only (the reversed x³ + ax² + bx + c would keep 5 cases instead of 4), and every route (many recorded answers would change shape). Whatever rule ranks the orders, a tie must not be broken by the names: an equal exponent signature does not make two letters interchangeable (a²b + c²).
    - As built (2026-12-25, `cad/letter_order.rs`): with two to four letters, every order (at most 24) is ranked by the projection over all levels it starts from: the least sum of total degrees (sotd), then the fewest polynomials, then the least sum of each polynomial's degree in its level's own variable, then the problem with each letter replaced by its place (never a name). More letters keep the given order. The solver reorders on the system and symmetric routes, and on the one-unknown route only where today's walk refuses; where the best order refuses, the next orders are tried in rank within 500 million units together (decision 21). The checker ranks with the answer's polynomials beside the problem's, within 20 million units of work, else by the problem's alone. related-c2 reversed is answered in the same 4 cases as the original and proven; no recorded answer changes.
18. **The checker rebuilt by cases waits for W3d** ("Later, in W3d (Recommended)"): a partition check in the letters, each case proved on its own with its equations substituted, and the reduction certificates for Vieta's system and the four tested two-unknown systems.
19. **The letter-name test stays strict** ("Keep strict (Recommended)"): the same checker result when the letters are renamed. If the letter order of decision 17 leaves a problem tested where the original is proven, the measurement comes back to the owner before anything changes.
20. **One case per answer, with "or" inside its condition, waits for W5** ("Later, with W5 (Recommended)"); the answer document stays unchanged in W3a.

**Added on 2026-12-25, during decision 17's build:**

21. **Where the best letter order refuses, the next orders are tried** ("Try next order (Recommended)"), in rank order, all of them within 500 million units of work, so a problem no order answers is still refused soon. The rank never reads a name, so neither does the choice. Gemini's x⁴ − x² + ax + b, refused in the best order (b, a), is answered in (a, b) as before decision 17. Not chosen: keeping the refusal.
22. **The tidy step keeps the old form case by case only from W5** ("Later, with W5 (Recommended)"): today one case whose rewrite is not proven keeps the whole answer untidied; changing that would change answers recorded today (decision 10).

**Added on 2026-12-25, after the numbered-root research** (`literature/numbered-roots.md`, reviewed in `literature/task3-review.md`):

23. **The numbered-root condition waits for a later gate** ("Defer to a later gate"), which replaces decision 12 for W3a. The researcher found four problems with two letters that today's candidates cannot write as signs in either letter order (x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b is the clearest); all four refuse today with "a parameter case bounded by a root of degree ≥ 3", and keep refusing. Two of 83 random problems with letters entering nonlinearly hit it. For the later gate: the reviewer found that the checker's proof of "b ⋛ r_k" needs b last in the checker's letter order, and that problem 1 also has a sign-only answer with the factors b − a and b + a of ∂R/∂b. Not chosen: building it now (about a day), or derivative signs first.
    - As built with it (2026-12-25, `systems/symmetric.rs`): the multiplicity guard is a proof. Where every root is real, the written roots, each defined on the case, multiply out to the polynomial coefficient by coefficient on the whole case (Vieta); counts adding up to more than the degree refuse; where they add up to less, one principal subresultant coefficient nonzero on the case shows the roots are never all real. One numbered root among formulas is written as e₁ less the others over its count (Vieta's triple root a/3). The reviewer's two counterexamples to the derivative tests are unit tests.
    - As built (decision 13, `systems/linear_unknowns.rs`): where no row is linear in an unknown, the certified basis of the equation rows and the case's own equations, in a block order with the unknowns first, within 200 million units of work, gives the elements linear in an unknown with a coefficient of letters only; they join the rows. The linear step skips a row whose coefficient the case's equations already make zero. x² = a⁴, x³ = b⁴ and x² = a⁴, ax³ = ab⁴ are proven (the second keeps x = 0 on the whole line a = 0); two circles take x = a/2 and read in 4 cases instead of 6.

**Added on 2026-12-25, after the owner asked what was deferred and why** (the earlier estimate of the work was a guess and overstated; the owner was asked again):

24. **Where signs cannot tell two answers apart in any letter order, derivatives are added** ("Derivative signs now (Recommended)"), which replaces decision 23 for W3a: Brown's method (thesis 1999, ch. 4, MAKEPDF), one derivative at a time, only after every order has refused with the decomposition's own polynomials, so no problem answered before changes. The four problems of decision 23 are answered: x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b in 10 sign cases, proven; (x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b in 13 and x³ − 3x + 1 = 0 with a − b < x < a + b in 35 and with (x − a)² < b in 55, tested (the proof stops at its cap). Not chosen: after Task 4, or keeping them deferred.
    - As built (`cad/derivatives.rs`): a conflicting pair is two cells of the letters with different answers and the same sign on every candidate (`conditions::conflicts`); the polynomials of the level where they share a stack that are zero from one to the other each count once per pair; the one behind the most pairs, then of lowest degree, gives its first derivative not yet in the projection. At most 8 derivatives in one order, and 500 million units of work over all orders together (agent's calls).
25. **Long answers stay** ("Keep all four (Recommended)"): the 35 and 55 cases above have only 7 different answers each, and "or" inside a case (decision 20, W5) will join them. Not chosen: answering only up to a number of cases, or removing the derivatives.
26. **The outer-power step goes to W3b** ("W3b (Recommended)"): ((z⁴ + z + 1)/(z − m))² = b keeps its refusal until W3b removes the case pairs that contradict each other, for roots and absolute values too (decision 14 left it to "a later gate" without a name).
27. **Five refused problems without letters go to W3b** ("W3b (Recommended)"): |x| + |y| = 1; |x| + |y| ≤ 1; x³ + y³ = 3xy; eˣ + eʸ = 3 with eˣ − eʸ = 1; log₂x + log₂(x − 2) = 3. Four need the functions W3b works on; x³ + y³ = 3xy is measured there.
28. **Nothing deferred comes forward into W3a** ("None (Recommended)"): the checker by cases stays in W3d (decision 18), "or" inside a case and the per-case tidy in W5 (decisions 20 and 22).

Decided after task 4 (2026-12-25, in plan mode; the plan of task 5 is approved with them):

29. **Formulas with the unknown under a root go to W3b** ("W3b (Recommended)"): T = 2π√(L/g) for g, f = 1/(2π√(LC)) for C, and A = πr√(r² + h²) for h. They are refused with letters alone too, and W3b must answer them by name. Not chosen: the simplest shape, one root around a fraction or polynomial, before task 5.
30. **Constants in systems without letters go to W3b** ("W3b"): x² + y² = π² with x + y = 1, and x² + y² ≤ π. They join the five problems of decision 27. Not chosen: letting task 4's route take them now.
31. **A slow problem keeps its answer** ("Keep the answer (Recommended)"): (z + a)/(z + b) + (z + c)/(z + d) = e, with e as Euler's number, is shown as not checked, with the reason. Not chosen: withdrawing such an answer. Since decision 37 it is tested.
32. **The pull request is opened once the owner has approved the list of changed answers and all checks pass** ("Open it after I approve (Recommended)"). The owner merges it.

**Added on 2026-12-25, with the list for approval** (the dossier's `approval-list.md`; the owner reads it before anything is recorded):

33. **The order of the unknowns still follows their names until W3b** ("W3b (Recommended)"). Decision 19's strict test found one problem: vxy + ux² + x = 0, uy² + x² = 0 is proven for x and y, and only tested, with longer formulas, when the unknown standing for y comes first in the alphabet. The test names it and fails if it gets better or worse. Trying every order in the search for hidden linear equations does not change it (measured): the order in which the unknowns enter the decomposition decides. Not chosen: fixing it in W3a.
34. **A boundary where two solutions meet becomes a case of its own in W5** ("Later, in W5 (Recommended)"), for all answers together: x + y = 1, x² + y² = a reads "If a ≥ 1/2" with two points that are one at a = 1/2, as x² = a has read since phase 1. The rule of §3 holds for cases with sign conditions. Not chosen: only W3a's new answers now, or never.
35. **The list is approved, with a hold on L879** (the owner's response, reviewed with Gemini; the dossier's `approval-response.md`): Parts 1 to 4 are recorded; (z + a)/(z + b) + (z + c)/(z + d) = e only after the owner has read its complete answer (`l879.md`), because the list had shown its status and not its cases.
36. **Notes for W5** (from the owner's response, 1 to 4, and from the list, 5 to 10; none changes in W3a):
    1. (x, y) ≈ (r₁, a/x) uses ≈ for exact roots without a decimal value, which reads as an approximation.
    2. The same row refers to x inside the point that defines it; (r₁, a/r₁) would not.
    3. Root names can skip numbers: r₁, r₂, r₃, r₆ in L499.
    4. Root names follow their first appearance: in x³ − 3a²x + 2a³ − 1 = 0, x > b, r₁ is the 3rd smallest root and r₃ the smallest.
    5. Nine benchmark answers are right but longer than the hand answer, each with its reason in its case's derivation (003, 018, 020, 021, 023, 024, 030, 034, 035).
    6. x⁴ − bx² + a² = 0 at a = 0 says "the smallest real root" where it is 0.
    7. log(z + a) = b gives e^(b·ln 10) − a, not 10ᵇ − a, and 1/e is written e^(−1).
    8. An unknown that can take any value is not always named ("u = 0" for u and t).
    9. Conditions that are products are multiplied out: bc − bd − cd + d² = 0 for (b − d)(c − d) = 0.
    10. A boundary where two solutions meet gets a case of its own (decision 34).
37. **L879 is signed off, and the checker is fixed for it** (owner, 2026-12-25: "Option 1 but when we fix the checker for it so it doesn't leak silently"). The checker found no letter values where the discriminant is negative: its search tries 300 combinations, most with nearly equal letters, and the simplest one there is a = 2, b = 1, c = −2, d = −1. Before it calls a case not checked, the checker now tries every combination of the simple values, up to 10,000 and 50 million units of work. L879 is **tested** in all eight cases; a wrong answer put in any one of them is refused in seven and not checked in the eighth (the double root, where values beside e itself are not found). The solver keeps its short search. No recorded answer had this reason but L879.
38. **`main` comes into `claude/w3a` later** (owner). On 2026-12-25 the owner chose that `main` is merged into the branch, never the other way, and everything replayed on the joined code ("I bring main in (Recommended)"). On 2026-12-26: "don't pull main yet because there is an important change going to happen soon". Later the same day: "still we need time for that change to come so pull main and open request". So `main` at `8563254c1` is merged in, without that change, and every check ran again on the joined code.

## 3. What you will see

| Problem | Today | After |
|---|---|---|
| x³ + ax + b = 0 | 6 cases with bounds such as −2√(−3a³)/9 < b < 2√(−3a³)/9 | 4 cases: 4a³ + 27b² < 0 (three roots); 4a³ + 27b² = 0 and a ≠ 0 (x = 3b/a, x = −3b/(2a)); a = 0 and b = 0 (x = 0); 4a³ + 27b² > 0 (one root) |
| x³ + bx + a = 0 | refused | the same 4 cases with a and b exchanged |
| x⁵ + ax + b = 0 | refused | 256a⁵ + 3125b⁴ < 0 (three roots); = 0 and a ≠ 0 (x = −5b/(4a) and the other real root); a = 0 and b = 0 (x = 0); > 0 (one root) |
| x + y = s, xy = p | refused | s² > 4p: the two points ((s ∓ √(s² − 4p))/2, (s ± √(s² − 4p))/2); s² = 4p: (s/2, s/2); s² < 4p: no solution |
| x + y + z = a, xy + yz + zx = b, xyz = c | stops at the work limit | with Δ = a²b² − 4b³ − 4a³c − 27c² + 18abc: Δ > 0, the 6 orderings of the three real roots of T³ − aT² + bT − c; Δ = 0 and a² ≠ 3b, the 3 orderings of (d, d, a − 2d) with d = (ab − 9c)/(2(a² − 3b)); a² = 3b and a³ = 27c, (a/3, a/3, a/3); Δ < 0, no solution |
| (y + 1)x = s, (x + 1)y = s | 5 cases, right | unchanged (decision 11; the 3 cases s > −1/4, s = −1/4, s < −1/4 wait for W5) |
| A = πr², for r | refused | A > 0: r = ±√(A/π); A = 0: r = 0; A < 0: no solution |
| ax + by = a, bx + ay = b | 4 cases, right | unchanged (a test that joining cases cannot lose the two lines of solutions) |

These forms were derived by hand and checked. The exact text follows from §5 and is on the list you approve.

**One rule for cases:** within one case the number of different solutions is the same for every value of the letters. So a boundary where two solutions meet is a case of its own, as in the first row.

## 4. How it stays safe

1. **Every route is exact.** Signs are decided exactly or by certified intervals. A choice that only affects length or speed (which condition is written, which unknown is removed first) never affects which values are claimed.
2. **Each new answer goes to the checker, as today.** Conditions written as signs are proven by the existing proof for regions and cases (`cad/prove_region.rs`), whose decomposition takes the answer's own polynomials.
3. **Joining two cases needs equality both ways:** on both parts, the joined values are exactly the solutions. This is the existing comparison of EQUATION-TIDY2 (Gemini's example ax + by = a, bx + ay = b is a test).
4. **A polynomial used in a condition must keep its sign on every cell where it is used.** A candidate that is not yet part of the decomposition of the letters is added to it, and the decomposition is refined (Brown's thesis, §4.2). A cell whose lifting was cut short by early truth is divided further where a condition needs it.
5. **Constants are never replaced by a number in an answer.** Their place among the cells is proven by intervals, and a polynomial that vanishes at the constants makes the run stop at the work limit, never guess.
6. **Nothing partial.** A part that cannot be decided refuses the whole problem with its reason.

## 5. The work, in five tasks

One pull request, pushed after each task. **Every new method below runs only where today's routes refuse or stop at the work limit** (decision 10); the conditions of Task 3 also replace today's bounds where two or more letters meet.

### Task 1: systems with letters through the decomposition

- **Route:** a nonlinear system with letters goes to the decomposition with the letters as the outer variables, which already answers problems with one equation (`cad/cases.rs`). Experiment 1 showed this answers 20 of 25 refused systems without new mathematics.
- **Joining cases** (`cases.rs::join_opposites`): each case's key is built once, not again for every pair after every join. The ellipse and line, x²/a² + y²/b² = 1 with y = mx + c, did not finish within 580 s for this reason.
- **The checker reads a numbered root as the value of one of several unknowns** (`result_read.rs`): the coordinate says which unknown the root belongs to. Today such answers fail the check ("an indexed root outside a cell needs a single target"), for example xy = a, x² + y² = b.
- **Measured, not promised:** the triangle problem of Yang and Xia (side a, height h, circumradius R) uses up the work limit in 5 s, where other problems need 105 to 130 s. Where its work goes is recorded. A change of how work is charged belongs to the gate for the uncharged shifts.

### Task 2: linear unknowns first, and symmetric unknowns

- **Linear unknowns** (handoff A1, checked by Gemini): an equation g·x + h = 0 with g and h free of x gives two branches:
  - g ≠ 0, with x = −h/g put into the other rows. A row of degree k is multiplied by g^k, or by g^(k+1) when k is odd and the row is an inequality;
  - g = 0 and h = 0, with x kept. If x then occurs in no row, x is free.
- **Order:** first unknowns whose coefficient is a number, then unknowns whose coefficient holds only letters (fewest factors and lowest degree first). A substitution that would raise another row's degree is left to the decomposition.
- **Under ∃** the same substitution holds, and it is used there too. Under ∀ it waits for W3c.
- **Hidden linear equations:** a certified Gröbner basis of the rows, with the letters as variables (W2e's machinery), gives equations that hold for every value of the letters. Those linear in an unknown join the rows: for (y + 1)x = s, (x + 1)y = s it would find x − y = 0, but that problem is answered today and keeps its answer (decision 11).
- **Symmetric unknowns** (Gemini's proposal, owner's decision 4):
  - Detection: every row stays the same when any two unknowns of a block are exchanged. A transposition and a cycle generate all exchanges, so two checks suffice.
  - Each row is rewritten in the elementary symmetric polynomials e₁, …, e_k, by the classical algorithm on leading terms (exact).
  - The system in e₁, …, e_k is solved by the rest of W3a.
  - The unknowns are then the roots of T^k − e₁T^(k−1) + … ± e_k. They are real exactly when all k roots are real, which root-counting polynomials decide. The answer lists the distinct orderings.
  - Under ∃ over the whole block, only the condition remains: ∃x∃y∃z with x + y + z = 0, x² + y² + z² = 1, xyz = a gives |a| ≤ √6/18.
  - Limits: blocks of up to 4 unknowns (24 orderings), and only rows that are symmetric one by one. A set like x > 0, y > 0, symmetric only together, is left to the general route (W3c).

### Task 3: conditions as signs, and values that hold on more of the letters

**Conditions** (handoff A3 with the owner's decision 5), for cases whose conditions involve two or more letters:
1. The cells of the letters are grouped by their answer: the same number of solutions and the same value formulas.
2. **Simple decomposition first:** projection factors that separate no two groups are dropped (Brown 2001, SIMPLECAD; thesis chapter 3).
3. **For each group,** conditions that hold on its cells and fail on all others are chosen by a covering, one cell at a time (Brown's thesis, §5.2). Conditions that the whole group shares are written once (§5.3). The largest group may be written as "otherwise".
4. **Candidates, in this order:**
   - polynomials of the problem in the letters alone;
   - factors of the projection, lowest degree first;
   - root-counting polynomials: the signs that give the number of real roots, from the subresultants of a polynomial and its derivative (Yang and Xia 2005);
   - a numbered root as a bound ("b > the largest root of … in b"), which always works.
5. **Every candidate outside the decomposition is added to it** (§4, rule 4).
   - As built (2026-12-25): the root-counting polynomials are the leading coefficients of the subresultants S_{d−2}, …, S₁ of f and f′, for each atom f of degree d ≥ 3 in the unknown. They join the candidates only where the decomposition's own polynomials cannot tell two answers apart and today's bounds refuse (decision 10); the decomposition is then rebuilt with them beside its own, every cell lifted. x³ − ax² + bx − 1 needs a² − 3b, which its decomposition does not hold: it is answered in four cases and proven (decision 16).
6. **Display:** a sign condition linear in one letter is written as a bound on that letter (b < a²/4, as today).
7. **No clutter** (owner, decision 15; as built 2026-12-25). The shared tidy step writes a whole power of a root as a power of its radicand where the root is defined in the case: (√u)² = u, and (2√u)² = 4u after a number came out of the root. The comparison that proves a tidied answer the same reads, only where both values are defined (which it shows first), a product with a factor 0 as 0, (u^q)^m as u^(qm) for a whole m, and a term 0·u of a sum as nothing. A linear unknown's case does not repeat its branch condition (b = 0 beside −b = 0). One sign for one polynomial: p ≥ 0 beside p ≠ 0 is p > 0. A line and the unit circle (ax + by = c, x² + y² = 1) lost "b = 0 and b = 0", 0/a and c/c; Gemini's problem 2 lost √(−4a − 3(√(−a))²) (now √(−a)) and 0·√(−a). Research notes and their review: the dossier's `literature/clutter-*.md`.

**Values** (handoff A4, with Gemini's corrections):
- **On a boundary,** where roots meet, subresultants of f and f′ give their multiplicities (Yun's decomposition). A class with one root gets a rational value (x = −3b/(2a)); a class of degree 2 gets the quadratic formula.
  - As built: where the first nonzero principal subresultant coefficient is that of S₁, the double root is −c₀/c₁ of S₁ = c₁x + c₀; one root of multiplicity n is −aₙ₋₁/(n·aₙ) when the case's equations, put into f, make it aₙ(x − β)ⁿ exactly (Vieta's triple point: T = a/3); a case whose equations fix every letter at a number gets its roots evaluated there (Caravantes, Diaz-Toca and González-Vega, arXiv:2303.02780, §2–3; `literature/root-classification.md`). The double root from S₁ is used only where the case's conditions imply that f's discriminant is 0 and c₁ ≠ 0 (fault found 2026-12-25: x³ − 3x + a = 0 ∧ x > b in the order (b, a) has the boundary b³ − 3b + a = 0, where the roots stay distinct; the formula put there was refuted by the checker).
  - As built with Task 5 (2026-12-25, `solved_letters` in `cad/conditions.rs`): the equations of a case are also solved where one is a power, and where a condition p ≥ 0 can only be p = 0. At a triple point the discriminant is a square in the letters (with b = a²/3 it is −27(c − a³/27)²), so x³ − ax² + bx − c = 0 showed "the smallest real root" at b = a²/3, c = a³/27 instead of a/3, and x³ − ax² + bx − 1 = 0 at a = b = 3 instead of 1. The case then states the letters it fixes. Found while the benchmark's answers were written by hand.
  - With it (`cad/prove_region.rs`): a case that fixes every letter and has one solution is one point, and its proof needs no polynomials of its own, as for the single points of a system. With them the proof for x³ − ax² + bx − 1 took over 3 billion units of work; without them the whole answer takes under 150 million. A wrong value, wrong letters and an extra point are refused (`a_case_that_fixes_every_letter_needs_no_polynomials`).
- **Names of roots** (as built with Task 5, `result.rs`): the coordinates of a point share one name per root, whichever unknown takes it. Vieta's system shows its six orders of r₁, r₂, r₃; it had nine names for the three roots.
- **Away from boundaries,** a value is taken from the equation whose leading coefficient vanishes on the fewest cells. If 1 lies in the ideal of the leading coefficients, the value needs no denominator.
- **Two neighbouring cases are joined** only when both directions hold (§4, rule 3).

**Letter names:** conditions no longer depend on the order of the letters, and a bound of degree 3 or more is now a sign or a numbered root. So x³ + bx + a = 0 and (x⁵ + a)/(x − m) = 0 are answered, and EQUATION-CHECK1's letter-name test extends to every problem with letters in the benchmark.

**Scope:** joining cases with the same answer was listed for W5 in EQUATION-TIDY2. Decision 5 brings it forward for conditions with two or more letters; W5 keeps the rest.

### Task 4: constants beside letters

- **A transcendental constant** (π, e, ln 2, sin 1, …) becomes a new outermost letter.
- **Locating the constants:** a box with rational ends is narrowed around all of them together, until certified interval evaluation proves that no polynomial of the projection in the constants can vanish on it. A rational point of the box then lies in the same cell as the constants (Gemini's correction to the handoff's one-after-another wording).
- If such a polynomial vanishes at the constants, the box never shrinks enough, and the run stops at the work limit with its reason. Schanuel's conjecture is never assumed. Identities that today's handling of constants recognises (ln 4 = 2 ln 2) are applied first, so (ln 4 − 2 ln 2)x = a keeps today's right answer.
- **An algebraic constant** (√2, ∛5) becomes a letter with its own equation and sign (s² = 2, s > 0).
- **In the answer** the letter is replaced by the constant. Factors that hold only constants have a known sign and leave the conditions: A·π > 0 becomes A > 0.
- **The checker** locates the box again and proves the answer for the cell, hence for the constants.
- **Real problems only:** constants beside letters over ℂ wait for W4.
- **As built** (2026-12-25, `parameters/constant_letters.rs`, `beside_constants.rs`, `verify_beside_constants.rs`):
  - The route runs on any real problem with constants beside letters that today's routes refuse. The constants become letters, today's routes decide that problem, and the answer is put back at the constants. So everything letters can do works beside constants: |x − π| = a, eˣ = πa, sin(πx) = a, the pendulum T = 2π√(L/g) solved for L, x + y = πa with xy = 1. What letters alone cannot do yet stays refused (the pendulum solved for g).
  - Constants that are powers of one base share a letter: e² beside e, π beside √π. An algebraic number that only the answer holds (√6 beside √2 and √3) gets a letter in the checker.
  - What is known of the constants shortens the answer before they are put back, with EQUATION-TIDY2's step: for ax² + ex + 1 = 0 the case a = e²/4 does not say a ≠ 0. A bound on a letter with a constant in front is divided: a < e²/(4π), not 4πa < e².
  - A sign of the constants alone has a limit of 100 million units of work (signs that are not zero took under a million); past it the problem is refused with "whether an expression in the constants alone is zero", instead of running to the work limit (agent's call). (sin²1 + cos²1 − 1)x = a is refused this way in under a second; the run to the limit took 49.
  - A real root of A·yⁿ + B, where A holds only constants, is an n-th root and not a numbered root: the radius of a sphere is ∛(3V/(4π)), and Kepler's third law gives r the same way. With letters alone A may be zero, and the numbered root stays.
  - The checker's box starts at 8 bits and doubles at most three times. Rows with the unknown inside a function are checked by EQUATION-TIDY2's unfolding on the same box. Where no box is proven, the answer is tested inside each case: rows without functions at values with the constants near theirs, others on the problem itself, also at numbers such as a = 1/π.
  - Limits (agent's calls): 1,000 million units of work for the decision with the constants as letters, 200 million for each test. Past the first the problem keeps the quick refusal it had (the general quartic with e read as Euler's number); past the second the answer is shown as not checked. Where the short search finds no letter values inside a case, the checker looks further (decision 37).
  - The page writes each factor of a divisor on its own: X/(2πL), not X/(2(πL)).

### Task 5: tests, recorded answers, Guide and records

- **Benchmark:** new cases with hand-derived answers for W3a's share of the plan's 30 W3 cases. They come from the measurement's groups A, C and E, from the papers' problems T1–T5, and from Gemini's problems 1, 2 and 9. The list is approved with the pull request.
- **Recorded answers:** the list of changes for the owner's approval.
  - Answers with cases from the decomposition: at most 14 problems (28 entries, with the page's copies).
  - Recorded refusals that become answers. Of 322 entries that end in "transcendental constants or functions of the parameters together with parameters", many involve functions of letters, roots of letters or ℂ and stay refused; the exact list is measured. 14 more entries end in "a parameter case bounded by a root of degree ≥ 3".
- **Replays:** every recorded answer natively at both digit sizes, in both WebAssembly builds and through the app's loader, with equal work totals except where the list says otherwise.
- **Guide:** Equation's article on letters gets systems with letters, conditions as signs, constants beside letters and symmetric systems (Guide Documentation Policy).
- **The freeze test's correction** is merged in from `claude/freeze-test-fix`.

## 6. The answer document gets one extension (approved; the owner's choices of 2026-12-25 are decision 12)

A condition can today only be the sign of one expression (`ConditionKind`: nonzero, positive, nonnegative, equal, not equal, in domain). A numbered root as a bound needs one new kind:

- **a letter compared with the k-th real root, in that letter, of a polynomial** whose other letters are outer to it;
- for example "b > the largest root of 256b³ − 27a⁴ in b";
- it is read and proven like a region's numbered-root end, which the checker already handles.

The Rust contract, its reader, the TypeScript validator and the page's text change together. Documents without the new kind are unchanged.

**What the literature adds** (`literature/solution-formulas.md` in the dossier, 2026-12-25): with one letter a bound like this is never needed (two cells with the same signs are never neighbours, so a rational cut or a derivative separates them); with two or more letters it is the only candidate that is guaranteed to add no polynomial and never to refine the decomposition (Collins's augmented projection, read through Nalbach–Kremer, arXiv:2411.03070 §5.2). The example above is itself a sign, 256b³ − 27a⁴ > 0, since that cubic in b has one real root. A problem that does need it: ∀x (x⁴ − x² + ax + b ≥ 0), whose projection factors cannot separate the cases.

## 7. Approaches considered

| Approach | Why not, or not now |
|---|---|
| Comprehensive Gröbner systems or comprehensive triangular decomposition for the letters | Over ℂ: real solutions must still be counted in each part. The disjoint parts were the expensive step in the authors' own talk (1,097 of 1,109 s for one linear system) |
| Counting first: border polynomial, Hermite matrices, generic RUR | They describe the open cells; boundaries need a recursion. The 2026 draft by Davenport, England and McCallum does W3a's task with a decomposition, as planned here, and says complete answers cost more |
| Gemini's order (shared numbers and smaller projection first) | Not supported by the measurement (evaluation §3); the owner kept the letters first |
| Derivatives as extra conditions (Brown, chapter 4) | The owner chose numbered roots where signs are not enough |
| Bounds on one letter at a time (today) | Depend on the order of the letters, and refuse bounds of degree 3 or more |

## 8. Tests that keep it fixed

- Each task's unit tests, with exact expected answers, among them the papers' problems T1–T3 and T5, the measurement's refused systems and constants, and Gemini's problems 1, 2 and 9.
- **The letter-name test** over every benchmark problem with letters: the answer is the same, letters renamed, within the same limit and as strongly proven.
- **Planted mistakes:**
  - a sign condition used on a cell where it changes sign;
  - a join that holds one way only;
  - a constant replaced by its rational sample;
  - a symmetric block with one row that is not symmetric;
  - a linear branch without g ≠ 0.
  
  Each must be caught.
- **The checker's statuses:** every new answer is "Verified exactly" or says why not, and none of the planted mistakes reaches "Verified exactly".

## 9. Risks

| Risk | Answer |
|---|---|
| Adding candidates refines the decomposition of the letters and costs work | The letters are 1 to 4 variables. Candidates are added one at a time, and only where two groups cannot otherwise be separated |
| Symmetric blocks list k! orderings | Blocks of at most 4 unknowns |
| The list of changed recorded answers is long | It is measured early in task 5 and shown grouped, as for EQUATION-TIDY2 |
| A need for the shared design of algebraic numbers (W3d) appears | The build stops and asks |
| The work charge of the triangle problem points to a charging fault | Recorded for the gate of the uncharged shifts; not changed here |

## 10. Evidence

- **Measurement** of 204 problems and two experiments: `measurement.md` in the dossier.
- **The handoff and Gemini's review,** with its evaluation: `gemini-handoff.md`, `gemini-review.md`, `review-evaluation.md`.
- **Sources** read for the gate: `sources.md`. Above all Hong 1992, Brown 1999, Yang and Xia 2005, Davenport, Nair, Sankaran and Uncu 2023, and the 2026 draft by Davenport, England and McCallum.
