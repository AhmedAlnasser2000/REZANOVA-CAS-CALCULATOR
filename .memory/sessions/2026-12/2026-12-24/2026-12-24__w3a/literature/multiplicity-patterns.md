# When do root multiplicities stay fixed on a region of the letters, and how is it proven?

Researcher note for the symmetric step (`crates/rezanova-equation/src/core/systems/symmetric.rs`). Date: 2026-12-25.
No repository file was changed.

Tags:
- **[read: source §/Thm/eq]**: I read it in the source named.
- **[secondary: citing source]**: the original was out of reach; the statement is as another paper restates it.
- **[checked: script]**: verified with exact arithmetic (sympy, rationals). Scripts are listed in §9.
- **[memory]**: from my own background knowledge; not confirmed in a source this session.
- **[own proposal]**: my own argument or suggestion. Each one comes with its proof or check.

Notation. p(T) = Tⁿ − e₁Tⁿ⁻¹ + … ± eₙ, with n ≤ 4. The e's are expressions in the letters. C is one case of p's one-unknown answer, possibly merged from several cells. k is the number of distinct real roots that the case lists. m₁, …, m_k are the counts read at the sample point. s = Σ mᵢ is the number of real roots counted with multiplicity, and d = Σ (mᵢ − 1). psc_j is the j-th principal subresultant coefficient of (p, p′), with psc_{n−1} = n. D_j is Yang's discriminant sequence; it equals psc_{n−j} up to a sign [read: earlier note `root-classification.md` §2.1, checked there].

---

## 0. Short answer

1. **The literature fixes multiplicities only on connected sets.** That is true of Collins's delineability, McCallum's analytic delineability and Lazard's delineability. None of it carries a multiplicity from one cell to another. So a merged case needs its own proof, as the outside review said. Section 1 shows an example where the psc pattern and k are both constant, yet which numbered root is double changes between the two parts of the case.
2. **Rule (a) is sound.** For n ≤ 4 it is also necessary for the cases where it is asked. A double complex pair in degree 4 never reaches (a), because such a p has no real root and the code returns early. Rule (a) would be too strong only from degree 5 on.
3. **Rule (b) is sound, and mathematically necessary, but it asks for more proof than is needed:**
   - when s = n (all roots real), the nonzero tests p^(m)(r) ≠ 0 follow from the degree. Simple roots need no check at all;
   - when s < n, the case has no solution. What must then be shown is only that no point of the case has all roots real. That needs no formula and works for numbered roots.
4. **The exact, cheaper certificate is one fact about the psc's** [own proposal, proven in §2, checked]. If p has k distinct real roots, then all roots are real ⇔ psc₀ = … = psc_{n−k−1} = 0.
   - A case with no solution is right ⇔ no point of the case has all of psc₀, …, psc_{n−k−1} equal to zero.
   - A case with solutions needs only the equalities p^(j)(r) = 0 for j below each multiple root's count.
5. **The engine's e₁/n for a numbered root of count n is sound**, because its derivatives are then checked on the whole case. The checks at j = n−1 and j = n are automatic. Every other pattern of degree ≤ 4 has a closed formula too (§6).

---

## 1. What the literature says about constant multiplicity on cells

### 1.1 Delineability includes the multiplicities
- **Collins's delineability** [read: Nalbach, Ábrahám, Specht, Brown, Davenport, England, arXiv:2212.09309, Def. 2.1, citing Collins 1975]. It asks for three things on a cell R:
  - continuous functions θ₁ < … < θ_k on R;
  - the real roots of p(r, ·) are exactly θ₁(r), …, θ_k(r) for every r in R;
  - each θ_j has a constant multiplicity m_j on R.
- **Lazard delineability** [read: McCallum, Parusiński, Paunescu, arXiv:1607.00264, Def. 2.10] asks for the same three things, together with a constant Lazard valuation on S. Their Prop. 2.11: if f is Lazard delineable on S, the Lazard valuation is (v, m_i) on the section with multiplicity m_i.

So every CAD theory that proves delineability proves constant multiplicities. But it proves them only on the set S where its hypotheses hold, and that set is always connected.

### 1.2 What makes a polynomial delineable on a connected set
- **Collins (the classical theorem)** [memory; the textbook form is in Basu–Pollack–Roy Ch. 5, not opened]. Let S be connected. If deg p and the number of distinct complex roots of p(r, ·) are constant on S, then p is delineable on S, multiplicities included.
  - The number of distinct complex roots is n − deg gcd(p, p′), and that is read from the psc's (§2, F1).
  - So a CAD that is sign-invariant for all psc_j(p, p′) on connected cells gives constant multiplicities on each cell. Collins's own projection contains these psc's [memory].
- **McCallum** [secondary: Bradford et al., TTICAD, arXiv:1401.0645, Thm. 4, citing McCallum 1998]. Take an irreducible basis A and a connected analytic submanifold S on which every element of P(A) (contents, coefficients, discriminants, resultants) is order-invariant. Then each element of A either vanishes identically on S or is analytic delineable on S. It is also order-invariant in its sections. Order-invariance is strictly stronger than sign-invariance [read: arXiv:2212.09309 §2.4].
- **Lazard** [read: arXiv:1607.00264, Thm. 5.1 and the main claim in §2]. Let f have nonzero discriminant D, leading coefficient l and trailing coefficient t. If D, l and t are valuation-invariant on a connected analytic submanifold S, then f is Lazard analytic delineable on S. For an irreducible basis, valuation-invariance of the Lazard projection gives delineability with pairwise disjoint sections.

