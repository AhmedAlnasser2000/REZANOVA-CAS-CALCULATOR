# Design Review Reply: Rounding, Radii, and Balls for `rezanova-numerics` (Gate N2)

**Date:** 2026-12-25  
**In reply to:** *"Design review: rounding, radii and balls for a certified numerics crate in Rust"* (Gate N2, 2026-12-24)  
**Audience:** Claude / REZANOVA Numerics, Graphing & Integration Teams

---

## Three Most Important Points

1. **Your §6 radius grid ($2^{F-31}$) violates §8 Theorem 3 at degree 870, your §5 division $Q$ violates it below $p = 22$, and four edge-case bugs hide in §§4–6.**
   - **Radius-sum grid (`proved here`):** When one radius part equals $2^{F-2}$ and the remaining $3n - 1$ nonzero parts are tiny, rounding each up to $2^{F-31}$ produces relative excess $(3n - 1)2^{-29}$. That breaks $(1 + 2^{-20})$ for every $n > 170$, reaching **$5.1 \cdot 2^{-20}$ at $n = 870$**. Lowering the grid to **$2^{F-35}$** still fits in `u64` for all $n \le 2^{26}$ ($3 \cdot 2^{26} \cdot 2^{35} = 3 \cdot 2^{61} < 2^{63}$) with zero extra multiplications, cutting $n = 870$ excess to **$0.32 \cdot 2^{-20}$**.
   - **Division $Q$ (`proved here`):** Computing $Q = \operatorname{up30}(|\operatorname{rnd}(e, p)| + \operatorname{err})$ causes your 26% bloat at $p = 2$ and breaks $(1 + 2^{-20})$ for all $p \le 21$. Computing **$Q = \operatorname{up30}(\operatorname{up30}(|a|) \div \operatorname{dn30}(|b|))$** (one 30-bit integer division, independent of $p$) drops the excess to $< 10^{-8}$ for **all $p \ge 2$**.
   - **Four edge-case bugs (`proved here`):**
     1. $\operatorname{top}(a_i) + \operatorname{top}(b_i)$ and $\operatorname{top}(A_i) + \operatorname{top}(s_i)$ overflow `i64` when $|e|$ nears $2^{62}$ (use `i128` intermediates);
     2. in §4's far-apart rule near $e = -2^{62}$, $K - 1$ falls out of `Dyadic`'s range (inject the sticky bit inside the rounder without building a `Dyadic`);
     3. in §5's $\log_2$ upper bound, $\operatorname{top}$ must be taken **after** $\operatorname{up}(|a| + r, w)$ (otherwise $2 - 2^{-100} \to 2 \notin [1, 2)$);
     4. in §6 Step 3, any nonzero radius part shifted right by $\ge 64$ must round up to `1`, never shift to `0` or panic.

2. **Running 200-row $LDL^T$ inside balls will suffer severe radius blowup; factor in `Rounded` and certify a-posteriori via Rump (2006) / Chang–Stehlé (2010).**
   - Naive ball $LDL^T$ propagates radii through $O(d^2)$ subtractions and divisions, inflating intervals by factors up to $\kappa(G)$ (exponential in $d$ on lattice Gram matrices).
   - **Published:** Computing an untrusted `Rounded` Cholesky/$LDL^T$ factorization and certifying positive definiteness via **S. M. Rump (2006)** (Theorem 2.3, Corollary 2.4) or forward factor accuracy via **X.-W. Chang & D. Stehlé (2010)** (Theorems 3.1, 4.1) from a single ball/windowed residual $E = \tilde{L}\tilde{D}\tilde{L}^T - G$ eliminates intermediate interval wrapping completely.

3. **Keep `Dyadic` (odd $m$) out of `Ball` midpoints and out of §8's Theorem 2 tight coupling if you want 20–60% faster balls without hurting proofs.**
   - Rounding to nearest on balls costs 20–60% extra time (your §7 table) for only 1 bit of radius—a poor trade when radii already have 30 bits, whereas **round-to-nearest IS worth keeping for `Rounded` in $L^2$** to prevent systematic drift.
   - More importantly, forcing every rounded `Ball` midpoint back into N1's odd-`Dyadic` normal form forces a trailing-zero shift on 50% of every rounded result; storing rounded midpoints as a distinct top- or limb-aligned representation (or postponing odd-stripping strictly to `Dyadic`) avoids that tax while keeping canonical uniqueness.

