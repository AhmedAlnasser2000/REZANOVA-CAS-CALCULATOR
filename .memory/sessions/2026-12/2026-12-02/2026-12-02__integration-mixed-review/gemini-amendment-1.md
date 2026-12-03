# Integration Review — Amendment 1 (Errata & Manin Map Specification)

**Date:** 2026-12-02

**Amends:** `integration-mixed-and-readability-review.md`

**Status:** Binding errata and technical specification addendum to hand back to Claude before starting the Readability track and Steps 9A–9B.

This amendment leaves `integration-mixed-and-readability-review.md` intact, accepts and fixes every error or unsupported claim caught during Claude's audit, and supplies the three missing mathematical specifications for the Manin map research prototype.

## 1. Accepted Corrections (Amends §1, §2, §3, §7, §8, §10)

1. **Readability & Schema 7 (`integration-schema.ts:122-146`) (Amends §7.6):**
   Because the schema-7 validator enforces an exact field allowlist, **do not add an optional field to the stored result**. Leave the stored schema-7 document untouched, and build + independently verify the readable form at display time. This requires zero schema changes, zero version bumps, and matches Rule 8 directly.

2. **Shioda Height Citations Replaced (Amends §1.2 & §10):**
   * **Removed:** `arXiv:2512.25009` and `arXiv:2603.24666`.
   * **Replaced with primary references:**
     * T. Shioda (1990), *"On the Mordell–Weil lattices"*, *Comment. Math. Univ. St. Paul.* 39(2), pp. 211–240.
     * M. Schütt & T. Shioda (2019), *Mordell–Weil Lattices*, Springer (Ergebnisse der Mathematik und ihrer Grenzgebiete, Vol. 70).

3. **Miller (2012) & Kauers (2008) (Amends §2):**
   Drop the unconfirmed claim that Miller (2012) builds on Kauers' Gröbner heuristic. Keep Miller (2012) marked *"unverified until the full thesis PDF is obtained"*.

