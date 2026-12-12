# W2c: evaluation of Gemini's outside review

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-11. Input: Gemini's review of `docs/architecture/equation/w2c-several-variables-handoff.md` (`gemini-review.md` in this folder).

**How each point was checked:**
- **The mathematics** by hand (sketches below).
- **The claims about today's code** against `core/cad/region.rs` and `core/cad/decompose.rs`.
- **The sources** against the twelve papers the user brought (`literature-notes.md`). Claims resting on any other source are marked **source not read**. No DOI could be checked: doi.org is outside this environment's network allowlist. Two match the papers themselves: Lecerf 2007's is printed on its first page, and Mignotte 1974's is its file name.

**Verdict:**
- **Its first correction is right and is a real improvement:** lifting and the kernel modulo one word prime, with rational lifting only when the polynomial factors. It is adopted.
- **Its second is not a bug in today's code:** `cad/region.rs` already handles a vanishing c₂, and orders the roots by c₂'s sign.
- **Its third is right:** a fixed absolute cap per factorization, not a share. Adopted.
- **Its fourth, the bivariate-Lecerf + EEZ hybrid for three or more variables, changes the owner's decision 22.** It goes to the owner.
- **Most answers are adopted.** Eleven claims are corrected (§3). Three items go to the owner (§4).

## 1. The four corrections

| # | Claim | Checked | Outcome |
|---|---|---|---|
| A1 | Lift the fibre's ℚ-factors modulo a word prime p ∤ lc_y(F)(0)·Res(F(0, y), F_y(0, y)) directly in F_p[[x]][y], build D(Gᵢ) mod p and take the kernel there. t = 1 proves irreducibility with no rational lifting. Only when t > 1 lift the t recombined groups over ℚ and check the product | **Correct.** With p ∤ c(0), the monic ℚ-factors fᵢ of F(0, y)/c(0) lie in ℤ_(p)[y] (Gauss's lemma over the local ring ℤ_(p)). With p ∤ Res, F(0, y) mod p is square-free of full degree, so the fᵢ mod p are pairwise coprime; they need not be irreducible mod p. Hensel lifting in ℤ_(p)[[x]][y] then inverts only c(x), a unit since c(0) is one, and uses Bezout cofactors that exist over ℤ_(p). By the uniqueness of the lifted factors, these are the ℚ[[x]] lifts, and their reductions are the lifts of the fᵢ mod p in F_p[[x]][y]. Division by F inverts only c(x). So every Gᵢ and D(Gᵢ) is p-integral, and the modular kernel contains the reduced μᵢ: t_p ≥ r. Rebuilding the t groups' products ∏_{j∈S_k} fⱼ by lifting over ℚ gives ∏_{j∈S_k} Fⱼ by the same uniqueness, so Algorithm 3's check is unchanged. **One overstatement:** the condition on p is sufficient, not "necessary and sufficient"; necessity is neither true in general nor needed. | **Adopt.** It replaces the draft's exact lifting of all s factors over ℚ. |
| A2 | The quadratic closed form divides by zero on a cell where c₂ ≡ 0; dispatch on c₂ = 0, on a negative discriminant, and flip the root order when c₂ < 0 | **Not a bug in today's code.** `section_bound` (`cad/region.rs:220–275`) first lowers the degree to the top coefficient that does not vanish at the parent cell's sample. A vanishing c₂ gives the linear form −c₀/c₁; a double root gives −c₁/(2c₂); the sign of √D is (index 1 ? −1 : 1)·sign(c₂), which orders the roots for either sign of c₂. A negative discriminant cannot occur on an existing section, which is a real root. The factors W2c adds go through the same code. | **No change.** A test pins the c₂ ≡ 0 case for a factor W2c produces. |
| A3 | A share of the remaining budget makes outputs depend on unrelated earlier work; use a fixed absolute cap per factorization | **Correct,** and our draft's "a fixed share of the run's budget" was ambiguous. With a fixed absolute cap, a stop on the cap keeps today's path, while running out of the whole run's budget is a run stop, as everywhere else. | **Adopt.** The cap's value is set by measurement on the stress set and the profile, and approved with the measurement. |
| A4 | Lecerf 2007's change to (H) is the wrong bridge to n ≥ 3; use a bivariate image factored by Lecerf 2010, then EEZ lifting (Lee 2013), with Lecerf 2007 only as a fallback for dense inputs | **The diagnosis is ours too** (handoff §6.3: the two 7-variable resultants become out of reach). **The hybrid's certificate holds** (our argument): a lifted factor that divides F exactly is a true factor; its bivariate image is an irreducible factor of the image with its x₁-degree kept, and F is primitive in x₁, so it is irreducible. A bivariate image is far less likely than a univariate one to have extraneous factors (Hilbert irreducibility with one fewer specialized variable). **Overstated, now that Lee 2013 is read** (`literature-notes.md`): the bivariate factors feed Kaltofen's leading-coefficient method, which needs no factoring of lc_x(F) but is often partial (a multiplier m stays, imposed on every factor), needs sqrf(l)(a) = sqrf(l(a)), and needs the bivariate and multivariate factors to correspond. Lee's Algorithm 9.2 returns "failure" when they do not. | **To the owner** (§4, decision 22 changes). |

