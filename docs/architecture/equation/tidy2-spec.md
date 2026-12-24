# EQUATION-TIDY2: tidier answers, and a proof that nothing is missing

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24. Parts 1 to 4 are merged (PR 164); Part 5 (large answers) is the second pull request: designed again after measurements and an outside review ([review](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/gemini-review-2.md), [evaluation](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/review-evaluation-2.md)), approved by the owner on 2026-12-24 ("Yes approved, start building part 5"), and built the same day; its pull request opens on the owner's word.** Gemini's outside review is in this design ([handoff](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/gemini-handoff.md), [review](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/gemini-review.md), [evaluation](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/review-evaluation.md)). It is the second Equation gate before W3 ([roadmap](equation-phase2-roadmap.md)). EQUATION-CHECK2 is folded into it (owner, 2026-12-24).

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live

## 1. Why

EQUATION-CHECK1 made "Verified exactly" mean proven. Four things are still wrong with right answers.

| Problem | Example | How often |
|---|---|---|
| **Untidy** | `If 4b = 0`, `v = 0/m`, `If … and 2 = 0 and …`, `x = -√(-4)` for x + 2i = 0 | 89 of 1,777 recorded answers show it in their text |
| **Cases that never happen, conditions said twice** | gravity lists "F ≠ 0 and Gmn ≠ 0 and 4FGmn = 0" | 113 of 1,218 cases and 194 of 1,706 conditions, in 370 lists of cases (356 recorded, 14 from the benchmark) |
| **No proof that nothing is missing** | sin(x²) = 1/2 says "Tested, not proven" | 82 of 1,777 |
| **Thrown away for their size** | S₆(x) = 0, with 64 real roots, ends in "Canonical result rejected" | 8 benchmark problems; none of the 1,777 |

**Goals**
- The 8 benchmark answers graded "weaker form" on 2026-12-24 become passes.
- Most of the 82 "Tested" answers are proven.
- An answer that was solved and checked is shown, whatever its size, up to a much higher limit.

**Not goals:** joining cases with the same answer (W5), the simplifier's other tiers (W5), denesting, new solving power (W3), phones, Integration.

## 2. The owner's decisions (2026-12-24)

1. **EQUATION-CHECK2 is folded into this gate.**
2. **Tidying uses each case's own equation:** J = 0 is put into the case's other conditions and values.
3. **Conditions are shown in the shorter form,** multiplied out or factored, by one fixed rule. Common numbers always come out. **Length counts each letter twice, and each number and sign once** (owner, after the review): gm − am becomes m(g − a), and r² − b² stays.
4. **The checker unfolds a problem itself,** with its own table of exact steps. Saved answers do not change for this. It also replaces "run the solver again" for simple problems such as sin x = 1/2.
5. **Two pull requests:** first tidying and the proof, with one list of changed answers for approval; then large answers.
6. **Standing:** fixes are general; partial results are never shown; a stop shows its exact reason; recorded answers change only after the owner has seen the list.

## 3. What you will see

| Problem | Today | After |
|---|---|---|
| (x − a)² + b² = r² | If 4r² − 4b² > 0: x = (√(4r² − 4b²) + 2a)/2 | If r² − b² > 0: x = a + √(r² − b²) |
| E = ½mv² + mgh, for v | If 2Em − 2ghm² = 0 and m/2 ≠ 0: v = 0/m | If E = ghm and m ≠ 0: v = 0 |
| F = Gmn/r², for r | 6 cases, one of them impossible | 5 cases |
| The diode, for V | If I = J(e^(0q/(kT)) − 1) + g(cv + b²) and q = 0 … | If I = g(cv + b²) and q = 0 … |
| ax² < b + c | If a > 0 and 4ac + 4ab > 0 | If a > 0 and b + c > 0 |
| 1/(z − a) + 1/(z + b) = c | If b = −a and c = 0 and 2 = 0 … | that case is gone |
| x + 2i = 0 over ℂ | x = −√(−4) | x = −2i |
| sin(x²) = 1/2 | Tested, not proven | ✓ Verified exactly |

These are the intended forms. The exact text follows from the rules in §5 and is on the list you approve.