4. **Bronstein (1992) Scope Corrected (Amends §3 & §10):**
   Bronstein (1992), *J. Symbolic Comput.* 13(4), pp. 413–439 covers **monomial (transcendental) extensions**, not algebraic curves. For algebraic curves over $C(x)$, cite strictly **Bronstein (ISSAC '91, pp. 241–246)** alongside **Barkatou (1999)** and **Barkatou, Cluzeau, El Bacha & Weil (ISSAC 2012)** for the coupled matrix system.

5. **Student Explanation for "Holomorphic Remainder" Fixed (Amends §8):**
   Replace the previous explanation (which omitted why logarithms cannot help) with:
   > *"Every logarithmic term $c\,u'/u$ has simple poles wherever $u$ has a zero or pole; because the remaining differential has no poles anywhere on the curve, any logarithmic contribution would have to come from a constant argument (derivative zero), or from special places already eliminated. And no non-constant rational function on a curve has a pole-free derivative, so a nonzero holomorphic differential on a curve of genus $g \ge 1$ has no elementary antiderivative."*

6. **Constant/Isotrivial Trace Reporting (Amends §1.4):**
   Drop **Option 2** (number-field real-valued heights would require certified numerics / Arb, conflicting with the exact-arithmetic rule). Keep **Option 1 only**: honest `undecided` with structured reason `"residue divisor modulo special places projects into the constant/isotrivial part of the Jacobian (nonzero trace); relation over number-field points not decided"`.

7. **Manin Map Maturity Status (Amends §0 & §1.3):**
   There is no published CAS implementation using Manin–Chai for Case 2D span membership. Treat it strictly as a **research prototype** inside the Research step before 9C (starting on genus 1 / transcendence degree 1 against fixtures **P9** and **N8**), not as an off-the-shelf module.

## 2. Closing the Three Mathematical Gaps in the Manin Map

### 2.1 Explicit Computation of $M_K([D])$ for Any Genus $g \ge 1$

For any smooth curve $C/K$ and degree-0 divisor $D = \sum n_P P$, compute the image vector $\mathbf{v}_D \in K^{2g}$ algebraically by **differentiating a differential of the third kind**:

1. **Construct a third-kind differential $\eta_D$:** Using Riemann–Roch, construct a meromorphic 1-form $\eta_D$ on $C/K$ whose only poles are simple poles at $\operatorname{supp}(D)$ with residues $\operatorname{Res}_P(\eta_D) = n_P$. Any two choices of $\eta_D$ differ by a holomorphic 1-form $\omega \in H^0(C, \Omega^1_{C/K}) \subset H^1_{\text{dR}}(C/K)$.
2. **Apply the base derivation $\nabla_D$:** Because the residues $n_P \in \mathbb{Z}$ are constants ($D(n_P) = 0$), differentiating $\eta_D$ with respect to the base derivation $D$ kills all residues: at any moving simple pole $t = \alpha(x)$ where $\eta_D = \frac{n_P\,dt}{t - \alpha} + \text{hol}$, applying $\nabla_D$ produces $\frac{n_P\,\alpha'\,dt}{(t - \alpha)^2} + \text{hol}$, which has residue zero everywhere. Thus $\nabla_D(\eta_D)$ is a **differential of the second kind**.
3. **Hermite-reduce into $H^1_{\text{dR}}(C/K)$:** Apply fiberwise Hermite reduction to $\nabla_D(\eta_D)$ to eliminate higher-order poles modulo exact differentials $d_t(E)$ and read off its coordinate vector $\mathbf{v}_D \in K^{2g}$ in the fixed basis of $H^1_{\text{dR}}(C/K)$.
4. **Invariance:** Changing $\eta_D \mapsto \eta_D + \omega$ shifts $\mathbf{v}_D \mapsto \mathbf{v}_D + \nabla_D(\omega)$ (zero in $\operatorname{Coker}(\nabla_D)$). If $D = \operatorname{div}(u)$, choosing $\eta_D = \frac{d_t u}{u}$ yields $\nabla_D\!\left(\frac{d_t u}{u}\right) = d_t\!\left(\frac{Du}{u}\right) = 0$ in $H^1_{\text{dR}}(C/K)$.

### 2.2 Extracting Exact $\mathbb{Q}$-Linear Relations From $C$-Linear Solutions

Suppose the parametric linear differential system over $(K, D)$ returns the $C$-subspace of valid constant vectors
$$
W = \left\{\mathbf{c} \in C^{k+1} : M\mathbf{c} = \mathbf{0}\right\},
$$
where $C$ is a finite algebraic constant field of degree $d = [C : \mathbb{Q}]$ with $\mathbb{Q}$-basis $\{\beta_1, \dots, \beta_d\}$.

* Decompose $M = \sum_{j=1}^d \beta_j M_j$ with each $M_j \in \mathbb{Q}^{r \times (k+1)}$.
* For any rational vector $\mathbf{c} \in \mathbb{Q}^{k+1}$:
  $$
  M\mathbf{c} = \mathbf{0} \iff M_1\mathbf{c} = \mathbf{0} \;\land\; \dots \;\land\; M_d\mathbf{c} = \mathbf{0}.
  $$
* Compute $W \cap \mathbb{Q}^{k+1}$ as the exact $\mathbb{Q}$-nullspace of the stacked rational matrix $[M_1; \dots; M_d]$.
* **Soundness:** Any $\mathbb{Q}$-linear divisor relation $[D] = \sum q_i [S_i] \pmod{\text{tors}}$ satisfies $(1, -q_1, \dots, -q_k) \in W \cap \mathbb{Q}^{k+1}$. If no vector in $W \cap \mathbb{Q}^{k+1}$ has $c_0 \ne 0$, **`NotElementary` is 100% sound** even if $W$ contained irrational $C$-linear relations.

### 2.3 Honest Scope Across Tower Depths (e.g., $K = \mathbb{Q}(x, e^x)$)

* **Negative direction (`NotElementary`):** Holds unconditionally at **every tower depth** in any characteristic-0 differential field $(K, D)$, because $m(D - \sum q_i S_i) = \operatorname{div}(u) \implies \nabla_D(d_t u / u) = d_t(Du / u) = 0$ in $H^1_{\text{dR}}(C/K)$, forcing $(1, -q_1, \dots, -q_k) \in W \cap \mathbb{Q}^{k+1}$.
* **Positive direction:** Always independently verified by Riemann–Roch principality and exact differentiation.
* **Converse (completeness):** Confirmed for transcendence-degree-1 traceless curves. For deeper towers ($\operatorname{trdeg}(K/C) \ge 2$ with a single derivation), we do not claim proved completeness of the converse—zero-false-negative soundness still holds, and any non-torsion kernel element falls back honestly to `undecided`.