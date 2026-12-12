# Factoring polynomials in several variables over ℚ with Lecerf's method and Wang's EEZ — handoff for review (W2c)

Date: 2026-12-11. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository.
- **Revised the same day after we read the twelve papers marked ✓ in §11.** §6 now states what those papers settle, with the theorem or algorithm each step rests on. §9 asks only what they leave open. The unmarked references in §11 were not available to us; please say if any of them changes an answer.
- **We ask for suggestions, risks and better alternatives** where they are relevant (§9). Please give real, checked citations, and say plainly when you are not sure.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters.
- **Its exact engine is in Rust** (`crates/rezanova-equation`). It runs compiled to WebAssembly in a Web Worker on web and desktop, and natively in tests. Its big integers are our own crate (`rezanova-bigint`): 64-bit digits natively, 32-bit digits in WebAssembly.
- **Phase 2** of the roadmap adds the machinery the solver lacks, in waves W1–W6. **W2 is "the algebra and CAD speed spine",** in five gates:
  1. W2a, the factoring base (merged, §2);
  2. W2b, number fields (merged, §2);
  3. **W2c, several variables (this handoff);**
  4. W2d, multi-modular F4 with the Gröbner walk;
  5. W2e, CAD speed.

**Every answer is graded on a ladder,** strongest first:
1. an exact answer, verified;
2. a proof of impossibility;
3. an exact representation (a root of a polynomial, `RootOf`);
4. a certified numeric answer;
5. a typed refusal, or a stop on the work budget;
6. anything wrong, always a failure.

**Ground rules (decided by the project owner; please design within them):**
1. **Exact only.** Which algorithm runs may change speed, never a result.
2. **Deterministic and identical everywhere:** the same output and the same work count, natively and in WebAssembly, with 64-bit and 32-bit digits. No hardware floating point may influence a result. Fixed seeds only.
3. **Our own code only.** No outside crates or libraries, not even in tests. Other systems (PARI/GP, Giac, SymPy, Maxima) are run as separate programs for cross-checks and never decide anything.
4. **A deterministic work budget, not time.** Every step charges a context (`Ctx`). The page's budget is 2·10¹⁰ units. A run that exhausts it ends with a typed "stopped", never a partial or guessed answer.
5. **No heuristic decides an answer.** Heuristics may choose only speed. Every result is proven or checked exactly.
6. **Time is measured and published, never a grade or a limit.**

## 2. What W2a and W2b built (merged 2026-12-11)

In `crates/rezanova-equation/src/core/algebra/`:
- **Factoring in one variable over ℤ (W2a):**
  - `factor_q`: Zassenhaus up to R = 18 modular factors at the usual primes, and above that van Hoeij's recombination after Hart–van Hoeij–Novocin (ISSAC 2011), with ten primes and Musser's degree sets;
  - an exact integral LLL (Cohen 2.6.7, δ = 0.99) and L² on a float of our own, and a certified cut;
  - `hensel_lift_exponent(ctx, f, factors, p, a)`, which lifts modular factors over ℤ/p^aℤ to exactly p^a;
  - a factorization cache for one run.
- **Factoring over number fields (W2b):**
  - Trager's norm method, and Belabas's relative van Hoeij with BHKS's coefficients of the logarithmic derivative (the default);
  - a primitive element for several algebraic coefficients, built as a tower.

  W2b's mutations showed that the multiplier M′(θ′) on the CLDs, which a reviewer proposed, is needed for correct answers, not only for speed.
- **Finite fields over word primes:** square-free tests, distinct- and equal-degree factorization, and Berlekamp.

**Not built yet:** anything in several variables beyond the recursive arithmetic below.

## 3. Today's code for polynomials in several variables

**Representations:**
- `cad::recursive::RPoly`: recursive dense over ℤ, `Int(BigInt)` at level 0 and `List(Vec<RPoly>)` above. It provides:
  - add, multiply, exact division and pseudo-remainder;
  - content and primitive part;
  - gcd by the subresultant PRS with contents;
  - resultant and discriminant;
  - the square-free part (by gcd(f, f′));
  - substitution, permutation and the term list.
- `parameters::bivariate::BPoly`: a polynomial in x over ℚ[p], dense.
- `parameters::mpoly::MPoly`: sparse terms over ℚ.

