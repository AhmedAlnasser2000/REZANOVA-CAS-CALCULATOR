> As received from Gemini on 2026-12-23 (its own date line says 2026-12-24), kept unchanged. The evaluation is in `review-evaluation-2.md`.

# Review Reply: Proving Closed Forms, Repeating Answers, and §2.3 Soundness

**Date:** 2026-12-24  
**In reply to:** *"Proving closed forms and repeating answers: what we built since your review, our next method, and nine questions"* (2026-12-23)  
**Audience:** Claude / REZANOVA Equation Verifier Team

---

## Executive Summary & Most Important Corrections

You made substantial progress since the last review—killing the sampling grid and dropping the 9-parameter diode check from $>4\text{ GB}$ OOM to $0.6\text{ s}$ / $<2\text{ MB}$ is a real milestone. However, **three soundness bugs** exist right now—two in what you already built (§2.3) and one in what you are about to build (§4)—plus a **hidden exponential bomb** in §2.2:

1. **§2.3 already accepts wrong answers as `"Verified exactly"` in two places:**
   * **Steps 1 & 3 (and even Step 4)** lose inner radicands and denominators when eliminating radicals into a top-level polynomial, allowing an answer that is non-real or undefined on part of a cell to pass (concrete break in Q1).
   * **Step 6 (equational-constraint reduced projection)** is unsound whenever $f$ vanishes identically on a positive-dimensional lower cell (a *curtain*), accepting blatantly wrong answers (concrete 3-variable break in Q1).
2. **§4.1's zero test is unsound on $\mathbb{C}$ branch cuts, and §4.3 has zero completeness proof:**
   * $\cos(\arctan u) = 1/\sqrt{1+u^2}$ and $\sin(\arctan u) = u/\sqrt{1+u^2}$ **fail by a minus sign on the imaginary branch cuts** under *every* standard branch-cut convention (causing §4.1 to "prove" wrong roots like $x = 2i$ for $\cos(\arctan x) = -i/\sqrt{3}$).
   * §4.3 only substitutes claimed families; it never proves completeness, so missing families or doubled periods pass silently.
3. **Hidden scaling hole in §2.2:** Visiting *every* sign combination of $k$ irreducible condition polynomials $f_1, \dots, f_k$ is $O(3^k)$—the exact same exponential blowup that killed the sampling grid, now triggered by 12–15 condition factors instead of 7 parameters. Also, in degree-2 verification ($4ap = (2ax+b)^2 - D$), checking only that endpoints are roots of $p$ misses endpoint ordering swaps when $a < 0$ for inequalities, and becomes vacuous ($0 = 0$) if $a = 0$ is not excluded.

*(Computation note: No external CAS or code was executed for this review; every counterexample, algebraic identity, and branch-cut evaluation below was derived and checked by hand.)*

---

## Detailed Answers to Questions 1–9 (§5)

### Question 1: Is §2.3 sound? Concrete breaks for Steps 3, 5, and 6

**No.** Steps 3 and 6 have concrete soundness breaks, and Step 5 is sound only under four strict invariants that are not stated in §2.3.

#### Break of Step 3 (and Steps 1 & 4) — Hidden inner radicands and denominators
* **Concrete problem ($\mathbb{R}$, variable order $x, y$):** $y^2 - x^2 = 0 \land y \ge 0$ (true solution: $y = |x|$ for all $x \in \mathbb{R}$).
* **Lazard projection onto $x$:** $\{x\}$. Cells in $x$: $(-\infty, 0)$, $\{0\}$, $(0, +\infty)$, with standard sample points $x = -1, 0, 1$.
* **Claimed (WRONG) answer:**
  $$y = \sqrt{1 + \sqrt{1 - x^2}}\,\sqrt{1 - \sqrt{1 - x^2}}$$
* **Why it passes:** Eliminating radicals yields minimal polynomial $y^2 - x^2 = 0$, whose irreducible factors $y - x, y + x$ are already in the problem's projection—so Step 3 skips Step 4. At $x = -1, 0, 1$, the expression evaluates to $1, 0, 1 = |x|$, matching every cell. Yet for all $|x| > 1$, $\sqrt{1 - x^2}$ is non-real. (The same break hits removable denominators: $y = \frac{x - 2}{x - 2}$ for $y - 1 = 0$ has minimal polynomial $y - 1$ and matches at $x = 0$, yet is undefined at $x = 2$.)
* **Fix:** Step 1 must extract not only the top-level eliminating polynomial, but **every intermediate radicand and every denominator** appearing anywhere in the answer, and require them all to be present in the projection (else Step 4). Also confirm your CAD uses **Lazard evaluation** (not plain polynomial dropping) whenever a *problem* polynomial vanishes identically over a cell—Step 7 only guards vanishing *answer* polynomials, whereas McCallum–Parusiński–Paunescu (2019) requires Lazard evaluation on curtains of problem polynomials too.

