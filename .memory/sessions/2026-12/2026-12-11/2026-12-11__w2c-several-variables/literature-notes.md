# W2c: notes on the papers the user brought

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-11. None of these papers could be fetched from this environment: every paper host is outside its network allowlist. The user brought them as PDFs. Three were converted with `pdftotext`; the two scans (Kaltofen 1995, Wang–Rothschild 1975) were read through OCR (Tesseract, installed in the session's container only). Each note says what the paper states, then what it means for W2c's draft design (`docs/architecture/equation/w2c-several-variables-handoff.md`).

## First batch (read in full unless noted)

### McCallum, Parusiński, Paunescu. Validity proof of Lazard's method for CAD construction. *J. Symbolic Comput.* 92 (2019) 52–69

**What it states:**
- **Lazard's projection is defined on an irreducible basis** (Definition 2.1): pairwise relatively prime irreducible polynomials of positive degree. P_L(A) is the leading coefficients, the trailing coefficients, the discriminants and the pairwise resultants.
- **Remark 2.2:** it "could alternatively be defined for a (slightly modified) squarefree basis", as Lazard did. The irreducible basis is chosen because "experience has shown that this likely leads to a more efficient CAD algorithm in practice and on average".
- **Algorithm 1, step (2):** B is "the finest squarefree basis for prim(A)", that is, "the set of ample irreducible factors". P is cont(A) ∪ P_L(B). The text below it adds that factoring "usually remains a relatively small part of the total time for CAD", and its benefit likely outweighs its cost, partly because repeated discriminants and resultants have nontrivial factors.
- **Theorem 5.1:** for one f of positive degree with D, l and t nonzero and valuation-invariant on a connected analytic submanifold S, f is Lazard analytic delineable on S; so is xₙ·f.
- **§5.3:** the main claim for a basis {f₁…f_m} follows from Theorem 5.1 applied to the product f = ∏fᵢ (or ∏fᵢ/xₙ when ±xₙ ∈ A), through Proposition 3.4 (a product is valuation-invariant if and only if each factor is) and the discriminant of a product.
- **Example 5.7:** the trailing coefficient cannot be dropped in general.

**For W2c:**
- **Q7 is answered from the source:** factoring the projection basis into irreducibles is exactly the paper's own setting. The derivation in §5.3 uses only the product's leading coefficient, trailing coefficient and discriminant, so today's square-free coprime basis is covered by the same argument. The change keeps the projection valid and moves it to the recommended form.
- **The power of xₙ** that today's code splits off as its own basis element matches the paper's treatment of ±xₙ ∈ A.

### Bostan, Lecerf, Salvy, Schost, Wiebelt. Complexity issues in bivariate polynomial factorization. *ISSAC 2004,* 42–49

**What it states:**
- **Hypothesis (H):** deg_y F = deg F = d (so F is monic in y), and Res_y(F′, F)(0) ≠ 0. It "can be ensured by means of a generic linear change of variables" when F is square-free.
- **The algorithm:**
  1. factor the fibre F(0, y);
  2. lift the factors to precision x^σ;
  3. compute the reduced echelon basis of π(L_σ), the vectors ℓ with Σ ℓᵢ·φ̂ᵢ′F/φ̂ᵢ = Q + O(x^σ) for some Q ∈ K[x, y] of degree ≤ d − 1.
- **Theorem 1:** if σ ≥ 3d − 2 (characteristic 0 or ≥ d(d − 1) + 1), π(L_σ) is spanned by the true factors' 0/1 vectors.
- **σ = d + 1 is not enough in general:** their Example 1, over a quadratic extension, is irreducible, yet at σ = 4 = d + 1 the space is ⟨(1, 0, 2), (0, 1, −1)⟩; at σ = 5 it is ⟨(1, 1, 1)⟩.
- **The quadratic bound** σ ≥ d(d − 1) + 1 of Belabas, van Hoeij, Klüners and Steel (2009) holds in any characteristic.
- **Proposition 4:** if the reduced echelon basis of π(L_σ) has all entries in {0, 1} for some σ ≥ d + 1 (characteristic 0 or ≥ d), it is the true one, so lifting further is not needed. The deterministic system (4) is given explicitly, with s unknowns and fewer than σd equations.
- **Measured on Swinnerton-Dyer polynomials:** linear algebra dominates lifting from n ≥ 7 (d ≥ 128). Maple 9 and Asir fail at n = 9, where their own code takes 394 s.

**For W2c:**
- **The handoff's σ = d_y + 1 is wrong as a fixed precision.** The rule is:
  1. lift to σ = d + 1;
  2. accept the echelon basis only if all its entries are 0 or 1 (Proposition 4);
  3. otherwise lift further, up to 3d − 2 (Theorem 1), with d the total degree after the change making F monic in y.

  Lecerf 2010 (second batch) may sharpen this without the change of variables; to be checked there.
- **The proof of the factors is still the exact product,** and irreducibility follows from the kernel's dimension equalling the number of factors at a precision the theorems cover.

### Kaltofen. Sparse Hensel lifting. *EUROCAL '85,* LNCS 204, 4–17 (the technical report)

**What it states:**
- **Four problems of lifting:** bad zeros, extraneous factors, abundant factors, and the leading coefficient problem.
- **His leading-coefficient algorithm** works from the factorization of one univariate image and, "unlike Wang's method", needs no factorization of lc(f); it also yields the content. Wang's method is called "the heuristic by Wang [15] for rational coefficients".
- **Correctness needs lucky evaluations:** Theorem 6.1 gives a nonzero π with deg π < v(2d + 2)^(v+1) whose non-vanishing at the point suffices.
- **Remark 4:** violations are detected by checking the final answer by multiplying, by a singular system, or by an inexact division.
- **§7, the sparse EZ-GCD:** Remark 3 proves a candidate gcd by dividing.

**For W2c:**
- **This is the sparse route, Monte Carlo in its choices;** it stays deferred with Monagan–Tuncer (decision 22).
- **Two points carry over:**
  - every result is checked by exact multiplication or division, never trusted on the luck of a point;
  - Wang's leading-coefficient step can fail to find a suitable point, so EEZ needs a bounded search and a fallback (Lecerf, or recombination by subsets). That is a speed matter only, since nothing is accepted unchecked.

### Wang, Rothschild. Factoring multivariate polynomials over the integers. *Math. Comp.* 29 (1975) 935–950 (OCR)

**What it states:**
- **The five steps:**
  1. primitive and square-free;
  2. a substitution keeping the degree and square-freeness;
  3. univariate factorization: "If U(x) is irreducible, so is U and the algorithm terminates";
  4. lifting modulo (b, 𝔖^h) with b = q^j > 2B;
  5. true factors by trial division over subsets (TRUEFACTORS, 2^r in the worst case), with the leading-coefficient correction lc(U)·lc(H)⁻¹·H.
- **Bounds (§6):**
  - Gel'fond's bound: the largest coefficient of U times e^M, with M the sum of the partial degrees, bounds every coefficient of every divisor;
  - MACSYMA's optional heuristic bound "conceivably" makes found factors reducible.
- **Special cases (§10):**
  - linear in x: U = ax + b is irreducible if and only if GCD(a, b) = 1;
  - quadratic and primitive in x: irreducible, or two linear factors by the quadratic formula.
- **§11:** multivariate gcd (content, square-free) was the first bottleneck, which led to EZ-GCD; nonzero substitution points make the shifted polynomial dense.

**For W2c:**
- **The irreducible-image step is confirmed** (step III).
- **The coefficient bound for the p-adic precision is Gel'fond's** (Q5), proven, never heuristic.
- **Two cheap exact shortcuts come before any lifting:**
  - linear in some variable: irreducible if and only if the two coefficients are coprime. This covers the four irreducible product-split candidates of the profile.
  - quadratic in some variable: a square discriminant in ℤ[others] gives the two factors.
- **Prefer zero substitution values** where they qualify, to keep the shift sparse.

### Kaltofen. Effective Noether irreducibility forms and applications. *J. Comput. System Sci.* 50 (1995) 274–295 (OCR)

Read: §1 and §4 (effective Hilbert irreducibility). Skimmed: §§2–3 and 5–9 (absolute irreducibility testing, coefficient growth, Noether forms, Ostrowski, neighbourhoods, complex and function-field factoring), outside W2c's questions.

**What it states:**
- **Lemma 2:** the generic substitution x₁ ↦ x + v₁, xᵢ ↦ wᵢx + vᵢ preserves irreducibility.
- **Lemma 3:** a vanishing resultant of the shifted image and its derivative implies f factors (in characteristic 0).
- **Theorem 5:** substituting affine forms in two variables (x + v₁, wᵢx + ηᵢy + vᵢ) preserves absolute irreducibility unless a nonzero Ψ vanishes, with deg Ψ < 3d⁴ − 2d³ + d²/2.
- **Theorem 6:** irreducibility over K is preserved unless a nonzero Ξ vanishes, with deg Ξ < 2·deg(g)⁴.
- **Corollary 2:** the restriction to the random plane has the same number of irreducible factors over K with probability ≥ 1 − 2·deg(g)⁴/card(R).

**For W2c:**
- **Q2 gets a deterministic termination bound for line or plane reduction.** The bad parameter choices lie on a hypersurface of degree < 2d⁴, so along any fixed line of parameter values at most that many are bad. A deterministic sequence therefore reaches a good choice within 2d⁴ + 1 tries.
- **Correctness never depends on the choice:** a bad choice shows as more factors on the plane, whose recombined factors fail the exact product.

## Still needed (second batch)

- G. Lecerf, AAECC 21 (2010): the bivariate recombination without Hypothesis (H)'s change of variables, and its precision.
- G. Lecerf, J. Symbolic Comput. 42 (2007): line reduction and the (z)^(2d) recombination.
- P. S. Wang, Math. Comp. 32 (1978): EEZ's point conditions and leading-coefficient predetermination.
- G. Lecerf, Math. Comp. 75 (2006): sharp precision in Hensel lifting.
- S. Gao, Math. Comp. 72 (2003), if available.
- The textbook chapters (Geddes, Czapor and Labahn, chapter 6; von zur Gathen and Gerhard, chapters 15–16), if available.
