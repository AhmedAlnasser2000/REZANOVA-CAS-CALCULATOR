# Factoring over number fields with Trager's method and Belabas's relative van Hoeij — handoff for review (W2b)

Date: 2026-12-11. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository. We ask for suggestions, risks and better alternatives where they are relevant (§8). Please give real, checked citations, and say plainly when you are not sure.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters.
- **Its exact engine is in Rust** (`crates/rezanova-equation`). It runs compiled to WebAssembly in a Web Worker on web and desktop, and natively in tests. Its big integers are our own crate (`rezanova-bigint`): 64-bit digits natively, 32-bit digits in WebAssembly.
- **Phase 2** of the roadmap adds the machinery the solver lacks, in waves W1–W6. **W2 is "the algebra and CAD speed spine",** in five gates:
  1. W2a, the factoring base (merged, §2);
  2. **W2b, number fields (this handoff);**
  3. W2c, several variables;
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
2. **Deterministic and identical everywhere:** the same output, and the same work count, natively and in WebAssembly, with 64-bit and 32-bit digits. No hardware floating point may influence a result. Fixed seeds only.
3. **Our own code only.** No outside crates or libraries, not even in tests. Other systems (PARI/GP, Giac, SymPy, Maxima) are run as separate programs for cross-checks and never decide anything.
4. **A deterministic work budget, not time.** Every step charges a context (`Ctx`). The page's budget is 2·10¹⁰ units. A run that exhausts it ends with a typed "stopped", never a partial or guessed answer.
5. **No heuristic decides an answer.** Heuristics may choose only speed. Every result is proven or checked exactly.
6. **Schanuel's conjecture is never assumed.**
7. **Time is measured and published, never a grade or a limit.**

## 2. What W2a built (merged 2026-12-11)

Factoring in one variable over ℤ, in `crates/rezanova-equation/src/core/algebra/`:
- **Two LLLs:**
  - an exact integral LLL (Cohen, Algorithm 2.6.7), δ = 0.99, keeping the Gram determinants d_k;
  - L² (Nguyen–Stehlé) on a multiprecision float of our own, at 2d + 64 bits.

  The exact one measured faster on every lattice we tried (up to 4.5 times on S₇), so it is the default; L² stays as an option.
- **The certified cut:** the last basis vectors are dropped when their Gram–Schmidt norm exceeds the bound on the true factors' vectors. It is decided exactly from the d_k, or by interval Gram–Schmidt with an exact fallback.
- **Van Hoeij's recombination,** after Hart–van Hoeij–Novocin (ISSAC 2011):
  - columns are coefficients of the logarithmic derivative (CLDs), fed from both ends, with an LLL and a cut after each;
  - the CLD bound is n·‖f‖₁, derived for W2a: for a true factor g, (f/g)·g′ = Σ f/(x − α), and each coefficient of f/(x − α) is at most ‖f‖₁;
  - lifting is lazy, to exactly the p^a each step needs;
  - every partition is proved by exact division.
- **The large path,** for polynomials with more than R = 18 modular factors at the usual three primes:
  1. deflation f(x) = g(x^q);
  2. ten primes, with Musser's degree sets (proving irreducibility when only degrees 0 and n remain);
  3. Zassenhaus at the best prime if r ≤ R, else van Hoeij.
- **A factorization cache** for one run.

**Measured** (work units, native time): S₆ (degree 64, r = 32) in 3.8·10⁷ units (0.37 s) and S₇ (degree 128, r = 64) in 4.9·10⁸ units (4.2 s); Zassenhaus stops on the budget for both.

**The reusable parts for W2b:**
- `hensel_lift_exponent(ctx, f, factors, p, a)`, which lifts modular factors over ℤ/p^aℤ to exactly p^a;
- `lll_integral` and the cut, on any integer lattice;
- the recombiner's partition check;
- `factor_q`, factoring over ℚ with all of the above.

## 3. Today's code for polynomials with algebraic coefficients

These polynomials come from Equation's parameters: after a parameter is specialized to an algebraic number, the remaining polynomial in y has algebraic coefficients.

