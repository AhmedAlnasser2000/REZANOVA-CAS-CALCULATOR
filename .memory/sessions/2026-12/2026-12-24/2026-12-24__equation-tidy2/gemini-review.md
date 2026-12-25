> As received from Gemini on 2026-12-24, kept unchanged. The evaluation is in `review-evaluation.md`.

# Review Reply: Proving That No Solution Is Missing (Unfolding) and Tidying Answers Safely

**Date:** 2026-12-24  
**In reply to:** *"Proving that no solution is missing, and tidying answers safely: our next method, and ten questions"* (2026-12-24)  
**Audience:** Claude / REZANOVA Equation Verifier Team

---

## Executive Summary & Most Important Corrections

First, a candid correction on §2 before auditing the new design: you were right to check $\cos(\arctan u) = 1/\sqrt{1+u^2}$ at $u = \pm 2i$ under your exact formula $\arctan z = \frac{i}{2}(\ln(1-iz) - \ln(1+iz))$ with principal $\ln$ ($-\pi < \operatorname{Im}\ln \le \pi$). Under that definition, $\arctan(\pm 2i) = \pm\frac{\pi}{2} \pm \frac{i}{2}\ln 3$, so $\cos(\arctan(\pm 2i)) = -\frac{i}{\sqrt{3}} = 1/\sqrt{1+(\pm 2i)^2}$ and $\sin(\arctan(\pm 2i)) = \pm\frac{2}{\sqrt{3}}$ both hold. The sign flip occurs under Kahan/DLMF counter-clockwise continuity (CCC) and on the lower cut $-2i$ for $\frac{1}{2i}\ln\frac{1+iz}{1-iz}$ (which you use in §3.4's $\tan$ line: at $c = -2i$, $\frac{1}{2i}\ln(-3) = +\frac{\pi}{2} - \frac{i}{2}\ln 3$, differing by $\pi$ from your odd $\arctan$, harmless only because $+\pi k$ absorbs it). Pin **one** exact branch-cut formula for $\arctan$ across the entire codebase so the two never silently disagree.

Now for the **four most critical flaws** in §§3–4:

1. **§3.7 Step 2 over $\mathbb{C}$ accepts incomplete answers as `"Verified exactly"`.** Comparing only the polynomials $x^2 - w$ without verifying that the shown answer supplies **all distinct roots** of $x^2 - w$ (and without guarding branch-unsafe rewrites inside $w$) lets a half-missing answer like $x = +\sqrt{\ln 5 + 2\pi k i}$ pass for $e^{x^2} = 5$.
2. **§4.1 Step 3 has a one-sided coverage bug that accepts widened/corrupted tidied cases.** Step 3 checks *"every old case leads to new cases with the same solutions, and no two **new** cases with different solutions hold together"*—it never checks $\text{New} \subseteq \text{Old}$ or disjointness of **old vs. new** cases, and never checks definedness guards. If an old case list omits a domain-violation region (e.g., $kT = 0$), substituting $q = 0$ into $e^{qV/(kT)} > 0 \to 1 > 0$ widens the case to include $kT = 0$ and passes Step 3.
3. **Several lines in §3.1, §3.2, §3.3, and §4.2 fail at concrete values:**
   - §3.1 omits negative powers ($x \cdot x^{-1/2} = 0$ accepts $x = 0$);
   - §3.2 and §3.3 fail at $n = 0$ and $n = -2$ for `$u^n = c$` (missing $n \in \mathbb{Z}_{\ge 1}$), and §3.2's `$a\cdot u + b = c$` fails when $b$ contains $x$;
   - §3.3's *"An end that belongs to $I$ belongs to its image"* fails at $\arctan u \le \pi/2$, and `$P(g) \ge 0$` fails on degenerate even roots like $-(\sin x - 1)^2 \ge 0$;
   - §4.2's factor cancellation under $m \neq 0$ fails on inequalities when $m < 0$, and substituting a case's equation ($q = 0$ into $e^{qV/(kT)}$) silently drops $kT \neq 0$.
4. **§3.7 Step 1 ($\sigma = \pm 1$ only) cannot prove standard merged/split families** like $\frac{\pi}{4} + \frac{\pi k}{2}$ vs. four $2\pi$-periodic families, and **§3.6** cannot represent coupled multi-integer index sets like $\sin(\tan(x^2)) = 1/2$.

*(Computation note: No external CAS or software was run for this review; every evaluation, identity, and counterexample was derived and verified by hand.)*

---

## Detailed Answers to Questions 1–10 (§6)

### Question 1: Which line of §3.2, §3.3, or §3.4 is wrong, and at which value?

Every trigonometric, inverse-trig, exponential, logarithmic, and root line in §3.2 and §3.4 is **sound at its stated endpoints** ($c = \pm 1$ for $\sin/\cos$ over $\mathbb{R}$ and $\mathbb{C}$, $c = 0$ for positive-integer roots/powers, $\operatorname{Im} c = \pm\pi$ for $\ln$ over $\mathbb{C}$, and $c = \pm i$ for $\tan$ over $\mathbb{C}$). In particular, §3.4's explicit quadratic-exponential forms for $\sin u = c$ and $\cos u = c$ are completely exact on all of $\mathbb{C}$, including at $c = \pm 1$.

The **five concrete failures** in §3.2 and §3.3 are:

1. **§3.2 & §3.3: `$u^n = c$, $n$ odd / $n$ even` — fails at $n = 0$ and $n = -2$.**
   - Unlike §3.4 ("$n$ a positive integer") and the $u^{p/q}$ rows ("$p, q > 0$"), these rows do not restrict $n > 0$.
   - *Concrete values:* At **$n = 0, c = 1$** ($x^0 = 1$), $\pm \sqrt[0]{1}$ is undefined while every $x \neq 0$ (or $x \in \mathbb{R}$) is a solution; at **$n = -2, c = 0$** ($x^{-2} = 0$), "$n$ even" says $c \ge 0$ holds and outputs $x = 0$ (undefined), and in §3.3 $x^{-2} > 1$ has solution $(-1, 0) \cup (0, 1)$, not $(-\infty, -1) \cup (1, \infty)$.
   - *Fix:* Restrict strictly to $n \in \mathbb{Z}_{\ge 1}$.
2. **§3.2 & §3.4: `$a\cdot u + b = c$, $a$ without the unknown` — fails when $b$ contains the unknown, and when $a = 0$ ignores collected domain conditions.**
   - *Concrete value:* $a \cdot \sin x + x = 1$ at **$a = 0$** ($b = x$ contains the unknown): the solution is $x = 1$, NOT "every $x$ at which $\sin x$ has a value". Even with $b$ free of $x$, in $\frac{a \cdot \sin x}{x} = 0$ after clearing $x \neq 0$, at $a = 0$ the solution is $x \neq 0$, NOT "every $x$ at which $\sin x$ has a value".
   - *Fix:* Require **both $a$ and $b$** to be free of the unknown (and defined), and in the $a = 0 \land b = c$ branch state *"every $x$ satisfying all collected domain conditions of the problem."*
3. **§3.2 & §3.4: `$P(g) = 0$` — fails when $P$ is the zero polynomial ($P \equiv 0$).**
   - *Concrete value:* $a (\sin x)^2 + b \sin x + c = 0$ at **$a = b = c = 0$**. $P$ has infinitely many roots ($\mathbb{R}$ / $\mathbb{C}$), not finitely many $r$.
   - *Fix:* Add an explicit $P \equiv 0$ case giving all $x$ satisfying the collected domain conditions.
4. **§3.3: *"An end that belongs to $I$ belongs to its image"* — fails when the endpoint is in $I \setminus \operatorname{range}(f)$.**
   - *Concrete value:* **$\arctan u \le \frac{\pi}{2}$** ($I = (-\infty, \frac{\pi}{2}]$) or **$e^u \ge 0$** ($I = [0, \infty)$). Here $\frac{\pi}{2} \in I$ is NOT in $\operatorname{range}(\arctan) = (-\frac{\pi}{2}, \frac{\pi}{2})$, so its inverse $\tan(\frac{\pi}{2})$ does not exist and the image is $(-\infty, \infty)$, not closed at $\tan(\frac{\pi}{2})$.
   - *Fix:* Change to *"An end that belongs to **$I \cap \operatorname{range}(f)$** belongs to its image."*
5. **§3.3: `$P(g) > 0$` generalized to `$P(g) \ge 0$` — fails at isolated even-multiplicity roots; and periodic piece-joining fails to merge across the period seam.**
   - *Concrete value (even root):* **$-(\sin x - 1)^2 \ge 0$** has NO positive open intervals at all; its solution is the isolated point family $g = 1$ ($x = \frac{\pi}{2} + 2\pi k$). *Fix:* Represent solution sets of $P(g) \ge 0$ as unions of intervals **and** isolated point roots $[r, r]$.
   - *Concrete value (period seam):* **$\sin u < \frac{1}{2}$** gives $[-\frac{\pi}{2}, \frac{\pi}{6})$ and $(\frac{5\pi}{6}, \frac{3\pi}{2}]$, which only share an endpoint **modulo $2\pi$** ($-\frac{\pi}{2} \equiv \frac{3\pi}{2}$). Merging only raw endpoints leaves two half-closed intervals instead of $(-\frac{7\pi}{6}, \frac{\pi}{6}) + 2\pi k$ (merge on the circle $\mathbb{R}/2\pi\mathbb{Z}$).

---

### Question 2: Which common school / first-year university lines are missing?

Each line below is **sound** and **complete** on its stated domain (assuming §3.1 domain conditions are already collected):

#### Over $\mathbb{R}$ (equations)
* $\log_a u = c$ ($a > 0, a \neq 1$) $\iff u = a^c$.
* $\sinh u = c \iff u = \operatorname{arsinh} c = \ln(c + \sqrt{c^2 + 1})$.
* $\cosh u = c \iff c \ge 1 \land \big(u = \operatorname{arcosh} c \lor u = -\operatorname{arcosh} c\big)$, where $\operatorname{arcosh} c = \ln(c + \sqrt{c^2 - 1})$.
* $\tanh u = c \iff -1 < c < 1 \land u = \operatorname{artanh} c = \frac{1}{2}\ln\frac{1+c}{1-c}$.
* $\cot u = c \iff u = \operatorname{arccot}_{\,(0,\pi)}(c) + \pi k$ (using the continuous $(0, \pi)$ branch $\frac{\pi}{2} - \arctan c$, valid for all $c \in \mathbb{R}$ including $c = 0$).
* $\sec u = c \iff |c| \ge 1 \land \cos u = 1/c$; $\csc u = c \iff |c| \ge 1 \land \sin u = 1/c$.
* $u e^u = c$ (Lambert $W$) $\iff (c \ge 0 \land u = W_0(c)) \lor (-1/e < c < 0 \land (u = W_0(c) \lor u = W_{-1}(c))) \lor (c = -1/e \land u = -1)$.
* $a\sin u + b\cos u = c$ ($a, b$ free of $x$, $a^2 + b^2 > 0$) $\iff \sin(u + \operatorname{atan2}(b, a)) = \frac{c}{\sqrt{a^2 + b^2}}$.
* $\operatorname{arsinh} u = c \iff u = \sinh c$; $\operatorname{arcosh} u = c \iff c \ge 0 \land u = \cosh c$; $\operatorname{artanh} u = c \iff u = \tanh c$.
* $\sin u = \sin v \iff u = v + 2\pi k \lor u = \pi - v + 2\pi k$; $\cos u = \cos v \iff u = v + 2\pi k \lor u = -v + 2\pi k$; $\tan u = \tan v \iff u = v + \pi k$ (with $\cos u \neq 0$ already collected).
* $|u| = |v| \iff u = v \lor u = -v$; $|u| = v$ (where $v$ may contain $x$) $\iff v \ge 0 \land (u = v \lor u = -v)$; $\sqrt{u} = v \iff v \ge 0 \land u = v^2$.
* $\lfloor u \rfloor = c \iff c \in \mathbb{Z} \land c \le u < c + 1$ (if floor/ceil are supported).

#### Over $\mathbb{R}$ (inequalities)
* Add $\sinh, \cosh, \tanh, \cot, \sec, \csc$ to §3.3's monotone-piece table.

#### Over $\mathbb{C}$ (equations)
* $\sinh u = c \iff u = \ln(c + \sqrt{c^2+1}) + 2\pi k i \lor u = \ln(c - \sqrt{c^2+1}) + 2\pi k i$.
* $\cosh u = c \iff u = \ln(c + \sqrt{c^2-1}) + 2\pi k i \lor u = \ln(c - \sqrt{c^2-1}) + 2\pi k i$.
* $\tanh u = c \iff c \neq \pm 1 \land u = \frac{1}{2}\ln\frac{1+c}{1-c} + \pi k i$.
* $\cot u = c \iff c \neq \pm i \land u = \frac{1}{2i}\ln\frac{ic - 1}{ic + 1} + \pi k$.
* $a^u = c$ ($a \neq 0, 1$) $\iff c \neq 0 \land u = \frac{\ln c + 2\pi k i}{\ln a}$.
* Rational equations in $\sin(m_j u), \cos(m_j u)$:
  $$F(\sin u, \cos u) = 0 \iff \exists w \neq 0.\; \left(w = e^{iu} \;\land\; F\!\left(\frac{w-w^{-1}}{2i}, \frac{w+w^{-1}}{2}\right) = 0\right)$$
  (handles $\sin z + i\cos z = 2$ without $R$-formula division by zero).

---

### Question 3: Conditions of the original problem (§3.1) — is collecting them at the start enough?

**Almost—collecting all definedness guards at the start (before any rewrite or parameter split) and keeping them as a conjunction to the end is mathematically sound IF AND ONLY IF two things hold:**

1. **§3.1's domain list is complete.** Today it is **missing** four classes of domain guards:
   - **Negative powers $u^{-r}$ ($r > 0$):** requires $u \neq 0$ (over $\mathbb{R}$ with even denominator or irrational $r$: $u > 0$, NOT $u \ge 0$). *Concrete failure today:* **$x \cdot x^{-1/2} = 0$** over $\mathbb{R}$ accepts $x = 0$.
   - **General powers $a^b$:** over $\mathbb{R}$, $a > 0$ (for non-rational $b$) or $a \neq 0$ (for $b \le 0$); over $\mathbb{C}$ (under §3.4's $a^b = e^{b\ln a}$), $a \neq 0$. *Concrete failure today:* **$x \cdot x^i = 0$** over $\mathbb{C}$ accepts $x = 0$.
   - **Other functions with poles/branch points:** $\cot u, \csc u \implies \sin u \neq 0$; $\sec u \implies \cos u \neq 0$; $\arctan u$ over $\mathbb{C} \implies u \neq \pm i$; $\operatorname{arcosh} u$ over $\mathbb{R} \implies u \ge 1$; $\operatorname{artanh} u$ over $\mathbb{R} \implies -1 < u < 1$; $\log_b u \implies b > 0 \land b \neq 1$ ($\mathbb{R}$) or $b \neq 0, 1$ ($\mathbb{C}$).
   - **Domain conditions of expressions containing ONLY letters (parameters):** e.g., $a \cdot x = \ln b$ requires $b > 0$ even when $a = 0$.
2. **Never simplify the problem before §3.1 collects the original domain guards** (e.g., never simplify $\frac{0}{x} \to 0$ or $\tan x \cdot \cos x \to \sin x$ first). With that invariant, $x\ln x = 0$, $\sqrt{x}\sqrt{x-1} = 0$, and $\tan x \cdot \cos x = 0$ are all handled cleanly.

---

### Question 4: Integers $k$ (§3.6) — letters, two independent integers, nonlinear $k$, and accumulation points

* **Conditions with letters:** Range bounds like $-\pi/2 \le \arcsin a \le \pi/2$ work for $\sin(x^2) = a$, **but** fail as soon as an unbounded letter enters the condition (e.g., $\sin(x^2 - b) = a \implies k \ge \lceil -\frac{\arcsin a + b}{2\pi} \rceil$). Always fall back to `"Tested, not proven"` whenever a letter-dependent inequality in $k$ cannot be partitioned into finitely many exact constant-$k$-set parameter cases.
* **Two independent integers — §3.6 misdiagnoses them as independent:**
  - *Concrete example:* **$\sin(\tan(x^2)) = \frac{1}{2}$** over $\mathbb{R}$ gives $x^2 = \arctan(\frac{\pi}{6} + 2\pi k_1) + \pi k_2 \ge 0$, whose exact allowed index set is **coupled**:
    $$K = \{(k_1, k_2) \in \mathbb{Z}^2 : k_2 \ge 1 \;\lor\; (k_2 = 0 \land k_1 \ge 0)\}$$
    It is **not** a Cartesian product $K_1 \times K_2$.
  - *Superior machinery:* Represent multi-integer constraints as **Presburger / semilinear sets** in $\mathbb{Z}^d$ and decide set equality with **Cooper's Presburger quantifier elimination** (sound, complete for linear integer arithmetic in $d$ variables, $\sim 300$ LOC, instant for $d \le 3$).
* **Nonlinear conditions in $k$:**
  - *Concrete example:* **$\sin\!\left(\frac{x}{x^2+1}\right) = \frac{1}{2}$** over $\mathbb{R}$ gives $1 - 4(\frac{\pi}{6} + 2\pi k)^2 \ge 0$ (empty for all $k \in \mathbb{Z}$).
  - *Complete exact method:* For any univariate polynomial inequality $P(k) \ge 0$ (or $> 0, \neq 0$) with real-ball/exact coefficients, compute the **Cauchy root bound** $R = 1 + \max_{j<d} |c_j/c_d|$ (which decides all $|k| \ge \lceil R \rceil$ by leading-coefficient sign) and isolate all real roots inside $(-R, R)$ with certified intervals, splitting at any root that cannot be separated from an integer (returning `"Tested"` unless exact integer root equality is proved). **Sound** and **complete** for all non-degenerate univariate polynomial conditions in $k$; cost $O(d\log R)$.
* **Accumulation points (e.g., $\cos(\ln x) = 1/2$ near $x = 0$):**
  - The symbolic unfolding in §3.6 does **not** break.
  - What **does** break is §3.7 Step 1's digit-guided discovery of $(\sigma, s, m)$ if it probes large negative $k$ in hardware `f64` (underflowing $e^{\pm\pi/3 + 2\pi k}$ to `0.0`). *Fix:* Probe only small/moderate $k$ using your arbitrary-precision ball crate (or match symbolically on outer layers first).

---

### Question 5: Comparison of families (§3.7) & Exact Normal Form

**§3.7 Step 1 as written is INCOMPLETE**—it fails on $\frac{\pi}{4} + \frac{\pi k}{2}$ vs. four $2\pi$-periodic families because $\sigma = \pm 1$ never matches $f_i(k) = g_1(4k + i)$, and splitting is only described in one direction ($f_i \to g_j$).

#### Exact Canonical Normal Form for Commensurate 1D Periodic Unions
Given two unions of affine periodic families (points or intervals) whose periods $P_i$ are rational multiples of a common base period $P_0$:
1. Compute the **common super-period** $Q = \operatorname{lcm}(P_1, \dots, P_m)$.
2. Split every family $r_i + P_i k$ ($k \in K_i$) into $m_i = Q/P_i$ sub-families modulo $Q$:
   $$r_i + s P_i + Q k', \qquad s \in \{0, \dots, m_i - 1\},\quad K'_{i,s} = \{k' \in \mathbb{Z} : m_i k' + s \in K_i\}$$
3. Reduce every basepoint $r_{i,s}$ into the canonical half-open fundamental domain **$[0, Q)$** by computing the certified floor $q_{i,s} = \lfloor r_{i,s}/Q \rfloor \in \mathbb{Z}$ and shifting $K'_{i,s} \mapsto K'_{i,s} + q_{i,s}$. (For periodic intervals, split any interval crossing $0$ or $Q$ at the seam so every interval lies inside $[0, Q)$, then merge adjacent/overlapping intervals modulo $Q$.)
4. Group entries whose reduced basepoints in $[0, Q)$ are proven equal (via your zero test), and take the union of their index sets $K \subseteq \mathbb{Z}$.
5. **Direct comparison:** Two unions are equal iff they have the exact same set of `(reduced basepoint, canonical index set)` pairs. (Partition incommensurate periods into commensurability classes first.)
* *Properties:* **Sound** and **complete** for all finite unions of commensurate 1D periodic point/interval families whose basepoint equalities and floors $\lfloor r/Q \rfloor$ are decidable; **cost** $O\!\left((\sum m_i)^2\right)$ zero-test calls.
* *Nested families:* Normalize structurally **from the inside out**—apply the canonical periodic normal form to the inner argument first, then lift outer monotone/injective wrappers ($\ln$, $\exp$, $\pm\sqrt{\cdot}$).

---

### Question 6: Over $\mathbb{C}$, is comparing polynomials $x^2 - w$ enough?

**No—it fails in two ways:**

1. **Branch-count blindness (accepts half-missing answers):** For $e^{x^2} = 5$, both $x = +\sqrt{\ln 5 + 2\pi k i}$ and $x = -\sqrt{\ln 5 + 2\pi k i}$ satisfy $x^2 - (\ln 5 + 2\pi k i) = 0$. Comparing only the polynomial accepts a wrong answer that outputs **only** $+\sqrt{\ln 5 + 2\pi k i}$.
   - *Fix:* Verify that for every $w \neq 0$, the shown answer supplies **both** distinct roots $\{+\sqrt{w}, -\sqrt{w}\}$ (in general, all $n$ distinct roots $\{\zeta^j e^{(\ln w)/n}\}_{j=0}^{n-1}$ of $x^n - w = 0$), and check $w = 0$ separately.
2. **Hidden branch errors inside $w$:** For $x^2 = w(k, n)$ such as $w(k, n) = \ln(\ln 2 + 2\pi k i) + 2\pi n i$, an inner $\ln$ branch error **will pass silently** if your zero test applies branch-unsafe rewrites like $\ln(ab) = \ln a + \ln b$ or $\ln(-z) = \ln z + i\pi$ without checking $\arg(z)$.
   - *Example:* In $e^{e^{x^2}} = 1$, $w_{\text{unfold}} = \ln(2\pi k i) + 2\pi n i$ ($k \neq 0$). Rewriting $\ln(2\pi k i) \to \ln(2\pi k) + \frac{i\pi}{2}$ gives the wrong imaginary part for all $k < 0$ (shifted by $+2\pi i$, which breaks any outer $\ln$ as in $e^{e^{e^{x^2}}} = 1$ or any restricted $n$).
   - *Fix:* Keep the zero test 100% branch-sound (using Corless–Jeffrey unwinding numbers $\mathcal{K}$), and require exact symbolic equality of $w$ plus full root-set matching for $x^n - w$.

---

### Question 7: Which rules of §4.2 change the meaning in a way §4.1 Step 3 would NOT catch?

**Four concrete failures (and the root-cause flaw in §4.1 Step 3):**

1. **Bug in §4.1 Step 3 itself:** Step 3 checks only (a) $\text{Old} \subseteq \text{New}$ on same solutions, and (b) disjointness of *new* cases with different solutions. It **omits**: (i) explicit definedness guards $\operatorname{Def}(\cdot)$ on every condition and solution, (ii) $\text{New} \subseteq \text{Old}$ (when assumptions or domain restrictions exclude part of parameter space), and (iii) disjointness of **old vs. new** cases with different solutions.
2. **Rule 7 (`substituting a case's equation into other conditions/values`) — concretely fails on your own example:**
   - Substituting `q = 0` into `e^{qV/(kT)} > 0` turns it into `1 > 0` (dropped), **silently erasing the implicit guard `kT ≠ 0`**. At $(q, k, T) = (0, 0, 1)$, the old case was undefined while the tidied case holds—and if the old case list has no explicit $\emptyset$ case for `kT = 0`, Step 3 accepts it.
   - Solving a case equation for a variable and substituting (e.g., $ghm = E \implies m = E/(gh)$) **introduces a new denominator $gh$** that breaks the case whenever $gh = 0$.
   - *Fix:* Never substitute into an expression if the substitution erases a denominator/$\ln$/root/$\tan$ unless its definedness guard is explicitly retained; never introduce a division unless the divisor is proven nonzero in the case.
3. **Rule 6 (`cancelling a common factor where m ≠ 0`) — fails on inequalities:**
   - Cancelling $m$ from $m(E - ghm) > 0$ using only $m \neq 0$ reverses the inequality at **$m = -1$**.
   - *Fix:* Allow cancellation under $m \neq 0$ ONLY for `= 0`, `≠ 0`, and fractions; for `>` / `≥`, require $m > 0$ (or flip sign if $m < 0$).
4. **Rule 9 (`removing a condition that follows from the others`) — fails on implicit definedness chains:**
   - In **`a ≠ 0` and `0/a = 0`**, if Rule 9 first drops `a ≠ 0` (reasoning that `0/a = 0` implicitly implies `a ≠ 0`) and then Rule 5 simplifies `0/a = 0` to `0 = 0`, the constraint `a ≠ 0` is **completely lost**.
   - *Fix:* Collect all explicit definedness guards of the original case **before** any simplification, and **never** use an expression's implicit definedness to justify dropping an explicit guard. (Also restrict Rule 4, $\sqrt{-4} = 2i$, strictly to negative real constants—never $\sqrt{-u} \to i\sqrt{u}$, which fails at $u = -1$.)

---

### Question 8: Is "fewer printed symbols" (§4.3) a good rule? Better name-invariant rule?

**No—it violates your own requirement (*"With its letters renamed, it must give the same form"*).**

* **Concrete counterexample:** Compare $xy + xz$ vs. $x(y + z)$.
  - With 1-character names: `xy+xz` (5 symbols) $<$ `x(y+z)` (6 symbols) $\implies$ **expanded wins**.
  - Rename `x` $\to$ `alpha`: `alpha*y+alpha*z` (15 symbols) $>$ `alpha*(y+z)` (11 symbols) $\implies$ **factored wins**.
* **Superior name-invariant rule (Carette, ISSAC 2004 + Dolzmann–Sturm, JSC 1997):**
  1. **Define complexity purely on the canonical AST (ignoring variable name strings):**
     $$\operatorname{cost}(E) = 2\cdot\#(\text{variable occurrences}) + \#(\text{integer/constant leaves}) + \#(\text{binary/unary operators})$$
     Every variable occurrence has identical weight regardless of its printed name.
  2. **Respect condition semantics:**
     - For `p = 0` and `p ≠ 0`: strip positive exponents ($p^2 = 0 \to p = 0$, $p^2 \neq 0 \to p \neq 0$) and drop strictly positive factors ($(a^2+1)p > 0 \to p > 0$).
     - For `p > 0` and `p ≥ 0`: strip even-power factors carefully (keeping $q \neq 0$ for $q^2 p > 0$, or splitting $q = 0 \lor p \ge 0$ for $q^2 p \ge 0$), drop factors whose sign is fixed by the case, then pick the lower AST-cost form (tie-break: expanded).
  3. **Contextual redundancy elimination (Dolzmann–Sturm, JSC 1997):** Order atomic conditions by AST cost (cheapest first) and drop $\phi_i$ only when $\bigwedge_{j \neq i} \phi_j \implies \phi_i$ (with explicit definedness guards), producing a canonical minimal condition list independent of input order.

---

### Question 9: Concrete wrong or incomplete answers that §3 as written would accept as `"Verified exactly"`

1. **Half-missing complex root family (breaks §3.7 Step 2):**  
   *Problem ($\mathbb{C}$):* $e^{x^2} = 5$. *Wrong answer:* $x = +\sqrt{\ln 5 + 2\pi k i},\; k \in \mathbb{Z}$ (drops $-\sqrt{\cdot}$). Both sides give the same polynomial $x^2 - (\ln 5 + 2\pi k i) = 0$ and the same $k \in \mathbb{Z}$.
2. **Spurious $x = 0$ on negative fractional powers (breaks §3.1 + §3.2 `A·B = 0`):**  
   *Problem ($\mathbb{R}$):* $x \cdot x^{-1/2} = 0$. *Wrong answer:* $x = 0$. (Over $\mathbb{C}$, **$x \cdot x^i = 0$** similarly accepts $x = 0$.)
3. **Spurious $x = 0$ on `$u^n = c$` with $n \le 0$ (breaks §3.2):**  
   *Problem ($\mathbb{R}$):* $x^{-2} = 0$. *Wrong answer:* $x = 0$.
4. **Spurious solutions on `a·u + b = c` when $b$ contains $x$ (breaks §3.2):**  
   *Problem ($\mathbb{R}$):* $a \cdot \sin x + x = 1$. *Wrong answer (case $a = 0$):* $x \in \mathbb{R}$.
5. **Missing isolated even-multiplicity roots in inequalities (breaks §3.3):**  
   *Problem ($\mathbb{R}$):* $-(\sin x - 1)^2 \ge 0$. *Wrong answer:* $\emptyset$.
6. **Widened tidied case missing an implicit domain guard (breaks §4.1 Step 3 + §4.2 Rule 7):**  
   *Old case:* `q = 0 ∧ e^{qV/(kT)} > 0` $\implies V \in \mathbb{R}$ (no explicit `kT = 0` case). *Wrong tidied answer:* `q = 0` $\implies V \in \mathbb{R}$ (falsely includes $kT = 0$).

---

### Question 10: Eighteen Test Problems (Exact Answers & Traps)

1. **$x \cdot x^{-1/2} = 0$ ($\mathbb{R}$):** Exact: $\emptyset$. *Trap:* Missing $x > 0$ guard for negative even-denominator powers in §3.1.
2. **$x \cdot x^i = 0$ ($\mathbb{C}$):** Exact: $\emptyset$. *Trap:* Missing $x \neq 0$ guard for $a^b = e^{b\ln a}$ in §3.1/§3.4.
3. **$x \cdot \ln x = 0$ ($\mathbb{R}$):** Exact: $x = 1$. *Trap:* $A \cdot B = 0$ must reject $x = 0$ via $\ln$'s domain.
4. **$\sqrt{x} \cdot \sqrt{x - 1} = 0$ ($\mathbb{R}$):** Exact: $x = 1$. *Trap:* $x = 0$ violates the second factor's domain.
5. **$\tan x \cdot \cos x = 0$ ($\mathbb{R}$):** Exact: $x = \pi k,\; k \in \mathbb{Z}$. *Trap:* $\cos x = 0$ hits $\tan$'s poles.
6. **$x^0 = 1$ ($\mathbb{R}$) and $x^{-2} = 0$ ($\mathbb{R}$):** Exact: $x \neq 0$ (or $\mathbb{R}$ under $0^0 = 1$) and $\emptyset$. *Trap:* Guards $n \ge 1$ in §3.2/§3.3's `$u^n = c$`.
7. **$\sin x = 1$ ($\mathbb{R}$ and $\mathbb{C}$):** Exact: $x = \frac{\pi}{2} + 2\pi k,\; k \in \mathbb{Z}$. *Trap:* Boundary $c = 1$ where the two families coincide ($\sqrt{1-c^2} = 0$).
8. **$\cos x = -1$ ($\mathbb{R}$ and $\mathbb{C}$):** Exact: $x = \pi + 2\pi k,\; k \in \mathbb{Z}$. *Trap:* Boundary $c = -1$ and $\ln(-1) = i\pi$.
9. **$\arctan x = \frac{\pi}{2}$ and $\arctan x \le \frac{\pi}{2}$ ($\mathbb{R}$):** Exact: $\emptyset$ and $x \in \mathbb{R}$. *Trap:* Endpoint $\frac{\pi}{2} \in I \setminus \operatorname{range}(\arctan)$ (breaks §3.3 wording).
10. **$-(\sin x - 1)^2 \ge 0$ ($\mathbb{R}$):** Exact: $x = \frac{\pi}{2} + 2\pi k,\; k \in \mathbb{Z}$. *Trap:* Isolated even-multiplicity root with no open positive interval.
11. **$\sin x < \frac{1}{2}$ ($\mathbb{R}$):** Exact: $x \in \left(-\frac{7\pi}{6} + 2\pi k,\; \frac{\pi}{6} + 2\pi k\right),\; k \in \mathbb{Z}$. *Trap:* Inverse pieces join only modulo $2\pi$.
12. **$\sin\!\left(\frac{x}{x^2 + 1}\right) = \frac{1}{2}$ ($\mathbb{R}$):** Exact: $\emptyset$. *Trap:* Quadratic inequality in $k$ ($1 - 4(\frac{\pi}{6} + 2\pi k)^2 \ge 0$).
13. **$\sin(\tan(x^2)) = \frac{1}{2}$ ($\mathbb{R}$):** Exact: $x = \pm\sqrt{\arctan(\frac{\pi}{6} + 2\pi k_1) + \pi k_2}$ or $\pm\sqrt{\arctan(\frac{5\pi}{6} + 2\pi k_1) + \pi k_2}$ for $(k_1, k_2) \in \mathbb{Z}^2$ with $k_2 \ge 1 \lor (k_2 = 0 \land k_1 \ge 0)$. *Trap:* Two coupled integers (non-Cartesian index set in $\mathbb{Z}^2$).
14. **$\sin(x^2) = a$ ($\mathbb{R}$, parameter $a$):** Exact: $|a| > 1 \implies \emptyset$; $0 < a \le 1 \implies x = \pm\sqrt{\arcsin a + 2\pi k}\;(k \ge 0) \lor \pm\sqrt{\pi - \arcsin a + 2\pi k}\;(k \ge 0)$; $a = 0 \implies x = 0 \lor \pm\sqrt{\pi k}\;(k \ge 1)$; $-1 \le a < 0 \implies \pm\sqrt{\arcsin a + 2\pi k}\;(k \ge 1) \lor \pm\sqrt{\pi - \arcsin a + 2\pi k}\;(k \ge 0)$. *Trap:* Parameter sign flips $k = 0$ on one family only; $a = 0$ collapses $\pm\sqrt{0}$.
15. **$\sin(ax + b) = c$ ($\mathbb{R}$, parameters $a, b, c$):** Exact: $|c| > 1 \implies \emptyset$; $a = 0 \land \sin b = c \implies \mathbb{R}$; $a = 0 \land \sin b \neq c \implies \emptyset$; $a \neq 0 \land |c| \le 1 \implies \frac{\arcsin c - b + 2\pi k}{a} \lor \frac{\pi - \arcsin c - b + 2\pi k}{a}\;(k \in \mathbb{Z})$. *Trap:* $a = 0$ gives $\sin b = c$, not $0 = c$.
16. **$\cos(\ln x) = \frac{1}{2}$ ($\mathbb{R}$):** Exact: $x = e^{\pm\pi/3 + 2\pi k},\; k \in \mathbb{Z}$. *Trap:* Accumulation point at $x = 0^+$ (float underflow in §3.7 Step 1).
17. **$\ln x = -i\pi$ vs. $\ln x = i\pi$ ($\mathbb{C}$):** Exact: $\emptyset$ vs. $x = -1$. *Trap:* Strict vs. closed imaginary boundary $-\pi < \operatorname{Im} c \le \pi$.
18. **$e^{e^{x^2}} = 1$ ($\mathbb{C}$), $\cos(4x) = -1$ ($\mathbb{R}$), and $\tan z = i$ ($\mathbb{C}$):**
    - $e^{e^{x^2}} = 1$: Exact: $x = \pm\sqrt{\ln(2\pi k i) + 2\pi n i},\; k \in \mathbb{Z}\setminus\{0\},\; n \in \mathbb{Z}$. *Trap:* Exclude $k = 0$, reject single-sign $+\sqrt{\cdot}$ in §3.7 Step 2.
    - $\cos(4x) = -1$: Exact: $x = \frac{\pi}{4} + \frac{\pi}{2} k,\; k \in \mathbb{Z}$. *Trap:* Breaks §3.7 Step 1 when compared against four $2\pi$-periodic families.
    - $\tan z = i$: Exact: $\emptyset$. *Trap:* Omitted value $c = i$ of $\tan$ over $\mathbb{C}$.

---

## Proposals to Drop

* **Drop §3.7 Step 1's $\sigma = \pm 1$ affine-matching loop** and replace it with the canonical common-super-period normal form in Q5 (plus Cooper's Presburger equivalence for $d \ge 2$).
* **Drop §3.7 Step 2's bare polynomial-only comparison** over $\mathbb{C}$ (must verify full root multiplicity/distinctness and branch-sound inner equality).
* **Drop §4.3's "fewer printed symbols" metric** (name-length dependent) and replace it with Carette's name-invariant AST complexity metric.
* **Drop one-sided checking in §4.1 Step 3** (add explicit definedness guards, $\text{New} \subseteq \text{Old}$ under assumptions, and old-vs-new disjointness).
* **Note on §5 (Large answers):** A single unfactored RUR for a reducible system *is* larger (because it multiplies components into one high-degree polynomial); what beats duplicated polynomials for systems is a **factored RUR** (one small RUR per irreducible component) stored as dense/sparse coefficient arrays, while for a single irreducible polynomial like Swinnerton-Dyer $S_6(x)$, storing the polynomial once as a coefficient array + 64 dyadic intervals is optimal.

---

## Literature Notes (§8 — All Recalled From Memory, No Live Search Run)

* **Directly relied upon in this review:**
  - *J. Carette (2004), "Understanding expression simplification", ISSAC 2004* (recalled from memory) — **read first** for §4.3 (formal name-invariant AST/MDL complexity measures).
  - *A. Dolzmann & T. Sturm (1997), "Simplification of quantifier-free formulae over ordered fields", JSC 24* (recalled from memory) — **read second** for §4.2 (contextual condition simplification and canonical minimal redundant-condition elimination).
  - *R. M. Corless & D. J. Jeffrey (1996), SIGSAM Bulletin*, *Corless–Davenport–Jeffrey–Watt (2000), SIGSAM Bulletin*, and *DLMF Ch. 4* (recalled from memory) — **read third** to pin one uniform branch-cut convention (especially for $\arctan$ and $\operatorname{arccot}$) across the solver and checker.
* **Read in addition:**
  - *D. C. Cooper (1972), "Theorem proving in arithmetic without multiplication", Machine Intelligence 7* (recalled from memory) — tiny, exact decision procedure for Presburger / multi-integer index sets $K \subseteq \mathbb{Z}^d$ (Q4 & Q5).
  - *W. Kahan (1987), "Branch cuts for complex elementary functions"* (recalled from memory) — explains the exact difference between $\frac{i}{2}(\ln(1-iz) - \ln(1+iz))$, $\frac{1}{2i}\ln\frac{1+iz}{1-iz}$, and CCC on the imaginary cuts of $\arctan$.