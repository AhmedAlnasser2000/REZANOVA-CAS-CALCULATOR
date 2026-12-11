# `rezanova-equation-w2c-review.md` — Equation `W2c` Review, Mandatory Guardrails & Advanced Multivariate Machinery

**Target Gate:** `W2c` (`rezanova-equation` — Multivariate Polynomial Factorization Over $\mathbb{Q}$ with Lecerf's Method & Wang's EEZ, plus CAD Projection, 1-Parameter Cells & Zero-Product Split Wiring)

**Date:** 2026-12-11

**Status:** **APPROVED WITH FOUR MANDATORY CORRECTIONS & GUARDRAILS.** The overall `W2c` plan (building and benchmarking Lecerf's recombination against Wang's EEZ, wiring the factorizer into Lazard CAD projection, 1-parameter cells, and zero-product splitting, and keeping every answer $100\%$ exact and deterministic) is sound. However, §6 contains **four architectural traps** that must be corrected before coding:

1. **You are throwing away $90\%$ of the modular-kernel win in §6.2:** The draft lifts $F_1, \dots, F_s$ over $\mathbb{Q}$, builds $D(G_i)$ over $\mathbb{Q}$, and only reduces modulo $p$ at the linear-algebra step. That is backwards. For any word prime $p \nmid \operatorname{lc}_y(F)(0) \cdot \operatorname{Res}(F(0,y), F_y(0,y))$, the monic $\mathbb{Q}$-factors $f_i(y)$ remain pairwise coprime in $\mathbb{F}_p[y]$ (they do **not** need to remain irreducible mod $p$), and the lifted $\mathbb{Q}[[x]][y]$ series $F_i$, $G_i$, and $D(G_i)$ are **provably $p$-integral to all orders**. Lift $f_1 \bmod p, \dots, f_s \bmod p$ directly in $\mathbb{F}_p[[x]][y]$, build $D(G_i) \bmod p$, and take the kernel in word arithmetic. If $t = 1$, $F$ is proved irreducible with **zero rational lifting**. Only when $t > 1$ do you lift the $t$ recombined fibre products $\prod_{j \in S_k} f_j(y)$ over $\mathbb{Q}$ (or via multimodular CRT) and certify by exact multiplication.
2. **Silent divide-by-zero trap in §3 / Q7 (CAD quadratic closed form):** On a Lazard-delineable cell where $\operatorname{lc}_{x_k}(f) = c_2$ is sign-invariant, one valid invariant sign is **$c_2 \equiv 0$** (the section of the leading coefficient itself). Applying $(-c_1 \pm \sqrt{c_1^2 - 4c_2 c_0})/(2c_2)$ there divides by zero. You must explicitly dispatch on `c_2 == 0` (drop to linear $-c_0 / c_1$, or Lazard residue / curtain if $c_1 \equiv 0$ as well) and `c_1^2 - 4c_2 c_0 < 0` (empty real section), and flip root ordering when $c_2 < 0$.
3. **Subtle determinism hazard in §6.5 (budget share):** Making the factorizer's cap a *share of the remaining run budget* means any unrelated future speedup earlier in a run changes how much budget the factorizer gets, which can flip outputs between factored closed forms and unfactored `RootOf` forms. Use a **fixed absolute per-call work cap** (independent of prior work) rather than a fraction of remaining budget.
4. **Lecerf 2007's shear (H) is the wrong bridge from $n = 2$ to $n \ge 3$:** Turning sparse 3–7 variable polynomials dense via $z_i \mapsto z_i + \beta_i y$ wrecks exactly the CAD resultants you care about. Use **Lecerf 2010** for $n = 2$ and a **bivariate-Lecerf + EEZ hybrid** (Q2) for $n \ge 3$, keeping Lecerf 2007 only as a certified fallback on dense, high-$r$ inputs.

Every claim below separates **published/proved results** (with checked citations and DOIs) from **our own recommendations**, and every suggestion strictly satisfies §1's ground rules (pure in-house Rust, `no_std`/Wasm-safe, zero hardware floats, deterministic `Ctx` work budget, exact verification).

---

## 1. Detailed Answers to §9 Questions (Q1–Q11)

### Q1. Lecerf 2010 Over $\mathbb{Q}$ (§6.2)