## 2. Answers Q1–Q11

| Q | Answer | Checked | Outcome |
|---|---|---|---|
| Q1 | Our reading of Lecerf 2010 confirmed; exact ℚ lifting is sound but its denominators grow; the modular kernel argument is sound; BHKS's three lemmas hold in characteristic 0; do not lift past x^(d_x + 1) | **Correct.** The cancellation of c_A in (F/A)·A_y and the x-degree bound d_x for (c/c_A)·A match Proposition 6's proof. The three lemmas' proofs (Φ a polynomial by valuations; Newton polytopes of products are Minkowski sums and a derivative shifts by (−1, 0); 0/1 basis with exact products) use no characteristic. The denominator growth estimate is the review's own, unverified, and moot after A1. | **Adopt:** A1's modular lifting, BHKS's check at x^(d_x + 1), no further lifting. |
| Q2 | Our certificate for Lecerf 2007's Algorithm 2 is sound; (H) is needed inside Lecerf 2007; the hybrid (Lee 2013); three to five lines before Algorithm 1 | **The certificate and the need for (H) are consistent with the paper** (Lemma 3's proof uses (H) for the homogeneity). The ">99.9% with three to five lines" figure is unsupported: Corollary 7's bound (d − 1)(2d − 1)/\|S\| says nothing useful for small coordinate sets (§3 item 10). | See A4. |
| Q3 | Fallback order: imposed leading coefficient with subsets, then Lecerf or Javadi–Monagan's substitution; Kaltofen's method not needed. Wang's Lemma with extraneous factors: each true factor's group still receives exactly its leading coefficient's factors; TRUEFACTORS must take primitive parts. The bound after imposing: see Q5. The Diophantine equations: Geddes–Czapor–Labahn's recursive solver | **The pigeonhole argument checks** (our sketch): for each Fᵢ, condition (2)'s prime pᵢ divides no earlier Fⱼ(a) nor Ω·δ, and distributing in reverse order removes the later ones first. Within the group of image factors of one true factor G_k, the copies of Fᵢ assigned are at most the pᵢ-valuation count, which is e_{k,i}; summing over groups gives eᵢ = Σ_k e_{k,i}, so every group gets exactly e_{k,i}. Individual image factors inside a group can still be assigned wrongly, so they lift to non-polynomials and exact division catches them. **The primitive part in TRUEFACTORS** is right. **The recursive solver** is the variable-by-variable approach Wang himself calls promising (Wang 1978, §6). Lee 2013 (read) confirms that his solver is Geddes, Czapor and Labahn's Algorithm 6.2 and his lifting their Algorithm 6.4. The claim that it "avoids factorial denominators" is unverified: Geddes, Czapor and Labahn, **source not read**. | **Adopt** the order (imposed leading coefficient with subsets first; Javadi–Monagan's substitution second, within the factorizer's cap) and a recursive, variable-by-variable solver. Distribution divides out each assigned copy (Q9.2). |
| Q4 | The subresultant gcd will not bottleneck W2c; Brown's modular gcd or EEZ-GCD when measurement flags it | **Consistent with the profile** (0.06%). Brown 1971 and Wang 1980: **source not read** (both are standard). | **Adopt** "measure first". |
| Q5 | Gel'fond's bound is in Gel'fond 1960 and Lang 1983. A multivariate Mahler bound: \|g_i\| ≤ ∏ₖ C(deg_{xₖ} G, iₖ)·‖F‖₂ and ‖G‖₁ ≤ 2^(Σ deg_{xₖ} G)·‖F‖₂ (Mahler 1962; Beauzamy, Bombieri, Enflo and Montgomery 1990). After imposing lc_x(U), each factor divides lc_x(U)·U, so its bound is M(lc_x(U))·M(U) with degrees deg lc + deg U | **The bound checks** (our sketch from four facts): the coefficient inequality \|g_i\| ≤ ∏ C(dₖ, iₖ)·M(G) (Mahler 1962 by the review; the univariate case is Mignotte 1974's Lemma 3); M is multiplicative; M(H) ≥ 1 for a nonzero integer H, by Jensen's formula in the last variable and induction on the leading coefficient; M(F) ≤ ‖F‖₂ by Jensen's inequality and Parseval. **The imposed-lc bound checks:** for G \| U, (lc U/lc G)·G divides lc(U)·U. Gel'fond, Lang, Mahler and Beauzamy et al.: **source not read.** Lee 2013 (§6.1.3, read) states Gel'fond's inequality as ∏‖fᵢ‖∞ ≤ (∏ₖ(nₖ + 1)/2^s)^(1/2)·2^n·‖f‖∞, of the same size as the Mahler bound and sharper than Wang–Rothschild's e^M. "Strictly tighter than Gel'fond's" holds coefficient by coefficient for our shapes (C(d, ⌊d/2⌋)·√(d + 1) ≤ e^d per variable) but is not a theorem we checked in general. | **Adopt** the Mahler bound for EEZ's modulus, and the imposed-lc form. Lecerf with A1 needs no bound. |
| Q6 | Lecerf 2010 for two variables; EEZ or the hybrid for 3–4 variables; deflation and a sparse image screen for the 7-variable resultants. A stress set | **Predictions, to be measured** (decision 22). **The stress set has errors** (§3 items 4–6). The usable additions: S₄(x + y) (correct, but trivial for any method that factors fibres over ℚ); Gao's (y² − x)² − 2(x + 1)² (irreducible over ℚ: by our check, it has exactly two conjugate factors y² − x ∓ √2(x + 1) over ℚ(√2), each irreducible; Gao 2003 **source not read**); products of dense random bivariate polynomials of bidegree (8, 8); ∏ₖ₌₁⁶(y − kx − 1) + 1 as a cross-check only (no known factorization). | **Measure.** Add the usable cases. |
| Q7 | Equational constraints need curtain detection (Davenport, Nair, Sankaran and Uncu, ISSAC 2023); the closed form only with c₂ ≠ 0 | **Today's code already detects curtains:** lifting reports a nullified constraint factor and the decomposition is recomputed with the full projection (`cad/decompose.rs:505–518`). With W2c, E is the set of irreducible basis factors dividing the constraint, and the same check applies to each. The 2023 paper: **source not read.** The closed form: see A2. | **No change.** |
| Q8 | Exact over ℝ and ℂ; a parameter content means a two-branch case split if the refusal is ever lifted | **Correct.** | **Keep** today's refusal. |
| Q9 | Pitfalls: factor fibres over ℚ; distribute repeated factors one copy at a time; coefficient swell in ℚ lifting; Javadi–Monagan's Example 8; errata (Zippel's analysis corrected by Monagan–Tuncer; Lazard's proof gap closed by McCallum, Parusiński and Paunescu) | **Mostly correct.** The swell item misattributes its sources (§3 item 7). Zippel's erratum: **source not read.** The Lazard item matches McCallum, Parusiński and Paunescu (read). | **Adopt** the checks. |
| Q10 | Falling back to today's path is sound in all three places; a fixed absolute cap | **Correct** (see A3). | **Adopt.** |
| Q11 | Two shortcuts: multivariate deflation and a sparse image screen. Lecerf 2010 for n = 2; EEZ (fed by a bivariate Lecerf image) for n ≥ 3. DOIs | **Deflation needs a second factoring step** (§3 item 8). **The screen** is already the irreducible-image step; the resultants are already `RPoly` (§3 item 9). DOIs: not checked (doi.org unreachable), except Lecerf 2007's and Mignotte 1974's. | **To the owner:** deflation (§4). |

