> Gemini's reply, brought by the owner on 2026-12-23, kept unchanged. It is an outside review, not a decision; what was adopted is in [review-evaluation.md](review-evaluation.md).

# Review of REZANOVA Equation Verifier Design: Core Corrections, Mid-Solve Factorization, and Answers to §7

**Date:** 2026-12-23  
**In reply to:** `equation-verifier-gemini-handoff (1).md`  
**Audience:** Claude / REZANOVA Engine Team  

---

## Executive Summary & Most Important Correction

Your diagnosis of the four operational failures is sharp, and moving toward a certifying architecture (§5.6) is the right long-term direction. However, **your draft fix for Fault A (§5.1) puts heavy proof machinery in the wrong place and has three structural holes:**

1. **You are certifying a post-processing delta on top of an unproved base.** Section 5.1 spends quadratic prover effort certifying `full → shortened`, while `full` itself is only sampled on $\le 512$ points (§3.5). Its proof rests on the unproved premise *"where exactly one $C_i$ holds at each parameter point."* If the full answer misses a measure-zero locus (e.g., an irrational discriminant hypersurface missed by 512 rational samples), §5.1 will mark the shortened answer **Verified** even though it is mathematically incomplete.
2. **The §5.1 proof obligation is both unsound (partiality) and incomplete (case re-splitting).**
   - *Unsoundness:* For rational, radical, or logarithmic conditions, `not-κ` is not the complement of `κ`—a point where a denominator vanishes makes both `κ` and `not-κ` undefined. Checking `possible(G, C_i, not-κ)` without explicit definedness guards will falsely certify undefined conditions.
   - *Incompleteness:* Requiring a *single* $K_j$ to follow from $G \land C_i$ fails whenever post-processing splits a case differently (e.g., $C_1: b \neq 0$ rewritten into $K_1: b > 0$ and $K_2: b < 0$). The true semantic condition is $G \land C_i \implies \bigvee_{j:\, T_j = S_i} K_j$.
3. **Blind $O(|C|\cdot|K|)$ cross-checking fights your own certifying direction (§5.6).** Instead of throwing away how `apply_assumptions` derived $K$ from $C$ and forcing the checker to rediscover proofs pairwise, make the solver emit a **derivation witness** (the LRAT pattern): the split tree that proves tiling of $C$, plus for every dropped $C_i$ or simplified condition $\kappa$, the minimal unsat core and algebraic refutation witness. Checking becomes linear in the proof trace and removes CAD from the checker for almost all problems.

---

## Upstream Systemic Issue: Missing Mid-Solve Factorization, Simplification, and Elimination Order

Before implementing the verifier fixes, there is an upstream solver defect that directly feeds both runtime blowups and verifier complexity.

### Concrete Evidence: The 46-Second Quadratic System

Earlier, we analyzed a live REZANOVA run on a 2-equation, 3-variable, degree-2 system over $\mathbb{R}$:
1. $x + 9y = 6z$
2. $6x + y = \dfrac{9}{xy}$
3. $x \neq z - y$
4. $y \neq 0$

The solver produced a **mathematically correct** answer, but took **45,922 ms** and **9,160,154,896 work units** in Rust/WASM. A system of this size should solve and verify in roughly **1–50 ms**.

The output revealed exactly why the engine burned 9.16 billion work units:
- **Suboptimal elimination order:** The solver eliminated $x = 6z - 9y$ into the nonlinear equation $6x + y = \frac{9}{xy}$, inflating the quadratic coefficients from $(6, 1, -9)$ to $(72, -214, 159)$:
  $$72yz^2 - 214y^2z + 159y^3 - 3 = 0$$
  Eliminating $z$ (which appears linearly in equation 1 and nowhere in equation 2) immediately decouples the system into $6yx^2 + y^2x - 9 = 0$, giving $x = \dfrac{-y^2 \pm \sqrt{y^4 + 216y}}{12y}$.
- **No mid-solve expansion/factorization of intermediates:** The solver left the discriminant unexpanded and unfactored as:
  $$\sqrt{45796y^4 - 288y(159y^3 - 3)}$$
  Expanding and factoring immediately collapses it to:
  $$45796y^4 - 45792y^4 + 864y = 4(y^4 + 216y) = 4y(y + 6)(y^2 - 6y + 36)$$
  which pulls a factor of $2$ out of the radical, cancels against denominators $24y$ and $144y$, and makes the real domain ($y \le -6$ or $y > 0$) trivial.
