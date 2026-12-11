# Factoring polynomials in several variables over ℚ with Lecerf's method and Wang's EEZ — handoff for review (W2c)

Date: 2026-12-11. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository. We ask for suggestions, risks and better alternatives where they are relevant (§9). Please give real, checked citations, and say plainly when you are not sure.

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
- **Nothing sparse with many variables occurs.** The inputs are small and dense: 2–4 variables, partial degree ≤ 14, total degree ≤ 36. The future simplifier (W5) is expected to need degree ≤ 6 in ≤ 5 variables.

## 5. W2c: the project owner's decisions (2026-12-11)

22. **Lecerf's and Wang's dense factorizers, both built and kept by measurement:**
    - Lecerf 2010's bivariate recombination, with Lecerf 2007's line reduction for three or more variables;
    - Wang's EEZ.

    The faster is the default; the other stays a tested option, as W2a did with the two LLLs and W2b with the two number-field methods. **Monagan–Tuncer is deferred** until a later gate meets sparse inputs with many variables, because it is Monte Carlo and gives no irreducibility certificate.
23. **Wired into the library and into the three places in §3.** Every recorded output that changes is listed for the owner's approval.
24. **This review first,** before any code.
25. **Built natively in Equation.** Another workspace of the project (Integration) has its own Lecerf factorizer, bound to its own types and conventions; it is a design reference only.

## 6. The draft design

### 6.1 The working type and the pipeline