**The three places a multivariate factorizer would be wired** (the owner's decision 23, §5):
1. **Lazard's projection in CAD** (`cad/projection.rs`). At each level k, each input is split into its content (sent below) and its primitive part. A power of xₖ splits off; nothing else is factored. The primitive parts go to a square-free, pairwise coprime basis built from gcds. Leading and trailing coefficients, discriminants and pairwise resultants of the basis are projected. The answer's regions (`cad/region.rs`) give a basis polynomial's sections closed forms when its degree in xₖ is 1 or 2: −c₀/c₁, and (−c₁ ± √(c₁² − 4c₂c₀))/(2c₂) with the sign fixed by c₂'s sign on the cell. Otherwise they are "the j-th real root of" the polynomial. So x² − y² keeps its root form today, and (x + y)⁵ − 1 has no closed form x = 1 − y.
2. **The one-parameter cells** (`parameters/cells.rs`). P(x, p) with one parameter p: the same square-free coprime basis in x over ℚ[p]. The projection in p is factored over ℚ (one variable), and each cell's roots are named by place (closed forms for degree ≤ 2).
3. **The zero-product split** (`parameters/product.rs`). P = ∏ Fᵢ = 0, every Fᵢ a polynomial in the target and the parameters, is decided factor by factor, but only when the input is written as a product. x² + (a + b)x + ab = 0 is not split today.

## 4. The profile (measured before this handoff)

Every recorded vector (23,018) and the 272 benchmark cases that run per pull request were run, with a test-only hook at each of the three places in §3. Each polynomial met was recorded with its shape, and with the factor count of a univariate image in its main variable at the first of eight small integer points that keeps the degree and gives a square-free image.

| Place | Met | Distinct | Variables present | Total degree | Terms (largest) | Coefficients (largest) | Density (terms over the dense box) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CAD's projection | 700 | 136 | 1 (39), 2 (51), 3 (35), 4 (7), 5 (2), 7 (2) | mostly ≤ 6; up to 12, and two of 45 | 18 | 13 bits | 0.39 on average |
| The cells | 1,573 | 113 | 1 (7), 2 (106) | mostly ≤ 6; up to 36 | 37 | 16 bits | 0.44 |
| The product split | 204 | 16 | 3 (13), 4 (3) | ≤ 12 | 8 | 3 bits | 0.20 |

- **The projections cost about 0.06% of the recorded work,** so W2c is about capability (closed forms, splits) and about the library for later gates more than about recorded speed.
- **One univariate image proves irreducibility for about 80% of the distinct polynomials:** CAD 108 of 136, cells 95 of 113, product 7 of 16.
- **27 images have two or more factors.** By hand, 22 of those polynomials factor:
  - eight univariate ones at CAD's first level (x⁴ + 4, x⁵ − 1, …);
  - (x + y)⁵ − 1 and (x + y)³ − 1;
  - in the cells: x¹⁴ + (2p − 5)x⁷ + (p − 1)(p − 4), (x + p)⁴ − 5(x + p)² + 4, x³ − p³, and others;
  - in the product split: (x + b)² − a², x² + (a + b)x + ab, and x² + (a + b + 2c)x + (a + c)(b + c).

  The other five are irreducible: x₃² − x₂ − x₁, and four that are linear in a parameter, such as x⁶ − ax³ + b.
- **Almost everything is small and dense:** 1–4 variables, partial degree ≤ 14, total degree ≤ 36. **The exceptions are two CAD projection resultants in 7 variables of total degree 45,** with at most 18 terms: sparse, with many variables. Their images were irreducible or had no qualifying point among the eight tried (the report does not separate the two).
- **The future simplifier (W5)** is expected to need degree ≤ 6 in ≤ 5 variables.

## 5. W2c: the project owner's decisions (2026-12-11)

22. **Lecerf's and Wang's dense factorizers, both built and kept by measurement:**
    - Lecerf 2010's bivariate recombination, with Lecerf 2007's reduction for three or more variables;
    - Wang's EEZ.

    The faster is the default; the other stays a tested option, as W2a did with the two LLLs and W2b with the two number-field methods. **Monagan–Tuncer is deferred** until a later gate meets sparse inputs with many variables, because it is Monte Carlo and gives no irreducibility certificate.
23. **Wired into the library and into the three places in §3.** Every recorded output that changes is listed for the owner's approval.
24. **This review first,** before any code.
25. **Built natively in Equation.** Another workspace of the project (Integration) has its own Lecerf factorizer, bound to its own types and conventions; it is a design reference only.

## 6. The draft design

Each step names the theorem or algorithm it rests on. "Our argument" marks reasoning of ours that no source states; please check those first.

### 6.1 The working type and the pipeline

The working type is `RPoly`, moved from CAD into the algebra layer, since almost every shape in §4 is small and dense. `factor_zx(ctx, F)` returns the irreducible factors of F ∈ ℤ[x₁…xₙ] with multiplicities, primitive and with a positive leading term, in a deterministic order:
1. **Clean-up:** drop absent variables and split off the content with respect to a chosen variable, which is factored recursively. The factorizer chooses its own variable roles: the factors are the same whichever variable is main, so the caller's main variable matters only to the caller.
2. **Square-free decomposition** (Yun, with the subresultant gcd).
3. **One variable:** W2a's `factor_q`.
4. **Exact shortcuts** (Wang–Rothschild 1975, §10):
   - **Linear in some variable xⱼ:** F = a·xⱼ + b, primitive in xⱼ after step 1, is irreducible.
   - **Quadratic in some variable xⱼ,** primitive in it: F = a·xⱼ² + b·xⱼ + c factors if and only if Δ = b² − 4ac is a square in ℤ[the others], and then its factors are the primitive parts of 2a·xⱼ + b ± √Δ. (Our argument for "in ℤ[the others]": a square in ℚ(the others) is integral over the integrally closed ℤ[the others].) The square test is exact: a candidate root is squared and compared.
5. **The irreducible-image step** (Wang–Rothschild 1975, step III):
   - take points a from a fixed sequence of small integers, zero coordinates first (their §11: zero substitutions keep shifted polynomials sparse);
   - keep the first that leaves the main variable's leading coefficient nonzero and F(x, a) square-free;
   - factor the primitive part of the image with `factor_q`. If it is irreducible, so is F: F is primitive in x, so any factorization has two factors of positive degree in x, and both keep their degree at a.

   Degree sets from several points are intersected, as Musser does over ℤ (speed only).
6. **Otherwise** the method in `Factoring.mv` (§6.2 and §6.3 for Lecerf, §6.4 for EEZ).
7. **The product is checked exactly,** always.

### 6.2 Lecerf: two variables (Lecerf 2010, AAECC)

In the paper's notation: F ∈ ℚ[x][y], y the main variable, the series in x; d_x = deg_x F and d_y = deg_y F. The paper first exchanges x and y so that d_y ≤ d_x (fewer analytic factors and a smaller system), which step 1 of §6.1 allows.

**Hypothesis (N):**
- deg F(0, y) = d_y;
- Res(F(0, y), ∂F/∂y(0, y)) ≠ 0;
- F is primitive in ℚ[x][y].

No linear change of variables is needed, only a shift of x. This is why we prefer Lecerf 2010 to Lecerf 2006 and BLSSW 2004, whose Hypothesis (H) needs F monic in y with deg_y F equal to the total degree.

**The steps (Algorithms 4, 1 and 3):**
1. **Shift:** x ↦ x + b with b from 0, 1, −1, 2, −2, …, until (N) holds. The bad b are roots of c·Δ_y, of degree ≤ 2·d_x·d_y (proof of Proposition 7), so at most 2·d_x·d_y + 1 candidates are tried.
2. **Factor the fibre** F(0, y) over ℚ (W2a): s irreducible factors.
3. **Lift** them to the monic analytic factors F₁…F_s of F in ℚ[[x]][y], F = c·F₁⋯F_s with c the leading coefficient in y, to precision x^(d_x + 1). This is the only lifting the paper needs. **Draft: exact lifting over ℚ,** so that no coefficient bound and no prime are needed; the alternative is lifting modulo p^k with a bound (Q1, Q5). Abbott's thesis (1989) recommends lifting over ℚ for the same reason, the poor bounds, as Javadi and Monagan (2009) report.
4. **A cheap check first (speed only; Belabas, van Hoeij, Klüners and Steel 2009, "BHKS"):** with Φ(Fⱼ) = F·(∂Fⱼ/∂y)/Fⱼ, take the coefficients of yⁱ in Φ(Fⱼ) of x-degree above Bᵢ, up to the precision already lifted. Bᵢ is the largest x-exponent j with (i + 1, j) in F's Newton polygon, the y-exponent first.
   - Every true recombination makes them vanish: Φ of a true factor is a polynomial (their Lemma 3.1), its coefficients obey the Newton-polygon bound (Lemma 4.2), and Φ turns products into sums.
   - So their kernel contains the true one. A kernel of dimension 1 proves F irreducible. A 0/1 echelon basis whose products, rebuilt as in step 7, multiply to F exactly is the factorization (Lemma 3.4, the same argument as Proposition 6 below).
   - Otherwise, step 5.

   The Newton polygon matters: a full rectangle gives no equations at precision x^(d_x + 1), but a triangle such as (x + y)⁵ − 1's gives many. BHKS prove their bounds only for F_q(t) and ℚ; we use only the three lemmas named, whose proofs do not depend on the characteristic (our reading, Q1). BHKS report that irreducibility is often proven at a small precision.
5. **Build the system:**
   - Gᵢ = ⌈F̂ᵢ·∂Fᵢ/∂y⌉^(d_x + 1), with F̂ᵢ = F/Fᵢ and ⌈·⌉^l the truncation below x^l;
   - for G of bidegree ≤ (d_x, d_y − 1): D̃(G) = (∂G/∂x·∂F/∂y − ∂G/∂y·∂F/∂x)·∂F/∂y − (∂²F/∂x∂y·∂F/∂y − ∂²F/∂y²·∂F/∂x)·G;
   - divide D̃(G) = Q·F + R in ℚ[[x]][y] with deg_y R ≤ d_y − 1;
   - D(G) = (the terms of Q of x-degree 2d_x to 3d_x − 1, divided by x^(2d_x); ⌈R⌉^(3d_x)).

   By Lemma 3, F divides D̃(G) if and only if D(G) = 0. The unknowns are ℓ₁…ℓ_s in Σ ℓᵢ·D(Gᵢ) = 0.
6. **Proposition 1:** in characteristic 0 (condition (C)), the reduced echelon basis of this kernel is the true recombination μ₁…μ_r.
7. **Recover (Algorithm 3):**
   - t = 1: F is irreducible;
   - otherwise stop unless every entry is 0 or 1 and the supports partition {1…s};
   - F̃ᵢ = ⌈c·∏ⱼ Fⱼ^νᵢⱼ⌉^(d_x + 1), then its primitive part in y;
   - the exact product must equal F.

   Proposition 6: the answer is correct if and only if t = r; otherwise the algorithm stops.
8. **Shift back.**

**The kernel modulo a prime (a speed option; our argument).** Compute the kernel modulo a word prime p for which every D(Gᵢ) is p-integral, then run Algorithm 3 over ℚ. The same argument covers step 4's kernel.
- The μᵢ are 0/1 vectors with disjoint supports, so they stay independent and in the kernel modulo p. Hence the dimension t modulo p is still ≥ r.
- Algorithm 3's exact product gives t ≤ r, so Proposition 6's argument carries over unchanged.
- A kernel of dimension 1 modulo p proves F irreducible outright.
- A bad prime can only cause a stop. Bad primes divide a nonzero minor of the fixed rational matrix, so they are finitely many: after a fixed number of stops, the kernel is computed over ℚ.

**What the author says about practice** (the paper's conclusion):
- The first bottleneck is computing the Gᵢ, avoidable by the early-exit heuristic of BLSSW 2004, Lecerf 2006 and Lecerf 2007. Then Hensel lifting dominates, and solving the recombination progressively during lifting helps.
- The worst-case precision is hardly ever needed.
- The algorithms "are not intended to compete in general" with Steel's implementation in Magma (van Hoeij; Belabas, van Hoeij, Klüners and Steel 2009); they improve "very particular cases".

**What BHKS do in practice** (their Algorithm 4.3, for F_q(t)): double the precision, Hensel-lift, add the Newton-polygon equations, intersect the kernels, and stop at dimension 1 or when Lemma 3.4's check passes. The polynomial need not be made monic. Their proven precision is min((2n − 1)·deg_t f, ñ(ñ − 1)), with n the degree in the main variable and ñ the total degree (Theorem 4.1), and quadratic precision can be needed when the characteristic lies between n and n(n − 1) (§4.6). In characteristic 0 the comparable bound is BLSSW's 3d − 2 for this kind of system, under (H).

**The draft therefore:** step 4 at the precision Lecerf already needs, then Lecerf's system as the certified fallback, never lifting further. Whether lifting a little further for more of step 4's equations pays is Q1's last part.

### 6.3 Lecerf: three or more variables (Lecerf 2007, JSC)

The paper works under its own **Hypothesis (H)** for F ∈ ℚ[z₁…zₙ, y] of total degree d: F monic in y with deg_y F = d, and Res(F(0…0, y), ∂F/∂y(0…0, y)) ≠ 0.

**Reaching (H)** (the construction in the proof of Corollary 8):
1. Substitute zᵢ ↦ zᵢ + βᵢ·y, with β chosen so that the top-degree form B(β) ≠ 0; F becomes monic in y of degree d.
2. Shift zᵢ ↦ zᵢ + γᵢ off the discriminant in y, of degree ≤ d(d − 1).
3. Undo both exactly at the end.

Unlike Lecerf 2010's shift, this change makes a sparse polynomial dense.

**Two algorithms:**
- **Algorithm 1 (deterministic, no point to choose):**
  1. factor F(0…0, y);
  2. lift to the total-degree precision (z₁…zₙ)^(2d);
  3. solve the system D_σ built with the Euler operator θ = Σ zᵢ·∂/∂zᵢ; Lemma 3 gives the true μ for σ ≥ 2d, and Lemma 2 lets the system be solved over the prime field, here ℚ itself;
  4. multiply each group of analytic factors to precision (z)^(deg Fᵢ + 1).
- **Algorithm 2 (a line through the origin):**
  1. H(x, y) = F(α₁x…αₙx, y), which satisfies (H) itself, so §6.2 runs with b = 0;
  2. group the factors of F(0…0, y) by H's factors;
  3. lift each group to (z)^(d̄ + 1), with d̄ the largest group degree, at most d − 1.

  It is correct whenever α is a "Bertinian good point". Under (H) the bad α lie on a hypersurface of degree ≤ (d − 1)(2d − 1) (Theorem 6), so at most (d − 1)(2d − 1)/|S| of a grid Sⁿ is bad (Corollary 7). The order d(d − 1) is attained, by y^d + z₁^(d−1)·y − z₂^(d−1) − 1 over ℂ.

**The draft:**
1. Reach (H).
2. Run Algorithm 2 with α from a fixed sequence.
3. After a fixed number of failed α, run Algorithm 1.

**Certificate for Algorithm 2 (our argument):**
- If the truncated group products multiply to F exactly, each is the lifted analytic factor, since Hensel factorizations of monic polynomials with coprime fibres are unique in ℚ[[z]][y]. So each is a true factor.
- Each is irreducible: its image on the line is an irreducible factor of H of the same total degree, because under (H) every factor of F is monic in y with y-degree equal to its total degree.
- For a bad α, some group's analytic factor is not a polynomial, so the truncated product cannot equal F. A bad α only causes a retry.

**A correction to our first draft:** Kaltofen 1995 bounds the bad choices by a hypersurface of degree < 2d⁴ (Theorem 6). That does not bound the tries along a fixed line of parameter values, which may lie inside the hypersurface; only a grid Sⁿ with |S| above the degree is guaranteed a good point, and the grid is exponential in n. Hence the deterministic fallback to Algorithm 1. Lecerf 2007's Corollary 8 also improves Kaltofen's 2d⁴/|S| to (3d(d − 1) + 1)/|S| for general plane restrictions.

**The cost of (H) on our largest shapes:** the two 7-variable resultants of degree 45 (§4) would become dense with C(52, 7) ≈ 1.3·10⁸ monomials, and Algorithm 1's series would have C(95, 6) ≈ 8.7·10⁸ coefficients per power of y. Both routes of this section are out of reach for them; only the irreducible image (§6.1) or EEZ, which keeps sparsity, can be. See Q2 and Q10.

### 6.4 Wang's EEZ (Wang 1978)

Main variable x; the others x₂…x_t. U is primitive and square-free (§6.1), and its univariate image was already found reducible: Javadi and Monagan (2009, Remark 6) likewise factor an image before factoring the leading coefficient, since an irreducible image ends the work.
1. **Factor the leading coefficient** V = lc_x(U) = Ω·∏ Fᵢ^eᵢ over ℤ[x₂…x_t] (recursively; Ω an integer).
2. **Choose a point a** with:
   - (1) V(a) ≠ 0;
   - (2) each Fᵢ(a) has a prime divisor dividing no Fⱼ(a) with j < i, nor Ω·δ, with δ the content of U₀ = U(x, a);
   - (3) U₀ square-free.

   Condition (2) is tested with integer gcds only, never by factoring integers: Wang's Algorithm N, or Javadi and Monagan's Algorithm 4, which strips common factors pairwise and fails when a number is reduced to 1. Wang shows infinitely many such points exist but bounds no search; he draws them at random modulo a small integer that grows, and ours come from a fixed sequence. Condition (2) rules out any point where some |Fᵢ(a)| = 1, often the case at zero, so EEZ avoids the cost of nonzero points by differentiation instead.
3. **Factor** u = pp(U₀) = u₁⋯u_r over ℤ, at several points; keep a point with the fewest factors (speed only).
4. **Distribute the leading coefficient** (Wang's Lemma, valid when there are no extraneous factors): Fᵢ^m divides the true factor's leading coefficient Cᵢ if and only if Fᵢ(a)^m divides lc(uᵢ)·δ. Distribute the Fᵢ in reverse order. A content δ ≠ 1 is handled by Wang's three steps, multiplying U by δ^(r − 1). If some Fᵢ cannot be distributed, the point has extraneous factors: choose another.
5. **Lift (EEZ):** one variable at a time, k = 2…t, and within it one power of (x_k − a_k) at a time up to deg_{x_k} U + 1:
   - the residual R_m of the current product;
   - its coefficient C = (1/m!)·∂^m R_m/∂x_k^m at x_k = a_k (no expansion);
   - the corrections αᵢ from Σ αᵢ·∏_{j≠i} Pⱼ = C modulo the earlier variables' ideal, with deg_x αᵢ < deg_x Pᵢ. They are solved p-adically in x₂…x_{k−1}, from the univariate Bezout cofactors modulo b = p^j > 2B, where B bounds every coefficient of every divisor.

   An exact division retires finished factors early.

   **The bound B.** Wang cites Mignotte 1974, which is univariate: its Theorem 2 bounds a factor of degree j by |bᵢ| ≤ C(j, i)·‖Q‖₂. A bound for factors in several variables must come from elsewhere (Q5). Javadi and Monagan (2009) list three ways to set the modulus:
   - modulo p^j above a proven bound, Wang's way;
   - over ℚ, as Abbott recommends;
   - their own: lift modulo a word prime, then lift the integer coefficients p-adically by sparse interpolation against a guessed bound B, squared after each failure. Every result is checked exactly. Capped at a proven bound (our addition), a failure then means an unlucky point or prime.

   They found sparse interpolation slower than Wang's method for the Diophantine equations themselves (Remark 8).
6. **Extraneous factors:** with the leading coefficients right and no extraneous factor, every equation is solvable over ℤ. Otherwise a true factor is a product of several lifted ones, found by a combinatorial search (Wang–Rothschild's TRUEFACTORS).
7. **Certificate:** every factor divides U exactly, and each is irreducible because its image uᵢ is irreducible, its degree is kept and U is primitive. After a combinatorial search, the exhausted subsets are the certificate.

**What can fail, and the fallback.** Kaltofen (1985) calls the leading-coefficient step "the heuristic by Wang". Here it decides nothing, since every factor is divided exactly, but the point search has no bound.
- **A modular success proves nothing:** Javadi and Monagan's Example 8 (over an algebraic function field, but the lesson is general) is irreducible, yet at an unlucky point with an unlucky prime, Hensel lifting modulo 17 "succeeds" with two factors. Only the exact division over ℤ counts.
- **The draft's fallback after a fixed number of points:** impose lc(U) on every factor (Wang–Rothschild; U multiplied by lc^(r − 1)), lift, take primitive parts, and search subsets. This is slower but bounded and exhaustive.
- **Another fallback** (Javadi and Monagan, Remark 3, where two factors of the leading coefficient can never be separated by prime divisors): substitute xᵢ ↦ x + cᵢ·xᵢ for i ≥ 2, which makes the leading coefficient in x an integer and removes the problem, at the cost of density, as Lecerf's (H) does.

Wang 1978's §4 ("determining other coefficients") speeds up sparse inputs and admits coefficients that are only congruent, corrected during lifting. It is not planned.

### 6.5 The wiring

- **CAD's projection:** each primitive part is factored into irreducibles in x₁…x_k, and the distinct irreducible factors form the basis. Distinct irreducibles are pairwise coprime already, so the coprime basis only removes duplicates. Factors of degree ≤ 2 in x_k then get closed forms, and the resultants and discriminants are taken of smaller polynomials.
  - **This is the setting of McCallum, Parusiński and Paunescu (2019):** Lazard's projection is defined on an irreducible basis (Definition 2.1), their Algorithm 1 factors into "the ample irreducible factors", and Remark 2.2 calls this the likely more efficient choice.
  - **Their proof (§5.3) runs through the product of the basis elements,** so today's square-free coprime basis is covered too. Factoring is a choice of form, not of validity.
- **The cells:** the same on the bivariate basis in (x, p).
- **The product split:** a polynomial side not written as a product is factored. With two or more factors of positive degree in the target, each is decided as a written product's factors are today. A factor free of the target (a content in the parameters) is treated as a written product's is today: the split is refused.
- **The factorizer's budget at the wiring points (draft):** a fixed share of the run's budget. If the factorizer stops on it, today's path is kept: the unfactored square-free part in CAD and the cells (valid by the point above), and no split in the product route. The result is deterministic, since the budget is.
- **Every recorded output that changes** is listed, checked by the engine's own verifiers and by hand, and approved by the owner before it is recorded. Unchanged outputs must stay byte for byte.

### 6.6 Measurement

**The stress set:**
- products of dense polynomials in 2–5 variables of degree ≤ 6;
- leading coefficients that depend on the other variables;
- polynomials irreducible over ℚ whose images split at every point or modulo every prime: (x + y)⁴ + 1, and multivariate analogues of Swinnerton-Dyer's polynomials. This is also why fibres are factored over ℚ, never modulo p;
- many factors at the evaluation point;
- squares and contents;
- Wang 1978's fifteen polynomials, given factored in its appendix (#6–#15 are Claybrook's ten from SIGSAM Bulletin, 1976), in up to five variables;
- two irreducible families from the papers' sharpness examples (over ℂ): Lecerf 2006's y^d − y − x^(d−1), which needs precision 2d − 1 in the (H) setting, and Lecerf 2007's y^d + z₁^(d−1)·y − z₂^(d−1) − 1, whose bad lines reach the order of Corollary 7's bound;
- the profile's 22 factorizable polynomials and the two 7-variable resultants.

**What is measured:** work units and native time per method, and both methods' factors compared on every case. The owner then chooses the default.

## 7. What we already know we will need later (context only)

- **W2d, F4:** factoring elements of a Gröbner basis to split systems; exact checks at the end.
- **W2e, CAD speed:** Strzeboński's exact zero test, homogeneity by cases, verifier orders and virtual substitution, on top of the irreducible projection basis built here.
- **W5, the simplifier:** gcds and factoring of numerators and denominators, of degree ≤ 6 in ≤ 5 variables.

## 8. Out of scope for this review

- **Monagan–Tuncer, and other sparse or Monte Carlo methods** (decision 22). Comments are welcome only if you think a dense method fails on the shapes in §4.
- **Factoring over number fields in several variables,** and absolute irreducibility.
- **F4 and CAD's other speed work** (later gates).
- **Any outside library or code,** including FLINT's, Singular's, Magma's, Maple's or NTL's. Their published descriptions and papers are welcome.
- **Any heuristic that would decide an answer,** and timing limits.
- **The probabilistic recombinations** of BLSSW 2004 (§2.2) and Lecerf 2006 (§3): Lecerf 2007's Appendix A shows their success analyses are wrong. Their deterministic algorithms stand.

## 9. Questions

Q1. **Lecerf 2010 over ℚ (§6.2):**
- Is our reading right: lifting to x^(d_x + 1) only, the map D as written, and Proposition 1 giving the true recombination in characteristic 0?
- At our sizes (d_x, d_y ≤ 14), is exact lifting over ℚ sound and reasonable, or does coefficient growth make lifting modulo p^k with a bound the better choice?
- Is the modular-kernel argument in §6.2 right, and is p-integrality of the D(Gᵢ) the right condition on p?
- Step 4 of §6.2 uses BHKS's Lemmas 3.1, 3.4 and 4.2 over ℚ(x), outside the fields their theorems cover (F_q(t) and ℚ). Are those three lemmas right in characteristic 0 as we use them?
- Does lifting beyond x^(d_x + 1) for more of step 4's equations (BHKS's doubling schedule; BLSSW 2004's Proposition 4 and Lecerf 2007's Algorithms 4 and 5 as early exits) pay for itself before Lecerf's D system, at our sizes? If so, up to what precision?

Q2. **Three or more variables (§6.3):**
- Is our certificate for Algorithm 2 right?
- Is the change to (H) unavoidable in Lecerf's framework for n ≥ 3, or is there a published shift-only analogue of Hypothesis (N) in several variables?
- Since (H) makes sparse inputs dense, should n ≥ 3 use a hybrid: a bivariate image factored by Lecerf 2010, then lifted to all variables by EEZ with predetermined leading coefficients? We believe M. Lee's 2013 thesis describes such a scheme for Singular, but we have not read it. Please confirm or correct, with a citation.
- How many lines should be tried before Algorithm 1?

Q3. **Wang's EEZ (§6.4):**
- Wang bounds no search for a point meeting condition (2). Which fallback is sound and efficient: Wang–Rothschild's imposed leading coefficient with subsets, Javadi and Monagan's substitution xᵢ ↦ x + cᵢxᵢ, Kaltofen's leading-coefficient method (1985: from one image, without factoring lc_x(U)), or Lecerf?
- Wang's Lemma assumes no extraneous factors. What exactly goes wrong when the image has extraneous factors yet every Fᵢ is distributed? Is the exact division always enough to detect it?
- Which bound B should set b = p^j when U has been multiplied by δ^(r − 1) or lc^(r − 1)? Or should the modulus follow Javadi and Monagan (a word prime, then sparse p-adic lifting of the integer coefficients against a growing guess, capped at the proven bound)?
- For the multivariate Diophantine equations, Wang's p-adic scheme by differentiation, or the recursive one in Geddes, Czapor and Labahn's chapter 6: which suits our shapes?

Q4. **Square-free decomposition, content and gcds:**
- Our gcd is the subresultant PRS on recursive dense polynomials. Is it a likely bottleneck at our sizes, so that a dense modular gcd (Brown) or EEZ-GCD should come first? Wang and Rothschild (§11) report the multivariate gcd as their first bottleneck.
- The owner prefers "measure first", as decided for W2b's gcd in K[y].

Q5. **Bounds:**
- Wang–Rothschild (§6) use Gel'fond's bound: the largest coefficient of U times e^M, with M the sum of the partial degrees, bounds every coefficient of every divisor. Please confirm its exact statement with a modern reference.
- Mignotte 1974 is univariate (|bᵢ| ≤ C(j, i)·‖Q‖₂ for a factor of degree j). We believe its multivariate analogue follows from the Mahler measure being multiplicative in several variables: a divisor G of F would have its coefficients' absolute sum at most 2^(Σ deg_{xᵢ} G)·‖F‖₂, to compare with Gel'fond's e^M. Is that right, and where is it stated?
- What bound applies after U is multiplied by a leading coefficient's power?
- Lecerf over ℚ with exact lifting needs no bound. Is that right?

Q6. **Which method should win where,** for the shapes in §4:
- two variables of degree ≤ 14;
- 3–4 variables of degree ≤ 6;
- total degree up to 36;
- the two sparse resultants in 7 variables of degree 45.

What do published measurements show (Lecerf 2007 and 2010; BLSSW 2004; Wang 1978)? Which further stress polynomials do published benchmarks use? Please give exact definitions or sources, so that we can derive their factorizations independently.

Q7. **CAD:**
- McCallum, Parusiński and Paunescu settle the irreducible basis (§6.5). Does anything change for the equational-constraint reduction (Nair, Davenport and Sankaran 2019), where E is the set of basis elements dividing the constraint?
- Is the closed form for a factor of degree ≤ 2 sound on every cell where its leading coefficient's sign is invariant?

Q8. **The zero-product split:**
- Is deciding the factors of P(x, a) one by one, and uniting the solution sets, exact over ℝ and over ℂ for polynomial factors?
- How should a content in the parameters (a factor free of the target) be treated, given that today such a written product is refused?

Q9. **Pitfalls reported for implementations** (Maple, Magma, Singular, FLINT, Mathematica), as papers or documented descriptions, never code. Examples:
- bad evaluation points that keep the degree but change the factorization's shape;
- leading-coefficient distribution failing when lc_x(F) has repeated factors;
- coefficient growth in lifting;
- polynomials irreducible over ℚ but reducible over every finite field;
- a modular success at an unlucky point and prime that is not a factorization at all (Javadi and Monagan 2009, Example 8);
- published errata like Lecerf 2007's Appendix A. Do you know of others in this line of work?

Q10. **The factorizer's budget at the wiring points (§6.5):** is keeping today's path after a stop sound in each place? Is a fixed share of the run's budget a reasonable rule, given that outputs then depend on that share (deterministically)?

Q11. **Anything we missed** that a careful implementer would add to W2c, within the rules of §1. Is there a reason to prefer one of the two methods outright, given the certificate requirement?

## 10. How to answer

- Number your answers by question (Q1–Q11), plus any additional points.
- Give real, checked citations: authors, title, venue, year, and a DOI or arXiv number.
- Say plainly when you are not sure, and separate what a source states from your own recommendation.

## 11. References (✓ read by us for this revision; please correct any that are wrong)

- ✓ G. Lecerf. New recombination algorithms for bivariate polynomial factorization based on Hensel lifting. *AAECC* 21(2) (2010) 151–176. (Read from the author's revised preprint of January 2010.)
- ✓ G. Lecerf. Improved dense multivariate polynomial factorization algorithms. *J. Symbolic Comput.* 42(4) (2007) 477–494. Its Appendix A is the erratum to BLSSW 2004 and Lecerf 2006.
- ✓ G. Lecerf. Sharp precision in Hensel lifting for bivariate polynomial factorization. *Math. Comp.* 75 (2006) 921–933. (Read from the revised preprint of January 2005.)
- ✓ A. Bostan, G. Lecerf, B. Salvy, É. Schost, B. Wiebelt. Complexity issues in bivariate polynomial factorization. *Proc. ISSAC 2004,* 42–49.
- ✓ P. S. Wang. An improved multivariate polynomial factoring algorithm. *Math. Comp.* 32(144) (1978) 1215–1231.
- ✓ P. S. Wang, L. P. Rothschild. Factoring multivariate polynomials over the integers. *Math. Comp.* 29 (1975) 935–950.
- ✓ E. Kaltofen. Sparse Hensel lifting. *Proc. EUROCAL '85,* LNCS 204, Springer, 1985, 4–17. (Read from the technical report.)
- ✓ E. Kaltofen. Effective Noether irreducibility forms and applications. *J. Comput. System Sci.* 50(2) (1995) 274–295. (§1 and §4 read; the rest skimmed.)
- ✓ S. McCallum, A. Parusiński, L. Paunescu. Validity proof of Lazard's method for CAD construction. *J. Symbolic Comput.* 92 (2019) 52–69.
- ✓ K. Belabas, M. van Hoeij, J. Klüners, A. Steel. Factoring polynomials over global fields. *J. Théor. Nombres Bordeaux* 21(1) (2009) 15–39.
- ✓ M. Mignotte. An inequality about factors of polynomials. *Math. Comp.* 28 (1974) 1153–1157.
- ✓ S. M. M. Javadi, M. Monagan. On factorization of multivariate polynomials over algebraic number and function fields. *Proc. ISSAC 2009,* ACM. (Over algebraic fields, which are out of scope here; read for its lessons on Wang's method.)
- J. A. Abbott. On the factorization of polynomials over algebraic fields. PhD thesis, University of Bath, 1989. (Cited by Javadi and Monagan; not read.)
- S. Gao. Factoring multivariate polynomials via partial differential equations. *Math. Comp.* 72(242) (2003) 801–822.
- B. G. Claybrook. Factorization of multivariate polynomials over the integers. *SIGSAM Bulletin,* February 1976, 13.
- K. O. Geddes, S. R. Czapor, G. Labahn. *Algorithms for Computer Algebra.* Kluwer, 1992, chapter 6.
- J. von zur Gathen, J. Gerhard. *Modern Computer Algebra.* 3rd ed., Cambridge University Press, 2013, chapters 15–16.
- D. R. Musser. On the efficiency of a polynomial irreducibility test. *J. ACM* 25 (1978) 271–282.
- M. van Hoeij. Factoring polynomials and the knapsack problem. *J. Number Theory* 95(2) (2002) 167–189.
- W. Hart, M. van Hoeij, A. Novocin. Practical polynomial factoring in polynomial time. *Proc. ISSAC 2011,* 163–170.