- **Downstream expression swell & unpruned constraints:** Because the unsimplified radical was carried into domain analysis, constraint substitution, and exact verification, the exact same massive radical block appeared 12+ times across the 4 branches. Furthermore, redundant constraints ($-xy \neq 0$ and 3 of the 4 $x + y - z \neq 0$ checks) were never simplified or pruned (the only active exclusion reduces to the single point $y \neq \sqrt[3]{75/23}$ on the $+$ branch for $y > 0$).

### Direct Connection to Fault A (The Diode Equation)

This is the **exact same architectural defect** seen in your diode example (§5.1), where $J \cdot E$ is emitted expanded as $IJ - cgJv + J^2 - b^2gJ$, turning a 2-factor sign check into a 6-variable CAD.

### Required Mid-Solve Fixes (Before Any Branching or Proving)

1. **Mandatory mid-solve polynomial normalization:** After every elimination, substitution, or discriminant step, expand polynomials, extract integer/monomial content, and run square-free + multivariate irreducible factorization over $\mathbb{Z}[p_1, \dots, p_n]$ (which you already have) *before* creating case splits or calling `possible()`.
2. **Exact radical normalization mid-solve:** Extract square factors from radicands immediately ($\sqrt{4(y^4+216y)} \to 2\sqrt{y^4+216y}$) and cancel common rational factors before substituting back into remaining equations or inequalities.
3. **Cheap linear-decoupling elimination heuristic:** Always eliminate unknowns that appear linearly in one equation and in the fewest nonlinear equations first (preserving Ground Rule 2: heuristics only choose order/speed, never correctness).
4. **Hash-consed DAG representation:** Share identical subexpressions structurally in memory so the same radical or polynomial is never reduced, factored, or proved twelve times across branches.
5. **Phase-level work profiling:** Split the work-unit counter into **elimination/solving**, **real-domain/inequality resolution**, and **exact verification** so future 9-billion-work-unit regressions are immediately localized.

---

## Detailed Answers to §7 Questions (1–10)

### Question 1: Is the argument in §5.1 correct and complete?

**No—it is unsound as written and incomplete for general re-partitioning.**

- **Undefinedness hole (Soundness):** Every condition $\kappa$ must carry an explicit definedness guard $\operatorname{Def}(\kappa)$ (nonzero denominators, non-negative even radicands, strictly positive log arguments). Proving $G \land C_i \implies \kappa$ requires proving **two** contradictions:
  1. $G \land C_i \land \neg \operatorname{Def}(\kappa)$ is unsatisfiable ($\kappa$ is always defined on $G \land C_i$), and
  2. $G \land C_i \land \operatorname{Def}(\kappa) \land \neg \kappa$ is unsatisfiable.
  Likewise, $G$ itself must carry $\operatorname{Def}(G)$ explicitly so points where an assumption is undefined are excluded cleanly.
- **Unproved tiling precondition (Soundness):** §5.1 assumes $\bigvee_i C_i$ covers $G$. You do *not* actually need the $C_i$ to be pairwise disjoint for §5.1 to work (only that overlapping $C_i$ agree on $S_i$), **but** you *must* prove coverage: $\neg \exists p.\; (G(p) \land \operatorname{Def}(G)(p) \land \bigwedge_i \neg C_i(p))$. Without that (see Q9), §5.1 only certifies relative consistency with a sampled full answer.
- **Re-splitting hole (Completeness):** If $G \land C_i$ is covered by a *union* of multiple $K_j$ with the same solution set $S_i$, testing $\exists j.\, (G \land C_i \implies K_j)$ falsely fails. The exact coverage obligation is that $G \land C_i \land \bigwedge_{j:\, T_j = S_i} \neg K_j$ is unsatisfiable.
- **Solution-set equality under $G \land C_i$ (Completeness):** Comparing $S_i$ and $T_j$ by global canonical form fails the moment `apply_assumptions` simplifies solutions (e.g., $\sqrt{a^2} \to a$ for $a > 0$, or dropping redundant branch constraints). Equivalence must be checked *modulo* $G \land C_i$.

---

### Question 2: Which complete methods should the prover try before CAD, and in what order? How to find quantities like $E$ without losing exactness?

