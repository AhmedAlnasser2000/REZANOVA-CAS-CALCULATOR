# SIMPLIFY-DESIGN1: evaluation of Gemini's outside review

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

Date: 2026-12-05. Input: Gemini's review of the handoff (§1 findings, §2 answers to the 13 questions, §3 citations). Each point was checked: the mathematics by hand, the citations against publisher, DOI, DBLP or arXiv records, and the code claims against the repository.

**Verdict:** a careful review. It found one real error in the rule table, two real gaps in certification, and one contradiction in the text. Nearly everything is adopted. Four points touch an owner decision or the product, and go to the user (§4). Three of its claims needed correcting (§3).

## 1. Findings (review §1)

| # | Finding | Checked | Outcome |
|---|---|---|---|
| 1.1 | √(a^c) → a^{c/2} under a > 0 is wrong over ℂ: a = e, c = 2πi gives √1 = 1 but e^{πi} = −1 | **Correct.** √(a^c) = a^{c/2}·(−1)^K with K = K(c Ln a), so the rule holds exactly when K is even; K = 0 (Im(c Ln a) ∈ (−π, π]) is a sufficient condition | **Adopt.** ℝ: a > 0 and c real. ℂ: a ≠ 0 and K(c Ln a) = 0 proven, else refuse. Also adopted: e^{c Ln a} → a^c over ℂ for every a ≠ 0, by the definition of the principal power; √(u²) → \|u\| stated for real u only. |
| 1.2 | Brown's solution formula construction (1999) needs a CAD with its projection factors; W3 builds single-cell CAD and NuCAD, which are not that | **Consistent with the sources.** Brown's construction works on a truth-invariant CAD and builds from its projection factor set, adding factors when that set is not enough. Brown's Open NuCAD (ISSAC 2015) is a different decomposition. The exact word "full" was not confirmed. | **Adopt, as a conservative scope.** Brown's method runs only on a CAD built with its projection factors, inside L1's own budget for few parameters. With NuCAD or single cells, each cell's own description is the formula, simplified by Dolzmann–Sturm. |
| 1.3 | Expanded canonical polynomials hide factors that √(u²) or √(c·u) must match (L60, L651) | **Correct**: a real gap in the handoff | **Adopt.** Where a polynomial sits inside a radical, a power or a denominator, L0 adds its square-free factored form with its integer content to the same e-class, certified by multiplying back. Content comes out of radicals before rational cancellation, so (−2 ± √(4 − 4a))/(2a) becomes (−1 ± √(1 − a))/a. |
| 1.4 | Leakage between colors; proofs; merges made by the e-class analysis are unlogged | **Correct and important.** An analysis merge (two classes whose canonical polynomials agree) is a step the trace never records, so replay could not check it. | **Adopt:** every union-find edge carries its color and its reason; the checker checks that each edge's color is the case's own or its parent; analysis merges are recorded as identities, checked by LHS − RHS = 0; traces are shortened greedily (Flatt et al., FMCAD 2022). *Colors against per-case copies is question 1 in §4.* |
| 1.5a | Zippel's 1985 proof has a lacuna, filled by Landau; for √(a ± √b), Jeffrey–Rich is simpler; Blömer for bounded-degree radicals | **Confirmed:** Landau's note "fills a lacuna" in Zippel's proof and shows the condition is also necessary | **Adopt:** the classical depth-two formula (Jeffrey–Rich) first; BFHT for square roots; Blömer for depth two over real or bounded-degree radicals; Landau for the general case. Zippel is cited with Landau's note. |
| 1.5b | Parametric denesting (√(a² + 2a√b + b) = a + √b for a, b > 0) cannot be certified by a minimal polynomial | **Correct:** a real gap in the handoff | **Adopt:** certified by T′² = T² as an identity over the kernels, and T ≥ 0, T′ ≥ 0 under A ∧ C, proven with each radical as a new variable s, s² = radicand, s ≥ 0 (a semi-algebraic check). |
| 1.6 | §4.8 keeps partial results, §6 discards them | **Correct:** a contradiction | **Adopt:** Stop or the memory maximum discards everything, because when the user presses Stop is not deterministic. A deterministic budget running out keeps every layer's certified results. |

## 2. Answers to the questions (review §2)

