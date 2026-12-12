# W2d: outside review B of the handoff (verbatim)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Provenance

Brought by the user on 2026-12-12, the second of two outside reviews of `docs/architecture/equation/w2d-cad-speed-handoff.md` (the user named Gemini and GPT Astra 6.3 as the reviewers; which one wrote this review is to be confirmed). Kept verbatim below; the evaluation of both reviews is `review-evaluation.md`.

---

# Austere Review of `w2d-cad-speed-handoff.md` (REZANOVA W2d)

**Reviewer Summary:** The W2d draft fixes two catastrophic bottlenecks in the current engine (tensor-product norms and Liouville-bound zero tests), but walks into three classic CAD traps: **eager primitive elements**, **premature factoring over $\mathbb{Q}(\theta)$**, and a **precision schedule that runs backwards**. Furthermore, the profile in §4 shows that **lifting architecture and verifier policy—not just algebraic arithmetic—account for a huge fraction of the stops**.

This review answers Q1–Q7 in order, identifies an active soundness bug in §6.5, proposes superior exact machinery within §1's ground rules, and gives a prioritized reading list for §11. Where an exact theorem or algorithm number could not be verified verbatim from the primary text, it is explicitly marked.

---

## Q1. Fibres over $\mathbb{Q}(\theta)$ (§6.1)

**Verdict:** **Partially disagree.** Moving off the tensor-product norm is mandatory, and the proposed pipeline is mathematically sound, **but three parts of §6.1 are architecturally wasteful**:
1. Eager primitive elements at every section.
2. Factoring every fibre over $\mathbb{Q}(\theta)$ before root isolation.
3. Choosing the norm route (a) over direct extension-field isolation (b).