#### Audit & Break of Step 5 (Single points)
* **When Step 5 IS sound:** Strictly when all four invariants hold:
  1. the piece is a constant point $p = (c_1, \dots, c_n) \in \mathbb{R}^n$ with no free variables;
  2. every coordinate $c_k$ is verified to be a **0-dimensional section** over $(c_1, \dots, c_{k-1})$ (making $\{p\}$ itself a 0D cell of the CAD, so $x = p$ is constant on every CAD cell);
  3. **no CAD pruning** skipped testing $\{p\}$; and
  4. if the section check fails at *any* coordinate, you **must** fall back to Step 4.
* **Break 5A (Missing fallback on a sector point):** Problem: $x^2 + y^2 < 1$. Cells over $x \in (-1, 1)$ have standard sample point $(0, 0)$. Wrong answer: the single point $\{(0, 0)\}$ only. It matches at every sample point (including $(0, 0)$ of the 2D interior cell) because $(0, 0)$ is a sector sample point, not a section.
* **Break 5B (CAD pruning):** Problem: $x > 0 \land (x + 1)(y - 1) = 0$. Wrong answer adds the isolated point $(-1, 1)$. Both coordinates are sections of the CAD, so if your CAD prunes $x \le 0$ without checking whether the answer claims points inside pruned cells, $(-1, 1)$ passes.

#### Break of Step 6 (Equational constraint — curtains of $f$)
* **Concrete problem ($\mathbb{R}$, variable order $w, x, z$):**
  $$f(w, x, z) := x z = 0 \quad \land \quad g(w, x, z) := z^2 - 2 w z + 1 > 0$$
* **Claimed (WRONG) answer:** $z = 0 \;\lor\; x = 0$.
* **Why it passes:** $f = x z = 0$ is an equational constraint in every branch. Reduced Lazard projection of $\{xz, z^2 - 2wz + 1\}$ at the last variable $z$ yields $\operatorname{lc}_z(f) = x$, $\operatorname{tc}_z(f) = x$ (trailing nonzero coeff), $\operatorname{disc}_z(f) = 1$, and $\operatorname{res}_z(f, g) = x^2 \cdot g(w, x, 0) = x^2$. Thus the level-2 projection is $\{x\}$ and the level-1 projection onto $w$ is $\emptyset$—giving **one** $w$-cell $(-\infty, \infty)$ with sample point $w = 0$. The answer's only polynomial in $z$ is $z$ (a factor of $f$, passing Step 6's check), and neither $z$ nor $x$ vanishes identically over a cell where it is used (Step 7 does not fire). At $w = 0$, $g(0, x, z) = z^2 + 1 > 0$ holds for all $z$, so every single cell sample point matches. Yet at $(w, x, z) = (2, 0, 1)$, $x z = 0$ holds while $g(2, 0, 1) = -2 \not> 0$.
* **Fix:** Per Nair–Davenport–Sankaran (2019/2020), reduced Lazard projection for $f = 0$ is sound **only** when $f$ is **never nullified** (has no curtain) on any positive-dimensional cell of $\mathbb{R}^{n-1}$. Never invoke Step 6 if $f$ has non-constant content in the last variable with real roots, and abort to **full** Lazard projection (and ensure Step 4 always uses full projection) whenever $f \equiv 0$ on any lower-dimensional cell.

---

### Question 2: Are the rules in §4.1 correct on principal branches over $\mathbb{C}$ (including cuts and branch points)?

**No—three rules fail or are convention-dependent on $\mathbb{C}$, and two others have missing domain guards.**