**The sign of the discriminant alone is not enough, even on a connected set** [checked: `t4_connected.py`]. Take p = T³ + uT + v on the connected curve 4u³ + 27v² = 0, written as (u, v) = (−3s², 2s³).
- The discriminant is 0 everywhere on the curve.
- The pattern is (2,1) at s ≠ 0 and (3) at s = 0, so the multiplicity changes.
- psc₁ = 6u separates the two. So does the order of D, which is higher at the cusp; that is why McCallum and Lazard need order or valuation invariance, not sign.

**Constant psc pattern and constant k are not enough on a disconnected set** [checked: `t4_connected.py`]. On the same curve without the origin, psc₀ = 0 and psc₁ ≠ 0 throughout, and k = 2 throughout.
- For s < 0 the double root is the smaller root; for s > 0 it is the larger.
- A numbered double root therefore changes its index between the two parts. This is why the step must refuse numbered multiple roots unless a formula replaces them.

### 1.3 Subresultant coefficients and sign sequences
- **Number of distinct complex roots** [read: Hong–Yang, arXiv:2301.00315, §1, citing the subdiscriminant theory; Caravantes, Diaz-Toca, González-Vega, arXiv:2303.02780, §2, eqs. (2)–(3)]. A polynomial of degree n has m distinct roots ⇔ psc₀ = … = psc_{n−m−1} = 0 and psc_{n−m} ≠ 0. Then gcd(p, p′) = S_{n−m}.
- **Specialisation** [read: arXiv:2303.02780, p. 6, citing González-Vega, Lombardi, Recio, Roy]. Subresultants are determinants, so if you compute them with the letters left symbolic and then specialise, you get the right subresultants, as long as the degree does not drop. Euclidean (Sturm) remainders lack this property.
  - p is monic in T, so its degree never drops. [checked: `t1_theory.py`, 60/60 quartic specialisations]
