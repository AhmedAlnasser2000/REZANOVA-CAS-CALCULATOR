# `rezanova-equation-w2a-review.md` — Equation `W2a` Review, Guardrails & Advanced Solver Machinery

**Target Gate:** `W2a` (`rezanova-equation` — Univariate Factorization Over $\mathbb{Z}$ with LLL & van Hoeij's Recombination)

**Date:** 2026-12-11

**Status:** **APPROVED WITH MANDATORY CORRECTIONS & GUARDRAILS.** The overall `W2a` plan (Zassenhaus below a threshold + Hart–van Hoeij–Novocin CLD recombination above it, deterministic `BigInt`-backed $L^2$ vs. integral LLL benchmark, exact final verification) is sound, but §4 contains **two serious traps** that must be fixed before coding:

1. **Exact rational Gram–Schmidt cutting (§4) will blow up:** Computing exact $\mathbb{Q}$ Gram–Schmidt norms on every cutting step causes severe coefficient swell (explicitly documented as a $5\times\text{--}10\times$ slowdown pitfall in FLINT 3.3 by F. Johansson, Aug 2025). Replace it with **certified multiprecision interval/ball Gram–Schmidt** (with exact $\mathbb{Q}$ fallback only on the rare inconclusive boundary).
2. **Incomplete correctness argument for non-monic $f$ ($\operatorname{lc}(f) \ne 1$) and early lifting termination (§4):** The CLD formulation must use $f \cdot f_i' / f_i \pmod{p^a}$ (not $f_i'/f_i$) so true-factor CLD vectors remain integral when $\operatorname{lc}(f) \ne 1$, and early partition testing must be explicitly separated from the proven cutting bound.

Every claim below separates **published/proved results** (with checked citations) from **our own recommendations**, and every suggestion strictly satisfies §1's ground rules (pure in-house Rust, `no_std`/Wasm-safe, zero hardware floats, deterministic `Ctx` work budget, exact verification).

---

## 1. Answers to §7 Questions (Q1–Q9)

### Q1. Which van Hoeij Variant? Lifting Schedule & Early Partition Testing