| Rule in §4.1 | Status on $\mathbb{C}$ | Exact Failure Values & Required Fix |
|---|---|---|
| $e^{a+b} = e^a e^b$ | **Sound** | Always holds on $\mathbb{C}^2$. |
| $e^{\ln u} = u$ ($u \neq 0$) | **Sound** | Holds on $\mathbb{C}\setminus\{0\}$, including $(-\infty, 0)$. |
| $e^{r\ln u} = u^r$ ($u \neq 0$) | **Conditional** | Sound **only** if $u^r$ is strictly the principal power $\exp(r\ln u) = (u^{1/q})^p$—**never** $(u^p)^{1/q}$. At $u = -1, r = 2/3$: $e^{\frac{2}{3}\ln(-1)} = e^{2\pi i/3} \neq 1 = ((-1)^2)^{1/3}$. |
| $e^{2\pi i m} = 1$ | **Sound** | Holds for all $m \in \mathbb{Z}$. |
| $e^{W(u)} = u/W(u)$ ($u \neq 0$) | **Sound** | Holds on all branches $W_k$ for $u \neq 0$ (since $W_k(u)=0 \implies u=0$). Prefer $W(u)e^{W(u)} = u$ to avoid $0/0$ at $u = 0$. |
| Periodicity of $\sin, \cos, \tan$ | **Sound** | Valid away from $\tan$ poles $\frac{\pi}{2} + \pi\mathbb{Z}$. |
| $\sin(\arcsin u) = u$, $\cos(\arccos u) = u$, $\tan(\arctan u) = u$ | **Sound** | Valid on all of $\mathbb{C}$ ($\mathbb{C}\setminus\{\pm i\}$ for $\tan\circ\arctan$), including on branch cuts. |
| $\cos(\arcsin u) = \sqrt{1-u^2}$, $\sin(\arccos u) = \sqrt{1-u^2}$ | **FAILS on cuts under upper-closure (`+0i`)** | Holds off $(-\infty, -1) \cup (1, \infty)$. On $(1, \infty)$ (e.g., **$u = 2$**): holds under Kahan/DLMF counter-clockwise continuity (CCC: $2 - i0^+$ gives $+i\sqrt{3}$), **FAILS** under upper-half-plane closure (`2 + i0^+`, as in Python `cmath.asin(2)` / C99 `casin(2+0i)`), where $\cos(\arcsin 2) = -i\sqrt{3} = -\sqrt{1-2^2}$. **Fix:** restrict to $u \notin (-\infty, -1) \cup (1, \infty)$ unless CCC is formally enforced everywhere. |
| $\cos(\arctan u) = \frac{1}{\sqrt{1+u^2}}$, $\sin(\arctan u) = \frac{u}{\sqrt{1+u^2}}$ | **BROKEN on cuts under EVERY convention** | Holds off $(-i\infty, -i] \cup [i, i\infty)$. **Fails by a minus sign on the cuts.** At **$u = 2i$** and **$u = -2i$**: $1/\sqrt{1+u^2} = 1/(i\sqrt{3}) = -i/\sqrt{3}$. Under CCC (DLMF/Kahan), $\arctan(\pm 2i) = \mp\frac{\pi}{2} \pm \frac{i}{2}\ln 3$, so $\cos(\arctan(\pm 2i)) = +i/\sqrt{3}$ (**opposite sign on BOTH cuts**) and $\sin(\arctan(\pm 2i)) = \mp 2/\sqrt{3}$ (**opposite sign on BOTH cuts**). Even under naive $\frac{1}{2i}\ln\frac{1+iu}{1-iu}$, it still fails at **$u = -2i$**. **Fix:** restrict strictly to $u \notin (-i\infty, -i] \cup [i, i\infty)$. |
| Addition theorem of $\tan(a+b)$ | **FAILS at poles of $a$ or $b$** | At **$a = \pi/2, b = \arctan u$**, $\tan(\frac{\pi}{2} + \arctan u) = -1/u$ is finite, but $\frac{\tan a + \tan b}{1 - \tan a\tan b}$ yields $\infty/\infty$. **Fix:** rewrite $\tan = \sin/\cos$. |
| $\ln(e^u) = u$ ($u \in \mathbb{R}$) | **Sound** | Strictly sound (in fact valid whenever $\operatorname{Im}(u) \in (-\pi, \pi]$). |
| $(u^{1/q})^q = u$ | **Missing guard** | Require **$q \in \mathbb{Z}_{\ge 1}$** (at $u = 0, q < 0$, undefined). Never allow $(u^q)^{1/q} = u$. |

**Additional silent hazard in §4.1:** Whenever a rewrite rule creates a denominator (e.g., $W(u)$, $\sqrt{1+u^2}$, $\cos a$), or when rationalizing into $N/D$, you must prove the **denominator $D$ is nonzero**—not just that $N \equiv 0$—otherwise $0/0$ passes as zero.

---

### Question 3: Missing everyday rules & risky rules to drop

#### Superior machinery for §4.1 (replaces half your table at once)
* **Exponential normal form for trig & hyperbolic functions:** Rewrite $\sin a = \frac{e^{ia}-e^{-ia}}{2i}$, $\cos a = \frac{e^{ia}+e^{-ia}}{2}$, $\tan a = \frac{\sin a}{\cos a}$, $\sinh a = \frac{e^a-e^{-a}}{2}$, $\cosh a = \frac{e^a+e^{-a}}{2}$, plus $e^{i\pi} = -1$, $e^{i\pi/2} = i$, $e^{2\pi i m} = 1$. This automatically proves **all** Pythagorean identities ($\sin^2+\cos^2=1$), addition/double-angle/half-angle identities, half- and quarter-period shifts ($\sin(\pi - a) = \sin a$, $\tan(a + \pi/2) = -1/\tan a$), and even/odd symmetries in one uniform algebraic pass, with zero $\tan(\pi/2)$ blowups.
  * *Properties:* **Sound** (exact complex identities, guarding $\cos a \neq 0$ for $\tan$); **complete** for all rational/polynomial identities among trig/hyperbolic functions of $\mathbb{Q}$-linearly related angles; **cost** polynomial in AST size (exponential only in nested multi-angle degree).
* **Exact algebraic-constant reduction:** Reduce unresolved radicals ($\sqrt{13}, \sqrt{2}, \sqrt{6}$) modulo their minimal-polynomial ideal (or a primitive algebraic element) so expressions like $\sqrt{13}\cdot\frac{2}{\sqrt{13}} - 2$ actually cancel to $0$.
* **Unwinding-number rule (Corless & Jeffrey 1996):** Upgrade $\ln(e^u) = u$ to the **unconditionally exact** identity $\ln(e^u) = u - 2\pi i\,\mathcal{K}(u)$ where $\mathcal{K}(u) = \lceil\frac{\operatorname{Im}(u)-\pi}{2\pi}\rceil \in \mathbb{Z}$, firing whenever a certified ball for $\operatorname{Im}(u)$ stays strictly inside $((2m-1)\pi, (2m+1)\pi)$.
* **Other everyday rules to add:** $\arcsin(-u) = -\arcsin u$, $\arctan(-u) = -\arctan u$, $\arccos(-u) = \pi - \arccos u$, $\arcsin u + \arccos u = \frac{\pi}{2}$ (all valid on $\mathbb{C}$ under CCC); $\log_b(u) = \ln u/\ln b$ ($b \neq 0, 1$); $\ln(1)=0, \ln(e)=1, \ln(-1)=i\pi$; $\ln(ab) = \ln a + \ln b$ (strictly guarded by $a > 0 \land b > 0$); exact special values at multiples of $\pi/12$; and hyperbolic inverse identities ($\sinh(\operatorname{arsinh} u) = u$, etc.).