## 4. How it stays safe

**Tidying can never make an answer wrong or refused.** The order is:
1. The solver answers, and the checker checks that answer as it does today.
2. The answer is tidied.
3. The checker proves that the tidied answer says the same as the first one. If it cannot, the first answer is shown.

Step 3 already exists. EQUATION-CHECK1 built it to compare an answer with its shortened form under assumptions (`verify_assumed_outcome`): every old case is impossible or leads to a new case with the same solutions, and no two different cases hold together. It needs two additions:
- Two values such as 0/m and 0 must count as the same **inside their case**, where m ≠ 0.
- **No new case may claim values that no old case covers** (found by the review, reproduced). 345 of 370 recorded lists are proven to cover every value of the letters. For any other list, each new case must lead to a single old case.

The checker never calls the tidying code.

## 5. The work, in five parts

### First pull request

**Part 1. Tidy values and conditions**
- Common numbers come out of conditions and fractions; conditions between numbers are decided (2 = 0 never, 2 ≠ 0 always); useless divisors go (m/2 ≠ 0 is m ≠ 0).
- Square numbers come out of roots: √(4u) = 2√u. √(−4) becomes 2i over ℂ, only for negative numbers: √(−u) stays.
- Conditions are written multiplied out and factored, and the shorter one is shown. Length counts each letter twice, and each number and sign once. A name such as N₀ is one letter. On a tie the multiplied-out form stays. W2's factoring is used.
- A factor or a common letter is cancelled only where the case shows that it is not zero, and in an inequality only where the case shows its sign.
- **Done when:** the circle, the square and the square inequality of the benchmark have their short form.

**Part 2. Tidy cases**
- A case's own equation goes into its other conditions and values, when it gives a letter a number (q = 0) or a simpler expression (E = ghm). It is never solved by a new division such as m = E/(gh), and it is used only where the other condition or value gets shorter.
- The condition that an expression has a value (kT ≠ 0) stays when the expression itself goes away.
- Cases that can never hold are removed, and so are conditions the others already imply. "Conditions used" is shortened the same way (kT ≠ 0 where k > 0 and T > 0). The longest condition is tried first, so the result does not depend on the order: today the order would change 33 of 1,218 cases.
- This was planned for after W3 because it needed a costly method. EQUATION-CHECK1's prover made it cheap: all 370 lists of cases took under a second, solving included.
- **Done when:** the 8 "weaker form" problems read as in §3, and no recorded list holds an impossible case that the prover can see.

**Part 3. The checker unfolds a problem itself**

**First, the conditions.** Before any step or simplification, the checker reads from the original problem everything that must hold for it to have a value: divisors, bases of negative powers, logarithms, even roots, tan, arcsin and arccos, with letters too. They stay to the end.

**Then a small table of exact steps,** each an "exactly when". Over ℝ, for any expression u and a value c without the unknown:

| Step | Exactly when |
|---|---|
| eᵘ = c | c > 0 and u = ln c |
| ln u = c | u = eᶜ |
| √u = v, where v may hold the unknown | v ≥ 0 and u = v² |
| ∣u∣ = v, where v may hold the unknown | v ≥ 0, and u = v or u = −v |
| sin u = c | −1 ≤ c ≤ 1, and u = arcsin c + 2πk or u = π − arcsin c + 2πk |
| cos, tan, their inverses, uⁿ and ⁿ√u with n ≥ 1 | the same way |
| sec, csc, cot, sinh, cosh, tanh, log with another base | written with cos, sin, eᵘ or ln first |
| P(g) = 0, a polynomial in one function | g is one of P's roots; if every coefficient is zero, every x where the problem has a value |
| N/D = 0 | N = 0 and D ≠ 0 |
| a·u + b = c, a and b without the unknown | a ≠ 0 and u = (c − b)/a, or a = 0 and b = c |

The full tables with every condition, over ℝ and ℂ, are in the handoff (§3.2 to §3.4), with the review's additions in the evaluation (§3).

