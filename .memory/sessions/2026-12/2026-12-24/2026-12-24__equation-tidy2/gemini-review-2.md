> As received from Gemini on 2026-12-24, kept unchanged. The evaluation is in `review-evaluation-2.md`.

# REZANOVA Fourth Review: Large Answers with Many Algebraic Roots

**Date:** 2026-12-24  
**Scope:** Soundness audit of §3 (shared polynomial storage and display), cost reduction and superior machinery for §4 (verification on read-back), answers to §6 (Questions 1–8), and literature assessment (§8).

---

## Executive Summary: Most Important Corrections & Architectural Diagnosis

Three defects sit at the center of §§3–4. Two are soundness holes in §3; the third is an architectural waste in §4.

### 1. Soundness Flaw in §3.3 (and False Premise in Q7): Root Rank Cannot Be Inferred from the Document's Roots Alone

§3.3 states that each root is displayed as *"the 2nd smallest real root of $p_1$"* while *"the rows on the screen are made from the document"* (§1). Question 7 assumes *"the regions of all its roots are in the document."* That premise is **false** for systems and inequalities over $\mathbb{R}$.

**Concrete example.** Consider the pure polynomial system over $\mathbb{R}$:
$$p(x) = x^4 - 4x^2 + 2 = 0, \qquad y^2 - x = 0.$$
$p$ is primitive, has positive leading coefficient, and is irreducible over $\mathbb{Q}$ (Eisenstein at $2$). It has four real roots:
$$r_1 = -\sqrt{2+\sqrt{2}} \approx -1.8478, \quad r_2 = -\sqrt{2-\sqrt{2}} \approx -0.7654, \quad r_3 = \sqrt{2-\sqrt{2}} \approx +0.7654, \quad r_4 = \sqrt{2+\sqrt{2}} \approx +1.8478.$$
Over $\mathbb{R}$, $y^2 = x$ excludes $r_1, r_2$, so only $r_3$ and $r_4$ appear in the answer. Because two roots share $p$, §3.3 names it $p_1$.
* If the renderer computes rank from the roots present in the document, it labels $r_3$ **"the 1st smallest real root of $p_1$"** and $r_4$ **"the 2nd smallest real root of $p_1$"** — both **mathematically false** (they are the 3rd and 4th), on a result stamped *verified exactly*.
* If the writer stores `rank` in the document and the reader only verifies `(poly_index, region)` against the solver (§3.2), tampering with `rank` produces the same false output stamped *verified exactly*.

### 2. Soundness Flaw in §3.2: Non-Canonical Polynomial Table Entries

Indirection through a polynomial table introduces malformed states impossible in an unshared document.

**Concrete example (duplicate entries).** Suppose the solver outputs $\{-\sqrt{2}, +\sqrt{2}\}$. A tampered shared document stores $P[0] = x^2 - 2$ and $P[1] = x^2 - 2$, and lists two roots $(P[0], [1, 2])$ and $(P[1], [1, 2])$ (twice $+\sqrt{2}$). Both table entries pass primitive + positive leading coefficient + irreducible, and both regions isolate one root. If any uniqueness or set-comparison routine distinguishes algebraic numbers by `poly_index_a != poly_index_b` rather than coefficient equality, $\{+\sqrt{2}, +\sqrt{2}\}$ is accepted as two distinct roots; if the comparator checks "same cardinality + pairwise distinct + every document root equals some solver root," the wrong answer is **accepted as proven**. *(Because I do not have your code, whether your comparator uses index equality is a **doubt**, not a confirmed bug; forbidding duplicate table entries eliminates the entire failure class.)*

### 3. Architectural Diagnosis of §4: The Cheapest Sound Way to Cut Reader Cost

§1 and §3.2 leave an essential trust boundary unspecified: **has the checker already independently proven irreducibility of every polynomial in `solver_result` before the document is written, or is the document reader the first trusted step that proves irreducibility?**

