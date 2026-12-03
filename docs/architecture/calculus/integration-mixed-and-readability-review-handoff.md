# Integration: mixed algebraic–transcendental decisions and readable answers (handoff for review)

Date: 2026-12-02. Prepared by Claude (Opus 5.5) with the project owner. Written for an outside reviewer (Gemini) who has not seen the repository. It is self-contained.

> **Record note (added 2026-12-02, after the review):** this is the text sent to Gemini, with one correction: the Part III row in §7.1. Gemini's replies and Claude's checks of them are in the [review outcome](integration-mixed-review-outcome.md).

It covers:
- what the Integration engine does today and what the app shows;
- where the work stopped;
- your previous review (2026-11-23) and the corrections it received;
- a literature check done on 2026-12-02: what we read, what we could not access, and what we could not find;
- one unverified hypothesis of ours for the hardest open case;
- the planned work on readable answers;
- the questions we want you to answer (§10).

## 1. What we ask of you

1. **Answer the questions in §10**, most important first.
2. **Re-examine your previous review** against the corrections in §5. For each, accept it, refute it with a proof, or refine it.
3. **Check our literature status (§7).** Tell us where it is wrong, outdated or incomplete, and find what we missed, especially work from 2023 to today. If you can read any source we could not (§7.2), tell us what it actually says.
4. **Test our hypothesis (§8)** for the open case.
5. **Advise on the readability design (§9).**

### Rules for your answer

- **Search live.** Give a link for every paper you cite, and say whether you read the full text, the abstract, or only a search snippet.
- **Never invent a reference.** If you cannot find a source, say so. "I searched for X and found nothing" is a useful result; list the queries you ran.
- **Separate proven from heuristic.** For each method say what it guarantees and what it assumes (genus, constant field, simple radical, conjectures).
- **No false negatives.** The project's hardest rule: a test may declare "no elementary antiderivative" only if it provably covers every possible elementary contribution in its stated domain. A failed search, an exhausted resource or a bounded guess is never a verdict. Flag any proposal of yours whose failure could be mistaken for a verdict.
- **Give checkable fixtures.** Positive examples must be verifiable by exact differentiation. Negative examples need a short, self-contained proof of non-elementarity.
- You have not seen the code. Where your advice depends on a detail this document does not give, ask.

## 2. Context and ground rules

REZANOVA CLASSWIZ CALCULATOR is an open-source mathematics workbench (React and TypeScript in the browser, and the same page inside a Tauri desktop shell). Its **New Integration** workspace was rebuilt from scratch from 2026-09-26, by Codex (OpenAI) with the owner. The old integrator, a collection of pattern rules per integrand family, was abandoned because it failed whenever no rule matched.

**Product goal (owner, 2026-10-12):** for an indefinite integral, show a verified elementary antiderivative if one exists, otherwise a checked proof that none exists. Antiderivatives in special functions (Ei, erf, elliptic integrals) belong to a separate future workspace.

Rules any proposal must respect:

1. **General decision procedures per mathematical class**, never a list of integrand templates. "No matching route" must never stand in for a decision.
2. **Every answer is verified independently** by an exact derivative identity. Every negative verdict carries complete, replayable evidence, for example bounds covering every possible solution plus an exact inconsistency witness.
3. **Undecided is honest.** Resource exhaustion, cancellation or an unproved bound gives "undecided", never a verdict.
4. **No heuristic methods without the owner's approval.** Where only heuristics seem available, we search the literature for a complete method and bring the findings to the owner first.
5. **No time caps.** Runs end only at typed work or memory limits or a user Stop. Timings are comparison targets.
6. **Exact arithmetic** throughout. The engine is TypeScript now; a native Rust/WebAssembly port comes after the reconstruction.
7. **Answer first.** The computed answer is shown at once, marked "not checked yet", then verified while visible, and withdrawn if verification fails.
8. **Readability never restricts capability.** A nicer form is an optional, separately verified rewrite; the original verified form is always the fallback.
9. **Trigonometric integrands are deferred**; they are not part of this reconstruction.

## 3. What the engine can do today (backend)

The private core is about 34,000 lines of TypeScript with 220 test files. Each class below passed its own gate: focused tests, independent replay of saved evidence, and mutation checks. These descriptions come from the project's records; the author of this handoff did not audit the algorithms independently.