- The table over ℂ is its own: every c except 0 for eᵘ, every c for sin and cos, and ±i excluded for tan.
- Inequalities use the matching table of intervals. Single points belong to it: −(sin x − 1)² ≥ 0 holds only where sin x = 1. Intervals that meet across the end of a period are joined.
- **The end of an unfolding** is a polynomial in x whose coefficients may hold letters and the whole numbers k. EQUATION-CHECK1's prover handles it. The condition on k (such as k ≥ 0) comes from an exact inequality.
- **Stays "Tested":** a condition that ties two whole numbers k together, one of degree 2 or more in k, and one with a letter that has no bounds. The solver answers none of these today.
- **Repeating answers** are compared family by family: k → mk + s takes one to the other. Digits at small k only suggest m and s, and the equality is proven for every k. The links also show which k are covered, so π/4 + πk/2 and four families with step 2π are the same.
- **Over ℂ, all roots must be there:** what is left is a polynomial in x with k in it, and the answer must give it as the product of all (x − root). For x² = w that needs both roots, and no branch of a root is ever chosen.
- The end is compared with the answer shown. Equal means proven. A difference at an exact value means "Verification failed" with that value: a value of the answer that does not solve the problem, or a solution that the answer does not have. Both are shown with proven bounds, never with digits. Anything undecided stays "Tested, not proven".
- **Expected:** counted by hand, about 60 of the 63 problems with nested functions or letters under a root or a sine unfold this way, and the 6 repeating answers with a value left out. Of the 82, about 15 stay "Tested": roots given by digits, a few of degree 3 and 4 with letters, and four over ℂ. **If a first trial reaches fewer than 45 of the 63, I stop and come back to you.**
- **Built (2026-12-24):** 69 of the 82 are proven now, 13 stay "Tested". No recorded answer is refuted, and none of 5,437 deliberately wrong ones is proven (`plan.md` in the dossier, Task 3).
- Simple problems (sin x = 1/2, eˣ = 5) go through the same table too, so the solver's own method no longer vouches for itself there. The existing check still runs before it, because it also reads the record of the steps.

**Part 4. One list of changed answers, and the page**
- About 150 of the 1,777 recorded problems should change their text, and about 65 their status. You get the full list, old beside new, and I re-record only after you agree.
- The Guide's pages on cases and on verification are updated, with examples run on the real engine. Playwright pictures at desktop and narrow width.
- **One order for the terms of a sum** (added by the owner on 2026-12-24, after the first list: "approved, do the steady order first"). Until then the terms stood in the store's inner order, which a small change can turn around: "2 + c" in one line, "c − 2" in the next. The owner chose "Textbook, pairs match":
  1. letters, the highest power first, then by the alphabet: a² − 2ab + b² + 4c;
  2. functions of letters: x + eˣ;
  3. a number, and after it letters in a divisor: 1 + 1/a;
  4. π and e: 1 + π/6;
  5. functions of numbers: 2 + ln 5;
  6. roots: a + √(r² − b²);
  7. the whole number of a family: π/2 + 2πk;
  8. what holds i: −1 + 2i, ln 5 + 2πki.
  - A positive term goes to the front where the first one has a minus (1 − 4a). In the outermost sum of a value, an even root, the whole number and i do not: x = (−b + √D)/(2a) stands beside x = (−b − √D)/(2a). A cube root has no such partner, so it does: ∛b − a.
  - Factors that are no letters have an order too: roots of numbers, sums, then the rest.
  - The order is only in the printer (`rezanova-display`, `printer/order.rs`). No value, no proof and no stored document changes.

### Second pull request

**Part 5. Large answers** (designed again on 2026-12-24, after measuring with the limit off)

What was found: eight benchmark problems are solved and checked, then thrown away for their size. Over 90 % of such an answer is one polynomial written again for every root. The page draws it again for every root too, and freezes: 1.8 s for Katsura-4, which is shown today, 4.4 s for 64 roots, 20 s for Katsura-6.

