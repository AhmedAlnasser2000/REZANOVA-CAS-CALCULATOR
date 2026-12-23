# Evaluation of Gemini's reply on the equation checker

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


Date: 2026-12-23. Every point below was checked in the code on `main` (`33591108`), by running the real engine, by computer algebra, or in the papers. No project file was changed. The planted bugs and the early exit exist only in a scratch copy of the engine.

## 1. The 46-second system

> x + 9y = 6z, 6x + y = 9/(xy), x ≠ z − y, y ≠ 0

It reproduces exactly: 9,160,154,896 units of work, the number Gemini quotes.

| Gemini's claim | Verdict | Evidence |
|---|---|---|
| The answer is correct, and the simpler forms it derives are right | **Right** | Checked by computer algebra: the elimination, 4y(y + 6)(y² − 6y + 36), and the single active exclusion y³ = 75/23 on one branch |
| A bad elimination choice is involved | **Right** | Eliminating z by hand: 626,190 units. Only 2 of the 6 ways to name the letters are slow |
| The unexpanded root and the repeated exclusions burned the time | **Wrong** | Removing both exclusions changes the work by less than 0.01%. Checking takes under 0.1 s of 34 s |
| "Missing factorization" is the cause | **Wrong, almost the reverse** | 98.7% of the work is inside factoring: a cubic factored over a number field |

**The real cause.** The solver first tries a route with a fixed letter order. Here that route gives a cubic in y with z as a parameter. It decides the cubic completely, sees that the answer would need roots of degree 3, refuses, and throws the result away. The better route, which already chooses its free letter by degree, runs only after that refusal. The discarded attempt costs 9,159,416,998 units, 99.99% of the run.

**Experiment.** I made the first route stop at once when its equation is irreducible with degree 3 or more. The run drops to 738,713 units (10.3 s to 0.07 s, native build) with an identical answer. On 50 small systems all answers stayed identical. Ten of them took over 1 s before, and none more than 0.2 s after.

**Caution.** That simple rule is not the final fix. An equation such as y³ = z has the acceptable answer ∛z, so the real fix should choose the better route first.

### Gemini's five "required mid-solve fixes"

| Proposal | Status |
|---|---|
| Factor after every step | **Partly there.** CAD, one-parameter cases, products and system splitting already factor. The case list with several parameters does not |
| Simplify square roots during solving | **Valid gap,** already on our roadmap. It improves the answer's form, not this run's time |
| Better elimination order | **Valid.** The rule exists but only in the second route |
| Share equal expressions in memory | **Already there** |
| Split the work count by phase | **Already there** as a developer tool; it found the cause above |

## 2. The checker: Gemini's most important points

**2.1 A case can be shown as verified without ever being tested. Confirmed, and wider than Gemini says.** With several parameters the checker samples values from −2 to 3 and solves again with the same code. If no sample falls in a case, it says nothing.

I planted a bug that turns "no solution" into "all real numbers" on a boundary:

| Equation | Boundary | Result |
|---|---|---|
| (a − 2)x = b | a = 2 | caught |
| (a − 5)x = b | a = 5 | **shown as verified** |
| (a² − 2)x = b | a² = 2 | **shown as verified** |
| (ac − 7)x = b | ac = 7 | **shown as verified** |

In 7 of 13 small problems I wrote, at least one case was never tested. In our 278 ordinary benchmark problems this never happens, but only 6 of them have several parameters.

**2.2 A forgotten isolated point passes. Confirmed.** For y² = x²(x − 1), today's checker rejects the correct answer. With a planted bug that forgets the point (0, 0), it accepts the incomplete one.

**These are gaps in the checking.** I found no wrong answer from the unmodified solver.

**2.3 The hole for undefined conditions in our §5.1. Valid for the text of the draft.** Our prover already requires nonzero denominators, and every case condition I could produce was a polynomial. The final design must still state the rule, because constraints on pieces do contain fractions and roots.

**2.4 Splitting one case into several.** Logically right, but our step that applies assumptions only drops, shortens and merges cases. We can support it later.

**2.5 The solver should say how it derived the short answer.** Worth adopting for independence. Cost is not the reason: the diode needs only 7 × 2 comparisons.

## 3. Methods and certificates