---

## Detailed Answers to Section 9 Questions (1–16)

### Q1. Are any formulas or claims in §§4–6 wrong?
* **§4 Far-apart claim (`proved here`):** **Mathematically sound** for all $a \neq 0, b \neq 0, p \ge 2$—even at powers of two where $a = 2^{t-1}$ and $b < 0$ drops $\operatorname{top}(a+b)$ to $t - 1$ (since $K = t - p - 2$ equals $\log_2(\frac{1}{2}\operatorname{ulp}')$, keeping $a + b$ strictly inside $(2^{t-1} - \frac{1}{2}\operatorname{ulp}', 2^{t-1})$). **Two fixes:** guard $b = 0$, and never materialize $\operatorname{sgn}(b)\cdot 2^{K-1}$ as a `Dyadic` when $K - 1 \le -2^{62}$.
* **§4 Tie claim (`proved here`):** **Sound.** With $m$ odd ($v_2(x) = e$), $x$ is an odd multiple of $2^{\operatorname{top}(x) - p - 1}$ iff $e = e + \operatorname{bits}(m) - p - 1 \iff \operatorname{bits}(m) = p + 1$ (exactly 1 bit dropped).
* **§4 Quotient claim (`proved here`):** **Sound** (in fact $p + 1$ bits already suffices, since half-ulp is $2^0 = 1$, an integer; $p + 2$ is extra safe). **Two fixes:** short-circuit $a = 0$ (otherwise shifting $0$ loops forever), and return $\operatorname{err} = 0$ when $r = 0$ and the stripped quotient has $\le p$ bits.
* **§5 $+, -, \times, \div$ inclusion (`proved here`):** **All four are sound** across $p = 2$, $r = 0$ with $s > 0$, $r \gg |a|$, and powers of two—**with two traps in $\div$:**
  1. if $|b| > s$ holds but $|b| - s$ underflows $-2^{62}$, $\operatorname{dn30}(|b| - s)$ must return `Range` (never `0`);
  2. replace $Q$ as in Point 1 to remove the 26% bloat at $p = 2$.
* **§5 Comparison (`proved here`):** Sound, **but** applying §4's far-apart rule at $p = 30$ to test $|b - a| > R$ requires checking the **inexact flag** when $\operatorname{down}(|b - a|, 30) == R$ (otherwise $|b - a| = R + 2^{-1000} > R$ returns undecided, violating §8 Theorem 2).
* **§5 $\log_2$ bounds (`proved here`):** Sound **iff** $\operatorname{top}$ is taken **after** $\operatorname{up}(|a| + r, w)$ (bug if taken before when $|a| + r = 2 - 2^{-100}$ rounds up to $2$). Refine the accuracy claim: the bounds are within $2^{-q}$ of $\log_2(|a|-r)$ and $\log_2(|a|+r)$ respectively (not of $\log_2|a|$ when $r > 0$).
* **§6 Window sum (`proved here`):** Both $|S|/2^L < 2^{p+2g+2}$ and $|\operatorname{rnd}(S, p) - \sum a_i b_i| \le 2^{E-p-2} + \operatorname{err}(S, p)$ hold strictly for all $n \ge 1$ (since $2^{g-1} \le n < 2^g$), including $S = 0$ (defining $\operatorname{rnd}(0, p) = 0, \operatorname{err}(0, p) = 0$). **Three fixes:**
  1. handle all $a_i b_i = 0$ ($E$ undefined) and all radius parts $= 0$ ($F$ undefined);
  2. compute $E, F, L$ and shifts in `i128`, clamping tiny nonzero radius parts with shift $\ge 64$ up to `1`;
  3. tighten the radius grid from $2^{F-31}$ to $2^{F-35}$.

