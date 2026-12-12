# `rezanova-equation-w2e-review.md` — Equation `W2e` Review, Critical Certificate Fix & Advanced Polynomial-System Machinery

**Target Gate:** `W2e` (`rezanova-equation` — Polynomial Systems: RUR Linear Algebra, Cofactor-Free Certification, Modular Gröbner Bases & Positive-Dimensional Systems)

**Date:** 2026-12-12

**Status:** **DO NOT IMPLEMENT §6.2 AS WRITTEN — CONTAINS A SOUNDNESS BUG FOR AFFINE IDEALS.** The overall `W2e` architecture (multi-modular grevlex basis $\to$ sparse $M_t$ $\to$ rational RUR $x_i = Q_i(t)/m'(t)$ $\to$ exact $\mathbb{Q}$-certification, avoiding Gröbner bases and $D \times D$ matrices over $\mathbb{Q}$ on the main path) is the exact right direction and directly attacks all three walls exposed by Gate 0. However, **§6.2's certificate is mathematically unsound for non-homogeneous (affine) ideals** and can silently drop true solutions.

---

## 0. Critical Audit of §6.2 (The Certificate) — Concrete Counterexample & Exact Fixes

### Why §6.2 Fails on Affine Ideals

In §6.2, you prove:
1. $m(t)$ is square-free over $\mathbb{Q}$;
2. $I' \subseteq \langle S \rangle$ over $\mathbb{Q}$ (via Parisse's substitution test without inverting $m'$);
3. $S = \{x_1 - P_1(t), \dots, x_n - P_n(t), m(t)\}$ is a lex Gröbner basis of $\langle S \rangle$;
4. At one prime $p$ dividing no input denominator, $I_p$ is in shape position with $\deg m_p = \dim_{\mathbb{F}_p}(\mathbb{F}_p[x]/I_p) = \deg m = D$.

You then invoke **Idrees–Pfister–Steidel (2011), Theorem 2.4** to conclude $I' = \langle S \rangle$.

**Concrete counterexample:** Take $n = 1$, prime $p = 5$, and the affine ideal
$$I = \langle (5x - 1)(x - 1) \rangle = \langle 5x^2 - 6x + 1 \rangle \subset \mathbb{Z}[x].$$
* Over $\mathbb{Q}$, $I$ has **two** solutions ($x = 1$ and $x = 1/5$), so $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) = 2$.
* Take the candidate $S = \{x - 1\}$ ($m(t) = t - 1$, $Q_1(t) = 1$, $D = 1$).
* **Step 1:** $m(t) = t - 1$ is square-free.
* **Step 2:** $(m')^2 f(1) = 1 \cdot (5 - 6 + 1) = 0 \pmod{t - 1}$, so $I' \subseteq \langle S \rangle$ holds identically over $\mathbb{Q}$.
* **Step 3:** $S$ is a Gröbner basis of $\langle S \rangle$.
* **Step 4 at $p = 5$:** $5$ divides no input denominator ($I$ is in $\mathbb{Z}[x]$). Modulo $5$, $I_5 = \langle -x + 1 \rangle = \langle x - 1 \rangle$, which is in shape position with $\deg m_5 = \dim_{\mathbb{F}_5}(\mathbb{F}_5[x]/I_5) = 1 = \deg m$.
* **Conclusion of §6.2:** Claims $I = \langle x - 1 \rangle$, **silently dropping the true solution $x = 1/5$** (violating §1's ladder rule #6).

**Root cause:** **Idrees–Pfister–Steidel (2011), Theorem 2.4** (and **Arnold 2003, Theorem 7.1**) holds for **homogeneous** ideals (or requires $G_p$ to be the reduction of a $p$-integral Gröbner basis of $I$ where $\operatorname{LM}(I) = \operatorname{LM}(I_p)$ is *already* known, which is only guaranteed to be one-sided $\dim_{\mathbb{Q}}(\mathbb{Q}[X]/I) \le \dim_{\mathbb{F}_p}(\mathbb{F}_p[X]/I_p)$ in the **homogeneous** case!). For an affine ideal, roots can escape to infinity modulo $p$, causing $\dim_{\mathbb{F}_p}(\mathbb{F}_p[x]/I_p)$ to **drop** strictly below $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I)$.

### How to Fix §6.2 Soundly (Three-Tier Exact Dimension Certificate)

Because Step 2 already proves $I' \subseteq \langle S \rangle$, we already have the surjection $\mathbb{Q}[x, t]/I' \twoheadrightarrow \mathbb{Q}[x, t]/\langle S \rangle$, hence $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) \ge D = \deg m$. To prove $I' = \langle S \rangle$, it is **necessary and sufficient** to prove the upper bound:
$$\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) \le D.$$
Do this in three exact tiers (zero heuristics, $100\%$ proved):

