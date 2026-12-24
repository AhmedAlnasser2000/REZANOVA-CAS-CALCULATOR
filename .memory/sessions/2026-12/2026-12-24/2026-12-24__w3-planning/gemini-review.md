# REZANOVA W3 Review: Letters, Quantifiers, and Proofs

**Date:** 2026-12-24  
**Scope:** Soundness and completeness audit of §4 (Parts A–D), superior exact machinery, build-order and dependency analysis, detailed answers to §5 (Questions 1–16), ten adversarial problems with exact complete answers, and verified literature references.

---

## 1. Soundness and Completeness Failures in §4

Five concrete design defects in §4 can produce **wrong**, **incomplete**, or **impossible** answers while passing exact arithmetic.

### 1.1 A5 (Multiple Constants): Fiber-Crossing and Silent Division by Zero
A5 locates constants sequentially by replacing the outermost constant $p_1$ with a rational sample $q_1 \in (l_1, u_1)$ before locating $p_2$. A rational sample $q_1$ preserves the combinatorial stack over $(l_1, u_1)$ only as $p_2$ moves along the continuous sections $\theta_i(p_1)$, **never** at a fixed numerical value $p_2 = c_2$. Moving horizontally from $(c_1, c_2)$ to $(q_1, c_2)$ crosses projection curves in $(p_1, p_2)$-space.

* **Wrong sign (concrete example):** Solve $(2\pi - 2e - 1)x \gt 0$ for $x$. The 1D projection $P_1(p_1) = 2p_1 - 1$ has its only root at $1/2 \notin (3, 4)$. Choosing $q_1 = 7/2 \in (3, 4)$ places the critical value of $p_2$ at $3 \gt e$, yielding $2q_1 - 2e - 1 \gt 0$ and the **wrong** answer $x \gt 0$ (true: $2\pi - 2e - 1 \approx -0.1534 \lt 0$, so $x \lt 0$).
* **False termination / division by zero (and silent violation of "no Schanuel"):** Solve $(\ln 4 - 2\ln 2)x = a$. Picking any rational $q_1 \in (l_1, u_1)$ gives $q_1 \neq \ln 2$, so $2q_1 \neq \ln 4$. Certified-digit comparison **terminates**, declares $\ln 4 - 2\ln 2 \neq 0$, and outputs $x = \frac{a}{\ln 4 - 2\ln 2}$ (dividing by $0$). The same happens if an unknown algebraic relation $Q(\pi, e) = 0$ holds: A5 returns a wrong answer instead of refusing.

### 1.2 A3 (Solution Formulas): Evaluating Non-Projection Candidates or Pruned Cells at One Sample Point
A3 item 4 states that *"where a sign is constant on every cell, one exact evaluation for each cell proves the choice"*, while item 3 introduces border factors, discrimination-polynomial factors, and derivatives $p'$ that are **not** in the CAD's projection set. A polynomial outside the projection set can change sign inside a cell:

* **Concrete example:** On a 1D CAD for $p(a) = a^2 - 1$, the cell $(-1, 1)$ has sample $a = 1/2$. The derivative $p'(a) = 2a$ evaluates to $+1$ at the sample, yet vanishes and changes sign at $a = 0 \in (-1, 1)$.
* The same failure occurs if early truth propagation pruned lifting in a **letter** variable (leaving a coarse cylinder $\{a \lt 0\} \times \mathbb{R}_b$ on which a polynomial in $(a, b)$ is not sign-invariant).

### 1.3 Part B Row 8 + C1: Over-Approximating $m = \ln(1 + r)$
Keeping only $1 + r \gt 0$ and $\operatorname{sgn}(m) = \operatorname{sgn}(r)$ drops strict concavity ($\ln(1 + r) \lt r$ for $r \neq 0$) and monotonicity:

* **Impossible case:** For $(1 + r)^t = e \land r t \le 1$, Row 8 emits a solution case $r \gt 0 \land \ln(1 + r) \ge r$, which is empty.
* **Wrong Boolean answer under C1:** $\exists r \gt 0,\; \exists t \gt 0: (1 + r)^t = e \land r t \le 1$ is **false** ($r / \ln(1 + r) \gt 1$ for all $r \gt 0$). Abstracting to $\exists r \gt 0,\; \exists m \gt 0,\; \exists t \gt 0: m t = 1 \land r t \le 1$ is witnessed by $(r, m, t) = (1, 2, 1/2)$ and returns **true**.

### 1.4 A4 (Case Joining): One-Way Satisfaction Loses Positive-Dimensional Boundary Solutions
A4 joins neighbouring cases *"when the values of one also satisfy the other, exactly."*

* **Concrete example:** $a x + b y = a,\; b x + a y = b$. For $a^2 \neq b^2$, the unique solution is $(1, 0)$. On $a = b \neq 0$, the solution set is the entire line $x + y = 1$; on $a = -b \neq 0$, $x - y = 1$; on $a = b = 0$, $\mathbb{R}^2$. Because $(1, 0)$ satisfies every boundary equation identically, one-way satisfaction merges all boundaries into $(1, 0)$ and drops infinitely many solutions.

### 1.5 Part B Rows 5 and 7: Letter-Scaled Arguments Degenerate to a Single Point
* For $\sin(a x) + \cos(a x) = b$, replacing $\sin(ax), \cos(ax)$ by $s^2 + c^2 = 1$ allows $(s, c)$ to range over the entire circle even when $a = 0$, where only $(0, 1)$ is reachable.
* For $e^{a x} + e^{2 a x} = b$, substituting $t = e^{a x} \gt 0$ divides by $a = 0$ at the end and fails to collapse $t$ to $1$ when $a = 0$.

---

## 2. Simpler, Cheaper, and Superior Exact Machinery