#### Step A: Exact Structural Preprocessing (Before Any Solver)
1. **Multivariate irreducible factorization over $\mathbb{Z}$:** Factor every condition polynomial $f = c \prod_k q_k^{e_k}$. On the diode problem, $IJ - cgJv + J^2 - b^2gJ$ factors deterministically to $J \cdot (I - cgv + J - b^2g)$ with zero heuristics.
2. **Connected-component splitting:** Build the bipartite graph between conditions and parameters; solve each connected component independently. A conjunction is UNSAT iff at least one component is UNSAT.
3. **Exact variable collapsing (finding $E$ soundly and completely):**
   - *Sound for UNSAT (always):* Replace any irreducible polynomial factor $E(p)$ with a fresh unconstrained real variable $u \in \mathbb{R}$. If the abstracted system is UNSAT for all $u \in \mathbb{R}$, the original system is guaranteed UNSAT.
   - *Both sound AND complete (bijective substitution):* Look for a variable $v$ that occurs **linearly with a nonzero constant coefficient** inside $E$ and **nowhere else** in the remaining conditions (in the diode problem, $I$ occurs as $+1 \cdot I$ only inside $E = I - g(cv+b^2) + J$). The map $(I, \text{others}) \mapsto (E, \text{others})$ is a global polynomial bijection of $\mathbb{R}^n$, so replacing $E$ by a fresh variable $u \in \mathbb{R}$ is **100% logically equivalent** (preserves both SAT and UNSAT). More generally, any polynomial of odd degree in a unique variable with constant leading coefficient is surjective onto $\mathbb{R}$ and collapses with full equivalence.

#### Step B: Tiered Exact Decision Waterfall (In Order)