- **Real root counts from the signs** (Yang–Hou–Zeng's revised sign list; the Sturm–Habicht count C(·)) [read: Qin, Xia, Yang, arXiv:2412.20332, Def. 29–30, Thm. 31; arXiv:2303.02780, Def. 5–6, Thm. 7]. These were checked in the earlier note and are not repeated here.
- **Complete multiplicity structure** [read: arXiv:2412.20332, Def. 2, eq. (11), Algorithm 1]. The structure is ((real multiplicities); (non-real multiplicities)), each list sorted. cmult(P) = (µ_R; µ_I) holds exactly when three things hold:
  - R_γ = 0 for every γ ≻ µ̄;
  - R_µ̄ ≠ 0, where R_δ are the non-nested subresultants of (P, P′, …, P^(i)) (Thm. 16);
  - a revised-sign-list condition holds for each incremental gcd G_i.
- **The degree-4 list** [read: arXiv:2412.20332, §1]. The possible structures are:

  ((1,1,1,1);()), ((1,1);(1,1)), ((2,1,1);()), ((2);(1,1)), ((2,2);()), ((); (2,2)), ((3,1);()), ((4);())

- **Complex multiplicity only** [read: arXiv:2301.00315, Thm. 3.5]. List the partitions µ⁰, µ¹, … by decreasing conjugate. Then mult(F) = µⁱ ⇔ D(µ⁰) = … = D(µ^{i−1}) = 0 and D(µⁱ) ≠ 0. This is one chain of equalities and one inequation.
- **What none of these gives.** The structure is a sorted list, so it does not say which real root carries which multiplicity, in ascending order or by formula. The step needs exactly that, because the orderings it lists depend on it. Liang–Jeffrey–Moreno Maza (roots on an interval) might give it by counting in sub-intervals, but I could not open that paper.
- Liang–Jeffrey's automatic complete root classification [not opened; see the list at the end].

### 1.4 Consequence for merged cases
To trust a multiplicity read at one sample of a merged case, one of three things is needed [own proposal]:
1. a proof on the whole case. This is the guard; §2 and §7 give the exact conditions;
2. reading at a sample of every cell, on cells where p is provably delineable, and putting the pattern into the grouping key so that cases never merge different patterns. Whether this is sound depends on the engine's projection and lifting (sign, order or valuation invariance), which I did not check;
3. formulas that carry the identity of each root across the case (§6), plus the equalities of §2.

---

## 2. Exact, checkable conditions

### 2.1 Four facts
- **F1** (gcd degree) [read: arXiv:2303.02780, eq. (2); arXiv:2301.00315, §1] [checked: `t1_theory.py` (i), 700/700 random polynomials of degree 2–7 with built-in multiplicities]. deg gcd(p, p′) = d ⇔ psc₀ = … = psc_{d−1} = 0 and psc_d ≠ 0.
- **F2** (all roots real) [own proposal] [checked: `t1_theory.py` (ii), 700/700; `t2_patterns.py`, every structure of degree ≤ 7]. If p has k distinct real roots, then all n roots are real ⇔ psc₀ = … = psc_{n−k−1} = 0. Proof:
  - p has n − deg gcd distinct complex roots, and k of them are real, so deg gcd ≤ n − k.
  - All roots are real exactly when there are no other distinct roots, i.e. deg gcd = n − k.
  - By F1 that is psc₀ = … = psc_{n−k−1} = 0.
- **F3** (signs when all roots are real) [checked: `t1_theory.py` (iii)–(iv), 700/700]. If all roots are real with l distinct, then D₁, …, D_l > 0 and D_{l+1} = … = D_n = 0. Hence some D_j < 0 implies that some root is not real.
  - This matches the Hermite (Sylvester) matrix of Newton sums: it is semidefinite of rank l [read: Riener, arXiv:1001.4464, Thm. 2.6–2.7, citing Sylvester 1853 and Procesi 1978].
  - Riener writes "positive definite" but means semidefinite when roots repeat.
- **F4** (counting lemma) [own proposal] [checked: `t2_patterns.py`, exhaustive over all pairs of structures with equal k, n ≤ 7: 0 wrong acceptances]. Suppose, on the case C:
  - (L) for each listed root with count mᵢ ≥ 2, its multiplicity is at least mᵢ at every point;
  - (U) either s = n, or psc_d ≠ 0 at every point.

  Then every point of C has exactly the counts mᵢ, and the answer is the same at every point. Proof:
  - If s = n, the lower bounds already add up to n = deg p, so no multiplicity can be larger.
  - If s < n, (L) gives deg gcd ≥ d, and psc_d ≠ 0 gives deg gcd ≤ d (F1).
  - Every unit of multiplicity above 1 adds one to deg gcd, so there is no room for a larger real count or for a multiple non-real root.
- **Necessity of F4.** For n ≤ 4 with k ≥ 1, (L) and (U) are also necessary.
  - With k ≥ 1 and n ≤ 4, every non-real root is simple [checked: `t2_patterns.py`]. So a fixed pattern gives deg gcd = d on C, hence psc_d ≠ 0.
  - From n = 5 on, F4 can refuse a fixed pattern that has a multiple non-real pair (2 such pairs of structures at n = 5, 14 at n = 7) [checked]. F2 still handles those exactly.
- **Parity** [own proposal; trivial]. The real roots counted with multiplicity have the parity of n. So for a quartic with k = 1 the count is 2 or 4, and the lower bound 2 comes free.

### 2.2 Is the psc vanishing pattern a certificate?
- **Yes, for the number of distinct complex roots** (F1). It is exact, it uses polynomials in the e's with no radicals, and it specialises correctly (F3 of §1.3).
- **Yes, for "all roots real" and "not all roots real" given k** (F2). That alone decides every case without solutions, with numbered roots or formulas alike.
- **Not alone for the full pattern.**
  - (3,1) and (2,2) of a quartic both have deg gcd = 2 and k = 2. They are separated one level down: the discriminant of S₂ is 0 for (3,1) and positive for (2,2) [read: arXiv:2303.02780, §3.1, cases 2–3].
  - Which numbered root is the multiple one is not decided at all on a disconnected case (§1.2).
- The nested chain (Yang–Hou–Zeng; arXiv:2303.02780 §3.4) or the non-nested R_δ (arXiv:2412.20332 Thm. 16) give the complete structure, still sorted [read]. For n ≤ 4 they are much heavier than the rules in §7.

### 2.3 Degree ≤ 4: all patterns, grouped by k [checked: `t2_patterns.py`]

| n | k | patterns (s; deg gcd) | what must be shown on the case |
|---|---|---|---|
| 2 | 0 | pair (0; 0) | nothing (no real root; no solution) |
| 2 | 1 | (2) (2; 1) | nothing: parity forces the double root |
| 2 | 2 | (1,1) (2; 0) | nothing |
| 3 | 1 | (1)+pair (1; 0) or (3) (3; 2) | sample (1)+pair: psc₀ ≠ 0 on C, which is rule (a). Sample (3): e₁/3, with p(e₁/3) = p′(e₁/3) = 0 on C |
| 3 | 2 | (2,1) or (1,2) (3; 1) | p′(r) = 0 on C for the formula r of the double root; nothing for the simple root |
| 3 | 3 | (1,1,1) | nothing |
| 4 | 0 | two pairs (0; 0) or a double pair (0; 2) | nothing |
| 4 | 1 | (2)+pair (2; 1) or (4) (4; 3) | sample (2)+pair: psc₁ ≠ 0 on C, which works for a numbered root. Sample (4): e₁/4 with p, p′, p″ zero there |
| 4 | 2 | (1,1)+pair (2; 0), or (3,1), (1,3), (2,2) (4; 2) | sample (1,1)+pair: psc₀ ≠ 0 on C, rule (a). Otherwise: formulas, p′ (and p″ for the triple root) zero on C |
| 4 | 3 | (2,1,1) and its positions (4; 1) | p′(r) = 0 on C for the double root's formula |
| 4 | 4 | (1,1,1,1) | nothing |

For each row with s < n, the condition shown is necessary and sufficient. It is the same set as F2's "never all psc₀ … psc_{n−k−1} zero" for that k: for n = 3, k = 1, a point with psc₀ = 0 has a triple root, hence psc₁ = 0 too [own proposal, from the table]. Cheaper sufficient choices:
- **n = 4, k = 2:** psc₁ ≠ 0 is also enough, because deg gcd is 0 or 2 there. But psc₁ is not necessary: for T⁴ + aT² + b, psc₁ = 8a(a² − 4b) vanishes at a = 0, b < 0, where the pattern is still (1,1)+pair [checked: `t3_examples.py`].
- **n = 3, k = 1:** psc₁ ≠ 0 is enough. But for Bug 1's T³ − a, psc₁ ≡ 0, so only psc₀ = 27a² can serve [checked].
- So the discriminant (psc₀) is the right first try, as in (a).

### 2.4 Is (a) too strong?
- In the code, (a) is asked only when every count is 1 and fewer than n roots are listed, so s < n.
- For n ≤ 4 with k ≥ 1 there is exactly one pattern with s < n for each k (table). So "pattern fixed" and "no solution anywhere on C" are the same set, and (a) is necessary and sufficient [checked: `t2_patterns.py`, `t3_examples.py`].
- **A double complex pair** in degree 4, such as (T² + u)² with u > 0, has k = 0. `pattern_holds` returns true for an empty root list before reaching (a). That is correct: there is no real root anywhere on the case, so there is no solution. Rule (a) would indeed fail there, since psc₀ ≡ 0, but it is never asked [checked: `t3_examples.py`].
- (a) becomes too strong only for n ≥ 5, e.g. (T − v)(T² + 1)². F2 is the exact replacement there [own proposal, checked].
- **One real restriction of today's code** [read: `symmetric.rs`, `root_cases`]. It refuses a numbered root whenever more than one root and fewer than n are listed, even when every count is 1. Then (a) alone is a full proof: with no two roots meeting anywhere on C, the k numbered roots stay simple. So the early refusal can move to after the counts are read, for counts above 1 only [own proposal].

### 2.5 Is (b) sufficient and necessary?
- **Sufficient: yes** [own proposal, proof]. If every listed root rᵢ has exactly multiplicity mᵢ at every point of C, then s is constant. If s = n all roots are real everywhere; if s < n the rest are non-real everywhere. Either way the answer is constant.
- **Necessary: mathematically yes.** A fixed multiplicity m at r is the statement p^(j)(r) = 0 for j < m and p^(m)(r) ≠ 0.
- **But (b) asks for three things that are not needed:**
  1. When s = n, the nonzero tests follow from the degree (F4). These tests are the hardest part: nonzero facts about radical expressions on a case.
  2. Simple roots need no check, so they need not be formulas.
  3. When s < n, the multiplicities do not matter at all; only "never all real" does (F2). Neither formulas nor derivatives are needed, and numbered roots are fine.

---

## 3. How other systems reduce symmetric systems, and list solutions with multiplicities

- **The orbit map.** π(x) = (e₁(x), …, eₙ(x)), and ℂ[X]^{Sₙ} = ℂ[e₁, …, eₙ] [read: Riener, arXiv:1001.4464, §2, Thm. 2.2 and the text before Thm. 2.4].
  - The real points with a real preimage are the coefficient vectors of hyperbolic polynomials (all roots real). This is the set where the Sylvester (Hermite) matrix of Newton sums is semidefinite [read: same, Thm. 2.6–2.7, citing Procesi 1978].
  - Its rank is the number of distinct complex roots, and its signature is the number of distinct real roots [read: same, Thm. 2.6].
  - This is the "real exactly when all roots are real" test of the design, and F2/F3 is its sign form.
- **Decomposition by orbit type** [read: Faugère, Labahn, Safey El Din, Schost, Vu, arXiv:2009.00847, §1 and §2.4, Lemma 2.11; also Labahn, Riener, Safey El Din, Schost, Vu, arXiv:2306.03855, §2.2].
  - An Sₙ-invariant solution set W is split into W_λ, one for each partition λ = (n₁^ℓ₁ … n_r^ℓ_r) of n: ℓᵢ distinct values each repeated nᵢ times. That is exactly a multiplicity pattern.
  - An orbit of type λ is stored compressed, as the elementary symmetric functions of each group of distinct values. It has n!/(n₁!^ℓ₁ ⋯ n_r!^ℓ_r) points.
  - The type of a fibre is found by the square-free factorisation of P = ∏ Pᵢ^{nᵢ} (Lemma 2.11). The open set of a given type is where the Pᵢ are square-free and pairwise coprime.
  - So these systems never read a type at one point and extend it. The type is part of the representation, with its open condition attached.
  - Applied to the step [own proposal]: the number of points listed for a case should equal n!/∏ mᵢ!. That is a cheap consistency check.
- **Colin 1997** (primary and secondary invariants), **Faugère–Rahmany 2009** (SAGBI–Gröbner bases in K[e₁, …, eₙ]) and **Faugère–Svartz 2012** (globally invariant systems, divided differences) [secondary: arXiv:2009.00847, §1, refs. [7], [15], [17]]. None was opened.
- **Timofte's degree principle** [read: arXiv:1001.4464, Thm. 1.1, Remark 1.2, Thm. 1.3].
  - A symmetric polynomial of degree d has a real zero ⇔ it has one with at most d distinct coordinates. The same holds for a system of symmetric polynomials of degree ≤ d.
  - F ≥ 0 on ℝⁿ ⇔ F ≥ 0 on the points with at most max(2, ⌊d/2⌋) distinct coordinates.
  - Riener–Safey El Din extend this to equivariant semi-algebraic sets of degree ≤ 2d < n: such a set is empty or has a point with at most 2d − 1 distinct coordinates [read: arXiv:1806.08121, abstract].
  - These results are about existence (∃ over the block) and positivity. They give no multiplicity certificate. They could only prune which patterns need searching in an ∃ question [own proposal].

---

## 4. Cheaper certificates than (b)

| situation | (b) asks | enough [own proposal; proofs in §2] |
|---|---|---|
| s = n, root of count m ≥ 2 | p^(j)(r) = 0, j < m, and p^(m)(r) ≠ 0 | p^(j)(r) = 0 for j < m only (j = 0 only when r was substituted, e.g. e₁/n) |
| s = n, simple root | p′(r) ≠ 0, and a formula | nothing; may stay numbered |
| s < n (no solution) | formulas and all the derivative tests | one psc: "no point of C has psc₀ = … = psc_{n−k−1} = 0". Prove psc₀ ≠ 0 first, then another psc_j, j < n − k |
| k = 1, numbered root | refuse | count m = deg gcd + 1 for n ≤ 4 (non-real roots simple). So psc₀ … psc_{m−2} ≡ 0 and psc_{m−1} ≠ 0 on C fix it; m = n gives the formula e₁/n |

On the other ideas in the question:
- **gcd(p, p′) of known degree on the case** fixes the number of distinct complex roots (F1). With k it decides existence (F2). It does not fix positions or (3,1) against (2,2) (§2.2).
- **The m-th subresultant, or Yun's square-free decomposition with letters**, is the complete answer. On a stratum where every level's psc pattern is fixed, p = ∏ q_m^m has fixed degrees, with coefficients rational in the letters and denominators nonzero on the stratum [read: arXiv:2303.02780, §3.4, proof of Thm. 9; earlier note `root-classification.md` §2.3 R4]. For n ≤ 4 it costs more than the rules above. Diaz-Toca–González-Vega 2001, the parametric square-free decomposition, was not opened.

---

## 5. Worked examples [checked: `t3_examples.py`]

### 5.1 Vieta: x + y + z = a, xy + yz + zx = b, xyz = c, so p = T³ − aT² + bT − c
- psc₀ = −D₃, with D₃ = a²b² − 4b³ − 4a³c + 18abc − 27c². psc₁ = −2(a² − 3b) = −D₂. psc₂ = 3.
- **B1, D₃ > 0:** k = 3 = n. No check.
- **B2, D₃ < 0:** k = 1, pattern (1)+pair, s = 1. Rule (a): psc₀ = −D₃ ≠ 0 on the case. Passes, and the answer is no solution.
- **B3, D₃ = 0 and D₂ ≠ 0:** k = 2, with r = (ab − 9c)/(2(a² − 3b)) double and s = a − 2r simple.
  - Parametrising a = 2u + v, b = u² + 2uv, c = u²v gives r → u and s → v.
  - p′(r) = −9·D₃/(4(a² − 3b)²) exactly (checked by direct simplification), so the lower bound p′(r) = 0 holds exactly on D₃ = 0. That is the only check needed.
  - (b) also asks p″(r) ≠ 0, which is −(2a³ − 9ab + 27c)/(a² − 3b) = 2(u − v) on B3, and p′(s) ≠ 0, which is (u − v)² on B3. Both follow from k = 2 and are redundant.
- **B4, a² = 3b and a³ = 27c:** triple root a/3 = e₁/3.
  - p(a/3) = −(2a³ − 9ab + 27c)/27, p′(a/3) = −(a² − 3b)/3, and p″(a/3) ≡ 0.
  - The derivative conditions give the radical generators (a² − 3b, a³ − 27c).
  - The psc conditions give (a² − 3b, (a³ − 27c)²), which is not radical. So the derivative form is the better one to prove on a case given by equations.
- **A merged case** such as "one real root" containing both B2 and B4:
  - a sample in B2 gives counts (1), and (a) fails on B4, so the step refuses;
  - a sample in B4 gives e₁/3, and p′(a/3) ≢ 0 on the case, so it refuses too.
  - Both refusals are correct: B4 has the solution x = y = z = a/3, and B2 has none.

### 5.2 Bug 1: x + y + z = 0, xy + yz + zx = 0, xyz = a, so p = T³ − a
- psc₀ = 27a², psc₁ ≡ 0. The pattern is (1)+pair for a ≠ 0 and (3) at a = 0.
- On a case containing a = 0 with the sample at a ≠ 0, (a) fails, so the step refuses.
- psc₁ cannot serve here because it is identically 0. Only the discriminant decides.
- The variant (x + y + z)² = 9, xy + yz + zx = 3, xyz = a, on the branch e₁ = 3:
  - p = (T − 1)³ + 1 − a, psc₀ = 27(a − 1)², psc₁ ≡ 0;
  - the triple root e₁/3 = 1 occurs only at a = 1, where p(1) = 1 − a = 0 and p′(1) = 0.

### 5.3 Degree 4: four unknowns with e₁ = e₃ = 0, e₂ = a, e₄ = b, so p = T⁴ + aT² + b (the review's problem 2)
- psc₀ = 16b(a² − 4b)², psc₁ = 8a(a² − 4b), psc₂ = 8a, psc₃ = 4.
- Every degree-4 pattern occurs.

| stratum | pattern | check needed |
|---|---|---|
| b < 0 | (1,1)+pair | psc₀ ≠ 0, true on b < 0. psc₁ is not usable: it is 0 at a = 0 |
| b = 0, a > 0 | (2)+pair | psc₁ = 8a³ ≠ 0. (b) needs the formula 0 and p″(0) = 2a ≠ 0, which is also fine |
| b = 0, a < 0 | (2,1,1) | p′(0) = 0 only |
| a² = 4b, a < 0 | (2,2), roots ±√(−a/2) | p′(±√(−a/2)) = 0 only |
| a² = 4b, a > 0 | double complex pair | none (k = 0) |
| a = b = 0 | (4) | e₁/4 = 0; p′, p″, p‴ vanish at a = b = 0 |
| b > 0, a < −2√b | (1,1,1,1) | none |
| b > 0, a > −2√b | two pairs | none |

- **The merged case {b = 0, a ≥ 0}:**
  - sampled at a = 1, psc₁ = 0 at a = b = 0, so it refuses;
  - sampled at a = 0, p″(0) = 2a is not 0 on the case, so it refuses.
  - Both are correct: a = 0 has the solution (0, 0, 0, 0), and a > 0 has none.

### 5.4 Double complex pair: p = (T² + u)²
- psc₀ ≡ psc₁ ≡ 0 and psc₂ = 16u.
- For u > 0 there is no real root, and nothing is checked.
- For u < 0 the roots are ±√(−u), each double, with p′(√(−u)) = 0.
- Rule (a) would refuse u > 0 if it were asked, but it is not asked.

---

## 6. The engine's e₁/n, and formulas for the other patterns

### 6.1 Is e₁/n sound? Yes
- **The identity.** If p = (T − r)ⁿ then e₁ = nr, so r = e₁/n. [checked]
- **The certificate.** The working copy of `root_cases` [read: `symmetric.rs`, uncommitted] replaces the numbered root by e₁/n when the sample's counts are [n]. It then calls `pattern_holds`, which proves p^(j)(e₁/n) = 0 on the whole case for j < n and p^(n)(e₁/n) ≠ 0.
  - By Taylor's formula at c = e₁/n, p = Σ_j p^(j)(c)/j!·(T − c)^j. So the case has p = (T − e₁/n)ⁿ at every point.
  - So the unique real root that the one-unknown answer lists is e₁/n everywhere on the case. Replacing it is exact.
- **Two of the checks are automatic.** p^(n−1)(e₁/n) = n!·e₁/n − (n−1)!·e₁ = 0 identically, and p^(n)(e₁/n) = n! [checked]. Only j = 0, …, n−2 need a proof.
- **Equivalent conditions.**
  - For n = 4, the three checks are 3e₁² − 8e₂ = 0, e₁³ − 16e₃ = 0 and e₁⁴ − 256e₄ = 0 [checked].
  - For n = 3, they are e₁² − 3e₂ = 0 and e₁³ − 27e₃ = 0, the radical form of B4 (§5.1).
- **If the case also holds points of another pattern,** the derivative check fails there and the step refuses. That is the intended behaviour.

### 6.2 The other patterns of degree ≤ 4 [read: arXiv:2303.02780, §3.1, cases 1–5; formulas in the e's checked: `t3_examples.py`]
Each formula below is a rational function or a single square root. Each denominator is a principal subresultant coefficient that is nonzero exactly on that stratum.

| pattern | multiple root(s) | other roots |
|---|---|---|
| quadratic (2) | e₁/2 | — |
| cubic (3) | e₁/3 | — |
| cubic (2,1) | r = (e₁e₂ − 9e₃)/(2(e₁² − 3e₂)); denominator = −psc₁ | e₁ − 2r |
| quartic (4) | e₁/4 | — |
| quartic (3,1) | r = (e₁e₂ − 6e₃)/(3e₁² − 8e₂); denominator = −psc₂ | e₁ − 3r |
| quartic (2,2) | (e₁ ± √(3e₁² − 8e₂))/4; 3e₁² − 8e₂ = 4(u − v)² > 0 on the stratum; p = (T² − (e₁/2)T + (e₂ − e₁²/4)/2)² | — |
| quartic (2,1,1) and (2)+pair | r = −s₁,₀/s₁ = (9e₁³e₄ − e₁²e₂e₃ − 32e₁e₂e₄ − 3e₁e₃² + 4e₂²e₃ + 48e₃e₄) / (2(3e₁³e₃ − e₁²e₂² + 6e₁²e₄ − 14e₁e₂e₃ + 4e₂³ − 16e₂e₄ + 18e₃²)) | roots of T² − σT + π, with σ = e₁ − 2r and π = e₂ − 2rσ − r²: (σ ± √(σ² − 4π))/2, real for (2,1,1) and not for (2)+pair |

- **The double root beside two simple ones** (the coordinator's example) is the last row. All three formulas are checked as identities on p = (T − u)²(T² − vT + w).
- **The mean, generalised.** gcd(p, p′) = ∏(T − rᵢ)^{mᵢ−1}, so the sum of its roots is Σ(mᵢ − 1)rᵢ. When exactly one root is multiple, with multiplicity m, r = −s_{m−1,m−2}/((m − 1)·s_{m−1}) [read: arXiv:2303.02780, §3.1; earlier note, R2]. e₁/n is the case m = n.
- **When the formulas stop being rational.** Two roots that share a multiplicity need a square root, and some patterns of degree 6–7 have no such formula [read: arXiv:2303.02780, Thm. 9 and §3.3]. Not needed for n ≤ 4.
- **How to use them soundly** [own proposal]. Treat any of these formulas as a claim and prove it on the case:
  - (i) its denominator is nonzero on C;
  - (ii) p^(j)(r) = 0 on C for 0 ≤ j < m.

  Then with s = n nothing more is needed (F4).
  - The simple roots of (2,1,1) need no proof. By Vieta they are the roots of the cofactor. The one-unknown answer says they are real and distinct from r, since otherwise r would be triple and k would be 2.
  - A formula also fixes which root is the multiple one across a disconnected case. A numbered root cannot do that (§1.2).

---

## 7. Recommended rules for the guard

**Assumption for all rules.** The one-unknown answer for T is right on the whole case C: its listed values are pairwise distinct real roots of p, and they are all of them, at every point of C. The guard is a proof only relative to that. Every "on C" below means proven by the case prover (`Under`) for every point of C.

**R0. No check.** These cases need no check:
- k = 0: no real root, no solution;
- k = n: n distinct roots, all simple;
- n = 2 with k = 1: parity forces the double root.

Why sound: each pattern is forced by k and n (table §2.3).

**R1. Cases without solutions (s < n at the sample, any counts, numbered roots allowed).** Prove that no point of C has all roots real, i.e. that psc₀, …, psc_{n−k−1} never all vanish on C. In practice:
1. try psc₀ ≠ 0 on C (today's rule (a), the discriminant);
2. if that fails, try psc_j ≠ 0 on C for another j < n − k (for a quartic with k = 1, psc₀ ≡ 0 on C, so try psc₁, then psc₂);
3. otherwise refuse.

- Why sound: F2 with the specialisation property; all roots real at a point ⇔ those psc's vanish there.
- Exactness: for n ≤ 4 the first psc that is not identically zero on C is necessary as well as sufficient (§2.3). That is psc₀ in every case except the quartic with k = 1, where it is psc₁. Other choices are only sufficient. This rule replaces (a) and the s < n part of (b), and needs no formula.

**R2. Cases with solutions (s = n at the sample).** For every listed root with count m ≥ 2, it must be a formula r with:
- its denominator, if any, nonzero on C;
- p^(j)(r) = 0 on C for 1 ≤ j ≤ m − 1, and also j = 0 when r was substituted rather than taken from the answer.

No inequality is needed, and simple roots need no check (they may stay numbered).
- Why sound: F4. The lower bounds add up to n = deg p.
- Necessary: yes; these equalities hold wherever the pattern holds.
- This replaces (b) with s = n and drops its nonzero tests.

**R3. Numbered roots with a count above 1.** Replace them by formulas, then apply R2:
- k = 1 with count n: e₁/n (§6.1);
- the cubic (2,1) and the quartic (3,1), (2,2), (2,1,1): §6.2.

If no formula applies or a check fails, refuse.
- Why: on a disconnected case the index of the multiple numbered root can change, even with the psc pattern and k constant (§1.2).

**R4. Refuse everything else.** This covers anything not shown: an unprovable denominator, an unprovable psc, or a pattern outside the tables.

**Small changes to today's code** [own proposal; read against the working copy of `symmetric.rs`]:
1. Move the early refusal of numbered roots so that it applies only to counts above 1. With all counts 1, R1 (= (a)) proves numbered roots too.
2. In `pattern_holds`, skip the nonzero test p^(m)(r) ≠ 0 and the simple-root tests when Σ counts = n.
3. When Σ counts < n, call R1 instead of requiring formulas. This makes the quartic (2)+pair with a numbered root answerable as "no solution".
4. For e₁/n, the tests at j = n−1 and j = n are automatic and may be skipped.
5. Optional consistency check: n!/∏ mᵢ! points listed per case (§3).

**Optional, larger alternative** [own proposal; not verified for this engine]: read the pattern at a sample of every cell and put it into the grouping key, so that cases never merge different patterns. This is sound only if the engine's cells make p delineable. Delineability follows from:
- sign-invariance of all psc_j(p, p′) on connected cells (Collins's theorem, [memory]); or
- valuation-invariance of the Lazard projection (arXiv:1607.00264, Thm. 5.1).

The sign of the discriminant is not enough (§1.2).

---

## 8. Sources I could not open (for the owner to bring)

**Network.**
- export.arxiv.org did not resolve (DNS), so I used arxiv.org/abs, arxiv.org/pdf and arxiv.org/search.
- perso.univ-rennes1.fr, the free copy of Basu–Pollack–Roy, was refused by the proxy (403).
- No other host was tried.

**Sources.**
1. S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*, 2nd ed. I wanted:
   - the theorem that constant degree and constant deg gcd(P, ∂P) on a connected set give continuous root functions with constant multiplicities (Ch. 5);
   - the gcd degree from subresultant coefficients (Ch. 4 and 8);
   - the Hermite rank and signature (Ch. 4 and 9).
2. G. E. Collins, "Quantifier elimination for real closed fields by cylindrical algebraic decomposition", LNCS 33 (1975), for the original delineability theorem and the psc's in the projection.
3. D. Arnon, G. Collins, S. McCallum, "Cylindrical algebraic decomposition I", SIAM J. Comput. 13 (1984).
4. S. McCallum, "An improved projection operation for CAD of three-dimensional space", JSC 5 (1988), and "An improved projection operation for CAD", in Caviness–Johnson (eds.), *Quantifier Elimination and CAD*, Springer 1998. These hold the analytic delineability definition with multiplicities, and Thm. 2 / Thm. 4.
5. S. McCallum, H. Hong, "On using Lazard's projection in CAD construction", JSC 72 (2016).
6. D. Lazard, "An improved projection for CAD", Algebraic Geometry and its Applications, Springer 1994.
7. H. Hong, "An improvement of the projection operator in CAD", ISSAC 1990; C. W. Brown, "Improved projection for CAD of R³" / "Simple CAD construction and its applications", JSC 31/32 (2001).
8. L. Yang, X. Hou, Z. Zeng, "A complete discrimination system for polynomials", Science in China E 39 (1996).
9. L. Yang, "Recent advances on determining the number of real roots of parametric polynomials", JSC 28 (1999).
10. L. Yang, X. Hou, B. Xia, "A complete algorithm for automated discovering of a class of inequality-type theorems", Science in China F 44 (2001).
11. L. González-Vega, H. Lombardi, T. Recio, M.-F. Roy:
    - "Sturm–Habicht sequences, determinants and real roots of univariate polynomials", in Caviness–Johnson 1998;
    - "Spécialisation de la suite de Sturm et sous-résultants" I–II, RAIRO 24 (1990), 28 (1994).
12. S. Liang, D. J. Jeffrey:
    - "Automatic computation of the complete root classification for a parametric polynomial", JSC 44 (2009);
    - AISC 2006, LNCS 4120.
13. S. Liang, D. J. Jeffrey, M. Moreno Maza, "The complete root classification of a parametric polynomial on an interval", ISSAC 2008. This might give the positions of multiple real roots, which sorted structures do not.
14. G. M. Diaz-Toca, L. González-Vega, "Squarefree decomposition of univariate polynomials depending on a parameter", JSC 32 (2001).
15. A. Colin, "Solving a system of algebraic equations with symmetries", JPAA 117–118 (1997).
16. J.-C. Faugère, S. Rahmany, "Solving systems of polynomial equations with symmetries using SAGBI-Gröbner bases", ISSAC 2009.
17. J.-C. Faugère, J. Svartz, "Solving polynomial systems globally invariant under an action of the symmetric group …", ISSAC 2012.
18. V. Timofte, "On the positivity of symmetric polynomial functions. Part I", J. Math. Anal. Appl. 284 (2003).
19. C. Procesi, "Positive symmetric functions", Adv. Math. 29 (1978); C. Procesi, G. Schwarz, "Inequalities defining orbit spaces", Invent. Math. 81 (1985).

---

## 9. Papers opened and scripts

**Opened** (PDF text in `research/mp-<id>/`):
- 1607.00264 (McCallum–Parusiński–Paunescu, Lazard's method);
- 2412.20332 (Qin–Xia–Yang, complete multiplicities);
- 2301.00315 (Hong–Yang, non-nested discriminants);
- 2303.02780 (Caravantes–Diaz-Toca–González-Vega, closed formulas);
- 2009.00847 (Faugère–Labahn–Safey El Din–Schost–Vu, invariant systems by orbit type);
- 2306.03855 (Labahn–Riener–Safey El Din–Schost–Vu, symmetric real root decision);
- 1001.4464 (Riener, degree principle);
- 1806.08121 (Riener–Safey El Din, equivariant sets; abstract only).

Also read from earlier downloads in this scratchpad: 2212.09309 (Nalbach et al., `papers/levelwise.txt`) and 1401.0645 (TTICAD, `dl-1401.0645/`).

**Scripts** (run with `research/venv/bin/python -I`, sympy):
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/mp-scripts/mp_common.py`: Collins subresultants and psc's of (p, p′), Yang's discriminant sequence, exact root structure.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/mp-scripts/t1_theory.py`: F1, F2 and F3 on 700 random polynomials of degree 2–7 (0 failures); specialisation, 60/60.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/mp-scripts/t2_patterns.py`: exhaustive structures for n ≤ 7, covering F4's soundness, its necessity for n ≤ 4, F2, and the degree-≤4 table.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/mp-scripts/t3_examples.py`: Vieta, Bug 1 and its variant, T⁴ + aT² + b, (T² + u)², and the closed formulas in e₁…e₄.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/mp-scripts/t4_connected.py`: the cusp example, where the discriminant sign is not enough and a numbered double root changes index.
