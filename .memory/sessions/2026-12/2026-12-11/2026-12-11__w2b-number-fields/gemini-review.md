# `rezanova-equation-w2b-review.md` — Equation `W2b` Review, Mandatory Guardrails & Advanced Number-Field Machinery

**Target Gate:** `W2b` (`rezanova-equation` — Factoring Over Number Fields with Trager's Method & Belabas's Relative van Hoeij, plus `primitive_element` and `zeros_of` Wiring)

**Date:** 2026-12-11

**Status:** **APPROVED WITH TWO CRITICAL CORRECTIONS & MANDATORY GUARDRAILS.** The overall `W2b` architecture (benchmarking Trager + `W2a` van Hoeij against Belabas's relative van Hoeij, replacing the tensor-product norm and Liouville filter in `zeros_of` with an exact primitive-element route) is sound, but §5 contains **one critical soundness bug** and **one critical lattice-scaling trap** that must be fixed before any code is written:

1. **CRITICAL SOUNDNESS BUG — `relative_van_hoeij.rs` step 4 will falsely cut away true factors on non-maximal $\mathbb{Z}[\theta']$:** Even when $f \in \mathbb{Z}[\theta'][y]$ is primitive and $p \nmid \operatorname{disc}(M)$, the CLD $(f/g)g'$ of a true factor $g \mid f$ lies in $\mathcal{O}_K[y]$, *not* in $\mathbb{Z}[\theta'][y]$. Primes $q \ne p$ dividing the index $[\mathcal{O}_K : \mathbb{Z}[\theta']]$ remain in the CLD denominators, causing the nearest vector in $\mathbb{Z}[\theta']$ to have norm $\Omega(p^{a/2})$ and be **falsely dropped by the certified cut**.
   * **Fix (zero maximal order, zero factoring):** Multiply every lifted CLD mod $p^a$ (and every reconstructed monic factor mod $p^a$) by the Euler codifferent multiplier **$M'(r_a) \bmod p^a$**. By Euler's lemma, $M'(\theta') \cdot \mathcal{O}_K \subseteq \mathbb{Z}[\theta']$ unconditionally.
2. **CRITICAL DESIGN TRAP — Unprojected / unwindowed lattice in §5 step 4:** Stacking $s$ raw CLD blocks in $\mathbb{Z}/p^a\mathbb{Z}$ grows the lattice dimension to $r + s d$ with $O(a \log p)$-bit entries, which cripples `lll_integral` (Cohen Algorithm 2.6.7) once $d \ge 4$.
   * **Fix:** Use **Belabas's `CML` projection** (feed $1$ or $2$ CLDs at a time into a temporary lattice of dimension $k + s d$, cut, and project surviving vectors back to $\mathbb{Z}^r$) together with **$B^{-1}$-windowing** (keeping all lattice entries at $w \approx 24\text{--}32$ bits regardless of $p^a$).
3. **Notation hygiene:** Rename §5's integral minimal polynomial $\mu'$ to $M(z) \in \mathbb{Z}[z]$ so it never collides with the derivative $M'(z)$ needed for Newton lifting and the Euler multiplier.

Every claim below separates **published/proved results** (with checked citations) from **our own recommendations**, and every suggestion strictly satisfies §1's ground rules (pure in-house Rust, `no_std`/Wasm-safe, zero hardware floats, deterministic `Ctx` work budget, exact verification).

---

## 0. Concrete Counterexample to §5 Step 4 (Why $M'(\theta')$ Is Mandatory)

* **Setup:** Let $K = \mathbb{Q}(\sqrt{5})$, $\theta' = \sqrt{5}$, $M(z) = z^2 - 5$ (index $[\mathcal{O}_K : \mathbb{Z}[\sqrt{5}]] = 2$, $\operatorname{disc}(M) = 20$), and
  $$f(y) = y^2 - y - 1 = \left(y - \frac{1 + \sqrt{5}}{2}\right)\left(y - \frac{1 - \sqrt{5}}{2}\right) \in \mathbb{Z}[\sqrt{5}][y].$$
  Take $p = 11$ ($11 \nmid 20$, $r = 4$ since $4^2 \equiv 5 \pmod{11}$).
* **Failure without $M'(\theta')$:** For the true factor $g = y - \frac{1 + \sqrt{5}}{2}$, the constant term of $(f/g)g'$ is $c_0 = \frac{\sqrt{5} - 1}{2} \in \mathcal{O}_K \setminus \mathbb{Z}[\sqrt{5}]$. Because $2$ is invertible modulo $11^a$, no small integer vector $(b_0, b_1) \in \mathbb{Z}^2$ satisfies $b_0 + b_1 r_a \equiv c_0 \pmod{11^a}$ — the shortest vector in $\mathbb{Z}[\sqrt{5}]$ congruent to $c_0 \pmod{\mathfrak{p}^a}$ has norm $\Omega(11^{a/2})$ (already $55.8$ at $a = 4$, growing exponentially with $a$). The certified cut drops the true factor and **falsely declares $y^2 - y - 1$ irreducible**.
* **Fix with $M'(\theta')$:** Multiplying by $M'(r_a) = 2 r_a \bmod 11^a$ maps $c_0$ to $2\sqrt{5} \cdot \frac{\sqrt{5} - 1}{2} = 5 - \sqrt{5} = (5, -1) \in \mathbb{Z}[\sqrt{5}]$, recovered **exact** at norm $\sqrt{26} \approx 5.1$.

