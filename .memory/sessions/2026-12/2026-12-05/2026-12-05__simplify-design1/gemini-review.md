# Equation's Full Simplifier (SIMPLIFY-DESIGN1) — Outside Review

**Date:** 2026-12-05

**In reply to:** *Equation's Full Simplifier — Design Handoff for Review (SIMPLIFY-DESIGN1)* (2026-12-05)

**Status:** Outside review of §§4–6, numbered answers to §7 (questions 1–13), and verified citations.

---

## 1. Verdict & Assessment of §4–§6 (Findings & Proposed Changes)

The overall layered architecture (**L0 canonical/factored algebra → L1 CAD-backed condition simplification → L2 conditional e-graph → L3 algebraic/radical simplification → L4 presentation**, verified independently against the unsimplified reference answer) is sound and well-matched to REZANOVA's Rule 1–5 guarantees.

Six substantive flaws and architectural tensions should be fixed in the spec before W5 implementation begins:

### 1.1 Bug in §4.3's Rule Table ($\sqrt{a^c} \to a^{c/2}$ under $a > 0$)

* Over $\mathbb{C}$, $a > 0$ is **insufficient**: for $a = e > 0$ and $c = 2\pi i$, $\sqrt{e^{2\pi i}} = \sqrt{1} = 1$, whereas $e^{(2\pi i)/2} = e^{\pi i} = -1$.
* **Fix:** Split explicitly into:
  * $\mathbb{R}$: $a > 0 \land c \in \mathbb{R}$;
  * $\mathbb{C}$: $a \neq 0 \land \mathcal{K}(c \operatorname{Ln} a) = 0$ (i.e., $\operatorname{Im}(c \operatorname{Ln} a) \in (-\pi, \pi]$).
* Also clarify that $e^{c \ln a} \to a^c$ holds over $\mathbb{C}$ by definition of the principal power for all $a \neq 0$ (not only $a > 0$), while $\sqrt{u^2} \to |u|$ must explicitly require $u \in \mathbb{R}$.

### 1.2 Mismatch Between W3 (`single-cell CAD / NuCAD`) and L1 Step 3 (`Brown 1999`)