*Stored once*
- An answer gets a list `polynomials`, each as its integer coefficients. A root says which one it belongs to by its number in the list.
- This is for roots of polynomials with integer coefficients. Roots that depend on letters stay as they are.
- The checker reads each polynomial from the list and proves the same things as today: the polynomial is minimal, and the root's interval holds exactly one root of it.
- **The list is strict** (from the review): each polynomial stands in it once, in the order of first use, and every one is used. Its degree is at least 1, its last coefficient is not zero, and each number is written in one way only. Anything else is refused.
- The result format stays version 7. Equation answers are not saved anywhere yet, so no old answer has to be read.
- **Today's limit stays** (owner): 10,000 values and 640,000 bytes. All eight answers fit: the largest are Katsura-7 with 7,753 values and Chandrasekhar-7 with 6,845.

*Shown once* (owner: "option 1 is best")
- A polynomial gets a name when two or more rows of the answer would write it **and** its text is longer than 40 characters (without its " = 0"). All others stay as they are. One of more than 300 characters always gets a name, because the page needs the name to fold it.
- Each root then says "the 2nd smallest real root of p₁". At the end of the answer stands "p₁(x) = x⁶⁴ − 1312x⁶² + …", in the unknown it belongs to. In a system, several unknowns can share one polynomial; it is then written with a neutral letter, p₁(t), or the next free one of s, u, v, w and z.
- The rank counts all real roots of the polynomial, also those that the problem leaves out, as today. For x⁴ − 4x² + 2 = 0 with y² = x, the answer has only the 3rd and the 4th.
- The letter is p, or the next free one of q, P and Q when the problem uses names with that letter.
- Tapping p₁ in a row goes to its polynomial, and the keyboard does the same.
- "Copy LaTeX" and "Copy text" hold every polynomial in full, once.

*Folded* (owner: fold, with a loading sign, and never a frozen page)
- A polynomial whose text is longer than 300 characters is folded: "p₁: a polynomial of degree 64", with a **Show** chip. The chip says **Loading** with a turning ring while the polynomial is drawn, then **Hide**.
- The engine hands the polynomial over term by term, and the page draws a few terms at a time. The longest one (34,060 characters) takes 0.16 s in all, and its slowest term 5 ms. An open polynomial wraps over several lines instead of running off the screen.

*The page never freezes*
- An answer's first rows are drawn at once and the others in small steps, for the unchecked preview and for the checked answer alike.
- Target: no single step longer than 100 ms in the browser test, with an answer as large as Chandrasekhar-7. A step gets as many rows as fit in 14 ms at the speed of the one before.

*Work that was wasted*
- Writing an answer on the screen isolated all roots of each polynomial again, for every single root, proved each polynomial irreducible again, and found each root's digits six times (three styles, screen and copy). No answer was wrong; the work limit paid for it.
- Now a run remembers what it has proven. Each factor that our factoring returns is known to be irreducible, and the display gets the roots that the run has already isolated. Digits and position are found once per root.
- **Nothing gets weaker.** The second proof used the same code as the first. A polynomial that this run has not proven, as in a tampered answer, still gets the full proof.
- Measured on ten problems, with the same documents and the same rows, in billion units: Bacillus 11.9 → 2.0, Katsura-6 2.2 → 0.5, d1 10.6 → 5.2, Chandrasekhar-7 9.2 → 3.7. Katsura-7 stopped at the limit of 20 before; it finishes with 13.6.

*An answer that is still too large*
- The title is "Solved, but too large to show", and the text: "The answer was found and checked. It has 12,345 values, and the limit is 10,000." Today the page says "Equation could not be solved", which is false.