**Their representation.** f = Σ cᵢyⁱ, where each coefficient cᵢ is either a rational or one algebraic number as a `RootOf`:
- a minimal polynomial over ℤ (irreducible, primitive, positive leading coefficient);
- an isolating interval (real) or a certified disk (complex);
- a canonical key.

So f = (1 + √2)y² + √2·y − 3 has two generators, 1 + √2 and √2, with different minimal polynomials, although both generate ℚ(√2).

**One generator** (`core/decision/number_field_zeros.rs`), dynamic evaluation in K = ℚ(γ) = ℚ[z]/(m):
1. the norm N(f) over ℚ;
2. N factored over ℚ with `factor_q`;
3. for each irreducible factor h of N, G = gcd(f, h) in K[y] (Euclid; inverses in K by the extended gcd with m);
4. h is square-free, so at each root θ of h exactly one of G and h/G vanishes. Certified disks of G(θ) and (h/G)(θ) are refined until one excludes 0, which decides whether θ is a zero of f.

This is exact and needs no lower bound. It applies only when every non-rational coefficient has the same canonical key.

**Several generators** (`core/decision/univariate.rs::zeros_of` with `algebraic_coefficients.rs::norm_polynomial`):
1. **The norm over the tensor product** A = ⊗ₖ ℚ[z]/(mₖ):
   - multiplication by f(x₀) is Σ x₀ⁱ·M(cᵢ), with Kronecker products of companion matrices;
   - N(x) = det(Σ xⁱ·M(cᵢ)), by determinants at x = 0..D and exact interpolation.

   Its degree is n·∏dₖ (n = deg f, dₖ = deg mₖ). That is larger than n·[K:ℚ] whenever the generators are related. In the example above it is 8, where 4 would do, and every further generator of ℚ(√2) doubles it again.
2. **N is factored** over ℚ, and the roots of each factor are isolated.
3. **Each root is kept or dropped by `vanishes_at`:** certified disks of f(θ) are refined until they exclude 0 or fall below Liouville's lower bound for a nonzero value. The bound's precision grows with the product of all the degrees involved.

The same `norm_polynomial` feeds CAD's fibers (`cad/fiber.rs`). That use is not part of W2b.

**Nothing factors a polynomial over a number field today.** There is no maximal order, no integer factoring beyond what `factor_q` needs, and no Galois group code.

## 4. W2b: the project owner's decisions (2026-12-11)

1. **Both methods are built, and the faster is kept by measurement,** as W2a did with the two LLLs:
   - **Trager's method:** the norm with a square-free shift, factored over ℚ by W2a's `factor_q`, then gcds in K[y];
   - **Belabas's relative van Hoeij:** lifting modulo a prime of degree one, and a lattice with [K:ℚ] integer columns per CLD, on W2a's LLL, cut and recombiner.
2. **The wiring:** a library function `factor_over_k`, and Equation's zeros of polynomials with algebraic coefficients:
   - several generators go to one field through a primitive element;
   - they are then split exactly by the one-field route, which replaces the tensor-product norm and the Liouville filter in `zeros_of`.

   CAD's fibers stay for W2e or W3.
3. **This review comes before any code.**

## 5. The draft design

New modules in `crates/rezanova-equation/src/core/algebra/`:

**`number_field.rs`:** K = ℚ[z]/(μ), μ monic irreducible over ℚ.
- Elements are integer polynomials in z with one common denominator.
- It provides the field operations, the inverse by the extended gcd with μ, and division, gcd and square-free part in K[y].
- The norm N_{K/ℚ}(F) = Res_z(μ(z), F(y, z)) is computed by evaluation at y = 0..D and exact interpolation, as today.
- Every operation charges `Ctx`.

**`primitive_element.rs`:** the field ℚ(γ₁, …, γₖ) of the coefficients, built incrementally:
1. θ₁ = γ₁.
2. For each next generator, θⱼ = θⱼ₋₁ + cⱼ·γⱼ, with cⱼ = 1, −1, 2, −2, … tried in that fixed order. θⱼ is computed as a `RootOf` by the existing exact arithmetic on algebraic numbers:
   - a resultant candidate polynomial;
   - `factor_q`;
   - the root inside the image of the operands' regions, picked by refinement.
