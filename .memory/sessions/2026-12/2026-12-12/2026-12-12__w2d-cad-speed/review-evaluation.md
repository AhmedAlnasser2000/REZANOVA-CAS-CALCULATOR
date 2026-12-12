# W2d: evaluation of the outside reviews

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-12. Two outside reviews of `docs/architecture/equation/w2d-cad-speed-handoff.md` were brought by the user, from Gemini and from GPT Astra 6.3:
- **Review A:** `review-a.md`, from GPT Astra 6.3.
- **Review B:** `review-b.md`, "Austere Review", from Gemini.

The user named the reviewers. Both reviews are kept verbatim.

**How they were checked:**
- **Exactly:** every algebraic claim that can be computed, in SymPy 1.14.0 (a scratch environment, a cross-check tool only).
- **Against our code:** every claim about today's behaviour, in `cad/decompose.rs`, `cad/verify.rs`, `cad/fiber.rs`, `cad/sign.rs`, `tests/vectors.rs` and `tools/run-rust-core.mjs`.
- **By reasoning:** the soundness arguments, step by step.
- **Against two papers already in hand** (earlier uploads):
  - Strzeboński–Tsigaridas, "Univariate real root isolation in an extension field" (arXiv 1101.4369v2, the ISSAC 2011 paper);
  - McCallum–Parusiński–Paunescu, J. Symbolic Comput. 92 (2019).
- **Not checked:** the other literature claims; they are listed for the user below.

**Overall:**
- **Both reviews replace our draft's lifting design the same way:** a lazy field, never built at the top level, square-free decomposition instead of full factoring, and linear sections taken directly.
- **Both found the same two errors in the draft:** the parity claim in homogeneity, and starting precision at a separation bound.
- **They differ on four points**, set out below:
  - direct isolation against the norm;
  - a modular nonzero filter;
  - the verifier's budget split;
  - weighted homogeneity.
- **Review B adds lifting-architecture ideas that A lacks.** The strongest is lifting only sectors for closed ∀ and open ∃ blocks.
- **Review B's account of today's code is partly wrong,** mostly because our handoff was incomplete in two places (listed below).
- **I correct one claim of my own** in the evaluation of review A, about the verifier.

## A correction to my evaluation of review A

I wrote that the verifier already compares whole sets and that review A's requirement was met. **That was wrong.** What `verify.rs` does in step 2:
- it builds a second decomposition, from the rows' polynomials, in another order;
- at **one sample per leaf cell** it checks that the claimed answer contains the sample exactly when the rows hold there;
- with early truth (quantifier-free problems), a leaf can be a whole cylinder over a lower cell; its sample is padded with zeros, so one point stands for the cylinder.

**Why this is not a proof:**
- the cells are sign-invariant for the rows' polynomials, not for the polynomials bounding the claimed answer;
- so an answer that is wrong inside a cell, away from its sample, passes.

The module calls itself "re-derivation strength", and the reconstruction roadmap says "not by a certificate"; both are accurate. Review A's requirement, that nothing differs between the answer and the rows, is **not met**. Its two routes to meet it are:
- decomposing the symmetric difference (rows XOR answer);
- putting the answer's polynomials into the second projection.

Review B's long-term certificate verifier is a third. This is now a decision (below). The journal entry of review A is corrected too.

## Claims about today's code, checked

