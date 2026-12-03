# Integration: Mixed Algebraic–Transcendental Decisions & Readability — Review Handoff

**Date:** 2026-12-02

**In reply to:** `integration-mixed-and-readability-review-handoff.md`

**Status:** Comprehensive outside review answering §10 Questions 1–9, auditing §5 (C1–C9) and §7, testing the §8 hypothesis, supplying a verified varying positive-genus fixture pair (**P9**, **N8**), and advising on §9 readability.

All recommendations strictly uphold the project's ground rules: general decision procedures per mathematical class, independent exact derivative verification, complete replayable negative certificates, zero false negatives (undecided is always honest), no unapproved heuristics, work-count budgets + user Stop (no wall-clock caps), exact arithmetic, and answer-first with optional verified readable rewrites.

## 0. Executive Summary: Two High-Impact Findings

1. **Superior Alternative to §8 for Case 2D — The Algebraic Manin–Chai Map (Gauss–Manin Connection + Parametric Linear Differential System):**
   Your §8 hypothesis (rational-valued canonical height Gram matrix) is mathematically sound when the Jacobian has zero $K'/\bar{\mathbb{Q}}$-trace, *but* computing exact Néron–Tate heights in genus $g \ge 2$ requires constructing a regular minimal proper model of an arithmetic surface (and higher-dimensional projective models when $\operatorname{trdeg}(K/\bar{\mathbb{Q}}) \ge 2$). By **Manin's Theorem of the Kernel** (Manin 1963; Coleman 1990; Chai 1991; Bertrand 2020), linear dependence in $J(K)/\bigl(\operatorname{Tr}_{K/C}(J)(C) + J(K)_{\text{tors}}\bigr)$ reduces instead to solving a **parametric first-order linear differential system**
   $$\nabla_D(\mathbf{w}) = \sum_{i} c_i \mathbf{v}_i$$
   in $H^1_{\text{dR}}(C/K) \cong K^{2g}$—requiring **zero minimal regular models, zero Tate's algorithm, and zero surface-singularity resolution**, while working uniformly for **every genus $g \ge 1$** and **every transcendence degree $\ge 1$**. Moreover, **Barkatou's parametric linear differential system solver** (1999/2012) simultaneously discharges **three** core subsystems: 9A constant-field completion, 9B coupled/parametric RDEs over algebraic parents, and 9C Case 2D Manin–Chai.
2. **Urgent Catch in Blake Part III (`arXiv:2610.04477`):**
   Section 7.1 skipped past Blake Part III's body assuming it was only about special functions. In fact, Part III (p. 6) discloses a critical erratum to Part II: missing **fractional exponential refinements** ($\theta_k = \theta'^d$ from the Risch Structure Theorem) caused **seven false non-elementarity certificates in Part II**. Step 9A's structure-theorem admission layer must explicitly handle fractional root-refinements of exponential generators before issuing any negative certificate.

---

## 1. Case 2D: Completeness, Evaluation of §8, and Superior Machinery (§10.1)

### 1.1 Exact Completeness Status

There is still **no single published, end-to-end complete implementation** in the symbolic integration literature that decides the general Case 2D logarithmic part for arbitrary non-isotrivial curves of genus $g \ge 2$ with arbitrary $K/\bar{\mathbb{Q}}$-trace. However, the mathematical obstruction splits sharply into two orthogonal parts:

* **The traceless (genuinely varying) part** $J / \operatorname{Tr}_{K/C}(J)$: **provably decidable** (via the Manin–Chai engine below, or Shioda heights in genus 1).
* **The constant/isotrivial part** $\operatorname{Tr}_{K/C}(J)(C)$ (points defined over a number field $\bar{\mathbb{Q}}$): deciding linear dependence among $\bar{\mathbb{Q}}$-rational points on a fixed abelian variety over a number field requires **real-valued** archimedean Néron–Tate heights (not exact rationals) plus an **effective lower bound on the non-degenerate regulator / successive minima** (David–Hindry / Masser–Wüstholz / LLL + explicit height-difference bounds)—feasible in genus 1–2 with effective bounds, still open/unimplemented in general genus.

### 1.2 Evaluation of Your §8 Hypothesis (Canonical Height Gram Matrix)

* **Verdict on mathematical soundness:** **Sound for traceless Jacobians**, even in higher transcendence degree—with three clarifications:
  1. **Transcendence degree 1 ($K'/\bar{\mathbb{Q}}$ a 1D function field):** By the Lang–Néron theorem and the Faltings–Gross–Hriljac theorem ([Müller PhD thesis](https://www.mathe2.uni-bayreuth.de/stoll/papers/PhdThesisMueller.pdf), snippet), if $\operatorname{Tr}_{K'/\bar{\mathbb{Q}}}(J) = 0$, the canonical height pairing $\langle \cdot, \cdot \rangle : J(K') \times J(K') \to \mathbb{Q}$ is **exact rational-valued**, symmetric, positive-definite on $J(K')/J(K')_{\text{tors}}$, and its nullspace on $\operatorname{span}_{\mathbb{Q}}\{D, S_1, \dots, S_k\}$ yields exact rational relation coefficients.
  2. **Transcendence degree $\ge 2$ (Obstacle 3):** The geometric height *still* takes exact rational values. Over any finitely generated extension $K/\bar{\mathbb{Q}}$ of $\operatorname{trdeg} \ge 1$ with projective model $(S, M)$, Tate's geometric canonical height $\hat{h}_L^M : A(K) \to \mathbb{Q}_{\ge 0}$ is defined via intersection numbers on integral models and vanishes identically on $\operatorname{Tr}_{K/\bar{\mathbb{Q}}}(A)(\bar{\mathbb{Q}}) + A(K)_{\text{tors}}$ ([Yuan–Xie, *Geometric Bogomolov Conjecture*, §1.1](https://faculty.bicmr.pku.edu.cn/~yxy/preprints/geometric_bogomolov.pdf), PDF text snippet).
  3. **Galois descent (Obstacle 4):** **Valid.** If $D$ and the special-place generators are $\operatorname{Gal}(\bar{K}/K)$-invariant divisor classes, a rational relation over $\bar{K}$ averages over the finite Galois orbit of any minimal splitting extension to give a relation over $K$. Once a principal multiple $m\bigl(D - \sum q_i S_i\bigr) = \operatorname{div}(u)$ exists over $\bar{K}$ with $D, S_i$ defined over $K$, Riemann–Roch over $K$ (at most over a finite extension of the **constant field** $C$ to normalize the leading constant) constructs $u \in E \otimes_C \bar{C}$ without adjoining algebraic functions of $x$.