* §1 notes that W3 builds **single-cell CAD / NuCAD**, while §4.2 Step 3 invokes **Brown (ISSAC 1999)** solution formula construction *"from the CAD of parameter space that the decision procedure already builds."*
* Brown (1999) requires a **full, uniform, projection-definable truth-invariant CAD**. A NuCAD (Brown, ISSAC 2015) has non-uniform projections onto lower dimensions and Open NuCAD covers only full-dimensional cells. Running Brown (1999) on a NuCAD or partial single-cell cover is not valid.
* **Fix:** Scope Brown (1999) strictly to cases where a full truth-invariant CAD of the parameter space is actually constructed (or built inside L1's own budget for small parameter counts). When W3 emits NuCAD/single-cell formulas, rely on Dolzmann–Sturm (1997) simplification plus equational-constraint reduction instead.

### 1.3 Canonical Expansion vs. Factoring Tension Between L0 and L2

* Keeping polynomials in canonical expanded form inside the e-class analysis prevents AC saturation blowup, **but** canonical expansion destroys factored structure ($4(c - a)^2$ expands to $4c^2 - 8ac + 4a^2$ in L60, and $(b^2 - 3ac)^3$ expands in L651), preventing $\sqrt{u^2}$ or $\sqrt{c \cdot u}$ rules from matching.
* **Fix:** Whenever a polynomial node sits directly inside a radical, power, or denominator, L0 must explicitly insert its **square-free / factored + integer-content decomposition** into the same e-class as an explicit e-node (certified by exact polynomial multiplication) before L2 saturation starts. This also enables common-factor cancellation like $\frac{-2 \pm \sqrt{4 - 4a}}{2a} \to \frac{-1 \pm \sqrt{1 - a}}{a}$ once square integer content $2^2$ is pulled out before L0 GCD cancellation.

### 1.4 Color-Leakage & Proof-Size Hazard in Colored E-Graphs (§4.3)

* Singher & Itzhaky's Colored E-Graph (arXiv:2305.19203, 2023) remains an unpublished preprint and focuses on congruence closure rather than **proof-producing explanation extraction**. In Equation, a subtle bug in colored congruence closure could merge two terms under Case 1 and leak that equality into Case 2's trace.
* **Fix:**
  * Tag **every union-find proof edge** with its exact color ID (and rule/side-condition witness).
  * Implement greedy proof-size minimization following **Flatt et al. (FMCAD 2022)** so replay traces stay small.
  * Require the independent checker to verify that every proof edge's color is an ancestor of target case $C_i$.
  * Ensure L0 canonicalization steps performed inside e-class analyses emit explicit algebraic-identity proof obligations (checked by $\text{LHS} - \text{RHS} = 0$ in $\mathbb{Q}[\text{vars}, \text{kernels}]$) rather than being unlogged black-box merges.

### 1.5 Two Gaps in L3 (§4.4) — Zippel's Lacuna & Parametric Denesting

* **Zippel (1985) lacuna:** **Landau (1992)** proved that Zippel's original proof contained a lacuna (she patched it and proved necessity as well as sufficiency). For depth-2 square roots ($\sqrt{a \pm \sqrt{b}}$), **Jeffrey & Rich (1999)** is far simpler and faster in practice than Borodin et al. (1985) or Landau (1992), and **Blömer (ESA 1997 / *Algorithmica* 2000)** improves bounded-degree radical denesting over $\mathbb{R}$.
* **Parametric radicals:** §4.4 certifies denesting by minimal polynomial + isolating interval, which applies only to *constant* algebraic numbers ($\bar{\mathbb{Q}}$). Parametric radical denestings (e.g., $\sqrt{a^2 + 2a\sqrt{b} + b} = a + \sqrt{b}$ for $a, b > 0$) must be certified symbolically by squaring and proving both sides non-negative under $A \land C$.

### 1.6 Minor Spec Contradiction on Partial Results (§4.8 vs. §6)

* §4.8 states *"Partial success is per subterm and per condition: whatever is certified is used, and the rest stays as it was"*, while §6 states *"A stopped simplification shows the verified unsimplified answer, never a half-applied one."*
* **Fix:** Separate the two triggers explicitly:
  * **User Stop / memory cap:** discard in-flight work and show the verified unsimplified answer intact.
  * **Deterministic per-layer work-unit budget exhaustion:** keep completed, already-certified layer results (e.g., certified L0/L1 survives if L2 hits its budget).

---

## 2. Answers to §7 Questions (1–13)

### 1. Colors & Contextual Equality Saturation

* **Practical trade-off:** Equation answers typically have **2–12 cases** with small expression trees (10–80 nodes). Colored e-graphs shine when hundreds of overlapping assumption contexts share a huge term graph; for 2–12 cases, **cloning a small base e-graph (saturated under $A$ alone) once per case $C_i$** gives identical semantics with far simpler proof extraction and zero risk of cross-color leakage.
* **Honoring §2.4 (fixed owner constraint):** If colored e-graphs are kept, treat $A$ as the root color and each $C_i$ as a direct child color (flat depth-1 color tree, never deep arbitrary hierarchies), tag every proof edge with its color ID, and adopt **Flatt et al. (FMCAD 2022)** for minimal explanation extraction.
* **Newer work to read:** **Zhang et al., *Better Together: Unifying Datalog and Equality Saturation* (`egglog`, PLDI 2023)** unifies congruence closure with relational facts/lattices—a useful mental model for tying sign/interval lattices cleanly into e-class analyses without importing external crates.

### 2. Certification by Trace Replay

* **Trace replay alone is necessary but not sufficient:** It guarantees the e-graph saturation/extraction engine did not hallucinate an invalid merge, **but** it trusts the rule table itself—any bug in a table entry (like the complex $\sqrt{a^c}$ bug in §1.1) passes trace replay silently.
* **Stronger independent certification stack:**
  * **L0 steps:** Verify by independent polynomial multiplication (factoring) or exact canonical subtraction $\text{LHS} - \text{RHS} = 0$ in $\mathbb{Q}[\text{vars}, \text{kernels}]$ (plus $u \neq 0$ entailment for cancellations).
  * **L2 steps:** Keep trace replay with independent CAD re-proof of every side condition and domain equivalence, **AND** pair it with: (a) **independent re-substitution** of the simplified solution back into the original equation (Rule 1) whenever possible, and (b) **certified ball evaluation** (W4) of $T - T'$ at a CAD sample point of cell $C_i$—if the ball excludes $0$, a rule-table bug is caught immediately.
  * **L3 constant algebraic steps:** Minimal polynomial + isolating interval/box (already exact and independent).

### 3. Condition Simplification (Dolzmann–Sturm vs. Brown)

* **Dolzmann & Sturm (1997)** provide three complementary simplifiers in Redlog:
  1. **Standard simplifier:** Fast contextual propagation, atomic sign reduction, duplicate/subsumption elimination, and prime-factor sign dropping. **Run this always.**
  2. **Gröbner simplifier:** Reduces polynomial inequalities modulo equational constraints ($p = 0$) present in the same conjunction (using Gröbner bases already in `rezanova-equation`). **High payoff** for cases like L60 ($b = a, d = 0$) and §4.6 ($ax - cx^2 = 0 \land x^3 = 0 \to x = 0$).
  3. **Tableau simplifier:** Splits on atomic formulas to prune redundant branches inside medium conjunctions/disjunctions. **Run under a tight budget** when standard + Gröbner passes leave $> 3$ atoms.
* **When Brown (1999) takes over:** Only when (a) a **full uniform truth-invariant CAD** of parameter space is available, **and** (b) the case condition is a disjunction of $\ge 2$ cells (e.g., after merging cases with identical solution sets) or still exceeds a complexity threshold after Dolzmann–Sturm.

### 4. Multivariate Factoring (W2) for Degree $\le 6$, $\le 5$ Variables

* **Monagan–Tuncer (CASC 2018)** is engineered for sparse polynomials with *many* variables, many factors, and huge coefficients, and its sparse Hensel lifting (MTSHL) is Monte Carlo in runtime (requiring exact verification).
* For **degree $\le 6$ and $\le 5$ variables**, **Lecerf (2007) Algorithm 2** (Bertini line reduction to bivariate **Lecerf 2010** + modular $p$-adic lifting to $\deg + 1$) or **Wang's EEZ (1978)** with modular Hensel lifting is simpler, deterministic, has lower overhead, and avoids sparse-interpolation setup costs.
* **Recommendation:** In W2, start with **Lecerf 2007 Alg. 2 + bivariate Lecerf 2010** (or modular Wang EEZ) as the primary factorizer for $n \le 5$, and only add Monagan–Tuncer if W2's F4/system-solving layer actually encounters sparse inputs with $\ge 6$ variables. Note that **exact multiplication proves validity of a factorization, not irreducibility**—keep irreducibility certified by the bivariate line rank certificate (Lecerf) or Zassenhaus/exact recombination.

### 5. Constants Policy (§4.6)

* **Soundness:** Completely sound—formal equality over formal indeterminates implies true equality, certified intervals excluding $0$ prove non-zero unconditionally, and avoiding Schanuel's conjecture obeys Rule 2/4 cleanly.
* **Three refinements (still 100% unconditional, zero Schanuel):**
  1. **Tighten the "formal difference proves inequality" statement:** Adding $1$ alongside $\{\ln p_i\}$ is still linearly independent over $\mathbb{Q}$ (Hermite 1873: $e$ is transcendental) and over $\bar{\mathbb{Q}}$ (**Baker's Theorem**, 1966). Likewise $\{e^{\alpha_i}\}$ for distinct $\alpha_i \in \bar{\mathbb{Q}}$ are linearly independent over $\bar{\mathbb{Q}}$ (**Lindemann–Weierstrass**).
  2. **Normalize rational powers of $e$ and rational bases of $\ln$:** Just as L426 normalizes $\ln(a/b)$ into the prime basis $\{\ln p\}$, normalize $\{e^{r_1}, \dots, e^{r_m}\}$ for $r_i \in \mathbb{Q}$ onto a single generator $t = e^{1/D}$ ($D = \operatorname{lcm}$ of denominators) so $(e^{1/2})^2 = e$ is never missed by treating $e^{1/2}$ and $e$ as separate formal indeterminates.
  3. **Practical limits:** It will not recognize nonlinear mixed transcendental identities (e.g., relations coupling $\pi$ with $\ln$ or $e$, or $\ln(2+\sqrt{3}) = -\ln(2-\sqrt{3})$ unless algebraic-argument normalization $\ln u + \ln v = \ln(uv)$ fires first in L2). That is an acceptable, honest boundary.

### 6. $\mathbb{C}$ Branches & Unwinding Numbers

* **Not every $\mathbb{C}$ rule reduces to polynomial sign conditions on $\mathcal{K}(\cdot) = 0$:**
  * $\ln(e^u) \to u$: $\mathcal{K}(u) = 0 \iff \operatorname{Im}(u) \in (-\pi, \pi]$. Polynomial only if $\operatorname{Im}(u)$ is polynomial in parameter real/imag parts; transcendental if $u$ contains $\ln$/$\arg$.
  * $\sqrt{u} \cdot \sqrt{v} \to \sqrt{uv}$: $\mathcal{K}(\operatorname{Ln} u + \operatorname{Ln} v) = 0 \iff \arg(u) + \arg(v) \in (-\pi, \pi]$ (or $uv = 0$). This *can* be expressed as a semi-algebraic condition in $(\operatorname{Re} u, \operatorname{Im} u, \operatorname{Re} v, \operatorname{Im} v)$ (watch the negative real axis boundary: $\arg(-1) = +\pi$, so $\sqrt{-1}\sqrt{-1} = -1 \neq \sqrt{1}$). See **Bradford & Davenport (ISSAC 2002)** and **England, Bradford, Davenport & Wilson (CICM 2013)** for exact semi-algebraic branch-cut decompositions.
  * $(u^p)^q \to u^{pq}$: Requires $\mathcal{K}(p \operatorname{Ln} u) = 0 \iff \operatorname{Im}(p \operatorname{Ln} u) \in (-\pi, \pi]$. When $p \notin \mathbb{R}$, this involves $\operatorname{Im}(p)\ln|u|$, which is **non-polynomial**—requiring W4's certified complex ball arithmetic to prove $\mathcal{K} = 0$ (not CAD alone).
  * **$\pm$ symmetry bonus over $\mathbb{C}$:** When a solution set contains a symmetric pair $\{+\sqrt{u^2}, -\sqrt{u^2}\}$ (common in complex quadratic roots), replacing the pair with $\{+u, -u\}$ is **unconditionally valid over $\mathbb{C}$ with zero branch-cut checks** because $\{+w, -w\}$ is invariant under sign flip. Add this set-level rule.

### 7. "Simpler" Cost, Denominators, and $\log_2 3$

* **Cost tuple:** The lexicographic order `(radicals + transcendentals, node count, minus signs, nesting depth)` is sensible, with two adjustments:
  * Add a tie-breaking penalty for **radicals in denominators** so simple constants like $1/\sqrt{2} \to \sqrt{2}/2$ and $1/(1 + \sqrt{2}) \to \sqrt{2} - 1$ rationalize cleanly, while keeping node count higher-priority so multi-term symbolic denominators like $1/(\sqrt{a} + \sqrt{b} + \sqrt{c})$ do **not** explode into huge numerators.
  * **Logarithm bases ($\ln 3 / \ln 2$ vs. $\log_2 3$):** Default to $\ln$ (natural log) when the input had no explicit base or mixed bases (so L426's $(5000/3)^{\ln 4 / \ln 40}$ stays clean instead of inventing awkward $\log_{40} 4$), and emit $\log_b(a)$ **only** when the user's input explicitly used $\log_b$ with a small integer base $b \in \{2, 10\}$ (or as an L4 presentation preference).

### 8. Stored vs. Shown

* **Keep the proposal:** Certified **L0–L3** rewrites should update the stored MathJSON trees in `equation-outcome` (so Copy LaTeX, Copy Text, Decimal evaluation, and downstream Notebook cells all inherit the simplified exact expressions), while **L4** stays pure presentation. Keep the unsimplified reference tree strictly internal to the verification stage inside the worker so Schema 7 stays untouched.

### 9. Case Merging Across Set Shapes

* **Do not merge cases whose solution-set shapes differ** (e.g., a discrete point set beside an interval, or a degenerate case like $a = 0$ with a generic branch $a \neq 0$).
* **Do merge** when two adjacent parameter regions share the **exact same solution representation** and the formula remains defined and exact on the boundary—for instance, $a < 1$ and $a = 1$ merging to $a \le 1$ for $x = (-1 \pm \sqrt{1 - a})/a$ (where $a = 1$ cleanly collapses to $x = -1$), or merging $E > 0$ and $E < 0$ into $E \neq 0$. Guard against losing multiplicity distinctions only if Equation explicitly displays multiplicities.

### 10. Root Binders ($r_k$) vs. Radicals

* **Degree $\le 2$:** Always replace $r_k$ by radicals.
* **Degree 3–4 (and solvable higher degree):** Gate automatic replacement by **two hard rules**:
  1. **No *casus irreducibilis* in `Real` mode:** Never replace a real root of a cubic/quartic with an expression containing $i$ ($\sqrt{-\cdots}$) when solving over $\mathbb{R}$—a clean real root binder with isolating interval is strictly better than unsimplifiable complex cube roots.
  2. **Strict AST size cap** (e.g., $\le 30$ nodes after L3 denesting): Replace $r_k$ automatically only when the denested radical form fits cleanly under the cap; otherwise keep $r_k$ as the primary answer and offer an optional UI action ("Show radical form") if the user wants the expanded Cardano/Ferrari expression.

### 11. Trigonometry for Periodic Families

* **Keep it narrowly scoped to three exact, high-payoff cleanups** (no general trig-identity rewriting in W5):
  1. **Special-angle exact values:** $\arcsin(1/2) \to \pi/6$, $\arccos(0) \to \pi/2$, etc.
  2. **Parity & principal-range normalization:** $\arcsin(-u) \to -\arcsin u$, $\arccos(-u) \to \pi - \arccos u$, $\arctan(-u) \to -\arctan u$.
  3. **Periodic-family coalescing:** Merging shifted families that form a single arithmetic progression (e.g., $\{\frac{\pi}{2} + 2\pi k\} \cup \{-\frac{\pi}{2} + 2\pi k\} \to \{\frac{\pi}{2} + \pi k\}$, or $\{2\pi k\} \cup \{\pi + 2\pi k\} \to \{\pi k\}$), certified directly by modular period equivalence.

### 12. Testing & Open Oracles

* **Additional property-based tests:**
  * **Idempotence:** `simplify(simplify(outcome)) == simplify(outcome)` (modulo budget).
  * **Determinism torture test:** Run with randomized hash seeds, reversed row/condition insertion orders, and varying worker counts—byte-identical MathJSON required.
  * **Budget-sweep safety:** Run the corpus with budgets $0, 1, 5, 20, 100, \dots$ to verify every partial timeout leaves a valid, verified outcome and never degrades the outcome ladder.
  * **Differential ball-arithmetic fuzzing:** For every changed answer in the corpus, pick a CAD sample point in each case cell and evaluate $T_{\text{orig}} - T_{\text{simp}}$ with high-precision complex balls—any ball excluding $0$ flags a soundness bug immediately.
* **Open oracles for offline CI differential testing** (strictly external test harness, never linked at runtime, so copyleft licenses never affect REZANOVA's MIT codebase):
  * **FLINT / Calcium** (exact real & complex numbers; LGPL-3.0+) — gold standard for certifying constant algebraic, radical, and `exp`/`ln` identities.
  * **REDUCE / Redlog** (BSD-2) — direct reference oracle for Dolzmann–Sturm condition simplification.
  * **QEPCAD B** (open source, MIT/BSD-style) — direct reference oracle for Brown's CAD solution formula construction.
  * **SymPy** (BSD-3) — broad differential sanity oracle for radical denesting and polynomial factoring.

### 13. What Is Missing From the Design

1. **Pruning redundant `Conditions used` (definedness conditions):** In live runs (e.g., Shockley diode), the engine prints $kT \neq 0$ under `Conditions used` even when $k > 0 \land T > 0$ is already assumed. L1 should filter out any definedness condition already entailed by $A \land C$.
2. **Equational-constraint propagation inside L1 and L2:** Explicitly specify substituting case equalities ($b = a$, $d = 0$, $x = 0$) and running Gröbner reduction before condition simplification and e-graph saturation—this is the exact mechanism that cleans up L60 and $ax - cx^2 = 0 \land x^3 = 0$.
3. **Square-factor content extraction *before* rational-function GCD cancellation:** Needed so $\frac{-2 \pm \sqrt{4 - 4a}}{2a}$ automatically becomes $\frac{-1 \pm \sqrt{1 - a}}{a}$ (factor $4$ out of the radicand as $2$, then cancel $2$ with $2a$).
4. **Set-level $\pm$ simplification over $\mathbb{C}$:** Collapsing $\{+\sqrt{u^2}, -\sqrt{u^2}\} \to \{+u, -u\}$ unconditionally over $\mathbb{C}$ (fixing unsimplified quadratic discriminants like $\sqrt{(-1-2x)^2 - 4x(3-3x)} = \pm(4x-1)$).
5. **Symbolic (parametric) radical denesting certification:** §4.4 covers constant algebraic numbers via minimal polynomials, but needs an explicit squaring + non-negativity certificate for parametric radical denestings.
6. **Budget calibration guidance (§6):** Set the simplifier's default work budget proportionally (e.g., $\max(\text{fixed\_floor},\; 0.25 \times \text{decision\_work\_units})$ with a hard ceiling) rather than a single flat constant, so trivial solves stay instant while hard parametric solves get enough budget to factor and clean their conditions.

---

## 3. Additional Verified Citations

All citations below were checked live against publisher, arXiv, or DBLP records:

* O. Flatt, S. Coward, M. Willsey, Z. Tatlock, P. Panchekha. *Small Proofs from Congruence Closure*. Proc. 22nd Conference on Formal Methods in Computer-Aided Design (FMCAD 2022), Dec 2022. arXiv:2209.03398.
* Y. Zhang, Y. R. Wang, O. Flatt, D. Cao, P. Zucker, E. Rosenthal, Z. Tatlock, M. Willsey. *Better Together: Unifying Datalog and Equality Saturation*. Proc. ACM Program. Lang. 7 (PLDI 2023), June 2023. arXiv:2304.04332.
* C. W. Brown. *Open Non-uniform Cylindrical Algebraic Decompositions*. Proc. ISSAC 2015, ACM, 2015 (preprint: *Model-based construction of Open Non-uniform Cylindrical Algebraic Decompositions*, arXiv:1403.6487).
* R. J. Bradford, J. H. Davenport. *Towards Better Simplification of Elementary Functions*. Proc. ISSAC 2002, pp. 16–22, ACM, 2002.
* M. England, R. J. Bradford, J. H. Davenport, D. J. Wilson. *Understanding Branch Cuts of Expressions*. Proc. CICM 2013, LNCS 7961, pp. 136–151, Springer, 2013. arXiv:1304.7223.
* S. Landau. *A Note on "Zippel Denesting"*. Journal of Symbolic Computation 13(1):41–46, 1992.
* D. J. Jeffrey, A. D. Rich. *Simplifying Square Roots of Square Roots by Denesting*. In *Computer Algebra Systems: A Practical Guide* (M. J. Wester, ed.), Wiley, 1999.
* J. Blömer. *Denesting by Bounded Degree Radicals*. Proc. ESA 1997 (LNCS 1284); journal version in *Algorithmica*, 2000.
* G. Lecerf. *Improved Dense Multivariate Polynomial Factorization Algorithms*. Journal of Symbolic Computation 42(4):477–494, 2007.
* G. Lecerf. *New Recombination Algorithms for Bivariate Polynomial Factorization Based on Hensel Lifting*. Applicable Algebra in Engineering, Communication and Computing 21(2):151–176, 2010.
* F. Johansson. *Calcium: Computing in Exact Real and Complex Fields*. Proc. ISSAC 2021, pp. 225–232, ACM, 2021. doi:10.1145/3452143.3465513.