# W3a · Gemini's review of the progress handoff, checked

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

The handoff is `docs/architecture/equation/w3a-progress-handoff.md` (2026-12-25). Gemini's reply is kept word for word in `gemini-review.md`. **Gemini did not see our code**, so every statement it makes about our code is a guess from the handoff.

**How each claim was checked:**
- by running our solver and checker: a probe built from the branch at its current state, with root counting and the 150M proof limit, at page limits;
- with exact computer algebra: sympy 1.14, Python scripts in the scratchpad's `gemchk/`;
- by a researcher who opened the cited papers on arXiv. Its report is `literature/gemini-citations.md`, and it lists the papers it could not open.

## 1. The letter-name problem (§4 of the handoff)

| Claim | Verdict | Evidence |
| --- | --- | --- |
| The cause: in the order b, c, x, the leading coefficient of D′ in x is −4b, which adds the split b = 0; disc_b(D′) = 16(x² − 3c)³, so eliminating b first stays rational | **Right** | Both identities checked exactly |
| A name-invariant order of the letters, in the checker **and the solver**, removes the dependence | **Right for the checker; for the solver it changes recorded answers** | Any order gives a valid proof (§1.3 below). In the solver, the order shapes the cases, so every answer on the decomposition route could change its form. That conflicts with decision 10 (answered problems keep their answers). Owner's decision |
| Brown's heuristic was best on 64.3% (1,107 of 1,721), sotd on 60.4%, ndrr on 50.7% (Huang et al. 2014) | **Numbers right, citation wrong** | They are in **Table 4**, not Table 3. "Optimal" means the fewest cells among the three heuristics' own choices, not the best of all orders. The sixth author (Bridge) is missing |
| Ties broken by a name-invariant signature; identical signatures mean the problem is symmetric under the swap | **The second half is wrong** | a²b + c²: a and c have the same exponents per term ({2, 0}), but swapping them gives c²b + a². A tie can still be decided by names. Whatever tie rule is used must be checked for this |
| sotd over the full projection (Dolzmann, Seidl, Sturm 2004) | **Confirmed from secondary sources only** | Three papers describe it so; the paper itself could not be opened |
| del Río and England 2022 (CASC, LNCS 13366, 300–317) | **Right** | Their heuristic breaks ties by variable position, which depends on the names |
| The checker should not avoid the solver's order (our quantifier checker uses another one) | **A design choice, not an error** | The independence was chosen in EQUATION-CHECK1. Owner's decision |
| (b)+(c): a partition check in the letters alone, then each case on its own, with linear case equations substituted and the rest used as equational constraints | **Sound** | Davenport, Nair, Sankaran and Uncu 2023 has **no Theorem 3.4**. With one equation, only the top projection is reduced (Theorem 3.3). With several equations, the reduction applies at the top k levels in a row, under conditions (§5, Theorems 5.1–5.2). This is a redesign of the checker. Owner's decision on when |
| §1.3: any order of the letters is sound for the checker, except for a numbered-root condition, which needs its polynomial delineable | **Right** | |
| §1.4: a two-way merge of a group into another whose formula takes its values (0 = r₁ at the origin) | **Sound** | It is the existing join rule, both ways, with a formula evaluated on the cell |
| §1.5: keep the strict letter-name rule | **Owner's decision** | |

## 2. "Critical bugs" in §3

| Claim | Verdict | Evidence |
| --- | --- | --- |
| **Bug 1:** the symmetric step reads multiplicities at one point of a case where they can change; x + y + z = 0, xy + yz + zx = 0, xyz = a would be wrong or incomplete | **Not reproduced, but valid in principle** | That system is answered and proven: a = 0 gives (0, 0, 0), otherwise no solution. So are three variants that only the symmetric step can take: x² + y² + z² = 0, (x + y + z)² = 0, and (x + y + z)² = 9 with xy + yz + zx = 3 and xyz = a; the last one is correct but takes 258 s through the general route. Even so, our design's sentence that multiplicities do not change within a case is not guaranteed for merged cases. **A guard is needed:** the step must refuse unless the case fixes the multiplicity pattern |
| **Bug 2.1:** non-monic degree drop, a x³ + bx + c at a = 0 | **Not present** | Answered and proven, the same as Gemini's own answer; so is cx³ + bx + a |
| **Bug 2.2:** S₁ ≡ 0 (two double roots, a triple root) | **Not present** | Formulas are taken from S₁ only where it is the first nonzero; elsewhere the roots stay numbered. x⁵ − 5ax³ + 5a²x − b is proven; x⁴ − x² + ax + b is tested and agrees with the exact root count at all 720 points checked. **An improvement:** Caravantes et al. §3 give formulas for the other patterns (confirmed) |
| **Bug 2.3:** a pole meeting a double root, (x³ + ax + b)/(x − m) | **No wrong answer** | Refused today, with its reason. (x⁵ + a)/(x − m) is proven |
| §2.3: linear unknowns lose a free unknown, or flip an inequality | **Not present** | ax + b = 0, x + y > 0, y² = a is proven and matches Gemini's answer (x > 0, y = 0 at a = b = 0); ax = 1, x > 0 gives x = 1/a for a > 0 |
| §2.4: subresultants of f and f′ cannot count roots with g > 0; use stha_j(f, f′g) | **Right in substance; its fix is incomplete** | Those coefficients give only #{g > 0} − #{g < 0} (a Tarski query). An exact count also needs the query for g² (Lombardi, Perrucci and Roy, arXiv:1404.2338). The problem is refused today, with no wrong answer |