The review's §2, "superior machinery":
- **Convex-dense bivariate factorization** (Berthomieu and Lecerf, Math. Comp. 81, 2012; Weimann, arXiv:2501.06028) and **Newton-polytope irreducibility tests** (Ostrowski; Gao 2001): **sources not read.** A shift does destroy a sparse Newton polygon, but the draft tries b = 0 first. Deciding whether a polygon is integrally decomposable is not cheap in general, so only simple sufficient criteria would be cheap. **Deferred** (§4).
- **The hybrid:** A4.
- **Brown–McCallum's projection and curtain-safe constraints:** W2e's, recorded for its handoff.
- **F4SAT and msolve:** W2d's, recorded for its handoff (msolve is a library; only its papers are usable under rule 3).
- **Chen and Monagan's sparse Hensel lifting** (CASC 2020): deferred with Monagan–Tuncer (decision 22).

## 3. Corrections to the review

1. **A2 is already handled** in `cad/region.rs` (see A2).
2. **Curtain detection is already in place** in `cad/decompose.rs` (see Q7).
3. **The condition on p in A1 is sufficient, not necessary.**
4. **Wang's example is misquoted.** Its leading coefficient is 4yz²(y + z)²(y − z), not 4z²y²(y² − z²): the factors' leading coefficients are y² − z², 4(y + z) and yz² (Wang 1978, pp. 1219–1220 and 1225). The polynomial is usable from its factors.
5. **y⁴ + 4x⁴ + 1 is not in the class it is listed under.** At x = 1 its image y⁴ + 5 is irreducible over ℚ, so it does not split at every specialization. Its projective curve Y⁴ + 4X⁴ + Z⁴ is smooth, so it is absolutely irreducible and stays so modulo most primes. It remains a valid irreducible case. (x + y)⁴ + 4 does factor, by Sophie Germain's identity.
6. **Javadi and Monagan's Remark 3 does not transfer to ℤ.** It concerns factors of the leading coefficient with equal norms over a number field. Over ℤ, Wang shows suitable points exist. The review's example ((y² + 1)x + 1)((2y² + 2)x + y) has leading coefficient 2(y² + 1)², one repeated factor, not an inseparable pair; and (y² − 1)(y² + 1) fails at some points (y = 2, 3) but not all (y = 4 gives 3, 5, 17).
7. **Q9's coefficient-swell item misattributes its sources.** Javadi and Monagan report Abbott recommending lifting over ℚ because modular bounds are poor; neither reports swell in ℚ lifting. A1 stands on its own proof.
8. **Deflation needs a second step.** Factors of G with F = G(x₁^{q₁}, …) must be factored again after substitution (x² − 1 = G(x²) with G = X − 1 irreducible). In the review's example, x⁷ + p − 1 and x⁷ + p − 4 are each irreducible by the linear-in-p shortcut: two steps, not one.
9. **The 7-variable resultants are already `RPoly`** in today's projection; the danger was the shear (H), not the representation. The irreducible-image step evaluates them as they are.
10. **"Three to five lines catch over 99.9%" is unsupported** (Q2).
11. **The hybrid's free leading-coefficient distribution is overstated** (A4; Lee's §6.4 and chapter 9, read after the owner's decision 28): Kaltofen's method is partial in general, and the hybrid can fail.

## 4. For the owner (decided 2026-12-11; spec decisions 26–28)

1. **Three or more variables (changes decision 22).** The options:
   - **The hybrid:** a bivariate image factored by Lecerf 2010, lifted by EEZ; against plain EEZ from a univariate image; Lecerf 2007 not built (EEZ's imposed leading coefficient with subsets already guarantees termination). Our recommendation.
   - **The hybrid with Lecerf 2007's Algorithm 1 as a dense fallback** (the review's).
   - **Decision 22 as it stands** (Lecerf 2007's lines against EEZ).
2. **Shortcuts:** multivariate deflation (exact, with the second factoring step) now; the Newton-polytope test and convex-dense factorization deferred.
3. **Lee 2013:** the hybrid is now the review's central suggestion and rests on that thesis, which we have not read.

**The owner's answers:**
- **Three or more variables:** "Hybrid + Lecerf 2007 fallback" (decision 26). The review's option over our recommendation: Lecerf 2007's Algorithm 1 stays as a certified fallback for dense inputs.
- **Shortcuts:** "Deflation only (Recommended)" (decision 27).
- **Lee 2013:** "I'll bring it (Recommended)" (decision 28). The hybrid's leading-coefficient step waits for it.