| Q | Gemini's answer | Outcome |
|---|---|---|
| 1 Colors | For 2–12 cases, copying an e-graph saturated under A once per case is simpler, with no leakage. If colors stay: a flat tree (A, then one child per case), edges tagged. Read egglog (PLDI 2023). | **To the user (§4 question 1):** it changes owner constraint §2.4. egglog is noted as background. |
| 2 Certificate | Trace replay is necessary, not sufficient: it trusts the rule table. Add re-substitution and a certified ball evaluation of T − T′ at a sample point of each cell. | **Adopt.** The simplified answer goes through the existing verifier again. Ball evaluation at several fixed sample points per cell is a **refutation** check: a ball excluding 0 stops the rewrite; a ball containing 0 proves nothing. Each rule-table entry gets its own derivation and planted-fault tests. |
| 3 Conditions | Run the standard simplifier always; the Gröbner simplifier for equations in a conjunction; the tableau simplifier under a tight budget; Brown only with a projection-factor CAD and a disjunction of cells | **Adopt.** Redlog's manual confirms all three simplifiers. That the 1997 paper itself presents all three was not confirmed, so the spec cites the manual for the Gröbner and tableau simplifiers. |
| 4 Factoring | For degree ≤ 6 and ≤ 5 variables, dense methods (Lecerf 2007 and 2010, or Wang's EEZ) before Monagan–Tuncer; exact multiplication proves a factorization, not irreducibility | **To the user (§4 question 4)**, because W2's roadmap row names Monagan–Tuncer. **Declined for the simplifier:** an irreducibility certificate is not needed for safety. Any certified factorization is a valid rewrite, and a missed factor only means a less tidy answer. |
| 5 Constants | Sound. Refinements: {1, ln p₁, …} independent over ℚ̄ (Baker 1966); e^{αᵢ} independent over ℚ̄ (Lindemann–Weierstrass); rational powers of e on one generator e^{1/D}; honest limits | **Adopt.** The mathematics checks out. My addition: ln(−1) = iπ is a logarithm of an algebraic number, so Baker also separates π from rational combinations of ln p. |
| 6 ℂ branches | Not every rule reduces to polynomial signs. √u·√v needs arg u + arg v ∈ (−π, π], which is semi-algebraic. (u^p)^q with complex p is transcendental. A set rule: {±√(u²)} = {±u} with no branch check | **Adopt.** Power rules over ℂ are limited to rational exponents, where the condition is a sector condition (semi-algebraic); complex exponents wait for W4's certified balls, else refuse. The ± rule is adopted. It also fixes bookmark §5.3, where (−1 − 2x)² − 4x(3 − 3x) = (4x − 1)². |
| 7 "Simpler" | Penalise radicals in denominators as a tie-breaker; ln by default, log_b only when the input used it with b ∈ {2, 10} | **Adopt the tie-breaker.** **Adopt ln by default; decline the {2, 10} limit as arbitrary.** log_b is printed only where the user's own input used that base, as an L4 display preference. |
| 8 Stored or shown | Keep the proposal | **Adopt.** |
| 9 Case merging | Never merge different set shapes; merge equal representations that stay defined at the boundary | **Adopt.** Equation does not display multiplicities, so the multiplicity guard is not needed. |
| 10 Root binders | Degree ≤ 2: always radicals. Degree 3–4: never a complex radical for a real root in Real mode (*casus irreducibilis*), and a size limit of about 30 nodes, with "Show radical form" | **To the user (§4 question 3):** it decides what users see. It fits W5's planned "radical display setting". |
| 11 Trigonometry | Only special-angle values, parity and principal-range normalisation, and merging shifted families into one progression | **Adopt.** The TypeScript engine already merges half-infinite affine families into one residue class (`mergeAffineFamilies`); merging two residue classes into one of half the period is new. Over ℂ, arccos(−u) = π − arccos u and the parity rules are marked "to confirm" on the branch cuts. |
| 12 Testing | Idempotence, determinism under shuffled orders and hash seeds, budget sweeps, ball fuzzing of every changed answer; open systems as offline oracles | **Adopt the tests.** The oracles go to the user (§4 question 2). |
| 13 Missing | Pruning definedness conditions already implied (kT ≠ 0); equation propagation by Gröbner reduction; content before cancellation; the ± set rule; parametric denesting; a budget proportional to the decision's work | **Adopt all six.** The budget numbers are measured in S1. |

## 3. Corrections to the review

- **"Singher & Itzhaky remains an unpublished preprint":** only partly true. The same authors published their colored e-graph implementation, Easter Egg, at FMCAD 2024 (peer-reviewed). The spec cites both.
- **Landau's note** is pp. 41–45 in Crossref; the review says 41–46.
- **Calcium's ISSAC 2021 DOI and pages** were not confirmed. Calcium's licence was LGPL 2.1+ as a standalone library; it is now part of FLINT. The review says LGPL-3.0+.
- **QEPCAD B's licence** is a permissive notice (use, copy, modify, distribute, keeping the notice): close to the review's "MIT/BSD-style".

## 4. Points for the user, and the decisions (2026-12-05)

1. **Colors or copies (owner constraint §2.4).** Colored e-graphs as decided, or one copy of the base e-graph per case. **Decided: copies first;** colored e-graphs only if measurement needs them.
2. **Outside systems as test oracles.** FLINT/Calcium, REDUCE/Redlog, QEPCAD B and SymPy, run as separate programs, never linked or shipped. **Decided: an offline harness,** manual or scheduled, outside per-pull-request CI.
3. **Root binders to radicals by default:** Gemini's rules, or keep rₖ unless the user asks. **Decided: Gemini's rules,** with "Show radical form" otherwise.
4. **Factoring for W2:** the roadmap names Monagan–Tuncer; the review recommends dense methods for the simplifier's sizes. **Decided: plan both in W2,** chosen by measurement when W2 is planned.

The user approved the resulting specification (`docs/architecture/equation/simplify-design1-spec.md`) the same day.

## 5. Citations checked

| Citation | Record |
|---|---|
| Flatt, Coward, Willsey, Tatlock, Panchekha, *Small Proofs from Congruence Closure*, FMCAD 2022 | pp. 75–83, doi:10.34727/2022/isbn.978-3-85448-053-2_13, arXiv:2209.03398 ✔ |
| Zhang et al., *Better Together: Unifying Datalog and Equality Saturation*, PLDI 2023 | PACMPL 7 (PLDI), Art. 125, doi:10.1145/3591239, arXiv:2304.04332 ✔ |
| Brown, *Open Non-uniform Cylindrical Algebraic Decompositions*, ISSAC 2015 | pp. 85–92, doi:10.1145/2755996.2756654; arXiv:1403.6487 ✔ |
| Bradford, Davenport, *Towards Better Simplification of Elementary Functions*, ISSAC 2002 | pp. 16–22 ✔ |
| England, Bradford, Davenport, Wilson, *Understanding Branch Cuts of Expressions*, CICM 2013 | LNCS 7961, pp. 136–151, arXiv:1304.7223 ✔ |
| Landau, *A Note on "Zippel Denesting"*, J. Symbolic Comput. 13(1), 1992 | doi:10.1016/0747-7171(92)90004-N, pp. 41–45 (Crossref) ✔; the lacuna claim ✔ |
| Jeffrey, Rich, *Simplifying Square Roots of Square Roots by Denesting*, in Wester (ed.), *Computer Algebra Systems: A Practical Guide*, Wiley 1999 | ✔ (SymPy's `sqrtdenest` cites it) |
| Blömer, *Denesting by Bounded Degree Radicals*, ESA 1997 (LNCS 1284, pp. 53–63); Algorithmica 28(1):2–15, 2000 | ✔ (DBLP) |
| Lecerf, *Improved Dense Multivariate Polynomial Factorization Algorithms*, J. Symbolic Comput. 42(4):477–494, 2007 | doi:10.1016/j.jsc.2007.01.003 ✔ |
| Lecerf, *New Recombination Algorithms for Bivariate Polynomial Factorization Based on Hensel Lifting*, AAECC 21(2):151–176, 2010 | ✔ |
| Johansson, *Calcium: Computing in Exact Real and Complex Fields*, ISSAC 2021 | paper and talk ✔ (arXiv:2011.01728); DOI and pages not confirmed |
| **Added:** Singher, Itzhaky, *Easter Egg: Equality Reasoning Based on E-Graphs with Multiple Assumptions*, FMCAD 2024 | doi:10.34727/2024/isbn.978-3-85448-065-5_13 ✔ |
| **Added, background only:** Hou, Laddad, Hellerstein, *Towards Relational Contextual Equality Saturation*, arXiv:2507.11897 (2025, early work) | ✔ |
| Hermite (1873), Baker (1966), Lindemann–Weierstrass | standard theorems; the mathematical use checked |