| Tier & Method | Sound | Complete & Class | Cost Growth in #Parameters $n$ | Effort (from scratch) |
|---|---|---|---|---|
| **0. Factor-Sign Propagation + Mini-DPLL** (propagate signs $\{-,0,+\}$ across irreducible factors, even powers $\ge 0$, positive sums) | Yes | Complete for multiplicative/monomial sign systems & independent factored terms (solves the entire diode check in $<1\text{ ms}$) | Polynomial in #factors; exponential only in #indeterminate-sign factors within a product; $O(1)$ in irrelevant parameters | **Small** (1–2 weeks) |
| **1. Exact Linear Elimination + Rational Simplex over $\mathbb{Q}[\epsilon]$** (Dutertre–de Moura style with Bland's rule for determinism; strict $>$ via symbolic infinitesimal $\epsilon$; nonlinear factors treated as linearized variables for a sound UNSAT filter) | Yes | Complete for all Linear Real Arithmetic (LRA: linear $=, \neq, >, \ge$); sound incomplete filter for nonlinear systems | Worst-case exponential; practically polynomial—handles 15–100+ parameters in ms; natively emits Farkas UNSAT witnesses | **Medium** (3–5 weeks) |
| **2. Equality Ideal Reduction + Univariate Root Isolation** (linear substitution; Gröbner basis over equality subset checking $1 \in I$; normal-form reduction of inequalities mod GB; exact 1D Sturm/isolation if reduced to 1 variable) | Yes | Complete for complex equality UNSAT (Nullstellensatz) and 1-parameter real semi-algebraic systems | Depends on equality degree/sparsity; near-linear for sparse/linear equalities | **Small** (1–2 weeks; reuses existing GB & isolator) |
| **3. Virtual Substitution (VS, degree $\le 2$)** (Weispfenning's method for variables appearing linearly or quadratically) | Yes | Complete for real QE / satisfiability where eliminated variables have degree $\le 2$ | Singly exponential in #eliminated variables (vastly better than CAD's doubly exponential growth); handles 8–12 parameters when degrees are $\le 2$ | **Medium** (4–8 weeks for degree $\le 2$ + exact test-point pruning) |
| **4. Cylindrical Algebraic Coverings (CAlC)** (conflict-driven local CAD, Ábrahám et al. 2020) | Yes | Complete for all polynomial real arithmetic (NRA) conjunctions | Doubly exponential worst-case in remaining $n$, but orders of magnitude faster than full/partial CAD because projection is local to conflicts | **Medium–High** (2–3 months on top of existing CAD/resultant primitives) |

*Note on Fourier–Motzkin:* Skip it. Fourier–Motzkin is doubly exponential even on purely linear systems and blows up at 8–15 parameters; exact rational Simplex dominates it in both speed and certificate extraction.

---

### Question 3: Is there a small certificate for "these conditions cannot hold together" checkable by polynomial arithmetic alone?

**Yes.** The exact algebraic certificate for real unsatisfiability of $\{g_i = 0,\; f_j \ge 0,\; h_k \neq 0\}$ (encoding $f > 0$ as $f \ge 0 \land f \neq 0$) is a **Krivine–Stengle Positivstellensatz identity** over $\mathbb{Q}[p_1, \dots, p_n]$:
$$\underbrace{\sum_{I \subseteq \{1,\dots,r\}} \left(\sum_\ell c_{I,\ell}\, q_{I,\ell}^2\right) \prod_{j \in I} f_j}_{\text{cone } \ge 0} \;+\; \sum_i u_i g_i \;+\; \left(\prod_k h_k\right)^{2m} \;=\; 0$$
with $c_{I,\ell} \in \mathbb{Q}_{>0}$, $q_{I,\ell}, u_i \in \mathbb{Q}[p]$, and $m \in \mathbb{Z}_{\ge 0}$.

- **Checker:** Pure polynomial expansion and equality to $0$ over $\mathbb{Q}$, plus checking $c_{I,\ell} > 0$ and $m \ge 0$. Roughly 50–100 lines of code; **zero CAD, zero root isolation, zero Gröbner bases.**
- **Concrete examples from your handoff:**
  - *Diode contradiction* ($f_1 = J \ge 0$, $f_2 = E \ge 0$, $f_3 = -JE \ge 0$, $h_1 = J \neq 0$, $h_2 = E \neq 0$):
    $$f_1 f_2 f_3 + (h_1 h_2)^2 = J \cdot E \cdot (-JE) + (JE)^2 = 0$$
  - *Fault B1 sphere & plane* ($g_1 = x^2+y^2+z^2-1 = 0$, $g_2 = x+y+z-5 = 0$):
    $$(x-y)^2 + (y-z)^2 + (z-x)^2 + (-3)g_1 + (x+y+z+5)g_2 + 22 = 0$$
- **When can it be found *without* floating-point optimization?**
  1. **Linear inequalities (Farkas' Lemma):** Always—exact rational Simplex produces rational multipliers $\lambda_j \ge 0$ directly. *(Sound; complete for LRA; practical poly cost; 3–5 weeks.)*
  2. **Sign/factor contradictions:** Always—the sign-propagation graph directly builds the product identity. *(Sound; complete for multiplicative sign contradictions; poly cost; 1 week.)*
  3. **Pure complex unsatisfiability (Nullstellensatz):** Always—your existing Gröbner basis cofactor certificate gives $1 = \sum u_i g_i$.
  4. **Quadratics and even-power quadratics** (all of §3.2's B1 examples): Eliminate linear equalities, then run **exact rational $LDL^T$ decomposition** (Lagrange/Sylvester completing the square) on the quadratic form's symmetric rational matrix. If $D \succeq 0$ with a strictly positive constant shift, you get an immediate exact SOS identity. *(Sound; complete for quadratic forms over linear subspaces; $O(n^3)$ matrix algebra; 1–2 weeks.)*
  5. **Univariate strictly positive polynomials:** Exact rational weighted SOS decomposition (Magron–Safey El Din–Schweighofer 2019). *(Sound; complete for univariate; poly in degree; 2–4 weeks.)*
  6. **General multivariate degree $\ge 4$:** Purely algebraic exact algorithms exist (e.g., Magron–Safey El Din 2021 via critical points / gradient ideals), **but** worst-case Positivstellensatz degrees grow doubly/triply exponentially. If you ever want general multivariate SOS later without breaking Ground Rule 3, use **deterministic fixed-point / software-precision SDP + exact rational projection** (Peyrl–Parrilo / Kaltofen–Li–Yang–Zhi 2008, 2012), where the optimizer only proposes a candidate rational Gram matrix $W$ and the checker verifies $W \succeq 0$ via exact rational $LDL^T$—so hardware floating-point never affects correctness or cross-machine determinism.

---

### Question 4: How can the checker avoid trusting the same prover as the solver, without writing a second CAD?

Decouple **finding** from **checking** by changing what the solver hands the checker:

- **For SAT (`possible` = yes):** The solver outputs an exact rational or real-algebraic **witness point** $p^*$. The checker only evaluates the conditions at $p^*$—zero prover code shared.
- **For UNSAT (`possible` = no) via Tiers 0–2 or quadratic SOS:** The solver outputs the algebraic certificate (Farkas multipliers, GB cofactors, sign-product identity, or rational SOS identity). The checker only runs polynomial arithmetic—completely independent of the solver.
- **For UNSAT via CAD / CAlC (the residual hard cases):** Do **not** run full CAD search a second time. Instead, have CAlC emit its **covering proof tree** (the finite tree of sample points, sign evaluations, covering intervals bounded by roots of local projection polynomials, and the projection polynomials used).
  - *Honest caveat:* Re-checking a univariate CAD/Sturm–Tarski leaf is tiny and fully independent (as formalized in Isabelle/HOL by Li et al. 2018). Re-checking a *multivariate* covering tree removes all search logic from the checker, **but** the checker still trusts the mathematical soundness of the projection operator (resultants/discriminants/leading coefficients ensuring sign-invariance between roots). There is currently no compact, elementary algebraic certificate for multivariate CAD projection without falling back to a Positivstellensatz identity.
- **Why your §5.1 mitigation ideas don't solve shared-bug risk:**
  - Passing the solver's used-condition subset (unsat core) is great for **speed**, not independence: a bug in your CAD hits the same 3-condition subset in both runs.
  - Permuting variable order only catches variable-order-sensitive edge cases, not systematic bugs in your projection operator or real-algebraic arithmetic.

---

### Question 5: With infinitely many complex solutions, what is the best exact way to certify there is no real one?

Use a **3-stage exact cascade**:

1. **Stage 1: Linear elimination + Exact Rational SOS / $LDL^T$ (and even-power substitution $x^{2k} \mapsto u_k \ge 0$).**
   - *Properties:* Sound; incomplete in general (complete for quadratics on affine subspaces); $O(n^3)$ after linear elimination; 2–3 weeks to implement.
   - *Payoff:* Certifies **every single B1 example in §3.2** with a tiny polynomial identity checkable in microseconds.
2. **Stage 2: Cylindrical Algebraic Coverings (CAlC) — or your existing CAD.**
   - *Properties:* Sound and complete for all real semi-algebraic systems (including inequalities, singularities, and unbounded components); doubly exponential worst-case in $n$ (after linear elimination); already implemented for CAD (2–3 months to upgrade to CAlC).
   - *Certificate cost:* Moderate (covering tree check), requires trusting projection soundness.
3. **Stage 3 (Advanced, for smooth systems in $n \ge 4$ unknowns where CAD stalls): Critical Point Method (Safey El Din & Schost / RAGlib).**
   - *Idea:* Minimize a generic squared distance $\|x - a\|^2$ on $V(f_1, \dots, f_s)$ via Lagrange multipliers / Jacobian minors. Every connected component of a smooth real algebraic set has a critical point, reducing a positive-dimensional system to a **0-dimensional** system solvable by your existing **RUR + Hermite real-root counter**.
   - *Properties:* Sound *if* smoothness/regularity and properness hold (handling singularities and non-properness deterministically without random choices requires infinitesimal deformations or recursive singular-locus stratification); complete for real algebraic sets; **singly exponential** $(sD)^{O(n)}$; **High effort (3–6 months)** to make deterministic and handle singularities cleanly.

**Practical verdict:** Implement Stage 1 immediately and use Stage 2 (CAD $\to$ CAlC) as the complete fallback. Defer Stage 3 until you actually have $n \ge 5$ non-quadratic positive-dimensional real emptiness bottlenecks.

---

### Question 6: For pieces with constraints (Fault B2), is reducing modulo equality constraints enough?

**No.** Equality-ideal reduction alone is sound (if remainder $= 0$, the piece is valid) but **incomplete** in three ways:
1. **Radical membership:** Constraint $x^2 = 0$ with substituted equation $x = 0$ does not reduce to $0 \bmod \langle x^2 \rangle$, though $x \in \sqrt{\langle x^2 \rangle}$.
2. **Real-radical membership:** Constraint $x^2 + y^2 = 0$ forces $x = 0$ over $\mathbb{R}$, even though $x \notin \sqrt{\langle x^2 + y^2 \rangle}$ over $\mathbb{C}$.
3. **Inequality constraints & radical branches:** Constraints like $x \ge 1 \land x \le 1$, or branch identities like $\sqrt{x^2} - x = 0$ holding only for $x \ge 0$, are invisible to equality-ideal reduction.

**Use a fast path + complete fallback:**
1. *Fast path:* Reduce the substituted equation modulo a Gröbner basis of the piece's equality constraints (and check Rabinowitsch radical membership if non-zero). If $0$, emit the polynomial cofactor certificate and stop.
2. *Complete fallback:* Prove $\text{Constraints} \land (F_{\text{sub}} \neq 0)$ is unsatisfiable over $\mathbb{R}$ (using the tiered prover from Q2), **and** prove $\text{Constraints} \implies \operatorname{Def}(F_{\text{sub}})$ so the piece never hits a zero denominator or invalid domain point.

**Critical gap in §5.2's B2 fix:** Even with the complete fallback, checking every piece only proves **soundness** ($\text{Answer} \subseteq \text{TrueSol}$), **not completeness** ($\text{TrueSol} \subseteq \text{Answer}$). If the solver omitted the isolated point $(0,0)$ from $y^2 = x^2(x-1)$, §5.2 would mark the incomplete answer **Verified**. To certify completeness of a positive-dimensional answer over $\mathbb{R}$, you must also prove:
$$\neg\exists x.\; \Big(\operatorname{OrigSystem}(x) \;\land\; \bigwedge_k \neg \operatorname{Piece}_k(x)\Big)$$
via CAlC/CAD (or certified ideal decomposition over $\mathbb{C}$).

---

### Question 7: Do other certifying systems separate "wrong" from "this method does not apply"?

**Yes—universally.** Conflating *"checker cannot prove it"* with *"answer is mathematically wrong"* is a fundamental soundness/UX bug.

- **Precedents:**
  - **SMT-LIB (Z3, CVC5, MathSAT):** Strict 3-way verdict: `sat` / `unsat` / `unknown` (with explicit `:reason-unknown`).
  - **Software verification (SV-COMP, CPAchecker, CBMC):** Strict 3-way verdict: `TRUE` (proof witness), `FALSE` (concrete counterexample witness), `UNKNOWN` (unsupported theory or resource limit).
  - **Proof assistants (Isabelle/HOL, Coq/Rocq, Lean):** Separate proved theorems from counterexamples (Nitpick/Quickcheck) from failed/incomplete proof checks.
- **Recommended 3-verdict model:**
  - **Verified** — exact proof checked.
  - **Incorrect (Counterexample Found)** — concrete exact point where Problem and Answer disagree (show the point; internally, treat as a solver bug alert).
  - **Unverified** — checker could not decide, with the exact machine reason (*"exact check not supported for [feature]"* or *"checker work budget reached"*). Keep the answer displayed per Ground Rule 7, clearly badged as unverified.

---

### Question 8: Is there a better exact, compact form for many algebraic solutions? Should a system store one RUR?

**Yes—store a list of irreducible RUR components using dense/sparse coefficient arrays and dyadic intervals, not duplicated ASTs.**

- **Why factored RUR beats per-root coordinate polynomials for systems:**
  - Storing each coordinate root as its own minimal polynomial duplicates degree-$D$ polynomials across roots and coordinates *and* destroys coordinate pairing $(x_1(t_j), \dots, x_m(t_j))$.
  - A **factored RUR** splits the univariate separating polynomial $f(t) = \prod_r f_r(t)$ into irreducible factors over $\mathbb{Z}[t]$ and reduces each coordinate numerator $g_i(t) \bmod f_r(t)$. Each irreducible block stores:
    1. One irreducible polynomial $f_r(t)$ (recompute $f_r'(t)$ on load),
    2. $m$ coordinate numerators $g_1(t), \dots, g_m(t)$ (and separating denominator $g_0(t)$ if not $f_r'(t)$),
    3. The list of isolating intervals/disks for the real/complex roots of $f_r(t)$ only.
- **Encoding fix (10x–30x JSON reduction immediately):**
  - Stop serializing polynomials as JSON expression ASTs. Encode polynomials as **dense or sparse coefficient arrays** (`coeffs: ["..."]` in base-36 or hex strings), and isolating intervals as **dyadic pairs** `[low_mantissa, high_mantissa, shift]` instead of huge unreduced rationals.
  - Decouple storage from rendering: keep the compact factored RUR as the canonical verified/saved artifact, and render decimal approximations or expanded display blocks lazily/paginated in the UI.
- **Properties:** Sound (exact algebraic isomorphism); complete for all 0-dimensional polynomial systems over $\mathbb{Q}$; size scales linearly in $m \cdot D$ rather than $m \cdot D^2$; **Small effort** (1–2 weeks, since you already compute RURs).

---

### Question 9: How would you prove a full list of cases (§3.5)? What published work exists?

**Honest status of the literature:** There is **no** off-the-shelf, unified proof-certificate format in the literature for general real parametric solving with transcendental functions. However, for **algebraic (polynomial/rational) parametric systems**, you can assemble a complete certifying architecture from **Comprehensive Gröbner Systems (CGS) / Gröbner Cover**, **Comprehensive Triangular Decompositions (CTD)**, and **Discriminant Varieties / Real Root Classification (RRC)**.

Break certification of a full parametric answer $\{(C_i, S_i)\}$ into **three exact sub-obligations**:

1. **Certifying Tiling ($\bigcup_i C_i = \mathbb{R}^k$): Emit the Solver's Partition Tree.**
   - Never hand the checker a flat list of cases and ask it to prove tiling via CAD.
   - If the solver records the **binary/trichotomy split tree** that generated the cases (each internal node splits on a single polynomial $h(p)$ into $\{h=0, h\neq 0\}$ over $\mathbb{C}$ or $\{h<0, h=0, h>0\}$ over $\mathbb{R}$, with each pruned leaf carrying an UNSAT witness and each surviving leaf mapping to a $C_i$), then **tiling is verified in $O(\text{tree size})$ by structural induction with zero CAD calls.**
   - *(Sound; complete for any tree-constructed partition; linear cost in tree size; Small effort: 2–3 weeks.)*
2. **Certifying Complex/Algebraic Fidelity on Each Case $C_i$ (Localized CGS / CTD Certificates):**
   - Let $C_i$ have parameter equalities $E_i(p) = 0$ and inequations $N_i(p) \neq 0$, with $h = \prod N_i(p)$.
   - By Kalkbrener / Suzuki–Sato specialization (CGS, Kapur–Sun–Wang 2010; Gröbner Cover, Montes–Wibmer 2010; CTD, Chen et al. 2007), a parametric Gröbner basis $G_i(p, x)$ is valid on **all** of $C_i$ if the solver emits polynomial cofactor identities in $\mathbb{Q}[p, x]$ proving:
     1. $h^{d_f} f \in \langle G_i, E_i \rangle$ for all input equations $f \in F$ (completeness),
     2. $h^{d_g} g \in \langle F, E_i \rangle$ for all $g \in G_i$ (soundness),
     3. Every leading coefficient $\operatorname{lc}_x(g)$ divides $h^d \bmod E_i$ (specialization stability),
     4. Every S-polynomial of $G_i$ reduces to $0$ modulo $\langle G_i, E_i \rangle$ after multiplying by $h^d$.
   - **Checker:** Pure multivariate polynomial arithmetic over $\mathbb{Q}[p, x]$—zero sampling, zero CAD.
   - *(Sound; complete for polynomial parametric systems over $\mathbb{C}$; cost polynomial in certificate size; Medium–High effort: 2–3 months.)*
3. **Certifying Real-Root Constancy & Branch Formulas on $C_i$ (over $\mathbb{R}$):**
   - Once $G_i(p, x)$ is specialization-stable and 0-dimensional over $C_i$, use **Parametric Hermite / Generalized Discriminant Sequences** (Yang–Hou–Xia 2001) or **Discriminant Varieties** (Lazard–Rouillier 2007):
     - *Via Generalized Discriminant / Sturm–Habicht sequences:* The number of real roots is determined purely by the sign vector of a finite list of polynomials in $p$ (principal minors of the parametric Hermite/subresultant matrix). If $C_i$ fixes those signs (certifiable via Q2/Q3), real-root count is certified on the entire cell $C_i$ without needing to prove topological connectedness.
     - *For transcendental equations* (like the diode's $e^{qV/(kT)}$): Certify invertibility algebraically by monotonic-bijection rewrite rules verified structurally rather than via CAD.

---

### Question 10: What are we missing? Other failure modes and test problems

Five failure modes not yet covered by Faults A–D:

1. **Finite *non-empty* real solutions inside an infinite complex variety (breaks §5.2's B1 fix):**
   - **Test 1 (Motzkin curve):** $x^4 y^2 + x^2 y^4 - 3x^2 y^2 + 1 = 0$ over $\mathbb{R}$.
   - **Exact expected answer:** Exactly 4 real solutions: $(1,1), (1,-1), (-1,1), (-1,-1)$. Over $\mathbb{C}$ it is a 1D curve, so Hermite counting fails even though the real set is finite and non-empty.
2. **Missing lower-dimensional real components ("handles") on positive-dimensional varieties (breaks §5.2's B2 fix):**
   - **Test 2 (Whitney umbrella):** $x^2 - y^2 z = 0$ over $\mathbb{R}$, solve for $x, y, z$.
   - **Exact expected answer:** $(x = \pm y\sqrt{z},\; z \ge 0,\; y \in \mathbb{R}) \;\cup\; (x = 0,\; y = 0,\; z < 0)$. A solver that drops the $z < 0$ handle must be rejected by the completeness check.
3. **Irrational measure-zero degenerate parameter loci (invisible to any rational sampling grid):**
   - **Test 3:** $(a^2 - 2) x = b$ over $\mathbb{R}$, solve for $x$, parameters $a, b$.
   - **Exact expected answer:** $a^2 \neq 2 \implies x = \frac{b}{a^2 - 2}$; $a^2 = 2 \land b = 0 \implies x \in \mathbb{R}$; $a^2 = 2 \land b \neq 0 \implies$ no solution.
4. **Domain-widening algebraic rewrites (denominators, squaring radicals, logs):**
   - **Test 4 (Denominator cancellation):** $\frac{x^2 - 1}{x - 1} = a$ over $\mathbb{R}$. Expected: $a \neq 2 \implies x = a - 1$; $a = 2 \implies$ no solution.
   - **Test 5 (Extraneous radical branch):** $\sqrt{x + a} = -x$ over $\mathbb{R}$. Expected: $a < 0 \implies$ no solution; $a \ge 0 \implies x = \frac{1 - \sqrt{1 + 4a}}{2}$.
   - **Test 6 (Log product domain trap):** $\ln(x - a) + \ln(x + a) = \ln(b)$ over $\mathbb{R}$, assuming $b > 0$. Expected: $x = \sqrt{a^2 + b}$ for all $a \in \mathbb{R}$.
5. **Solution equivalence modulo assumptions & coupled coordinate pairing:**
   - **Test 7:** $\sqrt{a^2 x^2} = a$ over $\mathbb{R}$, assuming $a > 0$. Expected: $x = \pm 1$.
   - **Test 8 (Coordinate pairing):** $x^2 - 2 = 0,\; x - y = 0$ over $\mathbb{R}$. Expected: $(\sqrt{2}, \sqrt{2})$ and $(-\sqrt{2}, -\sqrt{2})$, **not** $\{\pm\sqrt{2}\} \times \{\pm\sqrt{2}\}$.

---

## Proposals to Drop

- **Drop §5.1's blind $O(|C|\cdot|K|)$ cross-checking loop** between full and shortened case lists; replace it with a linear proof-carrying derivation trace from `apply_assumptions` plus a solver-emitted partition tree for tiling.
- **Drop variable-order permutation and small sample grids as "verification" in §5.1.** Keep a tiny fixed sample check *strictly* as a fast pre-check falsifier (to return `Incorrect` in ms), never as evidence for `Verified`.
- **Drop scoping the B1 fix only to `"No solution"` (§5.2).** Handle *any* system whose complex variety is positive-dimensional (including finite non-empty real sets like Test 1).
- **Drop AST-based polynomial sharing as the final fix for Fault C (§5.3).** Go directly to factored RUR blocks with dense/sparse coefficient arrays and dyadic intervals.
- **Drop syntactic comparison of $S_i$ and $T_j$ in §5.1** as a permanent rule—it blocks assumption-aware simplification.

---

## Priority Reading Order for §9 Related Work

1. **McConnell, Mehlhorn, Näher, Schweitzer (2011), *"Certifying algorithms"*** *(checked)* — **Read first.** Shapes the core architecture: stop writing a second solver inside the checker and start emitting checkable witnesses.
2. **Ábrahám, Davenport, England, Kremer (2020), arXiv:2004.04034 (Cylindrical Algebraic Coverings)** *(checked)* — **Read second.** Upgrades your partial CAD in `possible(conditions)` and B1/D emptiness checks with conflict-driven unsat cores.
3. **Cruz-Filipe, Heule, Hunt, Kaufmann, Schneider-Kamp (2017), LRAT** *(checked)* — **Read third (conceptually).** Absorb the design principle of *hinted proof traces* that make checking linear and search-free.
4. **Parisse (2021), arXiv:2106.10912 (Certifying RUR)** *(checked)* — **Read fourth.** Directly relevant to tightening your RUR certification and compact serialization (Fault C / Q8).
5. **Nalbach & Kremer (2024/2025), arXiv:2411.03070 (CAlC for Quantifiers)** *(checked)* — **Read fifth**, once existential CAlC is working and you want to scale quantified completeness checks.

---

## Verification & Citation Notes

- **Computations:** No external CAS or code was executed for this review; all algebraic identities (the quadratic system simplification, the diode Positivstellensatz certificate, the B1 SOS certificate, and Tests 1–8) were derived and checked by hand.
- **Literature citations:**
  - *Checked via web search:* McConnell et al. (2011); Cruz-Filipe et al. (CADE 2017); Ábrahám et al. (arXiv:2004.04034, 2020); Nalbach & Kremer (arXiv:2411.03070, 2024/2025); Parisse (arXiv:2106.10912, 2021); Dutertre & de Moura (CAV 2006); Kaltofen, Li, Yang, Zhi (ISSAC 2008 / JSC 2012); Magron, Safey El Din, Schweighofer (JSC 2019); Magron & Safey El Din (JSC 2021); Safey El Din & Schost (ISSAC 2003); Li et al. (arXiv:1506.08238, 2018); Chen, Golubitsky, Lemaire, Moreno Maza, Pan (CASC 2007); Lazard & Rouillier (JSC 2007); Yang, Hou, Xia (Sci. China Ser. F 2001); Montes & Wibmer (Gröbner Cover); Suzuki & Sato / Kapur–Sun–Wang (CGS specialization).
  - *Recalled from memory:* Weispfenning (1988, 1997) on virtual substitution for degree $\le 2$; Peyrl & Parrilo (2008, *Theoretical Computer Science*) on rational SOS decompositions; general SMT-LIB / SV-COMP three-verdict conventions.