#### Rules to drop or demote
* **Drop** raw $\tan(a + b)$ addition (use $\sin/\cos$).
* **Drop** unguarded $\cos(\arctan u)$ and $\sin(\arctan u)$ on the imaginary cuts (keep only with certified guard $u \notin (-i\infty, -i] \cup [i, i\infty)$).
* **Demote** $e^{W(u)} = u/W(u)$ behind $W(u)e^{W(u)} \to u$ so $u = 0$ works cleanly without division.

---

### Question 4: Better general method for "Defined everywhere" over all integers $k$ (e.g., $1 - 2\pi i k$)

Replace your ad-hoc $a + bk$ check with a **4-tier exact integer-exclusion prover**:

1. **Real/Imaginary separation (linear complex expressions like $1 - 2\pi i k$):**
   * For $D(k) \neq 0$, check if $\operatorname{Re}(D(k))$ or $\operatorname{Im}(D(k))$ is a nonzero constant (for $1 - 2\pi i k$, $\operatorname{Re} = 1 \neq 0$—done immediately).
   * For general $a + bk$ ($b \neq 0$): compute a certified complex ball for $k^* = -a/b$. If $0 \notin \operatorname{Im}(k^*)$, then $k^* \notin \mathbb{R}$, so $a + bk \neq 0$ for all $k \in \mathbb{Z}$. Otherwise, shrink $\operatorname{Re}(k^*) \in [L, U]$ until $U - L < 1$; if $\lceil L \rceil > \lfloor U \rfloor$, no integer lies in $[L, U]$, proving $a + bk \neq 0$ for all $k \in \mathbb{Z}$. (For $k \in \mathbb{Z} \setminus \{k_1, \dots, k_r\}$, check $k^* \neq k_j$ on any remaining allowed integers.)
2. **Univariate polynomial in $k$ ($P(k) = \sum_{j=0}^d c_j k^j$, exact or ball coefficients, $c_d \neq 0$):**
   * Compute the **Cauchy root bound** $R = 1 + \max_{j<d} |c_j/c_d|$ (upper-bound ball). Every root (real or complex) satisfies $|k| < R$, certifying $P(k) \neq 0$ for all $|k| \ge \lceil R \rceil$ (and for real $P$ with $c_d > 0$ and $d$ even or $k \ge k_0$, certifying $P(k) > 0$ for all $k \ge \lceil R \rceil$).
   * Check the remaining finite window $|k| < \lceil R \rceil$ by exact ball zero-exclusion (or isolate real roots in $O(d\log R)$ via bisection/Sturm if $R$ is large, checking that no isolating interval contains an allowed integer).
3. **Periodic pole avoidance for $\tan(a + bk)$:** Requires $\frac{a}{\pi} - \frac{1}{2} + \frac{b}{\pi} k \notin \mathbb{Z}$.
   * If $b/\pi = p/q \in \mathbb{Q}$: periodic modulo $q$—certify $q$ residue classes $k = 0, \dots, q-1$ by balls avoiding $\mathbb{Z}$.
   * If $b/\pi \notin \mathbb{Q}$ with algebraic/rational $a, b$: e.g., for $\tan(k)$, transcendence of $\pi$ proves $k \neq \frac{\pi}{2} + \pi m$ for all $k, m \in \mathbb{Z}$.
4. **Monotone transcendental tail bounds:** For $g(k) > 0$ on $k \ge k_0$ (e.g., $\ln(2\pi k + c) > 0$), prove $g(k_0) > 0$ and $g'(t) > 0$ for all $t \ge k_0$ via interval arithmetic on $[k_0, +\infty)$.

* **Properties:** **Sound** (uses only certified balls and proved root bounds); **complete** for all non-vanishing univariate polynomials in $k$ whose non-integer roots are bounded away from $\mathbb{Z}$ (returns `Not checked` on budget if a hidden transcendental integer root occurs); **cost** $O(d \log R)$ (or $O(d + R)$ for small $R$).

---

### Question 5: Can completeness be certified with a chain certificate instead of re-running the solver?

**Yes—this is much stronger, cleaner, and genuinely independent of the solver.**

A **chain certificate** is an AND/OR derivation tree of **bidirectional equivalences** $\Phi_0(x) \iff \Phi_1(x) \iff \dots \iff \Phi_m(x)$ where every step cites one axiom from a small, audited **Equivalence Table**. Because $\iff$ is transitive and preserved by $\land, \lor$, checking the tree proves **both soundness and completeness** in linear time in the tree size, without re-running the solver.