* **Where §8 fails practically:**
  * **Genus 1 over $\mathbb{Q}(x)$:** 100% practical right now via Tate's algorithm + **Shioda's exact height pairing** ([arXiv:2512.25009v2](https://arxiv.org/html/2512.25009v2); [arXiv:2603.24666v2](https://arxiv.org/html/2603.24666v2); full HTML snippets).
  * **Genus $g \ge 2$:** Exact intersection numbers require a **regular minimal proper model** over the base curve $B$ (resolution of 2D arithmetic surface singularities). In genus 2, Müller & Stoll's Kummer-surface method computes local non-archimedean height corrections iteratively without a full regular model ([Müller–Stoll PDF](https://www.mathe2.uni-bayreuth.de/stoll/papers/g2heights-revision2.pdf), PDF text snippet), but general genus $g \ge 3$ and $\operatorname{trdeg} \ge 2$ have no practical model-building algorithm.
  * **Nonzero $K'/\bar{\mathbb{Q}}$-trace (Obstacle 2):** On any constant/isotrivial abelian subvariety $A_0$, the geometric function-field height is identically $0$, so the Gram matrix has a false kernel on $A_0(\bar{\mathbb{Q}})$ and **cannot certify non-dependence** unless $\operatorname{Tr}_{K'/C}(J) = 0$ is proved first.

### 1.3 Superior Machinery: The Algebraic Manin–Chai Map (Gauss–Manin Connection)

Instead of constructing minimal regular surfaces for genus $g \ge 2$, use **Manin's Theorem of the Kernel** ([Coleman 1990](https://www.e-periodica.ch/digbib/view?lang=en&pid=ens-001%3A1990%3A36%3A%3A565), snippet; [D. Bertrand, AFST 2020](https://www.numdam.org/articles/10.5802/afst.1662/), PDF snippet; [D. Bertrand slides](https://webusers.imj-prg.fr/~daniel.bertrand/Recherche/rpdf/DB_Thuebeamer.pdf), full text snippet; [T. Scanlon, Nov 2023](https://math.berkeley.edu/~scanlon/papers/Geomod23.pdf), PDF text snippet):

* **Theorem (Manin 1963; Coleman 1990; Chai 1991; Bertrand–Pillay):** Let $(K, D)$ be a characteristic-0 differential field with algebraically closed constant field $C$, and let $J/K$ be an abelian variety (the Jacobian of a smooth curve $C_K$). Let $\tilde{J}$ be the universal vectorial extension of $J$ with Lie algebra $L\tilde{J} \cong H^1_{\text{dR}}(C_K/K)^\vee$ (dimension $2g$) equipped with the Gauss–Manin connection $\nabla_D$. The **cohomological Manin map**
  $$M_K : J(K) \longrightarrow \operatorname{Coker}\!\bigl(\nabla_D : L\tilde{J}(K) \to L\tilde{J}(K)\bigr)$$
  is a $\mathbb{Z}$-linear homomorphism whose kernel is **precisely** $J(K)_{\text{tors}} + \operatorname{Tr}_{K/C}(J)(C)$, and $M_K \otimes 1_{\mathbb{Q}}$ is **injective on $\bigl(J(K)/\operatorname{Tr}_{K/C}(J)(C)\bigr) \otimes \mathbb{Q}$**.
* **Algorithmic Reduction (Uniform for All Genus $g \ge 1$ and All Tower Depths $K$):**
  1. Compute an explicit $K$-basis of $H^1_{\text{dR}}(C_K/K)$ (dimension $2g$, via algebraic de Rham / Griffiths–Dwork / Hermite reduction) and its $2g \times 2g$ Gauss–Manin connection matrix $G_D \in K^{2g \times 2g}$ with respect to the tower derivation $D$.
  2. For each divisor class $[D_i] \in \{[D], [S_1], \dots, [S_k]\}$, compute its explicit algebraic Manin cocycle vector $\mathbf{v}_i \in K^{2g}$ (purely algebraic differentiation of the Abel–Jacobi pairing / $D$-group logarithmic derivative on $\tilde{J}$; see [Bertrand–Pillay](https://webusers.imj-prg.fr/~daniel.bertrand/Recherche/rpdf/LW_DBAPfinal.pdf), PDF snippet, and [Ran Tian](https://tianran.github.io/davenport.pdf), PDF text snippet).
  3. Test linear dependence in $\operatorname{Coker}(\nabla_D)$ by solving the **parametric first-order linear differential system over $K$**:
     $$D\mathbf{w} + G_D\,\mathbf{w} = c_0 \mathbf{v}_0 + \sum_{i=1}^k c_i \mathbf{v}_i, \qquad \mathbf{w} \in K^{2g},\; c_i \in C.$$
     Over $K = \mathbb{Q}(x)$, this is **100% decidable** by **Barkatou's rational-solution algorithm for linear differential systems** (1999) + inhomogeneous/parametric extension ([IntegrableConnections / Barkatou–Cluzeau–El Bacha–Weil, ISSAC 2012](https://www.unilim.fr/pages_perso/thomas.cluzeau/Packages/IntegrableConnections/PDS.html), full page text); over a deeper transcendental tower $K$, it reduces to the 9B/9D parametric coupled-RDE solver.
  4. **Exactness & Zero-False-Negative Guarantee:**
     * **Negative verdict (`NotElementary`):** If the parametric system has **no solution with $c_0 \ne 0$**, then $[D] \notin \operatorname{span}_{\mathbb{Q}}\{[S_1], \dots, [S_k]\}$ **unconditionally—even without knowing whether $\operatorname{Tr}_{K/C}(J) = 0$**. Any relation $[D] = \sum q_i [S_i] \pmod{\text{tors}}$ maps to $0$ under $M_K$ regardless of the trace, so non-existence of a solution in $\operatorname{Coker}(\nabla_D)$ is always an airtight non-elementarity certificate with zero trace assumption.
     * **Positive verdict:** If a rational relation $(c_0, \dots, c_k)$ exists in $\operatorname{Coker}(\nabla_D)$, test whether $c_0 D - \sum c_i S_i$ is torsion (via good-reduction LCM + characteristic-0 Riemann–Roch principality test). If it is torsion, construct and verify the witness. If it is **not** torsion, you have detected a genuine **constant/isotrivial trace component** in $\operatorname{Tr}_{K/C}(J)(C)$, which drops cleanly into `undecided` rather than ever issuing a false verdict.
* **False-Negative Guard:** Per [Masser–Zannier (2020)](https://archive.ymsc.tsinghua.edu.cn/pacm_download/117/11918-ACTA-2020-0225-0002-a002.pdf) (PDF snippet), always run the Manin–Chai parametric system over the **generic differential field $K$** (where $x$ is transcendental), never by specializing $x \mapsto x_0$ after applying the operator.

### 1.4 Reporting Options for the Owner (Nonzero Constant-Trace Boundary)

When a relation exists in $\operatorname{Coker}(\nabla_D)$ but $c_0 D - \sum c_i S_i$ is not torsion (meaning the residual class lies in the constant/isotrivial trace $\operatorname{Tr}_{K/C}(J)(C)$):

* **Option 1 (Strictest & cleanest for 9C):** Return `undecided` with structured reason: `"residue divisor modulo special places projects into the constant/isotrivial part of the Jacobian (nonzero trace); relation over number-field points not decided"`.
* **Option 2 (Genus 1–2 extension later):** Run Manin–Chai first; if a constant-trace component survives in genus 1 or 2 over $\mathbb{Q}$, optionally route to a future number-field height/regulator prover with effective lower bounds.

---

## 2. Miller (2012) and Lourdes Juan (2015) (§10.2)

* **Access status:** Both `ttu-ir.tdl.org` (403) and ACM CCA 49(1) p. 25 (paywalled) remain blocked to direct full-PDF download, but live search snippets from the TTU repository ([Miller, May 2012](https://ttu-ir.tdl.org/server/api/core/bitstreams/6a1324fa-b43d-4efe-9cfe-a95480f2dc86/content), search snippets) and [DBLP](https://dblp.org/db/journals/cca/cca49) establish the following verified facts:
  * **Authorship:** The thesis author is **Brian L. Miller** (May 2012, advisor **Lourdes Juan**, Texas Tech University); Lourdes Juan's June 2015 note (*ACM Communications in Computer Algebra* 49(1), p. 25) is a 1-page abstract summarizing that work.
  * **Method:** Builds directly on **Kauers' Gröbner-basis method** (*"An algorithm by Kauers [16] uses Gröbner bases instead of divisors to alleviate..."*) to replace explicit divisor/Riemann–Roch computations with ideal/Gröbner computations for the logarithmic part of algebraic and mixed extensions.
  * **Comparison with Case 2D, Bronstein (1990), and Blake Part II §7:** Replacing divisor arithmetic with Gröbner bases does **not** solve the Mordell–Weil linear dependence problem over function fields (Case 2D); it is an algebraic reformulation of Bronstein (1990) / Trager's divisor-principality search (bounded degree/order), not a decision procedure for $\operatorname{span}_{\mathbb{Q}}(S)$ on a varying positive-genus curve. Blake Part II §7 ([arXiv:2609.13643v3](https://arxiv.org/html/2609.13643v3), HTML snippets) already improves on Bronstein (1990) via the unified valuation shift $\delta_P = 1 + v_P(\mathfrak{d}_D)$ and explicitly leaves Case 2D open.

---

## 3. Step 9B: Complete Method for RDE & Parametric RDE Over an Algebraic Parent (§10.3)

Writing $y = \sum_{i=1}^n c_i w_i$ in an integral basis $\{w_1, \dots, w_n\}$ of an algebraic extension $E/B$ (where $B$ is a differential field whose coefficients differentiate) transforms the scalar RDE $Dy + f y = g$ and the parametric RDE $Dy + fy = \sum_{j=1}^m \alpha_j g_j$ into an **$n \times n$ coupled first-order linear differential system** over $B$:
$$D\mathbf{c} + A\,\mathbf{c} = \sum_{j=1}^m \alpha_j\,\mathbf{b}_j, \qquad A \in B^{n \times n},\; \mathbf{b}_j \in B^n,\; \alpha_j \in C_B.$$

* **When $B = C(x)$ (pure algebraic base — Step 9B's primary case):**
  * **Bronstein (ISSAC '91, pp. 241–246)** and his stronger follow-up **Bronstein (ETHZ 1992)**, *"On solutions of linear ordinary differential equations in their coefficient field"* ([ETHZ PDF](https://www.research-collection.ethz.ch/bitstreams/97bb4277-e97c-4c00-8d39-7120ba76756c/download), PDF text snippet), give a complete rational algorithm for $Dy + fy = g$ directly on an algebraic curve over $C(x)$ via balanced factorizations at finite, infinite, and ramified places.
  * **Superior Matrix Algorithm (handles parametric RDE directly without cyclic-vector coefficient blowup):** **M. A. Barkatou (1999)**, *"On Rational Solutions of Systems of Linear Differential Equations"*, *J. Symbolic Comput.* 28(4–5), 547–567, and **Barkatou, Cluzeau, El Bacha & Weil (ISSAC 2012)** ([IntegrableConnections](https://www.unilim.fr/pages_perso/thomas.cluzeau/Packages/IntegrableConnections/PDS.html), full page text):
    * Applies **super-reduction / Moser reduction** directly to $A(x) \in C(x)^{n \times n}$ to compute exact universal denominator bounds $d(x)$ at every finite pole and exact degree bounds at $\infty$ via indicial equations of the leading matrix, reducing to an exact finite-dimensional linear system over $C$ for $(\mathbf{c}, \alpha_1, \dots, \alpha_m)$.
    * **Architectural payoff:** Implementing Barkatou's parametric system solver once discharges **9A** (constant-field completion), **9B** (coupled/parametric RDE over algebraic curves), and **9C** (Case 2D Manin–Chai).
* **When $B$ is a deeper exp/log tower (Step 9D alternation):**
  * Extend the matrix algorithm recursively over a monomial $t$ over $B_0$ using **Blake Part II's unified valuation shift** $\delta_P = 1 + v_P(\mathfrak{d}_D)$ ([arXiv:2609.13643v3, §4](https://arxiv.org/html/2609.13643v3), HTML snippet) at normal ramified places, plus Bronstein's coupled differential system machinery (*Symbolic Integration I*, Ch. 8) / Puiseux matching at special places ($t = 0, \infty$) where the leading derivation term vanishes.
* **Does Du & Raab (JSC 2025, `arXiv:2404.13042`) apply to 9B?**
  * **No.** Reading the PDF text ([arXiv:2404.13042](https://arxiv.org/pdf/2404.13042), pp. 1–5) confirms Du–Raab (2025) is formulated strictly for **purely transcendental differential fields** $(F, \partial) = (C(t_1, \dots, t_n), \partial)$ where $t_1, \dots, t_n$ are algebraically independent over $C$, to derive rigorous weighted degree bounds for Risch–Norman numerator ansätze. It does not solve coupled RDEs over algebraic curves.

---

## 4. Constants in Mixed Towers (§10.4)

### 4.1 Exact Completion Step Beyond $\mathcal{O}_{\text{fin}} \cap \mathcal{O}_\infty$ (Resolving C2)

Let $B$ be a certified differential field with constant field $C_B$, let $t$ be a monomial over $B$ with $C_{B(t)} = C_B$, and let $E$ be a finite algebraic extension of $B(t)$ of degree $n$.

1. **Step 1:** Intersect the finite and infinite $t$-orders: $R := \mathcal{O}_{\text{fin}} \cap \mathcal{O}_\infty \subseteq E$. This gives the exact **relative algebraic closure of $B$ in $E$** ($R = E \cap \bar{B}$), a finite-dimensional $B$-algebra of dimension $r \le n$ with $D(R) \subseteq R$.
2. **Step 2 (The missing completion step):** Every constant $c \in C_E$ is algebraic over $C_B \subseteq B$, so $C_E \subseteq R$ necessarily. Compute a $B$-basis $\{e_1, \dots, e_r\}$ of $R$ and the derivation matrix $M \in B^{r \times r}$ defined by $D(e_j) = \sum_{i=1}^r M_{ij} e_i$. Then:
   $$C_E = \ker(D|_R) = \left\{\sum_{i=1}^r a_i e_i : a_i \in B,\; D\mathbf{a} + M\mathbf{a} = \mathbf{0}\right\}.$$
   Solving the homogeneous first-order system $D\mathbf{a} + M\mathbf{a} = \mathbf{0}$ over $B$ (strictly lower transcendence degree) via the Barkatou / recursive coupled-system solver returns an **exact, complete $C_B$-basis of $C_E$**.
   * *Check on C2 ($B = \mathbb{Q}(x)$, $t = e^x$, $y^2 = x$):* $R = \mathbb{Q}(x)(y)$ with basis $\{1, y\}$, $M = \operatorname{diag}\!\bigl(0, \frac{1}{2x}\bigr)$. The second component is $a_2' + \frac{1}{2x} a_2 = 0$, whose indicial root $-\frac{1}{2} \notin \mathbb{Z}$ proves $a_2 = 0$, certifying $C_E = \mathbb{Q}$.
   * *Check on P4 ($z = y^2 - x^2$, $z^2 = 2$):* $M = \operatorname{diag}(0, 0)$, so $\ker(D|_R) = \mathbb{Q} \oplus \mathbb{Q} z = \mathbb{Q}(\sqrt{2})$, automatically discovering the hidden constant $\sqrt{2}$.

### 4.2 Hidden Algebraic Constants & Structure-Theorem Rates

* Adjoin the computed $C_E$ into the constant field before running Hermite/residue/principality checks.
* Re-check Risch's Structure Theorem over $C_E$ using **$\mathbb{Q}$-linear independence** of exponential exponents $\eta_i$ modulo $C_E$ (never $C_E$-linear independence—so $e^x$ and $e^{\sqrt{2}x}$ over $\mathbb{Q}(\sqrt{2})$ remain algebraically independent and admissible).
* Per **Blake Part III (p. 6)** ([arXiv:2610.04477](https://arxiv.org/pdf/2610.04477)), include **fractional exponential refinements** ($\theta_k = \theta'^d$) during admission so no false negative certificates occur.

### 4.3 Transcendental Constants During Normalization (e.g., $e^{x+3} = e^3 e^x$)

* Represent transcendental constants as **purely symbolic constant parameters** $c_1, \dots, c_s$ in a purely transcendental constant extension $C_0(c_1, \dots, c_s)$ with $D(c_i) = 0$.
* **Zero-false-negative rule:** Adjoining a single transcendental constant $c = e^3$ (or constants provably algebraically independent over $\mathbb{Q}$ by Lindemann–Weierstrass, e.g., $e^1, e^{\sqrt{2}}$) as indeterminates is **100% exact**. If multiple constants appear whose algebraic independence is unproved (e.g., $e$ and $\pi$ simultaneously, requiring Schanuel's conjecture), treat them as symbolic parameters and **never** issue a `NotElementary` verdict if the obstruction vanishes on a nontrivial algebraic specialization of those constants (return `undecided: depends on algebraic independence of constants`).

---

## 5. Response to Corrections C1–C9 and §5.3 (§10.5)

| # | Disposition | Technical Note |
|---|---|---|
| **C1** | **Accept & Resolve** | Over a moving ground field $B$, $y = \sum c_i w_i$ yields a coupled linear differential system $D\mathbf{c} + A\mathbf{c} = \sum \alpha_j \mathbf{b}_j$; resolved cleanly via **Barkatou (1999/2012)** + Bronstein (1991/1992) (§3). |
| **C2** | **Accept & Resolve** | The $y^2 = x$ over $\mathbb{Q}(x, e^x)$ counterexample is decisive; resolved completely by the 2-step $\mathcal{O}_{\text{fin}} \cap \mathcal{O}_\infty \to \ker(D|_R)$ algorithm (§4.1). |
| **C3** | **Accept** | Ramified normal places shift valuations by $\delta_P = 1 + v_P(\mathfrak{d}_D)$ (Blake Part II, Theorem 4.5, [arXiv:2609.13643v3](https://arxiv.org/html/2609.13643v3)). |
| **C4** | **Accept** | The $\int \frac{dx}{x\log x} = \log\log x$ counterexample is airtight. Positive-power local RDE obstructions are valid only after accounting for all admissible logarithmic-derivative contributions at that valuation. |
| **C5** | **Accept** | A genus-0 parametrization gives a rational coordinate $u$ with non-monomial derivative $Du = (u^2 - 1)/(2u)$, so it does not reduce directly to the monomial transcendental Risch algorithm (though it does trivialize $\operatorname{Pic}^0$ for the logarithmic part). |
| **C6** | **Accept** | Reinforced by Blake Part III (p. 6) ([arXiv:2610.04477](https://arxiv.org/pdf/2610.04477)), which flags fractional exponential refinements ($\theta_k = \theta'^d$) as mandatory to prevent false negative certificates. |
| **C7** | **Accept** | Keep the two-good-reduction LCM + characteristic-0 verification, proving good reduction on the mixed curve ($v_p(\Delta) = 0$ at two distinct primes $p_1 \ne p_2$, $p_i > 2$, killing any $p$-primary kernel). |
| **C8** | **Accept** | Finite-group LCM kills any finite set of reductions. Replaced by the exact **Manin–Chai / Gauss–Manin** engine (§1.3) and Shioda heights in genus 1. |
| **C9** | **Accept & Refine** | `arXiv:2602.03592` and Du–Raab (2025) are both transcendental-only; Blake Part II's negative certificates carry the Part III structure-theorem caveat. |
| **§5.3** | **Accept** | Revised proofs for N1–N7 are sound; the missing varying positive-genus fixture pair (**P9**, **N8**) is supplied below. |

---

## 6. Verified Varying Positive-Genus Fixture Pair (Case 2D) (§10.6)

Both fixtures live on the **same genuinely varying (non-isotrivial) genus-1 curve** over $K(t)$ ($K = \mathbb{Q}(x)$, $t = e^x$, $Dt = t$):
$$C_x : u^2 = t^4 + 2x t^3 + 8 t^2 - 8x t + 1.$$

* **Special places ($S$):** $t = 0$ splits into $P_0^\pm = (0, \pm 1)$ and $t = \infty$ splits into $\infty^\pm$ (four special places).
* **Exact Weierstrass isomorphism** (origin $O = \infty^+$, $U = 2(u + t^2 + xt)$, $V = 2\bigl(x(u + t^2 + xt - 1) + (2u + 2t^2 + 2xt + 7 - x^2)t\bigr)$):
  $$E_x : V^2 = U^3 + 8 U^2 - 4(4x^2 + 1)U + 4(17 x^2 - 8).$$
  Its $j$-invariant is non-constant in $x$, with good reduction at $x = 0$ ($\Delta(0) = 921600 \ne 0$) and $x = 1$ ($\Delta(1) = -4279910400 \ne 0$).
* **Special-place classes on $E_x$:** $Q_1 = \Phi(P_0^+ - \infty^+) = (2, -6x)$, $Q_2 = \Phi(P_0^- - \infty^+) = (-2, -10x)$, and $Q_3 = \Phi(\infty^- - \infty^+) = (x^2 - 8, x(16 - x^2)) = Q_1 + Q_2$.
  * **Both $Q_1$ and $Q_2$ have infinite order over $\bar{\mathbb{Q}}(x)$:** Specializing at $x = 1$ (good reduction), $E_1 : V^2 = U^3 + 8U^2 - 20U + 36$ gives $U(4Q_1(1)) = \frac{513}{49} \notin \mathbb{Z}$ and $U(4Q_2(1)) = -\frac{47}{9} \notin \mathbb{Z}$. By Nagell–Lutz, neither is torsion—so $\operatorname{span}_{\mathbb{Q}}(S)$ has **positive rank**.

### Positive Fixture **P9** (Non-torsion normal divisor lying in $\operatorname{span}_{\mathbb{Q}}(S)$)

* **Integrand** ($t = e^x$, $u = \sqrt{t^4 + 2xt^3 + 8t^2 - 8xt + 1}$):
  $$f_{\text{pos}} = \frac{\bigl((x^2 - x - 10)t^3 + (9x - 13)t^2 + (4x^2 + 4x - 10)t + 3(x + 1)\bigr) + \bigl((x^2 + x - 10)t + 3(x + 1)\bigr)u}{u\bigl((x^2 - 10)t + 6x\bigr)}$$
* **Verified elementary antiderivative:**
  $$F_{\text{pos}} = \ln\!\bigl(u + t^2 + x t - 1\bigr)$$
* **Why it tests Case 2D:** Its unique normal simple pole lies at $P_{\text{norm}}$ over $(x^2 - 10)t + 6x = 0$, with $\operatorname{div}(u + t^2 + xt - 1) = P_{\text{norm}} + P_0^+ - 2\infty^+$. Thus $[P_{\text{norm}} - \infty^+] = -Q_1$ is **non-torsion** (any single-divisor torsion test fails), yet lies in $\operatorname{span}_{\mathbb{Q}}(S)$. Exact differentiation verifies $DF_{\text{pos}} = f_{\text{pos}}$ identically.

### Negative Fixture **N8** (Constant normal residues, non-torsion special-place span, NOT in $\operatorname{span}_{\mathbb{Q}}(S)$)

* **Integrand** ($t = e^x$, $u = \sqrt{t^4 + 2xt^3 + 8t^2 - 8xt + 1}$):
  $$f_{\text{neg}} = \frac{7 t}{(t - 2) u} = \frac{7 e^x}{(e^x - 2)\sqrt{e^{4x} + 2xe^{3x} + 8e^{2x} - 8xe^x + 1}}$$
* **Self-contained proof of non-elementarity:**
  1. Since $Dt = t$, $f_{\text{neg}}\,dx = \frac{7\,dt}{(t - 2)u}$. Because $\frac{dt}{u}$ is holomorphic at every finite branch point of $C_x$, the only normal poles of $f_{\text{neg}}$ are the two simple places $R^+ = (2, 7)$ (residue $+1$) and $R^- = (2, -7)$ (residue $-1$). Thus the normal residue divisor is $D_{\text{neg}} = R^+ - R^-$.
  2. By Liouville's Theorem / Bronstein (1990), elementary integrability requires $[R^+ - R^-] \in \operatorname{span}_{\mathbb{Q}}(S)$ in $J_x(\bar{\mathbb{Q}}(x))$. Since $\operatorname{div}(t - 2) = R^+ + R^- - \infty^+ - \infty^-$, we have $[R^+ - R^-] = 2Q_R - Q_3$ where $Q_R = \Phi(R^+ - \infty^+) = (4x + 22,\; 30(x + 4))$, so $[R^+ - R^-] \in \operatorname{span}_{\mathbb{Q}}(S) \iff Q_R \in \operatorname{span}_{\mathbb{Q}}(Q_1, Q_2)$.
  3. Specialize at $x = 0$ (good reduction, $E_0 : V^2 = (U + 8)(U - 2)(U + 2)$): **all special-place generators become 2-torsion** ($Q_1(0) = (2, 0)$, $Q_2(0) = (-2, 0)$, $Q_3(0) = (-8, 0)$), whereas $Q_R(0) = (22, 120)$ satisfies $U(2Q_R(0)) = \frac{17}{4} \notin \mathbb{Z}$, so $Q_R(0)$ has **infinite order** by Nagell–Lutz. Because good-reduction specialization is a group homomorphism, $Q_R \notin \operatorname{span}_{\mathbb{Q}}(Q_1, Q_2)$ over $\bar{\mathbb{Q}}(x)$. Therefore $\int f_{\text{neg}}\,dx$ is **not elementary**. $\blacksquare$

---

## 7. Readable Answers (§9 Design Review & §10.7)

1. **Rioboo's `LogToReal`/`LogToAtan` (R2) & Exact Continuity Guarantees:**
   * **Yes—it is the right basis for rational and single-exponential integrands.**
   * **Guarantee** (Bronstein, *Symbolic Integration I*, §2.8; [Jeffrey 1993](https://doi.org/10.1145/164081.164088); [Corless et al., arXiv:1712.01752](https://arxiv.org/abs/1712.01752)): Rioboo's Euclidean-remainder loop converts complex-conjugate LRT pairs into $\ln(A^2 + B^2)$ plus $\arctan(P_k(x))$ where every $P_k(x)$ is a **polynomial** (or polynomial in $e^{ax} > 0$, which has no real poles). Consequently, every $\arctan(P_k(x))$ is **$C^\infty$-continuous on all of $\mathbb{R}$ with zero spurious jump discontinuities** (unlike naive $2\arctan(A/B)$, which jumps by $\pm\pi$ at real roots of $B$).
   * *Future trig caveat:* When trig integrands are added later, Weierstrass substitution $t = \tan(x/2)$ introduces poles at $x = (2k+1)\pi$, requiring **Jeffrey & Rich (ACM TOMS 20(1), March 1994)** ([DBLP](https://www.sigmod.org/publications/dblp/db/journals/toms/toms20.html), snippet) / unwinding-number repair.
2. **Domains of Validity & Real Conditions (R4):**
   * Drop conditions provably tautological on $\mathbb{R}$ using exact real algebraic checks (e.g., for $P(e^x) \ne 0$, test via Sturm/Descartes whether $P(t)$ has any positive real root $t > 0$; if none, drop $P(e^x) \ne 0$).
   * Replace internal provenance strings with plain mathematical domain statements (e.g., `valid on x != -1`, noting that $C$ may differ across disconnected intervals separated by a real pole).
3. **Real Residues With No Radical Form (Irreducible Degree $\ge 3$):**
   * Factor $q(a)$ completely over $\mathbb{Q}$ (R1).
   * Degree-1 factors $\to$ $c\ln|G(x, c)|$; degree-2 (and optional clean radical degree-3/4) $\to$ explicit real $\ln$/$\arctan$ via Rioboo.
   * Irreducible factors of degree $\ge 3$ without clean radicals $\to$ keep the **real-grouped formal root sum** $\sum_{\alpha \in \mathbb{R}:\, q(\alpha) = 0} \alpha \ln|G(x, \alpha)| + \sum_{\text{conj pairs}} \text{Rioboo}(\dots)$, never expanding huge Cardano/Ferrari radicals or numeric approximations on the main line.
4. **Major CAS Comparison** (verified from [arXiv:2004.04910v3](https://arxiv.org/html/2004.04910v3), [Maple `RootOf` docs](https://www.maplesoft.com/support/help/maple/view.aspx?path=RootOf), [SymPy `polys` docs](https://docs.sympy.org/latest/modules/polys/reference.html), [Mathematica SE](https://mathematica.stackexchange.com/questions/69838/integration-of-a-rational-function-returns-rootsum)):
   * **Mathematica:** `RootSum[q, ...]` for degree $\ge 3$ denominators; radicals only on explicit `ToRadicals`.
   * **Maple:** `Sum(r * ln(G(x, r)), r = RootOf(q))`, compact on algebraic/pseudo-elliptic integrals.
   * **FriCAS:** Rioboo real-form conversion (`irexpand`) by default; algebraic trace-logs can be lengthy unless rationalized.
   * **SymPy:** Explicit `log`/`atan` for low-degree factors, `RootSum`/`CRootOf` for irreducible higher-degree factors.
5. **Readable Algebraic & Mixed Answers:**
   * Rationalize denominators of trace-log arguments and absorb rational constant scaling factors inside $\ln(c \cdot u) = \ln u + \text{const}$.
   * Optionally recognize canonical hyperbolic/inverse-trig equivalents as verified post-rewrites (e.g., $\ln(u + \sqrt{u^2 + 1}) = \operatorname{arsinh}(u)$).
6. **Minimal Result-Format Change (Schema 7, Zero Version Bump):**
   * Keep the existing canonical verified formal rational/LRT result untouched as the authoritative payload, and attach an **optional `readableForm`** object (ordinary MathJSON using existing `Arctan`, `Ln`, `Abs`, `Sqrt` + cleaned real domain conditions + independent derivative-verification status). Zero schema version bump; existing consumers ignore the optional field; UI renders `readableForm` on the main line and the formal root sum under *"Exact form"*.

---

## 8. Student-Checkable Proofs for Each Certificate Type (§10.8)

| Certificate Type | One-Sentence Student Explanation | Expandable Checkable Proof |
|---|---|---|
| **Non-constant residue** | *"After removing all higher-order poles, a simple pole has a residue that still depends on $x$, which no elementary logarithm can cancel."* | Show the reduced pole $P$ and residue $r(x) \notin C$ with $Dr(x) \ne 0$: by Liouville's Theorem, every elementary logarithm $c\ln(u)$ contributes only a constant residue $c \cdot v_P(u)$. |
| **Laurent / RDE obstruction** | *"Matching the dominant exponential (or logarithmic) growth term produces a linear differential equation with no solution in the base field."* | Show the exact reduced RDE (e.g., for $\int e^{x^2}dx$: $q' + 2xq = 1$ has no rational solution because any finite pole doubles in $q'$, while any polynomial $q$ of degree $d \ge 0$ makes $\deg(q' + 2xq) = d + 1 \ge 1 \ne 0$). |
| **Non-torsion divisor (pure algebraic / mixed)** | *"Cancelling the remaining simple poles would require a curve function whose zeros and poles match the residue weights, but that divisor class has infinite order."* | Show the residue divisor $D$, its finite-field reduction orders $(m_{p_1}, m_{p_2})$ at two good primes, their LCM $M$, and the exact check that $M \cdot D$ is not principal in characteristic 0 (or in mixed Case 2D, the exact Manin–Chai / specialization witness). |
| **Holomorphic remainder (no poles left)** | *"All poles and logarithmic terms have been accounted for, leaving a nonzero pole-free differential on a curve of genus $\ge 1$, which cannot be the derivative of any elementary function."* | State the genus $g \ge 1$ and remaining nonzero holomorphic differential $\omega \ne 0$ (every non-constant function on a curve has at least one pole, so $Df$ can never equal a nonzero holomorphic differential). |

---

## 9. Roadmap Order Upgrade (`9A -> 9B -> Research -> 9C -> 9D`) (§10.9)

The order is sound with **two concrete upgrades**:

1. **Build the Barkatou Coupled Linear Differential System Solver (homogeneous + parametric) at the start of 9B (or late 9A):** Three subsystems all share it—9A constant-field completion ($D\mathbf{a} + M\mathbf{a} = \mathbf{0}$), 9B parametric RDEs over algebraic parents ($D\mathbf{c} + A\mathbf{c} = \sum \alpha_j \mathbf{b}_j$), and 9C Case 2D Manin–Chai ($D\mathbf{w} + G_D \mathbf{w} = \sum c_i \mathbf{v}_i$).
2. **Enforce in 9A:** Add **fractional exponential refinement** ($\theta_k = \theta'^d$ from Blake Part III) and **symbolic transcendental constant tracking** inside the mixed tower builder before 9B begins.

---

## 10. Literature Verification & Negative Search Log

### Verified Live (HTML/PDF Text Snippets Read)
* S. Blake, Parts I–III & Charlwood: [2608.29482](https://arxiv.org/abs/2608.29482), [2609.13643v3](https://arxiv.org/html/2609.13643v3), [2609.25616](https://arxiv.org/abs/2609.25616), [2610.04477](https://arxiv.org/pdf/2610.04477) (PDF snippet p. 6 erratum).
* H. Du & C. G. Raab (JSC 2025): [arXiv:2404.13042](https://arxiv.org/pdf/2404.13042) (PDF pp. 1–5).
* M. Bronstein (ETHZ 1992): [ETHZ PDF](https://www.research-collection.ethz.ch/bitstreams/97bb4277-e97c-4c00-8d39-7120ba76756c/download) (PDF snippet).
* M. A. Barkatou (1999) / Barkatou, Cluzeau, El Bacha & Weil (ISSAC 2012): [IntegrableConnections](https://www.unilim.fr/pages_perso/thomas.cluzeau/Packages/IntegrableConnections/PDS.html) (full page text).
* D. Bertrand (AFST 2020): [Numdam](https://www.numdam.org/articles/10.5802/afst.1662/), [slides](https://webusers.imj-prg.fr/~daniel.bertrand/Recherche/rpdf/DB_Thuebeamer.pdf), [Bertrand–Pillay](https://webusers.imj-prg.fr/~daniel.bertrand/Recherche/rpdf/LW_DBAPfinal.pdf) (PDF snippets).
* R. Coleman (1990): [e-periodica](https://www.e-periodica.ch/digbib/view?lang=en&pid=ens-001%3A1990%3A36%3A%3A565) (snippet); T. Scanlon (2023): [Geomod23.pdf](https://math.berkeley.edu/~scanlon/papers/Geomod23.pdf) (PDF snippet); R. Tian: [davenport.pdf](https://tianran.github.io/davenport.pdf) (PDF snippet).
* X. Yuan & J. Xie (*Geometric Bogomolov Conjecture*): [PDF](https://faculty.bicmr.pku.edu.cn/~yxy/preprints/geometric_bogomolov.pdf) (PDF snippet).
* J. S. Müller & M. Stoll (genus-2 heights): [g2heights-revision2.pdf](https://www.mathe2.uni-bayreuth.de/stoll/papers/g2heights-revision2.pdf), [PhD thesis](https://www.mathe2.uni-bayreuth.de/stoll/papers/PhdThesisMueller.pdf) (PDF snippets).
* Shioda height pairing (2025–2026): [2512.25009v2](https://arxiv.org/html/2512.25009v2), [2603.24666v2](https://arxiv.org/html/2603.24666v2) (HTML snippets).
* D. Masser & U. Zannier (Acta Math. 2020): [PDF](https://archive.ymsc.tsinghua.edu.cn/pacm_download/117/11918-ACTA-2020-0225-0002-a002.pdf) (PDF snippet).
* Pseudo-elliptic CAS comparison: [arXiv:2004.04910v3](https://arxiv.org/html/2004.04910v3) (HTML snippet); [Maple `RootOf`](https://www.maplesoft.com/support/help/maple/view.aspx?path=RootOf); [SymPy `polys`](https://docs.sympy.org/latest/modules/polys/reference.html); D. J. Jeffrey & A. D. Rich (ACM TOMS 1994): [DBLP](https://www.sigmod.org/publications/dblp/db/journals/toms/toms20.html).

### Searched For and Did Not Find
* **Queries:** `"B. L. Miller" "On the Integration of Elementary Functions" "Logarithmic Part" 2012`, `site:ttu-ir.tdl.org "Miller" "Gröbner" "Bronstein"`, `"Lourdes Juan" "2015" "ACM Communications in Computer Algebra"`, `"Bronstein" "1990" "Integration of Elementary Functions" "complete"`, `"Manin map" "hyperelliptic" "algorithm" "Mordell-Weil"`, `"Risch" "mixed" "elementary" integration "2023" OR "2024" OR "2025" OR "2026"`.
* **Results:** Full PDFs of Miller (2012), Bronstein (1990, 1991), and Juan (2015) remain 403/paywalled (only metadata and repository snippets retrieved); **no published complete algorithm** was found for Case 2D when the Jacobian has a **nonzero constant/isotrivial trace** over a number field in arbitrary genus $g \ge 2$.