* **Case A (checker already verified `solver_result`'s polynomials).** Re-proving irreducibility in the reader is pure waste. Exact coefficient equality between each table polynomial in the document and the already-verified polynomial in `solver_result` transfers the proof in $O(d \tau / w)$ word operations (where $d = \deg f$, $\tau = \lceil \log_2(\|f\|_\infty + 1)\rceil$, $w = 64$).
* **Case B (reader is the trusted computing base / standalone document verifier).** Even then, factoring from scratch in the reader is unnecessary. You have three strictly cheaper sound architectures, ordered by decreasing work:
  1. **Drop irreducibility in the reader (Idea 2)** and verify only **square-freeness** via one prime $p \nmid \operatorname{lc}(f)$ with $\gcd(\bar{f}, \bar{f}') = 1$ in $\mathbb{F}_p[x]$ ($O(d \tau / w + d^2)$ word ops; $\approx 0.017\text{M}$ units on Katsura-7 vs $482\text{M}$), using $\gcd$-based algebraic-number comparison.
  2. **Verify solver-supplied irreducibility certificates** (universal van Hoeij $LDL^T$ certificate — works even on $S_6$, d1, Chandrasekhar-7; or prime/DDF certificates where Musser finishes).
  3. **Replace full lifting on single-split leftovers (d1, Chandrasekhar-7) with $\sqrt{\operatorname{lc}(f)}$-bounded 2D/4D lattice exclusion** and **replace full root re-isolation with Rouché 1st-order complex-ball certification** ($\approx 1$–$2\text{M}$ units on Katsura-7 vs $105$–$193\text{M}$).

---

## Notation and Computation Disclosure

* **No code was run.** All operation counts below are analytic derivations, not measured runs.
* Throughout: $d = \deg(f)$, $\tau = \lceil \log_2(\|f\|_\infty + 1) \rceil$, $\tau_a = \lceil \log_2(|\operatorname{lc}(f)| + 1)\rceil$, machine word size $w = 64$.
* $\mathsf{M}(n)$ is the bit cost of multiplying two $n$-bit integers ($O(n^2)$ schoolbook, $O(n^{1.585})$ Karatsuba, $O(n \log n)$ FFT).
* $\mathsf{M}_{\text{poly}}(d)$ is the number of ring operations to multiply two degree-$d$ polynomials ($O(d^2)$ schoolbook, $O(d \log d)$ FFT/NTT).

---

## Detailed Answers to §6

### Question 1: Sharing (§3.2)

#### Can a shared document be accepted when an unshared one would be refused?
Yes, in five ways beyond the intended 10,000-value limit:
1. **Unreferenced table entries.** An unshared document cannot carry an orphaned polynomial. If the reader validates only referenced indices, a tampered reducible/malformed entry sits inside a "verified" document; if the reader validates all entries eagerly, an extra valid irreducible polynomial still passes comparison against the solver while polluting the rendered list or shifting $p_1, p_2, \dots$ numbering.
2. **Duplicate table entries** (concrete example above). Cannot exist in unshared form; breaks index-based identity and §3.3's sharing-count threshold ($\ge 2$ roots).
3. **Leading zeros / degree mismatch.** Example: storing $x^2 - 2$ as `[-2, 0, 1, 0]`. If the reader strips trailing/leading zeros silently while the §3.3 folder computes `degree = coeffs.len() - 1`, the document passes verification while displaying *"a polynomial of degree 3"*. Similarly, `[1]` (degree $0$) and `[0]` must be explicitly rejected ($\deg p \ge 1$).
4. **Display/rank metadata disconnect** (concrete example in Executive Summary §1).
5. **Parser differentials on big integers or duplicate JSON keys** *(doubt, depending on your parser)*: coefficients of 200–631 digits cannot be IEEE-754 numbers and must be serialized as strings or limb arrays. If the reader accepts `"+00123"` or duplicate object keys `{"poly": 0, "poly": 1}` (last-key-wins in Rust vs first-key-wins or vice versa in JS `JSON.parse`), reader and renderer disagree on which polynomial is displayed.

#### Additional isolation/comparison doubts (apply to both shared and unshared)
* **Overlapping isolating intervals for different roots (doubt).** For $p(x) = x^2 - 2$, $I_1 = [-2, 1]$ isolates $-\sqrt{2}$ and $I_2 = [-1, 2]$ isolates $+\sqrt{2}$. Both hold **exactly one** root and $I_1 \cap I_2 = [-1, 1] \neq \emptyset$, yet they hold *different* roots. Equality of two roots of $p$ requires proving $I_1 \cap I_2$ contains a root of $p$ (e.g., $p(u)p(v) \lt 0$ on $[u, v] = I_1 \cap I_2$, or refining until nested/disjoint), never mere overlap.
* **Complex disk straddling $\mathbb{R}$ (doubt).** For $p(x) = x^2 - 2$, the disk $D(1 + i/2, 1)$ holds exactly one root ($\sqrt{2}$, which is **real**). If complex roots are stored as disks without requiring $|\operatorname{Im}(c)| \gt \rho$, a tampered document can encode a real root as a non-real disk.

#### Tamperings missed by §3.2's test list
*(§3.2 lists: "another number, a changed coefficient, a polynomial left out, two numbers exchanged".)*
* **Tuple-pairing swap in multivariate systems:** $(r_1, s_1), (r_2, s_2) \mapsto (r_1, s_2), (r_2, s_1)$ — every polynomial, index, region, and coordinate marginal multiset stays valid; only full tuple matching catches it.
* Duplicate table entries ($P[0] = P[1]$); unreferenced table entries (both valid and invalid).
* Degree $0$ (`[1]`), zero polynomial (`[0]`), leading-zero coefficient (`[-2, 0, 1, 0]`), negative leading coefficient, non-primitive polynomial (`[-4, 0, 2]`).
* Overlapping-but-distinct interval swap ($[-2, 1]$ vs $[-1, 2]$ for $x^2 - 2$); reversed interval endpoints ($a \gt b$); zero/negative disk radius ($\rho \le 0$); complex disk crossing $\mathbb{R}$ or enclosing a conjugate pair.
* Out-of-bounds, negative, or floating-point polynomial indices; duplicate JSON keys; non-canonical integer strings (`"+2"`, `"02"`, `"1e2"`).
* Tampering with any stored display metadata (`rank`, `degree`, decimal preview, label).

---

### Question 2: Idea 1 (One Proof per Field)

#### Is Idea 1 sound as written?
Almost, with two required additions:
1. You must still verify $q \in \mathbb{Z}[x]$ is **primitive**, has **positive leading coefficient** $b_D \gt 0$, and $\deg(q) = D$ (Idea 1 as written only gets irreducibility up to a nonzero rational scalar).
2. You must actually **prove** $q(h(\theta)) = 0$ in $K = \mathbb{Q}[t]/(P(t))$, not merely accept it from the solver.

With those two conditions, Idea 1 is **sound** and **complete** for every $\alpha \in K$ with $[\mathbb{Q}(\alpha):\mathbb{Q}] = D$: if $P$ is irreducible of degree $D$, $q(\alpha) = 0$, $\deg(q) = D$, and $\mathbb{Q}(\alpha) = \mathbb{Q}(\theta)$, then the minimal polynomial $m_\alpha$ divides $q$ and has $\deg(m_\alpha) = D = \deg(q)$, so $q = b_D m_\alpha$ is irreducible over $\mathbb{Q}$.

#### Is "$\overline{\chi_\alpha}(x)$ square-free modulo one prime $p$" enough to prove $\mathbb{Q}(\alpha) = \mathbb{Q}(\theta)$, and what must hold for $p$?
**Yes — sound and complete for all primitive elements $\alpha$ of $K/\mathbb{Q}$.**

Let $P \in \mathbb{Z}[t]$ have degree $D$ and leading coefficient $a_D \gt 0$. Write $h(t) = H(t)/c$ with $H \in \mathbb{Z}[t]$, $\deg H \lt D$, $c \in \mathbb{Z}_{\gt 0}$ (or better, in Rational Univariate Representation form, $\alpha = u(\theta)/v(\theta)$ with $u, v \in \mathbb{Z}[t]$, $\deg u, \deg v \lt D$).

* **Exact conditions on $p$:**
  * For $h = H/c$: $p \nmid a_D$ and $p \nmid c$.
  * For $h = u/v$: $p \nmid a_D$ and $\gcd(\overline{P}, \bar{v}) = 1$ in $\mathbb{F}_p[t]$.
  * *(You do **not** need to check separately that $\overline{P}$ is square-free: if $g^2 \mid \overline{P}$, then $\overline{\chi_\alpha}$ is divisible by $\chi_{\alpha \bmod g}^2$ and cannot be square-free.)*
* **Proof of soundness:** In the power basis $\{1, \theta, \dots, \theta^{D-1}\}$, multiplication by $\theta$ has companion matrix $C_P \in \mathbb{Z}_{(p)}^{D \times D}$ (since $p \nmid a_D$). Since $p \nmid c$ (or $\bar{v}$ is a unit mod $\overline{P}$), the multiplication matrix $M_\alpha = h(C_P)$ lies in $\mathbb{Z}_{(p)}^{D \times D}$. Thus $\chi_\alpha(x) = \det(xI - M_\alpha) \in \mathbb{Z}_{(p)}[x]$ is monic of degree $D$, and reduction mod $p$ commutes with $\det$: $\overline{\chi_\alpha}(x) = \det(xI - \overline{M_\alpha})$. If $\gcd(\overline{\chi_\alpha}, \overline{\chi_\alpha}') = 1$ in $\mathbb{F}_p[x]$, then $\operatorname{disc}(\chi_\alpha) \equiv \operatorname{disc}(\overline{\chi_\alpha}) \not\equiv 0 \pmod p$, so $\chi_\alpha$ is square-free over $\mathbb{Q}$. Since $\chi_\alpha = m_\alpha^{[K:\mathbb{Q}(\alpha)]}$ in characteristic $0$, $[K:\mathbb{Q}(\alpha)] = 1$, hence $\mathbb{Q}(\alpha) = K$.
* **Crucial pitfall — do NOT substitute $\overline{q}$ square-free for $\overline{\chi_\alpha}$ square-free!**  
  **Concrete counterexample:** $P(t) = t^4 - 2$ ($D=4$, irreducible), $h(t) = t^2$ ($\alpha = \sqrt{2}$), $q(x) = (x^2 - 2)(x^2 - 3)$ (reducible). Here $q(\alpha) = 0$ holds over $\mathbb{Q}$ and $\overline{q}(x) \bmod 5 = (x^2 - 2)(x^2 - 3)$ is square-free, yet $q$ is reducible and $\mathbb{Q}(\alpha) \neq \mathbb{Q}(\theta)$. By contrast, $\chi_\alpha(x) = (x^2 - 2)^2$ is never square-free mod any $p$.
* **Cost of proving $\mathbb{Q}(\alpha) = \mathbb{Q}(\theta)$ alone (one prime $p$):** $O(D(\tau_P + \tau_h)/w)$ word ops to reduce mod $p$, plus computing $\overline{\chi_\alpha}$ in $\mathbb{F}_p[x]$ via Hessenberg/Krylov ($O(D^3)$ $\mathbb{F}_p$-ops; or $O(D^{2.5})$ / $\tilde{O}(D^2)$ via modular composition / power projection) plus $\gcd(\overline{\chi_\alpha}, \overline{\chi_\alpha}')$ in $O(D^2)$ ops. For $D = 64$, this is $\approx 0.1$–$0.3\text{M}$ word ops.

#### The hidden bottleneck in Idea 1 — and the superior way to also prove $q(\alpha) = 0$
If the checker does *not* already know $q(\alpha) = 0$, verifying $q(h(t)) \equiv 0 \pmod{P(t)}$ directly over $\mathbb{Q}$ suffers denominator blowup $O(D^2 \tau_P)$ when $a_D \gt 1$ or when converting a RUR $u(\theta)/P'(\theta)$ to a polynomial $H(\theta)/c$.

Instead, **keep the rational form $\alpha = u(\theta)/v(\theta)$** (e.g., $v = P'$ from a RUR) and use the exact integer resultant identity:
$$R(x) := \operatorname{Res}_t(P(t),\; v(t) x - u(t)) = L_R \cdot \chi_\alpha(x) \in \mathbb{Z}[x], \qquad L_R := a_D^{\max(\deg u - \deg v, 0)} \operatorname{Res}_t(P, v).$$
Then $q = b_D \chi_\alpha \iff b_D R(x) = L_R q(x)$ in $\mathbb{Z}[x]$. By Hadamard's inequality on the Sylvester matrix, the integer coefficients of $b_D R(x) - L_R q(x)$ have bit-length only:
$$B = O\big(D(\tau_P + \max(\tau_u, \tau_v)) + \tau_q\big)$$
(linear in $D$, no $D^2$ blowup). To verify $b_D R(x) = L_R q(x)$ via CRT over $s = \lceil (B + 1)/(w - 2) \rceil$ primes $p_j$ (requiring $p_j \nmid a_D b_D$, $p_j \nmid \operatorname{lc}_t(v x - u)$, and $\gcd(\overline{P}, \bar{v}) = 1$ in $\mathbb{F}_{p_j}[t]$):

* **Superior speedup if the solver also supplies an inverse $g$:** At each prime $p_j$, do **not** compute $\overline{\chi_\alpha}$ in $O(D^3)$. Check only two modular compositions via Paterson–Stockmeyer:
  $$\overline{q}(\bar{h}(t)) \equiv 0 \pmod{\overline{P}(t)} \qquad \text{and} \qquad \bar{g}(\bar{h}(t)) \equiv t \pmod{\overline{P}(t)}.$$
  *Why this is sound:* The map $\phi: \mathbb{F}_{p_j}[x]/(\overline{q}) \to \mathbb{F}_{p_j}[t]/(\overline{P})$, $x \mapsto \bar{h}(t)$, is a well-defined surjective $\mathbb{F}_{p_j}$-algebra homomorphism between two $D$-dimensional spaces, hence an **isomorphism**. Therefore multiplication by $\bar{h}$ has the exact same characteristic polynomial as multiplication by $x$ on $\mathbb{F}_{p_j}[x]/(\overline{q})$, namely $\overline{b_D}^{-1} \overline{q}(x)$. Thus $b_D R(x) \equiv L_R q(x) \pmod{p_j}$. Finally, check $\gcd(\overline{q}, \overline{q}') = 1$ at **one** $p_j$.
* **Soundness & Completeness:** 100% sound and complete for all full-degree $\alpha = u(\theta)/v(\theta) \in \mathbb{Q}(\theta)$.
* **Cost:** $s = O(D(\tau_P + \tau_{u,v})/w)$ primes $\times O(\sqrt{D} \cdot \mathsf{M}_{\text{poly}}(D))$ $\mathbb{F}_p$-ops per prime (or $O(D^3)$ without $g$). For Chandrasekhar-7 ($D = 64$, $\tau \approx 900$–$1880$), $s \approx 1{,}700$, giving $\approx 150$–$220\text{M}$ word ops: **6× cheaper** than $1{,}334\text{M}$ for $q_7$, but **more expensive** than the $106\text{M}$ of $q_1, \dots, q_6$ and much more expensive than the Q5 split-exclusion or Q4 van Hoeij certificate below. Thus Idea 1 is only a major win when the checker *already* proves $q(\alpha) = 0$ independently (e.g., from a RUR).

---

### Question 3: Idea 2 (Dropping Irreducibility — Requiring Only Square-Free)

| Check / Claim | Breaks if $p$ is only square-free? | Concrete failure example & sound replacement |
|---|---|---|
| **Rank of a root** (*"$k$-th smallest real root of $p$"*) | **No** (literal statement stays true) | Still true relative to the displayed $p$, provided all real roots of $p$ below the interval are counted. Becomes **false** only if you claim $p$ is the *minimal* polynomial or $\deg(p)$ is the algebraic degree. |
| **Comparing two algebraic numbers** | **Yes**, if compared by `p == q` | $(x^2 - 2, [1, 2])$ and $((x^2-2)(x^2-3), [1, 3/2])$ both represent $\sqrt{2}$ with different square-free polynomials. **Sound replacement:** compute $g = \gcd(p, q)$ in $\mathbb{Z}[x]$; for real intervals $[u, v] = I_1 \cap I_2$, $\alpha = \beta \iff \deg(g) \ge 1 \land (g(u)=0 \lor g(v)=0 \lor g(u)g(v) \lt 0)$ (since $g \mid p$ has at most 1 root in $I_1 \supseteq [u, v]$, and it is simple). For complex disks, refine until disjoint or nested, then certify a root of $g$ in the smaller disk. |
| **Closed form beside polynomial** (e.g., $(1 - 2\sqrt{2})/14$) | **No** for value equality; **Yes** for field arithmetic / zero-tests modulo $p$ | If $p(x) = (28x^2 - 4x - 1)(x - 5)$ and $I = [-1, 0]$, $\gamma = (1 - 2\sqrt{2})/14$ is still the unique root of $p$ in $I$ (check $p(\gamma) = 0 \land \gamma \in I$). **Soundness trap:** $\mathbb{Q}[x]/(p)$ has zero divisors! For $p = (x^2-2)(x-3)$ and $\alpha = \sqrt{2} \in [1, 2]$, testing $\alpha - 3 = 0$ via $\gcd(x-3, p) \neq 1$ gives a **false positive**. Any zero-test $F(\alpha) = 0$ must check whether $\gcd(F, p)$ has a root in $R_\alpha$ (Dynamic Evaluation / D5 principle). |
| **Count of solutions** | **Yes**, in two ways | (1) Duplicate counting if deduplication uses `p == q`. (2) **Galois-transitivity proofs break:** for $x^2 - 2 = 0, y = x$ with reducible $p(x) = (x^2-2)(x-5)$, proving one root ($\sqrt{2}$) solves the system does **not** imply all $\deg(p) = 3$ roots solve it (gives count 3 instead of 2). *(Counting roots of a univariate equation $f(x) = 0$ via a square-free factor $p \mid f$ stays sound because every root of $p$ divides $f$.)* |

**Cost of proving square-freeness:** Choose one prime $p_0 \nmid \operatorname{lc}(p)$ and verify $\gcd(\bar{p}, \bar{p}') = 1$ in $\mathbb{F}_{p_0}[x]$.
* **Soundness & Completeness:** 100% sound ($\operatorname{disc}(p) \not\equiv 0 \pmod{p_0} \implies \operatorname{disc}(p) \neq 0$) and complete for all square-free $p \in \mathbb{Z}[x]$.
* **Cost:** $O(d \tau / w)$ word ops for reduction + $O(d^2)$ (or $O(\mathsf{M}_{\text{poly}}(d)\log d)$) $\mathbb{F}_{p_0}$-ops for gcd. On Katsura-7 ($d=126, \tau \approx 670$), $\approx 0.017\text{M}$ word ops (vs $482\text{M}$). On Chandrasekhar-7 $q_7$, $\approx 0.006\text{M}$ word ops (vs $1{,}334\text{M}$).
* **Cost of $\gcd(p, q)$ equality:** $O(d \tau / w + d^2)$ if $p, q$ differ (one prime proves $\gcd(\bar{p}, \bar{q}) = 1$), or modular gcd in $O(\frac{\tau}{w}(d\tau/w + d^2))$ word ops if they share a factor.

---

### Question 4: Idea 3 (Short Irreducibility Certificates & Imprimitive Galois Groups)

Let $G = \operatorname{Gal}(f/\mathbb{Q}) \le S_d$ be transitive, and define the group's **universal degree-subset set**:
$$D(G) = \bigcap_{g \in G} \left\{ \sum_{c \in S} |c| : S \subseteq \text{cycles}(g) \right\}.$$

**Note on imprimitive Galois groups:** Imprimitivity alone does **not** defeat modular tests. For example, $x^4 - 2$ ($G = D_4$, imprimitive) and $S_a \wr S_b$ contain $d$-cycles. Modular tests fail precisely when $G$ lacks a $d$-cycle (for single-prime) or has $D(G) \supsetneq \{0, d\}$ (for Musser), which happens for both imprimitive groups (e.g., $S_6$ has $G = (\mathbb{Z}/2\mathbb{Z})^6$, every cycle length is $1$ or $2$, so $D(G) = 2\mathbb{Z} \cap [0, 64]$) and primitive groups (e.g., $A_d$ for even $d \ge 4$ has no $d$-cycle, though $D(A_d) = \{0, d\}$).

| Certificate | Sound? | Complete for | Works when $G$ is imprimitive? | Verification cost (word ops, $w=64$) |
|---|---|---|---|---|
| **1. Irreducible mod one prime $p$** ($p \nmid \operatorname{lc}(f)$) | **Yes** | $G$ contains a $d$-cycle (Chebotarev) | **Only if $G$ has a $d$-cycle** (yes for $D_4, C_6, S_a \wr S_b$; no for $S_6$ or $C_2 \times C_2$) | $O(d \tau/w) + O((d \log p + \omega(d)\log d)\mathsf{M}_{\text{poly}}(d))$ via Rabin's test |
| **2. Musser degree sets** ($p_1, \dots, p_k$, $p_i \nmid \operatorname{lc}(f)$) + **solver-supplied modular factors** | **Yes** (include multiplicities if not sq-free mod $p_i$) | $D(G) = \{0, d\}$ | **Only if $D(G) = \{0, d\}$** (fails on $S_6$ and any group where a proper subset-sum is invariant) | Per prime: $O(d\tau/w)$ + verify product $O(\mathsf{M}_{\text{poly}}(d)\log d)$ + Rabin test on each factor $g_{i,j}$ of degree $d_{i,j}$: $\sum_j O(d_{i,j} \log p_i \cdot \mathsf{M}_{\text{poly}}(d_{i,j}))$ — skips Cantor–Zassenhaus/EDF completely |
| **3. Eisenstein / Dumas (1906) / Ore–Montes Newton polygons** (on $f(x+a)$ or $x^d f(1/x)$) | **Yes** | Polynomials irreducible over $\mathbb{Q}_p$ at some ramified $p \mid \operatorname{disc}(f)$ (single Newton segment of slope $-h/e$ with $\gcd(h, e)=1$) | **Often yes** ($x^{2^k}-2$, $\Phi_{p^k}(x)$). **Impossible** if $f$ is reducible over every $\mathbb{Q}_p$ (e.g., $S_6$: local degree at every $p$ is at most $8$ since $\mathbb{Q}_2^\times/(\mathbb{Q}_2^\times)^2 \cong C_2^3$, so no local test at any $p$ can ever prove $S_6$ irreducible) | $O(d^2 \cdot v \log p / w)$ computing $f(x+a) \bmod p^{v+1}$ only ($v = \max(v_p(a_0), v_p(a_d))$) |
| **4. Prime / nearly-prime value $f(m)$** (Brillhart–Filaseta–Odlyzko 1981; Murty 2002) | **Yes**, given proven root bound $M$ ($|\alpha_j| \lt M$ via Cauchy/Fujiwara) and $m \ge M + 1$ with $|f(m)| = k \cdot q$, $q$ prime, $1 \le k \lt m - M$ | Conjecturally **all** irreducible $f \in \mathbb{Z}[x]$ (Bunyakovsky; $k \lt m - M$ handles fixed divisors) | **Yes — completely blind to $G$!** Works on $S_6$ ($M \le 16$, $m \ge 17$, $|S_6(m)| \approx 260$–$450$ bits) | **Pratt:** infeasible when $q \gt 2^{250}$–$2^{300}$ (fails on Chandrasekhar-7's $\sim 2300$-bit values because factoring $q-1$ is hard). **ECPP (Atkin–Morain 1993):** $O(B \cdot \mathsf{M}(B) / w)$ word ops for a $B$-bit prime $q$ ($B \approx \tau + d \log_2 m$); fast to verify even at 700 digits, though requires an ECPP prover in the solver |
| **5. Superior universal certificate: Certified van Hoeij ($U, V, B$ + $LDL^T$)** *(detailed below)* | **Yes** | **All irreducible $f \in \mathbb{Z}[x]$** (100% complete, unconditionally) | **Yes — works on $S_6$, d1, Chandrasekhar-7, and every imprimitive $G$** | Product tree $O(\mathsf{M}_{\text{poly}}(d)\log r \cdot \mathsf{M}(a\log p)/w)$ + Rabin on $g_i \bmod p$ + $O(m^3 \mathsf{M}(a\log p)/w)$ matrix verification ($m \le r + s$, **no factoring, no Hensel lifting, no LLL**) |

#### How the Certified van Hoeij Certificate Works (Solving the §5.3 Gap for $S_6$)
In van Hoeij (2002) (see also Belabas–van Hoeij–Klüners–Steel 2009), any proper factor $h \mid f$ over $\mathbb{Z}$ corresponds to a $0$-$1$ subset of the $r$ lifted modular factors $g_1, \dots, g_r \bmod p^a$. Restrict to the half of proper factors not divisible by $g_r \bmod p^a$, so the indicator vector is $v \in \{0, 1\}^{r-1} \setminus \{\mathbf{0}\}$. Any true factor produces a nonzero vector $u(v)$ in the trace-knapsack lattice $\Lambda_0 \subset \mathbb{Z}^{(r-1)+s}$ with exact squared Euclidean norm $\|u(v)\|_2^2 \le C^2$ (using explicit Newton–Girard/root-bound inequalities).

The solver already runs Hensel lifting and LLL (possibly in stages $t = 0, \dots, T-1$, dropping basis vectors whose Gram–Schmidt norm exceeds $C$). As the certificate, the solver outputs:
1. Prime $p \nmid \operatorname{lc}(f)$, precision $a$, and the lifted factors $g_1, \dots, g_r \bmod p^a$;
2. For each reduction stage $t$: unimodular $U_t$ and its inverse $V_t$, reducing the stage-$t$ basis $A_t$ to $B_t = U_t A_t$ of dimension $m_t$, keeping the first $m_{t+1}$ vectors and ending at $m_T = 0$.

The **checker** performs only deterministic verification — **zero Cantor–Zassenhaus, zero Hensel lifting, zero LLL**:
1. Verify $g_i \bmod p$ is irreducible (Rabin's test) and pairwise coprime, and verify $\operatorname{lc}(f) \prod_{i=1}^r g_i \equiv f \pmod{p^a}$ via a product tree.
2. Recompute the $s$ trace columns of $g_1, \dots, g_r \bmod p^a$ to assemble $A_0$.
3. For each stage $t$: verify $U_t V_t = I$ (proves $U_t \in \operatorname{GL}_{m_t}(\mathbb{Z})$ without computing a determinant), compute $B_t = U_t A_t$, form the integer Gram matrix $G_t = B_t B_t^T$, and run **outward-rounded interval $LDL^T$** to prove $d_k = \|b_k^*\|_2^2 \gt C^2$ for every dropped index $k \gt m_{t+1}$.

*Proof of soundness:* For any nonzero $x = \sum_{i=1}^k c_i b_i \in \Lambda_t$ with $c_k \neq 0$, projecting onto $b_k^*$ gives $\|x\|_2^2 \ge c_k^2 \|b_k^*\|_2^2 \ge d_k$. If $d_k \gt C^2$ for all $k \gt m_{t+1}$, every vector of norm $\le C$ lies in $\operatorname{span}_{\mathbb{Z}}(b_1, \dots, b_{m_{t+1}})$. Reaching $m_T = 0$ proves $\Lambda_0$ has no nonzero vector of norm $\le C$, hence $f$ is **irreducible over $\mathbb{Q}$**.

On $S_6$ ($d = 64$, $r = 32$ quadratics mod $p$, 41-digit coefficients so $p^a \approx 2^{200}$ suffices, $m \approx 35$), verifying 32 quadratics is 32 Legendre symbols, the product tree is $\sim 10^4$ word ops, and $35 \times 35$ matrix verification + $LDL^T$ is $\approx 0.5$–$2\text{M}$ word ops (vs $165\text{M}$ today).

---

### Question 5: The Leftover Degrees (d1: $\{0, 24, 48\}$; Chandrasekhar-7: $\{0, 24, 40, 64\}$)

**Yes — when only one split $d = d_1 + d_2$ survives, you can exclude it at a fraction of full lifting precision and without high-dimensional LLL.**

#### 1. Cheap invariants without lifting
* **Newton polygons at small primes $p \mid a_0$ or $p \mid a_d$ (Dumas):** If any prime dividing $a_0$ or $a_d$ gives a Newton polygon whose segment horizontal lengths (splitting a segment of width $w$ and height $h$ only at multiples of $w/\gcd(w, h)$) cannot sum to $d_1$, the split is excluded in $O(d \tau / w)$ ops.
* **Discriminant Legendre symbol / Stickelberger parity:** Adds nothing beyond the factor-degree multiset already computed.
* **Real-root parity:** Only rules out odd $d_1$ when $f$ has $0$ real roots (does not apply to $d_1 = 24$).

#### 2. Superior low-precision single-split exclusion (cuts precision by $2\times$–$3\times$ and eliminates high-dimensional LLL)
1. **Pick the best prime $p$ already factored in Musser's phase:** Choose the prime $p$ minimizing $K$, the number of subsets $S$ of modular factors summing to degree $d_1$ (for d1's symmetric $24+24$, count unordered pairs $K/2$). Even if $r$ is moderate, $K$ is often $1$ to $20$.
2. **Exploit the $\sqrt{a_d}$ leading-coefficient split:** If $f = g h$ with $g, h \in \mathbb{Z}[x]$ primitive of degrees $d_1, d_2$, then $\operatorname{lc}(g) \cdot \operatorname{lc}(h) = a_d$, so **at least one** of $u \in \{g, h\}$ satisfies:
   $$1 \le c_0 := \operatorname{lc}(u) \le B_0 := \lfloor \sqrt{a_d} \rfloor.$$
   This immediately halves the bit-length of the leading-coefficient factor ($\frac{1}{2}\tau_a$ instead of $\tau_a$).
3. **Avoid Mignotte's $2^{d_1} a_d \|f\|_2$ bound via $k$ top monic coefficients ($k \in \{1, 2, 3\}$):**
   Let $M_f$ be any proven upper bound on all complex roots of $f$ (Fujiwara's bound, or $\max_i |r_i|$ from the isolated roots when all roots are real, as in Chandrasekhar-7). For any true factor $u$ of degree $m \in \{d_1, d_2\}$ with $c_0 \le B_0$, its top $k$ coefficients $c_j = c_0 \hat{u}_j$ ($1 \le j \le k$, where $\hat{u} = u / c_0$ is monic) satisfy:
   $$|c_j| \le B_j := B_0 \cdot \binom{m}{j} M_f^j, \qquad c_j \equiv c_0 \hat{u}_j \pmod{p^a}.$$
   Lift $f \bmod p$ **only** to $p^a$ exceeding the $(k+1)$-dimensional lattice Minkowski threshold:
   $$p^a \gt \left(2^{k+1} B_0 \prod_{j=1}^k B_j\right)^{1/k} = 2^{1+1/k} B_0^{1+1/k} \left(\prod_{j=1}^k \binom{m}{j} M_f^j\right)^{1/k}.$$
   Look at the bit-length $a \log_2 p$:
   * **$k = 1$ (2D Gauss reduction / Extended GCD, zero LLL):** $\tau_a + \log_2(m M_f) + 3$ bits (half of Mignotte's $\tau_a + \tau + d_1$).
   * **$k = 3$ (4×4 LLL — microseconds):** $\frac{2}{3}\tau_a + 2\log_2(m M_f) + O(1)$ bits.
   * Compare on Chandrasekhar-7 $q_7$ ($d = 64, d_1 = 24, \tau \approx 1{,}880$ bits, $M_f = O(1)$): Mignotte lifting needs $\approx 3{,}784$ bits; $k = 3$ needs only **$\approx 1{,}280$ bits** (and when $a_d = 1$ is monic, $B_0 = 1$, so $k=1$ needs only $\log_2(2 d_1 M_f) \approx 10$–$20$ bits — **one word, zero lifting**).
4. **Lift and test subsets cheaply:**
   * If $K = 1$ (a unique degree-$d_1$ split at $p$): run **2-factor quadratic Hensel lifting** on $f \equiv \hat{g}_S \hat{h}_S \pmod{p^a}$. Cost: $O(\mathsf{M}_{\text{poly}}(d) \cdot \mathsf{M}(a \log p) / w)$ word ops. For Chandrasekhar-7 $q_7$ ($d = 64$, $1{,}280$ bits $\approx 21$ words), $\lceil \log_2 21 \rceil = 5$ Newton steps take $\approx 3$–$11\text{M}$ word ops (vs $1{,}334\text{M}$ today).
   * If $1 \lt K \le 200$: lift the $r$ factors once to $p^a$, then for each subset $S$ multiply only the **top $k+1$ coefficients** (truncated degree-$k$ polynomial product: $O(k^2)$ modular mults per factor) to obtain $(\hat{u}_1, \dots, \hat{u}_k)$ for both $\hat{g}_S$ and $\hat{h}_S$, and run the $(k+1)$-dimensional shortest-vector check ($k=1$ exact 2D Gauss; $k=3$ exact 4D LLL + enumeration of the tiny ball of radius $\sqrt{k+1}$). Any candidate surviving $(k+1)$-dim test is checked against $c_0 \mid a_d$ and trial-divided.
   * **Soundness & Completeness:** 100% sound (every true factor must lie inside the $(k+1)$-dimensional box $[1, B_0] \times \prod [-B_j, B_j]$ for either $g$ or $h$). Complete for excluding any false single split $(d_1, d_2)$; if $K$ is too large to enumerate, inject the linear degree constraint $\sum d_i v_i = d_1$ directly into van Hoeij's lattice.

---

### Question 6: How Many Primes Before the Expensive Way?

#### Is there a sound reason for a fixed number (like 30)?
**No.** A fixed constant independent of $(d, \tau)$ and of the shrinking degree set is theoretically suboptimal.

* **What theory gives for $G = S_d$:** By Eberhard, Ford, and Green (2016) (see also Green–Sawhney 2026 and Musser 1978), the proportion of permutations in $S_d$ having a cycle-subset summing to $k$ ($1 \le k \le d/2$) is:
  $$q_k \asymp k^{-\delta}(1 + \log k)^{-3/2}, \qquad \delta = 1 - \frac{1 + \log\log 2}{\log 2} \approx 0.08607.$$
  Because each independent prime eliminates a surviving $k$ with probability $1 - q_k$, the expected number of primes needed when $G = S_d$ grows only as $O(\log d)$ (typically $3$–$9$ primes for $d \le 126$, matching your Katsura-6/7 and Bacillus measurements).
* **Why a fixed cap of 30 fails in both directions:** When $D(G) \supsetneq \{0, d\}$ (e.g., $S_6$, or possibly d1/Chandrasekhar-7), no finite number of primes will finish. On Katsura-7 ($d = 126$), 1 prime currently costs $\sim 52\text{M}$ units, so 30 primes would cost $1{,}560\text{M}$ units — **more than $3\times$ the fallback itself** ($482\text{M}$).

#### A principled, non-arbitrary stopping rule (stagnation + cost-budget)
Let $S_t \subseteq \{1, \dots, \lfloor d/2 \rfloor\}$ be the surviving nontrivial degrees after $t$ primes, $C_{\text{prime}}$ the measured work of one prime's DDF, and $C_{\text{fb}}(r_{\min}, K_{\min})$ the analytic cost estimate of the best fallback available from the primes already seen (Q5 split-exclusion if $|S_t| = 1$ and $K_{\min}$ is small; otherwise van Hoeij on $r_{\min}$ factors). Stop Musser's phase as soon as **any** of four conditions triggers:
1. $S_t = \emptyset$ (proven irreducible);
2. **Budget cap:** cumulative DDF work reaches $\alpha \cdot C_{\text{fb}}(r_{\min}, K_{\min})$ (with $\alpha = 1/4$: spending more than $25\%$ of the fallback cost has negative expected return unless $S_t$ is actively collapsing);
3. **Stagnation:** $S_t$ has not strictly shrunk for $m_{\text{stag}}$ consecutive primes. Under the null hypothesis that a surviving $k$ has $q_k \le 1/2$, surviving $m_{\text{stag}} = 5$ stagnant primes has probability $\le 2^{-5} \approx 3\%$ (use $m_{\text{stag}} = 3$ once $|S_t| = 1$ and a prime with small $K$ is already in hand);
4. **Parity/divisor obstruction:** if $t \ge 4$ and $\gcd(S_t) \gt 1$ (e.g., all even degrees as in $S_6$, where the $S_d$ probability of having no odd cycles is $\frac{(d-1)!!}{d!!} \approx \sqrt{\frac{2}{\pi d}} \approx 0.10$ for $d=64$, so 4 consecutive even-only primes have probability $\approx 10^{-4}$ under $S_{64}$).

#### Diagnostic note on your Musser cost (52M units per prime on Katsura-7)
Reducing a degree-126, 200-digit polynomial mod a word-sized prime takes only $\sim 1{,}400$ word ops. Spending $52\text{M}$ units per prime strongly suggests either (a) running full Equal-Degree Factorization (EDF) instead of **Distinct-Degree Factorization (DDF) alone** (DDF already gives the exact degree multiset without splitting equal-degree factors), or (b) using 31/62-bit primes with repeated $p$-th powering $h_{m+1} = h_m^p \bmod \bar{f}$ instead of **small primes ($p = 2, 3, 5, 7, 11, \dots$)** and/or the **Frobenius matrix** $M_{\text{Frob}}$. Using small primes $p \in \{3, 5, 7, 11, 13\}$ makes $x^p \bmod \bar{f}$ cost $2$–$5$ polynomial multiplications instead of $\sim 90$, and once $M_{\text{Frob}}$ is built, each DDF step $h_{m+1} = M_{\text{Frob}} \cdot h_m$ costs only $d^2$ word ops ($\approx 16{,}000$ ops for $d = 126$, so all 63 steps take $\approx 1\text{M}$ ops instead of $52\text{M}$). *(Stated as a **doubt** since I do not have your code.)*

---

### Question 7: Isolation

#### Does "Descartes' rule once + one sign change per region" work?
**No — not as stated, for two independent reasons:**
1. **The document does not always contain all real roots of $p$** (see Executive Summary §1: $x^4 - 4x^2 + 2 = 0, y^2 - x = 0$).
2. **Descartes' rule gives only an upper bound**, not an exact real-root count.
   * **Concrete example:** $p(x) = x^4 - 2x^3 + 4x - 3$ has $V(p) = 3$ sign changes on $(0, \infty)$ and $V(p(-x)) = 1$ on $(-\infty, 0)$, so Descartes gives the upper bound $4$, whereas $p$ has only **$2$** real roots ($p'(x) = 4x^3 - 6x^2 + 4 \gt 0$ on $[0, \infty)$ since its local minimum at $x=1$ is $p'(1) = 2 \gt 0$). Checking sign changes on two intervals proves $R \ge 2$, while Descartes only proves $R \le 4$, which cannot rule out one of those intervals holding $3$ roots or a gap holding $2$ roots.

#### Sound and much cheaper replacements

1. **Special case $R = d$ (all roots real — Chandrasekhar-7, $S_6$):**
   You need **neither Descartes nor Sturm**. The degree $d$ already gives $R \le d$. Given $d$ pairwise-disjoint open intervals $(a_i, b_i)$ (with $a_1 \lt b_1 \le a_2 \lt \dots \le a_d \lt b_d$) satisfying $p(a_i) p(b_i) \lt 0$: each interval holds $\ge 1$ root, so total roots $\ge d = \deg(p)$. By the Pigeonhole Principle, **every** interval holds **exact 1** simple root, $p$ is square-free, and the $i$-th interval has exact rank $i$.
   * **Cost:** $2d$ evaluations of $p$ at endpoints (interval evaluation first, exact fallback only if the interval straddles $0$): $O(d^2 \cdot \mathsf{M}(B_{\text{prec}}) / w)$ word ops ($\approx 2$–$5\text{M}$ units on Chandrasekhar-7 vs $74\text{M}$).

2. **General case $R \lt d$ (Katsura-6/7, Bacillus, d1) — Superior Machinery: Rouché 1st-Order Ball Certificate:**
   Have the solver supply (as an untrusted verification hint — cheap to compute via floating-point Aberth–Ehrlich in $O(d^2)$ float ops) the $R$ disjoint real intervals $(a_i, b_i)$ (all $R$ real roots of $p$, even if only a subset appear in the final answer) together with $C = (d - R)/2$ pairwise-disjoint complex disks $D_j = D(c_j, \rho_j)$ in the open upper half-plane ($\operatorname{Im}(c_j) \gt \rho_j \gt 0$).
   The **checker** verifies:
   * Pairwise disjointness of the $R$ real intervals and of the $C$ upper-half-plane disks, plus $\operatorname{Im}(c_j) \gt \rho_j \gt 0$ ($O(d \log d)$).
   * For each real interval: $p(a_i) p(b_i) \lt 0$ (proves $\ge 1$ real root in $(a_i, b_i)$).
   * For each complex disk $D_j$: evaluate $p(c_j)$, $p'(c_j)$, and $M_2 := \sup_{w \in D_j} |p''(w)|$ in outward-rounded complex ball arithmetic, and check the strict inequality:
     $$|p'(c_j)| \rho_j \gt |p(c_j)| + \frac{1}{2} M_2 \rho_j^2.$$
   * **Proof of soundness:** On $\partial D_j$ ($|z - c_j| = \rho_j$), Taylor's theorem with integral remainder gives $|p(z) - p'(c_j)(z - c_j)| \le |p(c_j)| + \frac{1}{2} M_2 \rho_j^2 \lt |p'(c_j)| \rho_j = |p'(c_j)(z - c_j)|$. By **Rouché's theorem**, $p$ has the exact same number of zeros (with multiplicity) inside $D_j$ as $p'(c_j)(z - c_j)$ — namely **1** (and by conjugate symmetry, **1** in $\overline{D_j}$). Since $R + 2C = d = \deg(p)$, by the Fundamental Theorem of Algebra and Pigeonhole Principle, this **simultaneously proves**:
     1. $p$ is **square-free**;
     2. every real interval and every complex disk holds **exactly one** root;
     3. no roots exist outside those regions, so the **exact real root count $R$** and the **exact rank of every real root** are proven.
   * **Completeness:** 100% complete for every square-free $p \in \mathbb{Z}[x]$ (at any simple root $\alpha$, $p'(\alpha) \neq 0$, so choosing $\rho_j$ small makes $|p(c_j)| + \frac{1}{2}M_2 \rho_j^2 = O(\rho_j^2) \ll |p'(c_j)| \rho_j = \Omega(\rho_j)$).
   * **Cost:** $2R$ real Horner evaluations + $3C$ complex-ball Horner evaluations = $O(d^2 \cdot \mathsf{M}(B_{\text{prec}}) / w)$ word ops (where $B_{\text{prec}}$ is the working ball precision, typically $128$–$256$ bits unless roots are extraordinarily close). For Katsura-7 ($d = 126, R = 42, C = 42$) at 256-bit balls: $\approx 1.7\text{M}$ word ops vs **$105$–$193\text{M}$ units** today.

3. **Pure-real fallback (if you do not want to pass complex disks for real-only problems):**
   * Certify each given interval $(a_i, b_i)$ holds **exact 1** root by **Rolle's theorem**: $p(a_i) p(b_i) \lt 0$ and $0 \notin p'([a_i, b_i])$ in interval arithmetic (100% sound; complete for narrow intervals; fallback to localized Descartes $V(q_{a_i, b_i}) = 1$ if an interval is too wide).
   * To also certify **rank**, certify $0$ roots in the gaps $(-\infty, a_1), (b_1, a_2), \dots, (b_R, +\infty)$ via localized Descartes $V(q_{\text{gap}}) = 0$ (bisecting a gap only if $V \ge 2$). This is still strictly cheaper than full isolation from scratch, though slower than Rouché complex-ball certification on high-degree polynomials with nearby complex roots.

---

### Question 8: What to Drop from §3 or Do Differently

1. **Drop from-scratch irreducibility proving in the document reader.** Either transfer irreducibility from the already-checked `solver_result` by exact coefficient equality (Case A), drop irreducibility in the reader to square-free + $\gcd$-based comparison (Idea 2), or verify a solver-supplied certificate (van Hoeij $LDL^T$ / DDF-factor certificate).
2. **Fix the §3.3 rank soundness bug (mandatory).** Never derive *"the $k$-th smallest real root of $p_1$"* by sorting only the roots present in the document. Compute and verify the true rank $k$ against **all** real roots of $p_1$ (via Rouché + sign changes) inside the reader, before passing rows to the renderer.
3. **Make the §3.2 polynomial table strictly canonical (mandatory).** The reader must reject:
   * duplicate polynomials in the table;
   * unreferenced polynomials in the table;
   * $\deg(p) \lt 1$ or leading zero coefficients;
   * non-canonical integer encodings (enforce exact grammar `^-?(0|[1-9][0-9]*)$`, reject duplicate JSON keys);
   * non-real disks violating $|\operatorname{Im}(c)| \gt \rho$.
4. **Use one uniform storage path in §3.2.** Put *every* algebraic number's polynomial in the shared table (even with reference count $1$) so the reader has a single code path; keep the "$\ge 2$ roots and text $\gt 40$ chars" rule purely in §3.3's display formatter.
5. **Minor §3.3 display fix for multivariate systems:** Print shared polynomials with a neutral dummy variable ($p_1(t) = \dots$) rather than $p_1(x) = \dots$, so displaying *"the 2nd smallest real root of $p_1$"* for unknown $y$ does not collide with unknown $x$.
6. **Keep the 10,000-value and 640,000-byte limits unchanged** (your §3.1 measurements justify this cleanly).

---

## §8 Literature Assessment

### Your Five Listed References — Status and Dependencies
* **D. R. Musser**, *"On the efficiency of a polynomial irreducibility test"*, *Journal of the ACM* 25(2):271–282, 1978 (**checked**). Used in Q4 and Q6 (degree-set test).
* **M. van Hoeij**, *"Factoring polynomials and the knapsack problem"*, *Journal of Number Theory* 95(2):167–189, 2002 (**checked**). Core dependency for the universal $LDL^T$ irreducibility certificate in Q4 and the constrained fallback in Q5.
* **H. Cohen**, *"A Course in Computational Algebraic Number Theory"*, Springer GTM 138, 1993 (**checked**). Relevant to Q2 (Ch. 4: characteristic/minimal polynomials and subfields).
* **J. von zur Gathen, J. Gerhard**, *"Modern Computer Algebra"*, Cambridge University Press (3rd ed., 2013; 1st ed. 1999) (**checked**). Used in Q4–Q6 (DDF, Frobenius matrix, Rabin's test, Hensel lifting, modular gcd, Landau–Mignotte bounds).
* **F. Rouillier, P. Zimmermann**, *"Efficient isolation of polynomial's real roots"*, *Journal of Computational and Applied Mathematics* 162(1):33–50, 2004 (**checked**). Used in Q7 (localized Descartes bounds on intervals/gaps).

### Additional References to Read
* **F. Rouillier**, *"Solving zero-dimensional systems through the Rational Univariate Representation"*, *AAECC* 9(5):433–461, 1999 (**checked**). Directly governs the $u(\theta)/P'(\theta)$ representation in Q2 that avoids denominator blowup.
* **K. Belabas, M. van Hoeij, J. Klüners, A. Steel**, *"Factoring polynomials over global fields"*, *Journal de Théorie des Nombres de Bordeaux* 21(1):15–39, 2009 (**checked**). Tightens van Hoeij's trace bounds and multi-stage lattice dropping (used in Q4's certificate).
* **J. Della Dora, C. Dicrescenzo, D. Duval**, *"About a new method for computing in algebraic number fields"*, *Proc. EUROCAL '85*, Springer LNCS 204, pp. 289–290, 1985 (**checked**). Foundational reference for computing safely with square-free (non-irreducible) polynomials (Q3 / Idea 2).
* **S. Eberhard, K. Ford, B. Green**, *"Permutations fixing a $k$-set"*, *IMRN* 2016(21):6713–6731, 2016 (**checked**); also **B. Green, M. Sawhney**, *"The proportion of permutations fixing a $k$-set"*, arXiv:2604.28116, 2026 (**checked**). Gives the exact $k^{-\delta}(\log k)^{-3/2}$ asymptotics behind Q6.
* **G. Dumas**, *"Sur quelques cas d'irréductibilité des polynômes à coefficients rationnels"*, *J. Math. Pures Appl.* (6) 2:191–258, 1906 (**checked**). Newton polygon irreducibility and factor-degree obstructions (Q4, Q5).
* **J. Brillhart, M. Filaseta, A. Odlyzko**, *"On an irreducibility theorem of A. Cohn"*, *Canadian Journal of Mathematics* 33(5):1055–1059, 1981 (**checked**), and **M. R. Murty**, *"Prime numbers and irreducible polynomials"*, *American Mathematical Monthly* 109(5):452–458, 2002 (**checked**). Prime-value irreducibility criteria (Q4).
* **A. O. L. Atkin, F. Morain**, *"Elliptic curves and primality proving"*, *Mathematics of Computation* 61(203):29–68, 1993 (**checked**). Needed if you pursue prime-value certificates above $\sim 250$ bits (Q4).
* **A. Kobel, F. Rouillier, M. Sagraloff**, *"Computing real roots of real polynomials … and now for real!"*, *Proc. ISSAC 2016* (**checked**), and **J. Abbott**, *"Quadratic interval refinement for real roots"*, ISSAC 2006 poster / arXiv:1203.1227 (**checked**). Modern improvements over Rouillier–Zimmermann (2004) for Q7 and fast interval refinement in Q3.
* **S. M. Rump**, *"Verification methods: Rigorous results using floating-point arithmetic"*, *Acta Numerica* 19:287–449, 2010 (**from memory — not checked via search**). Standard reference for outward-rounded ball/interval certification of polynomial roots and $LDL^T$ decompositions (Q4, Q7).