The working type is `RPoly`, moved from CAD into the algebra layer, since every shape in §4 is small and dense. `factor_zx(ctx, F)` returns the irreducible factors of F ∈ ℤ[x₁…xₙ] with multiplicities, primitive and with a positive leading term, in a deterministic order:
1. **Clean-up:** drop absent variables, choose the main variable (the caller's; else the variable of largest degree), and split off the content in the other variables, which is factored recursively.
2. **Square-free decomposition** in the main variable (Yun, with the subresultant gcd).
3. **One variable:** W2a's `factor_q`.
4. **The irreducible-image step:**
   - take points a ∈ ℤⁿ⁻¹ from a fixed sequence of small integers by shells;
   - keep the first that leaves the leading coefficient nonzero and F(x, a) square-free;
   - factor the image with `factor_q`. If it is irreducible, so is F.

   Degree sets from several such points are intersected, as Musser does over ℤ.
5. **Otherwise** the method in `Factoring.mv` (Lecerf or Wang's EEZ).
6. **The product is checked exactly,** always.

### 6.2 Lecerf: two variables (Lecerf 2010)

For F(x, y) primitive and square-free in x, after a shift y ↦ y + c making F(x, 0) square-free of degree dₓ:
1. **Factor the image** F(x, 0) = lc·f₁⋯f_r over ℚ (W2a).
2. **Lift** the fᵢ to factors F₁…F_r of F in ℚ[[y]][x] modulo y^σ, with σ = d_y + 1. The lifting is done over ℤ/p^k for a prime p not dividing the leading coefficient or the image's discriminant: multi-factor Hensel lifting in y, one degree at a time.
3. **Recombine:** write the linear conditions that make Σ μᵢ·F·∂ₓFᵢ/Fᵢ a polynomial of degree < σ − 1 in y, or Lecerf's exact form. Compute the kernel in reduced echelon form; its basis vectors are 0/1 and give the factors.
4. **Rebuild** each factor from the lifted product, with p^k above twice its coefficient bound, and divide exactly.

**Certificate (our argument; please check).** The kernel over ℚ has dimension t, the number of irreducible factors over ℚ (Lecerf 2010, at precision σ). The kernel modulo p has dimension s ≥ t, because rank can only drop modulo p. If s factors are rebuilt and their product is F exactly, then t ≥ s, so t = s and each factor is irreducible. Nothing is accepted on the kernel alone.

### 6.3 Lecerf: three or more variables (Lecerf 2007's line reduction)

1. **Choose a line:** substitute xᵢ ↦ aᵢ + bᵢ·t (i ≥ 2) with (a, b) from a fixed sequence, keeping the degree in x and square-freeness.
2. **Factor on the line:** factor the bivariate F(x, a + b·t) by §6.2 into r factors.
3. **Lift back:** lift the grouping to n variables at precision (z)^(deg + 1) over ℤ/p^k, and rebuild each factor exactly.

A bad line shows itself by a failed product; the next line is tried. After a fixed number of bad lines, Lecerf 2007's recombination at (z)^(2d) runs instead.

**Certificate:** every factor of F restricts to a product of at least one factor on the line. So t ≤ r, and r factors with an exact product prove t = r, each factor irreducible.

### 6.4 Wang's EEZ (Wang 1978)

1. **The point:** a ∈ ℤⁿ⁻¹ with:
   - lc_x(F)(a) ≠ 0;
   - F(x, a) square-free;
   - Wang's condition: factor lc_x(F) = Ω·∏ lⱼ^eⱼ over ℤ[x₂…xₙ] recursively, and each |lⱼ(a)| has a prime divisor dividing no earlier |lᵢ(a)| and not Ω·δ, with δ the content of F(x, a).
2. **The image:** factor F(x, a) = δ·∏ uᵢ over ℤ (W2a). Several points are tried, and the one with the fewest factors is kept, as Wang does.
3. **The leading coefficients:** distribute the lⱼ to the uᵢ by the distinct prime divisors, so that each true factor's leading coefficient is known before lifting.
4. **Lifting:** multivariate Hensel lifting over ℤ/p^k, one variable at a time, one degree at a time, solving multivariate Diophantine equations.
5. **The exact product check.** When the image has extraneous factors, lifting fails, and the image factors are recombined by subsets.

**Certificate:** if r image factors lift to r factors whose product is F exactly, each restricts to one irreducible image factor and is irreducible. After a recombination, the exhausted subsets are the certificate.

### 6.5 The wiring

- **CAD's projection:** each primitive part is factored into irreducibles in x₁…x_k with x_k main, and the distinct irreducible factors form the basis. Distinct irreducibles are already pairwise coprime, so the coprime basis only removes duplicates. Factors of degree ≤ 2 in x_k then get closed forms, and the resultants and discriminants are taken of smaller polynomials.
- **The cells:** the same on the bivariate basis in (x, p).
- **The product split:** a polynomial side not written as a product is factored. With two or more factors of positive degree in the target, each is decided as a written product's factors are today. A factor free of the target (a content in the parameters) is treated as a written product's is today: the split is refused.
- **Every recorded output that changes** is listed, checked by the engine's own verifiers and by hand, and approved by the owner before it is recorded. Unchanged outputs must stay byte for byte.

### 6.6 Measurement

- **The stress set:**
  - products of dense polynomials in 2–5 variables of degree ≤ 6;
  - leading coefficients that depend on the other variables;
  - polynomials irreducible over ℚ whose images split at every point (multivariate analogues of Swinnerton-Dyer's);
  - many factors at the evaluation point;
  - squares and contents;
  - the profile's 22 factorizable polynomials.
- **What is measured:** work units and native time per method, and both methods' factors compared on every case.

The owner then chooses the default.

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

## 9. Questions

Q1. **Lecerf 2010 over ℚ:**
- Is σ = d_y + 1 the right precision for the recombination over ℚ, and what exactly is the linear system we should build (which coefficients, at which degrees)?
- Is computing the kernel modulo one prime p sound with the certificate in §6.2: dimension s modulo p, s rebuilt factors, an exact product?
- Which primes must be avoided, and is the p-adic precision for rebuilding a factor's coefficients right as stated?
- Is a shift y ↦ y + c with c from 0, 1, −1, 2, … a sound deterministic search? What bounds the number of bad c?

Q2. **Lecerf 2007's line reduction:**
- Is the line restriction plus the exact product a complete irreducibility certificate as argued in §6.3?
- How should lines be chosen deterministically, and how many can be bad (an effective Bertini or Hilbert bound)?
- Is lifting at precision (z)^(deg + 1) enough, or is (z)^(2d) needed? When should the (z)^(2d) recombination run?

Q3. **Wang's EEZ:**
- Are the point conditions in §6.4 complete and sound? How is the case handled where no small point satisfies Wang's condition?
- What is the most reliable way to predetermine the leading coefficients, including when lc_x(F) is an integer and when a factor's leading coefficient is a product of several lⱼ?
- How should extraneous image factors be handled? Is the certificate in §6.4 right?
- Is lifting one variable at a time (EEZ) or all at once better for our shapes?

Q4. **Square-free decomposition, content and gcds:**
- Our gcd is the subresultant PRS on recursive dense polynomials. Is it a likely bottleneck at our sizes, so that a dense modular gcd (Brown) or EEZ-GCD should come first?
- The owner prefers "measure first", as decided for W2b's gcd in K[y].

Q5. **Bounds:**
- What is a sound and reasonably tight bound on the coefficients of a factor of F ∈ ℤ[x₁…xₙ] (a multivariate Mignotte or Gelfond bound) for the p-adic precision?
- Is there a sharper bound for factors known to divide F exactly after the leading coefficient is distributed?

Q6. **Which method should win where,** for the shapes in §4:
- two variables of degree ≤ 14;
- 3–4 variables of degree ≤ 6;
- total degree up to 36.

What do published measurements show (Lecerf 2007 and 2010; Bostan, Lecerf, Salvy, Schost and Wiebelt 2004; Wang 1978)? Which stress polynomials do published benchmarks use? Please give exact definitions or sources, so that we can derive their factorizations independently.

Q7. **CAD:**
- McCallum, Parusiński and Paunescu (2019) proved Lazard's projection valid. Does that proof hold for a basis of irreducible factors exactly as for a square-free coprime basis?
- Does anything change for the equational-constraint reduction (Nair, Davenport and Sankaran 2019), where E is the set of basis elements dividing the constraint?
- Is the closed form for a factor of degree ≤ 2 sound on every cell where its leading coefficient's sign is invariant?

Q8. **The zero-product split:**
- Is deciding the factors of P(x, a) one by one, and uniting the solution sets, exact over ℝ and over ℂ for polynomial factors?
- How should a content in the parameters (a factor free of the target) be treated, given that today such a written product is refused?

Q9. **Pitfalls reported for implementations** (Maple, Magma, Singular, FLINT, Mathematica), as papers or documented descriptions, never code. Examples:
- bad evaluation points that keep the degree but change the factorization's shape;
- leading-coefficient distribution failing when lc_x(F) has repeated factors;
- coefficient growth in lifting;
- polynomials irreducible over ℚ but reducible over every finite field.

Q10. **Anything we missed** that a careful implementer would add to W2c, within the rules of §1. Is there a reason to prefer one of the two methods outright, given the certificate requirement?

## 10. How to answer

- Number your answers by question (Q1–Q10), plus any additional points.
- Give real, checked citations: authors, title, venue, year, and a DOI or arXiv number.
- Say plainly when you are not sure, and separate what a source states from your own recommendation.

## 11. References we already use or plan to read (please correct any that are wrong)

- G. Lecerf. New recombination algorithms for bivariate polynomial factorization based on Hensel lifting. *AAECC* 21 (2010) 151–176.
- G. Lecerf. Improved dense multivariate polynomial factorization algorithms. *J. Symbolic Comput.* 42 (2007) 477–494.
- G. Lecerf. Sharp precision in Hensel lifting for bivariate polynomial factorization. *Math. Comp.* 75 (2006) 921–933.
- A. Bostan, G. Lecerf, B. Salvy, É. Schost, B. Wiebelt. Complexity issues in bivariate polynomial factorization. *Proc. ISSAC 2004,* 42–49.
- P. S. Wang. An improved multivariate polynomial factoring algorithm. *Math. Comp.* 32 (1978) 1215–1231.
- P. S. Wang, L. P. Rothschild. Factoring multivariate polynomials over the integers. *Math. Comp.* 29 (1975) 935–950.
- E. Kaltofen. Sparse Hensel lifting. *Proc. EUROCAL '85,* LNCS 204, Springer, 1985, 4–17.
- S. Gao. Factoring multivariate polynomials via partial differential equations. *Math. Comp.* 72 (2003) 801–822.
- K. O. Geddes, S. R. Czapor, G. Labahn. *Algorithms for Computer Algebra.* Kluwer, 1992, chapter 6.
- J. von zur Gathen, J. Gerhard. *Modern Computer Algebra.* 3rd ed., Cambridge University Press, 2013, chapters 15–16.
- S. McCallum, A. Parusiński, L. Paunescu. Validity proof of Lazard's method for CAD construction. *J. Symbolic Comput.* 92 (2019) 52–69.
- D. R. Musser. On the efficiency of a polynomial irreducibility test. *J. ACM* 25 (1978) 271–282.
- M. van Hoeij. Factoring polynomials and the knapsack problem. *J. Number Theory* 95 (2002) 167–189.
- W. Hart, M. van Hoeij, A. Novocin. Practical polynomial factoring in polynomial time. *Proc. ISSAC 2011,* 163–170.