* **Choice: Hart–van Hoeij–Novocin (2011) with CLDs (Coefficients of the Logarithmic Derivative) — strongly preferred over van Hoeij (2002) traces.**
  * *Source:* **W. Hart, M. van Hoeij & A. Novocin**, *"Practical polynomial factoring in polynomial time"*, *Proc. ISSAC 2011*, pp. 163–170, DOI: `10.1145/1993886.1993914` (§2.3 & Main Algorithm); theoretical complexity in **M. van Hoeij & A. Novocin**, *"Gradual sub-lattice reduction and a new complexity for factoring polynomials"*, *Algorithmica* 63(3):616–633, 2012 (LATIN 2010), DOI: `10.1007/s00453-011-9530-9`.
  * *Why:* Power-sum traces (van Hoeij 2002) require inverting $\operatorname{lc}(f)$ and grow rapidly with degree; CLDs $c_{i,j} = [x^j]\bigl(f \cdot f_i'/f_i \bmod p^a\bigr)$ stay **integral** even for non-monic $f$, have tight explicit bounds via optimal radius $R > 0$ (minimizing $\max(B_1(R), B_2(R))$ in Hart–van Hoeij–Novocin 2011), and carry straight over to `W2b` (Belabas–van Hoeij–Klüners–Steel 2009).
* **Lifting schedule (`[Standard practice]` + `[Recommendation]`):**
  * Do **not** lift to the full Mignotte bound $2|\operatorname{lc}(f)| B$ up front! Lift **lazily** in doubling steps $p^{a_0}, p^{a_1}, \dots$ starting from a small initial precision $a_0$ (enough for the first few CLD columns, typically $p^{a_0} > 2^{30} \cdot \text{bound}_0$).
  * Feed CLD columns gradually (choosing both high-degree and low-degree columns, which have the smallest CLD bounds $B_1(R), B_2(R)$), running LLL + cutting after each batch.
  * **Early partition testing:** The moment cutting reduces the basis to a $0/1$ partition of $\{1, \dots, r\}$ (even at low precision $p^a \ll 2|\operatorname{lc}(f)|B$), **test it immediately**: rebuild the candidate factors $\operatorname{lc}(f) \prod_{i \in S_k} f_i \bmod p^a$ in symmetric representation, take primitive parts, and check exact division into $f$. If all parts divide $f$ and their product equals $f$, **stop immediately**—you never needed the Mignotte bound. Only lift to higher $p^a$ if the partition check fails or the basis is not yet a $0/1$ partition.

---

### Q2. Is the Correctness Argument in §4 Complete?

**No — three gaps must be closed:**

1. **Non-monic $f$ ($\operatorname{lc}(f) \ne 1$):**
   * For any true factor $g \in \mathbb{Z}[x]$ of $f$, $f \cdot g'/g = (f/g) \cdot g' \in \mathbb{Z}[x]$ is **automatically integral**, and its coefficients are bounded by the CLD bound $C_j$ of Hart–van Hoeij–Novocin (2011, §2.3) / **K. Belabas, M. van Hoeij, J. Klüners & A. Steel**, *"Factoring polynomials over global fields"*, *J. Théor. Nombres Bordeaux* 21(1):15–39, 2009, DOI: `10.5802/jtnb.655` (`arXiv:math/0409510`, §3).
   * When rebuilding a candidate factor from a $0/1$ part $S_k$, multiply $\prod_{i \in S_k} f_i \bmod p^a$ by $\operatorname{lc}(f)$ before symmetric reduction, then take the primitive part in $\mathbb{Z}[x]$ and test exact divisibility into $f$.
2. **Exact cutting bound after column scaling:**
   * If column $j$ (CLD coefficient $j$) is scaled by $1 / s_j$ (or the $0/1$ identity block is scaled by $S_0$) so that every true factor's $0/1$ vector $v = (S_0 \cdot e_S,\; \tilde{c}_1, \dots, \tilde{c}_k)$ has proven squared Euclidean norm $\|v\|_2^2 \le B_{\text{cut}}^2$:
   * **Cutting theorem (`[Proved]`):** If $b_1, \dots, b_d$ is a basis of $L$ with Gram–Schmidt orthogonalization $b_1^*, \dots, b_d^*$ and $\|b_d^*\|_2^2 > B_{\text{cut}}^2$, then **no** vector $v \in L$ with $\|v\|_2^2 \le B_{\text{cut}}^2$ can have a nonzero $b_d$-coordinate (since $\|v\|_2^2 \ge |c_d|^2 \|b_d^*\|_2^2 \ge \|b_d^*\|_2^2 > B_{\text{cut}}^2$ for any integer $c_d \ne 0$). Dropping $b_d$ is therefore **100% exact**—provided $\|b_d^*\|_2^2 > B_{\text{cut}}^2$ is **rigorously certified** (never guessed from uncertified floats!).
3. **Final reconstruction does NOT need Mignotte precision:**
   * As in §4 item 2, once cutting has proved that every true factor lies in the span of the $0/1$ partition $S_1, \dots, S_t$, **exact division** of each candidate primitive part into $f$ plus $\prod_{k=1}^t g_k = f$ proves both divisibility and **irreducibility** of every $g_k$—regardless of whether $p^a$ reached the Mignotte bound.

---

### Q3. $L^2$ Precision & Multiprecision Float Base

* **Exact proven precision of Nguyen–Stehlé $L^2$:**
  * *Source:* **P. Q. Nguyen & D. Stehlé**, *"An LLL algorithm with quadratic complexity"*, *SIAM J. Comput.* 39(3):874–903, 2009, DOI: `10.1137/070705702`.
  * *Theorem:* For a $d$-dimensional integer lattice basis with vectors of norm $< B$, $L^2$ provably terminates and outputs an LLL-reduced basis using floating-point precision of **$(\log_2 3) \cdot d + O(1) \approx 1.585\,d$ bits** (specifically $O(d)$ bits, **completely independent of $\log B$**!), running in $O\bigl(d^2 n (d + \log B)\log B \cdot M(d)\bigr)$ bit operations.
  * In practice, for $d \le 100$, **$2d + 64$ bits** (e.g., $128\text{--}264$ bits) is safely above the theoretical threshold and tiny for `rezanova-bigint`.
* **Is a `BigInt`-backed multiprecision float (`bigfloat.rs`) the right base?**
  * **Yes (`[Recommendation]`)** — it is 100% deterministic across native 64-bit, native 32-bit, and `wasm32` (satisfying §1 Rule 2 with zero hardware float dependence).
  * **Key engineering detail:** Represent `BigFloat` as `(mantissa: BigInt, exp: i64)` with fixed working precision $P$ bits (truncating/rounding to nearest-even on every op). Even better: also provide a **certified dyadic interval `(lo, hi)`** wrapper (`BigBall` = `(mid, rad)`) on top of the exact same `BigInt` mantissa so you can certify the cutting test $\|b_d^*\|_2^2 > B_{\text{cut}}^2$ in $O(d^3)$ ball ops instead of exact $\mathbb{Q}$ Gram–Schmidt!

---

### Q4. Best Exact Integral LLL Variant (Dimension $\le 100$, Small Entries)

* **Choice: Cohen Algorithm 2.6.7 (integral de Weger LLL) with lazy/early size reduction (`[Standard practice]`).**
  * *Source:* **H. Cohen**, *A Course in Computational Algebraic Number Theory*, GTM 138, Springer, 1993, §2.6, Algorithm 2.6.7 (implementing **B. M. M. de Weger**, *J. Number Theory* 26:325–367, 1987).
  * *Why:* Stores Gram–Schmidt determinants $d_k \in \mathbb{Z}$ and scaled $\lambda_{i,j} = d_j \mu_{i,j} \in \mathbb{Z}$ with exact integer divisions (zero rational `gcd` churn).
  * *Guardrail:* Use $\delta = 3/4$ (or $0.99$ only if measured faster; on knapsack lattices $\delta = 3/4$ is usually faster because we only need cutting, not ultra-tight SVP). Do **not** add deep insertions to the exact integral LLL (deep insertions lose the polynomial-time bound and rarely beat standard $L^2$ on van Hoeij lattices).
  * *Expected benchmark outcome:* At $d \le 20$, integral LLL and $L^2$ are competitive; for $d \ge 30$ (like $S_6$ with $r \ge 32$, or L430), **`BigFloat` $L^2$ will crush integral LLL by $10\times\text{--}100\times$** because integral LLL's determinant bit-lengths grow as $O(d \log B)$ while $L^2$'s precision stays $O(d)$.

---

### Q5. Threshold & Cheap Pre-Recombination Steps

* **Switch on $r$ (number of modular factors), NOT raw subset count**—typically **$R \approx 12\text{--}16$** (`[Standard practice]`; measure on your stress set). Note that even for $r = 16$, $2^{15} = 32{,}768$ subsets is cheap only if the constant-term filter rejects $> 99\%$ of them.
* **Cheap pre-steps that slash $r$ or prove irreducibility in microseconds (all 100% exact, zero parity risk on answers):**
  1. **Sample more primes (5–10 primes, not just 3) + Musser's degree-set intersection (`[Proved]`):**
     * *Source:* **D. R. Musser**, *"On the efficiency of a polynomial irreducibility test"*, *J. ACM* 25(2):271–282, 1978, DOI: `10.1145/322063.322071`.
     * For each good prime $p_i$, DDF gives the multiset of modular factor degrees, whose subset sums form a bitset $S(p_i) \subseteq \{0, 1, \dots, n\}$ of possible factor degrees over $\mathbb{Z}$. Maintain $S = \bigcap_i S(p_i)$ as a tiny bitset (e.g., `[u64; 4]` for $n \le 256$).
     * If $S = \{0, n\}$: **$f$ is proved irreducible over $\mathbb{Z}$ immediately**—skip Hensel lifting and recombination completely!
     * Otherwise, pick the prime $p^*$ with the fewest modular factors $r$ (and pass the bitset $S$ into Zassenhaus to skip every subset whose degree is not in $S$!).
  2. **Deflation ($f(x) = g(x^k)$) before factoring (`[Proved]`):**
     * If $k = \gcd\{i : [x^i]f \ne 0\} > 1$, factor $g(y)$ first, then for each irreducible factor $h(y)$ recursively factor $h(x^k)$ (using prime factors of $k$). Cuts degree and $r$ dramatically on cyclotomics, binomials, and even/symmetric polynomials (like $\sin 4x + \sin 6x = 1$!).
  3. **Linear / rational roots ($x - a/b$) and content/mirror check:** Strip all degree-1 factors via rational-root or $r$-size-1 Zassenhaus first (just $r$ trial divisions!).

---

### Q6. Standard Literature Stress Set (Exact Definitions)

1. **Swinnerton-Dyer polynomials $S_k(x)$ ($k = 3, 4, 5, 6, 7$):**
   * Defined inductively by $S_0(x) = x$, $S_k(x) = \operatorname{res}_y\bigl((x + y)^2 - p_k, S_{k-1}(y)\bigr)$ where $p_k$ is the $k$-th prime ($2, 3, 5, 7, 11, 13, 17$).
   * Degree $2^k$, **irreducible over $\mathbb{Z}$**, yet splits into factors of degree $\le 2$ modulo **every** prime $p$ ($r \ge 2^{k-1}$: $S_6$ has degree $64, r \ge 32$; $S_7$ has degree $128, r \ge 64$). (*Knuth TAOCP vol. 2 §4.6.2; Hart–van Hoeij–Novocin 2011; F. Johansson 2025.*)
2. **Composed sums / products of irreducible polynomials (directly modeling L430!):**
   * $f(x) = \operatorname{res}_y\bigl(A(y), B(x - y)\bigr)$ where $A, B$ are irreducible of degrees $d_1, d_2$ (e.g., $A, B$ cyclotomic or $x^6 - 2, x^6 - 3$, or $A = B$ of degree $12 \implies$ degree $144$). Tests high $r$ with **nontrivial** factorizations (unlike $S_k$, which is irreducible).
3. **Products of cyclotomic polynomials $\Phi_m(x)$ and $x^n - 1$:**
   * E.g., $\prod_{d \mid 60} \Phi_d(x)$ or $\Phi_{105}(x) \cdot \Phi_{165}(x)$ (degree $128$, nontrivial coefficients, splits heavily mod $p \equiv 1 \pmod{15}$).
4. **Non-monic & large-leading-coefficient stress tests:**
   * $f(x) = c_1 c_2 \cdot g_1(x) g_2(x)$ where $g_1(x) = \operatorname{rev}(S_4(x))$ (large $\operatorname{lc}$) or $g_1(x) = 10007 x^{16} + \dots$, testing that non-monic CLDs and $\operatorname{lc}(f)$-scaled reconstruction work without overflow or precision loss.
5. **Unbalanced factor degrees:**
   * $f(x) = (x^2 + 1) \cdot S_5(x)$ (degree $34$, one tiny factor + one huge irreducible factor) and $\bigl(\prod_{k=1}^{10} (x^2 + k)\bigr) \cdot S_5(x)$.
6. **Classic van Hoeij / FLINT heavy benchmarks (for post-W2a stress):**
   * The Mathieu-group resolvents $M_{12,5}$ (degree $792$, $72$ local factors, $1$ global factor) and $M_{12,6}$ (degree $924$, $84$ local factors, $2$ global factors) from **M. van Hoeij** (2002, *JNT* 95:167–189) and **F. Johansson** (*"Optimizing multiprecision LLL in FLINT"*, Aug 2025).

---

### Q7. Documented Implementation Pitfalls (FLINT, PARI, NTL, Magma)

1. **Exact $\mathbb{Q}$ Gram–Schmidt certification blowup (FLINT 3.3, F. Johansson, Aug 2025):**
   * *Source:* **F. Johansson**, *"Optimizing multiprecision LLL in FLINT"*, `https://fredrikj.net/blog/2025/optimizing-multiprecision-lll-in-flint/` (Aug 21, 2025).
   * *Pitfall:* Jumping directly to exact rational (`fmpq`) Gram–Schmidt to verify LLL-reducedness or cutting bounds causes massive coefficient blowup and $5\times\text{--}10\times$ random slowdowns.
   * *Fix:* Use **certified multiprecision ball/interval Gram–Schmidt** (using `BigFloat` with outward rounding) for the cutting test $\|b_d^*\|_2^2 > B_{\text{cut}}^2$; fall back to exact $\mathbb{Q}$ Gram–Schmidt *only* when the ball straddles $B_{\text{cut}}^2$.
2. **Choosing a bad prime $p$ with huge $r$:**
   * Sampling only 3 primes can land on a prime where $r$ is $2\times\text{--}3\times$ larger than necessary (squaring or cubing LLL cost). Sample 5–10 primes (with Musser degree-set intersection) and pick the smallest $r$.
3. **Unbalanced factor degrees + premature lifting:**
   * When $f$ has small factors alongside a large irreducible factor, running LLL on all $r$ factors at once wastes work; strip size-$1$ (and optionally size-$2$) factors by cheap trial division before entering van Hoeij.
4. **Large $\operatorname{lc}(f)$:**
   * Multiplying candidate factors by $\operatorname{lc}(f)$ before symmetric reduction requires $p^a > 2|\operatorname{lc}(f)| \cdot \|g\|_\infty$; if $\operatorname{lc}(f)$ is huge, ensure the initial lifting precision $a_0$ accounts for $\log_p(2|\operatorname{lc}(f)|)$ so early partition tests don't fail unnecessarily.
5. **Lattice cancellation checks inside $L^2$:**
   * Johansson (Aug 2025) notes that checking cancellation via vector norms on every dot product inside heuristic $L^2$ was a net slowdown in FLINT; because Nguyen–Stehlé $L^2$ with proven $O(d)$-bit precision is already stable, keep the inner loop clean and rely on certified ball Gram–Schmidt at the cutting step.

---

### Q8. What `W2a` Should Provide for `W2b` (Belabas's Relative van Hoeij)

Design `van_hoeij.rs` and `lll_float.rs` around a clean **knapsack-lattice trait / API** so `W2b` reuses 90% of `W2a` with zero duplication:
1. **Standalone `Lll` + `CertifiedCut` module:** Takes an integer lattice basis $L \in \mathbb{Z}^{d \times m}$ and a proven squared-norm bound $B_{\text{cut}}^2$, runs $L^2$, certifies $\|b_k^*\|_2^2 > B_{\text{cut}}^2$ via outward `BigBall` Gram–Schmidt (exact $\mathbb{Q}$ fallback), and returns the truncated basis.
2. **Gradual column-feeding driver (`KnapsackRecombiner`):** Abstracts *"append next batch of scaled integer CLD columns $\to$ reduce $\to$ cut $\to$ check $0/1$ partition"*. Over $\mathbb{Z}$ (`W2a`), each CLD coefficient gives 1 integer column; over a number field $K$ of degree $n$ (`W2b`, Belabas 2004 / BHKS 2009), each CLD coefficient in $\mathcal{O}_K$ gives $n$ integer columns (its coordinates in the $\mathbb{Z}$-basis of $\mathcal{O}_K$) — the lattice reducer, cutter, and $0/1$ partition extractor are **identical**.
3. **Nothing needs to move between `W2a` and later `W2` gates**—the proposed order (`W2a` $\to$ `W2b` $\to$ `W2c` $\to$ `W2d` $\to$ `W2e`) is optimal.

---

### Q9. Anything Missed in `W2a`

* **Profile L430 over $\mathbb{C}$ first (as planned):** Confirm whether L430's 21 s is purely in Zassenhaus recombination or also in Hensel lifting of degree 144 (note: balanced-tree quadratic Hensel lifting is fast, so recombination is almost certainly $> 95\%$, but verify).
* **Deterministic `Ctx` charging:** Charge `Ctx` proportionally to $d^2$ per LLL swap/size-reduction step (not just per outer iteration) so a pathological lattice cannot hang between budget checks.
* **Verify `W2a`'s `S_6` / `S_7` stress tests in both native 64-bit, native 32-bit, and `wasm32`** to confirm `BigFloat` rounding produces bit-identical LLL bases and identical `Ctx` work counts across all three targets.

---

## 2. Superior Advanced Machinery for `Equation` (W2–W6 Roadmap)

All four techniques below fit §1's strict exact, deterministic, pure-Rust rules:

1. **Composed Sums & Products via Newton–Power-Sum / Bostan–Flajolet–Salvy–Schost (2006) (`W4`, directly fixes L430's root cause):**
   * *Source:* **A. Bostan, P. Flajolet, B. Salvy & É. Schost**, *"Fast computation of special resultants"*, *J. Symbolic Comput.* 41(1):1–29, 2006, DOI: `10.1016/j.jsc.2005.07.001`.
   * Computes composed sums/products of degree-$d$ polynomials in $\tilde{O}(d^2)$ via power-series Newton sums instead of $O(d^4)$ bivariate resultants, and combined with symmetry halving shrinks L430's degree-144 polynomial to degree 66 before `W2a` even runs.
2. **Multi-Modular $F_4$ + Rational Univariate Representation (RUR) with Exact Verification (`W2d`):**
   * *Sources:* **J.-C. Faugère** (*J. Pure Appl. Algebra* 139:61–88, 1999); **A. Demin & F. Rouillier**, *"Fast Rational Univariate Representation via Gaussian Elimination"*, *Proc. ICMS 2026*, `arXiv:2607.06397` (2026).
   * Replaces Buchberger over $\mathbb{Q}$ for zero-dimensional systems (like Cyclic-$n$ and Chebyshev systems), lifting/reconstructing the RUR modulo word primes and verifying the final Gröbner/RUR ideal membership exactly.
3. **CAD Projection & Lifting: McCallum / Brown–McCallum + Lazard Projection + NuCAD / Cylindrical Algebraic Coverings (`W2e`):**
   * *Sources:* **E. Ábrahám, J. H. Davenport, M. England & G. Kremer**, *"Deciding the consistency of non-linear real arithmetic constraints with a conflict driven search using cylindrical algebraic coverings"*, *J. Logical & Algebraic Methods in Programming* 119:100633, 2021, DOI: `10.1016/j.jlamp.2020.100633`.
   * For `UNSAT` proofs and real-inequality refutation (like IMO inequalities), **Cylindrical Algebraic Coverings (CAlC)** avoids constructing the full doubly-exponential CAD cell tree, generalizing failed sample points into covering intervals on demand—often $100\times\text{--}10{,}000\times$ faster than full Collins/McCallum CAD while remaining 100% exact and deterministic.
4. **Exact Real-Root Isolation via Vincent–Collins–Akritas (Descartes) with Bitstream / Interval Refinement (`RootOf`):**
   * Combined with `W2a` factoring, isolating real roots of high-degree irreducible factors (like degree 66–144) via Descartes' rule of signs with exact integer Möbius transformations (`VCA`) and quadratic Newton/bisection refinement keeps `RootOf` comparisons and sign evaluations fast without external libraries.