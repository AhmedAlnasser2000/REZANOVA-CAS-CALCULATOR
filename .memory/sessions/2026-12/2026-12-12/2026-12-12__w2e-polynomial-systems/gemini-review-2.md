# Austere Review & Advanced Machinery Handoff: W2e Part 2 (Polynomial Systems, Positive Dimension, and Remaining Walls)

**Austere verdict:** Steps 1–3 are a major win (clearing all 22 Gate-0 stops), **but the remaining walls and Step 4 design contain four concrete bugs/traps and three massive self-inflicted bottlenecks**:

1. **Critical soundness & completeness bug in §6.4 (Split certificate):** The verifier checks $I \subseteq J$ and $h^k g \in I$, **but never checks $R$ against $I$ or $h$**—allowing a buggy producer to forge $R = \langle 1 \rangle$ (breaking completeness) or $R = \langle 0 \rangle$ (breaking soundness).
2. **Design break in §6.2 (Blowup / jumping fiber dimension) + factual error in §6.2's own example:** Solving $J$ on all of $V(J)$ instead of the quasi-affine piece $V(J) \setminus V(h)$ hits degenerate fibers where a dependent target becomes *free*, breaking back-substitution "in terms of $U$ alone" (verified counterexample below). Also, the lex basis of $\langle xz - y, y^2 - z \rangle$ is $\{xz - y, y^2 - z\}$, not $\{xy - 1, xz - y, y^2 - z\}$ (which is the saturation $J = I : z^\infty$, dropping the $x$-axis $R = \langle y, z \rangle$).
3. **Self-inflicted bottlenecks in §7.1 and §7.2:** Running a Sturm cross-check on top of Descartes, factoring $f$ via van Hoeij before isolating, isolating all eliminants over $\mathbb{C}$ just to match real RUR coordinates (89% of Bacillus, 51% of Chandra-7), and running separate Krylov/Berlekamp–Massey loops per variable for eliminants are all unnecessary work.
4. **Weak link in verification (§4 & §6.4):** Checking a parametric case tree only by specializing at one sample point per case is **not** an exact proof of parametric identity.

Every claim below is marked **[Proven in source]**, **[Checked by me]**, or **[My opinion]**.

---

## Q1. The Decomposition (§6.1)

* **Soundness & completeness over $\mathbb{C}$ and $\mathbb{R}$:** **Yes** for the set-theoretic decomposition $V(I) = V(J) \cup V(R)$ (**[Proven in source]**: Gianni–Trager–Zacharias, *J. Symbolic Comput.* 6, 1988, Prop. 3.7 & §8; **[Checked by me]**), because for *any* $h \in \mathbb{Q}[X]$, $I \subseteq J \subseteq I : h^\infty$ and $R = I + \langle h \rangle$ imply $V(J) \cup V(R) \subseteq V(I)$ (soundness) and, for any $x \in V(I)$ (real or complex), either $h(x) = 0 \implies x \in V(R)$ or $h(x) \neq 0 \implies g(x) = 0\ \forall g \in J \implies x \in V(J)$ (completeness).
* **Termination & hidden components:** **Unconditionally terminates and reaches every hidden component** (**[Proven in source]**: Gianni–Trager–Zacharias 1988, §8; Kredel–Weispfenning, *J. Symbolic Comput.* 6, 1988, Theorem 2.1 & Example 2.7; **[Checked by me]**).
  * *Termination proof:* Because $U$ is an independent set ($I \cap \mathbb{Q}[U] = \{0\}$) and $h \in \mathbb{Q}[U] \setminus \{0\}$ is non-constant, $h^k \notin I$ for all $k \ge 1$, so $h \notin \sqrt{I}$ and $I \subsetneq I + \langle h \rangle = R$ is a strictly ascending chain in Noetherian $\mathbb{Q}[X]$ (note: $\dim R$ can equal $\dim I$ when another component of the same dimension has $U$ dependent, e.g. $\langle x, y \rangle \cap \langle y, z \rangle$, so termination rests on ACC, not strict dimension drop).
  * *Hidden components:* If $I$ has any associated prime $\mathfrak{p}$ with $\mathfrak{p} \cap \mathbb{Q}[U] \neq \{0\}$ (including every component of dimension $< |U|$), then $I \subsetneq I \cdot \mathbb{Q}(U)[X \setminus U] \cap \mathbb{Q}[X]$, which forces $h$ to be non-constant and forces $\mathfrak{p} \supseteq I + \langle h \rangle = R$.
