# W2c: notes on the papers the user brought

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-11. None of these papers could be fetched from this environment: every paper host is outside its network allowlist. The user brought them as PDFs, in three batches. In the first, three were converted with `pdftotext`; the two scans (Kaltofen 1995, Wang–Rothschild 1975) were read through OCR (Tesseract, installed in the session's container only). The second and third batches all had text layers. Two first-batch conclusions were corrected after the second batch; each correction is marked where it was made. Each note says what the paper states, then what it means for W2c's draft design (`docs/architecture/equation/w2c-several-variables-handoff.md`).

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
- **Corrected after the second batch.** This note first said the handoff's σ = d_y + 1 was wrong as a fixed precision. That holds only for BLSSW's plain system, which needs σ ≥ 3d − 2 in the total degree after the change to (H). Lecerf 2010's system D (below) needs only precision d_x + 1 in the series variable, with no change of variables: the handoff's first draft had the right precision, with the series variable named y.
- **BLSSW's Proposition 4 stays useful** as an early exit: an all-0/1 echelon basis at σ ≥ d + 1 is the true one.
- **The proof of the factors is still the exact product,** and irreducibility follows from the kernel's dimension equalling the number of factors at a precision the theorems cover.
- **Its probabilistic recombination (§2.2) has a wrong success analysis** (Lecerf 2007, Appendix A); the deterministic one stands.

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
- **Corrected after the second batch.** This note first said a deterministic sequence along any fixed line of parameter values reaches a good choice within 2d⁴ + 1 tries. That is wrong: a fixed line may lie inside the bad hypersurface. Only a grid Sⁿ with |S| above the hypersurface's degree is guaranteed a good point, and the grid is exponential in n. Deterministic termination therefore needs a fallback that chooses no point: Lecerf 2007's Algorithm 1 (below).
- **Lecerf 2007's Corollary 8 improves Theorem 6's bound** to (3d(d − 1) + 1)/|S| for plane restrictions in characteristic 0 or ≥ d(d − 1) + 1.
- **Correctness never depends on the choice:** a bad choice shows as more factors on the plane, whose recombined factors fail the exact product.

## Second batch (read in full unless noted)

### Lecerf. New recombination algorithms for bivariate polynomial factorization based on Hensel lifting. *AAECC* 21(2) (2010) 151–176 (the revised preprint of January 2010)

Read: the introduction, §§1–3 and the conclusion. Not read: Appendix A and §1.4 on small positive characteristic (not needed over ℚ).

**What it states:**
- **Hypothesis (N)** for F ∈ K[x][y] with d_x = deg_x F and d_y = deg_y F: deg F(0, y) = d_y; Res(F(0, y), ∂F/∂y(0, y)) ≠ 0; F primitive in K[x][y]. The paper first exchanges x and y so that d_y ≤ d_x.
- **The objects:** the monic analytic factors F₁…F_s of F = c·F₁⋯F_s in K[[x]][y], from the irreducible factors of F(0, y) over K; Gᵢ = ⌈F̂ᵢ·∂Fᵢ/∂y⌉^(d_x + 1) with F̂ᵢ = F/Fᵢ. "Only lifting to precision (x^(d_x+1)) is necessary."
- **Lemma 1:** the true recombination μ is the reduced echelon basis of the space L_F of ℓ with Σ ℓᵢGᵢ in the span of the true F̂ᵢ·∂Fᵢ/∂y.
- **The test (§1.3):** D̃(G) = (∂G/∂x·∂F/∂y − ∂G/∂y·∂F/∂x)·∂F/∂y − (∂²F/∂x∂y·∂F/∂y − ∂²F/∂y²·∂F/∂x)·G, so that the residues' derivatives are D̃(G)(x, φᵢ)/(∂F/∂y)³. Lemma 3: dividing D̃(G) = QF + R in K[[x]][y], F divides D̃(G) if and only if the terms of Q of x-degree 2d_x to 3d_x − 1 and ⌈R⌉^(3d_x) vanish. That defines the map D and D_F(ℓ) = D(Σ ℓᵢGᵢ).
- **Proposition 1:** ⟨μ⟩ ⊆ ker D_F always; under (C) (characteristic 0 or ≥ d_x(2d_y − 1) + 1), μ is the reduced echelon basis of ker D_F.
- **Algorithm 1 (deterministic recombination):** under (C), the kernel's echelon basis is returned directly.
- **Algorithm 3 (recovery):** t = 1 means F irreducible; stop unless the entries are 0/1 and the supports partition {1…s}; F̃ᵢ = ⌈c·∏Fⱼ^νᵢⱼ⌉^(d_x + 1), primitive part in y, exact product. Proposition 6: correct if and only if t = r, otherwise it stops.
- **Algorithm 4:** a shift x ↦ x + b with F(b, y) separable of degree d_y; deg(c·Δ_y) ≤ 2d_x·d_y bounds the bad b (Proposition 7). Algorithm 5: content, separable decomposition, then Algorithm 4.
- **The conclusion:** computing the Gᵢ is the first bottleneck (avoidable by the earlier papers' heuristic), then Hensel lifting; recombining progressively during lifting helps; the worst-case precision is "hardly never attained"; the algorithms "are not intended to compete in general" with Steel's Magma implementation of van Hoeij and BHKS, and improve "very particular cases".

**For W2c:**
- **§6.2 of the handoff is rewritten on this paper:** (N) needs only a shift; precision d_x + 1; the map D; Proposition 1; Algorithm 3's certificate.
- **The kernel modulo a prime** keeps Proposition 6's argument: the μᵢ stay independent in the kernel modulo p, so t ≥ r there, and the exact product gives t ≤ r (our argument; in the handoff for checking).
- **The conclusion raises a real alternative for the default:** BHKS's logarithmic derivative with progressive recombination and an early exit, keeping D as the certified fallback (handoff Q1).

### Lecerf. Improved dense multivariate polynomial factorization algorithms. *J. Symbolic Comput.* 42(4) (2007) 477–494

**What it states:**
- **Hypothesis (H)** for F ∈ K[z₁…zₙ, y] of total degree d: monic in y with deg_y F = d, and the fibre at the origin separable. It is reached "up to a linear change of variables" (the proof of Corollary 8: zᵢ ↦ zᵢ + βᵢy with B(β) ≠ 0, then a shift off the discriminant, of degree ≤ d(d − 1)).
- **Algorithm 1 (deterministic, n variables at once):** factor F(0…0, y), lift to (z)^(2d), solve the system D_σ built with the Euler operator θ = Σ zᵢ∂/∂zᵢ; Lemma 3 gives μ for σ ≥ 2d, and Lemma 2 lets the system be solved over the prime field. Its cost is sub-quadratic in the dense size for fixed n.
- **Algorithm 2 (probabilistic):** factor H = F(α₁x…αₙx, y), then lift the groups of fibre factors to (z)^(d̄ + 1). Correct when α is a Bertinian good point.
- **Theorem 6 and Corollary 7:** under (H), the bad α lie on a hypersurface of degree ≤ (d − 1)(2d − 1), a fraction ≤ (d − 1)(2d − 1)/|S| of Sⁿ; the order d(d − 1) is attained (y^d + z₁^(d−1)y − z₂^(d−1) − 1 over ℂ).
- **Corollary 8:** B(P, S) ≤ (3d(d − 1) + 1)/|S| for general plane restrictions, improving Kaltofen 1995's 2d⁴/|S|, Gao's 2d³/|S| and others.
- **Appendix A (errata):** the probabilistic recombinations of BLSSW 2004 (§2.2) and Lecerf 2006 (§3) rest on a wrong lemma (BLSSW Lemma 1, Lecerf 2006 Lemma 5); the other results stand. A.1 gives a corrected probabilistic algorithm (Toeplitz preconditioning, average Õ(d³)). A.2 gives Algorithm 4, an early-exit test (0/1 entries, a partition, the truncated products multiplying to F), and Algorithm 5, which solves the system progressively at d distinct values u of y = ux and is correct for any distinct u (Proposition 12); in practice the exit comes after one or two values.

**For W2c:**
- **§6.3 of the handoff is rewritten on this paper.** Both of its algorithms need (H), a linear change that makes sparse inputs dense: the profile's two 7-variable resultants of degree 45 become out of reach for both.
- **Algorithm 2 with the exact product is certified** (our argument: Hensel uniqueness, and each factor's line image irreducible of the same total degree under (H)); a bad line only causes a retry. Algorithm 1 is the deterministic fallback, which no point choice can defeat.
- **Practical early exits** (A.2's Algorithms 4 and 5) fit the "progressive" alternative in Q1.

### Wang. An improved multivariate polynomial factoring algorithm. *Math. Comp.* 32(144) (1978) 1215–1231

**What it states:**
- **Three problems of the 1975 algorithm:** the leading-coefficient problem, the bad-zero problem, extraneous factors.
- **The point (§3):** (1) V_n(a) ≠ 0; (2) each Fᵢ(a) has a prime divisor dividing no earlier Fⱼ(a), Ω or δ; (3) U(x, a) square-free. Algorithm N tests (2) with integer gcds. Infinitely many points satisfy all three (a sketch from Bezout and from polynomials having infinitely many prime divisors). Points are drawn at random modulo an integer starting at 3 and growing; several are factored, keeping a low r.
- **The Lemma:** with no extraneous factors, Fᵢ^m divides Cᵢ if and only if Fᵢ(a)^m divides lc(uᵢ)·δ. Distribution goes from F_k down; a content δ ≠ 1 takes three steps and multiplies U by δ^(r − 1); an undistributed factor means extraneous factors and new points.
- **§4:** other coefficients can sometimes be predetermined for sparse inputs, possibly only modulo the ideal, corrected during lifting.
- **EEZ (§§5–6):** variable by variable, degree by degree; the residual's coefficient by C = (1/m!)·∂^m R/∂x_k^m at a_k; corrections from a multivariate Diophantine equation solved p-adically modulo b > B (B bounds coefficients of divisors; Mignotte 1974) from univariate Bezout cofactors, using a differentiation formula instead of a change of variables; with correct leading coefficients and no extraneous factors every equation is solvable over ℤ. Extraneous factors fall back to the combinatorial search.
- **The appendix:** fifteen test polynomials in factored form, #6–#15 being Claybrook's ten (SIGSAM Bulletin, 1976), with MACSYMA timings.

**For W2c:**
- **§6.4 of the handoff is rewritten on this paper.**
- **No bound on the point search** (with Kaltofen 1985's "the heuristic by Wang") means EEZ needs a bounded search and an exhaustive fallback: Wang–Rothschild's imposed leading coefficient with subsets.
- **Random points become a fixed sequence** under our rule 2.
- **The fifteen polynomials join the stress set;** their factorizations are known by construction.

### Lecerf. Sharp precision in Hensel lifting for bivariate polynomial factorization. *Math. Comp.* 75 (2006) 921–933 (the revised preprint of January 2005)

**What it states:**
- **Under Hypothesis (H)** (bivariate, total degree d, monic in y), the space L_σ uses the logarithmic derivatives in both y and x. Theorem 1: σ ≥ 2d suffices in characteristic 0 or ≥ d(d − 1) + 1, against BLSSW's 3d − 2.
- **§2:** σ ≥ 2d − 1 is necessary in general, by F = y^d − y − x^(d−1) over ℂ, which is irreducible.
- **§3:** a deterministic algorithm (the system D_σ, 2d² − 1 equations) and a probabilistic one at τ = 2d + 1 with y = ux at two values. The probabilistic one's analysis (Lemma 5) is wrong (Lecerf 2007, Appendix A).

**For W2c:**
- **Superseded by Lecerf 2010** for two variables: (N) instead of (H), and precision d_x + 1 instead of 2d.
- **Its sharpness example** joins the stress set.

## Third batch (the user's last; read in full)

### Belabas, van Hoeij, Klüners, Steel. Factoring polynomials over global fields. *J. Théor. Nombres Bordeaux* 21(1) (2009) 15–39

**What it states:**
- **The method (§3):** replace van Hoeij's power sums by Φ(g) = f·g′/g, a homomorphism from products to sums. Lemma 3.1: Φ of a local factor is in O_v[X], and Φ of a K-factor is in O[X]. Lemma 3.4: if a space L containing the true one W has a 0/1 basis whose products are K-polynomials, then L = W. §3.2: the proof of termination by the resultant Res(f, H).
- **F_q(t) (§4):** Lemma 4.2 bounds the t-degree of Φ(g)'s coefficient of Xⁱ by the Newton polygon of f; Theorem 4.1 gives L′ = W once deg_t(v^ℓ) > min((2n − 1)deg_t f, ñ(ñ − 1)). Algorithm 4.3 doubles the precision, adds equations, and stops at dimension 1 or when Lemma 3.4 holds. "One often reaches dim(L′) = 1 for a small value of ℓ" for irreducible f. f need not be monic. Theorem 4.4 and its example: quadratic precision can be needed when n ≤ p ≤ n(n − 1). Theorem 4.5: at ℓ > 2(n − 1) every 0/1 vector of L′ is true, though other vectors may remain.
- **ℚ (§5):** the univariate van Hoeij with Φ's coefficients and Mahler-measure bounds (Corollary 5.1: ‖Φ(g)‖₂ ≤ 2^(n−1)·n·‖f‖₂), polynomial time, and the one-coefficient-at-a-time version. This is W2a's ground.

**For W2c:**
- **Their bivariate theory is for F_q(t),** not ℚ(x); BLSSW 2004 carries the approach to characteristic 0 or large characteristic.
- **Three lemmas still help over ℚ(x):** Lemmas 3.1, 3.4 and 4.2 have proofs that do not depend on the characteristic (our reading). The handoff's §6.2 step 4 uses them as a cheap check at the precision Lecerf 2010 already needs: a kernel of dimension 1 proves irreducibility; a 0/1 basis with exact products is the factorization; anything else goes to Lecerf's system. This answers our own Q1 alternative without lifting further; whether further lifting pays is left in Q1.

### Mignotte. An inequality about factors of polynomials. *Math. Comp.* 28 (1974) 1153–1157

**What it states:**
- **Theorem 1:** |a_d|·∏|zᵢ| over the roots outside the unit disk is at most ‖P‖₂ (improving Mahler's L(P)).
- **Theorem 2:** for Q₁⋯Q_m·R = Q over ℤ, ∏L(Qⱼ) ≤ 2^D·‖Q‖ with D = Σ deg Qⱼ, and a factor of degree j has |bᵢ| ≤ C(j, i)·‖Q‖.
- Examples against Zassenhaus's bounds: 1083 and 348 against up to 10¹⁰.

**For W2c:**
- **It is univariate only,** though Wang 1978 cites it for EEZ's bound B. A bound for factors in several variables is still open in the handoff's Q5; we wrote there our belief that the multiplicativity of the Mahler measure in several variables gives L(G) ≤ 2^(Σ deg_{xᵢ} G)·‖F‖₂, for the review to confirm.

### Javadi, Monagan. On factorization of multivariate polynomials over algebraic number and function fields. *Proc. ISSAC 2009*

**What it states:**
- **Wang's EEZ extended to algebraic function fields** (out of W2c's scope), implemented in Maple 13.
- **On bounds:** Abbott's thesis (1989) recommends lifting over ℚ rather than modulo p^l because the known bounds are poor. Their own way: lift modulo a word prime, then lift the integer coefficients by sparse interpolation (Algorithm 2) against a heuristic bound squared after each failure.
- **Good and lucky points** (Definitions 2 and 3): degree kept, square-free image, distinct prime divisors for the leading coefficient's factors (Algorithm 4, a gcd-only refinement of Wang's Algorithm N); lucky means the right number of factors, consistent leading coefficients, and no annihilated terms.
- **Example 8:** an irreducible polynomial whose image at an unlucky point, lifted modulo an unlucky prime, gives two factors.
- **Remark 3:** when two factors of the leading coefficient have the same norm, no point separates them; the fix substitutes xᵢ ↦ x₁ + cᵢxᵢ so that the leading coefficient in x₁ is constant.
- **Remark 6:** factor an image first; factor the leading coefficient only when the image is reducible.
- **Remark 8:** sparse interpolation for the Diophantine equations was always slower than the traditional method.
- **Benchmarks (Table 1):** their method is often as fast as a gcd of comparable size; lifting dominates when the factors have many terms.

**For W2c:**
- **Supports the draft's exact lifting over ℚ** for Lecerf (through Abbott's recommendation).
- **EEZ gains a modulus option** (word prime plus sparse p-adic lifting, capped at a proven bound by us), **a fallback** (the substitution of Remark 3), **a pitfall** (Example 8: only exact division counts) and **an ordering** already in the draft (Remark 6).

## Fourth batch: Lee's thesis (brought for decision 28)

### M. Lee. Factorization of multivariate polynomials. PhD thesis, TU Kaiserslautern, 2013 (Singular's factory)

Read: chapters 1, 4, 6.1 (the bound and lifting over ℤ), 6.2, 6.4, 7 (the remarks), 8, 9 and the conclusion. Skimmed: 6.3 (Lucks' sparse lifting), 10 (Newton polygons), 11 (benchmarks). Not read: chapters 2, 3 and 5 (preliminaries, square-free factorization, univariate factoring).

**What it states:**
- **The reduction (chapter 4):** multivariate to bivariate by a point a = (a₃…aₙ), then bivariate to univariate. Hilbertian points are dense over ℚ, so extraneous factors are rare from bivariate to multivariate (Zippel's count, Theorem 4.1); no effective Hilbert theorem is known for these substitutions. The point must keep the image square-free and the degrees in x₁ and x₂, because lifting cannot rebuild terms of higher degree; an irreducible image then proves the input irreducible. Example: f = 2x²y − x² + 6xy − 44y + 1 is irreducible, f(x, 0) = −(x − 1)(x + 1), f(x, 1) irreducible.
- **The bound (§6.1.3):** Gel'fond, as Lee states it: ‖f₁‖∞⋯‖f_r‖∞ ≤ (∏ₖ(nₖ + 1)/2^s)^(1/2)·2^n·‖f‖∞ with n the sum of the s partial degrees. Bivariate factors over ℤ are lifted modulo p^k > 2B.
- **Multivariate lifting (§6.2):** it assumes the bivariate and multivariate factors correspond one to one and that every factor's leading coefficient is known. Algorithm 6.8 lifts one variable at a time, imposing the known leading coefficients before each step, with Bernardin's error computation; Lee calls it essentially Geddes, Czapor and Labahn's Algorithm 6.4. Its Diophantine solver (Algorithm 6.7) recurses on the variables and is GCL's Algorithm 6.2.
- **Leading coefficients (§6.4):** imposing lc_{x₁}(F) on every factor (F times lc^(r−1)) destroys sparsity, so a small multiplier is wanted. Lee does not use Wang's method, which needs the leading coefficient factored and often large points (his example (x²y⁷ + 1)(64x³y³ + 7) needs the point 4). He uses Kaltofen's (1985c) instead: from the bivariate factors' leading coefficients, a square-free decomposition, a GCD-free basis, and Hensel lifting of its elements from R[x₂] to R[x₂…xₙ] as factors of sqrf(lc). Algorithm 6.11 returns a multiplier m and parts pᵢ with m·∏pᵢ = lc; it gives up (m = lc) when sqrf(l)(a) ≠ sqrf(l(a)), and "probably only a partial solution" in general. Heuristics 1–4 shrink m; the fourth is called "more error-prone".
- **The algorithms (chapters 8 and 9):** bivariate over ℚ by a univariate image, lifting modulo p^k and recombination (naive or BHKS's polynomial-time one, with Lemma 7.1's Newton-polygon bounds). Multivariate (Algorithm 9.2): a point with the image square-free, the degrees kept in every variable and the image primitive in x₁; the bivariate factors; Algorithm 6.11; the multiplier imposed; Lucks' sparse lifting tried first, then Algorithm 6.8; the primitive parts kept if each divides F, otherwise **"failure"**, which happens exactly when the bivariate and multivariate factors do not correspond. The fallback (factors made monic, lc(F) added as a factor, recombination) is "very inefficient".
- **The conclusion:** Lecerf 2010 "may improve our software in corner cases"; Newton-polygon methods preserve sparseness. **The benchmarks** include Fateman's f·(f + 1) with f = (1 + x + y + z)²⁰ + 1, (1 + x² + y² + z²)²⁰ + 1, (1 + x + y + z)³⁰ + 1 and (1 + x + y + z + s)²⁰ + 1.

**For W2c:**
- **Gemini's "true leading-coefficient distribution for free" is overstated.** Kaltofen's method needs no factoring of lc, but it is often partial, needs sqrf(l)(a) = sqrf(l(a)), and needs the one-to-one correspondence.
- **The hybrid can fail, so decision 26's fallbacks are needed.** Every result is still divided exactly, and a failure only moves to the next point or fallback.
- **The evaluation conditions are adopted** as stated: square-free images, degrees kept in every variable, the image primitive in x₁.
- **The lifting and its Diophantine solver are GCL's recursive algorithms 6.4 and 6.2,** confirming Gemini's Q3 answer.
- **The stress set gains** Lee's f = 2x²y − x² + 6xy − 44y + 1 (irreducible; linear in y, so the linear shortcut proves it first) and Fateman's f·(f + 1): with t = 1 + x + y + z, t²⁰ + 1 = Φ₈(t)·Φ₄₀(t) = (t⁴ + 1)(t¹⁶ − t¹² + t⁸ − t⁴ + 1), and t²⁰ + 2 is irreducible (Eisenstein at 2). A linear change of variables keeps irreducibility.

## Still not read

- S. Gao, Math. Comp. 72 (2003).
- Gel'fond's bound in a modern source, and a multivariate Mignotte bound (handoff Q5).
- J. A. Abbott's 1989 thesis (cited by Javadi and Monagan).
- The textbook chapters (Geddes, Czapor and Labahn, chapter 6; von zur Gathen and Gerhard, chapters 15–16).

The user brought the third batch as the last; the papers above stay unread unless the review leans on them.
