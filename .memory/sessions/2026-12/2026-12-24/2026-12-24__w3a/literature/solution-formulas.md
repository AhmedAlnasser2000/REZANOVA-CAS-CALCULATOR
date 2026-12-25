# Solution formulas from a CAD in the letters: when do signs suffice, when is a root bound needed?

> **Correction (2026-12-25, after Gemini's review; checked by claude / claude-opus-5-5 / opus-5.5):** this note says ∀x (x⁴ − x² + ax + b ≥ 0) needs a numbered root with two letters. That holds only without root-counting polynomials. With L = 2 − 8b − 9a² (lc(S₁) = −4L) and Lazard's trailing coefficient b among the candidates, the answer is b ≥ 0 ∧ Δ ≥ 0 ∧ L ≤ 0: it follows from Hong's published answer for x⁴ + px² + qx + r at p = −1, and agrees with the exact answer at 549 points. A problem that truly needs a numbered root (or derivatives) is x³ − 3x + a = 0 ∧ x > b: (−27/16, −3/8) and (−3/4, −5/2) agree in the signs of 4 − a², b³ − 3b + a, a and b, and have 1 and 3 solutions. See `../review-evaluation.md`.

Researcher's notes, 2026-12-25. Research only; no repository file was changed.

## Status tags used below

- **[READ: source]**: I read this in the full text of the source named.
- **[SNIPPET]**: I saw this only in a search-engine result snippet. I could not open the page, so treat it as a lead and not as a verified citation.
- **[CHECKED]**: I verified it myself with exact arithmetic (sympy 1.14 / Python fractions), or with 40–60-digit numerics where the notes say so. The scripts are in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/`.
- **[OWN]**: my own reasoning or proof. I found no source for it.

Access problems. The primary papers (Hong 1992, Brown 1999, Brown 2001, Coste–Roy 1988, Collins 1975, Brown–Davenport 2007) are on hosts that the session refuses, namely dl.acm.org, usna.edu, link.springer.com and the Rennes pages. ScienceDirect and ResearchGate answered HTTP 403 to every request, including the open-archive PDF links. So for questions 1–2 I report what accessible papers say about these works, mostly arXiv papers that summarise them, and I mark it that way. Everything in the examples was recomputed by me.

Context from the repository, which I read but did not change. `crates/rezanova-equation/src/core/cad/projection.rs` uses **Lazard's projection**: leading coefficient, trailing coefficient, discriminant and pairwise resultants of a square-free coprime basis. It uses the Nair–Davenport–Sankaran reduction when there is an equational constraint at the top level. The examples below are computed with that operator. For contrast they also use the McCallum projection (all coefficients), the Brown–McCallum projection (lc, disc, res) and the Hong 1990 projection (leading coefficients of the reducta plus all principal subresultant coefficients, psc).

---

## 1. Hong 1992: simple solution formula construction

- **[SNIPPET]** (search results for the ACM and Springer pages of Hong, ISSAC '92 pp. 177–188, reprinted in Caviness–Johnson 1998): the construction works from the projection factors only. Truth values over the signatures are treated as a logic function with the values true, false and "don't care", which is three-valued minimisation of a Boolean formula. Hong's construction *assumes* that the projection polynomials are enough to separate true from false cells. A later summary said: "Hong's constructions assumed that the available polynomials in a CAD are sufficient to generate output formulae".
- **[SNIPPET]** In the same summaries, Collins' **augmented projection** is the earlier guaranteed method: "a sufficiently large set of polynomials such that their signs alone could distinguish true and false cells".
- **[READ: Nalbach & Kremer, "Extensions of the Cylindrical Algebraic Covering Method for Quantifiers", arXiv 2411.03070v2, §5.2]**: "We compute the augmented projection of P, that is the closure of the CAD projection and partial derivatives w.r.t. the respective main variable, as described in [Collins 1975, p. 144]. This projection yields a CAD that is projection definable [Brown thesis, Definition 3] … all derivatives are delineable in the respective lower-level cells, meaning that the resulting formula is cylindrically arranged." In the next item: "Using techniques from [Brown thesis], we can … reduc[e] the amount of derivatives that are added … not all derivatives are necessary for obtaining a projection-definable CAD."
- **[READ: R. Chen, "A geometric approach to CAD", arXiv 2311.10515, §6.3.2]**: "Collins's original CAD can be refined to give a polynomial-only description of the cells, using more polynomials (APROJ, the augmented projection in [Col75]) and Thom's Encoding."
- **[READ: Davenport & England, "Recent advances in real geometric reasoning", arXiv 1504.06484, §4]**: a lifted branch is described as "that branch of p … which, above the sample point … has the (unique) root in (β, γ)". This "is not a statement of L_RCF … by Thom's Lemma [CR88], we can describe this branch in terms of the signs of p and its derivatives, but … these derivatives are in the Collins projection, they are not in the McCallum projection … we can just add these (as described in [Bro99] …)". *Caution [OWN]:* the paper says the added derivatives are not needed for projection. That holds only where the derivative is already sign-invariant on the cells that use it. Example C below shows a case where it is not.

**Answer to Q1.** Hong's simple solution formula construction needs a projection-definable CAD. When the CAD is not projection definable, the classical fix is Collins' augmented projection: add the derivatives of each projection factor with respect to its main variable, and close the set under projection. Brown (1999) reduces this to the derivatives that are actually needed (see §2).

## 2. Brown 1999 / Brown 2001 / QEPCAD B: projection definability, derivatives, extended Tarski formulas

**Definitions (read in secondary sources)**

- **[READ: Chan et al., arXiv 2410.05471, §3, citing Brown 1999]**: "A system is projection-definable if no two cells that have different truth values share the same sign for any projection factor. In this case, the solution formula can be constructed purely using the signs of the projection factors." Read "the same sign for any" as "the same sign on every" projection factor, i.e. the same signature.
- **[SNIPPET]** Chen & Moreno Maza (ISSAC '14; JSC 75, 2016): "The tree RT is called projection definable if there exists a solution formula formed by the signs of polynomials in its projection factor set." A CAD is projection definable iff it has no *conflicting pairs* (distinct cells with the same signature and different truth values). Their Algorithm 6 "repeatedly takes a conflicting pair at the highest level, refines the CAD along the relevant path", and their example refines with the derivative of the polynomial. Brown's method "identifies conflicting pairs … then additional derivatives of projection factors are added so that the conflicting pairs can be distinguished."
- **[SNIPPET]** Brown's thesis abstract (U. Delaware 1999) names three goals: completeness, efficiency and simple output. It says no earlier method met two of the three, and that the thesis gives algorithms that together meet all three; they were implemented in SACLIB/QEPCAD.

**Extended Tarski formulas (indexed roots)**

- **[SNIPPET]** QEPCAD B documentation and Brown's ISSAC 2004 tutorial companion: "we can always construct solution formulas from the elements of the projection factor set if we extend the language to allow indexed roots", and "the extended language never requires adding polynomials to the projection factor set". When the CAD is not projection definable, new polynomials can be added, "which is often slow". On the quartic example page: "Using McCallum's projection … the resulting CAD is not projection definable, meaning that a solution formula in the usual sense (Tarski formula) cannot be constructed using only those polynomials appearing in the projection factor set."
- **[READ: Strzebonski, "CAD using local projections", arXiv 1405.4925 (JSC 2016), §2, Definition 4]**: a *cylindrical algebraic formula* describes every cell with `Root_{y,p} f`, the p-th real root as a function of the outer variables. Every CAD cell has such a description, using only the polynomials that define the cell.
- **[READ: Nalbach & Kremer, arXiv 2411.03070, Def. 5.1–5.2 and §5.2]**: indexed root expressions `root_{p,j}`. The paper says: "formulas containing indexed root expressions allow for smaller encodings". It gives three ways to eliminate them: (i) local sign conditions on all partial derivatives, (ii) the augmented projection, which yields a projection-definable CAD, (iii) Brown's techniques, which need fewer derivatives.

**When are extended Tarski formulas unavoidable? [OWN, consistent with the sources above]** They are never unavoidable as a matter of expressibility. By Tarski–Seidenberg every semialgebraic set has a polynomial (Tarski) description. Concretely, the augmented projection refines any CAD into a projection-definable one (Nalbach–Kremer §5.2; R. Chen §6.3.2). Indexed roots are unavoidable only *relative to a fixed polynomial set and a fixed CAD*: when the CAD is not projection definable over its projection factors and one refuses to add polynomials or refine. Brown's "guarantee" has two parts. (a) The derivative-adding method always reaches a projection-definable CAD, at the price of extra projection and lifting. (b) The extended language always works with no new polynomials. Part (b) is in the documentation snippet: "barring failure of McCallum's projection, the tool is guaranteed to produce output in this extended language".

I could not read Brown 1999's exact algorithm or theorem statements (see "Could not access"). The reconstruction below is mine, built from the secondary descriptions.

**Brown-style algorithm (reconstruction) [OWN]**

1. Compute the signature of every cell in the letters.
2. Find the conflicting pairs, starting at the highest level.
3. For a pair in different stacks, the base cells already conflict, so solve the pair at the lower level.
4. For a pair in the same stack over a base cell C, add derivatives (with respect to the level's variable) of the factor whose roots bound the pair.
5. Make the new polynomial sign-invariant where it is used. This is automatic on simple-root sections of q for ∂q; otherwise add its projection and refine.
6. Repeat until no conflicts remain.

It terminates because, in the limit, all derivatives have been added, which is Collins' augmented projection, and that CAD is projection definable by Thom's lemma (§3).

## 3. Thom's lemma and what it gives in several letters

**Statement [READ]**

- González-Vega, Lombardi & Mahé, "Virtual roots of real polynomials", JPAA 124 (1998); arXiv 1712.01952v2, Theorem 3.2, citing Bochnak–Coste–Roy, *Géométrie algébrique réelle*: for a degree-d polynomial P and a sign list σ on P′, …, P^(d), "if the closed set F_σ(P) is not empty then it is a closed interval or a point, and its interior is always U_σ(P). Moreover every finite endpoint of the interval F_σ(P) is a root of some P^(j)."
- In Def. 3.3 of the same paper, for σ = [+, …, +] the set F_σ is [τ, +∞), with τ the largest real root of P*. That is the Thom description of "x ≥ largest root".
- Nalbach–Kremer §5.2, citing Mishra, *Algorithmic Algebra*, pp. 325–326: "the maximal set satisfying some sign condition of a univariate polynomial and all its derivatives is either empty or connected".
- Basu, arXiv 1409.1534, Def. 2.12: the Thom encoding of a root, credited to Coste–Roy 1988.
- Alonso & Lombardi, arXiv 2202.05504, §1.3: "the set of points where a real polynomial and its successive derivatives have fixed signs is an interval."
- The BPR numbering (Prop. 2.27 or 2.36) appears only in snippets and is not verified.

**One letter: consequence [OWN proof; CHECKED on random cases]**

Let P ⊂ ℚ[a] be the level-1 factors, and let Der(P) be all their derivatives. Every non-empty sign condition on Der(P) is realised by exactly one cell of the CAD of ℝ adapted to Der(P).

Proof. A realisation is an intersection of intervals, so it is convex. If it met two cells, it would contain a root of some g ∈ Der(P) whose sign is constant on the realisation, so g ≡ 0 there and the realisation is a point.

Hence any union of cells is described by signs of Der(P), and **a root bound is never needed in one letter**. Two sharper facts help in practice. Both are [OWN] and were [CHECKED] by `lemma1d.py` (150 random factor sets, 70 equal-signature pairs, no exception) and by Examples A and A2.

1. Two cells with the same signature are never adjacent. Every root of a square-free factor is simple, so the factor changes sign there. So there is always a sector strictly between them, and its **rational sample point s gives a degree-1 separator `a < s`**. It needs no new projection and only splits that one sector.
2. If q ∈ P vanishes in the closed span of the two cells, then some derivative q^(k) with 1 ≤ k ≤ deg q − 1 separates them after refining by its roots. Proof: a shared sign condition on Der(q) would contain the whole span, but q vanishes inside it.

**Several letters: what it gives, and its limits [OWN]**

Let c be a section b = θ(a) of a level-k factor p over a base cell C, with p delineable on C. For each α ∈ C, Thom identifies θ(α) among the roots of p(α, ·) by the signs of ∂ᵏp/∂bᵏ at (α, θ(α)). The limits:

- **L1. The code can change along C.** ∂ʲp(α, θ(α)) vanishes where res_b(p, ∂ʲp) = 0 meets C. Example: for p = b³ − 3b + a and the middle root, ∂²p = 6b, and res_b(p, b) = a, so the code changes at a = 0. Then C must be split, a disjunction is needed, or fewer derivatives must be used. The first derivative is always fine on a simple-root section, because ∂p ≠ 0 there.
- **L2. Sectors always meet derivative zeros.** By Rolle, ∂p has a root between consecutive roots of p, so derivative signs are not constant on bounded sectors.
- **L3. Sign-invariance has a cost.** Making a new polynomial sign-invariant needs its discriminant and resultants at level k − 1. That is new level-(k−1) polynomials and possibly a refined base: the cost of the augmented projection.
- **L4. Thom separates only within a stack.** Cells in different stacks must be separated by the lower levels, recursively.
- **L5. Equational-constraint projections lose sign-invariance off the sections.** England, Bradford & Davenport, arXiv 1903.08999, §2 and Remark 6 [READ]: with an equational constraint the CAD "need only be sign-invariant … for any others only within those cells where the EC polynomial is zero". This does not affect the letters' levels in this engine, because its constraint is used at the top level only.

## 4. Concrete examples (all [CHECKED]; problem sources noted)

### Example A, one letter: Φ(a) ≡ ∃x [x² + a·x + 2 = 0 ∧ x > 0], order a ≺ x (`exA.py`)

- Level-1 factors:
  - Lazard: **{a² − 8}**. The equational-constraint projection gives the same.
  - Brown–McCallum: {a² − 8}.
  - McCallum (all coefficients): {a, a² − 8}.
  - Hong: {a² − 8, a}.
- Cells and truth (exact):

| Cell | Truth | sign(a² − 8) |
|---|---|---|
| a < −2√2 | T | + |
| a = −2√2 | T | 0 |
| \|a\| < 2√2 | F | − |
| a = 2√2 | F | 0 |
| a > 2√2 | F | + |

- **Conflicts:** the two outer sectors, and the two roots.
- **Fix:** add the derivative 2a, equivalently the rational cut at the middle sample a = 0. Result: **Φ ⟺ a² − 8 ≥ 0 ∧ a < 0**. Checked at 801 rationals in [−8, 8] and at both roots: 0 disagreements.
- Root bound (not needed): a ≤ root₁(a² − 8).
- The same problem is projection definable under McCallum's or Hong's projection, because they keep the coefficient a. The lean Lazard and Brown operators drop it. This example is constructed by me, in the spirit of the quadratic examples in the surveys. I found no literature source for these exact polynomials.

### Example A2, one letter, where the obvious factor needs its second derivative (`exA.py`)

Φ(a) ≡ a³ − 3a + 1 = 0 ∧ ∃x [2x² + 2a·x + 1 = 0 ∧ x > 0].

- Lazard level-1 factors: {q = a³ − 3a + 1, a² − 2}.
- The true set is {r₁}, with r₁ ≈ −1.879. Root r₃ ≈ 1.532 has the same signature (q = 0, a² − 2 > 0).
- q′ = 3a² − 3 is positive at both roots, so it does **not** separate them. q″ = 6a does.
- (a² − 2)′ = 2a also separates, because a root of a² − 2 lies between r₁ and r₃. So does the cut a < 0.
- **Φ ⟺ q = 0 ∧ a < 0.**
- Lesson: differentiate the factor that has a root *between* the conflicting cells, or use the cut.

### Example B, two letters, where a derivative separates with no refinement (`exB.py`)

Φ(a, b) ≡ ∃x [x² + b·x + a² + 2 = 0 ∧ x > 0], order a ≺ b ≺ x.

- Lazard and Brown: level 2 is {p = b² − 4a² − 8}. Level 1 is {a² + 2}, which has no real root, so the a-line is a single cell. McCallum and Hong also keep b.
- In each stack (a = 0, 1, −5/2 checked exactly):
  - lower section and lower sector are true;
  - upper section and upper sector are false with the same signature (p = 0, p > 0);
  - the middle sector is false.
- **Fix:** ∂p/∂b = 2b. It is non-zero on all four conflicting cells and changes sign only in the middle sector, which p ≥ 0 excludes. Result: **Φ ⟺ p ≥ 0 ∧ b < 0**. Checked at 7 503 points (a rational grid plus exact section points): 0 disagreements.
- If b is made sign-invariant: the Lazard projection of {p, b} with respect to b gives only a² + 2, so there are no new roots in a.
- Root bound (not needed): b ≤ root₁(p).

### Example C, two letters, a quartic slice where Lazard factors fail and a root bound is legitimate (`exC*.py`)

**Source of the problem.** The classical *quartic problem* ∀x [x⁴ + p·x² + q·x + r ≥ 0] (Arnon–Mignotte, JSC 5 (1988) 237–259; Lazard, JSC 5 (1988) 261–266; Collins–Hong 1991). [READ] Han, arXiv 1207.7255, §1 lists these and calls it "the quartic problem". [SNIPPET] The QEPCAD B "positive-definite quartic" page says the McCallum-projection CAD is not projection definable.

**Owner's example (p = 0).** ∀x [x⁴ + a·x + b ≥ 0] ⟺ **256b³ − 27a⁴ ≥ 0**. Checked at 15 619 rational points and on exact boundary families: 0 disagreements. The cubic 256r³ − 27a⁴ is increasing in r and has exactly one real root. So **"b > r₁, r₁ the largest root of 256r₁³ − 27a⁴" is the single sign condition 256b³ − 27a⁴ > 0, and that root bound is not needed.**

*General rule [OWN]:* over a base cell where p(α, ·) has exactly one real root, which is simple, "b ⋛ root" is the same as lc·p ⋛ 0.

**Slice p = −1.** Φ(a, b) ≡ ∀x [x⁴ − x² + a·x + b ≥ 0], order a ≺ b ≺ x.

- Lazard level 2: {b, D}, with D = 256b³ − 128b² − 144a²b + 16b − 27a⁴ + 4a².
- Lazard level 1: {a, 27a² − 4, 27a² − 8}.
- Over 0 < |a| < 2/√27, D has three roots b₁ < b₂ < b₃.
- **Conflicts:** the 4-real-root sector (0, b₂) is false and the sector b > b₃ is true, both with b > 0 and D > 0. Likewise the sections b₂ (false) and b₃ (true). The script finds 4 conflicting signatures among 46 cells.

Candidate separators, all evaluated on the conflicting cells:

| Candidate | Separates at the samples? | New level-1 roots when projected with {b, D} | Verdict |
|---|---|---|---|
| **4b − 1** (cut at the intermediate sample b = 1/4) | yes | none: only 27a² + 32 | best |
| psc₁(f, f′) = 9a² + 8b − 2 (root counting) | yes | ±√2/3, outside the conflicting cells | fine; formula needs b ≥ 0 at a triple-root point |
| ∂D/∂b | yes, but not sign-invariant near a = 0 | ±1/3, **inside** the conflicting cells | needs refinement |
| ∂²D/∂b² | yes, but not sign-invariant near a = 0 | ±0.1205, **inside** the conflicting cells | needs refinement |
| b ≥ root₃(D) (indexed root) | yes | none | always available |

Verified formulas:

- **Φ ⟺ D ≥ 0 ∧ 4b − 1 ≥ 0.** Checked at 15 619 rational points, at 4 000 exact points on the D = 0 boundary, on all 51 CAD cells over the a-sectors and over a = 0 (exact), and on the stacks over a = √(4/27) and √(8/27) (sections at 40-digit precision; a ↦ −a by symmetry). 0 disagreements.
- Φ ⟺ D ≥ 0 ∧ b ≥ 0 ∧ 9a² + 8b − 2 ≥ 0. Without b ≥ 0 it fails at the triple-root points (±√(8/27), −1/12), where f = (x − t)³(x + 3t).
- D ≥ 0 ∧ D_b ≥ 0 ∧ D_bb ≥ 0 (the Thom code of the top root) agrees on 7 891 grid points even though D_b and D_bb are not sign-invariant on all cells. Proving that needs the new resultants, which is the hidden cost.
- b ≥ largest real root of D(a, ·) agrees on 7 891 grid points.
- D ≥ 0 alone fails at 355 grid points.

Notes:

- psc₁ is the "discriminant-sequence" or Sturm–Habicht root-counting polynomial. [READ] Han, arXiv 1207.7255, Defs. 1–4 and Lemma 5, after Yang–Hou–Zeng 1996: the real-root count follows from the signs of the leading principal minors D_k of the discrimination matrix. Hong's projection keeps the psc's; Lazard, McCallum and Brown drop them.
- Full 3-letter version [CHECKED on 6 498 exact points, including constructed double, double-double, triple and quadruple roots]: ∀x [x⁴ + px² + qx + r ≥ 0] ⟺ **D ≥ 0 ∧ r ≥ 0 ∧ (p ≥ 0 ∨ 2p³ − 8pr + 9q² ≥ 0)**. This is a test, not a proof. I could not compare it with Lazard's published formula.

### Literature I could not use for examples

- Brown–Davenport 2007. Per Davenport–England §5 [READ], its lower bound uses solution-formula *size*, linear in the number of cells, not projection definability.
- England–Bradford–Davenport equational-constraint and truth-table-invariant papers (arXiv 1401.0645, 1501.04466, 1903.08999). I grepped them: they have no solution-formula examples.
- Strzebonski's arXiv papers. They use Root objects (cylindrical algebraic formulas) and do not discuss Tarski conversion.

## 5. Summary: smallest extra candidates that guarantee sign separation

**One letter**

- Der(P), all derivatives of the level-1 factors, is always enough (Thom; [OWN] proof above).
- Per conflict it is enough to take either:
  - a rational cut a ⋛ s, with s the sample of a sector between the two cells (degree 1; it always exists), or
  - derivatives of one factor that vanishes between the two cells (order ≤ deg − 1).
- Root bounds are never needed.

**Two or more letters**

- The guaranteed set is the augmented projection: all derivatives with respect to the main variable at every level, closed under the projection (Collins 1975, as read in Nalbach–Kremer §5.2 and R. Chen §6.3.2). Brown 1999 adds only the derivatives that are needed. Both may refine the CAD.
- Cheaper candidates that often work without refinement [OWN, from the examples]:
  - an inner-letter cut b − s, with s the b-coordinate of the sample of a cell between the conflicting cells;
  - ∂_b q, which is automatically sign-invariant on simple-root sections of q;
  - the root-counting psc_j(f, ∂f) of the eliminated polynomial, i.e. the polynomials of Hong's projection.
- A candidate h is safe without refinement if both of these hold [OWN; it relies on the Lazard delineability theorem of McCallum–Parusiński–Paunescu that the engine already uses]:
  1. the Lazard projection of {h} ∪ (that level's basis) has no real root inside the conflicting base cells C;
  2. at C's sample, h has no root inside the cells where its sign is used.
- Indexed roots (ETF/CAF) always work with no new polynomial (QEPCAD B documentation, seen only as snippets; Strzebonski Def. 4).

**Recommendation [OWN]:** use the root-bound kind only for a conflict inside a stack of an inner letter, after the cut, the derivative and the psc candidates all fail that test. Example C (p = −1) is a correct target only if the candidates are restricted to the Lazard factors and their derivatives. Once the cut b − 1/4 is a candidate, it needs no root bound.

## Could not access (please supply)

1. H. Hong, "Simple solution formula construction in cylindrical algebraic decomposition based quantifier elimination", Proc. ISSAC '92, ACM, pp. 177–188, doi:10.1145/143242.143306. Also in Caviness & Johnson (eds.), *Quantifier Elimination and Cylindrical Algebraic Decomposition*, Springer 1998, doi:10.1007/978-3-7091-9459-1_10.
2. C. W. Brown, "Guaranteed solution formula construction", Proc. ISSAC '99, ACM, doi:10.1145/309831.309890.
3. C. W. Brown, *Solution Formula Construction for Truth Invariant CAD's*, PhD thesis, University of Delaware, 1999 (Definition 3, "projection definable"; §5.2, SimpleSF).
4. C. W. Brown, "Simple CAD construction and its applications", J. Symbolic Comput. 31(5) (2001) 521–547, doi:10.1006/jsco.2000.0394.
5. C. W. Brown, "QEPCAD B: a program for computing with semi-algebraic sets using CADs", ACM SIGSAM Bulletin 37(4) (2003), doi:10.1145/968708.968710. Also the QEPCAD B online documentation pages ("Solution formula construction", "The positive-definite quartic problem") and the ISSAC 2004 CAD tutorial companion handout. All are on usna.edu (blocked); I saw only snippets.
6. M. Coste, M.-F. Roy, "Thom's lemma, the coding of real algebraic numbers and the computation of the topology of semi-algebraic sets", J. Symbolic Comput. 5(1–2) (1988) 121–129.
7. S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*, 2nd ed., Springer 2006. The free online version is on a university page that the session cannot reach.
8. G. E. Collins, "Quantifier elimination for real closed fields by cylindrical algebraic decomposition", LNCS 33 (1975) 134–183, doi:10.1007/3-540-07407-4_17 (augmented projection, p. 144).
9. C. W. Brown, J. H. Davenport, "The complexity of quantifier elimination and cylindrical algebraic decomposition", Proc. ISSAC '07, doi:10.1145/1277548.1277557.
10. C. Chen, M. Moreno Maza, "Quantifier elimination by cylindrical algebraic decomposition based on regular chains", Proc. ISSAC '14, pp. 91–98, doi:10.1145/2608628.2608666; and J. Symbolic Comput. 75 (2016) 74–93 (Algorithm 6, conflicting pairs).
11. C. Chen, M. Moreno Maza, "Simplification of cylindrical algebraic formulas", CASC 2015, LNCS 9301, pp. 119–134.
12. A. Strzebonski, "Computation with semialgebraic sets represented by cylindrical algebraic formulas", Proc. ISSAC 2010.
13. D. Lazard, "Quantifier elimination: optimal solution for two classical examples", J. Symbolic Comput. 5 (1988) 261–266, doi:10.1016/S0747-7171(88)80015-4.
14. D. S. Arnon, M. Mignotte, "On mechanical quantifier elimination for elementary algebra and geometry", J. Symbolic Comput. 5 (1988) 237–259, doi:10.1016/S0747-7171(88)80014-2.
15. G. E. Collins, H. Hong, "Partial cylindrical algebraic decomposition for quantifier elimination", J. Symbolic Comput. 12 (1991) 299–328 (contains the quartic problem).
16. PhD thesis, University of Bath, "Cylindrical Algebraic Decompositions With Monotone Cells" (purehost.bath.ac.uk; the search result showed no author). It describes Brown's conflicting-pair algorithm.
17. L. Yang, X. Hou, Z. Zeng, "A complete discrimination system for polynomials", Science in China Ser. E 39 (1996). Also L. González-Vega, H. Lombardi, T. Recio, M.-F. Roy, "Sturm–Habicht sequence", ISSAC '89 (root-counting polynomials).