* **Counterexample to choosing $U$ by "latest targets first":** **[Checked by me]** Take the smooth prime **twisted cubic** $I = \langle y - x^2, z - x^3 \rangle \subset \mathbb{Q}[x, y, z]$ with target order $x, y, z$:
  * **Latest targets first ($U = \{z\}$):** Lex GB ($x > y > z$) is $\{x^2 - y,\ xy - z,\ xz - y^2,\ y^3 - z^2\}$. Leading coefficients in $\mathbb{Q}[z]$ give $h = z$. Since $I$ is prime, saturation does wasted work returning $J = I : z^\infty = I$, the rest $R = \langle x^2 - y, xy, y^2, z \rangle$ spawns a redundant point $(0, 0, 0)$, and §6.2 faces a **3-equation group** $\{x^2 - y, xy - z, xz - y^2\}$ in $x$ plus cube roots $y = z^{2/3}$.
  * **Choosing $U = \{x\}$:** Lex GB ($y > z > x$) is simply $\{y - x^2,\ z - x^3\}$ with $h = 1$, zero splits, zero saturation, zero radicals, linear in every dependent variable.
  * **Better deterministic rule ([My opinion]):** Among maximal independent sets $U$ of size $\dim I$, score each candidate cheaply from the input equations (or grevlex GB) by preferring $U$ whose complement $X \setminus U$ minimizes $\sum_{v \in X \setminus U} \max_{f \in F} \deg_v(f)$ (especially keeping any variable that appears *linearly* out of $U$ and in $X \setminus U$), breaking ties by latest targets first.
* **Saturation alternatives:** Introducing a Rabinowitsch variable $t$ with $1 - t h$ in a block order is easy to code, **but** blows up rapidly when $\deg(h)$ is moderate (**[My opinion]**). Better exact alternatives:
  1. **Factor $h = \prod h_j$** (using W2c multivariate factoring) and saturate iteratively $J = ((I : h_1^\infty) : h_2^\infty)\cdots$, using **Bayer's trick** (homogenize with $h_j$ or divide out factors of $h_j$ in grevlex with $h_j$ last) whenever $h_j$ is a single variable (like $d$ in Cyclic-4).
  2. **F4SAT** (**[Proven in source]**: J. Berthomieu, C. Eder, M. Safey El Din, *"New efficient algorithms for computing Gröbner bases of saturation ideals (F4SAT) and colon ideals (Sparse-FGLM-colon)"*, arXiv:2202.13387v2, 2023, §3): discovers $I : h^\infty$ elements on the fly inside the $n$-variable reduction loop without introducing $t$ at all. *Needs:* dividing out powers of $h$ during reductions (easy in GVW/F4 code). *Verification:* identical to Q4's split certificate.
  3. **Direct contraction over $\mathbb{Q}(U)$ / Shimoyama–Yokoyama (*J. Symbolic Comput.* 22, 1996, pp. 247–277):** Useful mainly for full primary decomposition; for "stop once writable" (Decision 87), factored iterated saturation + F4SAT is much simpler.

---

## Q2. Better Machinery for Positive Dimension

**Austere verdict ([My opinion]):** Do **not** replace §6 with full Regular Chains or full Thomas decomposition right now—**keep GTZ splitting as the outer skeleton**, switch pieces from closed $V(J)$ to **disjoint quasi-affine pieces $V(J) \setminus V(h)$** (see Q3), and adopt **Kapur–Sun–Wang Comprehensive Gröbner Systems (CGS)** (or subresultant parametric GCD) *inside* the dependent-variable gate.

