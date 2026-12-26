# Root classification of a parametric univariate polynomial — literature findings

Researcher notes for the exact engine. Date: 2026-12-25.
Tags used below:
- **[checked]**: I verified it myself with exact arithmetic (sympy 1.14, rationals). The scripts are listed in §7.
- **[read]**: I read the statement in the cited paper but did not re-derive it.
- **[not opened]**: the original source was out of reach. The statement comes from a secondary source that cites it.

---

## 0. Short answer for the engine

1. **Cause of the bug.** Stratify the discriminant locus by the *first non-vanishing principal subresultant coefficient*, not just by "disc = 0".
   - On {psc₀ = … = psc_{k−1} = 0, psc_k ≠ 0}, gcd(f, f′) = S_k. Use S_k's coefficients on that stratum.
   - The cubic point a = b = 3 lies on the stratum k = 2 (psc₀ = psc₁ = 0). There gcd = S₂ = f′ = 3(x − 1)², so the root is −a₂/(3a₃) = a/3 = 1.
   - Taking −c₀/c₁ is valid only on k = 1. **[checked]**
2. **Same numbers, three names.** Yang's discriminant sequence D_k, the Sturm–Habicht principal coefficients and Hermite's Hankel minors are the same polynomials up to factors whose sign is known:
   - D_k = a_n · sres_{n−k}(f)
   - D_k = a_n^{2k} · det(Hankel_k of Newton sums)
   - D_k = (−1)^{⌊k/2⌋} · a_n · psc_{n−k} in the plain Collins (Sylvester-matrix) convention.

   So the gcd strata and the real-root counts both come from **one** list of n polynomials in the letters. **[checked]**
3. **General cubic T³ − aT² + bT − c.** No decomposition in (a, b, c, T) is needed. The answer is four sign conditions on D₂ = 2(a² − 3b) and D₃ = disc. **[checked]** (§3.2)

---

## 1. Complete discrimination system (Yang–Hou–Zeng 1996; Yang 1999)

### 1.1 Definitions
These are **[read]** in Qin–Xia–Yang 2024 (arXiv:2412.20332), §6.2, Def. 29, Def. 30 and Thm. 31, and in Han 2012 (arXiv:1207.7255), Def. 4 and Lemma 5. Both cite YHZ96 and Yang99. The originals were **[not opened]**.

- **Discrimination matrix.** For f = a_n xⁿ + … + a₀, write f′ = 0·xⁿ + n a_n x^{n−1} + … + a₁. Discr(f) is the 2n × 2n Sylvester-type matrix with the rows *interleaved*: f, f′, f shifted by one, f′ shifted by one, and so on.
- **Discriminant sequence.** D_k is the leading 2k × 2k principal minor, for k = 1…n. Then D₁ = n·a_n² and D_n = a_n·Res(f, f′) up to sign.
- **Sign list.** [sgn D₁, …, sgn D_n].
- **Revised sign list.** Take every section [σ_i, 0, …, 0, σ_{i+j}] with σ_i ≠ 0, σ_{i+j} ≠ 0 and j − 1 zeros in between. Replace the zeros by σ′_{i+k} = (−1)^{⌊(k+1)/2⌋}·σ_i for k = 1…j−1, which gives the pattern [−σ_i, −σ_i, +σ_i, +σ_i, −σ_i, …]. All other entries stay unchanged; in particular **trailing zeros stay 0**.
- **Theorem** (QXY24 Thm. 31; Han12 Lemma 5; originally YHZ96 and Yang99). Let ν be the number of sign changes in the revised sign list and l the number of its non-zero entries. Then:
  - f has exactly ν pairs of distinct non-real conjugate roots;
  - f has exactly l − 2ν distinct real roots.
- **Consequence.** Because interior zeros are always filled, l = index of the last non-zero D_k = number of distinct complex roots. That is, deg gcd(f, f′) = n − l.

**[checked]** Exact counts agree with the theorem on:
- 600 random polynomials of degree 3–6 with built-in multiplicities and non-real pairs;
- 539 sparse polynomials of degree 3–7 whose sign lists have *interior* zeros (90 distinct sign lists, e.g. (1,−1,0,0,1,1) → (1,−1,1,1,1,1)).

There were 0 mismatches.