| Area | What is implemented |
|---|---|
| Exact arithmetic | Own exact rationals and polynomials; GCDs and Bézout identities; square-free decomposition; indexed subresultants; norms and traces; modular GCD and resultants over number fields; recursive multivariate factorization (modular, lifting, checked recombination); exact linear systems with rank, nullspace and inconsistency evidence. |
| Rational functions, $\mathbb{Q}(x)$ | Hermite reduction; Rothstein–Trager and Lazard–Rioboo–Trager. Answers are formal sums over all roots of a polynomial, $\sum_{a:\,q(a)=0} w(a)\log G(x,a)$, never numerical roots; the derivative is verified by exact trace computations. |
| Exp/log towers | Several independent generators, both orders, finite nesting. Generators are admitted only after certified dependency checks (structure theorems) and constant-field preservation. Recursive Hermite reduction; residue tests; complete limited integration (whole affine solution families); complete first-order Risch differential equations for Laurent coefficients; logarithmic-derivative relations; Liouville obstructions with complete certificates. |
| Algebraic fields and curves, over $\mathbb{Q}(x)$ | Nested irreducible adjunctions; implicit differentiation; Trager's norm-based factorization; integral closures at the finite and infinite charts; full constant-field certification, including hidden constants such as $\sqrt2$; places, ramification, valuations, divisors; Hess's Riemann–Roch spaces; principality tests; least principal multiples. Torsion is decided by reduction at two good residue characteristics: take the LCM of the reduced orders, then test that multiple in characteristic 0. |
| Pure algebraic integration decisions | Integral-basis Hermite reduction; exact-differential solving; rational relations among residues; principal multiples of the residue divisors; trace-log primitives. Checked fast paths: genus-0 parametrization, elliptic group law with Miller functions, hyperelliptic Cantor and balanced divisor arithmetic, polynomial Pell equations by continued fractions (split infinity). A failed fast path falls back to the general method. |
| Execution | No fixed tower-height cap (tested to height 32); charged work and allocation limits; defaults of 2,048-bit integers and degree 256. |