| Family | Strengths for REZANOVA's rules | What is lacking (§11) | Independent verifier |
| --- | --- | --- | --- |
| **GTZ + quasi-affine $V(J) \setminus V(h)$ (upgraded §6)** | Reuses 100% of certified lex/block GVW engine | Only parametric GCD / CGS for multi-equation $x_v$-groups (Q3) | Direct ideal membership + Q4 fixed split certificate |
| **Lazard–Wu Regular Chains** (Lazard 1991; Chen–Moreno Maza, JSC 47, 2012) | Factorization-free; clean triangular output; pairs with RSAS over $\mathbb{R}$ | Regular GCD & `Intersect` modulo triangular towers (Aubry–Lazard–Moreno Maza, JSC 28, 1999; Kalkbrener, JSC 15, 1993) | Harder: must certify $V(I) = \bigcup W(T_i)$ via pseudo-remainders + iterated resultants $\operatorname{res}(h_T, T) \neq 0$ (Chen et al., CASC 2007, Theorem 1) or Gröbner saturation |
| **Thomas Decomposition** (Bächler et al., arXiv:1108.0817, 2011) | Output is **disjoint simple systems** (native inequations, square-free, non-vanishing initials)—exact match for case trees | Subresultant PRS splitting + simple-system maintenance | Soundness: pseudo-reduce inputs mod each simple system; completeness: binary split-tree replay ($h = 0$ vs $h \neq 0$) + check every leaf is simple ($\operatorname{res}(p, p') \neq 0$, $\operatorname{lc} \neq 0$ mod lower chain) |
| **Kapur–Sun–Wang CGS / Gröbner Cover** (D. Kapur, Y. Sun, D. Wang, ISSAC 2010, pp. 29–36; A. Montes, M. Wibmer, JSC 45, 2010, pp. 1391–1425) | Uses **only block-order Gröbner bases** (already certified); partitions parameter space into disjoint $V(E_i) \setminus V(N_i)$ with faithful GBs | Thin wrapper around existing block-order GVW + minimal Dickson basis extraction (Kapur–Sun–Wang 2010, Theorem 4.2) | **Trivial:** certify each branch's block GB from its recipe + check partition completeness of $V(E_i) \setminus V(N_i)$ |

**Bottom line ([My opinion]):** **Kapur–Sun–Wang CGS** is the single best piece of unconsidered machinery for this codebase because it builds directly on Step 4a's certified block-order bases, solves multi-equation parameter groups natively, and has an immediately certifiable faithfulness property (*Kapur–Sun–Wang, ISSAC 2011, pp. 195–202*). **Comprehensive Triangular Decomposition** (*C. Chen, O. Golubitsky, F. Lemaire, M. Moreno Maza, W. Pan, CASC 2007, LNCS 4770, pp. 73–101*) is the triangular analogue, but requires building the entire RegularChains stack first.

---

## Q3. The Gated Route's Conditions (§6.2)

### 1. Exactness of Back-Substitution — Two Counterexamples & Fix

First, a wording typo in §6.2: *"elements of $B$ whose lowest variable is $x_v$"* must read **leading / highest variable** (in lex $x_1 > \dots > x_d > U$, polynomials whose highest variable is $x_v$ depend only on $x_v, \dots, x_d, U$).

Because $B = B_1 \sqcup \dots \sqcup B_d$ (with $B \cap \mathbb{Q}[U] = \emptyset$) partitions $B$, a tuple $(x_1, \dots, x_d, u)$ lies in $V(B)$ iff every $x_v$ satisfies $B_v$ at its later coordinates (**[Checked by me]**). **However, §6.2's substitution claim breaks on two concrete cases:**

* **Counterexample 1 (Blowup / jumping fiber dimension — dependent becomes FREE):** **[Checked by me]** Let $J = \langle x - y^2,\ z y - w \rangle \subset \mathbb{Q}[x, y, z, w]$ (prime of dim $2$, $U = \{z, w\}$, $h = z$, and $J : z^\infty = J$). Lex GB ($x > y > z > w$) is $\{x - y^2,\ z y - w\}$.
  * Solving $B_2 = \{zy - w\}$ for $y$ yields the branch $z = 0 \land w = 0 \implies y \in \text{all numbers (free)}$.
  * Substituting into $B_1 = \{x - y^2\}$ gives $x = y^2$—**$y$ is NOT an expression in $U = \{z, w\}$**, breaking §6.2's assumption that the output is in terms of $U$ alone.
  * **Exact Fix:** Solve $J$ strictly on the **quasi-affine piece $V(J) \setminus V(h)$** (passing $h \neq 0$ as an initial constraint into the parameters gate). Since $R = I + \langle h \rangle$ already covers every point with $h = 0$, $V(I) = (V(J) \setminus V(h)) \sqcup V(R)$ is **exact and disjoint**, and on $z \neq 0$ the blowup fiber disappears ($y = w/z$, $x = w^2/z^2$), while $R = \langle x - y^2, z, w \rangle$ picks $U' = \{y\}$ and outputs $(y^2, y, 0, 0)$ cleanly.
* **Counterexample 2 (Multi-equation $x_v$-groups persist EVEN when $h = 1$):** **[Checked by me]** Let $J = \langle (x - z)(x - 2z),\ (y - z)(y - 2z),\ (x - z)(y - z) \rangle \subset \mathbb{Q}[x, y, z]$ (three lines, dim $1$, $U = \{z\}$). Its lex GB ($x > y > z$) is $\{x^2 - 3xz + 2z^2,\ xy - xz - yz + z^2,\ y^2 - 3yz + 2z^2\}$. Every leading coefficient in $\mathbb{Q}[z]$ is $1$ ($h = 1$, no split happens), yet $B_1$ still has **two equations** in $x$ with parameters $(y, z)$.
* **Factual correction to §6.2's own example:** **[Checked by me]** The lex GB of $\langle xz - y, y^2 - z \rangle$ is $\{xz - y, y^2 - z\}$ (not $\{xy - 1, xz - y, y^2 - z\}$, which is the saturation $J = I : z^\infty$ after splitting off $R = \langle y, z \rangle$).

### 2. Deciding/Simplifying Radical Conditions & Canonical Form

* **Never simplify nested radicals textually (`z - (√z)² = 0`, `√z ≠ 0`) ([My opinion]):** Decide every substituted condition **purely algebraically on the polynomial defining equation** $p_k(x_k; \dots) = 0$ before formatting radicals:
  * *Equality $q(x_k, \dots) = 0$:* Decide by polynomial remainder / parametric GCD of $q$ with $p_k$ (over $\mathbb{Q}(U)$ or the triangular chain). On $y^2 - z = 0$, $(z - y^2) \bmod (y^2 - z) \equiv 0$ identically.
  * *Inequality $q(x_k, \dots) \neq 0$ or $> 0$:* Compute $\operatorname{res}_{x_k}(p_k, q)$ in the lower variables (splits exact vanishing loci) and decide sign on each root index via Sturm/Thom/CAD sign invariance.
* **Canonical form ([Proven in source]):** **Regular Semi-Algebraic Systems (RSAS)** (*C. Chen, J. H. Davenport, J. P. May, M. Moreno Maza, B. Xia, R. Xiao, "Triangular decomposition of semi-algebraic systems", J. Symbolic Comput. 49, 2013, pp. 3–26* — **unread in §12; this answer rests on it**): represent each real branch canonically as a tuple $[T, \mathcal{Q}(U), P > 0]$ where $T$ is a square-free regular chain whose initials/separants never vanish on $\mathcal{Q}(U)$ and $\mathcal{Q}(U)$ is a quantifier-free polynomial formula in the **free parameters $U$ alone** (radicals are only a final *display* layer over $T$, never inside decision guards).

### 3. Reducing Groups of Several Equations in $x_v$

* **Exact method:** Run a **subresultant pseudo-remainder sequence (PRS) tree** (parametric GCD in $x_v$ over $\mathbb{Q}[x_{v+1}, \dots, U]$; **[Proven in source]**: Bächler et al. 2011, §2.2; Chen–Moreno Maza 2012, §3), branching only on whether each subresultant principal coefficient $s_k(\text{params}) = 0$ vs. $\neq 0$ (pruning branches already inconsistent with lower constraints $B_{>v}$ and $h \neq 0$). Alternatively, run **Kapur–Sun–Wang CGS** in lex order on $B_v$ with $x_v$ as the single main variable.
* **Expected case blowup ([Checked by me / My opinion]):** For $2$ equations of degree $d$ in $x_v$, the subresultant chain has at most $d + 1$ degree drops ($O(d)$ branches); for $m$ equations, worst-case $O(d^{m-1})$, though inside a lex GB $B_v$ typically has $m \le 3$ and $h \neq 0$ plus lower equations prune almost all degenerate branches immediately (on Counterexample 2 above, $y^2 - 3yz + 2z^2 = 0$ gives $y = z \implies x = 2z$, and $y = 2z \implies x \in \{z, 2z\}$: **2 branches total**).

---

## Q4. The Split Certificate (§6.4)

* **CRITICAL BUG — §6.4 IS UNSOUND AND INCOMPLETE AS WRITTEN ([Checked by me]):**
  * The verifier checks $I \subseteq J$ and $h^k g \in I$ ($\forall g \in J$), which proves **only** $V(J) \subseteq V(I) \subseteq V(J) \cup V(I + \langle h \rangle)$.
  * **Nowhere does §6.4 verify $R$ against $I$ or $h$:**
    * *Counterexample to completeness:* A buggy producer outputs $R = \langle 1 \rangle$ (empty). Every check in §6.4 passes, yet all solutions in $V(I + \langle h \rangle) \setminus V(J)$ are silently dropped.
    * *Counterexample to soundness:* A buggy producer outputs $R = \langle 0 \rangle$ (all of $\mathbb{C}^n$). Every check in §6.4 passes, yet all of $\mathbb{C}^n$ is falsely returned as solutions.
* **Exact fix (two lines in the verifier):**
  1. **Soundness of $R$:** Check every generator of $I$ reduces to $0$ by $R$'s certified basis ($I \subseteq R \implies V(R) \subseteq V(I)$).
  2. **Completeness of $R$:** Verify that $R$'s certified GVW basis was rebuilt from the exact input list $I \cup \{h\}$ (which proves $R = \langle I, h \rangle$ directly via the GVW rebuild + cover criterion, checking $I \cup \{h\} \subseteq R$ and $R \subseteq \langle I, h \rangle$ simultaneously).
* **Does §6.4 need a bound on $k$ or any check on $h$?** **No ([Checked by me]).** For *any* polynomial $h \in \mathbb{Q}[X]$ (even non-squarefree or not in $\mathbb{Q}[U]$) and *any* integer $k \ge 0$, the four conditions $I \subseteq J$, $I \subseteq R$, $R \subseteq I + \langle h \rangle$, and $h^k g \in I$ ($\forall g \in J$) unconditionally prove $V(I) = V(J) \cup V(R) = (V(J) \setminus V(h)) \sqcup V(R)$ over both $\mathbb{C}$ and $\mathbb{R}$.
* **Cheaper certificate for $J \subseteq I : h^\infty$:**
  1. **Iterated reduced multiplication (no $h^k g$ degree blowup — [Checked by me]):** Never expand $h^k g$. Set $r_0 = g$ and compute $r_j = \operatorname{NF}_I(h \cdot r_{j-1})$ for $j = 1, \dots, k$, checking $r_k = 0$. Every intermediate stays reduced modulo $I$'s basis—exact proof of $h^k g \in I$ at a fraction of the degree/coefficient cost, purely in $n$ variables.
  2. **Elimination-recipe alternative ([Checked by me]):** If the verifier already certifies the $(n+1)$-variable block basis $G_{\text{elim}}$ of $I + \langle 1 - t h \rangle$ directly from its GVW recipe (inputs $I \cup \{1 - th\}$), then every $g \in G_{\text{elim}} \cap \mathbb{Q}[X]$ is *automatically* in $I : h^\infty$ (substituting $t = 1/h$ in $g = \sum a_i(t, X) f_i + b(1 - th)$ proves $h^k g \in I$), requiring **zero** $h^k g$ checks. Keep Option 1 as default (stays in $n$ variables) and Option 2 when $k$ is large.

---

## Q5. Over $\mathbb{R}$ (What §6 Decides Now vs. What W3 Must Provide)

* **Pieces §6 can decide without W3 ([Checked by me]):**
  1. **Zero-dimensional leaves ($|U| = 0$):** Decided directly by Steps 1–3 + Step 5.
  2. **1-parameter pieces ($|U| = 1$):** The 1-parameter exact cell gate (§4) already projects discriminants/leading coeffs/resultants and decides exact real existence on every cell.
  3. **Odd-degree triangular pieces (any $|U|$):** If every $x_v$-group reduces to a single polynomial of **odd degree in $x_v$** with leading coefficient dividing $h$, then over every real $u \in \mathbb{R}^{|U|}$ with $h(u) \neq 0$, a real solution *always exists* (Intermediate Value Theorem)—provably non-empty without W3.
  4. **Fast deterministic witness for non-emptiness:** Evaluating at a fixed deterministic grid of small rationals $u \in \mathbb{Q}^{|U|}$ with $h(u) \neq 0$ and checking whether the resulting 0D fiber has a real root certifies **non-emptiness** cheaply. Only proving **real emptiness** (e.g., $x^2 + y^2 + z^2 + 1 = 0$) or simplifying constrained real loci ($x^2 + y^2 + (z^2 - 1)^2 = 0$, complex dim $2$ but real dim $0$) requires W3.
* **What W3 should provide for the rest ([Proven in source / My opinion]):**
  * **For algebraic pieces $V(J) \setminus V(h)$ (especially $|U| \ge 2$ or $n \ge 4$):** **Critical-point / Polar-variety sampling** (*Rouillier–Roy–Safey El Din, J. Complexity 16, 2000; Safey El Din–Schost, ISSAC 2003*; and for general real algebraic sets with a single inequation $h \neq 0$, *J. Berthomieu, E. Gillot, M. Safey El Din, "Computing points in connected components defined by a real inequation: algorithms, complexity and implementations, Part I", 2026*). *Why:* Singly exponential in $n$, and directly reuses the existing W2e zero-dimensional GVW + RUR + real-root isolation engine. *Verification:* Non-emptiness is certified by a single real witness point; emptiness is certified by verifying the critical-point zero-dimensional ideal (via certified GVW + RUR) has $0$ real roots plus certifying smoothness/properness (or perturbation limit).
  * **For general semi-algebraic constraints $\mathcal{Q}(U)$ over small $|U| \le 3$:** **Open / 1-layered CAD** or **CAlC (Cylindrical Algebraic Coverings)** over $U$, already planned for W3.

---

## Q6. Real-Root Isolation (§7.1)

* **Best deterministic replacement for VCA + Sturm:** **ANewDsc** (**[Proven in source]**: *M. Sagraloff, K. Mehlhorn, "Computing real roots of real polynomials", J. Symbolic Comput. 73, 2016, pp. 46–86*; *A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials ... and now for real!", ISSAC 2016, arXiv:1605.00410, Algorithm 4*), built on **Descartes with asymptotically fast Taylor shifts** (*F. Rouillier, P. Zimmermann, J. Comput. Appl. Math. 162, 2004, pp. 33–50* — **unread in §12; rests on both Sagraloff–Mehlhorn 2016 and Rouillier–Zimmermann 2004**).
  * *Why it wins at $D = 44\text{--}256$, hundreds–thousands of bits:* Pure Rouillier–Zimmermann and Continued Fractions (*Tsigaridas–Emiris, TCS 392, 2008, pp. 158–173*) take $\tilde{O}_B(D^4 \tau^2)$ to $\tilde{O}_B(D^5 \tau^2)$ worst-case and grind linearly through clustered roots; ANewDsc achieves near-optimal worst-case $\tilde{O}_B(D^3 + D^2 \tau)$ and expected $\tilde{O}_B(D^2 + D \tau)$ (**[Proven in source]**: Sagraloff–Mehlhorn 2016, Theorems 27–29 as cited in arXiv:2506.04436, Theorem 1.15).
  * **Mandatory determinism fix for Rule 2:** Kobel–Rouillier–Sagraloff's Algorithm 5 (`Find Pseudo-Admissible Point`) samples randomly. Replace it with **Sagraloff–Mehlhorn (2016)'s deterministic admissible-point selection** (deterministic dyadic candidate grid inside $(a, b)$) so it obeys the fixed-sequence deterministic rule.
  * **Stop running van Hoeij factorization before isolating $f$ ([My opinion]):** For Katsura-7 ($D = 128$) and Reimer-5 ($D = 144$), $f$ is often irreducible or nearly irreducible—van Hoeij spends huge work proving irreducibility before isolation even begins. Isolate the **square-free** $f$ directly with ANewDsc (only factor $f$ if a downstream step explicitly needs irreducible minimal polynomials).
* **Is the Sturm cross-check worth its cost?** **NO — delete it immediately ([Checked by me / My opinion]).** Computing a Sturm PRS over $\mathbb{Z}$ at $D = 128\text{--}256$ with 1000-bit coefficients has massive $\tilde{O}_B(D^3 \tau)$ subresultant swell. For any certified square-free $f \in \mathbb{Z}[t]$ ($\gcd(f, f') = 1$), **Descartes' 0-1 test on a complete partition of $[-B, B]$ ($B$ = Cauchy bound) IS ALREADY A 100% COMPLETE EXACT PROOF**: $v_I = 0 \implies 0$ roots, $v_I = 1 \implies$ exactly $1$ root (by Descartes' rule of signs + parity). The Sturm cross-check adds zero mathematical certainty.
* **Complex roots (for complex twins):** Use **Becker–Sagraloff–Sharma–Yap** (*"A near-optimal subdivision algorithm for complex root isolation based on the Pellet test and Newton iteration", J. Symbolic Comput. 86, 2018, pp. 51–96, arXiv:1509.06231* — **unread in §12; rests on it**).
* **Matching RUR coordinates WITHOUT isolating eliminants over $\mathbb{C}$ (kills the Bacillus 89% & Chandra-7 51% wall):** **YES — [Proven in source] (Rouillier 1999; `msolve` / `RS`) & [Checked by me]:**
  1. Isolate the **real** roots $\alpha_k \in [a_k, b_k]$ of $f(t)$ via ANewDsc.
  2. Refine $[a_k, b_k]$ with QIR until $0 \notin g_1([a_k, b_k])$ (guaranteed since $\gcd(f, g_1) = 1$).
  3. Compute the certified real coordinate box $[l_i, u_i] = g_i([a_k, b_k]) / g_1([a_k, b_k])$ in exact dyadic interval arithmetic.
  4. **Never isolate $e_i$ over $\mathbb{C}$.** If matching $x_i$ to a root of its square-free eliminant $e_i$ is needed: refine $[a_k, b_k]$ until **Descartes' 0-1 test on $e_i$ over $[l_i, u_i]$ returns $v_{[l_i, u_i]}(e_i) = 1$** (guaranteed to terminate because $e_i(g_i(\alpha_k)/g_1(\alpha_k)) = 0$ is already proven algebraically and $e_i$ is square-free). That proves $[l_i, u_i]$ isolates the exact root of $e_i$ in $O(1)$ local shifts without isolating *any* other real or complex root of $e_i$.

---

## Q7. Large $D$ Representation (Katsura-8, Cyclic-7) & `ipp` Rebuild

### 1. Cheapest Exact Route to the RUR Modulo Primes at $D = 256, 924$

* **Immediate $n\times$ waste in §3.2 ([Checked by me]):** §3.2 computes *"each eliminant by Berlekamp–Massey"* inside `zd_modular`. Running separate sparse Krylov power sums for all $n$ variables multiplies matrix-vector work by $n$ ($8\times$ on Katsura-8, $7\times$ on Cyclic-7). **Only ONE separating variable's Krylov sequence is needed** to get the entire RUR $(f, g_1, g_{x_1}, \dots, g_{x_n})$. (And per Q6, for real solving eliminants are not even needed—if an eliminant $e_i$ is still wanted, compute it *only once* from $(f, g_1, g_{x_i})$ via modular composition / univariate Berlekamp–Massey in $\mathbb{F}_p[t]/(f)$.)
* **Best algorithms for the remaining core step:**
  1. **When stability $S(\operatorname{lt}(I))$ holds (almost always true on generic grevlex bases like Katsura-8; $O(1)$ check on leading monomials):** **Berthomieu–Neiger–Safey El Din (ISSAC 2022, arXiv:2202.09226, Lemma 2.2 & Theorem 4.1)**. Complexity $\tilde{O}(t^{\omega - 1} D)$ deterministic (via polynomial-matrix HNF of a $t \times t$ matrix over $\mathbb{F}_p[y]$), beating $\tilde{O}(t D^2)$ Sparse-FGLM. *Needs:* fast polynomial-matrix HNF/Popov over $\mathbb{F}_p[y]$ (not yet in §11). *Verification:* identical to Step 1–2 RUR check.
  2. **General fallback (when stability fails, e.g., symmetric Cyclic-7):** **Sparse-FGLM** (*Faugère–Mou, J. Symbolic Comput. 80, 2017, §3*) with **Block-Wiedemann / Block-Krylov** (*arXiv:1712.04177*) + the modern RUR pipeline of **Demin–Rouillier–Ruiz (2024)** (`RationalUnivariateRepresentation.jl`, cited in *A. Demin, A. Ovchinnikov, F. Rouillier, arXiv:2504.17268, 2025*). Because Block-Wiedemann multiplies a sparse $T_u$ by a block of $m$ vectors simultaneously (using SIMD/cache-blocked `u64` accumulation before mod $p$), it cuts Cyclic-7's Krylov memory-bandwidth bottleneck dramatically while staying deterministic (fixed probe vectors).

### 2. Sound Certificate for CRT-Reconstructed `ipp` Without Following the Recipe Over $\mathbb{Q}$

**YES — Homogenization + Arnold's Hilbert-Function Sandwich Certificate ([Proven in source]: E. A. Arnold, *"Modular algorithms for computing Gröbner bases"*, J. Symbolic Comput. 35(4), 2003, pp. 403–419 — unread in §12, rests on it; also sound in Idrees–Pfister–Steidel, J. Symbolic Comput. 46, 2011, Theorem 2.4 *specifically when the ideal is homogeneous*):**

1. Homogenize the input generators $F \mapsto F^h \subset \mathbb{Z}[x_0, X]$ (grevlex with $x_0$ last).
2. Run modular GVW on $F^h \bmod p_j$ across word primes, and reconstruct the final reduced homogeneous basis $G_{\text{hom}} \subset \mathbb{Q}[x_0, X]$ via CRT + Monagan rational reconstruction (zero intermediate swell over $\mathbb{Q}$; optionally add *Böhm–Decker–Fieker–Pfister, Math. Comp. 84, 2015, pp. 3013–3027* error-tolerant reconstruction for bad primes).
3. **Exact, cofactor-free certificate over $\mathbb{Q}$:**
   * **(a)** Verify $G_{\text{hom}}$ is a grevlex GB of $\langle G_{\text{hom}} \rangle$ over $\mathbb{Q}$ (Buchberger/Gebauer–Möller S-pair reductions on the **already-small** final basis $G_{\text{hom}}$);
   * **(b)** Verify every $f_i^h \in F^h$ reduces to $0$ mod $G_{\text{hom}}$ over $\mathbb{Q}$ (proves $\langle F^h \rangle \subseteq \langle G_{\text{hom}} \rangle$);
   * **(c)** Pick **one** good prime $p$ not dividing any denominator of $F^h, G_{\text{hom}}$ or any $\operatorname{lc}(G_{\text{hom}})$, compute the modular GB $G_p$ of $F^h \bmod p$, and verify $\langle \operatorname{LT}(G_{\text{hom}}) \rangle = \langle \operatorname{LT}(G_p) \rangle$.
4. **Exact soundness proof ([Checked by me]):** In every homogeneous degree $d$, reducing the degree-$d$ Macaulay matrix of $F^h$ mod $p$ can only preserve or drop rank, while $\langle \operatorname{LT}(G_{\text{hom}}) \rangle = \langle \operatorname{LT}(G_p) \rangle$ matches the Hilbert functions of $\langle G_{\text{hom}} \rangle$ and $\langle F^h_p \rangle$:
   $$\dim_{\mathbb{Q}}\langle G_{\text{hom}} \rangle_d = \dim_{\mathbb{F}_p}\langle G_p \rangle_d = \dim_{\mathbb{F}_p}\langle F^h_p \rangle_d \le \dim_{\mathbb{Q}}\langle F^h \rangle_d \le \dim_{\mathbb{Q}}\langle G_{\text{hom}} \rangle_d.$$
   Hence $\langle F^h \rangle = \langle G_{\text{hom}} \rangle$ identically.
5. Dehomogenize $G = G_{\text{hom}}|_{x_0 = 1}$ and interreduce over $\mathbb{Q}$ (only $3 \cdot 10^8$ units on `ipp`): because grevlex with $x_0$ last is degree-compatible, $G$ is a **100% certified grevlex GB of $I = \langle F \rangle$**.
6. **Bonus for lex/block orders ([Checked by me]):** Once $G_{\text{grev}}$ is certified, any CRT-reconstructed $G_{\text{lex}}$ or $G_{\text{block}}$ needs **no recipe replay and no homogenization**—just verify (i) $G_{\text{lex}}$ is a GB, (ii) $G_{\text{grev}} \to_{G_{\text{lex}}} 0$, and (iii) $G_{\text{lex}} \to_{G_{\text{grev}}} 0$.
* **Honest caveat on `ipp` ([My opinion]):** Homogenizing `ipp` can introduce extra solutions at infinity ($x_0 = 0$) that enlarge $G_{\text{hom}}$; benchmark `ipp` homogenized mod 1 prime first. If $G_{\text{hom}}$ stays reasonable, Arnold's certificate solves `ipp` cleanly; if $x_0 = 0$ causes massive blowup, switch the $\mathbb{Q}$-rebuild to **F4-style batched matrix elimination over $\mathbb{Q}$** (or CRT-reconstructed cofactors only for the subset of elements not yet proven in $I$).

---

## Q8. Anything Else the Measurements & Reading Suggest

* **Upgrade the parameters gate's verifier (§4 & §6.4) ([My opinion]):** Sample-point specialization per case is a sanity check, not an exact proof. For a univariate parametric system $F(x; U) = 0$, the exact verifier should check (1) every claimed algebraic branch $x = \operatorname{Root}_k(p(x; U))$ satisfies $p \mid f_i$ modulo the branch equality ideal $E(U)$ (polynomial pseudo-remainder $= 0$), (2) the discriminant/leading-coeff signs stay invariant on the branch's cell, and (3) root count matches the exact Sturm/Hermite count at the cell sample (which IS a proof once invariance on the connected cell is verified).
* **Priority action plan for the remaining walls ([My opinion]):**
  1. **Delete the Sturm cross-check + stop isolating eliminants over $\mathbb{C}$ for real RUR points (Q6)** — immediate win on Bacillus and Chandra-7 in $< 200$ lines.
  2. **Implement deterministic ANewDsc + skip pre-isolation van Hoeij (Q6)** — clears Katsura-7 and Reimer-5.
  3. **Drop per-variable Krylov eliminant loops in `zd_modular` + add Berthomieu–Neiger–Safey El Din (2022) / Block-Wiedemann (Q7)** — attacks Katsura-8 and Cyclic-7.
  4. **Test homogenized Arnold certification on `ipp` (Q7)** — eliminates the $1.5 \cdot 10^{11}$ recipe swell over $\mathbb{Q}$.
  5. **Fix the §6.4 split certificate ($I \subseteq R \subseteq I + \langle h \rangle$) and switch §6.2 pieces to $V(J) \setminus V(h)$ (Q3–Q4)** before merging Step 4.

---

## Which Unread References from §12 These Answers Rest On

Bring these **four** from §12's unread list (plus two newer papers not yet in §12):

1. **E. A. Arnold (*J. Symbolic Comput.* 35, 2003, pp. 403–419)** *(in §12 unread)* — Rests on for **Q7** (homogenized Hilbert-function modular GB certification for `ipp`).
2. **M. Sagraloff & K. Mehlhorn (*J. Symbolic Comput.* 73, 2016, pp. 46–86)** + **F. Rouillier & P. Zimmermann (*J. Comput. Appl. Math.* 162, 2004, pp. 33–50)** *(both in §12 unread)* — Rests on for **Q6** (deterministic ANewDsc + asymptotically fast Taylor shifts).
3. **C. Chen, J. H. Davenport, J. P. May, M. Moreno Maza, B. Xia, R. Xiao (*J. Symbolic Comput.* 49, 2013, pp. 3–26)** *(in §12 unread)* — Rests on for **Q3** (Regular Semi-Algebraic Systems canonical form without radical guards).
4. **R. Becker, M. Sagraloff, V. Sharma, C. Yap (*J. Symbolic Comput.* 86, 2018, pp. 51–96)** *(in §12 unread)* — Rests on for **Q6** (complex root isolation for complex twins).
5. **Optional from §12 unread:** **J. Böhm, W. Decker, C. Fieker, G. Pfister (*Math. Comp.* 84, 2015, pp. 3013–3027)** (only if error-tolerant rational reconstruction for bad primes is needed).
6. **Not in §12 (recommended additions):**
   * **D. Kapur, Y. Sun, D. Wang**, *"A New Algorithm for Computing Comprehensive Gröbner Systems"*, ISSAC 2010, pp. 29–36 (for **Q2/Q3**).
   * **J. Berthomieu, C. Eder, M. Safey El Din**, *"New efficient algorithms for computing Gröbner bases of saturation ideals (F4SAT) and colon ideals (Sparse-FGLM-colon)"*, arXiv:2202.13387v2, 2023 (for **Q1**).

*Unread references in §12 NOT needed for these answers:* Carra-Ferro (1987), Kalkbrener (1993), Aubry–Lazard–Moreno Maza (1999), Shimoyama–Yokoyama (1996), Tsigaridas–Emiris (2008), Traverso (1989), Pauer (1992), Winkler (1988), Collart–Kalkbrener–Mall (1997), Noro–Yokoyama (1999).