| Claim | Verdict |
|---|---|
| Signs of factors first; replace a quantity by one new letter when a parameter occurs only there | **Right, adopt.** General, and it settles the diode by hand-sized steps |
| The diode and sphere-plane certificates | **Right,** both identities verified |
| Completing squares certifies all our B1 examples | **Right,** all 8 verified (two are the same equation) |
| Skip Fourier–Motzkin, use the simplex method for linear conditions | **Reasonable.** Later, if needed |
| Virtual substitution is complete for degree ≤ 2 | **Needs care.** The degree can grow: from x = y² and x² + y = 2, removing x leaves y⁴ + y = 2 |
| Coverings (CAlC) are complete for all polynomial conditions | **Not as published.** The paper calls its implementation "technically incomplete" in rare cases. Our CAD uses Lazard's projection, which has no such gap. Replacing it is not urgent |
| No small certificate exists for several-variable CAD | **Broadly right.** A 2022 paper presents single cells as a proof system, a useful starting point |
| The signs of the leading minors of the Hermite matrix always give the number of real roots | **Not in general.** diag(0, 1) and diag(0, −1) have the same leading minors and different signatures. The published method assumes that no minor vanishes identically |
| Prove the case list with the solver's own split tree | **Right for the several-parameter route,** which already splits on signs. Other routes need their own proofs |
| Three verdicts | **Right.** SMT solvers answer sat, unsat or unknown, and can give the reason |

The time estimates in weeks have no stated basis, so I ignore them.

## 4. Large answers

| Claim | Measured |
|---|---|
| Coefficient lists give "10x–30x" smaller files at once | **1.5x to 10.6x** on seven real answers, including the gain from storing each polynomial once |
| One RUR is smaller than a polynomial per coordinate | **Not on our cases.** It was larger in 5 of 6 systems, and 3.8 times larger for d1 |
| Today's format loses the pairing of coordinates | **Wrong.** Solutions are stored as complete points; Gemini's own test 8 passes |

**Adopt:** each polynomial once, as a list of coefficients. **Do not adopt:** RUR storage as the way to save space.

## 5. Gemini's eight tests on today's engine

| Test | Result |
|---|---|
| 1 Motzkin curve | Correct, all four points. Shown oddly as "x = 1, y ∈ ℝ, y = 1" |
| 2 Whitney umbrella | Correct, with the part for z < 0 |
| 3 (a² − 2)x = b | Correct, but two of its three cases were never tested (see 2.1) |
| 4 (x² − 1)/(x − 1) = a | Correct |
| 5 √(x + a) = −x | "Not solved yet" |
| 6 ln(x − a) + ln(x + a) = ln b | "Not solved yet" (run without the assumption b > 0) |
| 7 √(a²x²) = a, a > 0 | "Not solved yet" |
| 8 x² = 2, x = y | Correct |

Tests 5 to 7 are missing solver abilities, not checker faults.

## 6. Citations

- **Our handoff had a wrong number.** We gave arXiv:2004.04034 for the coverings paper. That number is "New Opportunities for the Formal Proof of Computational Real Geometry?". The coverings paper is [arXiv:2003.05633](https://arxiv.org/abs/2003.05633). Gemini repeated our number and marked it "(checked)", so its "(checked)" labels cannot be relied on.
- **"Purely algebraic" sums of squares, Magron and Safey El Din 2021.** Wrong description. [That paper](https://arxiv.org/abs/1811.10062) uses a numerical optimizer followed by exact repair. The gradient-ideal method is a [different paper](https://arxiv.org/abs/2107.11825), with Vu.
- **The distance method, Safey El Din and Schost 2003.** [That paper](https://cs.uwaterloo.ca/~eschost/publications/p32-safey.pdf) uses polar varieties and random changes of variables, which conflicts with our rule of identical runs.
- **Parisse for compact storage.** The [paper](https://arxiv.org/abs/2106.10912) is about certifying the RUR, not storing it.
- **Confirmed:** [Li, Passmore and Paulson](https://arxiv.org/abs/1506.08238), [Nalbach and Kremer](https://arxiv.org/abs/2411.03070), [Le and Safey El Din](https://arxiv.org/abs/2011.14136) (my addition, for the minors), [the proof-system paper](https://arxiv.org/abs/2212.09309) (my addition), [the three-valued answers of SMT solvers](https://cvc5.github.io/tutorials/beginners/outputs.html).

**Limits of this check.** I read the abstracts and the passages these points depend on, not whole papers. I did not verify the SV-COMP rules, the Isabelle, Coq and Lean remarks, or the papers on comprehensive Gröbner systems. Timings are single runs; the work counts are exact and repeatable.

## 7. Suggested order

1. **The wasted route** (the 46-second case): small, general, and it changes no correct answer in the tests so far.
2. **An honest "Verified":** the third verdict; every case tested at one exact point or marked "Not checked"; constraints respected; a proof that no point is missing.
3. **Fault A:** proofs instead of the grid, using factor signs first, then completed squares, then CAD.
4. **Fault D and the form of answers:** impossible pieces, always-true exclusions, square factors under roots.
5. **Fault C:** each polynomial once, as coefficients, with separate limits.
6. **Benchmark:** more problems with several parameters, and the letters of each system renamed.