3. γⱼ is written in ℚ(θⱼ) as the root of the gcd of mⱼ(y) and μⱼ₋₁(θⱼ − cⱼ·y) over ℚ(θⱼ), where μⱼ₋₁ is θⱼ₋₁'s minimal polynomial. If the gcd is not linear, θⱼ is not primitive and the next cⱼ is tried. The earlier generators are rewritten in θⱼ.

The result is μ = θ's minimal polynomial and each coefficient cᵢ as a polynomial in θ. Each γᵢ = Pᵢ(θ) is checked exactly: μ divides mᵢ(Pᵢ(z)), and a certified disk of Pᵢ(θ) lies in γᵢ's isolating region.

**`trager.rs`:** for square-free f ∈ K[y]:
1. shift by s = 0, 1, −1, 2, … until N(f(y − sθ)) is square-free over ℚ;
2. factor N with `factor_q`, which takes W2a's large path when N has many modular factors;
3. take gᵢ = gcd(f(y − sθ), Nᵢ(y)) in K[y], and shift back.

The proof: N(gᵢ) = Nᵢ is irreducible over ℚ, so gᵢ is irreducible over K (Trager 1976); lc(f)·∏gᵢ = f is checked exactly.

**`relative_van_hoeij.rs`:** after Belabas (2004), for square-free f ∈ K[y]:
1. **Integrality:** θ′ = ℓθ, with ℓ the leading coefficient of μ's primitive integer form, so θ′ is an algebraic integer. f is made primitive with coefficients in ℤ[θ′].
2. **The prime:** a word-size prime p, taken in a fixed order, with:
   - a simple root r of μ′ mod p (a prime 𝔭 = (p, θ′ − r) of degree one);
   - p ∤ disc(μ′), and lc(f) nonzero mod 𝔭;
   - f mod 𝔭 square-free.

   Several such 𝔭 are sampled; the one with the fewest modular factors is kept, and degree sets are intersected as in W2a.
3. **Lifting:** r is lifted to a root r_a of μ′ mod p^a by Newton's method. f's image in (ℤ/p^aℤ)[y] under θ′ ↦ r_a is lifted with W2a's `hensel_lift_exponent`.
4. **The lattice:**
   - each CLD of a lifted factor is an element of ℤ/p^aℤ, standing for an element of O_K modulo 𝔭^a;
   - its d = [K:ℚ] integer columns come from an LLL-reduced basis of 𝔭^a, the ℤ-module generated by p^a and θ′^j − r_a^j;
   - the true factors give 0/1 vectors whose CLD parts are small in that basis.

   Columns are fed gradually, with W2a's `lll_integral` and cut.
5. **The partition check:** for each part, the product of its lifted factors mod 𝔭^a is mapped back to K coefficient by coefficient, by nearest-plane rounding against the reduced basis of 𝔭^a, after multiplying by a denominator bound. Each candidate is proved by exact division in K[y]; otherwise lifting continues.

**`factor_over_k(ctx, K, f) -> Vec<(KPoly, multiplicity)>`:** square-free decomposition in K[y], then the method in `Factoring` (a new field, `nf: NfMethod { Trager, RelativeVanHoeij }`), with the default set by measurement.

**The zeros (decision 2):** coefficients with several generators go to one field through `primitive_element.rs`. Then f ∈ K[y] takes one of two routes, both measured:
- **(a) Today's route:** factor N(f) over ℚ, take gcds in K[y], decide each root by disks. This is Trager's step 3 without the shift.
- **(b) Factor first:** factor f over K. For each irreducible g, N(g) is a power of one irreducible polynomial over ℚ, so its square-free part h needs no factoring over ℚ. The roots of h are then decided by disks of g and h/g, as today.

Either way, the Liouville filter is no longer used for these zeros. `sign_at` and `vanishes_at` stay unchanged elsewhere; an exact zero test (Strzeboński) is W2e's.