1. **Tier 1 (Zero-cost Bézout shortcut):** If $I = \langle f_1, \dots, f_n \rangle$ is a square system and $D = \prod_{i=1}^n \deg(f_i)$ (for example, **Katsura-$n$** has $D = 2^{n-1} = 1 \cdot 2^{n-1}$!), then **Bézout's Theorem** immediately proves $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) \le D$ with **zero** modular check.
2. **Tier 2 (Homogenized mod-$p$ Hilbert-polynomial certificate — zero $\mathbb{Q}$-basis!):** Form the homogenization $I^h = \langle f_1^h, \dots, f_s^h \rangle \subset \mathbb{Z}[x_1, \dots, x_n, x_0]$ (clearing input denominators first) and compute a grevlex Gröbner basis of $I^h_p$ modulo one prime $p$ (dividing no input denominator).
   * Because $I^h$ is **homogeneous**, upper semicontinuity of the Hilbert function (**E. A. Arnold**, *"Modular algorithms for computing Gröbner bases"*, *J. Symbolic Comput.* 35(4):403–419, 2003, Lemma 5.3; **Idrees–Pfister–Steidel 2011**) guarantees $H_{\mathbb{Q}[X]/I^h}(d) \le H_{\mathbb{F}_p[X]/I^h_p}(d)$ for **every** degree $d \ge 0$.
   * If $I^h_p$ is $1$-dimensional (projectively $0$-dimensional) with constant Hilbert polynomial equal to $D$ (meaning no solutions at infinity $x_0 = 0$ exist mod $p$), then
     $$\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) \le \lim_{d\to\infty} H_{\mathbb{Q}[X]/I^h}(d) \le \lim_{d\to\infty} H_{\mathbb{F}_p[X]/I^h_p}(d) = D.$$
   * On our counterexample $I^h = \langle 5x^2 - 6x x_0 + x_0^2 \rangle$, $I^h_5 = \langle x_0(x - x_0) \rangle$ has Hilbert polynomial $2 > 1$, **immediately catching the dropped root at infinity!**
   * Notice that Tier 2 does **not** even require $p$ to avoid the denominators of $S$!