*With it, from the first pull request*
- Two golden answers in the new order of terms (they made main's `ci-linux` fail).
- `test:affected` also selects the tests that use the built engine when a Rust crate changes. It followed TypeScript imports only, so it could not name the golden corpus.

**What this does not touch:** History, Integration and Graphing; what is solved or proven; the order of the rows of solutions.

**Done when**
- the eight problems show their answers in the app, checked, within today's limits;
- no step of drawing is longer than 100 ms, with Show and Hide, at desktop and narrow width;
- every recorded answer says the same as before: 384 recorded lines change their stored form, and each one, written out again, equals the old one; two texts change, on a list the owner approved (the third of the first count has 39 characters);
- CI is green.

**Built, and measured on the real engine and page (2026-12-24)**
- All eight problems show their answers. The largest are as predicted: Katsura-7 with 7,753 values and 240,627 bytes, Chandrasekhar-7 with 6,845 and 218,494.
- The page with Chandrasekhar-7 (512 rows, 7 polynomials) is complete after about 2.9 s, and the longest step of its own work takes 72 ms. The browser test counts that work, from Chrome's trace: the time in which a page only waits, for a busy computer or for tiles drawn without a graphics card, is not a freeze of ours.
- Two longer steps had their cause outside Equation: the app made its notation setting anew at every render, so every formula on the page was drawn again. It is one value now, which helps every workspace.
- The Guide explains p₁, with an example, and the message for an answer that is too large.

## 6. Approaches considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| Where to tidy | after the checked answer, with a proof that both say the same | Inside each solving method: every one of them would change, and the checker's second run would use the same tidying code |
| How to prove nothing is missing | the checker unfolds the problem | The solver writes its steps: touches every route, and W3 plans certificates for all of them. Running the solver again: what we do now, it repeats the solver's mistakes |
| Large answers | each polynomial once, within today's limit | An own, higher limit (the first design): not needed once polynomials are shared, and alone it would freeze the page. One parametrization for all roots (RUR): larger in 5 of 6 measured systems |

## 7. Tests that keep it fixed

- **Wrong answers never proven:** the 4,644 changed answers of EQUATION-CHECK1, and new ones for every line of the table: a branch left out, a wrong side condition, k starting one too early or too late, a value added.
- **Gemini's cases:** its 18 test problems, its wrong answers and its wrong tidied lists. Today some are refused only because the solver runs again; the table must refuse them by itself.
- **Tidying never changes an answer:** old and new are compared at exact values inside every case of every recorded problem, beside the proof.
- **Fixed rule:** the same problem gives the same text every time, and with its letters renamed the same form. Tidying a tidied answer changes nothing.
- **Never slower without saying so:** tidying has its own work limit, set from measurements. When it runs out, the untidied answer is shown.
- **Large answers:** the 8 problems, one just above the limit, an answer whose list of polynomials was tampered with (another number, a changed coefficient, a polynomial left out, written twice or used by no root, a leading zero, a number written in another way, the values of two solutions exchanged), and a drawing test that fails on a long step.
- Deliberate breaks of each rule, as in EQUATION-CHECK1.

## 8. Risks

| Risk | What we do |
|---|---|
| A wrong line in the table would prove wrong answers | Few lines, each tested with wrong answers. Gemini's review found no wrong line; its missing conditions are in |
| "Shorter" can flip between similar problems | One fixed count that does not depend on the names of the letters, and a tie keeps the multiplied-out form |
| The table over ℂ is where mistakes hide (branches) | It is separate. A first numerical check of every line found no error; the build checks each on both sides of the cuts |
| The new shared crates | Nothing here builds number theory or any-precision numerics. Square factors of large numbers use today's code; the primes crate can replace it later |
| Many recorded answers change at once | One list, before anything is recorded |

## 9. Evidence

- Recorded answers: `crates/rezanova-equation/tests/vectors/responses.tsv`, 1,777 different answered problems, read on 2026-12-24.
- Impossible cases and repeated conditions: the engine's own prover over 370 lists of cases: 356 recorded ones and the 14 new benchmark problems. 2 cases were undecided. The measuring test was temporary and is not kept.
- Large answers: the measurements of EQUATION-CHECK1's [first handoff](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/gemini-handoff.md) (§3.3) and [evaluation](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/review-evaluation.md) (§4).
- The tables: about 1.1 million values and 397 random nested problems, with no error in a line (handoff §3.9). The test programs were temporary.
- The review's points: [evaluation](../../../.memory/sessions/2026-12/2026-12-24/2026-12-24__equation-tidy2/review-evaluation.md), with what was run for each.
- Papers read for the rules: Dolzmann and Sturm 1997, and Carette 2004 (evaluation §9).
- Rules and safety: [SIMPLIFY-DESIGN1](simplify-design1-spec.md) §4.1, §4.2 and §5, tier S1 with parts of S2 and one rule of S3. The table: [Gemini's second review](../../../.memory/sessions/2026-12/2026-12-23/2026-12-23__equation-check1/gemini-review-2.md), question 5, as evaluated.