**The correctness argument we intend to rely on:**
1. **The primitive element is proven:** θ's root is isolated from its conjugates, and each γᵢ = Pᵢ(θ) is checked exactly (μ divides mᵢ(Pᵢ), and Pᵢ(θ) lies in γᵢ's isolating region).
2. **Every factor is proven** by exact division in K[y], and the product is checked.
3. **Every factor's irreducibility is proven:**
   - for Trager, by N(gᵢ) = Nᵢ being irreducible over ℚ;
   - for Belabas, by the partition argument of W2a, carried over K: every true factor is a union of parts, and each part divides f exactly.
4. **The zero assignment is exact:** h is square-free and h = g·(h/g) in K[y], so exactly one of them vanishes at each root of h.
5. **LLL only finds a short basis.** Its quality affects speed, never the result.

**Tests planned:**
- **A stress set with factorizations known by construction:**
  - x⁴ − 10x² + 1 over ℚ(√2) and over ℚ(√3);
  - Swinnerton-Dyer polynomials over ℚ(√2, √3), where they split;
  - xⁿ − 1 over ℚ(ζₘ);
  - products of polynomials proven irreducible over K;
  - non-monic f, and θ not an algebraic integer;
  - norms with many modular factors.
- **Differential tests:** Trager against Belabas, and both against the zeros found by dynamic evaluation.
- **A measurement test,** in work units and native time per method, from which the project owner decides which method stays.
- **Every recorded engine output byte for byte unchanged,** and the same digests natively and in WebAssembly.

## 6. What we already know we will need later (context only)

- **W2c, several variables:** Hensel lifting in several variables needs univariate factoring at a good evaluation point, possibly over K.
- **W2e or W3, CAD's fibers:** the same tensor-product norm is used there and would move to the primitive element later.
- **W4:** composed sums (Bostan–Flajolet–Salvy–Schost) may build these norms and minimal polynomials smaller and faster. Factoring them stays W2's.
- **W5:** the simplifier, including radical forms, may want factoring over K.

## 7. Out of scope for this review

- Several variables, F4, CAD's speed (later W2 gates). Comments are welcome only where they change W2b's design.
- Maximal orders, class groups, units and Galois groups, unless you think one is needed for W2b (Q4 asks).
- Any outside library or code, including PARI's, FLINT's, Magma's or NTL's. Their published descriptions and papers are welcome.
- Any heuristic that would decide an answer, and timing limits.

## 8. Questions

Q1. **Trager's method:**
- Is s = 0, 1, −1, 2, … a sound deterministic search, and what bound on the number of bad s is proven?
- What is the cheapest exact square-free test of N: a modular test first, then gcd(N, N′) over ℚ?
- Is the resultant by evaluation and interpolation the right way to compute N at degree n·d, or would subresultants or a multimodular resultant be better?
- How should lc(f) ∈ K and denominators be handled?

Q2. **The primitive element:**
- Is the incremental construction in §5 right, and is the linear gcd for γⱼ sound for every good cⱼ? What bounds the number of bad cⱼ?
- When the generators are related (√2 and 1 + √2), the candidate polynomial has degree ∏dₖ and is factored over ℚ. Is it better to factor mⱼ over ℚ(θⱼ₋₁) instead, using W2b's own factoring (a tower), so that every step has the true degree?
- Does a defining polynomial with small coefficients matter much for either method? Is there a reduction that needs no maximal order and no integer factoring?

Q3. **Belabas's relative van Hoeij:**
- **The prime:** is a prime of degree one the right choice, and how many should be sampled? Can degree sets from several 𝔭 prove irreducibility early, as Musser's do over ℤ?
- **Lifting:** is lifting f's image in (ℤ/p^aℤ)[y] under θ′ ↦ r_a with an ordinary Hensel lift over ℤ/p^aℤ sound for every degree-one 𝔭 with p ∤ disc(μ′)?
- **The CLD bound over K:** for each complex embedding σ, the CLDs of f^σ are bounded as over ℤ. How does that bound turn into a bound on the coordinates in a reduced basis of 𝔭^a (through T₂, or each embedding separately), and what scaling of the columns keeps the cut provable?
- **The lattice:** its exact form (r + d·columns), whether 𝔭^a's basis should be LLL-reduced for T₂ or for the plain ℓ² norm on ℤ[θ′] coordinates, and the target precision a.
- **Reconstruction:** recovering each coefficient in K from its residue mod 𝔭^a by nearest-plane rounding. Is that sound once a exceeds the bound, and how does the denominator enter?