**Measured (owner's machine, retained medians):**
- a dependent-residue algebraic example: 19.7 s to solve, 45.1 s for the full cycle (solve, verify, encode, replay);
- an order-29 torsion example: 33.6 s to solve, 37.1 s in total.

**Not yet built: mixed towers.** Both constructors refuse them today:
- the algebraic-field constructor rejects an exp/log parent;
- the exp/log machinery requires rational functions of $x$ as its base, and its residue representation has rational coefficients.

Symbolic parameters in the integrand are also not supported.

## 4. What users see today, and the plan

**The app exposes** two classes:
- rational functions of $x$;
- rational expressions in one exponential family, after a checked cancellation of other families.

**Its outputs:**
- formal all-roots log sums, shown compactly as $L_1+C$ with the definitions of $L_1$, $q_1$, $G_1$ below, plus a "Show full formula" button;
- verified non-elementary verdicts with a one-sentence reason.

Broader input arrives later in one coordinated adoption step after the mixed backend (owner decision, 2026-10-12).

**Draft roadmap**, proposed to the owner and not yet approved:

| Step | Content |
|---|---|
| 9A Mixed towers | Construct and certify towers mixing algebraic and exp/log layers: ownership, irreducibility over the actual parent, derivations, embeddings, constant field. |
| 9B Exp/log over an algebraic base | For example $e^{\sqrt x}$. Risch differential equations over algebraic curves, limited integration and logarithmic-derivative problems over that base; then reuse the recursive exp/log reductions. |
| Research step | Pin down the exact theorem and algorithm for the logarithmic part in 9C (§6–§8) before planning 9C. |
| 9C Algebraic over an exp/log base | For example $\sqrt{1+e^x}$. Generalized Hermite reduction (Bronstein 1990), generalized residues with the true valuation shift of $D$ at ramified places, special-place expansions, the logarithmic part. |
| 9D Alternation | Both orders composed at any depth. |
| Readability track | Runs now, in parallel (owner decision, 2026-12-02); see §9. |
| Then | Coordinated adoption; reconstruction closeout. |

## 5. Your previous review (2026-11-23) and the corrections it received

Your review "Review & Specification for INTEGRATION-MIXED-DECISION1" had:
- a transfer matrix;
- constant-field assumptions;
- algorithms for both tower orders;
- the logarithmic-witness analysis with Cases 2A–2D;
- modern machinery with soundness flags;
- fixtures P1–P8 and N1–N7 (Appendix A);
- a bibliography.

Codex checked it against the code, the cited sources and exact differentiation.

### 5.1 Kept

- **All eight positive fixtures** differentiate exactly to their integrands. P4 really introduces the hidden constant $y^2-x^2=\sqrt2$, and P8 is a valid logarithmic derivative on a varying elliptic curve.
- **The split into two tower orders.**
- **Witnesses at special places.** A logarithm argument may have zeros and poles at special places, so the question becomes membership in the rational span of special-place classes, not single-divisor torsion.
- **The primitive and hyperexponential dependency criteria** are sound.

### 5.2 Corrected

| # | Your claim | Correction |
|---|---|---|
| C1 | Riemann–Roch plus exact linear algebra solves the Risch equation over an algebraic parent. | True over a pure algebraic function field; the engine already does this for $D(v)=f$. Over a moving ground field $B$, the coordinates differentiate: writing $y=\sum b_i c_i$ with $c_i\in B$ gives a **coupled differential system** for the $c_i$, which scalar RDE and matrix solvers do not discharge. Bronstein's 1991 ISSAC abstract describes a denominator result for this case. |
| C2 | Intersecting the finite and infinity orders gives the constants, as before. | Counterexample: $B=\mathbb{Q}(x)$, $t=e^x$, adjoin $y^2=x$ over $B(t)$. Then $y$ lies in both orders relative to $t$, yet $Dy=1/(2y)\neq0$. The intersection gives the global regular functions over $B$; completeness of the constants needs an extra step. |
| C3 | Normal places preserve the local ring, with the simple valuation rule. | Fails at ramification. With $t=e^x$ and $u^2=t-1$, the place $u=0$ lies over the normal place $t=1$; its uniformizer $u$ is regular, but $Du=t/(2u)$ has a pole. Residues and pole bounds need the actual valuation shift of $D$. (Blake's Part II proves a unified rule, $v_P(Dg)=v_P(g)-(1+v_P(d_D))$; see §7.1.) |
| C4 | An inconsistent positive-power local RDE proves non-elementarity. | **False as a general rule.** At the infinity of $t=\log x$, take $\pi=1/t$. Then $D\log t=\pi/x$ is elementary, yet its $\pi^1$ coefficient gives $Db=1/x$, which has no solution in $\mathbb{Q}(x)$. Such a test would wrongly reject $\int dx/(x\log x)=\log\log x$. A sound local obstruction must account for logarithmic terms and contributions from other orders. Your N4 conclusion survives through a property specific to that example (§5.3). |
| C5 | A genus-0 parametrization reduces the whole problem to the existing transcendental algorithm. | It gives a rational coordinate, not a monomial. For $u=\sqrt{1+e^x}$, $Du=(u^2-1)/(2u)$, which is neither exponential nor logarithmic over $\mathbb{Q}(x)$. P5 is elementary through a checked substitution, but genus 0 alone does not establish the reduction for arbitrary integrands. |
| C6 | Automatic generator replacements during admission. | From $D(t-v)=0$ or $D(t^n/g)=0$ we obtain an invariant; its value and branch are separate questions. Limited integration must solve the actual equation $D(v)=f+c\,\eta$; the appearance of particular logarithms in one returned primitive cannot establish a negative result. |
| C7 | Torsion order equals both reduced orders (equality shortcut). | The engine's method is sound: reduced orders at two good characteristics, LCM, then test in characteristic 0. Your equality shortcut needs full torsion injectivity at both reductions, which carries extra local hypotheses. Moving either argument to a mixed curve requires proving the specialization hypotheses for that curve. |
| C8 | Two good specializations with contradictory reduced subgroup ranks certify non-dependence (Case 2D). | **Cannot work.** Reduced groups are finite, so for any finite set of reductions some positive common multiple kills the target's image in every one; every finite set of reductions is compatible with a relation. Masser–Zannier gives results about families and exceptional specializations, not such a certificate. Picard–Fuchs and height methods need explicit algorithms and coverage proofs before they may authorize a negative verdict. |
| C9 | Labels in §5 of your review. | Chen–Du–Kauers is a concrete candidate for faster algebraic reduction. The 2026 complete-reduction paper (arXiv 2602.03592, §10) explicitly leaves algebraic generators to future work. "Positive accelerator only" undersells Blake: Part II proves negative criteria in stated situations (§7.1). |

Two earlier corrections from another review (2026-10-13) also matter for mixed work:
- **Linear independence of admission rates fails over number-field constants.** With $C=\mathbb{Q}(\sqrt2)$, $t=e^x$ and $u=e^{\sqrt2x}$, both generators are admissible but their rates $1,\sqrt2$ are dependent over $C$.
- **Transcendental constants are not representable.** $e^{x+3}=e^3e^x$ introduces the transcendental constant $e^3$, while the engine's constant fields are finite algebraic extensions only.

### 5.3 Negative fixtures, revised notes

- **N1, N7:** local valuation contradictions; accepted.
- **N2, N3:** non-constant residues; accepted.
- **N4:** at $t=e^x=0$, the first positive coefficient of a logarithmic derivative is itself in the image of $D+1$. After trace descent and $r=\sqrt x$ the condition becomes $db/dr+2rb=1$. A rational solution could have no finite poles, and no polynomial satisfies the equation.
- **N5, N6:** justified with $dt=t\,dx$ and the established algebraic obstructions. In the variable $t$, adjoining $x=\log t$ is already an elementary extension.
- **Gap:** there is no fixture with a genuinely varying positive-genus curve whose verdict depends on a complete relation test among several special-place classes.

## 6. The open piece, stated precisely

This is our paraphrase; please correct it against Bronstein (1990) and Blake (2026, Part II).

**Setting.** Let $E$ be algebraic over $K(t)$, where $t$ is an exp or log monomial over $K$, and $K=\mathbb{Q}(x)$ or a deeper certified tower. View $E$ as the function field of a curve over $\bar K$.

**Reduction and residues.** After Hermite-type reduction the integrand has only simple poles. Its residues at normal places must be constants; a non-constant residue is a non-elementarity certificate. Let $r_1,\dots,r_m$ be a $\mathbb{Q}$-basis of the residues, and $D_j$ the residue divisors supported on normal places.

**The condition.** Logarithm witnesses $u_j$ may also have zeros and poles on the special places $S$. Elementary integrability then requires, for each $j$, that the degree-corrected class of $D_j$ lie in the $\mathbb{Q}$-span of the classes supported on $S$, inside $\mathrm{Pic}^0$. A further condition applies to the remainder after subtracting the found logarithmic derivatives.

**Status by case:**

| Case | Status |
|---|---|
| Genus 0 | $\mathrm{Pic}^0$ is trivial, so witnesses exist, possibly over a quadratic constant extension. Decidable. |
| The span of special-place classes is finite (torsion) | Reduces to single-divisor torsion, which the engine decides, provided the specialization hypotheses are proved for a curve whose coefficients lie in $K$. |
| Isotrivial curve, special-place span of positive rank (your 2C) | Unclear to us. |
| Non-isotrivial curve, special-place span of positive rank (your 2D) | **Open.** Blake (Sept 2026) lists exactly this as open (§7.1), and our search found no complete method. |

## 7. Literature check (2026-12-02)

### 7.1 Read: full text or the decisive sections

| Source | Link | What it says for us |
|---|---|---|
| S. Blake, *Parallel Integration over Simple Radical Extensions* (Part I), arXiv 2608.29482v2 | [arXiv](https://arxiv.org/abs/2608.29482) | Abstract and introduction. Admissible logands are exactly the S-units of the integral closure for an explicit finite set S; complete description of the logarithmic part in genus 0. The parallel (Risch–Norman) method is "only a heuristic" unless its guesses are proved exhaustive. |
| S. Blake, *… II: Mixed Towers*, arXiv 2609.13643v3 (22 Sept 2026) | [arXiv](https://arxiv.org/abs/2609.13643) | Abstract, Remarks 8.5 and 8.14, Remark 9.1, Proposition 9.2, Conclusions. Radical anywhere in the tower; unified valuation lemma $v_P(Dg)=v_P(g)-(1+v_P(d_D))$. Three outcomes: an answer, `NotElementary` with a certificate, or "failed" (unknown). Certificates: a residue outside the constant field; a non-torsion residue divisor; and, for $m=2$ with $q$ squarefree when **every bound in force is proved**, an insoluble final system ("holomorphic remainder"). Open problems, quoted: "certified non-elementarity where a logand divisor is supported at finite places of a curve of genus ≥ 2 or has non-constant coordinates"; composita of non-flattening radicals; reducing the remaining undecided list "to the reduction systems of [Du–Raab], which decide exactly the membership questions it poses". |
| S. Blake, *… Charlwood's Integrals*, arXiv 2609.25616 | [arXiv](https://arxiv.org/abs/2609.25616) | Abstract. Fifty integrals chosen to defeat CAS of 2008: 49 verified answers and no wrong answer. The 50th, $\int\arcsin(x\sqrt{1-x^2})\,dx$, is not elementary, but the certificate is withheld on its genus-3 curve because completeness of the S′-units over a special prime cannot be verified. A ready test corpus. |
| S. Blake, *… III: Antiderivatives in Terms of Special Functions*, arXiv 2610.04477 | [arXiv](https://arxiv.org/abs/2610.04477) | Abstract only, when sent. **Corrected after the review:** page 6 corrects Part II's tower builder. A new exponential must first pass the Risch structure theorem, including the fractional case θ_k = θ′^d; without it 14 of Part II's answers changed and 7 were false non-elementarity certificates. Relevant to 9A. |
| M. Bronstein, *Symbolic Integration Tutorial*, ISSAC '98 | [PDF](https://www.math.kobe-u.ac.jp/HOME/taka/2007/knx/bronstein-tutorial-issac98.pdf) | Mixed-tower section. Recursive algorithm (Trager integral bases, Hermite reduction, resultants, RDEs by Puiseux matching at special places). The logarithmic part uses the same principality test as the algebraic case, with divisors built from finite places and "the infinite places at which ρ = ρᵢ". It makes no completeness claim for the mixed case. |
| D. Masser, U. Zannier, *Torsion points, Pell's equation, and integration in elementary terms*, Acta Math. 225 (2020) 227–312 | [open copy](https://archive.ymsc.tsinghua.edu.cn/pacm_download/117/11918-ACTA-2020-0225-0002-a002.pdf) | Introduction. Pencils of curves over $\bar{\mathbb{Q}}$ with a parameter treated as constant: integrable in elementary terms for at most finitely many parameter values, under stated conditions. Davenport's 1981 conjecture is false; a modified version is proved. Their Theorem 1.1(b): when a multiple of the point lies on an elliptic curve inside the Jacobian, Pell's equation becomes solvable (the point becomes torsion) at infinitely many parameter values. Supports C8; not an algorithm for our case. |
| H. Du, C. G. Raab, *Reduction systems and degree bounds for integration*, J. Symbolic Comput. 130 (2025) 102432 | [arXiv 2404.13042](https://arxiv.org/abs/2404.13042) | **Abstract only.** Formalizes Norman's completion of reduction systems; a refined completion that terminates more often; infinite complete systems (Airy, complete elliptic integrals); rigorous weighted degree bounds. Blake says it decides the membership questions his algorithm leaves to a guess. |
| S. Chen, L. Du, M. Kauers, *Lazy Hermite Reduction and Creative Telescoping for Algebraic Functions*, 2021 (venue not checked) | [arXiv 2102.06538](https://arxiv.org/abs/2102.06538) | Abstract. Hermite reduction for algebraic functions without a prior integral basis; pure algebraic case. A performance lead. |
| H. Du, Y. Gao, J. Guo, Z. Li, *Computing Logarithmic Parts by Evaluation Homomorphisms*, ISSAC 2023 | [PDF](https://haodu007.github.io/publication/logpart-paper/logpart-paper.pdf) | First two pages. Evaluation-based logarithmic parts for transcendental (monomial) extensions only. A performance lead for exp/log towers. |
| R. van Bommel, D. Holmes, J. S. Müller, *Explicit arithmetic intersection theory and computation of Néron–Tate heights*, arXiv 1809.06791 (venue not checked) | [arXiv](https://arxiv.org/abs/1809.06791) | Abstract and introduction. An algorithm for intersection pairings on arithmetic surfaces and canonical heights over **global** fields, implemented over $\mathbb{Q}$. Not our field (§8). |
| B. Poonen, *Heuristics for the arithmetic of elliptic curves*, Proc. ICM 2018, vol. 2 | ICM proceedings | §4. Ranks over global function fields are unbounded (Tate–Shafarevich, Ulmer). Cites Hindry, "Why is it difficult to compute the Mordell–Weil group?" (2007). Background. |
| D. J. Jeffrey, *Integration to obtain expressions valid on domains of maximum extent*, ISSAC 1993 | [ACM](https://doi.org/10.1145/164081.164088) | Full text (supplied by the owner). Integrators should return expressions valid on the widest domain; spurious discontinuities break definite integrals; discusses the Rioboo algorithm; cites Rioboo's 1991 thesis. |
| R. M. Corless et al., *Symbolic-Numeric Integration of Rational Functions*, 2017 | [arXiv 1712.01752](https://arxiv.org/abs/1712.01752) | §2. Real logs and arctangents from LRT output via Rioboo's observation $\frac{d}{dx}\, i\log\frac{X+iY}{X-iY}=\frac{d}{dx}\,2\arctan\frac{X}{Y}$, and a rule combining arctangent terms. |
| *Introduction to the Symbolic Integration System* (Chinese), arXiv 1309.6655 | [arXiv](https://arxiv.org/abs/1309.6655) | §2.8. Pseudocode for LogToReal and LogToAtan (Rioboo): substitute $z=u+iv$, split real and imaginary parts, sum over real solutions with $v>0$. |

**Downloaded but not yet read:** C. G. Raab, *Definite Integration in Differential Fields*, PhD thesis, JKU Linz, 2012 ([PDF](https://www3.risc.jku.at/people/ppaule/theses/phd_raab.pdf)).

### 7.2 Found but not accessible (blocked, paywalled or moved)

| Source | Why it matters | Status |
|---|---|---|
| B. L. Miller, *On the Integration of Elementary Functions: Computing the Logarithmic Part*, PhD thesis, Texas Tech, 2012 | An algorithm for the logarithmic part of an exp/log tower followed by an algebraic extension, justified with Gröbner bases (from secondary descriptions). Exactly 9C. | [Repository](https://ttu-ir.tdl.org/server/api/core/bitstreams/6a1324fa-b43d-4efe-9cfe-a95480f2dc86/content) returns 403 to automated access. We did not use an unofficial copy. |
| L. Juan, *On the integration of algebraic functions: computing the logarithmic part* (venue unknown) | Same topic; abstract snippet: algorithms for algebraic functions and for transcendental elementary extensions. | [Semantic Scholar entry](https://www.semanticscholar.org/paper/On-the-integration-of-algebraic-functions:-the-part-Juan/4d24b7e5a2cb0abc503cf6d901c41391e56274e2) returns 403. |
| L. Juan, AMS abstracts (2022 meeting; "Some remarks on the integration of algebraic functions") | Describe Miller's method; note the logarithmic part in algebraic extensions "remained difficult". | [2022](https://community.ams.org/amsmtgs/2211_abstracts/1100-13-384.pdf) returns 403; [other](https://community.ams.org/amsmtgs/2249_abstracts/1131-14-310.pdf) not fetched. |
| M. Bronstein, *The Risch differential equation on an algebraic curve*, ISSAC '91, 241–246 | 9B. | [ACM](https://doi.org/10.1145/120694.120731) returns 403. |
| M. Bronstein, *Integration of Elementary Functions*, J. Symbolic Comput. 9 (1990) 117–173 | The mixed algorithm itself. | [DOI](https://doi.org/10.1016/S0747-7171(08)80027-2), paywalled. |
| M. Bronstein, *Symbolic Integration I*, 2nd ed., Springer 2005, §2.8 | Rioboo's real-form algorithm. | [DOI](https://doi.org/10.1007/b138171), paywalled. |
| D. Schultz, *Trager's algorithm for integration of algebraic functions revisited*, preprint 2015 | Completes Trager for curves over finitely generated extensions of $\mathbb{Q}$, which may cover curves with $x$ in their coefficients; torsion by reduction at two primes. | The [old link](https://tthsqe12.github.io/algebraic_integration.pdf) now returns 404. |
| S. T. Boettner, *Mixed Transcendental and Algebraic Extensions for the Risch–Norman Algorithm*, PhD thesis, Tulane, 2010 | Mixed towers in the parallel method. | Cited by Blake; not located. |
| J. H. Davenport, *On the Integration of Algebraic Functions*, LNCS 102, 1981 | Torsion background. | [DOI](https://doi.org/10.1007/3-540-10290-6), paywalled. |
| *An unwinding number pair for continuous expressions of integrals*, J. Symbolic Comput., 2020 | Continuous real forms. | [ScienceDirect](https://sciencedirect.com/science/article/abs/pii/S0747717120300456), paywalled. |
| J. Hriljac, *The Néron–Tate height and intersection theory on arithmetic surfaces* (thesis) | §8. | [ResearchGate listing](https://www.researchgate.net/publication/34386122_The_Neron-Tate_height_and_intersection_theory_on_arithmetic_surfaces) only. |
| A remark attributed to Bronstein that his method is not complete in the mixed case | Status of the mixed algorithm. | [Forum thread](https://groups.google.com/g/comp.soft-sys.math.maple/c/5CcPIR9Ft-Y/m/xYfGiyJauuoJ); seen only as a search snippet. |

### 7.3 Searched for and not found

- **A complete method for Case 2D.** Searches covered: completeness of Bronstein's mixed algorithm; the logarithmic part for algebraic functions over transcendental bases, 2025–2026; exact linear dependence on Jacobians or Mordell–Weil groups over function fields; a decision procedure from Masser–Zannier.
- **An explicit algorithm for linear dependence of points on a Jacobian over a characteristic-0 function field with algebraically closed constants.** We found descriptions of Shioda's height formula for elliptic surfaces and algorithms over global fields only.
- **Exact citations or full text** for Rioboo's 1991 thesis (*Quelques aspects du calcul exact avec les nombres réels*, cited by Jeffrey), Jeffrey and Rich's 1994 ACM TOMS paper on spurious discontinuities (cited as [JR94] in the REDUCE TRIGINT manual), and Ulmer's lecture notes "Elliptic curves over function fields".
- **Recent work (2023–2026) on presenting real-form antiderivatives:** root sums versus explicit real algebraic numbers, and readable domains of validity.

## 8. Our hypothesis for Case 2D (unverified; please test it)

**Idea.** When the curve's Jacobian has no constant part, deciding rational-span membership might reduce to exact linear algebra on canonical heights.

**Setting.** Take $K=\mathbb{Q}(x)$, so one transcendental layer sits under the algebraic one. The classes of the residue divisors $D_j$ and of the special-place divisors give points of $J(K')$, where $J$ is the Jacobian and $K'$ is a finite extension of $\bar{\mathbb{Q}}(x)$. Principality is purely algebraic, so the derivation plays no role here.

**Argument.**
1. If the $K'/\bar{\mathbb{Q}}$-trace of $J$ is zero, the Lang–Néron theorem makes $J(K')$ finitely generated.
2. Over such a function field the Néron–Tate height is a positive-definite quadratic form on $J(K')/\mathrm{tors}\otimes\mathbb{R}$, with **rational** values given by intersection numbers on a model fibred over the curve of $K'$. For elliptic curves this is Shioda's height formula.
3. Then $[D]\in\mathrm{span}_{\mathbb{Q}}\{[S_1],\dots,[S_k]\}$ exactly when adding $D$ does not raise the rank of the Gram matrix. All entries are exact rationals, so this is an exact decision.
4. A rational kernel vector, scaled to integers, gives a combination that is torsion. Torsion of $J(K')$ is finite and computable by reduction, so the witness can then be built by a Riemann–Roch principality test. Both directions would be constructive.

**Obstacles we see:**
1. **Exact intersection numbers** need a regular or minimal model over the base curve: Tate's algorithm in genus 1, much harder in higher genus.
2. **Constant parts.** If the trace is nonzero (isotrivial pieces), the constant part involves heights over number fields: real numbers, which need different tools such as effective bounds on relation coefficients. That point is from memory and unverified.
3. **Deeper towers.** If $K$ has transcendence degree 2 or more (for example $\mathbb{Q}(x,e^x)$), $K'$ is the function field of a higher-dimensional variety; we do not know the algorithmic status of heights there.
4. **Field of definition.** Witnesses must lie in $E$ extended by algebraic *constants*, not by algebraic functions of $x$. We believe Galois descent handles $K$-rational divisors; please check.
5. **The formulation itself.** §6 is a paraphrase and must be checked against Bronstein (1990).

**What we need from you:** Is this sound? Is it known in the integration literature? What exactly is computable? Where does it fail? Cite primary sources.

## 9. Readability track (owner decision 2026-12-02: runs now)

### 9.1 What users see today

| Integral | Displayed |
|---|---|
| $\int\frac{dx}{x^2+1}$ | $L_1+C$, with $q_1(a)=a^2+\tfrac14$ and $G_1(x,a)=x+2a$. The page never says $\arctan x$. |
| $\int\frac{dx}{x^3+1}$ | $\sum_{a^3-1/27=0}a\log(x+3a)$; the rational root $a=\tfrac13$ is not split out. |
| $\int\frac{e^x}{e^x+1}dx$ | $\sum_{a:\,a-1=0}\log(1+e^x)$ rather than $\log(1+e^x)$. The condition $e^x+1\ne0$ is listed twice, with internal origin labels such as "Log norm (primitive.log.0.norm)"; it is always true for real $x$. |
| $\int e^{x^2}dx$ | "Verified non-elementary", explained only as "a complete rational differential-equation certificate obstructs a Laurent component". |

### 9.2 Decision and constraints

**Owner's choice (option A).**
- The main answer line shows the most familiar verified form, for example $\tfrac13\ln|x+1|-\tfrac16\ln(x^2-x+1)+\tfrac1{\sqrt3}\arctan\tfrac{2x-1}{\sqrt3}+C$.
- The root-sum form moves under "Exact form".
- When no familiar form exists, the root sum (with rational roots split out) stays the answer. Example: residues that are irrational algebraic numbers of degree 5.

**Constraints:**
- **Rewrites are separate verified transformations.** The decision verifier ties the primitive's terms to the recorded LRT components, so a prettier form cannot simply replace them.
- **Capability is never restricted,** and the original verified form is always available.
- **The answer-first lifecycle is kept.**
- **Notation:** rendered answers use $e^{r}$, not $\exp(r)$; an answer stays on one row when it fits.
- **The result format question is open.** Results use a typed result document (schema 7); the formal rational antiderivative is a dedicated kind with "formal local complex" meaning. We have not settled whether real forms fit the ordinary kind (whose MathJSON already has Arctan, Sqrt and Abs) or need a new version. The owner dislikes adding versions.

### 9.3 Planned components

| # | Component |
|---|---|
| R1 | **Split rational roots** out of root polynomials, and possibly factor them completely over $\mathbb{Q}$. Degree-1 factors print as plain $c\log G(x,c)$. |
| R2 | **Real form** by Rioboo's LogToReal/LogToAtan: real logarithms $\log(A^2+B^2)$ and arctangents of **polynomials**, for continuity (Jeffrey 1993). Real-domain conditions such as $\ln|x+1|$. |
| R3 | **Shorter alternatives** when smaller: a pole/residue form, or log arguments scaled to integer coefficients. |
| R4 | **Conditions in plain mathematics:** no internal origin labels; drop restrictions that are always true for real $x$; merge duplicates. |
| R5 | **Readable non-elementarity explanations** from the checked certificates: non-constant residue, Laurent/RDE obstruction, non-torsion divisor. |
| R6 | **Typed printing** of root sums and definitions through the project's printer instead of hand-built LaTeX strings. |

The track covers the classes users get today (rational, one exponential family). It must extend to log, algebraic and mixed answers at adoption: trace-logs, radicals, $\log(u+\sqrt{\dots})$ forms.

## 10. Questions for you, most important first

1. **Case 2D.**
   - Is there a complete algorithm for the logarithmic part when an algebraic function sits over an exp/log base and the curve has positive genus and varies with $x$?
   - Evaluate §8.
   - If no complete method exists, state the exact boundary. How the engine reports an undecided case is the owner's decision; give options, not a choice.
2. **Miller and Juan.** If you can read them: what exactly does their algorithm decide, under which hypotheses, and does it cover Case 2D? How does it compare with Bronstein (1990) and Blake Part II §7?
3. **9B.** What is a complete method for the Risch equation (and the parametric version needed by limited integration) over an algebraic parent whose coefficients differentiate (C1)? Does Bronstein (1991) suffice? How should bounds be derived at ramified and special places? Does Du–Raab (2025) apply?
4. **Constants in mixed towers.**
   - What is the completion step beyond the intersection of orders (C2)?
   - How should hidden algebraic constants be handled?
   - What should happen when normalization meets a transcendental constant such as $e^3$ from $e^{x+3}$?
5. **Your previous review.** Respond to C1–C9 and §5.3.
6. **Fixtures.** Give a varying positive-genus pair (one elementary, one not) whose verdict depends on a complete relation test among several special-place classes, each with an independent proof.
7. **Readable answers.**
   - Is Rioboo's method the right basis for R2 for rational and one-exponential answers, and what are its exact continuity guarantees?
   - How should domains of validity and real conditions be presented?
   - What should replace a root sum when real residues have no radical form?
   - What do readable algebraic and mixed answers look like?
   - How do Maple, Mathematica, FriCAS and SymPy present these cases, with citations?
   - What is the minimal result-format change: is a verified real form expressible as ordinary MathJSON with Arctan, Log, Abs and Sqrt plus conditions?
8. **Readable proofs.** For each certificate type (non-constant residue, Laurent/RDE obstruction, non-torsion divisor, holomorphic remainder), what short explanation is honest and checkable by a student?
9. **Roadmap order.** Is 9A → 9B → research → 9C → 9D sound? Is any prerequisite missing (for example parametric RDEs over algebraic parents before 9C)?

## Appendix A. Your fixtures, kept for acceptance

**Positive (verified by exact differentiation):**

| ID | Integrand | Primitive |
|---|---|---|
| P1 | $e^{\sqrt x}$ | $2(\sqrt x-1)e^{\sqrt x}$ |
| P2 | $\dfrac{x\ln(x+\sqrt{x^2+1})}{\sqrt{x^2+1}}$ | $\sqrt{x^2+1}\ln(x+\sqrt{x^2+1})-x$ |
| P3 | $\dfrac{(2-\sqrt x)e^{\sqrt x}-2}{2\sqrt x\,(e^{\sqrt x}-1)^2}$ | $\dfrac{\sqrt x}{e^{\sqrt x}-1}+\ln(e^{\sqrt x}-1)-\sqrt x$ |
| P4 | $\dfrac{(y^2-x^2)\,x\,e^y}{y(e^y-1)}$ with $(y^2-x^2)^2=2$ | $(y^2-x^2)\ln(e^y-1)$ |
| P5 | $u=\sqrt{1+e^x}$ | $2u+\ln\dfrac{u-1}{u+1}$ (compatible local branch) |
| P6 | $\dfrac{\ln^2x-3\ln x}{x\sqrt{\ln^2x+1}\,(\ln x-1)^2}$ | $\dfrac{\sqrt{\ln^2x+1}}{\ln x-1}+\ln(\ln x+\sqrt{\ln^2x+1})$ |
| P7 | $\tfrac12e^x\sqrt{1+e^x}\,e^{\sqrt{1+e^x}}$ | $(e^x+3-2\sqrt{1+e^x})\,e^{\sqrt{1+e^x}}$ |
| P8 | $\dfrac{(3t^3-2t^2+(x+1)t)u-t^4+(x-1)t^2+2t}{2u(t^3-t^2+xt+1)}$, $t=e^x$, $u^2=t^3+xt+1$ | $\ln(\sqrt{e^{3x}+xe^x+1}+e^x)$ |

**Negative (non-elementary; see §5.3 for the revised notes):**

| ID | Integrand |
|---|---|
| N1 | $e^{\sqrt x}/x$ |
| N2 | $1/(e^{\sqrt x}-\sqrt x)$ |
| N3 | $x/(\sqrt{1+e^x}-2)$ |
| N4 | $\sqrt{x+e^x}$ |
| N5 | $e^x/\sqrt{e^{3x}+e^x+1}$ |
| N6 | $\dfrac{e^x(\sqrt{e^{3x}-2}+5)}{2(e^x-3)\sqrt{e^{3x}-2}}$ |
| N7 | $e^{\sqrt{1+e^x}}/(1+e^x)$ |

## Appendix B. Further corpus

Blake's run of Charlwood's fifty integrals ([arXiv 2609.25616](https://arxiv.org/abs/2609.25616)) gives 49 verified answers and one non-elementary integral. Several contain inverse trigonometric functions, which are outside this reconstruction until trig support is decided; the rest are candidates for the mixed gates and for adoption testing.