3. **Tier 3 (When $I^h$ genuinely has solutions at infinity, e.g., Cyclic-5/6/7):** When $I^h_p$ has Hilbert polynomial $> D$ (or positive projective dimension at $x_0 = 0$), no single-prime affine check can bound $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I)$ from above. You must certify $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/I) \le D$ over $\mathbb{Q}$ by certifying a grevlex Gröbner basis $G$ of $I$ (with $\dim_{\mathbb{Q}}(\mathbb{Q}[x]/\langle \operatorname{LM}(G) \rangle) = D$):
   * Either **Gao–Volny–Wang's (2016) cover criterion** on a signature basis of $I$ (linear in basis size, avoiding S-pair reductions over $\mathbb{Q}$);
   * Or **Idrees–Pfister–Steidel (2011) Theorem 2.4** applied to a **rebuilt** grevlex basis $G$ of $I$ (checking $I \subseteq \langle G \rangle$ and Buchberger's criterion for $G$ over $\mathbb{Q}$, which is still far cheaper than cofactor tracking).

---

## 1. Detailed Answers to §9 Questions (Q1–Q6)

### Q1. The Quotient's Linear Algebra (§6.3)

* **Best method for $m_p(t)$ and $Q_{i,p}(t)$ modulo $p$ at $D = 32\text{--}924$:**
  * **Agree with §6.3's sparse direction:** Use **Faugère–Mou's Sparse FGLM** (**J.-C. Faugère & C. Mou**, *"Sparse FGLM algorithms"*, *J. Symbolic Comput.* 80(3):538–569, 2017, §§3–4): compute $m_p(t)$ via **Wiedemann + Berlekamp–Massey** on the sparse matrix $M_t$, and compute $P_{i,p}(t)$ (then $Q_{i,p} = P_{i,p} m_p' \bmod m_p$) via Hankel / power projection.
  * **Determinism under §1:** Standard Wiedemann picks a random projection vector $u \in \mathbb{F}_p^D$. Under §1's fixed-seed rule, start with $u = e_1$ (the coordinate of the constant monomial $1$, or a fixed deterministic sequence $u_1, u_2, \dots$). Because you **require $\deg m_p = D_p$**, a successful deterministic $u$ is **self-certifying** mod $p$! If $\deg m_p < D_p$ after $2\text{--}3$ deterministic vectors, fall back to dense $O(D^3)$ **Krylov / Hessenberg** (**Dumas–Pernet–Wan**, ISSAC 2005), which is $100\%$ deterministic and takes $< 15$ ms at $D = 256$ over a word prime.
* **Building $V_{\mathrm{tr}}(1)$ from $M_{x_i}$ only, and avoiding traces in shape position:**
  * **In shape position ($\deg m_p = D_p$), avoid traces completely!** Once $m_p(t)$ has degree $D_p$, $1, t, \dots, t^{D_p - 1}$ is a basis of $\mathbb{F}_p[x]/I_p$, and the Hankel / power-projection step of Faugère–Mou (2017) / Bostan–Salvy–Schost (2003) recovers $P_{i,p}(t)$ directly in $O(D(N_1 + n \log D))$ without ever computing $V_{\mathrm{tr}}(1)$ or any trace matrix.
  * **In the fallback (non-shape-position over $\mathbb{Q}$):** To compute $V_{\mathrm{tr}}(1)$ from the $n$ sparse matrices $M_{x_i}$ without $O(D^4)$ dense products, traverse the normal set $B$ in a BFS spanning tree $b = x_k \cdot b'$ and form $M_b = M_{x_k} M_{b'}$ exploiting the sparsity of $M_{x_k}$ ($O(D \cdot \operatorname{nnz}(M_{x_k})) = O(D^2)$ per monomial, **$O(D^3)$ total** instead of $O(D^4)$).
* **Separating form $\ell = \sum a^v x_v$ ($a = 0, 1, 2, \dots$):**
  * **Agree.** By **F. Rouillier** (*AAECC* 9, 1999, Proposition 6.1), at most $n \binom{D}{2}$ values of $a$ can fail. Search $a = 0, 1, 2, \dots$ **modulo one word prime $p$ first** (testing $\deg m_p = D_p$) before launching multi-modular reconstruction.
* **Fallback real count over $\mathbb{Q}$ (Descartes on $\chi_H(\lambda)$ vs. exact $LDL^T$):**
  * **100% sound and much cheaper than exact rational $LDL^T$** for $D \ge 32$. Because the Hermite trace form $H$ is real symmetric, all eigenvalues of $H$ are real; therefore **Descartes' rule of signs is exact** on $\chi_H(\lambda) / \lambda^k$ (after stripping the $k = \dim \ker H$ zero roots): the sign variations of $\chi_H(\lambda)/\lambda^k$ equal the exact number of positive eigenvalues, and those of $\chi_H(-\lambda)/\lambda^k$ equal the exact number of negative eigenvalues.
  * Compute $\chi_H(\lambda)$ by **multi-modular Hessenberg** modulo word primes + CRT up to the **proved Hadamard bound** on $H$ (no probabilistic early stop needed, since Hadamard on $H$ is exact and cheap).

### Q2. The Certificate (§6.2) & Fallback (§6.4)

* **Soundness of §6.2:** **Unsound as written** (see §0 counterexample); fix using the **Three-Tier Exact Dimension Certificate** in §0.
* **Does Theorem 2.4 need $p$ to avoid the denominators of $S$?** Under §0's Tier 2 (homogenized $I^h_p$), **no** — $p$ only needs to avoid the denominators of the input generators of $I$. Under Idrees–Pfister–Steidel (2011) Theorem 2.4 directly (Tier 3), **yes**, $p$ must avoid the denominators of both $I$ and $G$.
* **Outside shape position / with roots at infinity (§6.4):**
  * **Best exact certificate:** **Gao–Volny–Wang's (2016) cover criterion** on a signature basis (**S. Gao, F. Volny IV & M. Wang**, *"A new framework for computing Gröbner bases"*, *Math. Comp.* 85(297):449–465, 2016; also **Hofstadler–Levandovskyy 2025**, Proposition 39) is linear in the basis size and avoids S-pair reductions over $\mathbb{Q}$. If you do not build a signature basis in `W2e`, use **Idrees–Pfister–Steidel (2011) Theorem 2.4** on the rebuilt grevlex basis $G$ (still much faster than cofactor tracking). **Pauer (1992)** lucky primes are not a standalone certificate because you cannot check luckiness without already knowing the basis over $\mathbb{Q}$.
* **Primes and bad primes:**
  * **MQRR vs. Wang–Guy–Davenport with a proven bound:** Use **Monagan's MQRR (ISSAC 2004)** with the exact $\mathbb{Q}$-certificate deciding. Worst-case a priori height bounds for Gröbner bases / RURs are far too loose to be practical.
  * **Abbott–Bigatti–Robbiano (2018) leading-term tuple ordering:** **Yes — build it.** It is trivial to implement and strictly dominates blind majority vote by provably discarding primes with smaller leading-monomial ideals.
  * **Böhm–Decker–Fieker–Pfister (2015) ("use of bad primes"):** **Not needed** for `W2e` (only relevant when good primes are scarce or when recovering from very few primes).
* **Verifier independence (§6.4):** **Yes — sufficient and strictly better than recomputing the RUR**, once §6.2 is patched with §0's Three-Tier Dimension Certificate. Running Step 2 over $\mathbb{Q}$ and Tier 2 (or Tier 3) at the verifier's own independent prime proves $I' = \langle S \rangle$ without trusting a single step of the solver.

### Q3. The Basis Per Prime (§6.6)

* **Which algorithm should come first for Katsura-8 ($D = 256$), Cyclic-7 ($D = 924$), Katsura-7 ($128$), `ipp` ($64$), `D1` ($48$)?**
  * **F4 (Faugère 1999) + Roune–Stillman (ISSAC 2012) + Traverso's Gröbner trace / Parisse's "F4 with learning"** is the clear winner. Modular Buchberger will still choke on Cyclic-7 ($D = 924$) and Katsura-8 ($D = 256$) even over $\mathbb{F}_p$.
  * *Practical staged build:* Implement **F4 mod $p$** with Roune–Stillman's sparse row representation and symbolic preprocessing first; add **trace learning** (replaying the first good prime's symbolic preprocessing & pivot schedule on all subsequent primes) immediately on top of it, which cuts subsequent primes by $5\times\text{--}15\times$.