### 1.2 Multiplicity pattern: the multiple-factor sequence
The signs of D_k alone **do not** fix the multiplicities.
- **[checked]** (x−1)³(x+1) and (x−1)²(x+1)² both have the sign list [1, 1, 0, 0].
- YHZ's remedy (**[read]** as restated in QXY24 §7.1, Notation 33, eq. (12) and Remark 32):
  - G̃₀ = f, G̃_i = gcd(G̃_{i−1}, G̃′_{i−1}). Each G̃_i is the subresultant of (G̃_{i−1}, G̃′_{i−1}) of index n_i − l_i, where l_i is read from G̃_{i−1}'s own discriminant sequence.
  - G̃_i has exactly one root for every root of f of multiplicity > i, with multiplicity reduced by i.
  - So (#distinct real roots of G̃_{i−1}) − (#distinct real roots of G̃_i) = number of real roots of f of multiplicity exactly i. The same holds for non-real pairs.
  - The condition for a pattern is the conjunction over i of the YHZ conditions for each G̃_i (eq. (12)).

**[checked]** This recipe reproduced the exact real and non-real multiplicity patterns of 300 random polynomials of degree 3–7, with 0 mismatches.

**Cost and size [read]** (QXY24 §7.2):
- YHZ needs T(n) = ¾·2ⁿ − 1 polynomials, and their degrees grow at least like 3^{⌊n/2⌋} (Prop. 35) because the determinants are nested.
- The non-nested alternative uses incremental gcds G_i = gcd(P, P′, …, P^{(i)}) = R_{(μ̄₁,…,μ̄_i)}(P, P′, …, P^{(i)}) (Thm. 16, with Lemma 39: G_i ∼ G̃_i). Its maximum degree is n(n−1) (Prop. 36), which is smaller for n ≥ 8 (Prop. 37).
- Hong–Yang give non-nested conditions for the *complex* multiplicity structure: mult(P) = μ ⇔ μ̄ = lex-max{λ : R_λ ≠ 0} (QXY24 Thm. 28, citing Hong–Yang, Sci. China Math. 67 (2024); arXiv:2301.00315). See also Hong–Yang JSC 104 (2021), arXiv:2001.02388, Thm. 6.

---

## 2. The same results through subresultants and Sturm–Habicht sequences

### 2.1 gcd from subresultants (Sylvester's theorem)
- **[read]** Hong–Yang arXiv:2401.00408, §3.2, Thm. 14 ("Sylvester's theorem", citing Sylvester 1853): deg gcd(F₀, F₁) = i ⇔ r_{d₀} = … = r_{d₀−i+1} = 0 and r_{d₀−i} ≠ 0. In that case gcd = R_{d₀−i}. Their indexing is reversed; Remark 13 converts it to the classical indexing.
- **[read]** Caravantes, Diaz-Toca, González-Vega, arXiv:2303.02780 (2023), §2, eqs. (2) and (3): Sres_i(P, Q) = gcd(P, Q) ⇔ sres₀ = … = sres_{i−1} = 0 and sres_i ≠ 0. They cite BPR and González-Vega–Lombardi–Recio–Roy 1990/1994/1998.
- **[read]** *Specialisation* (same paper, p. 6): the subresultant sequence can be computed with the letters left symbolic. "The result is always good after specialisation" as long as the degree of f does not drop. Euclidean (Sturm) remainders have no such property.
  - So: for a letter-dependent leading coefficient, add a_n ≠ 0 to every case and treat a_n = 0 as a separate, lower-degree problem.
- **Engine statement confirmed.** On {psc₀ = … = psc_{k−1} = 0, psc_k ≠ 0}, gcd(f, f′) = S_k(f, f′), with exactly degree k (the x^k coefficient is psc_k ≠ 0). Here S_{n−1} := f′ and psc_{n−1} = n·a_n.
  - **[checked]** 600/600 random cases, using Collins (Sylvester-matrix) subresultants.
- **[checked]** Relation to §1:
  - D_k = a_n · sres_{n−k}(f), with sres in the signed convention of Caravantes et al. Def. 3 and 4 (ratio exactly 1, degrees 3–6).
  - D_k = (−1)^{⌊k/2⌋}·a_n·psc_{n−k} in the unsigned Collins convention.
  - Therefore "psc₀ = … = psc_{k−1} = 0, psc_k ≠ 0" is the same as "D_n = … = D_{n−k+1} = 0, D_{n−k} ≠ 0".

### 2.2 Counting real roots with Sturm–Habicht coefficients (rule for zeros)
**[read]** Caravantes et al. 2023, Def. 5, Def. 6 and Thm. 7, citing GLRR 1990/1994 and GLRR 1998.

- Take I = {sres_n = a_n, sres_{n−1} = n·a_n, sres_{n−2}, …, sres₀}. Split it into maximal blocks of non-zero entries separated by runs of k_s zeros.
- Define C(I) = Σ_blocks (permanences − variations) + Σ_gaps ε_s, where:
  - ε_s = 0 if k_s is odd;
  - ε_s = (−1)^{k_s/2}·sign(first entry after the gap / last entry before it) if k_s is even.
- **Thm. 7:** C(I) = number of distinct real roots of f.

**[checked]** Same 600 + 539 test polynomials: C(I) equals the exact count with 0 mismatches. YHZ's revised sign list and C(·) are two bookkeeping rules on the same numbers.

**[checked]** D_k = a_n^{2k}·det[N_{i+j}]_{0≤i,j<k}, where N_m are the Newton power sums. So these are also the leading principal minors of Hermite's quadratic form (signature = #distinct real roots, rank = #distinct complex roots). That classical statement is in BPR Ch. 4, **[not opened]**.

### 2.3 Writing the repeated roots exactly on each stratum
These rules are **[read]** in Caravantes et al. §3 and Thm. 9, and **[checked]** algebraically and on the examples in §3.

Notation: S_k = s_k x^k + s_{k,k−1} x^{k−1} + … + s_{k,0} (Caravantes Notation 8), and s_k = psc_k.

- **R1. gcd of degree 1** (one double root, all others simple). This is the stratum D_n = 0, D_{n−1} ≠ 0:
  - β = −s_{1,0}/s₁ = −c₀/c₁.
  - Examples: Caravantes §3.1 case 5 (quartic) and §3.2 case 4 (quintic).
- **R2. One root of multiplicity k+1, all others simple** (gcd = S_k = s_k(x − β)^k):
  - β = −s_{k,k−1}/(k·s_k).
  - S_k is a perfect k-th power exactly when the subresultants of (S_k, S_k′) of index 0…k−2 vanish (nested), or by the Hong–Yang non-nested condition.
  - Example: Caravantes §3.2 case 2(a), β = −s_{3,2}/(3s₃).
- **R3. f a perfect n-th power** (all psc₀…psc_{n−2} = 0): gcd = S_{n−1} = f′ = n a_n (x − β)^{n−1}, so β = −a_{n−1}/(n·a_n).
  - Caravantes §3.1 case 1: β = −s_{3,2}/(3s₃) = −a₃/(4a₄).
  - §3.2 case 1: β = −a₄/(5a₅).
- **R4. General rule** (square-free decomposition on a stratum). Fix a stratum, meaning a fixed pattern of which subresultant coefficients vanish at every level.
  - Set τ₀ = f and τ_i = gcd(τ_{i−1}, τ′_{i−1}). Each τ_i is the subresultant of (τ_{i−1}, τ′_{i−1}) selected by its first non-vanishing psc; equivalently it is the non-nested G_i of QXY24 Thm. 16.
  - Then q_m := τ_{m−1}·τ_{m+1}/τ_m² = ∏(x − ρ) over the roots ρ of multiplicity **exactly** m. The square-free part is f/τ₁ = ∏_m q_m.
  - All divisions are exact on the stratum. Their coefficients lie in ℚ(letters), and the denominators are products of psc's that are non-zero on the stratum (use pseudo-division).
  - A distinct root is a rational function of the letters on the stratum whenever its q_m is linear: ρ = −q_m(0)/lc(q_m). Caravantes Thm. 9(1): every multiple root is rational in the coefficients if the multiplicities of the multiple roots (real and non-real together) are pairwise distinct.
  - Thm. 9(2): if a multiplicity is shared by exactly two real roots and by no non-real root, one square root of a polynomial known to be positive is needed.
  - Simple roots come from q₁ = τ₀τ₂/τ₁², which is linear in the cubic case. For a cubic, Vieta's formula is shorter: simple root = −a_{n−1}/a_n − 2β.
  - §3.3 lists the first failures of the rational form in degrees 6 and 7, e.g. (T−γ₁)²(T−γ₂)²(T−γ₃)².

---

## 3. Worked answers
All **[checked]** with exact rationals, using the scripts in §7.

### 3.1 (a) f = x³ − a x² + b x − 1 (letters a, b)

**Discriminant sequence:**
- D₁ = 3
- D₂ = 2(a² − 3b)
- D₃ = a²b² − 4b³ − 4a³ + 18ab − 27 = disc f

The user's curve 4a³ − a²b² + 4b³ − 18ab + 27 is −D₃. Because f is monic, D₂ = sres₁ and D₃ = sres₀ exactly.

**Subresultants (Collins convention):**
- S₂ = f′ = 3x² − 2ax + b
- S₁ = (−2a² + 6b)·x + (ab − 9)

This is the engine's c₁ = 2a² − 6b with the opposite overall sign; the ratio is the same.

| case | sign conditions (letters only) | distinct real roots | pattern | exact roots |
|---|---|---|---|---|
| A1 | D₃ > 0 (this forces D₂ > 0) | 3 | (1,1,1) | — (casus irreducibilis, not rational) |
| A2 | D₃ < 0 (any sign of D₂) | 1 | (1) + one non-real pair | — |
| A3 | D₃ = 0 ∧ D₂ ≠ 0 (⇔ D₃ = 0 ∧ D₂ > 0) | 2 | (2,1) | double r = (ab − 9)/(2(a² − 3b)); simple s = a − 2r = (a³ − 4ab + 9)/(a² − 3b) |
| A4 | D₃ = 0 ∧ D₂ = 0 ⇔ a² − 3b = 0 ∧ a − 3 = 0, i.e. (a,b) = (3,3) | 1 | (3) | triple root a/3 = 1 (= −a₂/(3a₃)) |

Checks:
- **Parametrisation.** Put a = 2r + 1/r², b = r² + 2/r, so that f = (x − r)²(x − 1/r²).
  - D₃ ≡ 0 and D₂ = 2(r − 1)²(r² + r + 1)²/r⁴.
  - The formula for r returns r and the formula for s returns 1/r², as identities in ℚ(r).
- **Triple point.** On b = a²/3, D₃ = −(a − 3)²(a² + 3a + 9)²/27. So the real solutions of D₂ = D₃ = 0 are only (3, 3); the other two solutions are complex, a = 3ω.
  - At (3, 3): S₁ ≡ 0 (both c₁ and c₀ vanish), S₂ = 3(x − 1)² and f = (x − 1)³.
- **Combinations that cannot occur.** D₃ > 0 ∧ D₂ ≤ 0 and D₃ = 0 ∧ D₂ < 0. Proof: if all roots are real, a² − 3b = ½Σ_{i<j}(r_i − r_j)² ≥ 0 (identity checked). If D₃ = 0, the double root of a real cubic is real, so all roots are real.
  - The YHZ rule gives the same verdict: [1,−1,1] would mean 3 − 4 < 0 real roots, and [1,−1,0] would mean no real root for an odd degree.
- **Every case occurs:**
  - A1: a = b = 7/2 (roots 1/2, 1, 2).
  - A2: a = b = 0.
  - A3: r = 2, i.e. a = 17/4, b = 5.
  - A4: (3, 3).

### 3.2 (b) f = T³ − aT² + bT − c (letters a, b, c)

**Discriminant sequence:**
- D₁ = 3
- D₂ = 2(a² − 3b)
- D₃ = a²b² − 4b³ − 4a³c + 18abc − 27c²

**Subresultants:**
- S₂ = 3T² − 2aT + b
- S₁ = (−2a² + 6b)T + (ab − 9c)

| case | sign conditions | distinct real roots | pattern | exact roots |
|---|---|---|---|---|
| B1 | D₃ > 0 (forces D₂ > 0) | 3 | (1,1,1) | — |
| B2 | D₃ < 0 | 1 | (1) + one non-real pair | — |
| B3 | D₃ = 0 ∧ D₂ ≠ 0 (⇔ D₃ = 0 ∧ D₂ > 0) | 2 | (2,1) | double r = (ab − 9c)/(2(a² − 3b)); simple s = (a³ − 4ab + 9c)/(a² − 3b) |
| B4 | D₃ = 0 ∧ D₂ = 0 ⇔ a² − 3b = 0 ∧ a³ − 27c = 0 | 1 | (3) | triple root a/3 |

Checks:
- **Parametrisation.** Put a = 2r + s, b = r² + 2rs, c = r²s.
  - D₃ ≡ 0 and D₂ = 2(r − s)².
  - The formulas return r and s identically.
- **Triple locus.** On D₂ = 0, D₃ = −(a³ − 27c)²/27.
  - The Gröbner basis of (D₂, D₃) is {a² − 3b, (a³ − 27c)²}. The ideal is **not radical**, so the engine should state B4 with the radical generators a² − 3b = 0, a³ − 27c = 0.
  - B4 is the twisted cubic (3t, 3t², t³). There S₁ ≡ 0 and S₂ = 3(T − t)².
- **Order of the roots on B3.** (s − r)·2(a² − 3b) = 2a³ − 9ab + 27c, and a² − 3b > 0 on B3. Hence s > r ⇔ 2a³ − 9ab + 27c > 0, and s < r ⇔ 2a³ − 9ab + 27c < 0.
  - **Caution:** Gonzalez–Weinberg (arXiv:1511.07489v2, §2.2, "Real Root Configurations") state this test with the **opposite sign** in their convention x³ + px² + qx + r, i.e. "single > double iff 27r − 9pq + 2p³ > 0".
  - Counter-example: x²(x − 1) has p = −1, q = r = 0, so 27r − 9pq + 2p³ = −2 < 0, yet the single root 1 is larger than the double root 0.
  - Their y-shift result loses a minus sign: the single root in y is −(27r − 9pq + 2p³)/(2(p² − 3q)). The extracted text might have dropped a minus, but their summary table has the same sign.
  - Their other results (D > 0, D < 0, D = 0 ∧ p² − 3q ≠ 0, D = 0 ∧ p² − 3q = 0, and double root (9r − pq)/(2(p² − 3q))) agree with B1–B4.
- **Point check.** I tested the table at 630 rational points: 400 generic, 200 on the discriminant surface and 30 on the triple curve. At each point I checked the case, the exact roots (f − (x − r)²(x − s) ≡ 0), D₂ > 0 where it is forced, and the order sign. There were 0 mismatches.

So for the three-letter cubic, the real-root count needs only the signs of D₂ and D₃. No cylindrical decomposition in (a, b, c, T) is needed, and none is needed in (a, b, c) either: the table is the quantifier-free answer.

---

## 4. Literature that avoids a full decomposition (question 4)

1. **Complete discrimination system** (YHZ96 and Yang99 **[not opened]**; algorithm **[read]** via QXY24 §§6–7).
   - Method:
     - compute D₁…D_n, which is one subresultant chain;
     - list the sign lists in {−1, 0, 1}^{n−1} (D₁ = n·a_n² > 0);
     - map each list to (#real, #pairs) by the revised-sign-list theorem;
     - group the lists by outcome;
     - for multiplicities, repeat on the multiple-factor sequence, or use the non-nested R_δ of QXY24 Algorithm 1.
   - Cost:
     - n polynomials, D_k of degree 2k in the coefficients, so degree ≤ 2k·deg_letters(f) in the letters;
     - computable with O(n²) ring operations by a subresultant algorithm;
     - the number of sign lists is exponential in n but independent of the number of letters;
     - a full multiplicity classification needs ¾·2ⁿ − 1 polynomials (YHZ, nested) or polynomials of degree ≤ n(n−1) (QXY, non-nested).
   - What it does not decide: whether a sign list is *realizable* by real letter values. Some lists are excluded by the theorem itself (negative count, wrong parity). Others need a test in letter space.
   - Liang–Jeffrey (JSC 2009, **[not opened]**; search snippet only) work directly with sign lists and add a test for non-realizable conditions.
2. **Sturm–Habicht / González-Vega line** (GLRR 1990/1994/1998, González-Vega's combinatorial QE algorithm 1998; **[not opened]**, statements **[read]** via Caravantes et al.). Same polynomials, with the C(·) count instead of the revised sign list. The determinantal definition is what gives the clean specialisation property.
3. **Real solution classification for semi-algebraic systems** (Yang–Xia, A3L 2005; Yang–Hou–Xia, Sci. China F 44 (2001); Xia, DISCOVERER 2007; all **[not opened]**). Method **[read]** in Li–Wang, arXiv:1308.5029, §3.1–3.3:
   - (B1) triangularise and reduce to a univariate P(u, x) with inequalities Q_i;
   - (B3) form the **border polynomial** BP = lc(P)·discr(P)·∏res(P, Q_i). The number of real solutions is constant on each connected component of BP ≠ 0 (Thm. 3.3). Pick one sample point per component by partial CAD **in parameter space only**;
   - (B4) count real roots at each sample;
   - (B5) recurse on BP = 0 by adding that equation.

   The regions are then described by sign conditions on polynomials from the "generalized discriminant list". For a single polynomial without inequalities this is the discriminant sequence, and BP = a_n·disc.
   - Cost: dominated by the CAD of the t-dimensional letter space for the factors of BP, which is doubly exponential in t in the worst case. The unknown x is never decomposed.
4. **Regular semi-algebraic systems / RRC with border and fingerprint polynomial sets** (Chen–Davenport–May–Moreno Maza–Xia–Xiao, ISSAC 2010, arXiv:1002.4784 **[read]**, abstract and §§1–4). The "lazy" decomposition is singly exponential in the number of variables under assumptions. The comprehensive triangular decomposition and Liang–Jeffrey–Moreno Maza (ISSAC 2008, roots on an interval) were **[not opened]**.
5. **Discriminant varieties** (Lazard–Rouillier JSC 2007 **[not opened]**; Moroz, arXiv:cs/0606031 **[read]**, abstract and Thm. 3). The minimal discriminant variety has degree ≤ (n + r)d^{n+1}, and it is computed in σ^{O(1)}·D^{O(n+s)} bit operations. For one polynomial it is {a_n = 0} ∪ {disc = 0}.
6. **Parametric Hermite matrices** (Gaillard–Safey El Din, ISSAC 2024, arXiv:2402.07782 **[read]**, §1, Thm. 1.1). This is the first singly exponential real root classification for parameter-dependent systems with inequalities; the output polynomials have degree ≤ (2sd + n(d − 1))dⁿ. It notes that CAD-based approaches are doubly exponential in the number of parameters.
   - For one unknown and no inequalities, the Hermite matrix is the Hankel matrix of Newton sums. Its leading minors are a_n^{−2k}·D_k **[checked]**, so this reduces to the YHZ / Sturm–Habicht polynomials.

**Recommendation.** For one equation in x with coefficients in the letters, compute the subresultant chain of (f, f′) once. It supplies:
- the gcd strata and the exact multiple-root formulas (§2.3);
- the real-root count, from the signs of the same psc's (§1–2.2);
- the multiplicity pattern, from the same construction applied to S_k on each boundary stratum.

Only optional work, such as pruning empty sign combinations or simplifying (taking the radical as in B4), touches letter space. It never needs a decomposition that includes x.

---

## 5. Checked vs read (summary)
- **[checked]** with my own scripts:
  - the YHZ revised-sign-list rule;
  - the Sturm–Habicht C(·) rule;
  - gcd = S_k on {psc₀..psc_{k−1} = 0, psc_k ≠ 0};
  - D_k = a_n·sres_{n−k} = (−1)^{⌊k/2⌋}·a_n·psc_{n−k} (Collins) = a_n^{2k}·Hankel_k;
  - the multiple-factor-sequence recipe;
  - that sign lists cannot separate the patterns (3,1) and (2,2);
  - every formula and condition in §3, and the root-order test;
  - the sign error in Gonzalez–Weinberg.
- **[read]** only:
  - the proofs of all the theorems;
  - Caravantes et al. Thm. 9 and their degree-6/7 exceptions;
  - QXY24 Thm. 16 and 28, the counts T_YHZ(n) and the degree bounds;
  - the specialisation statement;
  - all the complexity statements in §4.

## 6. Could not access
The original sources behind the restated theorems are listed first; please supply them so the citations can be confirmed at source.
- L. Yang, X. Hou, Z. Zeng, "A complete discrimination system for polynomials", Science in China (Ser. E) 39(6):628–646, 1996.
- L. Yang, "Recent advances on determining the number of real roots of parametric polynomials", J. Symbolic Computation 28:225–242, 1999 (doi 10.1006/jsco.1998.0274). ScienceDirect refused automated access.
- S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*, 2nd ed., Springer 2006. The free online version sits on a host that is not allowed. I wanted the exact numbering of the results on subresultant coefficients and gcd degree (Ch. 4 §4.2), signed subresultants and the structure theorem (Ch. 8 §8.3), Hermite and Hankel root counting (Ch. 4 and Ch. 9), and the permanences-minus-variations zero rule. None of it was opened.
- L. González-Vega, H. Lombardi, T. Recio, M.-F. Roy, "Sturm–Habicht sequences, determinants and real roots of univariate polynomials", in *Quantifier Elimination and Cylindrical Algebraic Decomposition* (Caviness, Johnson eds.), Springer 1998, pp. 300–316.
- Same authors, "Spécialisation de la suite de Sturm et sous-résultants" I and II, RAIRO Inform. Théor. Appl. 24 (1990) 561–588 and 28 (1994) 1–24.
- L. González-Vega, "A combinatorial algorithm solving some quantifier elimination problems", same 1998 Springer volume.
- S. Liang, D. J. Jeffrey, "Automatic computation of the complete root classification for a parametric polynomial", J. Symbolic Computation 44 (2009) 1487–1501 (doi 10.1016/j.jsc.2009.05.003).
- S. Liang, D. J. Jeffrey, "An algorithm for computing the complete root classification of a parametric polynomial", AISC 2006, LNCS 4120, pp. 116–130.
- S. Liang, D. J. Jeffrey, M. Moreno Maza, "The complete root classification of a parametric polynomial on an interval", ISSAC 2008, pp. 189–196.
- S. Liang, J. Zhang, "A complete discrimination system for polynomials with complex coefficients and its automatic generation", Science in China E 42 (1999) 113–128.
- L. Yang, B. Xia, "Real solution classifications of parametric semi-algebraic systems", Proc. A3L 2005, pp. 281–289.
- L. Yang, X. Hou, B. Xia, "A complete algorithm for automated discovering of a class of inequality-type theorems", Science in China F 44 (2001) 33–49.
- B. Xia, "DISCOVERER: a tool for solving semi-algebraic systems", ACM Commun. Comput. Algebra 41(3), 2007.
- L. Yang, B. Xia, "Automated deduction in real geometry", in *Geometric Computation* (World Scientific, 2004).
- D. Lazard, F. Rouillier, "Solving parametric polynomial systems", J. Symbolic Computation 42 (2007) 636–667; INRIA RR-5322, inria-00070678. The HAL copy redirected to a host that is not allowed.
- C. Chen, O. Golubitsky, F. Lemaire, M. Moreno Maza, W. Pan, "Comprehensive triangular decomposition", CASC 2007.
- G. M. Diaz-Toca, L. González-Vega, "Squarefree decomposition of univariate polynomials depending on a parameter", J. Symbolic Computation 32 (2001) 191–209. Relevant to R4.

## 7. Papers opened and scripts
Opened (arXiv): 2412.20332 (Qin–Xia–Yang 2024), 2303.02780 (Caravantes–Diaz-Toca–González-Vega 2023), 2401.00408 and 2001.02388 (Hong–Yang), 1207.7255 (Han 2012), 1511.07489 (Gonzalez–Weinberg 2018), 1308.5029 (Li–Wang 2013), 1002.4784 (Chen et al. 2010), 2402.07782 (Gaillard–Safey El Din 2024), cs/0606031 (Moroz 2006), and, for background only, 2108.02009, 2301.00315, math/0610395 and 1710.04796.

Scripts, run with the scratch virtual environment's Python and sympy 1.14:
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/rootclass.py`: discrimination matrix, revised sign list, Collins and signed subresultants, C(·).
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/test_counts.py`: 600 random checks of both counting rules and of gcd = S_k; the D_k/psc ratios.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/test_interior2.py`: 539 cases with interior zeros.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/test_mfs.py`: the multiple-factor-sequence patterns, the 630-point cubic table and the Gonzalez–Weinberg counter-example.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/scripts/cubics.py`: symbolic derivation for (a) and (b).