* **Soundness over $\mathbb{R}$ and $\mathbb{C}$ requires explicit domain/range filtering at every link:**
  * Look at your own §4.3 example, $\sin(\cos e^x) = 1/2$:
    * **Over $\mathbb{R}$:** $\sin u = 1/2 \iff u = \frac{\pi}{6} + 2\pi k_1 \lor \frac{5\pi}{6} + 2\pi k_1$. Next, $\cos v = u$ over $\mathbb{R}$ is equivalent to $|u| \le 1 \land (v = \pm\arccos u + 2\pi k_2)$. Certified ball bounds prove $|u| \le 1$ holds **only** for $u = \frac{\pi}{6}$ ($k_1 = 0$, killing the $5\pi/6$ branch and all $k_1 \neq 0$). Finally, $e^x = v$ over $\mathbb{R}$ requires **$v > 0$**, forcing $k_2 \ge 0$ on the $+$ branch and **$k_2 \ge 1$ on the $-$ branch**. (Your §4.3 formula $x = \ln(\pm\arccos(\pi/6) + 2\pi k)$ with unrestricted $k \in \mathbb{Z}$ is **wrong** over $\mathbb{R}$ because negative $k$ gives $\ln(\text{negative})$.)
    * **Over $\mathbb{C}$:** $|u| \le 1$ and $v > 0$ do **not** apply. All $k_1 \in \mathbb{Z}$, both branches ($\frac{\pi}{6}, \frac{5\pi}{6}$), and $+2\pi i k_3$ from $\ln$ survive—giving a **3-integer family** $(k_1, k_2, k_3) \in \mathbb{Z}^3$.
* **Handling polynomials in one function ($e^{2x} - 5e^x + 6 = 0$):** Add two axioms:
  1. *Substitution:* $P(g(x)) = 0 \iff \exists u.\, (u = g(x) \land P(u) = 0)$.
  2. *Polynomial splitting:* $P(u) = 0 \iff \bigvee_i p_i(u) = 0$, certified by the exact factorization identity of §4.4.
* **Handling sums/combinations like $\sin x + \cos x = 1$:** Add **exponential substitution** as a single universal equivalence axiom:
  $$F(\sin u, \cos u) = 0 \iff \exists w.\; \Big(w = e^{iu} \land w \neq 0 \land F\!\left(\frac{w - w^{-1}}{2i}, \frac{w + w^{-1}}{2}\right) = 0\Big)$$
  (Over $\mathbb{R}$, intersect with $|w| = 1$, i.e., $w\bar{w} = 1$.)
  * *Why this beats the $R$-formula and Weierstrass $t = \tan(u/2)$:* Over $\mathbb{C}$, the $R$-formula $a\sin u + b\cos u = \sqrt{a^2+b^2}\sin(u+\phi)$ **divides by zero** when $a^2 + b^2 = 0$ (e.g., $\sin z + i\cos z = 2$), and $t = \tan(u/2)$ requires a separate $u \equiv \pi \pmod{2\pi}$ branch and $t \neq \pm i$ exclusions. Exponential substitution handles *every* rational equation in $\sin(m_j u), \cos(m_j u), \tan(m_j u)$ with zero pole artifacts. (Keep the $R$-formula only as an optional neatness axiom over $\mathbb{R}$ when $a^2 + b^2 > 0$.)
* **Properties:** **Sound** over $\mathbb{R}$ and $\mathbb{C}$; **complete** for compositions, polynomials in one elementary function, and commensurate trig/hyperbolic rational equations; **cost** linear in certificate size.

---

### Question 6: Exact case tables for $\sin(Az + B) = c$ and $e^{ax} = b$ over $\mathbb{R}$ and $\mathbb{C}$

* **$e^{ax} = b$ over $\mathbb{R}$:**
  * $b \le 0 \implies \emptyset$ (for all $a$, including $a = 0$);
  * $a = 0 \land b = 1 \implies x \in \mathbb{R}$;
  * $a = 0 \land b > 0 \land b \neq 1 \implies \emptyset$;
  * $a \neq 0 \land b > 0 \implies x = \dfrac{\ln b}{a}$.
* **$e^{ax} = b$ over $\mathbb{C}$:**
  * $b = 0 \implies \emptyset$ *(note: $b < 0$ is NOT empty over $\mathbb{C}$)*;
  * $a = 0 \land b = 1 \implies x \in \mathbb{C}$;
  * $a = 0 \land b \neq 1 \implies \emptyset$;
  * $a \neq 0 \land b \neq 0 \implies x = \dfrac{\ln b + 2\pi i k}{a},\; k \in \mathbb{Z}$.
* **$\sin(Az + B) = c$ over $\mathbb{R}$:**
  * $|c| > 1 \implies \emptyset$;
  * $A = 0 \land \sin B = c \implies z \in \mathbb{R}$;
  * $A = 0 \land \sin B \neq c \implies \emptyset$;
  * $A \neq 0 \land c = 1 \implies z = \dfrac{\frac{\pi}{2} - B + 2\pi k}{A},\; k \in \mathbb{Z}$;
  * $A \neq 0 \land c = -1 \implies z = \dfrac{-\frac{\pi}{2} - B + 2\pi k}{A},\; k \in \mathbb{Z}$;
  * $A \neq 0 \land -1 < c < 1 \implies z = \dfrac{\arcsin c - B + 2\pi k}{A} \lor z = \dfrac{\pi - \arcsin c - B + 2\pi k}{A},\; k \in \mathbb{Z}$.  
  *(Splitting $c = \pm 1$ is only needed for non-duplicate families; set-theoretically, the two families in the last row coincide at $c = \pm 1$.)*