* **Detecting an unlucky prime during trace replay:** **Exact.** During replay at prime $p$, if (i) any learnt pivot vanishes mod $p$, (ii) a row that reduced to $0$ on the learnt prime leaves a nonzero remainder mod $p$, or (iii) any learnt leading monomial drops, abort replay immediately and discard $p$ (or run full F4 at $p$ to compare leading monomials via Abbott–Bigatti–Robbiano).
* **Is the Gröbner walk needed in `W2e`?** **No for zero-dimensional systems** — grevlex $\to M_t \to$ RUR replaces lex conversion completely. Keep the Gröbner walk out of `W2e` unless you specifically need a lex basis for a positive-dimensional system (and even there, elimination orders + Gianni–Trager–Zacharias / regular chains are cleaner).

### Q4. Matching Claimed Coordinates (§6.5)

* **Factor $m(t) = \prod m_k(t)$ over $\mathbb{Q}$ first (`W2a`), then compare characteristic polynomials:** **Strongly recommended.**
  * For each irreducible factor $m_k(t)$ of $m(t)$, compute $R_{k,v}(X) = \operatorname{pp}_X\bigl(\operatorname{res}_t(m_k(t), m'(t) X - Q_v(t))\bigr)$ (using your modular resultant) and take its square-free part — this is **exactly** the minimal polynomial of the $v$-th coordinate on the irreducible component $m_k$!
  * Comparing $m_c(X)$ directly against $\operatorname{sqfree}(R_{k,v}(X))$ eliminates all per-root `same_root` Horner evaluations over $\mathbb{Q}$ (which ate $50\text{--}71\%$ of verifier work on Katsura-5 and Cyclic-5 in Gate 0!). You only need one cheap interval evaluation of $Q_v(\tau)/m'(\tau)$ to match which root of $m_c$ corresponds to which root $\tau$ of $m_k$.

### Q5. Positive-Dimensional Systems That Are Not Triangular (§6.7)

* **Best decomposition for your parametric answer ("one polynomial in the free targets, the others linear in it") with least new machinery:**
  * **Gianni–Trager–Zacharias (1988) splitting ($I = (I : s^\infty) \cap (I + \langle s \rangle)$) combined with Lazard (1991) / Chen–Moreno Maza (2012) regular chains** is the cleanest fit and reuses your existing `W2c` multivariate factoring and modular Gröbner bases.
  * Find a maximal independent set $U$ of variables (from the grevlex leading monomials — **Kredel–Weispfenning 1988**), move to $\mathbb{Q}(U)[X \setminus U]$ (where the ideal is $0$-dimensional!), compute its **parametric RUR** (or lex/triangular basis), saturate by the leading coefficients $s(U)$ to obtain the generic branch $(I : s^\infty)$, and recursively solve $I + \langle s \rangle$ for the degenerate branches!
* **Cyclic-4 — exact answer and certification:**
  * Over $\mathbb{C}$ (and $\mathbb{R}$), the variety $V(\text{Cyclic-4})$ is the union of **two $1$-dimensional components** (parametrized by $x_1 = t \ne 0$):
    1. **Component 1:** $x_1 = t,\; x_2 = 1/t,\; x_3 = -t,\; x_4 = -1/t$ ($t \ne 0$), i.e., $\langle x_1 + x_3,\; x_2 + x_4,\; x_1 x_2 - 1 \rangle$;
    2. **Component 2:** $x_1 = t,\; x_2 = -1/t,\; x_3 = -t,\; x_4 = 1/t$ ($t \ne 0$), i.e., $\langle x_1 + x_3,\; x_2 + x_4,\; x_1 x_2 + 1 \rangle$.
    *(Check: for both branches, $e_1 = 0$, $e_2 = (x_1 + x_3)(x_2 + x_4) = 0$, $e_3 = x_1 x_3(x_2 + x_4) + x_2 x_4(x_1 + x_3) = 0$, $e_4 = (-t^2)(-1/t^2) - 1 = 0$.)*
  * **Certification:** Substitute each component's parametrization into the 4 Cyclic-4 equations (exact $0$ proves $V(C_1) \cup V(C_2) \subseteq V(I)$), and prove the reverse inclusion $I \subseteq \sqrt{C_1 \cap C_2}$ (or check that the product of the defining ideals' generators reduces to $0$ modulo $I$, i.e., $C_1 \cap C_2 = \sqrt{I}$ via Rabinowitsch/saturation).
* **Over $\mathbb{R}$:** Detecting empty real components on general positive-dimensional varieties via critical points (**Safey El Din–Schost 2003**) can **wait for `W3`** (where you already have `W2d` CAD). In `W2e`, handle obvious real-emptiness checks (e.g., a univariate polynomial in the free parameter with no real roots, or a sum of squares) and return a typed refusal/gap on genuinely hard real-empty positive-dimensional components until `W3`.

### Q6. Unread References (§11) — Which Ones Actually Matter

Of the 15 unread references in §11, **only three** are directly needed for `W2e`:
1. **J.-C. Faugère**, *"A new efficient algorithm for computing Gröbner bases (F4)"*, *J. Pure Appl. Algebra* 139(1–3):61–88, 1999 — essential for Q3's modular F4 engine.
2. **C. Traverso**, *"Gröbner trace algorithms"*, *Proc. ISSAC '88*, LNCS 358, pp. 125–138 — essential for Q3's learnt-trace replay across primes.
3. **S. Gao, F. Volny IV & M. Wang**, *"A new framework for computing Gröbner bases"*, *Math. Comp.* 85(297):449–465, 2016 — needed only if you adopt the cover criterion for Tier 3 certification.

You can safely skip the remaining 12 unread references for `W2e` (Arnold 2003 is covered by Idrees–Pfister–Steidel 2011; FGLM 1993 is superseded by Sparse FGLM 2017; Böhm et al. 2015, Pauer 1992, Winkler 1988, and Collart–Kalkbrener–Mall 1997 are not needed).

---

## 2. Superior Advanced Machinery for `Equation` (`W2e`–`W3`)

1. **Three-Tier Exact Dimension Certificate (Bézout $\to$ Homogenized $I^h_p$ $\to$ Cover Criterion):** Eliminates §6.2's affine-dimension soundness bug while keeping **zero** Gröbner bases over $\mathbb{Q}$ on all systems without roots at infinity (Katsura, Noon, Eco, Reimer, Chandra, etc.).
2. **`F4SAT` for Positive-Dimensional Saturation Without Rabinowitsch Variables:**
   * **Citation:** **J. Berthomieu, C. Eder & M. Safey El Din**, *"New efficient algorithms for computing Gröbner bases of saturation ideals (F4SAT) and colon ideals (Sparse-FGLM-colon)"*, 2023.
   * Computing $(I : s^\infty)$ via Rabinowitsch's trick ($I + \langle 1 - y s \rangle$) introduces a new variable and blows up degree; `F4SAT` divides out factors of $s$ during F4 reductions directly, making Gianni–Trager–Zacharias splitting orders of magnitude faster.
3. **Polynomial-Matrix HNF Change of Ordering (`ISSAC 2022`):**
   * **Citation:** **J. Berthomieu, V. Neiger & M. Safey El Din**, *"Faster change of order algorithm for Gröbner bases under shape and stability assumptions"*, *Proc. ISSAC 2022* (already read).
   * Directly accelerates the grevlex $\to$ RUR step mod $p$ on large $D$ ($D = 256\text{--}924$) when $M_t$ is less sparse.
4. **Block-Diagonal / Equidimensional Splitting Before RUR:**
   * Whenever a system has obvious linear equations (like Katsura's $x_0 + 2\sum x_i = 1$) or factorable polynomials (`W2c`), eliminate linear variables and split factorable equations *before* running F4—cutting $D$ and the number of variables exponentially at near-zero cost.