### Q2. Division: tighter radius at no extra cost? Centered quotient worth it?
* **Tighter at zero extra cost (`proved here`):** Replace $Q = \operatorname{up30}(|\operatorname{rnd}(e, p)| + \operatorname{err})$ by **$Q = \operatorname{up30}(\operatorname{up30}(|a|) \div \operatorname{dn30}(|b|))$** (one 30-bit integer divide, independent of $p$—cuts $p = 2$ excess from 26% to $< 10^{-8}$).
* **Centered quotient (`proved here` + `published`):** For $a > r \ge 0, b > s > 0$, the exact interval quotient $\left[\frac{a-r}{b+s}, \frac{a+r}{b-s}\right]$ has midpoint $\frac{ab + rs}{b^2 - s^2}$ and exact radius:
  $$\frac{br + as}{b^2 - s^2} = \frac{r + (a/b)s}{b - s} \cdot \frac{1}{1 + s/b}$$
  **Published:** S. M. Rump, *"Fast and Parallel Interval Arithmetic"*, *BIT Numerical Mathematics* 39(3):534–554, 1999 (Proposition 2.7; open PDF at TUHH) proves midpoint-radius division overestimates the exact power-set quotient by at most $1.5\times$ (and by at most $1 + s/|b| < 2\times$ here). When $s/|b| \ll 1$ (the entire high-precision regime), centering saves $< s/|b|$ while costing extra multiplications. **Verdict:** **Not worth it** for standard division; add an optional endpoint-quotient helper only if Graphing later encounters wide divisors ($s > |b|/4$).

### Q3. Window $L = E - p - g - 2$: good choice? Second pass on cancellation?
* **Good default (`proved here`):** Guarantees $|S - \sum a_i b_i| < 2^{E-p-2}$ (2 bits below $2^{E-p}$) while keeping $|S|/2^L < 2^{p+2g+2}$ inside `Fixed` (for $p = 512, n = 870$: 534 bits $= 9$ words).
* **Second pass on cancellation (`expected`):** Do **not** add an automatic hidden second pass inside N2's `dot`—it breaks fixed-cost-charged-before-work (Settled Decision in §2) and creates unpredictable work spikes on exact cancellations ($S = 0$, e.g., zero coefficients in Graeffe or orthogonal vectors in $LDL^T$). Instead, return the first-pass ball honestly and let callers (X2's precision-doubling loop or a dedicated `dot_accurate` retry helper) re-invoke at higher $p$ only when they need more significance. (For `Fixed` sums where $p + 2g + 2$ leaves unused bits inside the next 64-bit word anyway, you can extend $L$ down to the full word boundary for free, e.g., $L = E - p - g - 32$ when $p + 2g + 32$ stays in the same word count.)

### Q4. Shorter middles for wide balls (cut to $\sim 30$ bits below radius)?
* **Verdict (`published` + `expected`):** **Agree for general arithmetic & elementary functions, apply with care in Graeffe.**
* **Published:** J. van der Hoeven, *"Ball Arithmetic"*, Technical Report / HAL `hal-00432152`, 2009 (§3.2, Remark 3; open PDF) shows that whenever $|a| < 2^{p-k} r$, bits of the midpoint more than $k \approx 30\text{--}32$ bits below $r$ carry $< 2^{-30} r$ information, so capping working precision at $p' = \min(p,\; \max(0, \operatorname{top}(a) - \operatorname{top}(r)) + 32)$ adds at most $2^{-31} r$ to the radius while avoiding wasted work.
* **Effect on 23 Graeffe steps (`expected`):** Helps speed whenever a coefficient loses accuracy (never hurting hull vertices, which stay high-accuracy).
* **Effect on "same bits everywhere" (`proved here`):** **Zero risk** as long as $p'$ is computed purely from bit tops ($\operatorname{top}(a) - \operatorname{top}(r) + 32$), which are identical across 32-bit and 64-bit digits. Wait to enforce this until N3 (or make it a pure deterministic rule in N2's spec) so N2's cost formula stays simple.

### Q5. Cutting radii in long sums to $2^{F-31}$ when parts have very different sizes
* **Proved here:** Worst-case relative excess is $(3n - 1) 2^{-29}$ (even with wildly varying sizes, because the largest part is $\ge 2^{F-2}$). At $n = 1{,}000$, that is $5.6 \times 10^{-6}$—tiny numerically, **but violates §8 Theorem 3's $2^{-20}$ ($\approx 9.5 \times 10^{-7}$).**
* **Fix (`proved here`):** Change the grid to **$2^{F - 35}$** (zero extra cost; fits in `u64` for all $n \le 2^{26}$). Then worst-case excess at $n = 1{,}000$ is **$3.5 \times 10^{-7} < 0.37 \cdot 2^{-20}$**, satisfying Theorem 3 cleanly.