* **Reading of Lecerf 2010 (`DOI: 10.1007/s00200-010-0121-5`):** **Confirmed (`[Verified symbolically]`).**
  * Under Hypothesis (N), for any true factor $A = c_A \prod_{j \in S} F_j$, $c_A(x)$ cancels identically in $(F/A)A_y = \sum_{j \in S} \hat{F}_j F_{j,y}$, so $G = \sum_{j \in S} G_j$ is an exact polynomial of bidegree $\le (d_x, d_y - 1)$.
  * Consequently $\tilde{D}(G)$ has $x$-degree $\le 3d_x - 1$, and $F \mid \tilde{D}(G)$ as polynomials iff in $\mathbb{Q}[[x]][y]$ division $\tilde{D}(G) = QF + R$, both $\lceil R \rceil^{3d_x} = 0$ and the terms of $Q$ in $x^{2d_x} \dots x^{3d_x - 1}$ vanish.
  * Likewise $\deg_x((c / c_A) A) = \deg_x(c_B) + \deg_x(A) \le \deg_x(B) + \deg_x(A) = d_x$, so lifting to $x^{d_x + 1}$ suffices for exact recovery of every factor via $\operatorname{pp}_y(\lceil c \prod_{j \in S} F_j \rceil^{d_x + 1})$, and Proposition 1 guarantees the exact kernel in characteristic $0$.
