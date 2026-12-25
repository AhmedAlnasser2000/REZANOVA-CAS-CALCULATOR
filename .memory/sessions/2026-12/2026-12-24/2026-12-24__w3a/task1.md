# W3a Task 1: systems with letters through the decomposition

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

Group A of the W3 measurement (32 systems with letters, read as the page reads them), native, `vectors` profile. Before Task 1 every nonlinear one was refused ("a nonlinear system with parameters").

| Id | Rows | Status | ms | Answer (start) |
| --- | --- | --- | --- | --- |
| A01 | x^2+y^2=a ; y=x | independent | 21 | If a = 0: /   (x, y) = (0, 0) / If a > 0: /   (x, y) = (√a√2/2, √a√2/2 |
| A02 | x+y=s ; xy=p | independent | 373 | If p = 0 and s = 0: /   (x, y) = (0, 0) / If p > 0 and s = -2√p: /   ( |
| A03 | x^2+y^2=r^2 ; y=mx+c | tested | 2261 | If c = 0 and m = 0 and r = 0: /   (x, y) = (0, 0) / If c = 0 and m = 0 |
| A04 | x^2+y^2=r^2 ; y=mx | independent | 78 | If r = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (-√(m^2r^2 + r |
| A05 | y=x^2 ; y=ax+b | independent | 280 | If b = -a^2/4: /   (x, y) = (a/2, a^2/4) / If b < -a^2/4: /   No solut |
| A06 | x^2+y^2=a ; x^2-y^2=b | independent | 1124 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b ≠ 0: /   No s |
| A07 | y=ax ; y=x^2 | independent | 9 | If a = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (0, 0) /   (x, |
| A08 | x+y=1 ; x^2+y^2=a | independent | 87 | If a = 1/2: /   (x, y) = (1/2, 1/2) / If a > 1/2: /   (x, y) = (1/2 +  |
| A09 | x^2=a ; y^2=b | independent | 41 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b < 0: /   No s |
| A10 | \frac{x^2}{a^2}+\frac{y^2}{b^2}=1 ; y=mx+c | tested | 4804 | If a = 0: /   No solution / If a ≠ 0 and b < 0 and c < b and m = √(a^2 |
| A11 | (x-h)^2+(y-k)^2=r^2 ; y=0 | independent | 50 | Assuming y = 0 / If (k + r - y)(r - k + y) = 0: /   x = h / If (k + r  |
| A12 | x^2+y^2=1 ; (x-a)^2+y^2=1 | independent | 69 | If a = 0: /   x = -1 and y = 0 /   or -1 < x < 1 and: /     y = -√(1 - |
| A13 | v=u+gt ; s=ut+\frac{gt^2}{2} | tested | 1881 | If g = 0 and s = 0 and v = 0: /   u = 0 / If g ≠ 0 and s = 0 and v = 0 |
| A14 | v=u+gt ; s=ut+\frac{gt^2}{2} | independent | 785 | If g < 0 and s > 0 and u = √(-2gs): /   (t, v) = (-√(-2gs)/g, 0) / If  |
| A15 | mx+ny=p ; mx^2+ny^2=q | tested | 6041 | If m = 0 and n = 0 and p = 0 and q = 0: /   All (x, y) / If m ≠ 0 and  |
| A16 | x+y+z=a ; xy+yz+zx=b ; xyz=c | did not finish in 240 s | | symmetric unknowns: Task 2 |
| A17 | x^2+ay=0 ; y^2+ax=0 | independent | 39 | If a = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (0, 0) /   (x, |
| A18 | ax+by=c ; x^2+y^2=1 | tested | 2836 | If a = 0 and b = 0 and c = 0: /   x = -1 and y = 0 /   or -1 < x < 1 a |
| A19 | \frac{xy}{x+y}=p ; x+y=s | independent | 1206 | If p = 0 and s = 0: /   No solution / If p = 0 and s ≠ 0: /   (x, y) = |
| A20 | x+y=a ; xy=b ; x>0 ; y>0 | independent | 79 | If a > 0 and b = a^2/4: /   (x, y) = (a/2, a/2) / If a > 0 and b ≤ 0:  |
| A21 | xy=a ; x^2+y^2=b | independent | 344 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b < 0: /   No s |
| A22 | y=\frac{a}{x} ; y=x+b | independent | 145 | If a = 0 and b = 0: /   No solution / If a = 0 and b ≠ 0: /   (x, y) = |
| A23 | ax^2+y=1 ; x+y=1 | independent | 25 | If a = 0: /   (x, y) = (0, 1) / Otherwise: /   (x, y) = (0, 1) /   (x, |
| A24 | x^2+y^2+z^2=1 ; z=ax ; y=x | independent | 229 | (x, y, z) = (-√(a^2 + 2)/(a^2 + 2), -√(a^2 + 2)/(a^2 + 2), -a√(a^2 + 2 |
| A25 | x^2-y=a ; y^2-x=a | independent | 360 | If a = -1/4: /   (x, y) = (1/2, 1/2) / If -1/4 < a ≤ 3/4: /   (x, y) = |
| A26 | x^3+y=a ; x+y=1 | independent | 1773 | If a = 1 - 2√3/9: /   (x, y) = (-2√3/3, (3 + 2√3)/3) /   (x, y) = (√3/ |
| A27 | ax+by=e ; cx+dy=f | refused | 0 | Not solved yet: transcendental constants or functions of the parameter |
| A28 | x+ay=1 ; y+az=1 ; z+ax=1 | independent | 100 | If a ≠ -1: /   (x, y, z) = (1/(a + 1), 1/(a + 1), 1/(a + 1)) / Otherwi |
| A29 | x+y=a ; x<y | independent | 6 | x < a/2 and y = a - x |
| A30 | \sqrt{x}+\sqrt{y}=a ; x-y=b | refused | 0 | Not solved yet: kernels of the targets with parameters in a system (fo |
| A31 | e^x+e^y=a ; x+y=b | refused | 0 | Not solved yet: kernels of the targets with parameters in a system (fo |
| A32 | x^2+y^2=a ; x>y | independent | 20 | If a > 0: /   -√a√2/2 < x ≤ √a√2/2 and y = -√(a - x^2) /   or √a√2/2 < |

- `independent` is the checker's proof; `tested` is a second decomposition that agrees, with part of the answer unproven.
- Still refused: A27 (the letter e is read as Euler's number), A30 and A31 (letters inside √ and exp: W3b).
- A10 (the ellipse and the line) finishes in 4.8 s. The slow joining of cases found in the planning measurement came with experiment 1's extra row; it is fixed anyway (`join_opposites` builds each key once).
- The display of numbered roots in points ("(x, y) ≈ (r₁, a/x)", binders numbered from r₉) is left to Task 3's values.

## Recorded answers after Task 1

- `responses_match_their_record`: all 5,695 byte for byte (5,693 exact, 2 by meaning as before). Routes: all as recorded.
- `response_outputs_are_the_same_everywhere`: the pinned total changes by work only, 90,866,907,188 → 90,866,899,910 units (−7,278) and allocation 1,275,316,529 → 1,275,312,125, from building each case's key once. Not re-pinned: it goes on the list for the owner.
- Benchmark: w3-par-003 and w3-par-013 move from `gap` to `review` (answered; equivalent forms to grade). On the list.
- The triangle problem's work is measured in Task 5, with the other profile runs.

## Task 2, first part: linear unknowns first

Group A again with linear unknowns before the decomposition: every answered system proven (`independent`) or `tested` (A03, A10, A15, A18), none failing its check, and shorter answers, for example x + y = s, xy = p: "If p = s²/4: (x, y) = (s/2, s/2); if p > s²/4: no solution; if p < s²/4: two points", and y = ax, y = x² without cases. Two rules came out of the run:
- nested cells (and points whose coordinates refer to other unknowns) are written in the order of the problem's unknowns, so the unknown removed must be the last one; among equal choices the later unknown is taken, and otherwise the problem is decided whole;
- only polynomial rows are used, since a row with a denominator carries a condition of its own.

## Task 2, second part: symmetric unknowns

- Group A: 24 proven, 4 tested, none failing (A27, A30, A31 refused as before). x + y = s, xy = p: "If p = s²/4: (x, y) = (s/2, s/2); if p > s²/4: no solution; if p < s²/4: ((s − √(s² − 4p))/2, (s + √(s² − 4p))/2) and the other order", as in the design's §3.
- The checker caught a wrong answer during the build: x + y = 1, x² + y² = a came out as "no solution". The case a ≥ 1/2 lists two root formulas that meet at a = 1/2, and the point taken in the case was a = 1/2, where each formula looked like a double root. Now n formulas for degree n are taken as the n roots in every order; with fewer, the multiplicities are read at a point, and formulas meeting there make the step refuse. Kept as a test.
- Vieta's system waits for Task 3: the cubic's cases are written with radicals, and no exact point of such a case can be found.
- Not built, by decision 10: symmetric blocks under ∃ (those problems are answered today, S2 in 0.4 s), and hidden linear equations from a Gröbner basis are left until a refused problem needs them; blocks smaller than all the unknowns are not detected.

## Task 3, first part: conditions on two or more letters as signs

- The regions are today's merged descriptions (each piece now remembers which cells of its stack it covers); regions with the same answer form a group. The letter levels' projection polynomials keep their sign on every cell, so a sign read at a cell's sample holds on the whole cell and nothing has to be added to the decomposition. For each group, cell by cell (full-dimensional cells first), a cover picks the sign conditions that exclude the most cells of the other groups, the weaker form (≥, ≠) among equals; each case also excludes the cells of its group that earlier cases hold on, so cases never overlap. A cell whose lifting stopped early has no sign above its level: the decomposition is then lifted in full (the design's rule 4). Signs that cannot tell two groups apart leave today's bounds in place.
- Two faults found on the way, both caught by the checker: cases built per cell instead of per merged region (11 cases where today's answer is one plain set), and overlapping cases of one group next to a cell whose lifting had stopped. Both fixed.
- Results: x³ + ax + b, x³ + bx + a and x⁵ + ax + b give the design's four cases each, proven; the letter names no longer decide (x³ + bx + a was refused). (x⁵ + a)/(x − m) is answered and proven. Group A: 24 proven, 4 tested, none failing.
- Not yet: values where roots meet are still numbered roots (x = r₁, r₂ instead of x = 3b/a, −3b/(2a)); the symmetric step therefore still refuses Vieta's double-root case, and Vieta stops at the work limit as before. The numbered-root bound of the design's §6 has not been needed by any problem measured so far.
- Ported unit test `parameters_as_outer_levels_give_verified_case_trees`: the cubic 6 → 4 cases, x² < a, x > b 4 → 5 cases (one old case needed b < −√a). On the owner's list.
- Recorded answers after this part: 12 entries change, 6 problems with their page copies (L66, L658, L686, L804, L885, L1255), all CAD-route problems with two or more letters; the other 5,681 replay exactly, the routes all as recorded. Not re-recorded: they go on the owner's list with Task 5.

## Task 3, second part: values where roots meet, every cell of the letters, and Vieta

Recorded by claude / claude-opus-5-5 / opus-5.5 (live), 2026-12-25.

- **Values where roots meet** (design §5, Task 3 "Values"; `cad/conditions.rs`, `boundary_values`):
  - one double root: −c₀/c₁ of the degree-1 subresultant S₁ = c₁x + c₀ of f and f′; for a cubic with two roots the pair is the double root and, by the sum of the roots, the simple one (x³ + ax + b: x = −3b/(2a), 3b/a where 4a³ + 27b² = 0 and a ≠ 0);
  - one root of multiplicity n: −aₙ₋₁/(n·aₙ), when the case's equations, put into f, make it aₙ(x − β)ⁿ exactly (Vieta's triple point: T = a/3; a x³ + bx + c with b = c = 0: x = 0). The equations are solved for a letter when linear in it with a numeric coefficient, or when a monomial in one letter (4b³ = 0), again until nothing new is solved;
  - every letter fixed at a number: the roots evaluated there (x³ + px + q at p = q = 0: x = 0).
  - Literature: Caravantes, Diaz-Toca and González-Vega, arXiv:2303.02780 §2–3 (`literature/root-classification.md`).
- **Every cell of the letters** (`letter_cells`, with `region::piece_holding`): a merged piece of the description keeps the pieces of one of the cells it covers, so its cell ranges count that cell's stack. The walk read a neighbour's ranges at a = 3 for x³ − ax² + bx − 1 (5 cells there, 3 in the neighbour) and missed the triple point a = b = 3; the boundary case's value then failed the check. Each cell of a stack is now found by its coordinate against the pieces' ends at its parent's sample, where the description holds as written. Today's refusal of that problem is back (signs cannot separate the triple point from (3, −15/4) with the decomposition's own polynomials), kept as a test.
- **Candidates that separate no two groups are dropped** (design §5, Task 3 step 2; Brown 2001, SIMPLECAD): highest degree first, a candidate is left out when the cells that agree in the signs of the rest still have one answer each. a(x + b)⁴ + c = d went from 12 cases to 6 (today 7), because only a and d − c decide it.
- **The outer-power step keeps today's bounds** (owner's decision of 2026-12-25, "Keep refusal (Recommended)"): `ExpressionStore::bounds_only`, raised around its inner problems. ((z⁴ + z + 1)/(z − m))² = b keeps its typed refusal in seconds.
- **Vieta's system is answered** (A16): the symmetric step sends a polynomial in T of degree 3 or more with two or more letters to the decomposition (a quadratic keeps today's radicals: x + y = s, xy = p unchanged). 4 cases, as the design's §3: three roots in every order where the discriminant is positive; d = (ab − 9c)/(2a² − 6b) twice with a − 2d where it vanishes and b ≠ a²/3; (a/3, a/3, a/3) where b = a²/3 and c = a³/27; no solution where it is negative. Values checked at five points. Evidence: tested, not proven: the checker's second decomposition agrees at every cell, but its proof of six variables stops at the proof's own work cap (recorded for the owner's list).
- **Literature** (owner's request): three notes in `literature/`: root classification (discriminant sequences, strata, repeated-root formulas; Vieta needs no decomposition in four variables), solution formulas (when signs cannot separate cells; the root bound is never needed with one letter and is the only candidate with two or more letters that adds no polynomial; ∀x (x⁴ − x² + ax + b ≥ 0) needs it), and constants beside letters (one proven-transcendental constant always ends; π and e together may have to stop). Each lists the papers it could not open.
- **Stored forms without clutter** (owner's word, 2026-12-25): a condition's "less than" side was built by wrapping the bound in a minus, and the bound's value by the store's division, so −(b − a²/4) and −d − (−c − a) reached the answer document (the page's text tidied them away). Both sides are now polynomials multiplied out (`condition`, with `mpoly::scale` and `negate`). The shared tidy step (`tidy/cases.rs`, a case's own equations put into its other conditions) took 0 − X for an equation stored as 0 = X; it now takes X (owner's decision: "Take the fix (Recommended)").
- **Recorded answers after this part:** 5,651 exact, 2 by meaning, 42 differ (21 entries and their page copies); routes all as recorded. The list with every before and now: `recorded-changes.md`. Every changed answer is proven; none carries a wrapped minus.
- **Checks:** unit tests 561 passed; group A unchanged from the first part (24 proven, 4 tested, 3 refused); H1–H4 proven; x³ − ax² + bx − 1, ((z⁴ + z + 1)/(z − m))² = b and ((z³ + z + 1)/(z − m))³ = b keep their refusals.
- **Open, for the next parts:** root-counting candidates with closure (x³ − ax² + bx − 1 needs a² − 3b, outside the decomposition), the numbered-root condition (design decisions 12, §6), the hidden linear equations (decision 13), Vieta's proof cap.

## Task 3, third part: root-counting polynomials where today's bounds refuse, and the proof's limit

Recorded by claude / claude-opus-5-5 / opus-5.5 (live), 2026-12-25.

- **Root-counting polynomials** (design §5, Task 3, candidates and closure; `cad/conditions.rs`, `root_counting`; `cad/cases.rs`, `by_root_counting`):
  - for each atom f of degree d ≥ 3 in the unknown, they are the leading coefficients of the subresultants S_{d−2}, …, S₁ of f and f′;
  - they are added beside the decomposition's own polynomials, and the decomposition is rebuilt with every cell lifted (`decompose_beside_in_full`);
  - used only where the decomposition's own polynomials cannot tell two answers apart **and** today's bounds refuse (decision 10).
  - x³ − ax² + bx − 1, refused before, is answered in four cases (needs a² − 3b). Values checked at six points, and kept as a test (`a_triple_point_inside_a_merged_region_is_a_cell_of_its_own`).
- **The proof's work cap: 40 → 150 million** (owner's decision 16, "Raise to 150M (Recommended)"). The cubic above is proven (it takes between 80 and 150 million); z⁴ + z + 1 = b⁴ and Vieta's system stay tested.
- **Recorded answers:** replay identical to the second part (5,651 exact, 2 by meaning, the same 42 differing entries); routes all as recorded. The pinned work total of `response_outputs_are_the_same_everywhere` is now 91,525,396,013 units and 1,391,472,730 words (pinned 90,866,907,188 and 1,275,316,529); it is re-pinned with the owner's list. Benchmark grades and planted counts: the same as the second part.
- **The letter-name test fails on one problem,** awaiting decision 17's build. related-c2 (x³ + ax² + bx + c = 0) with its letters reversed was refused, and so was on the list of known exceptions; root counting now answers it correctly (5 cases), but only as tested, at 150 and at 400 million. The original is proven in about 3 million. The cause is the alphabetical order of the letters (Gemini's review, checked: in the order b, c, x the leading coefficient −4b adds the split b = 0, and disc_b(D′) = 16(x² − 3c)³). The test's harness also stops with a panic instead of a stop when a check runs past its shared budget of 50 million; left as it is until decision 17 is built.
- **Gemini's review** of the progress handoff: kept word for word (`gemini-review.md`), its claims checked by running the solver and by exact algebra (`review-evaluation.md`), its citations checked by a researcher (`literature/gemini-citations.md`). Of its four "critical bugs", none reproduces on our solver; one (multiplicities read at a point in the symmetric step) is valid in principle and gets a guard. Its correction to our solution-formulas note is right. New finding from its problem 2: cluttered values on W3a's new system route.
- **Checks:** unit tests 561 passed; Clippy and fmt clean; tidy and unfold suites pass; vectors as above.
- **Next:** decision 17 (letter order from the polynomials), the guard for multiplicities, tidy values of problem 2, then the numbered-root condition (decision 12) with x³ − 3x + a = 0 ∧ x > b, and the hidden linear equations in a block order.

## Task 3, fourth part: the letter order from the polynomials (decision 17), and answers without clutter

Recorded by claude / claude-opus-5-5 / opus-5.5 (live), 2026-12-25.

- **The letter order** (decision 17; `cad/letter_order.rs`):
  - with two to four letters, every order (at most 24) is ranked by the projection over all levels it starts from: least sotd, then fewest polynomials, then the least sum of each polynomial's degree in its level's own variable, then the problem with every letter replaced by its place, so a tie never reads a name;
  - more letters keep the given order.
  - **Solver:** the system and symmetric routes (W3a's own) take the best order from the start; the one-unknown route runs today's walk alphabetically and reorders only where it refuses, so answers given today keep their form.
  - **Where the best order refuses,** the next orders are tried in rank, all of them within 500 million units of work (owner, "Try next order (Recommended)"). Gemini's x⁴ − x² + ax + b was refused after the first build of decision 17 (the best order (b, a) refuses, (a, b) answers); it is answered again, and so is its renamed form, with the same cases (test `the_next_letter_order_is_tried_where_the_best_refuses`).
  - **Checker** (`prove_region::prove`): orders are ranked with the answer's polynomials beside the problem's, within 20 million units; past that, by the problem's alone (Vieta's six-variable answer otherwise ran out of memory outside any cap).
  - **A fault the next orders exposed, caught by the checker:** with the fallback, Gemini's problems 7 ((x³ + ax + b)/(x − m) = 0) and 8 (x³ − 3x + a = 0 ∧ x > b) were answered in a later order, and the checker refuted both ("the answer holds a point where the rows are false"). The values where roots meet (`cad/conditions.rs`, `boundary_values`) put the double-root formula of S₁ on every case with an equation and numbered roots of one polynomial, although its comment promised a check; in the order (b, a) problem 8's boundary b³ − 3b + a = 0 is not f's discriminant and its roots stay distinct (x = a/2, −a was written where x is either larger root). The formula is now used only where the case's conditions imply that the resultant of f and f′ is 0 and c₁ ≠ 0 (`on_discriminant`). Both problems are then answered and proven; problem 8 was expected to need a numbered-root condition (decision 12), and in the order (b, a) signs are enough. Test `a_boundary_that_is_not_the_discriminant_keeps_numbered_roots` (proven, with x at four points).
  - The first ranking, by the problem's rows alone, left C2 tested: its orders tie on sotd and count, and the place tie-break chose (b, a). The answer's polynomials and the own-variable degree decide it: (a, b) scores 25, (b, a) 30.
  - Results: related-c2 with its letters reversed is answered in the same 4 cases and proven; `NAMES_MATTER` in `tests/planted.rs` is empty; Gemini's problems 10 and 10r and C2r went from tested to proven; x⁵ + ax + b and x⁵ + bx + a are exact mirrors. Test `reversed_letters_give_the_same_cases_and_the_same_proof`.
- **Answers without clutter** (owner: "Fix clutter first (Recommended)", before committing decision 17):
  - **The comparison that proves a tidied answer the same** (`parameters/same_cases.rs`, `where_defined`): only where both values are defined, which it shows first, a product with a factor 0 is 0, (u^q)^m is u^(qm) for a whole m (true over ℂ too, and over ℝ with real odd roots), and a term 0·u of a sum is dropped (the store writes cancelled like terms as 0·u where u is not defined everywhere). Before, the proof could not show 0·a⁻¹ = 0 or √(−4a − 3(√(−a))²) = √(−a), so the whole answer kept its raw form.
  - **The tidy step** (`tidy/value.rs`, `power_of_root`): a whole power of roots where they are defined, (√u)² = u, also after a number came out of the root ((2√(−a))² = −4a).
  - **Linear unknowns** (`systems/linear_unknowns.rs`, `push_cases`): a case does not repeat its branch condition (b = 0 beside −b = 0).
  - **One sign for one polynomial** (`tidy/cases.rs`, `joined_signs`): p ≥ 0 beside p ≠ 0 is p > 0, p ≤ 0 beside it p < 0 (problem 7 read "m ≠ 0 and m ≥ 0").
  - Tests: `values_are_compared_where_they_are_defined`, `a_square_of_a_root_is_its_radicand_where_the_root_is_defined`, `a_branch_condition_is_not_said_twice`, `a_sign_and_a_nonzero_on_one_polynomial_are_one_sign`.
  - A18 (ax + by = c, x² + y² = 1) now reads "If a ≠ 0 and b = 0 and c = 0: (x, y) = (0, −1), (0, 1)" and so on; no 0/a, c/c or repeated condition. Gemini's problem 2 reads twelve plain points such as (√(−a), 0, 0, −√(−a)) where it showed √(−4a − 3(√(−a))²) and 0·√(−a). Its case with numbered roots (r₁, …) still shows √(−w² − a)², because the tidy step cannot yet show that root is defined there.
- **Research, as the owner asked** ("Deploy researchers for how to reduce clutters … Deploy also fable 5.2 as reviewer to their findings"): two researcher notes, on values and on conditions, and a reviewer's check of both (`literature/clutter-values.md`, `clutter-conditions.md`, `clutter-review.md`). The review confirms 41 of 42 citation groups (one misattribution, five loose wordings) and 51 independent maths checks; it ranks the rules by clutter removed for risk, and today's comparison fold and power-of-root rule are its second and third. Its main new finding: the tidy step is all or nothing, so one unproven case keeps the whole answer raw; a per-case fallback goes to W5 (owner, "Later, with W5 (Recommended)"), since it would change answers recorded today.
- **Recorded answers:** the responses are byte for byte those of the third part; routes all as recorded; benchmark grades and planted counts as listed in `recorded-changes.md` (related-c2 and related-c9 rows updated). The pinned work total moves with the new proofs (91,528,481,602 units, 1,397,928,688 words).
- **Checks:** unit tests 568 passed; Clippy and fmt clean; tidy and unfold suites pass; group A unchanged (24 proven, 4 tested, 3 refused); H1–H4 proven; Vieta tested; the order tests O1–O5 proven; of Gemini's problems, 1, 3, 4, 4r, 5, 7, 8, 9, 10, 10r, Q6, C2r and B3 proven, 2 and 6 tested.
- **Left for later:** problem 2's case with numbered roots still shows √(−w² − a)²; problem 8's "a = 2 and 3b − b³ − 2 > 0" is b < −2 (a factor-sign rule); numbered roots are labelled by first appearance, so r₁ can be the 2nd smallest root.

## Task 4: constants beside letters

Recorded by claude / claude-opus-5-6 / opus-5.6 (live), 2026-12-25.

- **Models:** The models that served on 2026-12-25 while this part was made, from the session's log (UTC; the owner asked for switches to be recorded): claude-opus-5-5 from 15:01 to 15:22 and from 15:24 to 15:48 (the route, the constants as letters, the first checker), claude-fable-5-2 from 15:48 to 15:53 (one build, no design work), claude-opus-5-6 from 15:22 to 15:24 and from 15:53 on (everything after: needless conditions, constants tied to each other, the unknown in functions, regions, the tests and these records). Commit `30ed5b45` (15:18, the sixth part of task 3) was made by claude-opus-5-5; its co-author line says Opus 5.6 by mistake and is left, since changing it would rewrite the pushed branch.
- **The route** (`parameters/beside_constants.rs`, letters in `constant_letters.rs`): a real problem with constants beside letters that today's routes refuse is decided with each constant as a letter, by today's routes, and put back at the constants. The design named only polynomial rows; the first build answered those and still refused √x = πa and |x − π| = a, which letters alone answer, so the route now runs on every such refusal.
- **Found on the way, each a test now:**
  - √2: the pinned minimal polynomial held c⁰, which has no value at c = 0, and the proof failed.
  - e²: the store writes it exp(2), which the checker did not read as the letter's square (ax² + ex + 1 = 0 was not proven).
  - e² beside e, π beside √π: taken for independent letters, no box could prove the answer; they share one letter now.
  - √6 in the answer to a problem with √2 and √3: a letter of its own in the checker, pinned by its polynomial.
  - An algebraic number shown by its closed form is read by that form only once the form is shown to equal the number; otherwise a wrong number could have passed for its form.
  - cos x = πa: the π of "x = π + 2πk" comes from the cosine, so it cannot be read as the problem's π. The answer is tested instead, on the problem itself at a = 1/π, 2/7 and so on; its letter version cos x = ca is only tested today, too.
- **Needless conditions and factors:** EQUATION-TIDY2's step runs on the cases while the constants are letters, beside what is known of them (their pins). "a = e²/4 and a ≠ 0" loses a ≠ 0; "4π²a = π²" is a = 1/4. A bound on a letter with a constant in front is divided: a < e²/(4π).
- **Roots instead of numbered roots:** a real root of A·yⁿ + B with A a constant is written as an n-th root (sphere, x³ = πa, Kepler's third law).
- **The first replay found two problems that had become slower,** both refused at once before: the general quartic ax⁴ + bx³ + cx² + dx + e = 0 with e read as Euler's number, and (z + a)/(z + b) + (z + c)/(z + d) = e. Each ran to the work limit (45 seconds). The decision and the test now have limits of their own (1,000 and 200 million units). The quartic keeps its quick refusal; the other is answered and shown as not checked, after about 15 seconds here with other work running (its version with a plain letter for e takes 12 today, and is tested).
- **Tried and taken out:** rational ends for constants such as π in the prover. It decided "x² = a, given a > π" better, but that problem is answered today (decision 10).
- **A periodic answer** put back at a constant kept −π/2/π as a value; its values are now put in standard form, as the reader of the document expects.
- **The tidy lane's test** asks that every tidied answer be proven the same. For answers of this route it now allows "not shown", since the comparison knows only e > 0: the page then shows the first form, which was shortened while the constants were letters.
- **A hidden zero:** (sin²1 + cos²1 − 1)x = a ran 49 seconds to the work limit; a sign of the constants alone now has 100 million units, and the problem is refused in under a second with "whether an expression in the constants alone is zero".
- **Measured** (86 problems: 70 proven, 5 tested, 11 refused; they are the measurement's group E and A27, formulas from physics and geometry, systems, regions, functions, and letter versions to compare with): see the table in `task4-results.md`.
- **Still refused, with letters alone too:** the pendulum for g, the resonance f = 1/(2π√(LC)) for C, A = πr√(r² + h²) for h, 2ˣ = πa, tan x = πa. **Refused, no letters** (outside this gate's "letters"): x² + y² = π² with x + y = 1, x² + y² ≤ π. **Refused, a function of a letter:** sin(a)·x = π.
- **Checks:** 588 unit tests; Clippy and fmt clean; file sizes, licence headers and the memory protocol pass. Replay: routes all as recorded; 16 problems (29 entries with the page copies) refused before have a result, 15 answered and proven and L879 not checked, and no answered problem changes (`recorded-changes.md`); tidy and unfold suites pass; the letter-name test passes. The three lanes that wait for the owner's list (benchmark grades, planted counts, recorded responses) differ only as listed.