## 3. §5 questions

| Claim | Verdict | Evidence |
| --- | --- | --- |
| Q5: Vieta by reduction (the classification of T³ − aT² + bT − c, the identity, the orders) is sound; the four tested systems need only a linear substitution and a quadratic | **Sound** | The classification must be of the root multiset (Bug 1). This is a checker extension. Owner's decision on when |
| Q6: **our research note was wrong.** ∀x (x⁴ − x² + ax + b ≥ 0) ⇔ b ≥ 0 ∧ Δ ≥ 0 ∧ L ≤ 0, with L = 2 − 8b − 9a², and no numbered root is needed once L is a candidate | **Right** | 549 exact points, including the curve Δ = 0, with no difference. It also follows from Hong's published answer for x⁴ + px² + qx + r (p = −1: its second branch needs b < 0). lc(S₁) = 4(9a² + 8b − 2) |
| Q6: x³ − 3x + a = 0 ∧ x > b truly needs a numbered root (or derivatives) | **Right; its example pair is wrong** | (0, −2) and (0, 1) differ in the sign of b, which Lazard's projection includes as a trailing coefficient. But 280 other pairs agree in every sign and differ in their answer, for example (−27/16, −3/8) has 1 solution and (−3/4, −5/2) has 3. **This is the real problem for decision 12.** Today it is refused |
| Q6: "the largest root" is not enough; the k-th root is needed; root_k counts distinct roots in ascending order | **Right** | Our condition kind already carries an index (decision 12). Distinct roots: Nalbach et al. 2024 (with Brown), Definition 2.3 |
| Q6: delineability guard for a numbered-root condition | **Right** | Planned as the checker's numbered-root end |
| Q7: in degrevlex with the letters as variables, {x² − a⁴, x³ − b⁴} is already a basis and hides a⁴x − b⁴ | **Right** | Checked: the lex basis contains a⁴x − b⁴. **Fix taken:** a block order, unknowns before letters |
| Q7: Kapur, Sun, Wang 2013 "JSC 52", "verified via arXiv:2611.26457" | **Citation wrong** | The right reference is JSC 49:27–44. arXiv:2611.26457 is a 2026 paper about a Macaulay2 package. JSC 52 is another paper by the same authors |
| Q8: one transcendental constant always ends; π and e together end unless a relation holds, and then the run stops | **Right** | Agrees with our note `literature/constants.md` |
| Q8: an algebraic constant by its equation and sign alone is ambiguous (2 + √2 and 2 − √2 are both positive) | **Right** | **Fix taken:** an isolating interval with rational ends, or one letter per radical (√2: p² = 2, p > 0) |
| Q9: one case per answer, its condition a disjunction ("If C₁ or C₂"), instead of disjoint cases with negations | **A display choice** | Owner's decision |

## 4. The ten problems, on our solver

| # | Problem | Ours | Agrees with Gemini's answer |
| --- | --- | --- | --- |
| 1 | x + y + z = 0, xy + yz + zx = 0, xyz = a | proven | yes |
| 2 | four unknowns, e₁ = e₃ = 0, e₂ = a, e₄ = b | tested, 29 s | yes in every case count; **the values are cluttered** (`0√(−2a)`, `√(−2a)²`, `w/2 − w`) |
| 3 | x² + y² = a, xy = b | proven | yes; numbered roots where Gemini has √b |
| 4 | a x³ + bx + c (and cx³ + bx + a) | proven, both | yes |
| 5 | x⁵ − 5ax³ + 5a²x − b | proven | yes; numbered roots where Gemini has formulas |
| 6 | x⁴ − x² + ax + b | tested | yes (720 exact points); numbered roots where Gemini has formulas |
| 7 | (x³ + ax + b)/(x − m) | refused | — (Gemini's answer checked by hand; usable as a test) |
| 8 | x³ − 3x + a = 0, x > b | refused | — (needs the numbered-root condition) |
| 9 | ax + b = 0, x + y > 0, y² = a | proven | yes |
| 10 | y² = cx + a, x + by = 1, both letter orders | tested, both | yes |

**Our own findings from these runs:**
- **Problem 2's values are cluttered.** This is W3a's new route, since the system was refused before. The values must be tidied: 0·u, √(u)² where u ≥ 0 is known, and w/2 − w.
- **(x + y + z)² = 9, xy + yz + zx = 3, xyz = a** is correct, but it takes 258 s natively and stops at the page's work limit. The symmetric step leaves it to the general route.

## 5. What is decided, and what goes to the owner

**Taken as plain fixes (my call, recorded):**
- the symmetric step refuses unless a case fixes the multiplicity pattern;
- problem 2's values are tidied;
- hidden linear equations use a block order;
- an algebraic constant gets an isolating interval;
- the numbered-root condition carries any index k, and x³ − 3x + a = 0 ∧ x > b is its real problem;
- the research note on solution formulas is corrected.

**For the owner:**
- the letter order: the checker only, also the solver's new routes, or everywhere;
- when to rebuild the checker by cases (partition, per-case substitution and equations, reduction certificates for Vieta and the tested systems);
- the letter-name test's rule;
- disjunctions inside one case.