Q4. **Denominators without the maximal order:**
- Monic factors of a polynomial with coefficients in ℤ[θ′] have coefficients in O_K, which may be larger than ℤ[θ′]. Which multiplier d with d·O_K ⊆ ℤ[θ′] is sound without factoring disc(μ′): disc(μ′) itself, or something smaller?
- How much does a loose d cost in practice, through a larger a and a larger lattice?
- Is a partial maximal order (only small primes) worth it here?

Q5. **Which method should win where:**
- in terms of [K:ℚ], deg f, the number of modular factors of N against those of f mod 𝔭, and coefficient sizes;
- what published measurements show (Belabas 2004; Belabas, van Hoeij, Klüners, Steel 2009; others);
- whether "Trager with van Hoeij on the norm", which is what W2a now gives us, closes much of the gap.

Q6. **The zeros:**
- For finding zeros only, is factoring over K (route b) worth it against today's route (a)? When does avoiding the factoring of N win?
- Is our argument that N(g) is a power of an irreducible polynomial for irreducible g, so that its square-free part needs no factoring, right as stated?
- Is there a cheaper exact way to assign the roots of h to g than refining disks of g and h/g?

Q7. **A stress set from the literature:** which polynomials do published benchmarks for factoring over number fields use (Belabas 2004, BHKS 2009, Trager 1976, Encarnación, Langemyr–McCallum, others)? Please give exact definitions or sources, so that we can derive their factorizations independently.

Q8. **Pitfalls reported for implementations** (PARI, Magma, FLINT, NTL, Maple), as papers or documented descriptions, never code. Examples: primes dividing the index [O_K : ℤ[θ]], non-integral defining polynomials, large T₂ of θ, unbalanced factor degrees, precision loss in the reconstruction.

Q9. **Reuse of W2a:** is anything in W2a's design wrong for W2b's lattices, which are larger (dimension r + d·columns) and have entries of size p^a? For example the exact LLL's choice, δ, the cut, the lifting schedule, or the cache.

Q10. **Anything we missed** that a careful implementer would add to W2b, within the rules of §1.

## 9. How to answer

- Number your answers by question (Q1–Q10), plus any additional points.
- Give real, checked citations: authors, title, venue, year, and a DOI or arXiv number.
- Say plainly when you are not sure, and separate what a source states from your own recommendation.

## 10. References we already use (please correct any that are wrong)

- B. M. Trager. Algebraic factoring and rational function integration. *Proc. SYMSAC '76,* ACM, 1976, 219–226.
- P. J. Weinberger, L. P. Rothschild. Factoring polynomials over algebraic number fields. *ACM Trans. Math. Software* 2 (1976) 335–350.
- A. K. Lenstra. Factoring polynomials over algebraic number fields. *Proc. EUROCAL '83,* LNCS 162, Springer, 1983, 245–254.
- R. Loos. Computing in algebraic extensions. In *Computer Algebra: Symbolic and Algebraic Computation* (Buchberger, Collins, Loos, eds.), Springer, 1982, 173–187.
- H. Cohen. *A Course in Computational Algebraic Number Theory.* GTM 138, Springer, 1993, §3.6.2 (factoring over number fields) and §2.6 (LLL).
- K. Belabas. A relative van Hoeij algorithm over number fields. *J. Symbolic Comput.* 37 (2004) 641–668.
- K. Belabas, M. van Hoeij, J. Klüners, A. Steel. Factoring polynomials over global fields. *J. Théor. Nombres Bordeaux* 21 (2009) 15–39.
- M. van Hoeij. Factoring polynomials and the knapsack problem. *J. Number Theory* 95 (2002) 167–189.
- W. Hart, M. van Hoeij, A. Novocin. Practical polynomial factoring in polynomial time. *ISSAC 2011,* 163–170.
- D. R. Musser. On the efficiency of a polynomial irreducibility test. *J. ACM* 25 (1978) 271–282.