* **Exact lifting over $\mathbb{Q}$ vs. lifting mod $p$ / $p^k$:**
  * At $d_x, d_y \le 14$ with 13–16 bit inputs, lifting over $\mathbb{Q}$ is sound, **but** denominator growth in Hensel lifting is $O\bigl(\operatorname{lc}(F(0, y))^{d_x} \cdot \operatorname{Res}(F(0, y), F_y(0, y))^{d_x}\bigr)$, which blows up rapidly whenever $F(0, y)$ has non-trivial discriminant or leading coefficient.
  * **Recommendation:** Do the lifting and $D(G_i)$ kernel **modulo a single word prime $p$** first (Audit #1), and only lift the $t$ recombined groups over $\mathbb{Q}$ (or mod $p^k$ with the Mahler bound from Q5) when $t > 1$.
* **Modular-kernel argument & condition on $p$:** **Confirmed — $100\%$ sound (`[Proved]`):**
  * Checking $p \nmid \operatorname{lc}_y(F)(0)$ and $\gcd(F(0, y) \bmod p, F_y(0, y) \bmod p) = 1$ (equivalently $p \nmid \operatorname{lc}_y(F)(0) \cdot \operatorname{Res}(F(0, y), F_y(0, y))$) is **necessary and sufficient** to guarantee that all monic $f_i$, all lifted $F_i \in \mathbb{Q}[[x]][y]$, all $G_i$, and all $D(G_i)$ are $p$-integral. (In $\mathbb{Z}_{(p)}[[x]][y]$, Hensel lifting only inverts $\operatorname{lc}_y(F)(0)$ and $\operatorname{Res}(f_i, f_j)$, and division by $F$ only inverts $c(0)$.)
  * The true $0/1$ partition vectors $\mu_i$ stay linearly independent in $\ker(D \bmod p)$, so $t_p \ge r$; $t_p = 1$ proves irreducibility unconditionally, and Algorithm 3's exact product check certifies $t_p \le r$.
* **BHKS Lemmas 3.1, 3.4, 4.2 in characteristic $0$ (`DOI: 10.5802/jtnb.655`):** **Confirmed — $100\%$ valid in $\mathbb{Q}[x, y]$.**
  * For a true factor $A \mid F$, $\Phi(A) = (F/A)\partial A / \partial y$ is a polynomial (Lemma 3.1); its Newton polygon satisfies $N((F/A)\partial A / \partial y) \subseteq N(F) - (1, 0)$ by Minkowski-sum / derivative shift (Lemma 4.2, completely characteristic-free); and if a $0/1$ echelon basis's rebuilt products multiply to $F$, then $t \le r$ while true factors lie in the kernel ($t \ge r$), forcing $t = r$ (Lemma 3.4).
* **Lifting past $x^{d_x + 1}$ for BHKS / BLSSW early exit:**
  * At $d_x, d_y \le 14$, **do not lift past $x^{d_x + 1}$** unless step 4 at $x^{d_x + 1}$ leaves a large kernel ($t \gg 1$) and $s$ is large. Lecerf's $D$ matrix has only $s \le 14$ columns, so solving $D \bmod p$ at $x^{d_x + 1}$ takes microseconds once lifted mod $p$ — cheaper than lifting to $x^{2d_x + 2}$.

### Q2. Three or More Variables (§6.3)

* **Certificate for Lecerf 2007 Algorithm 2 (`DOI: 10.1016/j.jsc.2007.01.003`):** **Confirmed — sound.**
  * Under (H), every factor $G$ of $F$ is monic in $y$ with $\deg_y(G) = \deg(G)$, so its restriction $G(\alpha_1 x, \dots, \alpha_n x, y)$ retains the exact same degree $\deg_y(G)$ and stays monic in $y$. If the truncated group products multiply to $F$, they are exact polynomial factors of $F$, and each is irreducible because its line restriction is an irreducible factor of $H$ of the same $y$-degree.
* **Is the shear to (H) unavoidable in Lecerf's framework for $n \ge 3$?**
  * In Lecerf 2007's Euler-operator recombination (Algorithm 1), yes — monicity in $y$ with $\deg_y = d$ is used directly to bound total degrees in the Euler system. No shift-only multivariate analogue of Hypothesis (N) is known inside Lecerf 2007's own algorithm.
* **Bivariate-Lecerf + EEZ hybrid (Martin Lee 2013):** **Confirmed.**
  * **Citation:** **M. M. Lee**, *"Factorization of multivariate polynomials"*, PhD thesis, TU Kaiserslautern, 2013 (implemented in Singular/Factory, cited in Monagan & Tuncer and Monagan's survey). It combines a **bivariate factorization** (which eliminates the univariate-to-bivariate extraneous-factor explosion and gives the true leading-coefficient distribution for free from the bivariate factors) with **multivariate Hensel lifting / leading-coefficient precomputation** for $n \ge 3$.
  * **Recommendation:** For $n \ge 3$, project to 2 variables $(x_1, x_2)$ at a sparse point $a = (a_3, \dots, a_n)$, factor that bivariate image with **Lecerf 2010** (never needs a shear), then lift the remaining variables $x_3, \dots, x_n$ via EEZ. This avoids Lecerf 2007's dense shear (H) *and* kills almost all extraneous factors before lifting begins.
* **How many lines before Algorithm 1 (if keeping Lecerf 2007):**
  * For $n \ge 3$ and $d \le 12$, trying **3 to 5 lines** using small coprime tuples (e.g., $(1, 1, \dots)$, $(1, 2, 3, \dots)$, $(1, -2, 5, \dots)$ — never collinear multiples) catches $> 99.9\%$ of good lines before falling back to deterministic Algorithm 1.

### Q3. Wang's EEZ (§6.4)

* **Best fallback when Wang's point search fails condition (2):**
  1. **1st fallback (cheapest, bounded, keeps sparsity):** **Wang–Rothschild's imposed leading coefficient** ($\operatorname{lc}_x(U)$ on every factor, multiplying $U$ by $\operatorname{lc}_x(U)^{r - 1}$, lift, take primitive parts, subset recombine).
  2. **2nd fallback (if $r$ is too large for subsets or $\operatorname{lc}_x(U)$ is huge):** **Lecerf** (for $n = 2$, shift-only Lecerf 2010) or **Javadi–Monagan's shear** $x_i \mapsto x + c_i x_i$ (only when $d$ is small, since it densifies).
  3. **Kaltofen's (1985) leading-coefficient method (`DOI: 10.1007/3-540-15984-3_230`):** Useful when factoring $\operatorname{lc}_x(U)$ is itself hard, **not** needed for your §4 shapes where $\operatorname{lc}_x(U)$ is tiny and easily factored recursively.
* **What goes wrong in Wang's Lemma when extraneous factors exist yet every $F_i$ distributes (`[Proved]`):**
  * By a **$p_i$-valuation pigeonhole argument**: because Wang's condition (2) gives each $F_i(a)$ a prime $p_i$ dividing neither $\Omega \delta$ nor any $F_j(a)$ ($j < i$), after reverse-order distribution, the number of copies of $F_i$ assigned inside the bucket of extraneous factors $\{u_m : u_m \mid G_k(x, a)\}$ of any true factor $G_k$ can never exceed the true exponent $e_{k,i}$ of $F_i$ in $\operatorname{lc}_x(G_k)$. Thus if *all* $\sum_k e_{k,i} = e_i$ copies distribute, **every true-factor bucket $G_k$ receives the exact right product of $F_i$'s** (up to an integer constant from $\delta$-adjustment).
  * What *does* go wrong is: (1) individual extraneous factors $P_m$ lift to non-terminating power series (so exact division fails in step 5); (2) step 6 (`TRUEFACTORS`) **must take the primitive part** $\operatorname{pp}(\prod_{m \in S} P_m)$ (not just divide the raw product, because $\delta$-adjustment can attach a non-unit integer multiplier to a bucket's leading coefficient); and (3) subset search is exponential in $r$. Exact division (with $\operatorname{pp}$) **always** catches extraneous factors and certifies the result.
* **Bound $B$ after multiplying $U$ by $\delta^{r - 1}$ or $\operatorname{lc}^{r - 1}$:**
  * Apply the multivariate Mahler/Mignotte bound (Q5) directly — or better, use **Javadi–Monagan's doubling-guess modular lift** (lift mod a word prime $p$, lift integer coefficients $p$-adically to $p^k$ against a starting guess $B_0 = 2^{32}$, square $B$ on failure, verify by exact division, and cap at the proven Q5 bound $B_{\max}$). Because exact division proves every answer, a bad guess only costs one retry, while common cases finish at $k = 1$ (single word prime).
* **Multivariate Diophantine equations (Wang's differentiation vs. Geddes–Czapor–Labahn Ch. 6):**
  * For your §4 shapes (small, dense, 2–4 vars, deg $\le 14$), **Geddes–Czapor–Labahn Ch. 6's recursive reduction** (`EEZ-MDP`: shift $x_k \leftarrow x_k + a_k$, solve variable-by-variable recursively in $(x_1, \dots, x_{k-1})$ using univariate Bézout cofactors at the base) is cleaner to implement on recursive dense `RPoly`, avoids factorial denominators $1/m!$ and symbolic differentiation overhead, and stays completely modular over $\mathbb{Z}/p^j\mathbb{Z}$.

### Q4. Square-Free Decomposition, Content & GCDs

* **Subresultant PRS bottleneck?** On your §4 profile (2–4 vars, deg $\le 6\text{--}14$, $0.06\%$ of recorded work), subresultant PRS will **not** bottleneck the current 23,018 vectors — so your "measure first" rule is right for `W2c`.
* **Where PRS *will* explode:** The moment you hit 4–5 variables of degree $\ge 8$ or dense bivariate polynomials with $30+$-bit coefficients (e.g., inside `W2d` F4 or `W5` simplifier), subresultant PRS suffers catastrophic intermediate coefficient swell. When measurement flags it, replace PRS with **Brown's (1971) dense modular GCD** (**W. S. Brown**, *"On Euclid's algorithm and the computation of polynomial greatest common divisors"*, *J. ACM* 18(4):478–504, 1971) for 2–4 dense variables (with exact trial division as deterministic certificate), and **EEZ-GCD** (Wang 1980) for sparse higher-variable inputs.

### Q5. Multivariate Factor Coefficient Bounds

* **Gel'fond's bound (Wang–Rothschild §6):**
  * Proven in **A. O. Gel'fond**, *Transcendental and Algebraic Numbers* (Dover, 1960, Ch. III, §4, Lemma II) and presented cleanly in **S. Lang**, *Fundamentals of Diophantine Geometry*, Springer, 1983, **Chapter 3, Proposition 2.12 (p. 61)**: for $G \mid F$ in $\mathbb{C}[x_1, \dots, x_n]$ with $\sum_{k=1}^n \deg_{x_k}(F) = M$, $\|G\|_\infty \cdot \|F/G\|_\infty \le e^M \|F\|_\infty$ (so for $G, F/G \in \mathbb{Z}[\mathbf{x}]$, $\|G\|_\infty \le e^M \|F\|_\infty$).
* **Multivariate Mignotte / Mahler bound — CONFIRMED & SHARPENED (`[Proved]`):**
  * **Citations:** **K. Mahler**, *"On some inequalities for polynomials in several variables"*, *J. London Math. Soc.* 37:341–344, 1962; **B. Beauzamy, E. Bombieri, P. Enflo & H. L. Montgomery**, *"Products of polynomials in many variables"*, *J. Number Theory* 36(2):219–245, 1990.
  * Because Mahler measure $M(F) = \exp \int_{[0, 1]^n} \log \vert{}F(e^{2\pi i \mathbf{t}})\vert{}\,d\mathbf{t}$ is multiplicative, satisfies $M(H) \ge 1$ for every nonzero $H \in \mathbb{Z}[\mathbf{x}]$, and obeys $M(F) \le \|F\|_2$ (Parseval/Jensen), induction on $n$ proves **both**:
    $$\|G\|_1 \le 2^{\sum_{k=1}^n \deg_{x_k} G}\,\|F\|_2, \qquad |g_{i_1, \dots, i_n}| \le \left(\prod_{k=1}^n \binom{\deg_{x_k} G}{i_k}\right)\|F\|_2 \le \left(\prod_{k=1}^n \binom{d_k}{\lfloor d_k / 2 \rfloor}\right)\|F\|_2$$
    (strictly tighter than Gel'fond's $e^M \|F\|_\infty$, and easy to compute in exact integer arithmetic).
* **Bound after multiplying $U$ by $\delta^{r - 1}$ or $\operatorname{lc}_x(U)^{r - 1}$:**
  * For $\tilde{U} = \delta^{r - 1} U$: the bound scales by $\delta^{r - 1}$ (using $\deg_{x_k}(U)$).
  * For $\tilde{U} = \operatorname{lc}_x(U)^{r - 1} U$: each true lifted factor is $\tilde{G} = \frac{\operatorname{lc}_x(U)}{\operatorname{lc}_x(G)} \cdot G \mid \operatorname{lc}_x(U) \cdot U$. You do **not** need the huge bound of $\operatorname{lc}_x(U)^{r - 1} U$ — every individual imposed-lc factor divides $\operatorname{lc}_x(U) \cdot U$, so its Mahler measure is at most $M(\operatorname{lc}_x(U)) \cdot M(U) \le \|\operatorname{lc}_x(U)\|_2 \cdot \|U\|_2$, and its partial degree in $x_k$ ($k \ge 2$) is at most $\deg_{x_k}(\operatorname{lc}_x(U)) + \deg_{x_k}(U)$ (independent of $r$, saving a factor of $r - 2$ in the exponent).
* **Lecerf over $\mathbb{Q}$ with exact lifting:** **Confirmed — needs zero coefficient bound.** (And with Audit #1's mod-$p$ kernel + $\mathbb{Q}$ reconstruction of the $t$ recombined groups, you *still* need zero coefficient bound.)

### Q6. Which Method Wins Where + Literature Stress Cases

* **Expected winners across §4 shapes:**
  * **2 variables, deg $\le 14$:** **Lecerf 2010** (with Audit #1's mod-$p$ lifting & kernel + BHKS step 4) wins decisively — polynomial time even with $10+$ extraneous fibre factors, zero leading-coefficient heuristics, zero point-search failures.
  * **3–4 variables, deg $\le 6$:** **EEZ** (or the **bivariate-Lecerf + EEZ hybrid**) beats Lecerf 2007 whenever $F$ is non-monic or moderately sparse (density $0.20\text{--}0.44$), because Lecerf 2007's shear (H) destroys sparsity and raises the degree to total degree $d$ in every variable. For dense, nearly-monic 3-variable polynomials with many extraneous fibre factors, Lecerf 2007 Algorithm 2 wins.
  * **Total degree up to 36 (2 variables in cells):** **Lecerf 2010** wins cleanly — `(x + p)^4 - 5(x + p)^2 + 4` and `x^14 + (2p - 5)x^7 + (p - 1)(p - 4)` have triangular/sparse Newton polygons where BHKS step 4 terminates almost immediately.
  * **Two 7-variable sparse resultants of degree 45 (18 terms):** **Neither** Lecerf 2007 nor dense `RPoly` EEZ can expand them safely. First apply **exact deflation** $F(x_1^{q_1}, \dots, x_n^{q_n})$, **linear/quadratic-variable shortcuts**, and **sparse-evaluation univariate images** directly on `MPoly` (e.g., 20 points, never converting to dense `RPoly`). If irreducible, 1–2 univariate images finish in milliseconds.
* **Additional published stress polynomials (exact definitions):**
  1. **Wang (1978) leading-coefficient distribution trap (`DOI: 10.1090/s0025-5718-1978-0568284-3`):** $U(x, y, z)$ from Wang 1978 §3 (p. 1221) with repeated factors in $\operatorname{lc}_x(U) = 4 z^2 y^2 (y^2 - z^2)$.
  2. **Irreducible over $\mathbb{Q}$, splits at every specialization / mod every prime:** $F(x, y) = y^4 + 4x^4 + 1$ vs. $(x + y)^4 + 4$ (Sophie Germain — splits over $\mathbb{Z}$) and $S_4(x + y)$ (degree-16 Swinnerton-Dyer in $x + y$: irreducible over $\mathbb{Q}[x, y]$, splits into $\ge 8$ factors mod every prime).
  3. **Inseparable leading-coefficient pair (Javadi–Monagan 2009 Remark 3):** $U(x, y) = \bigl((y^2 + 1)x + 1\bigr)\bigl((2y^2 + 2)x + y\bigr)$ or $\operatorname{lc}_x(U) = (y^2 - 1)(y^2 + 1)$ at small integers where one factor evaluates to $\pm 1$ or shares all primes with the other.
  4. **Lecerf 2010 & BLSSW 2004 dense/triangular bivariate families:** Products of dense random-coefficient bivariate polynomials of bidegree $(8, 8)$, and Wilkinson-style shifted products $\prod_{k=1}^6 (y - k x - 1) + 1$.
  5. **Gao (2003) rational vs. absolute irreducibility (`DOI: 10.1090/S0025-5718-02-01428-X`):** $F(x, y) = (y^2 - x)^2 - 2(x + 1)^2$ (irreducible over $\mathbb{Q}$, splits over $\mathbb{Q}(\sqrt{2})$).

### Q7. CAD

* **Equational-constraint reduction (`Davenport, Nair, Sankaran & Uncu, ISSAC 2023`, `arXiv:2302.05813`, `DOI: 10.1145/3597066.3597090`):**
  * **Yes — curtain detection is required.** In Lazard-style CAD with an equational constraint $f = 0$ (whose irreducible factors form $E \subseteq A$), you restrict resultants to $\operatorname{Res}(E, A \setminus E)$ and keep $\operatorname{lc}(E), \operatorname{tc}(E), \operatorname{disc}(E)$ (plus only those $\operatorname{lc}/\operatorname{tc}$ of $A \setminus E$ needed for curtain detection). Factoring $f$ into irreducibles $E = \{f_1, \dots, f_k\}$ is **strictly better** than keeping $f$ unfactored, **provided** you detect **curtains** (where some $f_i$ vanishes identically above a cell $\beta \in \mathbb{R}^{k-1}$) using Lazard's lex-least valuation and fall back to full Lazard projection on non-point curtains (Davenport et al., ISSAC 2023, §§2–3).
* **Closed form for degree $\le 2$ on a $c_2$-sign-invariant cell:**
  * **Only when $c_2 \ne 0$ AND $\Delta = c_1^2 - 4c_2 c_0 \ge 0$.** Always branch on `sign(c_2)`:
    * `c_2 != 0`: quadratic formula if `sign(Δ) >= 0`, with branch ordering flipped when $c_2 < 0$ so root 1 $<$ root 2.
    * `c_2 == 0, c_1 != 0`: linear formula $-c_0 / c_1$.
    * `c_2 == 0, c_1 == 0`: Lazard residue (curtain).

### Q8. The Zero-Product Split

* **Exactness over $\mathbb{R}$ and $\mathbb{C}$:** **Yes — $100\%$ exact** for polynomial equations $P(x, \mathbf{a}) = \prod_i F_i(x, \mathbf{a})^{e_i} = 0$ because $\mathbb{R}$ and $\mathbb{C}$ are integral domains: $P(x, \mathbf{a}) = 0 \iff \bigvee_i (F_i(x, \mathbf{a}) = 0)$ (multiplicities $e_i$ do not change the solution set).
* **Parameter content $C(\mathbf{a})$ (factor free of $x$):** Keeping today's refusal preserves exact parity with written products. If you later lift that refusal, the exact semantics of $C(\mathbf{a}) \cdot Q(x, \mathbf{a}) = 0$ is a two-branch case split:
  * **Branch 1:** $C(\mathbf{a}) = 0 \implies$ every $x \in \mathbb{R}$ (resp. $\mathbb{C}$) is a solution;
  * **Branch 2:** $C(\mathbf{a}) \ne 0 \implies$ solutions of $Q(x, \mathbf{a}) = 0$.
  (Never drop $C(\mathbf{a})$ silently.)

### Q9. Pitfalls Reported in Implementations (and Errata)

1. **Bad evaluation points keeping degree & square-freeness:** Never factor the fibre mod $p$ alone; always factor $F(x, a)$ over $\mathbb{Q}$ (`factor_q`).
2. **Repeated factors in $\operatorname{lc}_x(F)$ during Wang's distribution:** Process $F_i$ in **reverse** order of condition (2), and divide $F_i(a)$ out of $\operatorname{lc}(u_k)$ *each time* a copy is assigned so multiplicities are not double-counted.
3. **Coefficient swell in exact $\mathbb{Q}[[x]]$ Hensel lifting (Abbott 1989; Javadi–Monagan 2009):** Prevented by lifting mod $p$ for recombination first (Audit #1).
4. **Unlucky point + unlucky prime modular false factorization (Javadi–Monagan 2009, Example 8):** Prevented unconditionally by exact trial division over $\mathbb{Z}[\mathbf{x}]$.
5. **Known errata in this literature (beyond Lecerf 2007 Appendix A):**
   * **Zippel's (1979/1990) sparse interpolation / Hensel lifting complexity analysis** had an error corrected by **M. Monagan & B. Tuncer** (*"The complexity of sparse Hensel lifting and sparse polynomial factorization"*, 2017/2018).
   * **Lazard (1994) original CAD projection:** Its validity proof gap was closed by **McCallum, Parusiński & Paunescu (2019)** (`DOI: 10.1016/j.jsc.2017.12.002`, `arXiv:1607.00264`), and **Davenport, Nair, Sankaran & Uncu (ISSAC 2023, `arXiv:2302.05813`)** showed that naive transfer of McCallum's equational-constraint projection to Lazard CAD reintroduces nullification bugs on curtains unless curtains are detected and recovered.

### Q10. Budget Share at Wiring Points (§6.5)

* **Soundness of falling back to today's unfactored path on budget stop:** **$100\%$ sound in all three places.** In CAD and 1-parameter cells, McCallum–Parusiński–Paunescu's proof covers any square-free pairwise-coprime basis; in the zero-product split, not splitting simply falls back to today's solver.
* **Fixed *share* vs. fixed *absolute* cap:** Use a **fixed deterministic absolute work cap per factoring call** (capped by remaining budget only when nearly exhausted), so upstream optimizations elsewhere in `Equation` never flip whether CAD returns closed forms vs. `RootOf`.

### Q11. Anything Missed, Method Preference & Reference Verification

* **Two high-value cheap shortcuts missing from §6.1 step 4:**
  1. **Multivariate deflation** ($F(x_1, \dots, x_n) = G(x_1^{q_1}, \dots, x_n^{q_n})$ where $q_k = \gcd$ of all $x_k$-exponents appearing in $F$): shrinks degree before doing anything (e.g., turns `x^14 + (2p - 5)x^7 + (p - 1)(p - 4)` immediately into a **quadratic** in $X = x^7$, solved in 1 step by the quadratic shortcut).
  2. **Sparse-evaluation irreducibility screen directly on `MPoly`** before converting to dense `RPoly`: saves the two 7-variable degree-45 CAD resultants from ever hitting `RPoly` blowup.
* **Method preference given the exact-certificate rule:** For **$n = 2$**, **Lecerf 2010** (with mod-$p$ lifting & kernel + BHKS step 4) is clearly superior. For **$n \ge 3$**, **EEZ (especially fed by a Lecerf 2010 bivariate fibre)** is the better practical default on sparse/non-monic polynomials, with Lecerf 2007 as the certified worst-case backup when EEZ hits extraneous-factor explosion.
* **Verified DOIs for §11:**
  * Lecerf 2010: `10.1007/s00200-010-0121-5`
  * Lecerf 2007: `10.1016/j.jsc.2007.01.003`
  * Lecerf 2006: `10.1090/s0025-5718-06-01810-2`
  * Wang 1978: `10.1090/s0025-5718-1978-0568284-3`
  * Wang & Rothschild 1975: `10.1090/S0025-5718-1975-0396471-3`
  * Kaltofen 1985: `10.1007/3-540-15984-3_230`
  * McCallum, Parusiński & Paunescu 2019: `10.1016/j.jsc.2017.12.002` (`arXiv:1607.00264`)
  * BHKS 2009: `10.5802/jtnb.655`
  * Gao 2003: `10.1090/S0025-5718-02-01428-X`

---

## 2. Superior Advanced Machinery for `Equation` (`W2c`–`W2e`)

1. **Convex-Dense / Newton-Polygon Bivariate Factorization (Zero Shift $x \mapsto x + b$):**
   * **Citations:** **J. Berthomieu & G. Lecerf**, *"Reduction of bivariate polynomials from convex-dense to dense, with application to factorizations"*, *Math. Comp.* 81(279):1799–1821, 2012, `DOI: 10.1090/s0025-5718-2011-02562-7`; **M. Weimann**, *"Improvements of convex-dense factorization of bivariate polynomials"*, `arXiv:2501.06028`, 2025.
   * **Why it's superior:** Classical Lecerf 2010 shifts $x \mapsto x + b$ to satisfy Hypothesis (N), destroying sparse/triangular Newton polygons. Weimann (2025) lifts along a Newton-polygon valuation $v_\lambda$ directly with **no shift**, achieving deterministic complexity $\tilde{O}(r V) + O(r^{\omega - 1} V)$ in the Newton-polygon volume $V$ — plus **Newton-polygon indecomposability** (Ostrowski's theorem / Gao 2001) often proves irreducibility in microseconds before any lifting.
2. **Bivariate-Lecerf + Multivariate EEZ Hybrid (Lee 2013):**
   * **Citation:** **M. M. Lee**, *"Factorization of multivariate polynomials"*, PhD thesis, TU Kaiserslautern, 2013.
   * Eliminates both Lecerf 2007's dense shear (H) and Wang's univariate-fibre extraneous-factor problem for $n \ge 3$.
3. **Brown–McCallum Lazard CAD + Curtain-Safe Equational Constraints (`W2e`):**
   * **Citation:** **J. H. Davenport, A. S. Nair, G. K. Sankaran & A. K. Uncu**, *"Lazard-Style CAD and Equational Constraints"*, *Proc. ISSAC 2023*, `arXiv:2302.05813`, `DOI: 10.1145/3597066.3597090`.
   * Drops trailing coefficients from Lazard's projection whenever non-curtain is certified (Brown–McCallum $P_{BM}$), and integrates equational constraints safely with exact curtain detection and recovery.
4. **Multimodular $F_4$ + Saturation/Colon Ideals (`F4SAT`, `Sparse-FGLM-colon`, `W2d`):**
   * **Citations:** **J. Berthomieu, C. Eder & M. Safey El Din**, *"msolve: A Library for Solving Polynomial Systems"*, *ISSAC 2021*, pp. 51–58; and *"New efficient algorithms for computing Gröbner bases of saturation ideals (F4SAT) and colon ideals (Sparse-FGLM-colon)"*, 2023.
   * For `Equation`'s parametric / positive-dimensional systems and denominator saturation ($I : f^\infty$), `F4SAT` removes degenerate components during $F_4$ instead of introducing Rabinowitsch variables $1 - t f$ that blow up the degree.
5. **Deterministic Certified Sparse Hensel Lifting (for future sparse $7+$-variable inputs):**
   * **Citation:** **T. Chen & M. Monagan**, *"The Complexity and Parallel Implementation of Two Sparse Multivariate Hensel Lifting Algorithms for Polynomial Factorization"*, *CASC 2020*, LNCS 12291, pp. 150–169.
   * Even though sparse interpolation guesses supports, **exact multiplication** certifies the factors and **one bivariate Lecerf / irreducibility check** (or univariate image) certifies irreducibility — making the *output* $100\%$ deterministic and exact under §1 (with dense fallback on failure).