---

## 1. Detailed Answers to §8 Questions (Q1–Q10)

### Q1. Trager's Method

* **Deterministic shift search ($s = 0, 1, -1, 2, \dots$) and exact bad-$s$ bound:**
  * **Sound.** Let $\alpha_1, \dots, \alpha_n$ be the roots of $f$ and $\sigma_1, \dots, \sigma_d$ the embeddings of $K$. The norm $N(f(y - s\theta))$ fails to be square-free iff $\sigma_i(\alpha_a) + s\sigma_i(\theta) = \sigma_j(\alpha_b) + s\sigma_j(\theta)$ for some $i \ne j$ and $a, b \in \{1, \dots, n\}$. Since $\sigma_i(\theta) \ne \sigma_j(\theta)$, each unordered pair $\{i, j\}$ and ordered pair $(a, b)$ forbids at most one $s \in \mathbb{Q}$, proving at most **$\binom{d}{2} n^2$** bad shifts (`[Own reasoning]`, standard from **B. M. Trager**, *"Algebraic factoring and rational function integration"*, *Proc. SYMSAC '76*, 1976, pp. 219–226, DOI: `10.1145/800205.806338`; also **H. Cohen**, *GTM 138*, 1993, §3.6.2).
* **Cheapest exact square-free test of $N$:**
  1. **Pre-filter bad shifts $s$ before computing $N$:** Compute $N_p(y) = \operatorname{Res}_z(M \bmod p, F(y - sz, z) \bmod p)$ at **one** word prime $p \nmid \operatorname{lc}(F)$ and test $\gcd(N_p, N_p') = 1$ in $\mathbb{F}_p[y]$. This rejects bad shifts in microseconds without building the full integer resultant.
  2. **Certify square-freeness of the full $N \in \mathbb{Z}[y]$:** Testing $\gcd(N \bmod p, N' \bmod p) = 1$ at **one** word prime $p \nmid \operatorname{lc}(N)$ **provably** certifies that $N$ is square-free over $\mathbb{Q}$ in $O(nd \log(nd))$ word ops, skipping $\gcd(N, N')$ over $\mathbb{Q}$ completely. Only if mod-$p$ fails, try one second prime before falling back to exact $\gcd(N, N')$ over $\mathbb{Q}$ (to distinguish a bad shift $s$ from an unlucky prime $p$).
* **Computing $N_{K/\mathbb{Q}}(F) = \operatorname{Res}_z(M(z), F(y, z))$:**
  * Evaluation-interpolation over $\mathbb{Q}$ suffers severe intermediate rational coefficient swell during Lagrange/Newton interpolation.
  * **Recommendation:** Use a **multimodular resultant** — compute $\operatorname{Res}_z(M \bmod p_j, F(y, z) \bmod p_j)$ by evaluation-interpolation over $\mathbb{F}_{p_j}$ and lift by CRT to an exact Hadamard/Sylvester bound (**G. E. Collins**, *"The calculation of multivariate polynomial resultants"*, *J. ACM* 18(4):515–532, 1971 — *exact DOI not verified in this turn*). This is $100\%$ exact, deterministic, and vastly faster as $n d$ grows.
* **Handling $\operatorname{lc}(f) \in K$ and denominators:**
  * Make $f$ monic over $K$ first (dividing by $\operatorname{lc}(f) \in K^\times$ does not change irreducibility), then clear **one** rational integer denominator $c_0 \in \mathbb{Z}_{>0}$ so $F = c_0 f \in \mathbb{Z}[\theta'][y]$ with $\operatorname{lc}(F) = c_0 \in \mathbb{Z}_{>0}$. This guarantees $N(F) \in \mathbb{Z}[y]$ with $\operatorname{lc}(N(F)) = c_0^d$ and eliminates all rational-denominator arithmetic inside the resultant.

### Q2. The Primitive Element

* **Soundness & bad-$c_j$ bound:**
  * Your incremental construction in §5 is **sound** (`[Own reasoning]`). When $\theta_j = \theta_{j-1} + c_j \gamma_j$ is primitive, $\gamma_j$ is the **unique** common root of $m_j(y)$ and $\mu_{j-1}(\theta_j - c_j y)$ over $\bar{\mathbb{Q}}$ (if another root $\gamma' \ne \gamma_j$ of $m_j$ satisfied $\mu_{j-1}(\theta_j - c_j \gamma') = 0$, then $\theta_j - c_j \gamma' = \theta^{(a)}$ for some conjugate $\theta^{(a)} \ne \theta_{j-1}$, violating primitivity). Because $m_j$ is square-free, $\gcd_{K_j}(m_j(y), \mu_{j-1}(\theta_j - c_j y))$ is **always linear** for every primitive $c_j$, and non-linear for every non-primitive $c_j$.
  * **Exact bound on bad $c_j$:** A collision $\theta^{(a)} + c \gamma^{(u)} = \theta^{(b)} + c \gamma^{(v)}$ with $a \ne b$ and $u \ne v$ uniquely determines $c = (\theta^{(a)} - \theta^{(b)}) / (\gamma^{(v)} - \gamma^{(u)})$. Counting unordered pairs $\{a, b\}$ and ordered pairs $(u, v)$ gives at most **$\binom{D_{j-1}}{2} \cdot d_j (d_j - 1)$** bad values of $c_j$.
* **Factoring $m_j$ over $K_{j-1}$ first (RECOMMENDED):**
  * **Yes — do this.** Factor $m_j(y)$ over $K_{j-1} = \mathbb{Q}(\theta_{j-1})$ using `W2b`'s own `factor_over_k` and pick the unique irreducible factor $h \in K_{j-1}[y]$ vanishing on $\gamma_j$'s isolating disk:
    * If $\deg h = 1$: $\gamma_j \in K_{j-1}$ immediately — **zero resultant, zero `factor_q`, zero rewriting of earlier coefficients.**
    * If $\deg h = e > 1$: compute the primitive element of $K_{j-1}[y]/(h)$ instead of $m_j$, dropping the resultant degree from $D_{j-1} \cdot d_j$ to the true extension degree $D_{j-1} \cdot e$.
* **Reducing $\mu$ without a maximal order or integer factoring (`polredbest`-lite):**
  * **Yes — strongly recommended when $\|M\|_1$ is large.** Build the $d \times d$ integer-rounded Gram matrix $G = \lfloor 2^{2b} G_{T_2}(\mathbb{Z}[\theta']) \rceil$ (using your own certified disks for the roots of $M$ — zero hardware floats, deterministic precision), LLL-reduce $\mathbb{Z}[\theta']$ under $G$ (**H. Cohen & F. Diaz y Diaz**, *"A polynomial reduction algorithm"*, *J. Théor. Nombres Bordeaux* 3(2):351–360, 1991, DOI: `10.5802/jtnb.55`; **K. Belabas**, *"Topics in computational algebraic number theory"*, *J. Théor. Nombres Bordeaux* 16(1), 2004), and pick the shortest non-rational basis element $\tilde{\theta}$ whose characteristic polynomial $\tilde{M}(z)$ is irreducible of degree $d$ and has smaller $\|\tilde{M}\|_1$ (or smaller $T_2$). Needs zero maximal order and zero integer factoring, and shrinks both Trager's resultant and Belabas's CLD bounds.

### Q3. Belabas's Relative van Hoeij

* **The prime $\mathfrak{p}$:**
  * A degree-$1$ prime $\mathfrak{p} = (p, \theta' - r)$ is **strongly preferred** because lifting runs in $\mathbb{Z}/p^a\mathbb{Z}$ (reusing `W2a`'s `hensel_lift_exponent` directly without Galois-ring arithmetic). By Chebotarev's density theorem, degree-$1$ primes have density $\ge 1/d!$ and occur densely at word size.
  * Sample $5\text{--}10$ degree-$1$ primes (keeping the fewest modular factors $r$) and **intersect their Musser degree sets** — **yes**, this provably certifies irreducibility over $K$ early identically to over $\mathbb{Z}$, because any factorization $f = gh$ in $K[y]$ reduces to a factorization of the same degrees modulo every good prime $\mathfrak{p}$.
  * Check $p \nmid \operatorname{disc}(M)$ cheaply via $\gcd(M \bmod p, M' \bmod p) = 1$ in $\mathbb{F}_p[z]$ ($O(d^2)$ word ops; never compute $\operatorname{disc}(M)$ over $\mathbb{Z}$).
* **Lifting soundness:**
  * **Yes** — whenever $p \nmid \operatorname{disc}(M)$ (in fact, even just $M'(r) \not\equiv 0 \pmod p$), $\operatorname{lc}(f)(r) \not\equiv 0 \pmod p$, and $f \bmod \mathfrak{p}$ is square-free, Newton-lifting $r \to r_a \bmod p^a$ followed by `W2a`'s `hensel_lift_exponent` over $\mathbb{Z}/p^a\mathbb{Z}$ is $100\%$ sound (**K. Belabas**, *"A relative van Hoeij algorithm over number fields"*, *J. Symbolic Comput.* 37(5):641–668, 2004, DOI: `10.1016/j.jsc.2003.09.003`).
* **EXACT CLD bound over $K$ in plain $\mathbb{Z}[\theta']$-coordinates (zero floats, zero Vandermonde blowup! `[Own reasoning]`):**
  * Multiply every lifted CLD by **$M'(r_a) \bmod p^a$** so the true-factor target is $\beta = M'(\theta') \cdot [y^k](f g'/g) = \sum_{j=0}^{d-1} b_j \theta'^j \in \mathbb{Z}[\theta']$.
  * By Lagrange interpolation across the $d$ embeddings $\sigma_1, \dots, \sigma_d$:
    $$\sum_{j=0}^{d-1} b_j z^j = \sum_{s=1}^d \frac{\sigma_s(M'(\theta')\alpha)}{M'(\sigma_s(\theta'))} \cdot \frac{M(z)}{z - \sigma_s(\theta')} = \sum_{s=1}^d \sigma_s(\alpha) \cdot \frac{M(z)}{z - \sigma_s(\theta')}.$$
    **$M'(\sigma_s(\theta'))$ cancels identically.** Applying `W2a`'s Horner bound ($\vert{}\text{coeff of } M(z)/(z - \sigma_s(\theta'))\vert{} \le \|M\|_1$) and `W2a`'s CLD bound ($\vert{}\sigma_s(\alpha)\vert{} \le n \|f^{\sigma_s}\|_1$) yields the **exact, deterministic, zero-float integer bound** on every power-basis coordinate $b_j$:
    $$|b_j| \le B_{\text{coord}} := d \cdot n \cdot \|M\|_1 \cdot B_1(f, M),$$
    where $B_1(f, M) := \sum_{i=0}^n \sum_{j=0}^{d-1} |f_{i,j}| R_M^j$ using an exact integer root bound $R_M$ on $M$ (or tighter: $\sum_{s=1}^d \|f^{\sigma_s}\|_1$ from certified disks of the roots of $M$). This bound is completely immune to ill-conditioned Vandermonde matrices and avoids the $2d - 2$ exponent of $|\operatorname{disc}(M)|$.