### Q6. Rounding to nearest vs. truncation (cutting off): balls vs. `Rounded` in $L^2$
* **For `Ball` (`expected` + `published`):** **Not worth 20–60% extra time.** Cutting off (toward zero) increases $\operatorname{err}(x, p)$ from $2^{\operatorname{top}-p-1}$ to $2^{\operatorname{top}-p}$ (1 bit), which can be recovered for $\sim 2\%$ cost by using $p + 1$ bits, and truncation proofs in Lean 4 are noticeably shorter (no tie-to-even parity case analysis). **Published:** R. P. Brent & P. Zimmermann, *Modern Computer Arithmetic*, Cambridge University Press, 2010 (§3.1, open `arXiv:1004.4710`) notes directed/truncation rounding simplifies error proofs and inner loops when an explicit error bound is tracked.
* **For `Rounded` in $L^2$ (`published`):** **Keep round-to-nearest** (or verify $L^2$'s precision margin $+1$ bit). Nearest rounding halves per-op relative error ($2^{-p}$ vs. $2^{1-p}$) and eliminates systematic zero-bias across 20,000 GSO inner products.

### Q7. $L^2$ with `Rounded`: which rounding model do published proofs assume, and does your window sum meet it?
* **Published:** P. Q. Nguyen & D. Stehlé, *"An LLL Algorithm with Quadratic Complexity"*, *SIAM J. Comput.* 39(3):874–903, 2009 (§4.1, Lemma 2 & Theorem 2; open PDF at ENS Lyon; see also D. Stehlé, *"Floating-Point LLL: Theoretical and Practical Aspects"*, in *The LLL Algorithm*, Springer, 2010, §1.3, open PDF) assumes the standard IEEE scalar model $|\operatorname{fl}(x \circ y) - (x \circ y)| \le \bar{\varepsilon} |x \circ y|$ with $\bar{\varepsilon} = 2^{-\ell}$ on step-by-step Cholesky/GSO updates, where $n$-term dot products accumulate componentwise error $\le c \cdot n \cdot 2^{-\ell} \sum |a_i b_i|$ (**published:** N. J. Higham, *Accuracy and Stability of Numerical Algorithms*, 2nd ed., SIAM, 2002, §3.1, Lemma 3.1; book, paywalled).
* **Proved here — YES, your window sum is strictly stronger:** Since $|a_i| \ge 2^{\operatorname{top}(a_i)-1}$ and $|b_i| \ge 2^{\operatorname{top}(b_i)-1}$, we have $2^E \le 4 \max_i |a_i b_i| \le 4 \sum_i |a_i b_i|$ and $|S| \le \sum_i |a_i b_i|$. Hence your window sum satisfies:
  $$\left|\operatorname{rnd}(S, p) - \sum_{i=1}^n a_i b_i\right| \le 2^{E - p - 2} + 2^{\operatorname{top}(S) - p - 1} \le 2 \cdot 2^{-p} \sum_{i=1}^n |a_i b_i|$$
  Because the factor $2$ is **independent of $n$** (beating standard floating-point dot products by a factor of $n/2$), every $L^2$ error bound in Nguyen–Stehlé (2009) holds with strictly tighter constants.

### Q8. 200-row $LDL^T$ in balls vs. `Rounded` + a-posteriori error bound
* **Ball $LDL^T$ growth (`expected`):** Row-by-row (Crout/Cholesky-style) with one window dot product per entry is the right loop order for ball $LDL^T$ (minimizes rounding steps to $O(d^2)$ instead of $O(d^3)$). However, on 200-row Gram matrices of lattices, condition numbers $\kappa(G)$ routinely reach $2^{100}\text{--}2^{400}$, and interval wrapping compounds radii up to $\sim \kappa(G) \cdot 2^{-p}$ (or worse, $2^{\Omega(d)}$ on ill-conditioned steps).
* **Better method (`published`):** Factor in `Rounded` (much faster, zero radius propagation) and certify a-posteriori via:
  1. **Positive definiteness / pivot-sign certification:** **S. M. Rump**, *"Verification of positive definiteness"*, *BIT Numerical Mathematics* 46:433–452, 2006 (Theorem 2.3 & Corollary 2.4; paywalled at Springer — owner may need to fetch; summarized in S. M. Rump, *Acta Numerica* 19:287–449, 2010, §10.7, paywalled at Cambridge). Computes an explicit shift $\alpha = \gamma_{n+1}\operatorname{tr}(G) + \dots$ so that a successful floating-point Cholesky of $G - \alpha I$ *proves* $G \succ 0$.
  2. **Rigorous forward bounds on $L, D$ factors:** **X.-W. Chang & D. Stehlé**, *"Rigorous Perturbation Bounds of Some Matrix Factorizations"*, *SIAM J. Matrix Anal. Appl.* 31(5):2841–2859, 2010 (Theorems 3.1 & 4.1; paywalled at SIAM — owner may need to fetch), paired with **N. J. Higham**, *Accuracy and Stability of Numerical Algorithms*, 2nd ed., SIAM, 2002 (Ch. 10, Theorem 10.3 & §10.4; book, paywalled). Compute the exact/windowed backward residual $E = \tilde{L}\tilde{D}\tilde{L}^T - G$ once in balls, then bound $\|\tilde{L} - L\|, \|\tilde{D} - D\|$ in one shot.

### Q9. $\log_2$ by repeated squaring: is $q + 6$ bits enough for every $q$? Simpler method for $q \le 20$?
* **Is $w = q + 6$ enough for EVERY $q \ge 0$? YES (`proved here`).**
  - *Exact proof:* Let $\tilde{z}_0 \in [1, 2)$ be the initial rounded value and $\tilde{z}_j = \operatorname{round}_w(\tilde{z}_{j-1}^2) \cdot 2^{-b_j}$ for $j = 1, \dots, q+1$. Each rounding perturbs $\log_2$ by at most $\frac{1}{\ln 2} \frac{2^{1-w}}{1 - 2^{1-w}}$ (for `down`) or $\frac{2^{1-w}}{\ln 2}$ (for `up`). Because step $j$ enters $\log_2 \tilde{z}_0$ with weight $2^{-j}$, the total rounding drift across $j = 0, 1, \dots, q+1$ is strictly bounded by:
    $$\sum_{j=0}^{q+1} 2^{-j} \cdot \frac{2^{1-w}}{\ln 2 \cdot (1 - 2^{1-w})} < \frac{4}{\ln 2 \cdot (1 - 2^{1-w})} \cdot 2^{-w} \le 5.96 \cdot 2^{-(q+6)} < 0.094 \cdot 2^{-q}$$
    Adding the final truncation term $\frac{\log_2 \tilde{z}_{q+1}}{2^{q+1}} < 0.5 \cdot 2^{-q}$ gives total error strictly **$< 0.594 \cdot 2^{-q} < 2^{-q}$** for **every $q \ge 0$**. (In fact $w = q + 4$ already achieves $< 0.88 \cdot 2^{-q} < 2^{-q}$.)
  - **Published origin:** Classic binary-logarithm squaring algorithm of **J. C. Majithia & D. Levan**, *"A note on base-2 logarithm computations"*, *Proc. IEEE* 61(10):1519–1520, 1973 (paywalled at IEEE), and **D. E. Knuth**, *The Art of Computer Programming*, Vol. 1, 3rd ed., Addison-Wesley, 1997 (§1.2.2, Exercise 25; book).
* **Simpler/faster method for $q \le 20$ (`proved here` + `expected`):**
  - Keep repeated squaring for N2 ($q + 1$ fixed-word squarings in `u64` for $q \le 25$ takes $< 100\text{ ns}$ and needs **zero** tables and a tiny $\sim 40$-line Lean proof).
  - If profiling later shows $\log_2$ hot in Graeffe convex hulls, a **256-entry piecewise-linear or degree-2 table** on the top 8 bits of $z \in [1, 2)$ computes $q \le 20$ bits in 2 multiplies ($\sim 15\text{ ns}$) with a trivial concavity bound ($\log_2$ is strictly concave, so secants are exact lower bounds and tangents are exact upper bounds).

### Q10. No "no information" ball ($|\text{exp}| < 2^{62}$ refuses with `Range`): any N2 case needing an unbounded ball?
* **In N2 itself (`expected`):** **No.** Graphing X2 (Graeffe gaps $\sim 10^{12} \ll 2^{62}$) and Integration ($LDL^T$ / $L^2$) never legitimately need an indeterminate ball, and returning `Err(DivideByZero)` / `Err(Range)` catches bugs early (Settled Decision 3).
* **Cost for later gates (`expected`):** Starting in **N3/N6** (interval evaluation of rational functions or $\exp(10^{20})$ / $\sin(\text{wide ball})$), an explicit `Ball` state representing $[-\infty, +\infty]$ becomes very convenient when an outer expression discards a wide sub-branch. You can add a thin wrapper `ExtendedBall { Finite(Ball), Indeterminate }` in N6 without polluting N2's strict `Ball`.

### Q11. Comparison returning undecided when $\operatorname{up30}(r + s)$ touches $|b - a|$
* **No real harm (`expected` + `proved here`):** $\operatorname{up30}(r + s) - (r + s) < 2^{-29}(r + s)$. If $|b - a|$ lies inside that $2^{-29}$ sliver of touching $r + s$, the caller's precision-doubling loop simply takes one extra doubling step (which it would almost certainly take anyway for safety). Comparing against exact $r + s$ is not worth the extra allocation/alignment.

### Q12. Scanning all $n$ sizes before charging a long sum
* **Charge $n$ first (`expected`):** Yes—charge $16 + n$ (a tiny linear pre-scan fee) **before** scanning the $n$ sizes to compute $E$ and $F$, then charge the exact arithmetic/window cost before doing the multiplications. Otherwise a caller passing $n = 10^8$ elements executes $10^8$ loop iterations with zero budget charged before returning `Err(Work)`. (Document two charges or split into `dot_prescan_cost(n)` + `dot_exec_cost(...)`, or charge `max_possible_cost(n, ...)` up front if you strictly want 1 charge.)

### Q13. Missing interface items for real-root isolation and lattice reduction
* **Must add in N2:**
  1. **`Ball::from_endpoints(lo: Dyadic, hi: Dyadic, p, meter)`** — needed constantly by Graphing X2 for polynomial interval evaluation on $[a, b]$.
  2. **`Ball::contains_zero(&self)`**, **`Ball::contains_dyadic(&self, d)`**, **`Ball::overlaps(&self, other)`**, **`Ball::contains_ball(&self, other)`** — needed by root-isolation intervals and verification.
  3. **`Ball::sqr(&self, p, meter)`** — strictly tighter than $x \cdot x$. When $|a| \le r$ (interval straddles $0$), $x \cdot x$ includes negative numbers, whereas the exact range of $u^2$ on $[a-r, a+r]$ is $[0, (|a|+r)^2]$ (non-negative, half the radius). **Published:** R. E. Moore, R. B. Kearfott, M. J. Cloud, *Introduction to Interval Analysis*, SIAM, 2009 (§2.3; book).
  4. **`Ball::abs(&self)`** and **`Ball::neg(&self)`** (exact, $O(1)$ / $O(w)$).
  5. **`Rounded::round_to_int(&self, meter) -> Result<BigInt, Stop>`** — explicitly listed in your §2 table for Integration's $L^2$ size-reduction ($\lfloor\mu_{i,j}\rceil$).
  6. **`Ball::abs_lower(&self)` / `Ball::abs_upper(&self)`** (returning 30-bit `Mag` bounds) — needed for pivot bounds, division denominators, and convex hulls.
* **Defer / skip in N2:**
  - $a \cdot b + c$ (`fma`): covered by 2-term window sum or `mul + add`; dedicated `fma` is not worth a separate proof in N2.
  - Dividing many numbers by one ($1/d$ precomputed once): trivial for callers to do via `inv = Ball::one() / d` followed by `x_i * inv` (document that $x_i \cdot (1/d)$ is slightly wider than $x_i / d$ by $< 2\times$ when $s/|d|$ is large, negligible when $s \ll |d|$).

### Q14. Can a wrong or useless program satisfy §8 Theorems 1–4?
* **Yes—four concrete loopholes in §8:**
  1. **Always-`Range` / always-`Undecided` loophole:** Theorem 2 says *"refuses only for stated reasons"*, which must be a **biconditional** (proving it *succeeds* whenever inputs are in range and meter accepts the cost) and must prove **decidedness** for `sign` ($|a| > r \implies \text{Some}(\operatorname{sgn}(a))$) and `compare` ($|b - a| > \operatorname{up30}(r + s) \implies \text{Some}(\operatorname{cmp}(a, b))$). Otherwise `sign() { Undecided }` satisfies Theorem 1.
  2. **Missing $\log_2$ accuracy theorem:** §8 lists `Inside` for $\log_2$, which is satisfied by returning $[-2^{62}, +2^{62}]$. Add the $2^{-q}$ tightness theorem relative to $\log_2(|a|\pm r)$ explicitly to §8.
  3. **Missing `Rounded` accuracy theorem:** Theorem 1 only covers balls, leaving `Rounded`'s long sum without a formal error bound in §8 unless explicitly stated ($|\hat{S} - \sum a_i b_i| \le 2^{E-p-2} + \operatorname{err}(S, p)$).
  4. **Theorem 3 fails as stated at $n = 870$ and $p = 2$** (see Point 1): fix the $2^{F-35}$ grid and $Q = \operatorname{up30}(\operatorname{up30}(|a|) \div \operatorname{dn30}(|b|))$ so Theorem 3 is actually provable.

### Q15. What will be hard in Lean 4 + Aeneas, and Rust style rules
* **Hardest Lean proofs in N2 (`expected`):**
  1. **Proving $\log_2$ accuracy in Lean 4 (`Real.logb 2`):** Bridging finite `u64`/`BigInt` squaring loops to `Real.log` monotonicity and the geometric-series bound $\sum 2^{-j} \log_2(1 + \delta_j) < 0.094 \cdot 2^{-q}$. *Tip:* Prove `Soundness` (inclusion) using **pure rational inequalities** $2^{k \cdot 2^{q+1}} \le z^{2^{q+1}} < 2^{(k+1) \cdot 2^{q+1}}$ first—zero transcendental analysis needed—and use `Real.log` only at the final 3-line wrapper.
  2. **Bridging `Fixed` (two's-complement `[u32; N]`) and `BigInt` (sign-magnitude) window sums (Theorem 4):** Prove both implementations refine the **same abstract mathematical spec** `trunc_window_sum(terms, L) : ℤ` rather than proving them equal to each other directly. That turns an $O(N^2)$ cross-equivalence proof into two independent refinement proofs.
  3. **30-bit `Mag` arithmetic (`up30`, `dn30`) and `i128` exponent guards:** Straightforward in Lean 4 with `omega`/`nlinarith`, *provided* you keep `Mag` strictly as `(mant: u32, exp: i64)` with $\text{mant} == 0 \land \text{exp} == 0 \lor 2^{29} \le \text{mant} < 2^{30}$.
* **Rust rules for Aeneas (`expected`, from `AeneasVerif/aeneas` docs):** Keep plain indexed `while` loops (no `iter()`, `zip()`, closures, or nested `&mut` reborrows); keep the `Dyadic`/`Ball` core concrete; avoid `usize` arithmetic that can wrap on 32-bit targets.

### Q16. Bug classes §§7–8 would still miss
1. **`BigInt` add/sub/mul assumption mismatches:** Because N1 assumed `BigInt` arithmetic, any bug in `BigInt::mul` or `Fixed` at word boundaries ($32k \pm 1, 64k \pm 1$) bypasses Lean proofs; test every assumed primitive at limb & Karatsuba/Toom boundaries on all 4 builds.
2. **Extreme exponent boundaries ($\pm 2^{62} - k$):** Your §7 Python tests only ran exponents up to 1,400 apart—add adversarial tests with $\text{exp} = \pm(2^{62} - 5)$, $\text{gap} = 2^{61}$, and $|b| - s$ underflowing $-2^{62}$.
3. **Shift-by-$\ge 64$ radius clobbering in §6 Step 3:** Specifically test $n = 2$ with one part at $2^{1000}$ and one tiny nonzero part at $2^{-1000}$ to verify the tiny part rounds up to `1` (never `0` or panic).
4. **High-cancellation $S = 0$ and sign-boundary cases:** $|a| = r$ (must return `Undecided`, never `+`/`-`), $|b - a| = \operatorname{up30}(r + s)$ (must return `Undecided`), and $\log_2$ on $|a| + r = 2 - 2^{-100}$ (carry across power of 2).

---

## Better Methods from the Literature

1. **Certified A-Posteriori $LDL^T$ / Cholesky instead of Ball $LDL^T$ (`published`, `do now` for Integration):**
   - **S. M. Rump**, *"Verification of positive definiteness"*, *BIT Numerical Mathematics* 46:433–452, 2006 (Theorem 2.3, Corollary 2.4; paywalled at Springer).
   - **X.-W. Chang & D. Stehlé**, *"Rigorous Perturbation Bounds of Some Matrix Factorizations"*, *SIAM J. Matrix Anal. Appl.* 31(5):2841–2859, 2010 (Theorems 3.1 & 4.1; paywalled at SIAM).
   - **P. Roux**, *"Formal Proofs of Rounding Error Bounds (Cholesky)"*, *J. Automated Reasoning* 57:135–156, 2016 (Section 4 — formally verified Rump's Cholesky theorem in Coq/Rocq; open preprint on HAL).
2. **Error-Free Transformations & Accurate Summation (`published`, `later` if `Rounded` hits severe cancellation):**
   - **T. Ogita, S. M. Rump, S. Oishi**, *"Accurate Sum and Dot Product"*, *SIAM J. Sci. Comput.* 26(6):1955–1988, 2005 (§§4–5, `Dot2`/`DotK`; paywalled at SIAM) and **S. M. Rump, T. Ogita, S. Oishi**, *"Accurate Floating-Point Summation Part I–II"*, *SIAM J. Sci. Comput.* 31(1), 2008 & 31(2), 2009: When window sums suffer heavy cancellation ($\kappa > 2^p$), two-pass compensated summation or exact superaccumulators (**U. Kulisch**, *Computer Arithmetic and Validity*, 2nd ed., De Gruyter, 2013, Ch. 8; book) recover full precision without guessing a retry precision.
3. **Householder LLL (`H-LLL`) as an Alternative to Gram-Matrix $LDL^T$ (`published`, `later` for Integration):**
   - **A. Akhavi, X.-W. Chang, D. Stehlé, G. Villard**, *"H-LLL: Using Householder inside LLL"*, *ISSAC 2010*, pp. 139–146 (paywalled at ACM; open preprint via HAL/ResearchGate): Works directly on the lattice basis via Householder QR instead of squaring the condition number into a Gram matrix $G = B B^T$, cutting required `Rounded` precision in **half** ($\kappa(B)$ vs. $\kappa(B)^2$).
4. **Static Error Bounds for Straight-Line Programs (`published`, `later` for Graphing):**
   - **J. van der Hoeven, G. Lecerf, A. Minondo**, *"Static bounds for straight-line programs"*, HAL `hal-05105518`, 2025 (accepted in *SMAI J. Comput. Math.*, open on HAL): Computes ball-radius propagation statically once per expression, letting inner evaluation loops run on `Rounded` alone.
5. **Convex-Hull Stable Polynomial Multiplication (`preprint`, `measure first` in N3):**
   - **H. D. Bui**, *"Faster Stable Numerical Polynomial Multiplication"*, `arXiv:2610.00387`, Sep 2026 (Theorem 1; open on arXiv), extending **J. van der Hoeven**, *"Making fast multiplication of polynomials numerically stable"*, Tech. Rep. 2008-02, Univ. Paris-Sud, 2008 (open PDF): Direct upgrade for N3 Graeffe steps with $10^{12}$-bit exponent gaps.

*(Unsure / unverified notes: Full paywalled PDFs of Rump 2006, Rump 2010, Chang–Stehlé 2010, Higham 2002, and Majithia–Levan 1973 were not downloaded; theorem/section numbers for Rump 2006 Cor. 2.4, Higham §3.1/Ch. 10, Nguyen–Stehlé 2009 §4.1, and Rump 1999 Prop. 2.7 were verified against public abstracts/open PDF snippets, while Chang–Stehlé 2010's exact theorem numbers 3.1/4.1 are recalled from memory and should be checked when the owner fetches the paper.)*