### Critique of §6.1 as Written
* **Do not build a primitive element at the top level ($k = n$), or for pruned cells.** At $k = n$ you never lift again; constructing $\mathbb{Q}(\theta, \beta)$ for top-level sections buys nothing. Even for $k < n$, primitive element construction must be **lazy**—deferred until a cell actually requires lifting a non-rational fibre.
* **Premature factoring over $\mathbb{Q}(\theta)$ is a self-inflicted tax.** To isolate real roots of $g(x_k) \in \mathbb{Q}(\theta)[x_k]$ with exact multiplicities, you only need **square-free decomposition** (Yun's algorithm over $\mathbb{Q}(\theta)$), not full irreducibility via `factor_over_k`. Factoring over $\mathbb{Q}(\theta)$ is only needed if you *actually* construct a child field extension over a specific section root—and even then, you can isolate first and only factor the square-free component containing the chosen root (or avoid factoring entirely via dynamic evaluation / triangular sets, below).
* **The norm route (a) is asymptotically cubically worse than direct isolation (b).** Strzeboński & Tsigaridas proved that isolating real roots of $B \in \mathbb{Z}(\alpha)[y]$ via the norm $\operatorname{Res}_\alpha(\mu, B)$ takes $\tilde{O}_B(N^{10})$ bit operations (where $N = \max\{\deg \mu, \deg B, \tau, \sigma\}$), whereas direct Sturm in $\mathbb{Q}(\alpha)[y]$ takes $\tilde{O}_B(N^8)$ and **modified Descartes directly in $\mathbb{Q}(\alpha)[y]$ takes $\tilde{O}_B(N^7)$**—specifically because the norm forces you to isolate and filter roots belonging to all conjugates of $\alpha$.
  * *Citation:* A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in an extension field", Proc. ISSAC 2011, pp. 226–237 (Theorem 8 [norm], Theorem 10 [Sturm], Section 4.3 [modified Descartes]; extended in J. Symbolic Comput., 2018).

### When Is the Tensor-Product Norm Still Cheaper?
Only in narrow, low-degree regimes:
* When $k = 2$ (a single algebraic coordinate, where there is no primitive element to build anyway).
* When $\prod_j \deg(m_j)$ is tiny (e.g., $\le 4$, such as two quadratics $\mathbb{Q}(\sqrt{a}, \sqrt{b})$) *and* only a single fibre polynomial is evaluated at that cell, so the one-time setup cost of finding a valid shift $\theta = \theta_{j-1} + c\gamma$, inverting $P_j(\theta)$, and reducing coefficients outweighs a small resultant.

Once $\prod_j \deg(m_j) \ge 8$ or multiple polynomials share the same sample point, the tensor-product norm loses badly—as Case 3 (34 calls burning $1.99 \cdot 10^{10}$ units) already proved.

### What Collins's CAD and QEPCAD B Actually Do—and the Pitfall
* **Original Collins (1975) / QEPCAD / QEPCAD B:** Yes, Collins's original algorithm and QEPCAD represent algebraic sample points via a primitive element built incrementally one level at a time (`SIMPLE` / `NORMAL` / `EXTENDED` sample point conversion in SACLIB/QEPCAD).
  * *Citations:* G. E. Collins, R. Loos, "Real zeros of polynomials", in *Computer Algebra: Symbolic and Algebraic Computation*, Springer, 1982; C. W. Brown, "QEPCAD B: a program for computing with semi-algebraic sets using CADs", ACM SIGSAM Bulletin 37(4), pp. 97–108, 2003 *(exact SACLIB algorithm names/numbers unverified from primary text)*.
* **The documented pitfall ("primitive element swell"):** Building a primitive element across 2–3 algebraic levels causes severe rational coefficient explosion in the coordinate representations $\alpha_j = P_j(\theta)$ and in $\mu(\theta)$.
  * *Citations:* H. Iwane, H. Yanami, H. Anai, K. Yokoyama, "An effective implementation of a symbolic-numeric cylindrical algebraic decomposition for quantifier elimination", Proc. SNC 2009 / MI2009-13; C. Chen, M. Moreno Maza, B. Xia, L. Yang, "Computing cylindrical algebraic decomposition via triangular decomposition", Proc. ISSAC 2009.
* QEPCAD B survives largely because it **aggressively avoids constructing algebraic sample points** via partial CAD, simple rational sector samples, and validated-numeric lifting (see Q6).

### Superior Alternative (Worth Building Now)
Skip the norm route (a) as your primary path and **build Strzeboński–Tsigaridas direct isolation now**, specifically the **multi-extension version**:
* *Citation:* A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in multiple extension fields", Proc. ISSAC 2012, pp. 343–350 *(exact algorithm number unverified from primary text)*.
* **Why it is superior:** You keep the sample point as a **triangular tower** $(\alpha_1, \dots, \alpha_{k-1})$ with isolating intervals—**no primitive element $\theta$ is ever constructed during lifting**. Square-free decomposition of $f(\alpha, x_k)$ runs via subresultant/Euclidean GCD over the tower (using the zero test in Q2 only when leading coefficients vanish), and real root isolation runs interval-Descartes directly on the coefficients evaluated at the tower's boxes, refining coordinates on demand via QIR.
* **Pragmatic fallback if keeping $\mathbb{Q}(\theta)$ for W2d** (because W2b is already merged):
  1. Build $\mathbb{Q}(\theta)$ **lazily** (never at $k = n$, never on sectors).
  2. Run **square-free decomposition only**—do not run `factor_over_k` on fibres unless lifting a child section.
  3. Implement **Strzeboński–Tsigaridas (ISSAC 2011) interval-Descartes** over $\mathbb{Q}(\theta)$ right away; it is ~200 lines on top of existing interval Horner and VCA code and eliminates the norm entirely.

---

## Q2. The Exact Zero Test (§6.2)

**Verdict:** **Agree** that replacing Liouville refinement with exact algebraic zero testing is essential; **disagree** that $\mathbb{Q}(\theta)$ reduction is the only or cheapest exact path; and **warn** that "known zeros" are **not** complete under the current stack.

### What "Strzeboński's Exact Zero Test" Actually Is
In *A. W. Strzeboński, "Cylindrical algebraic decomposition using validated numerics", J. Symbolic Comput. 41(9), pp. 1021–1038, 2006* *(exact section/algorithm numbers unverified from primary text)*, Mathematica does **not** use a constant-time algebraic zero test. Its core architecture is **validated-numeric lifting with exact symbolic fallback**:
1. Represent algebraic sample points by validated numeric boxes plus their defining algebraic tower/minimal polynomials.
2. Evaluate polynomials and isolate roots numerically with certified complex/real error bounds (Rouché/inclusion disks—cf. Proposition 4.1 of Strzeboński 2006, cited as Proposition 8 in Strzeboński's 2017 adjacency paper, arXiv:1704.06856).
3. Whenever an interval **excludes $0$**, the sign is certified immediately without exact algebra.
4. **Only when an interval still contains $0$ after hitting a precision threshold** (meaning the value is either genuinely $0$ or an extreme near-zero) does it **fall back to exact symbolic computation** (exact algebraic number arithmetic / minimal polynomial / resultant / exact GCD in the extension) to prove $= 0$ or certify $\neq 0$.

Mathematica wins because **99%+ of nonzero evaluations never touch exact algebra**, and **zeros stop refining early** and go straight to exact algebraic verification instead of grinding down to a 4,000-bit Liouville bound.

### Is $\mathbb{Q}(\theta)$ Reduction the Cheapest Exact Zero Test?
* **If $\mathbb{Q}(\theta)$ is already built for the cell:** Yes, evaluating $p(P_1(\theta), \dots, P_k(\theta)) \bmod \mu(\theta)$ is the fastest exact test for arbitrary polynomials at $\alpha$, **provided** you run a cheap **deterministic modular filter first**:
  * Pick a fixed deterministic word-sized prime $q$ (not dividing $\operatorname{lc}(\mu)$ or denominators of $P_j$) and check $p(P_1(\theta), \dots, P_k(\theta)) \bmod (q, \mu(\theta))$.
  * If it is $\not\equiv 0 \pmod q$, then $p(\alpha) \neq 0$ is **proven in microseconds**, and you immediately hand off to adaptive interval sign evaluation without ever touching multiprecision exact reduction.
  * This is **deterministic and 100% exact** (not Monte Carlo): a nonzero residue $\bmod q$ is a mathematical proof of $\neq 0$; only residue $0 \bmod q$ triggers full exact reduction over $\mathbb{Q}(\theta)$.
* **If $\mathbb{Q}(\theta)$ is NOT built (triangular tower representation):** Testing $p(\alpha_1, \dots, \alpha_k) = 0$ at a section defined by $h(\alpha_1, \dots, \alpha_{k-1}, \alpha_k) = 0$ is done by **pseudo-remainder / univariate GCD** $g = \gcd(h(\alpha', x_k), p(\alpha', x_k))$ over the lower tower: $p(\alpha) = 0 \iff \alpha_k$ is a root of $g$ (checked by evaluating $g$ on $\alpha_k$'s isolating interval, or if $h$ is irreducible over the lower field, simply $h \mid p(\alpha', x_k)$).
  * *Citations:* C. Chen, M. Moreno Maza, B. Xia, L. Yang, ISSAC 2009; J. Della Dora, C. Dicrescenzo, D. Duval, "About a new method for computing in algebraic number fields", Proc. EUROCAL 1985.
* **Avoid resultants with $\mu$ for zero tests:** $\operatorname{Res}_\theta(\mu, p(\theta)) = 0$ only proves $p$ vanishes at *some* conjugate of $\theta$, not necessarily at $\alpha$ itself (unless $\mu$ is irreducible over $\mathbb{Q}$, in which case $p(\theta) = 0 \iff \mu \mid p$, and polynomial remainder $p \bmod \mu$ is strictly cheaper than a resultant).

### Are "Known Zeros" (§6.2, Step 1) Complete?
**No.** Known zeros eliminate the vast majority of `signs_at` calls on sections, **but there are four exact ways a zero occurs outside a section's naive defining factor**:
1. **Shared intersections across distinct basis factors:** Above $\alpha' \in \mathbb{R}^{k-1}$, two coprime basis factors $f_1, f_2$ can share a root $\alpha_k$ (at a point where $\operatorname{res}_{x_k}(f_1, f_2)(\alpha') = 0$). Step 1 only catches $f_2(\alpha) = 0$ if the fibre-merge step performs an **exact root-equality check** (e.g., $\gcd(f_1(\alpha', x_k), f_2(\alpha', x_k))$) and records *every* vanishing basis factor on the section.
2. **Nullified fibres (Lazard curtains):** If $f(\alpha', x_k) \equiv 0$, then $f$ vanishes on **every section AND every sector** of the entire stack above $\alpha'$. Step 1 only mentions sections; you must propagate nullification lists down the whole cylinder.
3. **Equational-constraint (EC) reduced projection:** §3 states that REZANOVA uses equational constraints to reduce projection. Under McCallum's EC projection $P_E(A)$ (*S. McCallum, "On projection in CAD-based quantifier elimination with equational constraint", Proc. ISSAC 1999, pp. 145–149, Theorem 2.2*), non-EC polynomials $g \in A \setminus E$ are only guaranteed sign-invariant on sections of $f \in E$; if lifting is restricted to $E$ (or if $g$ is not lifted on non-EC sectors), $g$ can vanish at a sample point of $E$ without having generated that section itself.
4. **Zeros inside lifting itself:** Leading-coefficient vanishing, nullification detection, square-free GCDs, and merging roots of two distinct basis polynomials all require exact zero tests *before* the section list exists. Likewise, `verify.rs` checking original unfactored rows against sample points faces polynomials not expressed directly as basis-factor products.

---

## Q3. Nonzero Signs (§6.3)

**Verdict:** **Strongly disagree** with starting at a separation bound; **agree** with per-cell coordinate caching (with a Rule 2 determinism caveat) and QIR everywhere.

### 1. Precision Schedule: NEVER Start at a Separation Bound
Starting at any separation bound (Liouville/Waldschmidt, Mignotte, or BFMSS) is a **severe regression**:
* Separation bounds are worst-case lower bounds for *arbitrary* expressions and routinely evaluate to **hundreds or thousands of bits** even when the actual value is $0.37$ and is decided at **32–64 bits**.
* **Geometric doubling (or quadrupling) starting low**—e.g., $64 \to 128 \to 256 \to 512 \to \dots$ bits (using fixed-bit software dyadic interval arithmetic, never hardware FP)—is **asymptotically optimal**: because arithmetic cost $M(B)$ is superlinear in precision $B$, $\sum_{j=0}^{k} M(2^j B_0) \le 2\, M(B_{\text{final}})$. You pay at most a $2\times$ constant factor on hard near-zeros while staying $100\times$–$1000\times$ faster on normal nonzero signs.
* **When separation bounds *are* used:** Only as a **termination ceiling** if you lack an algebraic zero test (which §6.2 already replaces), or as a trigger to switch to exact zero testing if you haven't proven $\neq 0$ first. If you ever need a constructive separation bound for algebraic expression DAGs, the standard tighter alternative to Waldschmidt/Liouville is the **BFMSS bound**:
  * *Citation:* C. Burnikel, S. Funke, K. Mehlhorn, S. Schirra, S. Schmitt, "A separation bound for real algebraic expressions", Proc. ESA 2001, LNCS 2161, pp. 254–265; journal version in *Algorithmica* 55(1), pp. 14–28, 2009 *(exact theorem number unverified from primary text)*.
* **Why Case 8 burned $5.3 \cdot 10^9$ units on 173 nonzero signs:** Almost certainly *not* because doubling started at 32 bits, but because (a) coordinate intervals were discarded between calls instead of cached, (b) refinement hit a slow path / high-degree polynomial without QIR, or (c) evaluating $p(\alpha)$ over uncached tensor coordinates forced repeated deep root refinement of the same algebraic coordinates.

### 2. Per-Cell Caching of Refined Coordinates & Rule 2 Audit
* **Mathematically safe:** Shrinking a certified isolating interval $[l, u]$ of a unique real root preserves exactness and can never alter a sign or root ordering. Caching the tightest interval on the cell's coordinate object (shared across children in deterministic traversal) is standard in QEPCAD B and Mathematica.
* **Rule 2 determinism trap (§1):** Your ground rule demands **identical work counts natively (64-bit limbs) and in WASM (32-bit limbs)**. Audit two hazards immediately:
  1. Precision steps and QIR step targets must be specified strictly in **bits** (e.g., powers of $2$ bits), never in limb counts.
  2. Work-unit accounting must charge an architecture-independent abstract cost (a function of bit-length, not native limb count), and cell traversal order must be strictly deterministic (no hash-map iteration order affecting which sibling refines a shared parent coordinate first).

### 3. Direct Coordinate Interval Evaluation vs. $\mathbb{Q}(\theta)$ Representation
* **Direct coordinate interval evaluation (Horner / multivariate box) wins almost every time** for nonzero signs, provided coordinates are kept at low degree (no primitive element swell).
* The representative $r(\theta) = p(P_1(\theta), \dots, P_k(\theta)) \bmod \mu(\theta)$ has rational coefficients whose bitsize can explode exponentially in tower height—evaluating a degree-24 polynomial with 500-bit coefficients at $\theta$ is far slower than evaluating a degree-4 polynomial $p(x, y, z)$ with 10-bit coefficients directly at three cached boxes $(I_x, I_y, I_z)$.
* **Exception:** When cancellation occurs in $p(I_x, I_y, I_z)$ (near a degenerate locus, or when $r(\theta)$ was already computed during the exact zero test), evaluating $r(\theta)$ at $\theta$'s box avoids **interval dependency / wrapping effect** across correlated coordinates.

### Superior Sign Pipeline (Invert §6.2 / §6.3's Order)
1. **Known zeros / nullification lists** $\to$ instant `0`.
2. **Fast 64-bit (or 128-bit) direct box evaluation** on cached coordinate intervals $\to$ resolves 95%+ of nonzero signs immediately with **zero exact algebra and zero $\mathbb{Q}(\theta)$ reduction**.
3. **Deterministic prime modular filter** (only if the box still contains $0$): if $\not\equiv 0 \pmod q$, proven nonzero $\to$ double precision with QIR until resolved.
4. **Exact zero test** (only if $\equiv 0 \pmod q$): remainder $\bmod \mu$ or tower GCD $\to$ if $0$, return `0`; if nonzero, resume doubling precision on $r(\theta)$ or coordinates until resolved.

---

## Q4. Verifier Orders (§6.4)

**Verdict:** **Disagree with the verifier's core requirement ("full lifting, every cell, no early truth")**, and **flag a soundness/completeness gap for quantified formulas**. Within the constraint of choosing an alternate order, the ranking idea is sound, but use **`gmods` / Brown's heuristic** rather than `sotd` alone.

### Austere Critique of the Verifier Architecture
* **Look at the profile (§4):** Cases 6 and 7 **solved** in the main engine and **only stopped in the verifier**; Case 5 spent **98% of its total work** ($18.6 \cdot 10^9$ of $19.0 \cdot 10^9$) in the verifier.
* **A second full-lifting CAD in a different variable order is inherently hostile to CAD complexity.** Brown & Davenport proved that families of problems exist where one variable ordering is **constant** and another is **doubly exponential** (*C. W. Brown, J. H. Davenport, "The complexity of quantifier elimination and cylindrical algebraic decomposition", Proc. ISSAC 2007, pp. 54–60* — *exact theorem number unverified from primary text*). Disabling partial CAD / early truth propagation in the verifier forces it to lift thousands of irrelevant cells (like $x \le 0$ and $y \le 0$ in Case 5).
* **Quantifier block restriction (missed by §6.4):** For a quantified formula $(Q_1 x_1)\cdots(Q_n x_n)\,\Phi$, a CAD variable ordering **must respect quantifier block order** (free variables first, then blocks from outermost to innermost). You can only permute variables *within* the same block. On a problem with single-variable alternating blocks (e.g., $\exists x \forall y \exists z$) or 1 free variable + 1 quantified variable, **there is no second valid CAD variable ordering at all**.

### Answering Q4's Three Sub-Questions
1. **Which cheap order measure ranks orders best?**
   * **Input-only (zero projection cost):** **`gmods`** (*T. del Río, M. England, "New heuristic to choose a cylindrical algebraic decomposition variable ordering motivated by complexity analysis", Proc. CASC 2022, LNCS 13366, pp. 300–317*) and **Brown's heuristic** (*C. W. Brown, "Companion to the tutorial: Cylindrical algebraic decomposition", ISSAC 2004 tutorial handout*). In large-scale comparisons (*L. Pickering, T. del Río Almajano, M. England, K. Cohen, J. Symbolic Comput. 123, 102276, 2024*), `gmods` and Brown's heuristic consistently beat or match more expensive projection-based measures on 3-variable benchmarks because they track **maximum degree** (which governs doubly-exponential resultant blowup), whereas `sotd` (*A. Dolzmann, A. Seidl, T. Sturm, "Efficient projection orders for CAD", Proc. ISSAC 2004, pp. 111–118*) sums total degrees of monomials and can prefer one disastrous degree-8 polynomial over three harmless quadratics.
   * **When $n \le 4$ (like the 8 benchmark cases):** Computing the full projection costs almost nothing (§4), so you can afford **`mods`** (the projection-based sibling of `gmods`, *del Río & England, CASC 2022*) or **1-step `ndrr` + `mods`** across all valid permutations within quantifier blocks (at most $3! - 1 = 5$ alternate orders for $n = 3$).
   * **EC-aware ordering:** Eliminating a variable that appears **linearly** in an equational constraint first (e.g., $z$ in Cases 1, 3, 7 or $y$ in Case 6) is almost always overwhelmingly optimal (*M. England, R. Bradford, J. H. Davenport, D. Wilson, Proc. ICMS 2014, LNCS 8592, pp. 450–457*).
2. **Is a geometric budget split sound and reasonable?**
   * **Sound:** Yes, under §1 Rule 5, because a stopped order produces no verdict.
   * **Reasonable:** Cap it at **2 or at most 3 alternate orders** (e.g., 60% / 30% / 10%, or 50% / 25% / 25%). More than 3 geometric slivers waste budget on orders with little chance of finishing.
3. **Must the verifier's order differ in every variable, or only overall?**
   * **Only overall** (any distinct valid permutation, i.e., at least one swap within a block). Requiring a derangement is mathematically pointless—changing the *first* eliminated variable already completely changes every projection resultant, discriminant, fibre polynomial, and algebraic tower. For $n = 3$, forcing a derangement discards 3 of the 5 alternate orders (often discarding the second-best order).

### Superior Alternative for Verification
To achieve the top ladder rung ("exact answer, verified") without a $10\times$–$100\times$ verifier tax:
* **Short term:** Allow partial CAD / truth propagation in the second-order verifier (immediate relief on Cases 5–7).
* **Long term:** Build a **proof-checking certificate verifier** instead of a second full CAD: check (1) every output cell's sample point exactly against the original unsimplified input rows, (2) exact **partition completeness** (adjacent sector/section boundaries match at each level with exact Sturm/Descartes root counts covering all roots of the level-$k$ basis), and (3) **Lazard delineability / McCallum–Parusiński–Paunescu validity conditions** at every lower-dimensional cell. Certificate checking is linear in the cell count of the *good* ordering and works even when quantifier blocks forbid any alternate variable ordering.

---

## Q5. Homogeneity (§6.5)

**Verdict:** **Agree with the direction, but there is an active soundness bug in §6.5 as drafted**, and the quantifier-block rule is missing.

### Critical Soundness Bug in §6.5
The draft states: *"Under $v > 0$ (or $v < 0$), scaling to $v = 1$ (or $v = -1$) preserves each atom's sign up to the factor $v^d$, so the sign is known from $d$'s parity."*

**This is wrong for $v < 0$ if you set $v = -1$.**
* Example: Let $p(v, w) = v^3 + w^3$ ($d = 3$) at $(v, w) = (-2, 1)$, where $p(-2, 1) = -7 < 0$.
* To map $v < 0$ to $\tilde{v} = -1$, you divide every variable in $S$ by **$|v| = -v > 0$**:
  $$p(u, v_1, \dots, v_m) = |v|^{d} \, p\!\left(u, \frac{v_1}{|v|}, \dots, -1, \dots, \frac{v_m}{|v|}\right).$$
  Because $|v|^d > 0$ **for every degree $d$ (even or odd)**, **NO atom sign flips.**
* You only get a $(-1)^d$ sign flip if you divide by $v < 0$ itself (which maps $v$ to $+1$, **not** $-1$, and negates the other coordinates). Doing both ($v = -1$ *and* flipping odd-degree signs) **double-flips** and produces wrong answers on every odd-degree homogeneous constraint.

### Exact Soundness & Completeness Conditions
Suppose every atomic polynomial $p_i(u, S)$ is homogeneous of degree $d_i$ in $S = \{v_1, \dots, v_m\}$ (treating variables $u \notin S$ as degree $0$). Pick $v \in S$ and split into $v > 0$ (set $v = 1$, no sign flips), $v < 0$ (set $v = -1$, no sign flips), and $v = 0$ (set $v = 0$, recurse on $S \setminus \{v\}$):
1. **Strict vs. non-strict relations:** **Unconditionally sound and complete for all six relations ($=, \neq, <, \le, >, \ge$)**, because multiplication by $|v|^{d_i} > 0$ is a strict order automorphism of $\mathbb{R}$.
   * *Free optimization:* If every atom has **even** degree in $S$ (e.g., Case 8, degree $4$), $p_i(u, -S) = p_i(u, S)$, so the $v < 0$ branch is identical to $v > 0$ and can be dropped (2 branches instead of 3).
2. **Quantifier blocks (crucial restriction):** Splitting on $v \in S$ is **sound and complete if and only if $v$ lies in the outermost block of $S$** (either $v$ is free, or $v$ belongs to the outermost quantifier block containing any variable of $S$, with no variable of $S$ occurring in an outer block or free).
   * *Mixed quantifiers inside $S$ work when splitting on the outermost $v \in S$:* In $\forall a \exists b\, \Phi(a, b)$ with $\Phi$ homogeneous in $\{a, b\}$, splitting on $a$ gives $(\exists \tilde{b}\,\Phi(1, \tilde{b})) \land (\exists \tilde{b}\,\Phi(-1, \tilde{b})) \land (\exists b\,\Phi(0, b))$, which is exact because for any fixed $a \neq 0$, $\tilde{b} \mapsto |a|\tilde{b}$ is a bijection $\mathbb{R} \to \mathbb{R}$.
   * *Splitting on an inner variable of $S$ is UNSOUND:* You cannot split on $b$ in $\forall a \exists b\, \Phi(a, b)$, because the sign of the witness $b$ can depend on $a$.
   * Any variable $u \notin S$ (degree $0$ in $S$) may appear in any quantifier block without breaking soundness.

### Rebuilding a Region Answer as a Presentable Cone
Suppose $S$ consists of free variables (possibly with other free variables $u \notin S$), and we split on $v \in S$ (standard weights $w_j = 1$):
* Solve the $v = 1$ branch in $(u, S \setminus \{v\})$ to get $\Psi_+$, the $v = -1$ branch to get $\Psi_-$, and the $v = 0$ branch to get $\Psi_0$.
* **On $v > 0$:** Homogenize every polynomial $q(u, \tilde{S}')$ in $\Psi_+$ **with respect to $S' = S \setminus \{v\}$ only** ($d = \deg_{S'}(q)$), using $v$ as the homogenizing variable:
  $$H_d(q)(u, v, S') := v^d \, q\!\left(u, \frac{S'}{v}\right).$$
  Because $v^d > 0$, every atom $q \sigma 0$ translates verbatim to $H_d(q)(u, v, S') \sigma 0$, and every indexed root $\tilde{v}_k = \operatorname{Root}_r(h(u, \tilde{S}'))$ translates to $v_k = \operatorname{Root}_r(H_d(h)(u, v, S'))$ with the **same** root index $r$. Conjoin with $v > 0$.
* **On $v < 0$:** Substitute $\tilde{v}_j = v_j / (-v)$ and multiply by $(-v)^d > 0$, giving $H_d(q)(u, -v, S') \sigma 0$ (literally the $S'$-homogenization with $v$ replaced by $-v$), and $v_k = \operatorname{Root}_r(H_d(h)(u, -v, S'))$ (again **same** root index $r$, since $-v > 0$ preserves root order). Conjoin with $v < 0$.
* **On $v = 0$:** Conjoin $v = 0$ with $\Psi_0$ (recursively reconstructed).
* **Presentation:** If $\Psi_+$ and $\Psi_-$ homogenize to identical formulas (common for even-degree cones), merge $(v > 0 \land \tilde{\Psi}_+) \lor (v < 0 \land \tilde{\Psi}_-)$ into $v \neq 0 \land \tilde{\Psi}_+$, and pass to the formula simplifier.

### Weighted Homogeneity: Worth Building Now?
* **For quantified blocks $S$ (decision / QE, no cone reconstruction):** **Yes—trivial and worth it.** Positive integer weights $w \in \mathbb{Z}_{>0}^{|S|}$ are found in the right nullspace of the exponent-difference matrix. Setting $\lambda = |v|^{-1/w_v} > 0$ gives bijections $v_j \mapsto |v|^{w_j / w_v} v_j$ for all quantified $v_j \in S$, with zero sign flips and zero fractional powers in the reduced formula.
* **For free-variable regions (cone reconstruction):** **No—restrict to $w_v = 1$ (or $w_v \mid w_j$ for all free $v_j \in S$).** Otherwise substituting $\tilde{v}_j = v_j / |v|^{w_j / w_v}$ introduces fractional radicals that cannot be cleared into a polynomial Tarski formula without auxiliary variables.

### Sources
There is no single canonical CAD paper specifically proving the 3-case cone-reconstruction / mixed-quantifier theorem for general CAD; in the QE literature, dehomogenization by setting one variable to $\pm 1$ and $0$ is standard algebraic preprocessing folklore. Note the distinct, newer line of research on **projective delineability** inside CAD projection itself (*A. Le Gluher, P. Spaenlehauer / M. England et al., "On Projective Delineability", arXiv:2411.13300, 2024; and "Projective Delineability for Single Cell Construction", CEUR-WS Vol. 4116, 2025*), which uses homogenization of univariate fibres to drop leading coefficients from CAD projections.

---

## Q6. Why QEPCAD B Solves All Eight Cases in 0.1–29 s (and What the Draft Misses)

**Verdict:** The draft focuses almost exclusively on *algebraic arithmetic cost per cell* (§6.1–6.3), while **missing at least four cell-count and lifting-elimination engines** that explain most of QEPCAD B's $10\times$–$1000\times$ advantage:

1. **Partial CAD with Trial Evaluation and Priority Lifting** (*G. E. Collins, H. Hong, "Partial cylindrical algebraic decomposition for quantifier elimination", J. Symbolic Comput. 12(3), pp. 299–328, 1991* — *exact algorithm number unverified from primary text*):
   * Evaluates quantifier-free subformulas as soon as enough variables are assigned (e.g., $x > 0, y > 0$ in Case 5 immediately kills 75% of the plane before $z$ is touched; $y > x^2$ in Case 1 satisfies the disjunction on half the plane).
   * For quantified blocks (like $\forall a \forall b \forall c$ in Case 8), uses a **priority queue that lifts rational sector samples BEFORE algebraic section samples**. The instant a single rational point $(a, b, c) \in \mathbb{Q}^3$ falsifies $P(M, a, b, c) \le 0$, the entire $M$-cell is proven FALSE and **every algebraic section above it is pruned without running a single algebraic fibre**.
2. **Equational Constraint (EC) *Lifting* Reduction & Multiple ECs** (*S. McCallum, ISSAC 1999; C. W. Brown, SIGSAM Bull. 2003; M. England, R. Bradford, J. H. Davenport, "Cylindrical algebraic decomposition with equational constraints", J. Symbolic Comput. 100, pp. 38–71, 2020*):
   * Cases 1, 2, 3, 5, 6 have 1 explicit EC, and Case 7 has 2 explicit ECs.
   * §3 uses ECs to reduce *projection*, **not lifting**. With EC lifting reduction (**Variety sub-CADs**, *D. J. Wilson, R. J. Bradford, J. H. Davenport, M. England, "Cylindrical algebraic sub-decompositions", Math. Comput. Sci. 8(2), pp. 263–288, 2014, Algorithms 1–2*), at the level of an EC $f = 0$, you **only lift with respect to $f$** and **immediately discard all sectors of $f$**. In Cases 1, 3, and 7, $f$ is **linear in $z$**—lifting only $f$ produces **at most 1 section per 2D cell** (a rational function of $x, y$, zero degree increase).
   * In Case 7 ($x^2 + y^2 + z^2 = 2 \land xy + z = 1$), propagating the resultant of the two ECs gives a **second implicit EC in $(x, y)$** (*England, Bradford, Davenport, JSC 2020, Section 2.5*), collapsing the 3D problem onto a 1D curve.
3. **Brown's Projection Operator & Validated-Numeric Lifting** (*C. W. Brown, JSC 2001; ACM SIGSAM Bull. 2003*):
   * QEPCAD B defaults to Brown's projection (strictly smaller than Lazard's on well-oriented inputs) and uses validated floating-point/interval arithmetic in lifting before falling back to exact SACLIB algebraic arithmetic.
4. **Simple Rational Sample Points** (*Collins & Hong, JSC 1991*):
   * For every sector $(a, b)$, QEPCAD B picks the **simplest binary rational** (smallest denominator / power of 2, preferring $0$ and integers) inside $(a, b)$, preventing denominator growth down the stack.
5. **No unpruned reversed-order full-lifting verifier:** On Cases 2, 5, 6, 7, REZANOVA's verifier alone accounts for 42%–100% of the budget.

---

## Q7. Superior Advanced Machinery & Other Profile Findings (Within §1)

All of the following are 100% exact, deterministic, zero-external-crate, and compatible with §1:

### 1. Open / 1-Layered Sub-CAD for Closed-Universal and Open-Existential Blocks (Crushes Case 8)
* **Theorem:** Let $\Phi(u, x)$ be an **open** quantifier-free formula in $x \in \mathbb{R}^m$ (built from $<, >, \neq$ with $\land, \lor$), and $\neg\Phi$ its dual **closed** formula ($\le, \ge, =$ with $\land, \lor$). Because every nonempty open subset of $\mathbb{R}^m$ intersects at least one full-dimensional open cell (all sectors) of a sign-invariant CAD of $\mathbb{R}^m$, $\exists x\, \Phi(u, x)$ (and dually $\forall x\, \neg\Phi(u, x)$) is decided **exactly** by lifting **sectors only** in $x$.
* **Impact on Case 8 (IMO 2006 P3):** $\forall a \forall b \forall c\, [P(M, a, b, c) \le 0]$ is a closed universal block in $(a, b, c)$. Lifting **sectors only** in $(a, b, c)$ means **every $(a, b, c)$ sample point is 100% rational**—zero algebraic towers above $M$, zero algebraic fibres in $(a, b, c)$. Combined with even-degree homogeneity (§6.5, 2 branches: $c = 1$ and $c = 0$), Case 8 drops from a 4-variable timeout to a 2-variable rational-sample problem solved in milliseconds.
* *Citations:* S. McCallum, *The Computer Journal* 36(5), pp. 432–438, 1993; A. Strzeboński, *J. Symbolic Comput.* 29(3), pp. 471–480, 2000; generalized as **$\ell$-layered sub-CADs** in D. J. Wilson, R. J. Bradford, J. H. Davenport, M. England, *Math. Comput. Sci.* 8(2), pp. 263–288, 2014, Definition 4 & Algorithm 3.

### 2. Variety Sub-CADs & Fast Linear-Fibre Short-Circuit (Crushes Cases 1, 2, 3, 5, 6, 7)
* Pure lifting-phase change (no change to Lazard projection): when a conjunction implies $f = 0$ at level $k$ (not nullified at $\alpha'$), lift **only the roots of $f$** and **never lift over sectors of $f$**.
* **Linear-fibre short-circuit:** Never feed a degree-1 fibre $a(\alpha') x_k + b(\alpha') = 0$ into root isolation or number-field factoring! On $a(\alpha') \neq 0$, its unique root $x_k = -b(\alpha')/a(\alpha')$ lies in the **same field $\mathbb{Q}(\alpha')$** with zero degree increase.

### 3. Exact Linear-EC Substitution Before CAD
* Cases 1, 3, 6, 7 all have an explicit linear equation in one variable:
  * Case 1: $(x+y)z = 1 - xy$
  * Case 3: $(xy+x+y)z = -xy$
  * Case 6: $2y = 3xz - z^3$ (pure polynomial substitution—no denominator)
  * Case 7: $z = 1 - xy$ (pure polynomial substitution—drops 3D directly to 2D)
* Even with Virtual Substitution deferred to W3, a 10-line exact linear-equation case split ($a = 0$ vs. $a \neq 0$ with $v = -b/a$ cleared of denominators) is trivial, 100% exact, and collapses dimension by 1 on four of the eight benchmark cases.

### 4. Look-Ahead Beyond W2d (W3/W4 Context)
* **Local projections:** A. Strzeboński, "Cylindrical algebraic decomposition using local projections", *J. Symbolic Comput.* 76, pp. 36–64, 2016 (projects only active polynomials per cell—huge win on disjunctions).
* **TTICAD:** R. Bradford, J. H. Davenport, M. England, S. McCallum, D. Wilson, "Truth table invariant cylindrical algebraic decomposition", *J. Symbolic Comput.* 76, pp. 1–35, 2016 (exploits ECs inside disjunctions).
* **CAlC:** E. Ábrahám, J. H. Davenport, M. England, G. Kremer, *J. Log. Algebr. Methods Program.* 119, 100633, 2021 (already planned for W3—strong choice).
* **Thom Encodings** (*M. Coste, M.-F. Roy, JSC 1988*): **Do not adopt** for CAD lifting. Isolating intervals + QIR + validated numerics decisively outperform Thom encodings on 3–5 variable CADs because Thom encodings require signs of all derivatives and cannot use fast 64-bit box evaluation.

### 5. Rule 2 Determinism Audit Hazard
Rule 2 requires identical output **and identical work count** across native 64-bit limbs and WASM 32-bit limbs. Audit `algebraic/refine.rs` and the big-integer cost meter: if work units charge per-limb multiplications rather than canonical bit-length functions, or if precision jumps align to limb boundaries, W2d's caching and QIR paths will silently diverge in work count between native and WASM.

---

## Priority Reading Order for §11

1. **Strzeboński & Tsigaridas (ISSAC 2011 & ISSAC 2012)** — *Highest priority.* Replaces the $O(N^{10})$ norm bottleneck with $O(N^7)$ direct extension-field Descartes and shows how to avoid primitive elements altogether.
2. **Collins & Hong (JSC 1991)** — *Essential.* Partial CAD, trial evaluation, simple rational samples, and sector-before-section priority lifting.
3. **Strzeboński (JSC 2006)** — *Essential.* Blueprint for box-first validated numeric signs + exact symbolic fallback.
4. **England, Bradford, Davenport (JSC 2020) + Wilson, Bradford, Davenport, England (MCS 2014)** *(not yet in §11—add both)* — Variety sub-CADs, EC lifting reduction, and $\ell$-layered / open CAD.
5. **del Río & England (CASC 2022)** *(not yet in §11—add)* + **Brown (ISSAC 2004 tutorial)** — Supersedes `sotd` (Dolzmann–Seidl–Sturm 2004) for cheap variable-order ranking.
6. **Abbott (ACM CCA 2014)** — Already implemented; skim only to verify QIR failure/fallback edge cases.
7. **Lower priority for W2d:** Brown (JSC 2001) (projection is out of scope per §8), England et al. (ICMS 2014) (specific to incremental RegularChains TTICAD), Waldschmidt (2000) (Liouville zero tests are being retired).