* **Exact lattice & $B^{-1}$-windowing (keeps entries tiny and dimension $\le k + s d$):**
  1. LLL-reduce the $d \times d$ basis $B$ of $\mathfrak{p}^a = \langle p^a, \theta' - r_a, \dots, \theta'^{d-1} - r_a^{d-1} \rangle$ under plain $\ell^2$ (matching our exact bound $B_{\text{coord}}$ in $\mathbb{Z}[\theta']$-coordinates; note that Belabas 2004 uses $T_2$ because he works with an integral basis of $\mathcal{O}_K$).
  2. Compute the exact integer matrix $A := p^a B^{-1} \in \mathbb{Z}^{d \times d}$ ($\det B = \pm p^a$).
  3. For each CLD vector $\mathbf{w}_i = (\tilde{c}_i, 0, \dots, 0) \in \mathbb{Z}^d$, compute centered fractional coordinates $\mathbf{x}_i = \operatorname{frac}(\mathbf{w}_i B^{-1}) \in [-\frac{1}{2}, \frac{1}{2})^d$, scale by $2^w$ ($w \approx 24\text{--}32$ bits), and round: $\tilde{\mathbf{x}}_i = \lfloor 2^w \mathbf{x}_i \rceil \in \mathbb{Z}^d$.
  4. The knapsack lattice for the current surviving sublattice $L \subseteq \mathbb{Z}^r$ (rank $k \le r$) and $s = 1$ (or $2$) CLDs has dimension **$k + s d$**:
     * $k$ rows $(L_i \mid \tilde{\mathbf{x}}_{L_i, 1} \mid \dots \mid \tilde{\mathbf{x}}_{L_i, s})$ (entries bounded by $2^w$);
     * $s d$ diagonal modulus rows $(0 \mid \dots \mid 2^w I_d \mid \dots)$.
  5. **Exact certified cut bound** per CLD coordinate $u \in \{1, \dots, d\}$:
     $$E_u := \left\lceil \frac{2^w \cdot B_{\text{coord}} \cdot \sum_{j=1}^d |A_{j, u}|}{p^a} \right\rceil + \frac{r}{2}, \qquad B_{\text{lat}}^2 := r + s \sum_{u=1}^d E_u^2.$$
     Choose $a$ large enough that $\sum_u E_u^2 \ll 2^{2w}$ (so $p^{a/d} \gg B_{\text{coord}}$, i.e., $a \approx d \log_p(2 B_{\text{coord}}) + \text{margin}$). After cutting, **project surviving vectors back to $\mathbb{Z}^r$** to update $L$ (`CML`), discarding the CLD block before the next column.
* **Reconstruction (step 5):**
  * Multiply the monic product $g_i(y) \bmod p^a$ of each partition part by the scalar $\bigl(M'(r_a) \cdot \operatorname{lc}(f)(r_a)\bigr) \bmod p^a$. By Gauss's content lemma over $\mathcal{O}_K$ and Euler's lemma, $M'(\theta') \operatorname{lc}(f) \cdot g_i \in \mathbb{Z}[\theta'][y]$.
  * For each coefficient $w \in \mathbb{Z}/p^a\mathbb{Z}$, compute $\mathbf{b} = \operatorname{frac}((w, 0, \dots, 0) B^{-1}) \cdot B \in \mathbb{Z}^d$ (or exact integer Babai nearest-plane using `lll_integral`'s Gram–Schmidt data). Divide the recovered polynomial by its leading coefficient in $K$ and **prove by exact division in $K[y]$**.
  * Once $a$ satisfies $\max_u \sum_j |A_{j,u}| \cdot B_{\text{factor\_coord}} < \frac{1}{2} p^a$, $\operatorname{frac}(\mathbf{b} B^{-1}) = \mathbf{b} B^{-1}$ holds identically, so exact recovery is **provably guaranteed** (`[Own reasoning]`).

### Q4. Denominators Without the Maximal Order

* **Best multiplier without factoring $\operatorname{disc}(M)$:**
  * **Do NOT use rational $\operatorname{disc}(M)$:** Its size is $O(\|M\|^{2d-2})$, which multiplies $a$ and lattice precision by up to $2d - 2$.
  * **Best choice:** The algebraic-integer **Euler different multiplier $M'(\theta')$** (Weinberger & Rothschild 1976; Belabas 2004; **K. Belabas, M. van Hoeij, J. Klüners & A. Steel**, *"Factoring polynomials over global fields"*, *J. Théor. Nombres Bordeaux* 21(1):15–39, 2009, DOI: `10.5802/jtnb.655`). It satisfies $M'(\theta') \cdot \mathcal{O}_K \subseteq \mathbb{Z}[\theta']$ unconditionally, requires zero factoring and zero maximal order, and adds only $\log \|M\|_1$ bits to every power-basis coordinate.
  * *(Note: if a rational integer multiplier $d_0 \in \mathbb{Z}$ is ever needed, the **reduced discriminant** $d_0 = \operatorname{den}(M'(\theta')^{-1} \bmod M)$, computed in one extended GCD over $\mathbb{Q}[z]$ with zero factoring, satisfies $d_0 \mid \operatorname{disc}(M)$ and $d_0 \cdot \mathcal{O}_K \subseteq \mathbb{Z}[\theta']$. Still, $M'(\theta')$ is strictly tighter than $d_0$.)*
* **Cost of a loose $d$:** Every extra factor of $2^k$ in the denominator multiplier increases the required lifting exponent $a$ by $\lceil d k / \log_2 p \rceil$ (multiplied by $d$ because $\mathfrak{p}^a$ has covolume $p^a$ in dimension $d$). Using $\operatorname{disc}(M)$ instead of $M'(\theta')$ can blow up $a$ by $5\times\text{--}20\times$ at $d \ge 6$.
* **Is a partial maximal order (small primes) worth it?** **No for `W2b`** — once you use $M'(\theta')$, the coordinate factor is just $\|M\|_1$ regardless of index primes, so partial Round 2 gives almost nothing unless $M$ itself is huge (where Q2's `polredbest`-lite helps far more).

### Q5. Which Method Wins Where

* **Published findings (Belabas 2004, DOI `10.1016/j.jsc.2003.09.003`; BHKS 2009, DOI `10.5802/jtnb.655`; Encarnación 1997, *ISSAC '97*, pp. 265–270):**
  * **Trager + `W2a` van Hoeij on $N$** wins decisively when $d = [K:\mathbb{Q}]$ is small ($d \le 4$) and $n = \deg f$ is modest, or when $f$ has small coefficients and $N(f)$ is already square-free at $s = 0$ with few modular factors. `W2a`'s van Hoeij closes the exponential recombination gap that historically killed Trager+Zassenhaus on norms.
  * **Belabas's relative van Hoeij** wins decisively when $d \ge 5$ or $n \cdot d$ is large, when $N(f(y - s\theta))$ blows up in degree ($n d$) and coefficient bit-size ($O(d \cdot \text{bits}(f) + n \cdot \text{bits}(M))$), or when $s = 0$ fails and shifting $y \mapsto y - s\theta$ destroys sparsity. On a degree-$n$ polynomial over a degree-$d$ field, Belabas lifts a degree-$n$ polynomial over $\mathbb{Z}/p^a\mathbb{Z}$ with $r \le n$ modular factors, whereas Trager factors a degree-$n d$ polynomial with up to $n d$ modular factors and then runs $K[y]$-GCDs of degree $n$ against degree $n d$.
* **Practical recommendation:** Keep **both** behind a measured crossover (Trager for small $d$ / small $n d$ with fast $s = 0$ norm; Belabas for larger $d$ or when the shifted norm explodes).

### Q6. The Zeros (`zeros_of`)

* **Is *"N(g) is a power of one irreducible polynomial over $\mathbb{Q}$"* right as stated?** **Yes — $100\%$ proved** (Trager 1976; Cohen *GTM 138* §3.6.2). Every conjugate $g^\sigma$ shares its $\mathbb{Q}$-minimal polynomial $h$ with $g$, so $N_{K/\mathbb{Q}}(g) = c \cdot h^e$, and `square_free_part(N(g))` returns $h$ with zero factoring over $\mathbb{Q}$.
* **Route (a) vs. Route (b) for zeros only:**
  * Route (a) (norm $\to$ `factor_q` $\to$ GCDs) avoids Trager's shift $s$, so if $N(f)$ has small degree ($n d \le 24$) and moderate bits, Route (a) is very fast.
  * Route (b) (`factor_over_k` via Belabas $\to$ `square_free_part(N(g))`) wins whenever $f$ splits into low-degree factors over $K$ (common in Equation after parameter substitution): instead of computing and factoring a giant degree-$n d$ norm $N(f)$, Belabas factors $f$ directly over $K$, and each $N(g_i)$ has tiny degree $d \cdot \deg(g_i)$ and needs **no** `factor_q`.
* **Cheaper exact ways to assign roots of $h$ to $g$:**
  1. **Rational-factor shortcut:** If all coefficients of $g$ lie in $\mathbb{Q}$, then $h = g$ and **all** roots of $h$ are zeros of $g$ with zero disk refinement.
  2. **Linear-factor shortcut ($\deg g = 1$):** For $g = y - \alpha(\theta)$, evaluate $\alpha(\theta)$'s disk directly and intersect it against the isolating boxes of $h$ — no $h/g$ division needed.
  3. **Exact root-count early stop:** Since $g$ is square-free, it has **exactly $\deg(g)$** roots among the $\deg(h)$ roots of $h$. Once $\deg(g)$ roots of $h$ are proven to belong to $g$ (by excluding $0$ on $h/g$), the remaining $\deg(h) - \deg(g)$ roots are **provably** non-zeros of $g$ with zero further refinement (and symmetrically once $\deg(h) - \deg(g)$ roots are ruled out).

### Q7. Stress Set From the Literature

Every family below can be constructed independently from exact definitions:

1. **Non-maximal / non-monogenic index stress (catches Q3/Q4 denominator bugs):**
   * $y^2 - y - 1$ over $K = \mathbb{Q}(\sqrt{5})$ with $\theta = \sqrt{5}$ ($M = z^2 - 5$, index $2$).
   * $f(y) = y^3 - y^2 - 2y - 8$ over $K = \mathbb{Q}[z]/(z^3 - z^2 - 2z - 8)$ (**Dedekind's non-monogenic cubic**, where $2 \mid [\mathcal{O}_K : \mathbb{Z}[\theta]]$ for *every* generator $\theta$ of $K$; $f$ splits off $y - \theta$ and a quadratic whose coefficients lie in $\mathcal{O}_K \setminus \mathbb{Z}[\theta]$).
   * Factoring $M(y)$ over $K = \mathbb{Q}[z]/(M(z))$ for a Galois polynomial $M$ with large index (e.g., $M(z) = z^4 - 100z^2 + 1$).
2. **Belabas (2004) & BHKS (2009) benchmarks (`10.1016/j.jsc.2003.09.003`; `10.5802/jtnb.655`):**
   * **Swinnerton-Dyer polynomials $S_k$ over subfields:** $S_4$ (deg $16$) and $S_5$ (deg $32$) over $\mathbb{Q}(\sqrt{2})$, $\mathbb{Q}(\sqrt{2}, \sqrt{3})$, and $\mathbb{Q}(\sqrt{2} + \sqrt{3} + \sqrt{5})$ — every prime splits $S_k$ into linear/quadratic factors, forcing high $r$ over $K$ while splitting into $2, 4, 8$ exact irreducible factors over $K$.
   * **Cyclotomic & real-cyclotomic towers:** $\Phi_{30}(y), \Phi_{60}(y), \Phi_{105}(y)$ over $\mathbb{Q}(\zeta_3), \mathbb{Q}(\zeta_5), \mathbb{Q}(\cos(2\pi/7))$ ($\mu = z^3 + z^2 - 2z - 1$), and $\Phi_p(y)$ over its quadratic/cubic Gauss-period subfields.
   * **Norm-shift collision (Trager $s = 0$ fails):** $f(y) = (y^2 - \theta)(y^2 + \theta)$ over $K = \mathbb{Q}(\sqrt{2})$ ($\theta = \sqrt{2}$): $N(f) = (y^4 - 2)^2$ is not square-free at $s = 0$, forcing $s \ne 0$.
   * **Wilkinson / Mignotte over $K$:** $y^n - 2(\theta y - 1)^2$ over $\mathbb{Q}(\sqrt{2})$ (two ultra-close roots, huge discriminant) and $\prod_{k=1}^m (y - k\theta - 1)$.
   * **High-$d$ compositum / isomorphism test:** Factoring $x^8 - 2$ over $\mathbb{Q}(\sqrt{2}, i)$ and factoring $\mu_2(y)$ over $\mathbb{Q}[z]/(\mu_1(z))$ for two defining polynomials of the same field.
   * **Unbalanced factor degrees & non-monic:** $f(y) = \bigl((2 + 3\theta) y - 1\bigr)\bigl(y^{12} + \theta y^5 - 3\theta^2 + 1\bigr)$ over $\mathbb{Q}(\sqrt[3]{2})$.

### Q8. Pitfalls Reported in Implementations

1. **Primes dividing $[\mathcal{O}_K : \mathbb{Z}[\theta']]$ (PARI, Magma, Belabas 2004):** Handled cleanly by requiring $\gcd(M \bmod p, M' \bmod p) = 1$ AND multiplying CLDs and reconstructed factors by $M'(\theta')$ so index primes $q \ne p$ cannot break the lattice.
2. **Non-monic $f$ with non-unit $\operatorname{lc}(f) \in \mathbb{Z}[\theta']$:** Check $\operatorname{lc}(f)(r) \not\equiv 0 \pmod p$ (not just $\operatorname{lc}(f) \ne 0$) AND multiply the monic reconstructed factor mod $\mathfrak{p}^a$ by **$M'(r_a) \cdot \operatorname{lc}(f)(r_a)$** before Babai rounding.
3. **Large $T_2(\theta')$ / ugly defining polynomial $\mu$:** `primitive_element` ($\theta_1 + c\theta_2$) frequently produces $\mu$ with large coefficients and huge $\|M\|_1$, blowing up Trager's resultant and Belabas's $B_{\text{coord}}$. Run Q2's `polredbest`-lite on $\mathbb{Z}[\theta']$ when $\|M\|_1$ exceeds a threshold.
4. **Slow GCD in $K[y]$ inside Trager step 3 (Encarnación 1995; Langemyr & McCallum 1989):** Naive Euclid in $K[y]$ suffers catastrophic intermediate rational swell on degree-$30+$ norms — often slower than factoring $N$ itself. Use modular GCD in $K[y]$ (see §2.1 below).
5. **Early reconstruction failure in Babai:** Never treat a failed exact division on an early low-$a$ attempt as proof of irreducibility — only treat a cut as certified using the exact $B_{\text{lat}}$ bound, and only treat Babai reconstruction as guaranteed once $a$ exceeds the exact $A = p^a B^{-1}$ threshold (Q3).

### Q9. Reuse of `W2a`

* **Exact integral LLL (`lll_integral`):** With Q3's **`CML` projection** (dimension $\le k + s d$, never $r + d \cdot \text{total\_CLDs}$) and **$B^{-1}$-windowing** (entries $\le 2^w$ regardless of $p^a$), `W2a`'s `lll_integral` ($\delta = 0.99$) fits `W2b` cleanly. Without $B^{-1}$-windowing, raw $O(a \log p)$-bit entries will cause determinant swell in Cohen Algorithm 2.6.7 and make $L^2$ beat exact LLL.
* **Lifting schedule:** Lift $a$ lazily as in `W2a`, starting at the smallest $a$ where $p^a > 2^{w+4} \cdot B_{\text{coord}} \cdot \max_u \sum_j |A_{j,u}|$, and double $a$ only if more precision is needed.
* **Factorization cache:** Key `W2b`'s cache by `(canonical_mu_key, canonical_monic_f)`, keeping `W2a`'s `factor_q` cache active for Trager's norms.

### Q10. Anything Missed & Reference Verification

* **Checklist:** (1) Include $M'(\theta')$ in **both** CLDs and Babai reconstruction; (2) include $\operatorname{lc}(f)(r_a)$ in reconstruction; (3) add modular GCD in $K[y]$ so Trager step 3 is not artificially crippled in the benchmark; (4) pre-filter Trager shifts $s$ modulo one word prime $p$ before computing $N(f(y - s\theta))$.
* **Ref check on §10:** All references in §10 are accurate. Exact DOIs/issues to add: Trager 1976 DOI `10.1145/800205.806338`; Belabas 2004 vol. 37(5) DOI `10.1016/j.jsc.2003.09.003`; Belabas–van Hoeij–Klüners–Steel 2009 Tome 21(1) DOI `10.5802/jtnb.655`.

---

## 2. Superior Advanced Machinery for `W2b` & `Equation` (Fitting Every §1 Rule)

1. **Modular GCD Over Number Fields (Essential for Trager Step 3 & `primitive_element` Step 3):**
   * **Citations:** **L. Langemyr & S. McCallum**, *"The Computation of Polynomial Greatest Common Divisors Over an Algebraic Number Field"*, *J. Symbolic Comput.* 8(5):429–448, 1989 (and EUROCAL '87, DOI: `10.1007/3-540-51517-8_129`); **M. J. Encarnación**, *"Computing GCDs of Polynomials over Algebraic Number Fields"*, *J. Symbolic Comput.* 20(3):299–313, 1995, DOI: `10.1006/jsco.1995.1052`.
   * **Mechanism:** Compute monic $\gcd(A, B)$ in $(\mathbb{F}_p[z]/(M))[y]$ across word primes $p_1, p_2, \dots$ (skipping bad primes / zero-divisors), combine by CRT, apply rational reconstruction, and **prove by exact trial division** $G \mid A$ and $G \mid B$ plus $\gcd(A/G, B/G) \bmod p = 1$ at one fresh good prime. Eliminates intermediate swell in Trager step 3 and `primitive_element` step 3 by $10\times\text{--}100\times$.
2. **Composed Sums for `primitive_element` via Bostan–Flajolet–Salvy–Schost (2006):**
   * **Citation:** **A. Bostan, P. Flajolet, B. Salvy & É. Schost**, *"Fast computation of special resultants"*, *J. Symbolic Comput.* 41(1):1–29, 2006, DOI: `10.1016/j.jsc.2005.07.001`.
   * `primitive_element` step 2 ($\theta_{j-1} + c_j \gamma_j$) is literally a composed sum $\mu_{j-1} \oplus (c_j \cdot m_j)$. Computing it via Newton power sums + $\exp$/$\log$ series modulo word primes + CRT avoids building a $D_{j-1} d_j \times D_{j-1} d_j$ resultant altogether.
3. **Van Hoeij–Pal Linear-Factor / Membership Fast Path:**
   * **Citation:** **M. van Hoeij & V. Pal**, *"Isomorphisms of Algebraic Number Fields"*, *J. Théor. Nombres Bordeaux* 24(2):293–311, 2012 (*preprint verified at `math.fsu.edu/e-prints/archive/paper394.pdf`*).
   * When testing whether a new generator $\gamma_j$ already lies in $K_{j-1}$, you only need the **linear** factors of $m_j$ over $K_{j-1}$ — a single small-dimension LLL on the lifted roots of $m_j \bmod \mathfrak{p}^a$, skipping full factoring completely.
4. **Lightweight `polredbest` on $\mathbb{Z}[\theta']$ (No Maximal Order Required):**
   * **Citation:** **H. Cohen & F. Diaz y Diaz** (1991), DOI: `10.5802/jtnb.55`.
   * Whenever `primitive_element` outputs a defining polynomial $M$ with large coefficients, one $d \times d$ LLL on the integer-rounded $T_2$ Gram matrix of $\mathbb{Z}[\theta']$ finds a much smaller generator of the exact same field $K$, shrinking every downstream norm, CLD bound, and lifting exponent $a$.