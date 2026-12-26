# Real constants (π, e, ln 2, √2) beside letters in an exact CAD: literature findings

Research only, no repository files changed. Date: 2026-12-25.

Page numbers are PDF pages of the arXiv copies unless stated otherwise.

Markers used throughout:
- **[read: X]**: I read this statement in source X (page, section or theorem given). I did not prove it myself.
- **[secondary: X]**: the primary paper was blocked. The statement comes from paper X, which cites it.
- **[checked]**: I checked it myself, by hand or with the script
  `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/const_scripts/check_constants.py`
  (exact `Fraction` interval arithmetic, cross-checked with Arb ball arithmetic). Its output is in `check_constants.out` in the same folder.
- **[derived]**: my own short deduction from the cited theorems. It is not stated in this form in any source I read.
- **[memory]**: a bibliographic detail I did not see in an opened source.

Downloaded copies (arXiv only) are in
`/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/const_dl/`.

---

## 0. Short answers

1. **One proven-transcendental constant (π, e, ln q, e^π, …)**: no conjecture is needed.
   - A nonzero P ∈ Q[c] (or Q̄[c]) never vanishes at c.
   - Interval refinement always certifies the sign of P(c).
   - For π there is even an a priori precision bound: Waldschmidt's transcendence measure.
   - The "might vanish → stop" branch can only be reached through the work limit.
   - The one exception is a "constant" not proven transcendental (γ, ζ(3), Catalan's G, e+π, πe, π^e, e^e). With such a constant, even a single one can need the stop branch.
2. **Two or more constants**:
   - Termination is unconditional only for families proven algebraically independent:
     - {e^{α₁},…,e^{αₙ}} with αᵢ algebraic and Q-linearly independent (Lindemann–Weierstrass);
     - {π, e^π, Γ(1/4)} and {π, e^{π√3}, Γ(1/3)} (Nesterenko 1996);
     - linear forms in 1, π, ln p₁, ln p₂, … with algebraic coefficients (Baker).
   - π with e, π with ln 2, e with ln 2, and ln 2 with ln 3 are **not** known to be algebraically independent. Even the irrationality of e + π is open.
   - Schanuel's conjecture would give independence of all of these.
   - So for those pairs, "stop with a reason at the work limit" is exactly the honest behaviour.
3. **Zero recognition** (Richardson 1997): a semi-algorithm that is correct whenever it stops and that stops if Schanuel's conjecture holds.
   - Precision-bound conjectures (Richardson's uniformity conjecture, van der Hoeven's witness conjectures) have published counterexamples in their strong forms.
   - Calcium (Johansson) implements True / False / **Unknown** under work limits. This matches the approved design.
4. **"Sample in a box" for c outermost**: correct, under the conditions in §4.
   - c lies in an open sector of the level-1 decomposition, because c is not a root of any nonzero rational polynomial.
   - Every cell over that sector is truth-invariant.
   - So any rational sample in a box that avoids all level-1 roots gives the right truth values.
   - The **descriptions** must keep c symbolic.
   - For two constants, the box must avoid the zero sets of all level-2 polynomials. Termination then depends on algebraic independence.
5. **Worked examples [checked]**:
   - A = πr² → A<0: none; A=0: r=0; A>0: r = ±√(A/π).
   - (π−e)x = a → for every a, x = a/(π−e).
   - Further checks are in §5.

---

## 1. Transcendental first variable: McCallum–Weispfenning and Strzeboński

The four primary papers were **blocked** (ScienceDirect, ACM and ResearchGate returned 403). The statements below come from abstracts, highlights and citing papers. They are marked accordingly.

### 1a. McCallum & Weispfenning, "Deciding polynomial-transcendental problems", JSC 47(1) (2012) 16–31

**Scope.** Prenex sentences over R that combine integral polynomials with one analytic transcendental function trans(x).
- The listed functions are exp, ln and arctan.
- Only the **outermost quantified variable** may occur inside trans.
- A wider class of functions (hyperbolic, Gaussian, …) is transformed into this form.
- The procedure is implemented for exp in REDLOG.

[secondary: abstract as returned by search; Gallego-Hernández & Mansutti, arXiv 2502.02220, §1, p. 14:2]

**Unconditional.** "The proofs rely on Lindemann's theorem but not on Schanuel's conjecture." [secondary: ScienceDirect highlights as quoted by search]
- Gallego-Hernández & Mansutti call it "a non-trivial fragment of R(e^x) that is unconditionally decidable". They note that the function must be "analytic and strongly transcendental (see [MW12, Section 2] for the precise definition)" and that "No complexity bound is known". [read: arXiv 2502.02220, §1, p. 14:2]

**Method.** Cylindrical *analytic* decomposition.
- The base phase isolates the real zeros of f(x, trans(x)), where f is a polynomial in y with coefficients in Z[x] localized at powers of some d(x).
- The isolation uses pseudo-differentiation and Rolle's theorem in the style of Collins–Loos, plus Lindemann's theorem.

[secondary: Chen, Li, Xia, Zhao, Zheng, arXiv 2301.05847, §1, p. 2; Chen Shiping, arXiv 2204.00230, §1, p. 3]

**When a polynomial might vanish at a transcendental point.** It is decided **exactly**, with no numerics and no conjecture.
- [MW12, Theorem 7] (as used by Chen et al.): suppose β is a common root of two coprime polynomials f(x, trans x) and g(x, trans x). Then both β and trans(β) are algebraic. This contradicts Hermite–Lindemann-type transcendence outside a finite exceptional set (for example β = 0 for exp).
- Chen et al. reuse exactly this argument. [read: arXiv 2301.05847, §4, Claim 4.13 and the proof before it, PDF pp. 26–28]
- So vanishing reduces to a gcd/factor test.
- The engine's single-constant case is the special case "algebraic point α, transcendental value trans(α)". Examples: e = exp(1), ln 2 = ln(2), π/4 = arctan(1). [derived]

### 1b. Strzeboński, "Cylindrical decomposition for systems transcendental in the first variable", JSC 46(11) (2011) 1284–1290

- CAD is generalised to systems in p(x, f₁(x),…,f_m(x), y₁,…,yₙ), where the fᵢ are real univariate functions.
- The requirement is a real root isolation procedure for the algebra the fᵢ generate.
- It applies to exp–log and tame elementary functions, and is implemented in a commercial CAS.

[secondary: abstract and highlights as returned by search]

- Conditionality is inherited from the root isolation procedure. For exp-log and tame elementary functions, that procedure is complete only under Schanuel (see 1c). [derived from 1c]

### 1c. Strzeboński, "Real root isolation for exp–log–arctan functions", JSC 47(3) (2012) 282–314; "Real root isolation for tame elementary functions", ISSAC 2009, 341–350 (and the exp–log version, ISSAC 2008, 303–314)

- Chen et al.: "The completeness of these algorithms of Strzeboński relies on Schanuel's conjecture." [read: arXiv 2301.05847, §1, p. 2, lines on refs 3–5]
- Chen Shiping:
  - The exp–log–arctan procedure "employed an algorithm of [Richardson 1997] to determine signs of exp-log-arctan functions at simple roots of other exp-log-arctan functions, and the proof that [it] terminates relies on Schanuel's Conjecture".
  - "it is possible to create problems involving very large or very small numbers which will require such large precision that their solution will be infeasible".
  - The implementation "does not use the zero testing algorithm … a zero testing heuristic is used instead".

  [read: arXiv 2204.00230, §1, p. 3]
- The 2012 paper "treats computation with elementary constants in more detail". If the constant field is not inside the elementary constants, the procedure may fail. [secondary: search summary of the abstract, not verified]
- Chen et al. avoid Schanuel for mixed trigonometric polynomials (one trigonometric function, one variable) by using only Lindemann-type facts. [read: arXiv 2301.05847, §1, p. 3; Lemma 2.2, Theorem 2.3, Remark 4.14]
  - Remark 4.14 is the template for a single constant: "h(rπ+arctan y, y)=0 iff cᵢ(y)=0 for all i. We can therefore decide whether [it] is zero … If it is nonzero, we can further compute its sign by approximating it more accurately."

### 1d. Summary of conditionality

| Setting | Status | Source |
|---|---|---|
| One trans(x) in the first variable (exp, ln, arctan) | unconditional, via Lindemann | MW12 (secondary) |
| Univariate mixed trigonometric polynomials | unconditional | 2301.05847 |
| exp–log(–arctan) and tame elementary root isolation, hence the 2011 CAD | complete only under Schanuel | 2301.05847; 2204.00230 |
| Full first-order theory of (R, exp) | decidable if Schanuel holds | Macintyre–Wilkie 1996 [read: 2502.02220, §1 and Conj. 2.1; Chow, math/9805045, p. 9] |

---

## 2. Exact sign of a polynomial in π, e, ln 2, …

### 2a. Nonzero values are always certifiable

The constants are computable with certified error. A polynomial's interval extension is inclusion-isotone and Lipschitz on bounded boxes, so if P(c) ≠ 0, refining the box eventually gives an enclosure that excludes 0.
- Gallego-Hernández & Mansutti state this for one computable transcendental ξ: "p(ξ) must be different from 0, and one can rely on the fast-convergence sequence … to find n such that |p(ξ)−p(Tₙ)| is guaranteed to be less than |p(Tₙ)|", but "the asymptotic running time of this algorithm cannot be bounded". [read: arXiv 2502.02220, §4.3, p. 14:10]
- Lemma 4.3 gives the precision M needed so that |p(r)−p(r*)| ≤ 2^{−L} when |r−r*| ≤ 2^{−M}: M ≥ L + log(h+1) + 2·deg·log(K+1). [read: same, p. 14:10]
- For a vector of merely *computable* numbers, deciding whether p(α) is >0, <0 or =0 is undecidable in general. The obstruction is exactly the case p(α) = 0. [read: same, §2, p. 14:4]

### 2b. An a priori bound for one constant (transcendence measure)

Gallego-Hernández & Mansutti, Table 1 (taken from Waldschmidt 1978, Fig. 1 and Cor. 4.2). [read: arXiv 2502.02220, §6.2.2, p. 14:48]

For nonzero P ∈ Z[x] of degree d and height h ≥ 16:

- **π**: ln|P(π)| ≥ −240·d·(ln h + d ln d)·(1 + ln d)
- **e^π**: 260·d²(ln h + ln d)(ln ln h + ln d)(1 + ln d)
- **e^η** (η algebraic, so e itself is η = 1): polynomial in d and ln h, with a computable constant c_η
- **ln α** (α algebraic, so ln 2 is α = 2): polynomial bound with a computable constant c_α. Also covered: α^η (η irrational) and ln α / ln β (irrational).

Computed from the π formula [checked: arithmetic only]:

| deg | height | bound | precision |
|---|---|---|---|
| 1 | 16 | \|P(π)\| ≥ e^{−665} | ≈ 2^{−960} |
| 4 | 100 | e^{−23253} | ≈ 2^{−33547} |
| 10 | 10⁶ | e^{−292012} | ≈ 2^{−421284} |

So the single-constant sign test has a computable worst-case precision. That precision is far too pessimistic to use as a work limit, but it proves that "stop" is never forced by the mathematics. [derived]

### 2c. When the value is zero

- If P is the zero polynomial after the known identities have been applied, the value is zero exactly. No intervals are needed.
- If P is nonzero but vanishes at the constants, that is an **algebraic relation** among the constants. It can only be excluded by a transcendence or algebraic independence theorem. [derived]

### 2d. Known transcendence and independence results (exact statements)

- **Hermite (1873)**: e is transcendental. **Lindemann (1882)**: π is transcendental. [the years are from memory; the facts are standard]
- **Hermite–Lindemann**: e^α is transcendental for every algebraic α ≠ 0. Hence ln α is transcendental for algebraic α ∉ {0, 1}, which covers ln 2 and ln(3/2). [read: Waldschmidt, arXiv 0908.4024, §3.1.3, PDF p. 19 (the Schneider–Lang criterion "includes the Hermite–Lindemann Theorem on the transcendence of e^α"); Chen et al. 2301.05847 Lemma 2.2 for rπ]
- **Lindemann–Weierstrass**: if α₁,…,αₙ are algebraic and linearly independent over Q, then e^{α₁},…,e^{αₙ} are algebraically independent over Q. [read: Chow, arXiv math/9805045, p. 4, citing Baker, *Transcendental Number Theory*, Thm 1.4]
  - Example: {e, e^{√2}} is algebraically independent. [read: Barbagallo–Jeronimo–Sabia, arXiv 1905.10882, p. 19]
  - Example: e and e^{1/2} are *not* independent, because (e^{1/2})² = e. Normalise to a base e^{1/N}. [derived]
- **Gelfond–Schneider (1934)**: α^β is transcendental for algebraic α ∉ {0, 1} and algebraic irrational β.
  - Consequences: e^π = (−1)^{−i}, 2^{√2} and ln 2/ln 3 are transcendental. [memory for the statement; consequences derived]
  - Waldschmidt lists ln α/ln β in Table 1 above.
- **Baker (1966)**: if log α₁,…,log αₙ (αᵢ algebraic) are linearly independent over Q, then 1, log α₁,…,log αₙ are linearly independent over **Q̄**. [read: Waldschmidt, arXiv 0908.4024, §3.1.2, PDF p. 17 (pdftotext drops the overline; Baker's theorem is over the algebraic numbers); Chow, p. 5, citing Baker, Thm 2.1]
  - **Consequence [derived]**: take iπ = log(−1) and ln p for primes p; these are Q-linearly independent. Then a₀ + a₁π + Σ b_p ln p ≠ 0 for real algebraic coefficients that are not all zero.
  - So **any polynomial of total degree ≤ 1 in π, ln 2, ln 3, ln 5, …** is certifiably nonzero once logs have been reduced to logs of primes (ln 4 → 2 ln 2, ln 6 → ln 2 + ln 3).
  - Products such as π·ln 2 are **not** covered.
- **Nesterenko (1996)**: for every q with 0 < |q| < 1, trdeg Q(q, P(q), Q(q), R(q)) ≥ 3. Consequences:
  - π, e^π and Γ(1/4) are algebraically independent.
  - π, e^{π√3} and Γ(1/3) are algebraically independent.
  - In particular π and e^π are algebraically independent.

  [read: Waldschmidt, arXiv 0908.4024, §3.1.6, PDF p. 24 and PDF p. 12; arXiv math/0312440, §3.3, PDF pp. 28–29]
- **Chudnovsky (1976)**: transcendence of Γ(1/3) and Γ(1/4). Their algebraic independence from π is [memory], and in any case it is contained in Nesterenko's result. [read: math/0312440, §3.3, PDF p. 29, "G.V. Chudnovsky's results which imply the transcendence of Γ(1/3) and Γ(1/4)"]

**Open problems** (do not assume these):
- **π and e**: "it is an open problem to prove Q(π, e) ≅ Q(X₁, X₂)". [read: Johansson, arXiv 2011.01728, §2.1, p. 3]
- Schanuel implies that e and π are algebraically independent, "which is currently not known. (It is not even known that e + π is transcendental.)" [read: Chow, math/9805045, p. 5]
- "no proof of irrationality has been given so far for … e + π". [read: Waldschmidt, math/0312440, §2.3, PDF p. 18]
- Whether log π is irrational is open. [read: math/0312440, PDF p. 43]
- **π and ln 2; ln 2 and ln 3**: algebraic independence of Q-linearly independent logarithms of algebraic numbers is **Conjecture 3.3** (a special case of Schanuel). [read: math/0312440, §3.1, PDF p. 23]
  - Only Baker's *linear* independence is proven.
  - iπ = log(−1), so π is one of these logarithms. [derived]
- **e and ln 2**: implied by Schanuel (take z₁ = 1, z₂ = ln 2). I found no proof of independence. The argument in 1905.10882, p. 19, works around it, which suggests it is not known. [derived; treat as open]
- **Not proven transcendental at all**: γ, Catalan's G, ζ(3) (irrational only), Γ(1/5), e + π, πe (at least one of these two is transcendental, trivially [derived]), e^{π²}. [read: math/0312440, PDF pp. 18, 24–25, 29]

**Practical rule for the engine [derived]:**
- One constant from {π, e, e^q, ln q, e^π, Γ(1/4), …}: unconditional.
- Several constants: unconditional only if they normalise into one of the families above:
  - e^{αᵢ} with Q-independent algebraic αᵢ;
  - {π, e^π, Γ(1/4)};
  - or only linear forms in {1, π, ln pᵢ} occur.
- Otherwise: refine to the work limit, then stop with a reason.

---

## 3. Zero recognition: Richardson, van der Hoeven, and practice

**Richardson, "How to recognize zero", JSC 24(6) (1997) 627–645** (blocked).
- The procedure takes an elementary number and, "if the procedure terminates, correctly says whether or not the number equals zero". It always terminates if Schanuel's conjecture holds. [read: Chow, math/9805045, pp. 8–9]
- It "always succeeds if Schanuel's conjecture is true and will loop forever when given a counterexample".
- Assuming Schanuel, every relation between elementary numbers comes from log-linear relations, exp-multiplicative relations and the identical vanishing of algebraic functions.
- It "has apparently never been implemented fully".

  [read: Johansson, arXiv 2011.01728, §4.4, p. 13]
- Richardson also showed (personal communication) that a counterexample to Schanuel, if one exists, can be found among elementary numbers. [read: Chow, p. 10]

**Precision-bound conjectures.**
- Richardson's *uniformity conjecture* and van der Hoeven's *witness conjectures* would let numerics alone decide zero: below a size-dependent threshold, the value would be zero.
- The strong forms have counterexamples:
  - D. Richardson & A. Elsonbaty, "Counterexamples to the uniformity conjecture", Comput. Geom. 33 (2006) 58–64;
  - J. van der Hoeven, "Counterexamples to witness conjectures", JSC 41(9) (2006) 959–963, whose technique "extends to all witness conjectures with a polynomial witness function".

  [secondary: search listing and abstract; papers not opened]
- **Consequence for the engine: never conclude "zero" from smallness.** [derived]

**Practical design: Johansson, Calcium (ISSAC 2021; arXiv 2011.01728).**
- Algorithm 1 ("Test if z = 0") returns **True / False / Unknown**:
  - True: z reduces to 0 modulo a *proven* reduction ideal of relations.
  - False: a ball enclosure excludes 0.
  - Otherwise it searches heuristically for new relations, under work limits W_min…W_max with doubling.
  - "If we take W_max = ∞ … termination when z = 0 is conditional on the asymptotic completeness of the methods to find relations".
- Algorithm 2 builds relations:
  - log-linear relations found by LLL and then **certified** (for example ln 4 − 2 ln 2 = 0);
  - exp-multiplicative relations;
  - algebraic minimal polynomials.

  [read: §2.2–2.3, pp. 4–6]

**How this maps to "stop with a reason" [derived]:**
- The engine's "known identities first" step is Calcium's reduction ideal (steps A, C, D).
- Interval narrowing is step (c).
- "Stop with a reason" is "Unknown".
- The reason can name what is missing:
  - (a) work limit reached while the value is provably nonzero (single transcendental constant); or
  - (b) the value could be zero only if the constants satisfy an algebraic relation that is not known to be impossible (for example π and e). Schanuel's conjecture would exclude this, but it is unproven.

---

## 4. "Sample in a box" with c outermost

### 4a. One transcendental constant c (variable order c < letters < unknowns)

**Claim.** It is enough to know the cell of R¹ that contains c. A rational sample in any box that isolates c from all real roots of the level-1 projection polynomials gives correct truth values for every cell above. [derived; the ingredients are cited below]

**Argument and conditions:**
1. **c is in an open sector.**
   - The level-1 projection polynomials lie in Q[c] (or Q̄[c] when algebraic constants are letters).
   - Exactly-zero ones are discarded.
   - Since c is transcendental, none vanishes at c, so c is not a section of the level-1 decomposition. [read: 2301.05847 Lemma 2.2 (for rπ)]
2. **Delineability over the whole sector.**
   - The projection must guarantee that each level-2 polynomial is delineable on the sector, not just at a sample.
   - McCallum's theorem: if f is degree-invariant and not identically zero on a connected submanifold S, and its discriminant is sign-invariant on S, then f is analytic delineable on S.
   - For a square-free g ∈ Q[x, y], g is delineable on any interval that contains no root of LC(g, y)·discrim(g, y).

   [read: 2301.05847, Def. 3.1, Prop. 3.2 (= McCallum 1998, Thm 2), Cor. 3.3, p. 11]
   - On an open interval in R¹, "vanishes identically" only happens for the zero polynomial, so there is no nullification at level 2. [derived]
3. **The box condition.**
   - A rational interval B ∋ c that contains no real root of any level-1 polynomial lies inside the sector.
   - It can be certified in either of two ways:
     - exactly: isolate the roots of each rational level-1 polynomial (Descartes or Sturm), then refine c's enclosure until it is disjoint from them; or
     - by interval evaluation: if P(B) ∌ 0 then P has no root in B.
   - Both certificates exist for a small enough B whenever P(c) ≠ 0, which always holds here. [derived; 2502.02220 §4.3]
   - The same "data valid on a whole neighbourhood box" idea is formalised in Strzeboński's validated-numerics CAD.
     - Root isolation data for f_k at a sample (α₁…α_{k−1}) requires that for *every* βᵢ in the isolating boxes Wᵢ, f_k(β, x_k) has the same number of roots in each disc and no others.
     - That is exactly the condition under which a sample known only by a box can be lifted.

     [read: Strzeboński, arXiv 1704.06856 (ISSAC 2017), Definition 10, item (5), p. 9; it refers to Strzeboński, JSC 41 (2006) 1021–1038 for sample-point construction]
4. **Truth-invariance.**
   - A CAD that is sign-invariant for the input polynomials is truth-invariant for quantified formulas on each cell.
   - The truth value on a cell over the sector can therefore be computed at the rational sample, and it holds on the fibre c = π.
   - The standard CAD fact goes back to Collins 1975 and Arnon–Collins–McCallum 1984 [memory, not opened].
   - The QE view gives the same conclusion: QE treating c as a free variable is an equivalence for all real c, so substituting c := π afterwards is valid. [derived]
5. **Descriptions stay symbolic.**
   - The answer cells must be described with the projection polynomials and indexed roots, keeping c symbolic, and then read at c = π.
   - Example: "a < π", not "a < 3".
   - Never derive closed forms at the sample. A polynomial can factor at c₀ = 4 (x² − 4a) but not at π (x² − πa). [checked: Example 4 below; derived]
6. **Well-orientedness.**
   - Adding c as a variable raises the dimension of every cell over the sector by one.
   - A nullification that was 0-dimensional for a fixed rational c can become a 1-dimensional nullification. That breaks McCallum's well-orientedness hypothesis.
   - Lazard's projection has "no restriction … to well-oriented sets" and is valid. [read: McCallum, Parusiński, Paunescu, arXiv 1607.00264 (JSC 92 (2019) 52–69), Abstract and §1]
   - Collins/Hong projection is also unconditional. [memory]
7. **Partial CAD.** Only the stack over c's sector is needed: partial CAD (Collins–Hong 1991) with c as the outermost free variable. [memory, not opened]

### 4b. Two constants (c₁ = π, c₂ = e outermost)

Steps:
1. Level 1: isolate π from the roots of the level-1 polynomials (in c₁) with an interval I₁.
2. Level 2: find I₂ ∋ e such that every level-2 polynomial P(c₁, c₂) has P(I₁ × I₂) ∌ 0.
3. Then B = I₁ × I₂ lies in one open 2-cell, by this argument [derived]:
   - over I₁ the level-2 polynomials are delineable (their leading coefficients and discriminants are level-1 polynomials, which are nonzero on I₁);
   - B is connected and meets no section;
   - so B lies in one band θ_j(c₁) < c₂ < θ_{j+1}(c₁).
4. Any rational point of B is a valid sample.

What changes compared with one constant [derived]:
- (i) Narrowing terminates iff P(π, e) ≠ 0 for every level-2 P. For a nonzero P ∈ Q[c₁, c₂], P(π, e) = 0 would be an algebraic relation between π and e, which is open (§2d). So termination is conditional, and the work limit with a stop reason is required.
- (ii) For pairs proven independent (π with e^π; e with e^{√2}), termination is unconditional.
- (iii) Leading coefficients in c₂ are polynomials in c₁, which are nonzero at π, so no fibre degenerates at c₁ = π.
- (iv) No general a priori precision bound is available. Measures of algebraic independence exist only for special families (see Nesterenko–Philippon 2001) [memory].
- (v) Identities must be applied *before* the constants become variables:
  - ln 4 → 2 ln 2;
  - e^{1/2} → base e^{1/N};
  - logs → logs of primes plus iπ.

  Otherwise a polynomial that is truly zero can never be ruled out, as Example 3 shows.
- (vi) An algebraic constant (√2) is a letter s with s² − 2 = 0 and s > 0.
  - With one transcendental c it never causes "might vanish": P(π, √2) = P₀(π) + √2·P₁(π) vanishes iff P₀ ≡ P₁ ≡ 0, because π is transcendental over Q(√2). [derived]
  - It can cause *nullification* on the section s = √2, which the CAD must handle (see item 6 in §4a).

---

## 5. Worked examples [checked]

Script: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/const_scripts/check_constants.py`
- Certified enclosures:
  - π: Machin's formula, alternating-series brackets;
  - e: Σ1/k! with tail < 2/(n+1)!;
  - ln 2: Σ1/(k2^k) with tail < 1/((n+1)2ⁿ).
- Interval arithmetic uses exact rationals.
- Arb balls at 200 bits agree.

**1. A = πr², solve for r, letter A** (order c < A < r).
- f = c·r² − A, lc_r = c, disc_r = 4Ac. Level-2 set {c, A}; level-1 set {c}, with its only root at 0.
- π ∈ [3.1406, 3.1833], so c > 0. Any rational sample in (0, ∞) works, for example c₀ = 3.
- Samples A₀ = −1, 0, 1 give: no root; r = 0; r = ±1/√3.
- **Answer:**
  - A < 0: no real r.
  - A = 0: r = 0.
  - A > 0: r = √(A/π) or r = −√(A/π).
- Spot check: π·(√(A/π))² − A simplifies to 0 for A = 2 and A = 1/7.

**2. (π − e)x = a, solve for x, letter a** (order c₁ < c₂ < a < x).
- f = (c₁ − c₂)x − a. Level 2: c₁ − c₂. Level 1: at most c₁, with π > 0.
- Box π ∈ [3.14, 3.15], e ∈ [2.71, 2.72] (both certified) gives c₁ − c₂ ∈ [0.42, 0.44] > 0.
- Sample (157/50, 68/25) inside the box. Samples a = −1, 0, 1 give x = −50/21, 0, 50/21.
- **Answer:** for every real a there is exactly one solution, x = a/(π − e). No case split. Arb: π − e = 0.42331082513…

**3. Identities first: (ln 4 − 2 ln 2)x = a.**
- Without the identity, the interval for ln 4 − 2 ln 2 still contains 0 after 512 series terms (width 1.2·10⁻³⁴). The Arb ball [± 3·10⁻⁶¹] also contains 0. The engine can only stop.
- With ln 4 = 2 ln 2: 0·x = a.
- **Answer:**
  - a = 0: every real x.
  - a ≠ 0: no x.

**4. The condition keeps π: x² = π − a.**
- disc_x = 4(c − a), so a = c is a section over the π-sector. Samples at c₀ = 3 with a = 2, 3, 4 give 2, 1 and 0 roots.
- **Answer:**
  - a < π: x = ±√(π − a).
  - a = π: x = 0.
  - a > π: no x.

**5. A two-constant near miss.** π⁴ + π⁵ − e⁶ = −1.7673451…·10⁻⁵ < 0.
- Certified with 16 series terms. Arb agrees.
- Two constants usually terminate quickly. Only a true algebraic relation, which is unknown and conjectured impossible, would stop the narrowing.

---

## Could not access (please supply if wanted)

1. S. McCallum, V. Weispfenning, "Deciding polynomial-transcendental problems", *J. Symbolic Comput.* 47(1) (2012) 16–31, doi:10.1016/j.jsc.2011.08.004. Needed: §2 (definition of strongly transcendental), Theorem 7, how sample points are handled.
2. A. Strzeboński, "Cylindrical decomposition for systems transcendental in the first variable", *J. Symbolic Comput.* 46(11) (2011) 1284–1290, doi:10.1016/j.jsc.2011.08.009.
3. A. Strzeboński, "Real root isolation for exp–log–arctan functions", *J. Symbolic Comput.* 47(3) (2012) 282–314, doi:10.1016/j.jsc.2011.11.004. Needed: its section on elementary constants.
4. A. Strzeboński, "Real root isolation for tame elementary functions", *Proc. ISSAC 2009*, ACM, 341–350, doi:10.1145/1576702.1576749.
5. A. Strzeboński, "Real root isolation for exp-log functions", *Proc. ISSAC 2008*, 303–314.
6. M. Achatz, S. McCallum, V. Weispfenning, "Deciding polynomial-exponential problems", *Proc. ISSAC 2008*, 215–222.
7. D. Richardson, "How to recognize zero", *J. Symbolic Comput.* 24(6) (1997) 627–645, doi:10.1006/jsco.1997.0157.
8. D. Richardson, "Zero tests for constants in simple scientific computation", *Math. Comput. Sci.* 1(1) (2007) 21–37.
9. D. Richardson, J. Fitch, "The identity problem for elementary functions and constants", *Proc. ISSAC 1994*.
10. Richardson's uniformity-conjecture papers:
    - D. Richardson, "The uniformity conjecture", *CCA 2000*, LNCS 2064 (2001) 253–272 [details from memory];
    - D. Richardson, A. Elsonbaty, "Counterexamples to the uniformity conjecture", *Comput. Geom.* 33 (2006) 58–64.
11. Van der Hoeven's zero-testing papers:
    - J. van der Hoeven, "Zero-testing, witness conjectures and differential diophantine approximation" (preprint, 2001);
    - J. van der Hoeven, "Counterexamples to witness conjectures", *J. Symbolic Comput.* 41(9) (2006) 959–963;
    - J. van der Hoeven, J. Shackell, "Complexity bounds for zero-test algorithms", *J. Symbolic Comput.* 41 (2006) [pages from memory];
    - J. van der Hoeven, "Computations with effective real numbers", *Theoret. Comput. Sci.* 351(1) (2006) 52–60.

    The author's site was refused and HAL is behind a bot check.
12. Yu. V. Nesterenko, "Modular functions and transcendence questions", *Mat. Sb.* 187(9) (1996) 65–96; Engl. transl. *Sb. Math.* 187 (1996) 1319–1348.
13. Yu. V. Nesterenko, P. Philippon (eds.), *Introduction to Algebraic Independence Theory*, LNM 1752, Springer 2001.
14. A. Baker, *Transcendental Number Theory*, Cambridge Univ. Press 1975/1990. Thm 1.4 (Lindemann–Weierstrass) and Thm 2.1 (Baker) are numbered as Chow cites them.
15. M. Waldschmidt, "Transcendence measures for exponentials and logarithms", *J. Austral. Math. Soc.* 25(4) (1978) 445–465. The π measure is quoted only via Gallego-Hernández & Mansutti.
16. A. Strzeboński, "Cylindrical algebraic decomposition using validated numerics", *J. Symbolic Comput.* 41 (2006) 1021–1038.
17. G. E. Collins, J. R. Johnson, W. Krandick, "Interval arithmetic in cylindrical algebraic decomposition", *J. Symbolic Comput.* 34(2) (2002) 145–157.
18. Classical CAD references:
    - D. S. Arnon, G. E. Collins, S. McCallum, "Cylindrical algebraic decomposition I: the basic algorithm", *SIAM J. Comput.* 13(4) (1984) 865–877;
    - G. E. Collins, H. Hong, "Partial cylindrical algebraic decomposition for quantifier elimination", *J. Symbolic Comput.* 12(3) (1991) 299–328.
19. S. McCallum, "An improved projection operation for cylindrical algebraic decomposition", in Caviness & Johnson (eds.), *Quantifier Elimination and CAD*, Springer 1998, 242–268. Theorem 2 was read only via Chen et al.
20. A. Macintyre, A. J. Wilkie, "On the decidability of the real exponential field", in *Kreiseliana*, A K Peters 1996, 441–467.
21. Chen and Xia's ISSAC papers:
    - R. Chen, B. Xia, "Deciding first-order formulas involving univariate mixed trigonometric-polynomials", *ISSAC 2023*;
    - R. Chen, B. Xia, "Reduction of transcendental decision problems over the reals", *ISSAC 2024*.
22. M. Xu, Z.-B. Li, L. Yang, "Quantifier elimination for a class of exponential polynomial formulas", *J. Symbolic Comput.* 68 (2015) 146–168.
23. Weispfenning's linear-transcendental papers:
    - H. Anai, V. Weispfenning, "Deciding linear-trigonometric problems", *ISSAC 2000*, 14–22;
    - V. Weispfenning, "Deciding linear-transcendental problems" (2000).

## Sources opened (arXiv)

- J. Gallego-Hernández, A. Mansutti, "On the existential theory of the reals enriched with integer powers of a computable number", arXiv 2502.02220 (= *LMCS* 22(4) (2026) 14:1–14:54; STACS 2025).
- R. Chen, H. Li, B. Xia, T. Zhao, T. Zheng, "Isolating bounded and unbounded real roots of a mixed trigonometric-polynomial", arXiv 2301.05847 (preprint submitted to *JSC*, 2023).
- M. Waldschmidt, "Open Diophantine problems", arXiv math/0312440 (*Moscow Math. J.* 4 (2004) [memory]).
- M. Waldschmidt, "Auxiliary functions in transcendental number theory", arXiv 0908.4024 (*Ramanujan J.* 2009 [memory]).
- T. Y. Chow, "What is a closed-form number?", arXiv math/9805045 (*Amer. Math. Monthly* 106 (1999) 440–448 [memory]).
- F. Johansson, "Calcium: computing in exact real and complex fields", arXiv 2011.01728 (*ISSAC 2021*).
- S. Chen, "Reachability analysis of linear systems", arXiv 2204.00230.
- M. L. Barbagallo, G. Jeronimo, J. Sabia, "Decision problem for a class of univariate Pfaffian functions", arXiv 1905.10882.
- A. Strzeboński, "CAD adjacency computation using validated numerics", arXiv 1704.06856 (*ISSAC 2017*).
- S. McCallum, A. Parusiński, L. Paunescu, "Validity proof of Lazard's method for CAD construction", arXiv 1607.00264 (*JSC* 92 (2019) 52–69).