1. **Symmetry Reduction Before CAD (Solves Your Three Hardest Benchmarks in Milliseconds).**
   Two of the three problems that timed out or hit the work limit in §3 — $x + y + z = a,\; xy + yz + zx = b,\; xyz = c$; $\exists x \exists y \exists z: x + y + z = 0 \land x^2 + y^2 + z^2 = 1 \land xyz = a$; and T4 (symmetric in $b, c$) — are **$S_k$-invariant in the unknowns**. Detecting permutation symmetry in unknowns $(x_1, \dots, x_k)$ and rewriting in elementary symmetric polynomials $(e_1, \dots, e_k)$ plus the real-root condition on $T^k - e_1 T^{k-1} + \dots + (-1)^k e_k = 0$ (via Hermite's quadratic form / Sylvester–Habicht sign conditions) is 100% exact and general. It turns 6-variable CADs into 1-variable degree-3 discriminants and reduces T4 to a single quadratic.

2. **Brown–McCallum Improved Lazard Projection ($P_{BM}$) + Multiple Equational Constraints (MEC).**
   Upgrading raw McCallum–Parusiński–Paunescu (2019) to **Brown & McCallum (2020)** eliminates trailing coefficients whenever $\operatorname{lc}(p)$ vanishes only at finitely many points (or nowhere). Pairing it with **Lazard-style MEC and curtain handling** (Davenport, Nair, Sankaran & Uncu 2023; enhanced in Davenport, England & McCallum 2026) cuts the doubly-exponential projection exponent by the number of independent equations — directly replacing raw A2 on multi-equation systems.

3. **Poly-Algorithmic VTS + CAD Front-End.**
   Putting linear and quadratic **Virtual Term Substitution** (Weispfenning 1997; Košta 2016; poly-algorithmic VTS + Lazard CAD in Davenport, Tonks & Uncu 2023) in front of CAD handles A1's linear elimination, Part B's quadratic auxiliary equations ($t^2 = u,\; t \ge 0$), and degree $\le 2$ quantifiers uniformly.

4. **Brown's `SIMPLECAD` Before A3 Set-Covering.**
   Running `SIMPLECAD` (Brown 2001, §4.2) deletes redundant projection factors from the truth-invariant CAD tree in $O((N + kn + |P|^2)|P|)$ time *before* A3 searches for minimal sign formulas, shrinking both formula search and output size.

5. **Generic RUR / Parametric Hermite for Open Generic Cells of Parametric Systems.**
   For generically zero-dimensional systems, **Parametric Hermite matrices** (Le & Safey El Din 2022; with inequalities in Gaillard & Safey El Din 2024) and **Generic Rational Univariate Representation** (Corniquel 2026) compute the generic parametrization and discriminant variety $W$ without doubly-exponential CAD projection of the unknowns; CAD is then confined to the smaller letter space $\mathbb{R}^t$ and recursive boundary strata $W$.

6. **Compositional CAD / CAlC Proof Certificates for D1.**
   Instead of re-decomposing the problem from scratch in the checker, emit a **witnessed cell/covering tree** (Kremer 2022; Nalbach, Ábrahám, Specht, Brown & Davenport 2023/2024) carrying pre-isolated root intervals/balls and exact cell-boundary witnesses so the checker performs zero projection, zero factorization, and zero root isolation.

---

## 3. Cutting and Ordering of Parts A–D

The planned order **A $\to$ B $\to$ C $\to$ D** has **three forward dependencies** that will force rework or hit the 20B work limit early:

1. **D3 (unified algebraic number representation) is needed before A2/A3/A5.** Building multi-letter CAD evaluation, case joining (A4), and constant isolation (A5) on multiple incompatible algebraic-number representations and unifying them at the very end guarantees duplicated code and subtle equality/ordering bugs.
2. **C2 (linear/quadratic VTS) and C3 (multiple equational constraints) are needed before A2 and B.** Part B turns 1-variable radical/absolute-value problems into 3- to 4-variable quadratic systems — your own measurement in §3 already showed $|x - a| + |x - b| \le c$ taking **126 s** in CAD without VTS/MEC. Without C3, A2 also stalls on 2–3 equation systems with letters.
3. **D1's certificate format should be designed alongside A2/C3.** Re-decomposing near-limit problems in today's checker doubles the work cost and will push newly solved problems past the 20B budget.

### Recommended Build Order
1. **Stage 0:** D3 (unified simple-field algebraic numbers) + Brown–McCallum (2020) $P_{BM}$ projection upgrade.
2. **Stage 1:** C2 (linear + quadratic VTS) + C3 (Lazard MEC + curtain handling) + $S_k$ unknown-symmetry reduction.
3. **Stage 2:** Part A (A1, A2 via Stage 1, `SIMPLECAD` + sound A3, sound A4, joint-box A5) + Part B (with guarded transcendental verification for Row 8).
4. **Stage 3:** C1 (quantifiers over Part B with strict atomic semantics) + D1 (compositional CAD/CAlC proof certificates) + C4/D2 (CAlC for UNSAT/decision and singular/unbounded emptiness; NuCAD only if alternating-quantifier benchmarks demand it).

---

## 4. Detailed Answers to §5 (Questions 1–16)

### Question 1: Order; Should C2 Come Before Part B?
**Yes — move C2 (linear + quadratic VTS), C3 (MEC), and D3 before Part A2 and Part B.** For $|x - a| + |x - b| = c$, branch-splitting linear $|u|$ reduces the problem to linear constraints, which linear VTS eliminates in microseconds without invoking CAD. For $\sqrt{x + a} + \sqrt{x + b} = c$, quadratic VTS eliminates the auxiliary radical variables $t_1, t_2$ directly instead of feeding a 3-variable CAD.

### Question 2: Is There One Known Method Replacing Several Pieces?
No single algorithm replaces all four parts cleanly, **but two unifications cut the architecture in half**:
* **Poly-algorithmic VTS + Lazard MEC-CAD** (Davenport, Tonks & Uncu 2023; Davenport, Nair, Sankaran & Uncu 2023; Davenport, England & McCallum 2026) unifies A1, A2, Part B's auxiliary quadratic equations, C2, and C3.
* **CAlC** (Ábrahám, Davenport, England & Kremer 2021) simultaneously serves C4 (decision problems), D2 (singular/unbounded emptiness), and D1 (conflict-driven UNSAT proof certificates).

### Question 3: A1 — Completeness, Exactness, Branch Explosion, Variable Order
* **Completeness & exactness:** For polynomial equations, disequations ($\neq$), and real inequalities, replacing $g x + h = 0$ by $(g \neq 0 \land x = -h/g) \lor (g = 0 \land h = 0)$ and clearing denominators in a degree-$k$ row by $g^k$ (equations, disequations, and even-degree inequalities) or $g^{k+1}$ (odd-degree inequalities) is **sound and complete** over $\mathbb{R}$ (since $g^{2m} \gt 0$ for all $g \neq 0$) and for equations/disequations over $\mathbb{C}$ (since $g^k \neq 0$). One boundary detail: if $g = 0 \land h = 0$ leaves $x$ absent from all other rows, explicitly record $x$ as **free** ($\mathbb{R}$ or $\mathbb{C}$).
* **Branch explosion:** **Yes, $2^m$ blowup occurs on ordinary systems.** A generic $m \times m$ symbolic linear system $A(a)x = b(a)$ generates up to $2^m$ pivot branches, and eliminating via $g$ containing *other unknowns* inflates degrees rapidly in remaining rows.
* **Preventive ordering:**
  1. Eliminate unknowns with $g \in \mathbb{Q}^\times$ first (zero branching).
  2. Solve maximal **linear-in-unknowns subsystems** as a block via fraction-free Bareiss elimination (or rank/determinant splitting), not one equation at a time.
  3. Among remaining linear equations, prefer $g$ containing **only letters** (automatically disjoint parameter branches), minimizing $\deg(g)$ and number of distinct irreducible factors.
  4. Refuse A1 elimination when $g$ contains other unknowns and substituting $-h/g$ raises the degree of another equation above $2$; pass those directly to C3 (MEC-CAD).

### Question 4: A1 — Cheapest Exact Way to Unite Overlapping Branches
Do **not** disjointify constructible sets algebraically pairwise (the bottleneck in Chen et al. 2007). Instead:
1. Collect the union of all letter-only polynomials appearing in the branch conditions across the overlapping branches.
2. Build **one single Lazard CAD ($P_{BM}$) of the letter space alone** (no unknowns remain, so dimension is only 1–4).
3. On each letter-space cell sample $s$, evaluate which branches are active and merge their exact solution lists.
4. Run `SIMPLECAD` + A3 once on the unified cell-to-answer table.

This is strictly cheaper than algebraic constructible-set disjointification and immediately produces the disjoint cell map A3 needs.

### Question 5: Cheapest Exact Method for T4 and Vieta ($x+y+z=a,\; xy+yz+zx=b,\; xyz=c$)
* **Vieta ($x + y + z = a,\; xy + yz + zx = b,\; xyz = c$):** Symmetry reduction recognizes $e_1 = a,\; e_2 = b,\; e_3 = c$, so $\{x, y, z\}$ are the three real roots of $P(T) = T^3 - aT^2 + bT - c$. With $\Delta = a^2b^2 - 4b^3 - 4a^3c - 27c^2 + 18abc$:
  * $\Delta \gt 0$: all 6 permutations of the 3 distinct real roots of $P$;
  * $\Delta = 0 \land a^2 \neq 3b$: the 3 permutations of $(r_d, r_d, r_s)$ with $r_d = \frac{9c - ab}{2(a^2 - 3b)}$ and $r_s = a - 2r_d$;
  * $\Delta = 0 \land a^2 = 3b$: the single triple $(a/3, a/3, a/3)$;
  * $\Delta \lt 0$: no real solution.
  *(The same trick solves your other timed-out problem $\exists x \exists y \exists z: x + y + z = 0 \land x^2 + y^2 + z^2 = 1 \land xyz = a$ instantly: $e_1 = 0,\; e_2 = -1/2,\; e_3 = a \implies T^3 - \frac{1}{2}T - a$ has 3 real roots $\iff 4(\frac{1}{2})^3 - 27a^2 \ge 0 \iff |a| \le \frac{1}{3\sqrt{6}}$.)*
* **T4:** Two exact millisecond routes:
  1. **Symmetry + quadratic VTS:** Set $s = b + c,\; p = bc$ ($s^2 \ge 4p$). Eliminate $p = 2Rh$ linearly. Heron's formula becomes a single quadratic in $u = s^2$:
     $$Q(u) = (u - a^2)(a^2 + 8Rh - u) - 4a^2 h^2 = 0, \qquad u \in [\max(a^2, 8Rh),\, a^2 + 8Rh),\; u \gt a^2.$$
     The vertex $u^* = a^2 + 4Rh \in (a^2, a^2 + 8Rh)$ has $Q(u^*) = 4h^2(4R^2 - a^2) \ge 0 \iff 2R \ge a$; the larger root satisfies $u_+ \ge 8Rh \iff 4Rh \le a^2 \lor 8Rh \ge 4h^2 + a^2$. One quadratic VTS step yields $2R \ge a \land (8Rh \ge 4h^2 + a^2 \lor 4Rh \le a^2)$ with all boundaries included.
  2. **General fallback (without symmetry):** Eliminate $c = 2Rh/b$ ($b \gt 0$) via A1, leaving a single unknown $b$ in a biquadratic (quadratic in $b + 2Rh/b$), solved by 1-variable CAD or quadratic VTS.

### Question 6: A3 — Multi-Group Soundness, Candidate Order, Derivatives vs. Numbered Roots
* **Multi-group soundness:** Generalizing Hong (1992) and Brown (1999) from $\{T, F\}$ to $k$ answer groups $\{G_1, \dots, G_k\}$ via one-vs-rest set cover (with the largest/hardest group as `"otherwise"`) is **sound**, **provided every candidate polynomial $q$ is verified to be sign-invariant on every CAD cell** (not merely evaluated at one sample point). For any $q$ outside the projection set (border factors, discrimination factors, derivatives), you must either augment the CAD with $q$ or prove via resultants/root-counting that $q$ has no zero on any cell where its sign is used.
* **Candidate order improvements:**
  1. Put **input polynomials in the letters alone** first.
  2. Run **Brown's `SIMPLECAD`** before candidate selection.
  3. Order border/discrimination factors by **low degree and sparsity** rather than putting all high-degree generalized discriminant factors (Yang & Xia 2005) ahead of simple projection factors.
* **Derivatives vs. numbered roots:** For polynomials of degree $\le 4$ and 1st/2nd derivatives, sign conditions (Thom encoding) are much easier to read (e.g., T5's $L = 8pr - 9q^2 - 2p^3$). Beyond degree 4 or depth $\ge 2$ derivatives, indexed root expressions ($\operatorname{root}_k(p)$) are far clearer to a human.

### Question 7: A3 with Early Truth Propagation / "Undetermined" Signs
Distinguish two distinct cases:
* **Unevaluated sign on a leaf cell of the letter CAD:** $q$ is sign-invariant on the cell; just evaluate $q(s_C)$ lazily.
* **Pruned subtree in the letter variables (coarse cylinder cell):** Higher-level polynomials are **not** sign-invariant on $C$. Brown's `"undetermined"` (`?`) encoding is **sound** only if `?` is treated as compatible with **all** of $\{-, 0, +\}$ — meaning no literal on $q$ can either claim $C$ or exclude $C$. Whenever two cells in different answer groups cannot be separated without a polynomial marked `?` on one of them, **you must refine/split that pruned cell**.

### Question 8: A4 — Avoiding Vanishing Denominators; General Rule for Coinciding Roots on a Boundary
* **Avoiding vanishing denominators:** Given all linear-in-$x$ ideal elements $g_i(a) x + h_i(a) = 0$ from the input and Gröbner basis, the pairs $(g, h)$ form a syzygy module over $\mathbb{Q}[a]$. Check first whether $1 \in \langle g_1, \dots, g_m \rangle$ (which yields a denominator-free representation $x = -\sum u_i h_i$ — e.g., $x - y = 0$ in T3); otherwise choose the generator whose leading coefficient $g_i(a)$ vanishes on the fewest active parameter cells. For generic systems, **Corniquel's Generic RUR with multiplicities** (2026) keeps uniform rational denominators across the whole non-degenerate locus.
* **General rule for coinciding roots on any boundary (any degree $n$, any multiplicity pattern):**
  Use the **subresultant chain of $f(a, x)$ and $f'(a, x)$** iteratively:
  1. On a boundary cell where principal subresultants $s_0 = \dots = s_{r-1} = 0$ and $s_r \neq 0$, the subresultant polynomial $G_1(a, x) = S_r(a, x)$ equals $\gcd(f, f')$ up to a non-vanishing factor in $\mathbb{Q}[a]$.
  2. Iterating $G_{j+1} = \gcd(G_j, G_j')$ via subresultants on the cell gives the exact **Yun square-free decomposition** $f = c(a) \prod_{m \ge 1} H_m(a, x)^m$, where $H_m$ isolates **exactly the roots of multiplicity $m$**.
  3. Whenever a multiplicity class $m$ has a unique root ($\deg_x H_m = 1$), $H_m$ gives that root **rationally** in the letters; whenever $\deg_x H_m = 2$ (e.g., two double roots in a quartic), $H_m$ gives them by a quadratic formula instead of naming roots of degree $n$.

### Question 9: A5 — Soundness for One Constant vs. Several Constants
* **One provably transcendental constant** ($\pi, e, \ln 2$): **Sound** if (i) $p$ is outermost, (ii) no root of $P_1(p)$ lies in $(l, u)$, (iii) $p$ stays symbolic in every output expression (never replaced by the rational sample $q_1$), and (iv) no Part B rule introduces a second independent copy of the same constant (e.g., $\sin(\pi x) = 0$ must tie $\pi$ to the period $2\pi$).
* **Several constants:** **Unsound as written** (see §1.1).
* **Exact, sound replacement (joint certified box):** Keep $(p_1, \dots, p_k)$ outermost and compute the projection sets $P_k, \dots, P_1$. Narrow a **joint rational box** $B = \prod_{i=1}^k (l_i, u_i) \ni (c_1, \dots, c_k)$ until outward-rounded interval evaluation proves $0 \notin g(B)$ for **every** $g \in \bigcup_{j=1}^k P_j$. Because $B$ is connected and avoids every projection hypersurface, $B$ lies wholly inside a single $k$-dimensional sector cell, so **any** rational $(q_1, \dots, q_k) \in B$ is provably in the exact same cell as $(c_1, \dots, c_k)$. If any algebraic relation $g(c_1, \dots, c_k) = 0$ holds, $0 \in g(B)$ persists forever and the solver refuses cleanly at the work limit without assuming Schanuel's conjecture. (Normalize known identities like $\ln 4 = 2\ln 2$ beforehand so solvable inputs are not needlessly refused.)

### Question 10: Exact Boundaries vs. Counting Methods
For generically zero-dimensional systems, **Discriminant Variety (Lazard & Rouillier 2007) + Parametric Hermite / Generic RUR (Le & Safey El Din 2022; Gaillard & Safey El Din 2024; Corniquel 2026)** is much faster than full CAD on the open complement $\mathbb{R}^t \setminus W$, because the CAD is built only on the $t$-dimensional **letter space** using $W$ as input. On each irreducible boundary component $w_i = 0$ of $W$:
* Eliminate a letter if $w_i$ is linear in some letter, or add $w_i = 0$ as an equational constraint and recurse;
* Switch to **Lazard MEC-CAD** (C3) on boundary strata where fiber dimension jumps ($\dim \gt 0$) or $w_i$ has high degree/singular intersections — that is where Lazard CAD handles curtains cleanly without ad-hoc algebraic casework.

### Question 11: Part B Table Audit
* **$\sqrt{u} \to t^2 = u,\; t \ge 0$:** Exact over $\mathbb{R}$ in positive quantifier-free contexts. **Trap 1:** Never rewrite $\sqrt{uv} \leftrightarrow \sqrt{u}\sqrt{v}$ (loses $u, v \lt 0$ one way, adds them the other). **Trap 2:** Unsound under negation/$\Rightarrow$/$\forall$ without domain guards (see Q13). **Trap 3:** Invalid over $\mathbb{C}$.
* **$\sqrt[3]{u} \to t^3 = u$:** Exact over $\mathbb{R}$ (real cube root); invalid over $\mathbb{C}$ (principal branch has $\arg t \in (-\pi/3, \pi/3]$).
* **$|u|$:** Exact over $\mathbb{R}$ (and safe under quantifiers because $|u|$ is total on $\mathbb{R}$); invalid over $\mathbb{C}$.
* **$e^{kx} \to t = e^{gx},\; t \gt 0$:** Breaks when $g$ involves a letter that can vanish ($a = 0$ in $e^{ax} + e^{2ax} = b$) or when $x$ also appears outside the exponentials.
* **$\ln u_1, \ln u_2, \dots$:**
  * **Loses solutions** if $\ln(u_1 u_2)$ is split into $\ln u_1 + \ln u_2$ (Problem 6 below).
  * **Adds solutions** if cancelled terms drop $u_i \gt 0$ (e.g., $\ln(x - a) - \ln(x - a) = 0$ requires $x \gt a$).
  * **Fails/wrong** for nonlinear log products ($\ln(x - a)\ln(x + a) = 0$), letter coefficients ($a\ln x = b$ at $a = 0$), or disjunctions ($\ln(x - a) = 0 \lor \ln(x + a) = 0$, where $u_i \gt 0$ must stay local to each disjunct, not global).
* **$\sin x, \cos x \to s^2 + c^2 = 1$:** Wrong when the angle is $a x$ and $a = 0$ (Problem 5 below), or when $x$ also appears in range inequalities ($0 \le x \le \pi$).
* **$(1 + r)^t \to m = \ln(1 + r)$:** Loses $r = -1$ when $0^t = 0$ ($t \gt 0$); emits **impossible cases** in parametric solving; produces **wrong truth values** under $\exists$ in C1 (Problems 3 and 4 below).

### Question 12: Row 8 — Which Facts Prevent Impossible Conditions?
**No finite list of polynomial relations in $(r, m)$ completely characterizes $m = \ln(1 + r)$**, because $\ln(1 + r)$ is transcendental: for any finite set of rational/Padé bounds, a polynomial inequality $P(r, \ln(1 + r)) \gt 0$ can stay consistent with those bounds while having no real solution.

To obey REZANOVA's *"all or nothing"* and *"no unproven conjectures"* rules:
1. Add the sharpest cheap exact facts: $1 + r \gt 0$, $\operatorname{sgn}(m) = \operatorname{sgn}(r)$, strict concavity $\frac{r}{1 + r} \lt m \lt r$ ($r \neq 0$), plus monotonicity ($u_i \lt u_j \iff m_i \lt m_j$) and multiplicative identities ($\ln(u_1^p u_2^q) = p m_1 + q m_2$) across multiple logs.
2. **Mandatory post-filter:** Whenever a resulting case condition mixes a letter $r$ and $m = \ln(1 + r)$, verify its non-emptiness by finding a **certified rational witness $r_0$** (via outward-rounded interval evaluation) or proving emptiness via certified derivative/monotonicity/Taylor-model bounds. If neither succeeds within the work budget, **refuse** rather than emitting a possibly impossible case.
3. Under quantifiers (C1), **never** use an over-approximating abstraction to certify $\exists$; only use it to prove $\forall$ (or refute $\exists$).

### Question 13: Meaning of $\forall x: \sqrt{x} \ge 0$ Over $\mathbb{R}$
Four standard conventions exist (cf. Farmer's traditional partial-function semantics):
1. **Strict atomic predicates (Farmer's traditional approach):** Any atomic predicate ($=, \neq, \lt, \le, \gt, \ge$) containing an undefined term is **false**. Then $\sqrt{-1} \ge 0$ is **false**, so $\forall x \in \mathbb{R}: \sqrt{x} \ge 0$ is **false**, while $\forall x \in \mathbb{R}: (x \ge 0 \Rightarrow \sqrt{x} \ge 0)$ is **true** and $\exists x \in \mathbb{R}: \sqrt{x} \lt 0$ is **false**.
2. **Implicit domain restriction ($\forall x \in \operatorname{Dom}(\phi): \phi(x)$):** Makes $\forall x: \sqrt{x} \ge 0$ true, but breaks compositionality and De Morgan laws on disjunctions like $\forall x: (\sqrt{x} \ge 0 \lor \sqrt{-x} \ge 0)$ (whose common domain collapses to $\{0\}$).
3. **Three-valued logic (Kleene / Bochvar):** $\forall x: \sqrt{x} \ge 0$ evaluates to `undefined`.
4. **Totalized dummy values (Lean/Isabelle):** Defining $\sqrt{x} := 0$ for $x \lt 0$ makes $\sqrt{-1} = 0$ true — unacceptable in a calculator.

**Least surprising and cleanest for REZANOVA:** **Convention 1 (strict atomic predicates)**, paired with an explicit domain note in the UI (*"False over $\mathbb{R}$: $\sqrt{x}$ is undefined for $x \lt 0$; holds for all $x \ge 0$"*). Classical logic ($\neg \forall x \phi \equiv \exists x \neg \phi$, $A \Rightarrow B \equiv \neg A \lor B$) stays completely intact, and every atomic relation $R(t_1, \dots, t_k)$ compiles cleanly to $\operatorname{def}(t_1) \land \dots \land \operatorname{def}(t_k) \land R_{\text{val}}(t_1, \dots, t_k)$.

### Question 14: Do CAlC or NuCAD Beat CAD + C2 + C3 at Your Size?
Published experiments show a **clear split** depending on free variables:
* **Decision problems / sentences (0 free variables, SAT/UNSAT):** **Yes.** CAlC (Ábrahám, Davenport, England & Kremer 2021) and NuCAD (Brown 2015; Nalbach & Ábrahám 2025) decisively beat full projection-based CAD by avoiding global projection.
* **Quantifier elimination with 1–4 free letters, 2–4 quantified variables, degree $\le 4$:** **No clear win over VTS + MEC-CAD.** Davenport, Tonks & Uncu (2023) demonstrate huge wins for **VTS + Lazard MEC-CAD** on degree $\le 2$ and equational problems. Nalbach & Kremer (2024) and Nalbach & Ábrahám (2025) show CAlC/NuCAD win primarily on **alternating quantifiers and large Boolean/inequality formulas without equational constraints**, while producing larger non-uniform output formulas that work against A3's compact display goal.
* **Verdict:** Your decision in C4 (*measure C2 and C3 first*) is right. Add CAlC first for decision/UNSAT/D2, and revisit NuCAD only if alternating-quantifier benchmarks remain slow.

### Question 15: Smallest Known Certificate for "These Cases with These Values Are All the Solutions"
Two paradigms exist:
* **Purely algebraic (Krivine–Stengle / Putinar Positivstellensatz):** Often tiny (a few polynomials checked by expansion) for proving an individual branch *empty*, **but** worst-case degrees are doubly/triply exponential and they do not natively certify parametric root-enumeration cases.
* **Compositional CAD / CAlC witness trees (Kremer 2022; Nalbach, Ábrahám, Specht, Brown & Davenport 2023/2024):** The smallest general complete certificate known for parametric QE/solving. The solver outputs the pruned cell/covering tree plus:
  1. exact projection-polynomial relations (only those used to bound each cell),
  2. pre-isolated real root intervals (and/or Rouché complex balls) above each cell's sample point,
  3. exact sign evaluations at each sample point, and
  4. for equational values $x = \phi(a)$ on cell $C$: verification that $\phi(a)$ satisfies the equations and accounts for the full certified root count above $s_C$.
* **Size:** Linear in the pruned cell count $N_{\text{cells}}$ times $\operatorname{poly}(d, \tau)$ — worst-case doubly exponential $(md)^{2^{O(n)}}$, but for 2–4 variables and degree $\le 4$ typically tens to a few thousand steps (KB to low MB), and **$10\times$–$100\times$ faster to replay** than re-decomposing because the checker performs zero projection, zero factorization, and zero root isolation.

### Question 16: D2 — Best Method for $n \le 4,\; \deg \le 6$ (Singular and Unbounded Sets)
Do **not** rely solely on smooth polar varieties (Safey El Din & Schost 2003) or sum-of-squares $\varepsilon$-deformation (Rouillier, Roy & Safey El Din 2000) as your primary engine:
* Smooth polar varieties fail on singular/non-reduced sets unless combined with complex recursive singular-locus and properness-defect handling (Safey El Din 2007).
* Forming $F = \sum_{i=1}^s f_i^2 - \varepsilon = 0$ doubles degree from $6$ to $12$; in $n = 4$ variables, the critical-point system of degree $12$ has Bézout bound $12 \cdot 11^3 = 15{,}972$ over $\mathbb{Q}(\varepsilon)$, blowing past your 20B work limit in Wasm.

**Best exact architecture for $n \le 4,\; d \le 6$:**
1. **Primary universal engine: CAlC** (Ábrahám, Davenport, England & Kremer 2021) using your existing Lazard single-cell projection. It handles **singular, non-equidimensional, and unbounded** real algebraic sets (and inequalities) natively, needs no infinitesimal $\varepsilon$, and directly produces a D1 UNSAT certificate.
2. **Fast pre-checks before CAlC:** (a) trivial degree-2 / definite-quadratic-form SOS check; (b) for a **single hypersurface** ($s = 1$, $d \le 6$, no degree doubling), Rouillier–Roy–Safey El Din (2000) has critical-point degree at most $6 \cdot 5^3 = 750$, which is fast and exact.

---

## 5. Ten Adversarial Problems with Exact Complete Answers

Every problem below is distinct from §7 (T1–T5) and targets a specific failure in §4.1 or §4.2.

| # | Problem (solve over $\mathbb{R}$) | Failure mode triggered in §4 | Exact and complete answer |
|---|---|---|---|
| **1** | $(2\pi - 2e - 1)\,x \gt 0$ for $x$ | **A5:** rational sample $q_1 \in (3, 4)$ crosses $2p_1 - 2p_2 - 1 = 0$, flipping sign | $x \lt 0$ |
| **2** | $(\ln 4 - 2\ln 2)\,x = a$ for $x$ | **A5:** rational sample $q_1 \neq \ln 2$ falsely terminates with $2q_1 \neq \ln 4$, dividing by $0$ | $a = 0:\; x \in \mathbb{R}$; $a \neq 0:\;$ no solution |
| **3** | $(1 + r)^t = e \;\land\; r t \le 1$ for $t$ | **B Row 8:** dropped concavity $\ln(1 + r) \lt r$ emits impossible case $r \gt 0 \land \ln(1 + r) \ge r$ | $-1 \lt r \lt 0:\; t = \dfrac{1}{\ln(1 + r)}$; otherwise ($r \le -1$ or $r \ge 0$): no solution |
| **4** | $(1 + r)^t = 1 + 2r \;\land\; t \le 1$ for $t$ | **B Row 8:** dropped monotonicity between $\ln(1 + r)$ and $\ln(1 + 2r)$ emits spurious cases for $r \gt 0$ and $-\frac{1}{2} \lt r \lt 0$ | $r = 0:\; t \le 1$; $r \neq 0:\;$ no solution |
| **5** | $\sin(a x) + \cos(a x) = b$ for $x$ | **B Row 7:** $s^2 + c^2 = 1$ treats $(s, c)$ as free on circle at $a = 0$ instead of $(0, 1)$ | $a = 0 \land b = 1:\; x \in \mathbb{R}$; $a = 0 \land b \neq 1:\;$ no solution; $a \neq 0 \land b^2 \gt 2:\;$ no solution; $a \neq 0 \land b^2 \le 2:\; x = \dfrac{1}{a}\!\left(\arcsin\!\left(\frac{b}{\sqrt{2}}\right) - \frac{\pi}{4} + 2\pi k\right)$ or $x = \dfrac{1}{a}\!\left(\frac{3\pi}{4} - \arcsin\!\left(\frac{b}{\sqrt{2}}\right) + 2\pi k\right)$ ($k \in \mathbb{Z}$) |
| **6** | $\ln(a x) = \ln(a - x)$ for $x$ | **B Row 6:** splitting $\ln(ax) \to \ln a + \ln x$ loses the entire $-1 \lt a \lt 0$ branch (where $x \lt 0$) | $a \gt -1 \land a \neq 0:\; x = \dfrac{a}{a + 1}$; $a \le -1 \lor a = 0:\;$ no solution |
| **7** | $\ln(x - a)\cdot \ln(x + a) = 0$ for $x$ | **B Row 6:** nonlinear product cannot combine into one log; factoring loses the other factor's positivity domain | $a \le -\frac{1}{2}:\; x = 1 - a$; $-\frac{1}{2} \lt a \lt \frac{1}{2} \land a \neq 0:\; x \in \{a + 1,\, 1 - a\}$; $a = 0:\; x = 1$; $a \ge \frac{1}{2}:\; x = a + 1$ |
| **8** | $\sqrt{a x} = x + 1$ for $x$ | **B Row 1:** splitting $\sqrt{ax}$ loses $a \lt 0,\; x \in (-1, 0)$; omitting $x + 1 \ge 0$ adds $x_-$ for $a \lt 0$ | $a \lt 0:\; x = \dfrac{a - 2 + \sqrt{a(a - 4)}}{2}$; $a = 0:\; x = -1$; $0 \lt a \lt 4:\;$ no solution; $a = 4:\; x = 1$; $a \gt 4:\; x = \dfrac{a - 2 \pm \sqrt{a(a - 4)}}{2}$ |
| **9** | $a x + b y = a,\; b x + a y = b$ for $x, y$ | **A4:** one-way joining swallows three positive-dimensional boundary cases into generic $(1, 0)$ | $a = b = 0:\; (x, y) \in \mathbb{R}^2$; $a = b \neq 0:\; (t,\, 1 - t)$ ($t \in \mathbb{R}$); $a = -b \neq 0:\; (t,\, t - 1)$ ($t \in \mathbb{R}$); $a^2 \neq b^2:\; (1, 0)$ |
| **10** | $e^{a x} + e^{2 a x} = b$ for $x$ | **B Row 5:** $t = e^{ax} \gt 0$ divides by $a = 0$ and fails to restrict $t = 1$ at $a = 0$ | $a = 0 \land b = 2:\; x \in \mathbb{R}$; $a = 0 \land b \neq 2:\;$ no solution; $a \neq 0 \land b \le 0:\;$ no solution; $a \neq 0 \land b \gt 0:\; x = \dfrac{1}{a}\ln\!\left(\dfrac{\sqrt{1 + 4b} - 1}{2}\right)$ |

---

## 6. Sources Relied On (Verified Titles, Years, Theorems/Sections)

* **J. H. Davenport, A. Nair, G. K. Sankaran, A. K. Uncu (2023)** — *"Lazard-style CAD and Equational Constraints"*, *ISSAC 2023*, pp. 218–226 ([arXiv:2302.05813](https://arxiv.org/html/2302.05813v2)). Relied on §§2.2, 2.7, 3.2, 4, 5; Theorems 3.2 and 3.4 (curtains and single/multiple equational constraints in Lazard CAD).
* **C. W. Brown, S. McCallum (2020)** — *"Enhancements to Lazard's Method for Cylindrical Algebraic Decomposition"*, *CASC 2020*, LNCS 12291. Relied on Theorem 3 and Definition 4 ($P_{BM}$ dropping trailing coefficients), verified via [arXiv:2302.05813](https://arxiv.org/html/2302.05813v2).
* **S. McCallum, A. Parusiński, L. Paunescu (2019)** — *"Validity proof of Lazard's method for CAD construction"*, *Journal of Symbolic Computation* 92:52–69. Relied on Definition 2.1 and p. 64, verified via [arXiv:2302.05813](https://arxiv.org/html/2302.05813v2).
* **J. H. Davenport, M. England, S. McCallum (2026)** — *"Enhanced CAD-Based Quantifier Elimination With Multiple Equational Constraints"*, [arXiv:2604.23873](https://arxiv.org/abs/2604.23873) (abstract verified; specific theorem numbers not read).
* **J. H. Davenport, Z. P. Tonks, A. K. Uncu (2023)** — *"A Poly-algorithmic Approach to Quantifier Elimination"*, *SYNASC 2023*, pp. 44–51 ([arXiv:2302.06814](https://arxiv.org/abs/2302.06814)). Relied on hybrid VTS + Lazard CAD architecture and Theorem 1.
* **V. Weispfenning (1997)** — *"Quantifier Elimination for Real Algebra — the Quadratic Case and Beyond"*, *AAECC* 8(2):85–101 ([DBLP](https://dblp.org/pid/w/VWeispfenning)); and **M. Košta (2016)** — *"New Concepts for Real Quantifier Elimination by Virtual Substitution"*, PhD thesis, Saarland University ([PDF](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/26735/1/mkosta_dissertation.pdf)) (titles/years verified; specific theorem numbers from memory).
* **H. Hong (1992)** — *"Simple solution formula construction in cylindrical algebraic decomposition based quantifier elimination"*, *ISSAC 1992*; **C. W. Brown (1999)** — *"Solution Formula Construction for Truth Invariant CAD's"*, PhD thesis, University of Delaware (Chs. 4, 5, 7 per handoff); and **C. W. Brown (2001)** — *"Simple CAD Construction and its Applications"*, *JSC* 31(5):521–547 ([PDF](https://www.usna.edu/Users/cs/wcbrown/research/abstracts/Brown01a.pdf), §4.2 Algorithm `SIMPLECAD` verified).
* **L. Yang, B. Xia (2005)** — *"Real Solution Classifications of Parametric Semi-Algebraic Systems"*, *A3L 2005* ([ResearchGate](https://www.researchgate.net/publication/221351409_Real_Solution_Classification_for_Parametric_Semi-Algebraic_Systems)). Relied on Definitions 2 & 5, Theorem 6, and generalized discriminant sequence `GDL`.
* **C. Chen, O. Golubitsky, F. Lemaire, M. Moreno Maza, W. Pan (2007)** — *"Comprehensive Triangular Decomposition"*, *CASC 2007*, LNCS 4770, pp. 73–101 ([slides](https://wwwmayr.in.tum.de/konferenzen/CASC2007/talks/Changbo%20Chen,%20Oleg%20Golubitsky,%20Francois%20Lemaire,%20Marc%20Moreno%20Maza,%20Wei%20Pan-Comprehensive%20triangular%20decomposition.pdf)).
* **D. Lazard, F. Rouillier (2007)** — *"Solving parametric polynomial systems"*, *Journal of Symbolic Computation* 42(6):636–667 (discriminant variety; exact section numbers from memory).
* **H. P. Le, M. Safey El Din (2022)** — *"Solving parametric systems of polynomial equations over the reals through Hermite matrices"*, *Journal of Symbolic Computation* 112:25–61 ([HAL](https://hal.science/hal-03029441)).
* **L. Gaillard, M. Safey El Din (2024)** — *"Solving parameter-dependent semi-algebraic systems"*, *ISSAC 2024* ([arXiv:2402.07782](https://arxiv.org/pdf/2402.07782), Proposition 2.2 on parametric Hermite matrices verified).
* **F. Corniquel (2026)** — *"Solving parametric polynomial systems using Generic Rational Univariate Representation"*, [arXiv:2602.06817](https://arxiv.org/abs/2602.06817) (Proposition 3 and degree/height bounds verified).
* **Complete multiplicity discrimination via iterated subresultants (2024)** — *"An Algorithm for Discriminating the Complete Multiplicities of Real Univariate Polynomials"*, [arXiv:2412.20332](https://arxiv.org/pdf/2412.20332) (Definitions 2 and 10 verified).
* **E. Ábrahám, J. H. Davenport, M. England, G. Kremer (2020/2021)** — *"Deciding the Consistency of Non-Linear Real Arithmetic Constraints with a Conflict Driven Search Using Cylindrical Algebraic Coverings"*, [arXiv:2003.05633](https://arxiv.org/abs/2003.05633).
* **C. W. Brown (2015)** — *"Open Non-uniform Cylindrical Algebraic Decomposition"*, *ISSAC 2015* ([slides](http://www.issac-conference.net/2015/Slides/Brown.pdf)); **J. Nalbach, G. Kremer (2024)** — *"Extensions of the Cylindrical Algebraic Covering Method for Quantifiers"*, [arXiv:2411.03070](https://arxiv.org/abs/2411.03070); and **J. Nalbach, E. Ábrahám (2025)** — *"A Variant of Non-uniform Cylindrical Algebraic Decomposition for Real Quantifier Elimination"*, *SC-Square 2025*, CEUR Vol. 4116 ([arXiv:2508.00505](https://arxiv.org/abs/2508.00505), §§2–5 verified).
* **J. Nalbach, E. Ábrahám, P. Specht, C. W. Brown, J. H. Davenport (2023/2024)** — *"A Compositional Proof System for Cylindrical Algebraic Decomposition"* ([Dagstuhl 2023 slides](https://jaspernalbach.de/bibliographyfiles/nalbach2023-talk-dagstuhl.pdf), cited as `[NÁS+24]` in Nalbach's 2025 PhD thesis; exact theorem numbers not read); and **G. Kremer (2022)** — *"Formal proofs for Cylindrical Algebraic Coverings"* ([slides](https://gereon-kremer.de/static/2022_02_dagstuhl_proofs.pdf)).
* **F. Rouillier, M.-F. Roy, M. Safey El Din (2000)** — *"Finding at least one point in each connected component of a real algebraic set defined by a single equation"*, *Journal of Complexity* 16(4):716–750; **M. Safey El Din, É. Schost (2003)** — *"Polar varieties and computation of one point in each connected component of a smooth real algebraic set"*, *ISSAC 2003*, pp. 224–231 ([HAL](https://inria.hal.science/inria-00099649)); and **M. Safey El Din (2007)** — *"Properness defects of projections and computation of one point in each connected component of a real algebraic set"* ([PDF](https://cs.uwaterloo.ca/~eschost/publications/SafeySchost.pdf), Theorem 2 and §4 verified).
* **Krivine–Stengle (1974) and Putinar (1993) Positivstellensätze** — verified via summary in [arXiv:1702.01753](https://arxiv.org/pdf/1702.01753) (original paper theorem numbers from memory).
* **W. M. Farmer (1990/2004)** — traditional approach to partial functions in logic (verified via [Obua 2021](https://obua.com/publications/practal/1/) and [Guttman/Farmer](https://web.cs.wpi.edu/~guttman/pubs/set_theory_partial_fns.pdf); original theorem/section numbers from memory).