| Claim | From | Verdict |
| --- | --- | --- |
| The verifier compares whole sets | my evaluation of A | **Wrong** (above). |
| Only free variables are reversed; with one free variable the second order is the solver's own | A | **Correct** (`verify.rs`: parameters and targets, reversed; bound variables keep their place). |
| The verifier lifts in full with no early truth | B (from the handoff's wording) | **Only for quantified problems.** `decompose(store, &p, quantified)` passes `full = quantified`, so quantifier-free problems (cases 1–7) get early truth and the top-level constraint reduction in the verifier too. Disabled early truth is not the cause of case 5's verifier cost. Its order (z, y, x) is the likely one: x comes last, so x > 0 decides nothing until the last level. |
| Equational constraints reduce projection, not lifting | B | **Wrong for the top level.** `lift_cell` lifts only the constraint's sections at level n, and its sectors are false (`decompose.rs`, `constrained`). Lower levels are not restricted. The handoff's §3 omitted this. |
| Trial evaluation is missing | B (A: "to check at Gate 0") | **Already done:** every cell evaluates the formula three-valued, with the signs of the atoms of the levels so far. In case 5, x ≤ 0 and y ≤ 0 are cut as soon as x and y have values. Bound levels stop at the first deciding cell. |
| Sector samples before section samples at bound levels | B | **Not done:** the stack is lifted in order (sector, section, …). Reordering is sound, since ∀ and ∃ range over a finite set of cells. New and cheap. |
| Simple rational sector samples | B | **Already done:** integers outside the roots, `simplest_between` inside. |
| Degree-1 fibres taken directly | A, B | **Not done:** linear fibres over algebraic samples go through the norm (`fiber.rs`). |
| Roots shared by two basis polynomials need an exact equality check | B | **Already done:** the merge compares roots exactly (`compare_exact`) and records every polynomial of an equal root on the section. |
| Nullified fibres: truth from the original polynomial | A | **Correct,** as the code does it: signs for truth come from the original atoms through `sign_at`, which returns 0 there, at Liouville's precision. Carrying the zero instead is new. |
| Work counts must not depend on the digit size | B | **Already enforced:** work is counted in 64-bit words from bit lengths, and the vectors are pinned under both digit sizes (`tests/vectors.rs`; the 32-bit lanes of `tools/run-rust-core.mjs`). New code inherits the check. B's rule (precision targets in bits, never in digits) stays a build rule. |
| Case 8's nonzero signs are slow because refined coordinates are discarded | B (a guess) | **Unlikely:** refinements are kept per context by root identity. Its other guesses (no quadratic refinement on that path; deep refinement of the same coordinates) are for Gate 0. |
| Case 5: 98% in the verifier; cases 2 and 5–7: 42–100% | B | **Match the handoff's table.** By my own count the primary solve of case 5 is about 12M units, so the verifier's share is over 99.9%. |

## Checked against the papers in hand

**Strzeboński–Tsigaridas 2011 (arXiv 1101.4369v2):**
- **The bounds B quotes are right:**
  - Theorem 8: the norm ("indirect") method costs Õ_B(N¹⁰);
  - Theorem 10: the Sturm method costs Õ_B(N⁸);
  - Theorem 11 (§4.3): Sagraloff's modified ("bitstream") Descartes costs Õ_B(N⁷).
- **Review A's endpoint test is the paper's own (§3.2).** A real root of the norm R is a root of the square-free B exactly when B's sign differs at the ends of its isolating interval (Rolle).
- **Remark 6:** the norm is not square-free in general. A's citation fits.
- **§5's timings do not support B's "skip the norm, build direct isolation as the primary path".**
  - The paper concludes "for low degree extensions ICF [the norm] is faster than BMD [direct Descartes], but … as the degree of extension grows BMD becomes faster".
  - In Table 2 the norm wins at every extension degree up to 10 once the fibre degree is 20 or more. For example, n = 200, m = 5: 246 s against 3,830 s.
  - At fibre degree 10, close to ours, direct isolation wins or ties from extension degree 3–5 on (Tables 1–4).
  - The comparison is for one extension. Several extensions (our tensor norm) get complexity bounds only (§6), with no timings.
  - So A's position stands: measure the crossover on our own fibres.
- **The direct method in the paper is Sagraloff's bitstream Descartes.** B's "about 200 lines on top of interval Horner and VCA" is not that algorithm. Ours would be the Möbius-transformed Descartes over K with exact tests for ambiguous coefficients (A's description). Its size is for the build to find out.

**McCallum–Parusiński–Paunescu 2019:**
- **Definition 2.6 (Lazard evaluation):** at each level the highest power of (xᵢ − αᵢ) is divided out, then αᵢ is substituted.
- **Remark 2.8:** f(α, xₙ) vanishes identically exactly when some vᵢ > 0.

This confirms review A's rule: the Lazard evaluation gives the sections; the original polynomial's value, 0 on a nullified cylinder, gives the truth. Review B's statement, that a nullified polynomial is 0 on every section and sector over α′, is the same fact.

## Where the reviews agree (adopted, pending the decisions)

- **The field:** built lazily, only when a child needs to lift over an algebraic section. Never at the top level, never on pruned cells.
- **No general factoring of fibres:** a square-free decomposition, with a pairwise coprime basis by gcd splitting (A).
- **Linear fibres:** the root is −b/a in the parent's field.
- **Norm roots:** selected by endpoint signs on the square-free block.
- **Strzeboński 2006:**
  - both describe it the same way: validated numerics first, exact computation only when an enclosure keeps 0;
  - neither found a named "exact zero test" (the attribution is already annotated);
  - the paper is unread.
- **Known zeros are not complete,** and both reviews list the same cases:
  - a nullified cylinder;
  - non-constraint polynomials at the constraint's sections;
  - zero decisions inside lifting (leading coefficients, gcds, merging);
  - the verifier's original rows.

  Those stay exact queries. Equal roots of two basis polynomials are already handled (above).
- **Precision starts low and doubles;** a separation bound is never the start. B's argument is right: with superlinear multiplication cost, the doubling sum is at most twice the last step.
- **Homogeneity:**
  - our draft's parity claim is wrong: scaling by 1/|v| > 0 flips no sign, for any degree;
  - the split is sound for all six relations;
  - the pivot must be the outermost scaled variable, with the other scaled variables bound later;
  - v = 0 recurses;
  - B adds that with all atoms of even degree, the v < 0 branch repeats the v > 0 branch (for scaled variables that are all bound) and can be dropped. That is correct, and it applies to case 8.
- **QEPCAD B comparisons** must pin the same order and request, and report our primary solve apart from the verifier (A).

## Where they differ

1. **The sample-point representation.**
   - A keeps an embedded parent field K: W2b's primitive element, promoted only when needed.
   - B prefers a triangular tower with no primitive element (Strzeboński–Tsigaridas ISSAC 2012, unread), with A's route as its "pragmatic fallback".
   - A tower still needs either each coordinate's minimal polynomial over the field below (relative factoring) or dynamic evaluation: new machinery. A's route reuses W2b.
   - **My recommendation:** A's route; the tower deferred.
2. **Direct isolation against the norm.**
   - A: measure the crossover.
   - B: build direct isolation as the primary path now.
   - The paper's own timings side with measuring (above). **My recommendation:** build both behind a setting, and choose by measurement.
3. **A modular nonzero filter.**
   - A deferred one-sided modular certificates. B puts one in the sign pipeline now: reduce the value modulo a word prime q in the field.
   - It is sound as stated, and one-sided:
     - q must not divide μ's leading coefficient or any denominator;
     - a nonzero residue proves the value nonzero;
     - a zero residue proves nothing.
   - It only helps where an enclosure keeps 0 after the first few doublings and the field exists.
   - **My recommendation:** decide at Gate 0, by counting those cases.
4. **The verifier.**
   - **Budget:**
     - A: one ranked attempt;
     - B: two or three attempts, split geometrically.
     - B is right that a stopped order gives no verdict, so a split is sound. A's example still stands: with 100 units, an order needing 51 finishes alone and fails under a 50/25/… split.
     - **My recommendation:** one ranked attempt.
   - **Ranking:**
     - A: T1/gmods (Pickering et al. 2024), with Brown and sotd measured beside it;
     - B: gmods or Brown's measure, with projection-based measures when n ≤ 4;
     - B also suggests eliminating first a variable that is linear in an equational constraint (England et al. 2014, unread).
     - These are compatible. **My recommendation:** rank by gmods and Brown's measure, measure sotd beside them, and check the linear-constraint rule on the eight cases.
   - **Strength:** B's short-term "allow partial CAD in the verifier" is already true for quantifier-free problems. For quantified ones it would weaken a check that is already a re-derivation and not a proof.
   - **The certificate verifier (B's long term):**
     - what it checks: the samples, the completeness of each stack, and the delineability conditions;
     - limit: it re-checks the solver's own order, so it catches lifting errors but not a wrong projection theorem;
     - it is a large project.
   - **This goes to the user,** with A's two routes (above) and the single-legal-order policy.
5. **Weighted homogeneity.**
   - A defers it. B would build it now for bound variables and calls it trivial.
   - Finding strictly positive integer weights is a positivity question over a rational null space (a small linear program), not just a null space.
   - **My recommendation:** defer; none of the eight cases needs it.

## Review B's further proposals

1. **Sectors only, for closed ∀ and open ∃ blocks** (McCallum 1993; Strzeboński 2000; Wilson et al. 2014: unread).
   - **Correct by the standard argument:**
     - an open set that is not empty meets a full-dimensional cell;
     - that cell's sample is rational at every bound level;
     - the cell is sign-invariant over the free sample.
   - **Case 8:** F ≤ M·Q² is closed and universal, so the bound levels need only their sectors.
   - **Where B overreaches:**
     - "zero algebraic towers/fibres above M" is not right at M's algebraic section 9√2/32: the bound fibres there have coefficients in ℚ(√2), so finding the sector boundaries is still work over an extension (the tower does not grow);
     - "solved in milliseconds" is a guess.
   - **Conditions:** the bound formula must be closed (≤, ≥, = with ∧, ∨) under ∀, or open (<, >, ≠) under ∃, after negation normal form.
   - **Outputs are unchanged.** **My recommendation:** in W2d.
2. **Sectors first at bound levels.** Sound, cheap, and outputs are unchanged. **My recommendation:** in W2d.
3. **Constraint lifting at lower levels, and implicit constraints.** In case 7, res_z of the two constraints gives x² + y² + (1 − xy)² − 2 = 0 in (x, y).
   - The idea is sound, but lifting by a constraint at a lower level needs that level's reduced projection to be valid. That rests on theory for several constraints (England–Bradford–Davenport 2020, unread), and on nullified cells (Davenport et al. 2023, A's question).
   - **My recommendation:** W3, beside TTICAD and local projections.
4. **Linear-constraint substitution before CAD** (cases 1, 3, 6 and 7 have a constraint linear in one variable; checked from the rows).
   - This is virtual substitution's degree-1 case, which decision 36 moved to W3. It changes outputs (z = −b/a, with the case a = 0).
   - **My recommendation:** W3 with virtual substitution. The linear short-circuit gives the lifting part now.
5. **Thom encodings:** not adopted. We agree; none were planned.
6. **Look-ahead** (local projections, TTICAD, CAlC): context for W3.

## Errors found in each review

**Review A:** none found in its computations. Two of its claims were about our code; both were confirmed.

**Review B:**
- "Equational constraints reduce projection, not lifting": wrong for the top level (above).
- "Disabling early truth in the verifier forces lifting x ≤ 0 and y ≤ 0 in case 5": wrong for quantifier-free problems (above). Its critique of our draft's §6.4 item 3 ("the full lifting, every cell") is right, as a critique of the draft; that item is withdrawn.
- "Case 3 already proved the tensor norm loses badly": not shown. The 19.9·10⁹ units are inclusive of isolation, factoring and the candidates' sign tests. Gate 0's exclusive counts will separate them.
- "Skip the norm as the primary path": not supported by the paper's timings (above).
- "The norm is still cheaper only at k = 2": at k = 2 there is no tensor product, and the paper's timings show the norm ahead at low extension degree with larger fibre degree, at any level.
- "Zero algebraic towers above M" in case 8: overreach (above).
- Homogeneity "if and only if the pivot is outermost": the "if" is proven; the "only if" is a rule, not a theorem. Minor.
- Weighted homogeneity "trivial": positivity (above). Minor.
- "On Projective Delineability" (arXiv 2411.13300) is credited to "A. Le Gluher, P. Spaenlehauer / M. England et al.". I recall the authors as L. Michel, J. Nalbach, P. Mathonet, N. Zénaïdi, C. W. Brown, E. Ábrahám, J. H. Davenport and M. England. Not checked.
- QEPCAD B claims, unread:
  - Brown's projection as its default, "strictly smaller than Lazard's";
  - validated floating-point lifting;
  - sector-first priority.

  Projection is out of scope (§8).

## Errors in our handoff that the reviews exposed

- **§3** omitted that the constraint restricts top-level lifting (B misread from it).
- **§3's "quantifiers lifted in full, every cell, no early truth"** applies to quantified problems only.
- **§6.4 item 3** ("the full lifting, every cell") would have removed early truth from quantifier-free verification. Withdrawn.
- **§6.5:** the parity claim (A, B).
- **§6.3:** a separation-bound start (A, B).
- **Case 8's equality point** (A; fixed in 3/n).
- **The definition of sotd** (A).
- **"Strzeboński's exact zero test"** (A, B; annotated in 3/n).

## Papers brought by the user afterwards

**Already in hand from earlier uploads:**
- Strzeboński–Tsigaridas 2011 (arXiv v2);
- McCallum–Parusiński–Paunescu 2019 (Definition 2.6, Remark 2.8).

**Brought on 2026-12-12:**
1. **J. H. Davenport, A. Nair, G. Sankaran, A. K. Uncu, ISSAC 2023** (arXiv 2302.05813v2), "Lazard-style CAD and equational constraints". This answers review A's question about our reduced constraint projection.
   - **What today's code does** (`cad/projection.rs`): it projects the top level by P_L(E) ∪ {res(e, g)}, citing Nair, Davenport and Sankaran 2019. When a constraint factor nullifies, it recomputes with the full projection.
   - **Off curtains:** Theorem 3.3 (stated for the Brown–McCallum projection; footnote 4 says Nair's thesis, Chapter 4, proves it for Lazard's) makes every non-constraint polynomial sign-invariant on the constraint's sections.
   - **On curtains:**
     - P_L(E) is in the reduced projection, so the decomposition below is lex-least invariant for it. Each element of E is therefore Lazard-delineable there, with a constant valuation on each cell (McCallum–Parusiński–Paunescu, Definition 2.10).
     - So a curtain shows at every sample of its cell, and checking samples is complete.
     - The fallback, the full Lazard projection, is valid by McCallum–Parusiński–Paunescu.
   - **No change is needed.**
   - **Recorded for W3:**
     - at point curtains, lifting by f_α·g_α keeps the reduction (Theorem 4.1);
     - several constraints need a recursive operator and re-projection over curtains (§5). This supports moving review B's lower-level constraints to W3.
2. **H. Iwane, H. Yanami, H. Anai, K. Yokoyama, SNC 2009** (the paper review B cites for swell). §2.3–2.4 says successive (tower) representation is "superior to representation by primitive elements, since the latter is frequently suffered from overwhelming coefficient swells". It uses dynamic evaluation instead:
   - arithmetic modulo a radical ideal, not necessarily maximal;
   - a zero divisor splits the ideal, and the isolating intervals choose the branch.

   The claim is qualitative; its tables compare whole systems. **Decision 45:** decision 38 stands, and Gate 0 measures the swell.
3. **A. Strzeboński, E. P. Tsigaridas, ISSAC 2011, the published version:** the same Theorems 8, 10 and 11, Remark 6, and Tables 1–4 as the arXiv copy.
4. **arXiv 1607.00264v2:** the arXiv copy of McCallum–Parusiński–Paunescu.
5. **arXiv 2410.23948v1:** "Transformers to predict the applicability of symbolic integration routines" (Barket, Shafiq, England, Gerhard). It is not about CAD. The ordering paper this list asked for is Pickering, del Río Almajano, England and Cohen, J. Symbolic Comput. 123 (2024); I believe its arXiv number is 2304.12154, not checked.

## Papers still wanted, by priority

1. **A. Strzeboński, J. Symbolic Comput. 41 (2006)**, "Cylindrical algebraic decomposition using validated numerics".
2. **G. E. Collins, H. Hong, J. Symbolic Comput. 12 (1991)**, partial CAD.
3. **Sectors only:**
   - S. McCallum, The Computer Journal 36(5) (1993);
   - A. Strzeboński, J. Symbolic Comput. 29(3) (2000);
   - D. J. Wilson, R. J. Bradford, J. H. Davenport, M. England, Math. Comput. Sci. 8(2) (2014).
4. **Ranking:**
   - Pickering et al., J. Symbolic Comput. 123 (2024);
   - T. del Río, M. England, CASC 2022.
5. **H. Iwane, H. Yanami, H. Anai, SNC 2011:** the sequel to item 2 above.
6. **C. W. Brown, MOTS 2002.1**, §§2.3 and 6.2, and H. Baker's thesis §7.1.2.

Optional:
- England–Bradford–Davenport 2020 (W3);
- Strzeboński–Tsigaridas 2012 (only if the tower returns);
- Brown–Davenport 2007;
- Dolzmann–Seidl–Sturm 2004;
- Abbott's quadratic interval refinement.

## Decisions taken (user, 2026-12-12; `docs/architecture/equation/w2-spec.md` decisions 38–45)

38. **The lifting route:**
    - the parent's field, built lazily;
    - square-free decomposition with gcd splitting;
    - the linear short-circuit;
    - direct isolation and the repaired norm both built, chosen by measurement;
    - the tower deferred.
39. **The verifier:**
    - it keeps re-derivation strength and says so;
    - legal ranked orders, one attempt;
    - the proof route and the certificate verifier for a later gate.
40. **Where only one legal order exists,** the same order is reused and recorded.
41. **Bound levels:** sectors only, and sectors first, in W2d. Lower-level and implicit constraints, and linear-constraint substitution, go to W3.
42. **Homogeneity:** bound variables now. Region cones and weighted homogeneity are decided from Gate 0's counts.
43. **The modular nonzero filter:** decided at Gate 0.
44. **Gate 0 first.**
45. **Decision 38 stands after Iwane et al. 2009,** and Gate 0 measures the swell.