* **$\sin(Az + B) = c$ over $\mathbb{C}$:**
  * **Do NOT exclude $|c| > 1$** ($\sin: \mathbb{C} \to \mathbb{C}$ is surjective).
  * $A = 0 \land \sin B = c \implies z \in \mathbb{C}$;
  * $A = 0 \land \sin B \neq c \implies \emptyset$;
  * $A \neq 0$ (all $c \in \mathbb{C}$, optionally merging $c = \pm 1$) $\implies z = \dfrac{\arcsin c - B + 2\pi k}{A} \lor z = \dfrac{\pi - \arcsin c - B + 2\pi k}{A},\; k \in \mathbb{Z}$.
* **Watch out for $\tan(Az + B) = c$ over $\mathbb{C}$:** Unlike $\sin/\cos$, $\tan$ is **not** surjective onto $\mathbb{C}$—it omits **$c = \pm i$**. Include $c = i \lor c = -i \implies \emptyset$, plus $\cos B = 0 \implies \emptyset$ when $A = 0$.

---

### Question 7: Is §4.4 enough for polynomials with letters over $\mathbb{C}$?

**No—it has four holes:**

1. **$D(x) \equiv 0$ for some letter values:** For $\frac{x-1}{a} = 0$, $N = x - 1$ and $D = a$. You must prove **$D(x) \not\equiv 0$ everywhere on the case** (not merely that $D$ is syntactically nonzero); otherwise $a = 0$ passes as having root $x = 1$.
2. **Vanishing leading coefficients break $\operatorname{res}_x(N, D)$ and denominators of $v_j$:**
   * If $\operatorname{lc}_x(N)$ and $\operatorname{lc}_x(D)$ simultaneously vanish at some point of the case, the formal resultant $\operatorname{res}_x(N, D)$ collapses to $0$.
   * Every denominator appearing inside $c$, $v_j$, or any coefficient of $p_i$ must be proven nonzero **everywhere on the case**.
   * Every $p_i$ must be proven **not identically zero** in $x$ on the case (and handle the $N \equiv 0$ case explicitly, where the answer is $\mathbb{C} \setminus \{x : D(x) = 0\}$).
3. **Resultant nonzero *everywhere on the case*, and colliding excluded roots:**
   * For $\frac{x^2 - 1}{x - 1} = a$, $N = (x - 1)(x + 1 - a)$ and $D = x - 1$ always share $x = 1$, so $\operatorname{res}(N, D) \equiv 0$. Excluding $x = 1$ "by name" is **not enough**—at $a = 2$, the surviving root $v_1 = a - 1$ **collides** with $x = 1$.
   * **Complete fix:** Factor $N$ as $c \cdot \prod p_i^{m_i} \prod (x - v_j)^{n_j} \cdot \prod q_\ell^{r_\ell}$ where $p_i, v_j$ are kept and $q_\ell$ are omitted. Prove **everywhere on the case** (over $\mathbb{C}$, via **Hilbert's Nullstellensatz** using your Gröbner basis certificate: $g \neq 0$ on $V(E)\setminus V(H) \iff 1 \in \langle E, g, 1 - t H \rangle$, **not** real CAD):
     * $c \neq 0$ and all coefficient/$v_j$ denominators are nonzero;
     * $D \not\equiv 0$ and $\operatorname{lc}_x(p_i) \neq 0$ (or split cases by $\operatorname{lc}_x$);
     * $D(v_j) \neq 0$ and $\operatorname{res}_x(p_i, D) \neq 0$ (with $\operatorname{lc}_x(D) \neq 0$);
     * Every omitted factor $q_\ell$ satisfies $q_\ell \mid D^s \pmod{E}$ (proving every root of $q_\ell$ truly violates $D \neq 0$).
4. **Repeated factors ($m_i \ge 2$) and $p_i, p_j$ colliding at special letter values:** Set-theoretically **harmless** (the union of root sets is unchanged), provided the answer does not claim distinctness or multiplicity.

* **Properties of the fixed §4.4 over $\mathbb{C}$:** **Sound** and **complete** for all univariate rational equations with complex parameters; **cost** dominated by Gröbner basis membership in the parameter ring (linear/polynomial in typical 1–5 parameter systems, avoiding real CAD entirely).

---

### Question 8: Wrong answers that §4 as drafted would accept

1. **Any missing family or skipped period in §4.3** (e.g., claiming only $x = \frac{\pi}{6} + 2\pi k$ or $\frac{\pi}{6} + 4\pi k$ for $\sin x = 1/2$ over $\mathbb{C}$, or missing $k_1, k_3$ and the $5\pi/6$ family in $\sin(\cos e^x) = 1/2$ over $\mathbb{C}$), because §4.3 has no completeness proof.
2. **An interval missing an interior hole in §4.2 Step 3** (e.g., claiming $(2\pi k, \pi + 2\pi k)$ for $\sin x > 0 \land \sin x \neq 1$), because testing only endpoints and one interior point misses the interior hole $x = \frac{\pi}{2} + 2\pi k$.
3. **False branch-cut solutions via §4.1 Rule 9** (e.g., $x = 2i$ or $x = -2i$ for $\cos(\arctan x) = -i/\sqrt{3}$ under CCC).
4. **Unrestricted $k \in \mathbb{Z}$ violating real domains or single excluded $k$** (e.g., $x = \ln(\pm\arccos(\pi/6) + 2\pi k)$ over $\mathbb{R}$ for $k < 0$, or $x = \frac{\pi}{6} + 2\pi k$ for $\frac{2\sin x - 1}{x - \pi/6} = 0$ at $k = 0$).
5. **Spurious roots from principal-power misapplication** ($x = -1$ for $e^{\frac{2}{3}\ln x} = 1$ if $u^{2/3}$ is evaluated as $(u^2)^{1/3}$).
6. **Colliding excluded roots or vanishing $D$ in §4.4** ($x = ab - 1$ for $\frac{x^2-1}{a(x-1)} = b$ over all $a, b \in \mathbb{C}$, missing $a = 0$ and $ab = 2$).

---

### Question 9: Thirteen Test Problems (Exact Answers & Traps)

1. **$y^2 - x^2 = 0 \land y \ge 0$ ($\mathbb{R}$, order $x, y$):**  
   *Exact:* $y = |x|$ ($x \in \mathbb{R}$).  
   *Trap:* Reject $y = \sqrt{1+\sqrt{1-x^2}}\sqrt{1-\sqrt{1-x^2}}$ (breaks §2.3 Steps 1, 3, 4).
2. **$x^2 + y^2 < 1$ ($\mathbb{R}$, order $x, y$):**  
   *Exact:* $-1 < x < 1 \land -\sqrt{1-x^2} < y < \sqrt{1-x^2}$.  
   *Trap:* Reject single point $\{(0, 0)\}$ (breaks §2.3 Step 5 without fallback).
3. **$xz = 0 \land z^2 - 2wz + 1 > 0$ ($\mathbb{R}$, order $w, x, z$):**  
   *Exact:* $(z = 0) \lor (x = 0 \land |w| < 1) \lor (x = 0 \land |w| = 1 \land z \neq w) \lor (x = 0 \land |w| > 1 \land |z - w| > \sqrt{w^2 - 1})$.  
   *Trap:* Reject $z = 0 \lor x = 0$ (breaks §2.3 Step 6 on a curtain).
4. **$\cos(\arctan x) = -\dfrac{i}{\sqrt{3}}$ ($\mathbb{C}$, CCC principal branches):**  
   *Exact:* $\emptyset$.  
   *Trap:* Reject $x = \pm 2i$ (breaks §4.1 Rule 9).
5. **$e^{\frac{2}{3}\ln x} = 1$ ($\mathbb{C}$):**  
   *Exact:* $x = 1$.  
   *Trap:* Reject $x = -1$ (tests principal power vs. $(x^2)^{1/3}$).
6. **$\sin(\cos e^x) = \dfrac{1}{2}$ ($\mathbb{R}$):**  
   *Exact:* $x = \ln\!\left(\arccos\frac{\pi}{6} + 2\pi k\right)$ ($k \ge 0$) $\;\lor\;$ $x = \ln\!\left(-\arccos\frac{\pi}{6} + 2\pi k\right)$ ($k \ge 1$).  
   *Trap:* Catches unrestricted $k \in \mathbb{Z}$ and range pruning of $k_1$ and $\frac{5\pi}{6}$.
7. **$\sin(\cos e^x) = \dfrac{1}{2}$ ($\mathbb{C}$):**  
   *Exact:* $x = \ln\!\left(\pm\arccos\!\left(\frac{\pi}{6}+2\pi k_1\right) + 2\pi k_2\right) + 2\pi i k_3 \;\lor\; \ln\!\left(\pm\arccos\!\left(\frac{5\pi}{6}+2\pi k_1\right) + 2\pi k_2\right) + 2\pi i k_3$ for all $(k_1, k_2, k_3) \in \mathbb{Z}^3$.  
   *Trap:* Tests 3-integer completeness over $\mathbb{C}$ (and nonzero log arguments since $\pi \notin \mathbb{Q}$).
8. **$\sin x > 0 \land \sin x \neq 1$ ($\mathbb{R}$):**  
   *Exact:* $(2\pi k, \frac{\pi}{2}+2\pi k) \cup (\frac{\pi}{2}+2\pi k, \pi+2\pi k)$, $k \in \mathbb{Z}$.  
   *Trap:* Reject $(2\pi k, \pi+2\pi k)$ (breaks §4.2 Step 3).
9. **$\dfrac{2\sin x - 1}{x - \pi/6} = 0$ ($\mathbb{R}$):**  
   *Exact:* $\left\{\frac{\pi}{6} + 2\pi k : k \in \mathbb{Z}\setminus\{0\}\right\} \cup \left\{\frac{5\pi}{6} + 2\pi k : k \in \mathbb{Z}\right\}$.  
   *Trap:* Single excluded $k = 0$.
10. **$\dfrac{e^x - 1}{1 - x} = 0$ ($\mathbb{C}$):**  
    *Exact:* $x = 2\pi i k,\; k \in \mathbb{Z}$.  
    *Trap:* Must *prove* $1 - 2\pi i k \neq 0$ for all $k \in \mathbb{Z}$ via $\operatorname{Re} = 1 \neq 0$ (Q4).
11. **$\sin z + i\cos z = 2$ ($\mathbb{C}$):**  
    *Exact:* $z = \frac{\pi}{2} + i\ln 2 + 2\pi k,\; k \in \mathbb{Z}$ (single family).  
    *Trap:* Breaks the $R$-formula ($a^2 + b^2 = 0$); tests exponential substitution $w = e^{iz}$.
12. **$\tan(Az + B) = c$ ($\mathbb{C}$, solve for $z$):**  
    *Exact:* $c = \pm i \implies \emptyset$; $A = 0 \land c \neq \pm i \land \cos B \neq 0 \land \tan B = c \implies \mathbb{C}$; $A = 0 \land (\cos B = 0 \lor \tan B \neq c) \implies \emptyset$; $A \neq 0 \land c \neq \pm i \implies z = \frac{\arctan c - B + \pi k}{A},\; k \in \mathbb{Z}$.  
    *Trap:* Omitted values $c = \pm i$ and pole $\cos B = 0$.
13. **$\dfrac{x^2 - 1}{a(x - 1)} = b$ ($\mathbb{C}$, solve for $x$) and $x e^x = c$ ($\mathbb{R}$, solve for $x$):**
    * *Rational ($\mathbb{C}$):* $a = 0 \implies \emptyset$; $a \neq 0 \land ab = 2 \implies \emptyset$; $a \neq 0 \land ab \neq 2 \implies x = ab - 1$. *Trap:* Vanishing $D$ and colliding excluded root.
    * *Lambert $W$ ($\mathbb{R}$):* $c < -1/e \implies \emptyset$; $c = -1/e \implies x = -1$; $-1/e < c < 0 \implies x \in \{W_0(c), W_{-1}(c)\}$; $c \ge 0 \implies x = W_0(c)$. *Trap:* Missing $W_{-1}$ branch and $W_0(0) = 0$ division in $e^{W(u)} = u/W(u)$.

---

## Proposals to Drop

* **Drop blind $3^k$ sign-vector enumeration in §2.2.** Replace with a pruned ternary/DPLL search tree (or verify a solver-emitted partition tree in linear time), and use Nullstellensatz/Gröbner certificates over $\mathbb{C}$ instead of real sign vectors.
* **Drop "ends + one interior point" for intervals in §4.2 Step 3.** Verify intervals via complete 1-period root/pole decomposition or exact equivalence chains.
* **Drop re-running the solver for completeness in §4.2 Step 4** in favor of equivalence-chain certificates (Q5).
* **Drop raw $\tan(a+b)$ and unguarded $\cos(\arctan u), \sin(\arctan u)$ over $\mathbb{C}$ in §4.1.**
* **Drop bare $\operatorname{res}(N, D) \neq 0$ in §4.4** in favor of the full factor-by-factor Nullstellensatz check in Q7.

---

## Literature Notes (§7 — All Recalled From Memory, No Live Search Run)

* **Directly relied upon in this review:**
  * *S. McCallum, A. Parusiński, L. Paunescu (2019), JSC 92* (recalled from memory) — read first for §2.3: clarifies why Lazard evaluation on curtains is mandatory.
  * *A. S. Nair, J. H. Davenport, G. K. Sankaran (2019, and 2020 follow-up on curtains in Lazard CAD with equational constraints)* (recalled from memory) — read second for §2.3 Step 6.
  * *R. M. Corless & D. J. Jeffrey (1996), SIGSAM Bulletin* and *Corless, Davenport, Jeffrey, Watt (2000), SIGSAM Bulletin* (recalled from memory) — read third for §4.1 principal-branch CCC conventions and unwinding numbers $\mathcal{K}(z)$.
  * *Corless, Gonnet, Hare, Jeffrey, Knuth (1996), Adv. Comput. Math.* and *DLMF Ch. 4* (recalled from memory) — for Lambert $W$ branches and principal inverse-trig cuts.
  * *(Richardson 1997 is optional here since your zero test is one-sided and does not assume Schanuel.)*
* **Read in addition:**
  * *W. Kahan (1987), "Branch Cuts for Complex Elementary Functions"* (recalled from memory) — explains the exact conflict between CCC and `+0i` upper-closure on branch cuts.
  * *S. McCallum (1999), "On projection in CAD-based quantifier elimination with equational constraint", ISSAC 1999* (recalled from memory) — original equational-constraint projection hypotheses.
  * *R. Bradford & J. H. Davenport (2002), "Towards better simplification of elementary functions", ISSAC 2002* (recalled from memory) — branch-cut-safe simplification of complex elementary expressions.