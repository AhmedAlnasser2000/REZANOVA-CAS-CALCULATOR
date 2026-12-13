# W2e literature notes (decision 69: read before the handoff)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


The sources the user brings, in seven batches of five (user, 2026-12-12), are read in full and noted here before the handoff is written. Numbers are those of `sources.md`. Each note gives:
- what the paper does;
- what bears on W2e's five questions;
- whether it fits the ground rules (exact results, deterministic, no heuristic deciding an answer, Schanuel never assumed);
- what to ask the reviewers.

## Batch 1 (2026-12-12): positive dimension, and the RUR's definitions

### 31. Decker, Greuel, Pfister, "Primary decomposition: algorithms and comparisons" (Springer 1999; 38 pp., read in full)

- **What it is:** Singular's `primdec.lib` explained. The paper covers splitting tools (Lemma 1), radicals (Krick–Logar, Algorithm 1; Eisenbud–Huneke–Vasconcelos, Algorithms 2–4), equidimensional hulls (Algorithms 5–7) and zero-dimensional primary decomposition in general position (Definitions 15–18, Theorem 20, Algorithm 8). It also covers minimal associated primes (Algorithm 11), the algorithms of Gianni–Trager–Zacharias (13) and Shimoyama–Yokoyama (16), normalization (17) and characteristic sets (Ritt–Wu, Algorithms 19–21). Section 3 times 34 examples over 𝔽₃₂₀₀₃.
- **For Q5 (the route nearest our code): Lemma 4 and Algorithm 5.**
  - Take u, a maximal independent set modulo the leading ideal L(I) (the set 𝒳_I^< is computable from leading terms alone).
  - A Gröbner basis for a block order u ≪ x∖u is then a basis of the zero-dimensional extension IK(u)[x∖u].
  - With h the lcm of its leading coefficients in K[u], the contraction is I : h^∞, and I = (I : h^∞) ∩ ⟨I, h^N⟩. One recurses on ⟨I, h⟩, of higher codimension.

  Today's triangular route finds free targets U from a lex basis and refuses everything else. This splitting is its natural generalization: every piece is zero-dimensional over ℚ(u), which our zero-dimensional machinery could then describe.
- **Our answers describe the set, not the multiplicities.** So minimal associated primes, or an equidimensional radical decomposition, are enough; full primary decomposition (embedded components) is not needed. Their table shows that Cyclic-4 (example 14) is not radical: it has two one-dimensional components and six embedded zero-dimensional ones. The minimal primes alone describe its solution set.
- **General position (Theorem 20) is the shape lemma:** a lex basis {x₁ − f₁(xₙ), …, fₙ(xₙ)}. When it fails, the paper makes a random coordinate change, which "destroys sparseness" (Remark 21). Our rules need the choice from a finite, checked family instead, as the RUR's separating element is chosen (note 33 below).
- **Remark 23:** a radical zero-dimensional ideal is prime when some I ∩ K[xᵢ] has an irreducible element whose degree equals dim K[x]/I. That test is cheap with our univariate factoring.
- **Experience:** "use factorization as often as possible, since usually the Gröbner bases computations are the hardest part" (factorizing Buchberger). The characteristic-set method suffers from factorization over extension fields; Gianni–Trager–Zacharias suffers when coordinate changes are needed. No single strategy wins.
- **Fit:** exact and deterministic once the coordinate changes come from a checked family. Over ℚ, the primes need factoring over ℚ(u) and its algebraic extensions (W2b, W2c).
- **Ask:** does an equidimensional decomposition by Lemma 4 recursion, with factoring, suffice to describe the solution set of systems like Cyclic-4 over ℂ and ℝ, or are regular chains better at our sizes?

### 32. Lecerf, "Computing the equidimensional decomposition of an algebraic closed set by means of lifting fibers" (J. Complexity 19, 2003; read in full)

- **What it is:** an incremental, probabilistic algorithm (Kronecker solver, Magma). Each equidimensional component is encoded by a lifting fiber: a Noether position M, a point p in the free variables, a primitive element u, its minimal polynomial q and a parametrization v. Deflation (Lec02) handles multiple components; a minimization removes redundant ones (§4). Over ℚ, it solves modulo a random prime, then lifts p-adically (§5.4).
- **Monte Carlo, by its own statement:** "we do not know how to detect the cases of failure" (§1.1). Good choices form a Zariski-open set. It cannot decide answers under our rules; it could be a speed path only if an exact check follows. Which exact check certifies an equidimensional decomposition is a question for the reviewers.
- **For Q1 and Q4: the Kronecker parametrization** q′(T)·yⱼ = wⱼ(T) (equation 1; Proposition 1). Its coefficients lie in the polynomial ring R, not the fraction field, with total degree at most deg W. For zero-dimensional systems, that is the gᵥ/g′ form our solver keeps. It supports keeping that form in the verifier too, instead of inverting g′ modulo f.
- **Ask:** is any part of it usable deterministically, for example its incremental intersection with a final exact membership check?

### 33. Rouillier, Roy, Safey El Din, "Finding at least one point in each connected component of a real algebraic set defined by a single equation" (J. Complexity 16, 2000; read in full)

- **The RUR, as defined in §2.**
  - **Definition (Proposition 2.1):** f_u, g₀, gᵢ, with multiplicities.
  - **Separating elements come from a fixed finite family,** U = {X₁ + jX₂ + … + j^(k−1)X_k : j = 0 … kD(D−1)/2}, so the choice is deterministic. Our `univariate` already walks this family (a⁰, a¹, …).
  - **The check** (ChecksepElement): u separates exactly when the degree of the square-free part of the minimal polynomial of u equals #Z(S), the Hermite form's rank. That is our check.
  - **All the RUR's coefficients follow from the traces Tr(uⁱ·Xⱼ),** i = 0…D. An optimized modular computation is in Rouillier 1999 (source 1).
  - **The radical case:** when the ideal is radical, the RUR is "expressing the coordinates Xᵢ with respect to K[u]" by inverting the matrix of 1, u, …, u^(D−1). That is the inverted form our verifier uses.
  - **The ARUR,** with g̃₀ = f′, is the Kronecker form again.
- **For Q5 over ℝ: critical points of the distance to a point A.**
  - **Algorithm 1:** P = 0 with grad P ∥ AM is zero-dimensional for a good centre A, and then it meets every connected component of the real hypersurface.
  - **Choosing the centre:** it is found by exhausting boxes [0…d]^k with an exact dimension test (change-center). That is deterministic, every choice checked exactly.
  - **An infinite singular locus** is handled by one infinitesimal ε (P − ε), bounded roots through a normalized RUR and well-separating elements (Lemmas 4.2–4.6, deterministic family U′), and a fixed precision ε^p (§5.3).
  - **Several equations** reduce to one by a sum of squares, which doubles the degrees (§1).
- **Fit:** exact and deterministic: every random choice is replaced by a search with exact checks. It is the one real method in this batch that meets our rules as written.
- **Ask:** is the distance-function method (or its successors) the right way to decide which real components of a positive-dimensional answer are non-empty, at our sizes?

### 34. Safey El Din, Schost, "Polar varieties and computation of one point in each connected component of a smooth real algebraic set" (ISSAC 2003; read in full)

- **What it is:** for a radical, equidimensional, smooth V, the zero-dimensional sections W_{n−j} ∩ π_{j−1}^{−1}(p_{j−1}) of the polar varieties meet every connected component of V ∩ ℝⁿ, compact or not (Theorems 1–2). The complexity is polynomial in an intrinsic degree δ (Theorem 3).
- **Probabilistic:** it needs a generic change of coordinates A with property P(A), the properness of the projections on the polar varieties. The paper does not check P(A); it holds on a Zariski-open set. Its hypotheses (smooth, equidimensional, radical) also need a decomposition first.
- **Fit:** only with an exact check of P(A); Jelonek's properness test is cited, not used.
- **Ask:** can P(A) be certified exactly and cheaply, or should the distance function (33) be preferred for that reason?

### (Not on the list) Bernasconi, Mayr, Mnuk, Raab, "Computing the dimension of a polynomial ideal" (TU München, 2002; read in full)

- **What it is:** a polynomial-space algorithm for the dimension. It tests each set of variables Y for independence by a homogeneous linear system of exponential size, using Brownawell's degree bound (Theorem 4). It is theoretical.
- **The practical method** is the size of a maximal independent set modulo the leading ideal, which is Kredel–Weispfenning (source 30, cited as [KW88]) and Decker–Greuel–Pfister's 𝒳_I^<. Source 30 itself has not been brought yet.

### What batch 1 settles for the handoff

- **Q5 has three families.**
  1. Gröbner splitting by independent sets (Gianni–Trager–Zacharias, Lemma 4): deterministic with factoring, and the nearest to our code.
  2. Triangular sets and regular chains (Lazard, Kalkbrener, Aubry–Lazard–Moreno Maza, Chen–Moreno Maza): later batches.
  3. Lifting fibers (Lecerf): fast but Monte Carlo.

  Over ℝ, the distance function (33) is deterministic; polar varieties (34) need a certificate for their coordinate change.
- **Q1 and Q4:** two independent sources (Lecerf's Kronecker parametrization; the RUR's ARUR) describe the derivative form gᵥ/f′ as the natural one. Our verifier's inverted form is the one with large coefficients (Gate 0: up to 17 times the bits).

## Batch 2 (2026-12-12): triangular decompositions

### 25. Lazard, "A new method for solving algebraic systems of positive dimension" (Discrete Appl. Math. 33, 1991; read in full)

- **Representation:**
  - **Triangular sets** (Definition 3.2): weakly triangular, reduced, normalized, square-free and primitive. Variables are algebraic (the main variable of some fᵢ) or transcendental (free).
  - **Prime ideals** correspond one to one with towers, each described by a unique triangular set (Proposition 3.3). The ideal is T : H^∞, with H the product of the leading coefficients (Proposition 3.4).
  - **The quasi-component** is W(T) = V(T) ∖ V(H) (Definition 4.2). **Every algebraic set is a finite union of quasi-components,** irredundantly and uniquely into irreducible ones for a fixed variable order (Theorem 4.3).
- **It is a good parametrization of the answer:** choose transcendental variables freely, away from the zeros of the leading coefficients, and algebraic ones as roots of their polynomial (§4). That is the shape of our parametric solution sets (free parameters, values, constraints), generalized to several nonlinear levels.
- **Computation:** incremental (intersect, augment), with the D5 principle. It splits when a zero-divisor appears, with subresultant gcds modulo a triangular set. There is no coordinate change and no factoring in extensions. Redundant components are removed by an inclusion test (Procedure 7).
- **Limits:** not implemented, no proofs, complexity unknown, procedures "far from optimized" (§6).
- **Fit:** exact and deterministic.

### 29. Gianni, Trager, Zacharias, "Gröbner bases and primary decomposition of polynomial ideals" (J. Symbolic Comput. 6, 1988; read in full)

- **Tools:**
  - block orders give contractions (Proposition 3.1);
  - intersections, quotients and saturations come from one extra variable (Corollary 3.2);
  - I·K[x] ∩ R[x] is the saturation by the product of a basis's leading coefficients (Proposition 3.7, Corollary 3.8 and the remark after it).
- **Zero-dimensional:**
  - **Dimension zero is read from leading terms** (Proposition 5.2, Corollaries 5.3–5.4).
  - **Primality is decided on a lex basis** (Propositions 5.8–5.9): every gᵢ must be irreducible modulo the lower part.
  - **A deterministic decomposition by factoring modulo the lower primes** (Proposition 6.1, algorithm ZPD), with no coordinate change.
  - **"General position" is the shape lemma** (Definition 7.2). Algorithm ZPDF changes coordinates at random and checks the result (Corollary 7.3), retrying on failure, so it is Las Vegas; ZPD remains as the deterministic fallback.
- **Positive dimension** (§8, field case):
  - I = (I : s) ∩ (I, s) with s a power of the leading coefficients' product (Lemma 8.1, Proposition 8.2).
  - All computations stay over fields such as K(xᵢ) (Corollary 8.4, remark).
  - (I, s) has lower dimension, and one recurses on it. This is Decker–Greuel–Pfister's Lemma 4 at its source.
- **Radicals** commute with the reduction (§9). In dimension zero over a perfect field, Seidenberg's lemma gives √I = (I, g₁, …, gₙ), with gᵢ the square-free part of the univariate fᵢ(xᵢ) ∈ I. That is an alternative to our Hermite rank for distinct-solution counts, and needs eliminants.
- **Fit:** deterministic (ZPD), or Las Vegas with a check (ZPDF). Both fit the rules if the coordinate changes come from a fixed, checked sequence. It needs factoring over finitely generated fields (W2b, W2c).

### 28. Chen, Moreno Maza, "Algorithms for computing triangular decomposition of polynomial systems" (J. Symbolic Comput. 47, 2012; read in full)

- **Two kinds of decomposition** (§3):
  - **Kalkbrener:** V(F) = ⋃ of the closures of W(Tᵢ), the generic zeros.
  - **Lazard–Wu:** V(F) = ⋃ W(Tᵢ), every point.

  **An exact solution set needs Lazard–Wu.**
- **Regular chains:**
  - The initial of each polynomial is regular modulo the saturated ideal below it.
  - sat(T) is unmixed of dimension d, the number of free variables (Proposition 5).
  - Membership in sat(T) is prem(p, T) = 0 (Proposition 1, after Aubry–Lazard–Moreno Maza): no Gröbner basis is needed.
  - Regularity is a nonzero iterated resultant (Proposition 4).
- **Regular GCDs from one subresultant chain:**
  - Subresultants specialize well, corner cases included (Theorems 4–5).
  - The first subresultant whose principal coefficient is regular is a regular gcd (Theorem 6).
  - **The recycling theorem** (Theorem 7): Intersect(p, T) needs the subresultant chain of p and t only once.
- **Expression swell** (§6):
  - Iterated resultants carry large powers of the initials' resultants (Theorem 8, a Poisson product formula).
  - The normalized chain T̃ (initials 1) gives only the useful part. It is computed by evaluation and rational interpolation with the Bézout bound (Propositions 10–11).
  - The result is up to 50 times smaller and about 1,000 times faster (§6.5, over 𝔽_p).
- **Algorithms** (Appendix A): Triangularize (incremental), Intersect, Regularize, RegularGcd, IntersectFree, IntersectAlgebraic, CleanChain, Extend.
- **Experiments** (Appendix B, Maple's RegularChains):
  - the Kalkbrener decomposition beats Gröbner plex bases on positive-dimensional systems;
  - Lazard–Wu is slower but complete;
  - outputs are far smaller than Gröbner bases.
- **Fit:** exact, deterministic, no factoring needed (D5). **The natural Q5 candidate for "describe every point".**

### (Not on the list) Li, Moreno Maza, Schost, "Fast arithmetic for triangular sets: from theory to practice" (J. Symbolic Comput. 44, 2009; read in full)

- **Multiplication modulo a zero-dimensional monic triangular set:**
  - multiply, then reduce by Cook–Sieveking–Kung (precomputed power-series inverses of the reversed Tᵢ, by Newton iteration);
  - cost K·4ⁿ·δ_T·log δ_T·log log δ_T, against 2ⁿ·δ_T² for the plain recursive method (Theorem 1);
  - quasi-linear when every Tᵢ is univariate (Theorem 2, deformation).
- **Practice** (§4): the fast method pays from degree about 150 in one variable, but from 3–5 in the higher variables. It is far faster than Magma, Maple and AXIOM over 𝔽_p.
- **For us:**
  - The verifier's substitution and `same_root` reduce modulo the same f again and again. Precomputing f's reversed inverse and using fast division would serve every such reduction (Gate 0: Horner steps modulo f dominate `same_root`).
  - Tower arithmetic (W2b, W2d) could use the same idea.
  - Over ℚ the cost is coefficient growth, so this matters most in a modular setting (decision 66).

### (Not on the list) Bächler, Gerdt, Lange-Hegermann, Robertz, "Algorithmic Thomas decomposition of algebraic and differential systems" (arXiv:1108.0817, 2011; algebraic part read in full, differential part read for what it changes)

- **Simple systems** (Definition 2.2): triangular, with initials nonzero and every polynomial square-free on every solution of the lower part. Equations and inequations are both allowed.
- **A Thomas decomposition** is a **disjoint** decomposition into simple systems (Definition 2.4). Over each solution of the lower part, the number of complex roots is constant: the fibration structure (§2.3).
- **The algorithm** (Algorithm 2.25) works through Reduce, InitSplit, ResSplit, ResSplitGCD, ResSplitDivide and ResSplitSquareFree, all on subresultants. It has a selection strategy (Definition 2.22) and a termination proof.
- **Example 2.5** splits ax² + bx + c = 0 into four cases. That is exactly the "cases with conditions" form our parametric answers (`ParamCase`) already use.
- **Benchmarks** (§4.5): RegularChains is generally faster in positive dimension, which the authors attribute to strict square-freeness. Factoring over ℚ is vital: AT2, with factoring off, is much slower.
- **Fit:** exact and deterministic. Its strength is a **disjoint**, case-by-case answer with inequations handled natively (our exclusions today add an extra variable instead); its cost is the strict square-freeness splits.

### What batch 2 settles for the handoff

- **Q5 has three exact families at our scale:**
  1. Gröbner splitting by independent sets (Gianni–Trager–Zacharias: deterministic, near today's code);
  2. Lazard–Wu regular chains (Lazard 1991; Chen–Moreno Maza 2012: factorization-free, implemented and fast);
  3. the Thomas decomposition (disjoint cases, closest to our `ParamCase` answers).

  Lifting fibers (Lecerf) stay a Monte Carlo speed path at most.
- **Over ℝ,** every family describes complex points. Which real parts exist needs real root counting along the fibers, which is CAD-like (W3) or critical points (Rouillier–Roy–Safey El Din).
- **To ask:**
  - which of the three suits answers that must list every point, over ℂ and over ℝ;
  - whether regular GCDs over our W2d lazy fields (dynamic evaluation, the D5 principle) carry over directly.

## Batch 3 (2026-12-12): Gröbner bases with signatures

### 21. Eder, Faugère, "A survey on signature-based algorithms for computing Gröbner bases" (J. Symbolic Comput. 80, 2017; read in full)

- **One framework, RB (§7, after Eder–Roune 2013), covers every known signature algorithm** (F5, F5C, G2V, GVW, AP, SB and others). It is set by three choices:
  - the module order: position over term, degree then position, or Schreyer's order (`lt-pot`);
  - the rewrite order: `add` (the newest element) or `rat` (the smallest signature-to-lead-term ratio);
  - the order of the pairs: increasing signature.
- **The two criteria:**
  - the syzygy criterion: a signature divisible by a known syzygy's signature, the Koszul ones included (Lemma 6.1);
  - the singular criterion: keep one element per signature (Lemma 6.2).
- **What the choices give:**
  - `rat` gives the minimal signature basis (Corollary 7.3);
  - for a regular sequence under position over term, no S-pair reduces to zero (Corollary 7.1).
- **How they relate to Buchberger's criteria** (§12): the chain criterion is contained in the rewrite criterion; the product criterion is not always (Eder 2014).
- **With linear algebra** (§13: F4/5, F4-RB): rows are sorted by signature and eliminated **without row swaps**, which rules out part of Faugère–Lachartre's elimination (an open problem, §15).
- **Experiments** (§14): Singular, over 𝔽₃₂₀₀₃, counting operations rather than time.
  - Schreyer's order needs the fewest reductions and operations, and the module order matters most.
  - `add` and `rat` come out nearly equal on large inputs.
  - Affine inputs reduce to zero more often under position over term.
- **For us:**
  - **Every result is over a finite field.** Over ℚ, signatures would sit inside the modular algorithm of decision 66, with the exact check after.
  - Signature algorithms can carry the full module representation, so each basis element comes with its cofactors in terms of the inputs (G2V; GVW's strong Gröbner bases, §11.5; Sun–Wang 2011c recover them from signature–polynomial pairs). That is the certificate our verifier rebuilds in `groebner_tracked`. Gate 0 measured it at 130 times the plain basis on Heart and 226 times on Boon. **Question for the handoff (Q2):** can a signature run give the cofactors more cheaply than tracking every reduction, or is there a cheaper certificate of ⟨G⟩ = ⟨F⟩?

### 20. Roune, Stillman, "Practical Gröbner basis computation" (ISSAC 2012; read in full)

- **The algorithm:** SB, which is RB with `rat`. The number of S-pairs it reduces is fixed by the final basis and the initial module of syzygies (Theorem 6).
- **What makes an implementation fast:**
  - **divisor queries:** kd-trees with divmasks; a plain monomial list is 10 to 100 times slower, or never finishes;
  - **the S-pair queue:** an "S-pair triangle" that stores one integer per pair;
  - **terms during reduction:** a hashed geobucket, heap or tournament tree;
  - **signature comparisons:** done on stored integers ranking the signature-to-lead-term ratios;
  - **"base divisor" criteria:** they eliminate up to 71% of pairs before the signature criterion runs.
- **Timings modulo 101 (Table 1), with their plain Buchberger "A" for comparison:**

| Case | Magma | FGb | Singular | SB | "A" |
| --- | --- | --- | --- | --- | --- |
| Katsura-10 | 0.5 s | 1.9 s | 7.6 s | 2.8 s | 22.9 s |
| Katsura-11 | 3.5 s | 13.2 s | 63.1 s | 18.4 s | 253 s |

  On hcyclic8, Macaulay2's F4 takes 12.5 s and SB 111.5 s.
- **Conclusion:** on inputs where reduction dominates, F4-style reduction is what makes Magma and FGb fast. Good monomial data structures win where there are many variables and a large basis (yang1, mayr42).
- **For us:** Gate 0 did not count S-pairs, zero reductions or divisor queries in our Buchberger. The first measurement of the basis build should, so that "criteria", "data structures" and "linear algebra" can be told apart before choosing.

### (Not on the list) Faugère, "A new efficient algorithm for computing Gröbner bases without reduction to zero (F5)" (report version 1.2 of the ISSAC 2002 paper; read in full)

- **The method:**
  - **Incremental:** bases of (fₘ), then (fₘ₋₁, fₘ), and so on.
  - **Each polynomial carries a signature,** the leading term of its representation.
  - **Two criteria:** the "new criterion" (a signature divisible by a leading term of the previous basis, so the trivial syzygies fᵢfⱼ − fⱼfᵢ) and the rewritten criterion.
- **No reduction to zero for a regular sequence** (Corollary 3). The proofs are sketched. The survey (§10) records that the termination argument (Theorem 2) was wrong and was repaired only in 2012–2014 (Galkin; Pan et al.; Eder–Roune).
- **Timings:** homogeneous input, small primes. It is about ten times faster than F4 on Katsura; only a little faster on Cyclic; poor on overdetermined systems.
- **For us:** the original F5 is the precursor. The survey's RB formulation is the one to build from, if any.

### (Not on the list) Dönch, "Characterization of relative Gröbner bases" (J. Symbolic Comput. 55, 2013; read in full)

- **The setting:** relative Gröbner bases, taken with respect to two term orders, for dimension polynomials of difference-differential modules.
- **What it adds:**
  - symmetry in the two orders (Lemma 8);
  - preservation under a change of orders that keeps every leading term (Theorem 10), the analogue of the walk's lemma (Collart–Kalkbrener–Mall, Lemma 2.2);
  - a characterization through a possibly non-Noetherian monoid ring (Theorem 12);
  - an example where Zhou–Winkler's method does not terminate and no relative basis exists (Example 14).
- **For us:** nothing to build. It only confirms that the walk rests on that cone lemma (source 22, still to bring).

### (Not on the list) Kim, Paek, Kim, Byon, "An algorithm for computing Gröbner basis and the complexity evaluation" (arXiv:1507.03217, 2015; read in full)

- **The proposal:** among the possible reducers of a leading term, pick the one whose multiplied second term is smallest. It claims a cost of order m·n·N(D,n)⁴ against n·N(D,n)⁵ for Buchberger and F5B.
- **Why it adds little:**
  - The counts are step tallies with a coarse bound, and there are no experiments.
  - The new reduction drops F5B's conditions on the reducer (signature, syzygy and rewritten checks), on which F5B's correctness rests.
  - A reducer may legitimately be chosen by another rule only among the reducers the signatures allow (survey, Property 13.2 (c), which notes the cost in extra S-pairs).
- **For us:** a reducer-choice rule affects speed only, never answers, so it would not break the ground rules. But nothing here shows it helps. Not a basis for the build.

### What batch 3 settles for the handoff

- **Q3 (F4 or modular Buchberger) is a question about one prime.** Every timing read so far is modulo a small prime. Over ℚ, any of these runs inside decision 66's multi-modular algorithm with its exact check. What is left to choose is what runs per prime:
  - Buchberger with Gebauer–Möller (today's);
  - a signature algorithm (SB or RB with `rat` and Schreyer's order);
  - F4-style linear algebra, with or without signatures.

  Separately, there are the data structures (divmasks, kd-trees, heaps or geobuckets).
- **To ask:**
  - which of these suits affine systems over ℚ of our size (Katsura-8, Cyclic-7, ipp, D1), given the modular frame;
  - whether signatures pay off once Gate 0's other walls are gone;
  - and, for Q2, whether a signature run's representations can replace the verifier's tracked cofactors.
- **Still needed for Q3:** F4 itself (19), Traverso's trace (18), and the modular papers (14–17).

## Batch 4 (2026-12-12): modular methods and their checks

### 17. Idrees, Pfister, Steidel, "Parallelization of modular algorithms" (arXiv:1005.5663v2; J. Symbolic Comput. 46, 2011; read in full)

- **modStd** (Singular's `modstd.lib`):
  - compute bases modulo several primes;
  - keep the primes whose leading monomials agree with the majority (`deleteUnluckyPrimesSB`);
  - lift by the Chinese remainder theorem and the Farey (rational reconstruction) map;
  - run a cheap test modulo a fresh prime (`pTestSB`);
  - then run the exact check over ℚ, adding primes until it passes.
- **Theorem 2.4 is the key result:** if
  - G ⊆ ℚ[X] is a Gröbner basis of ⟨G⟩,
  - I ⊆ ⟨G⟩, and
  - LM(G) = LM(Gₚ) for one prime p not dividing a denominator of the input,

  then I = ⟨G⟩. Here Gₚ is a Gröbner basis of Iₚ, the input reduced mod p.
  - **Correction (after Gemini's review, `review-evaluation.md`): this holds for homogeneous input only.** For inhomogeneous input it is false: I = ⟨y − 2x, y − 7x − 1⟩ with G = {1} and p = 5 meets every hypothesis. The proof's step from the leading monomials to the homogenized ideal modulo p fails when solutions go to infinity modulo p.
  - Arnold (source 16) proved it for homogeneous ideals. This paper proves it for any global ordering and inhomogeneous input, through weighted homogenization and Hilbert functions. Our grevlex is global.
  - **So ⟨G⟩ ⊆ I needs no cofactors.** It follows from one basis computed mod p, with the same leading monomials.
  - **This bears directly on Gate 0's candidate D.** Our verifier proves ⟨G⟩ ⊆ I with a basis that tracks every input's cofactor. That basis is 130 times the plain one on Heart (99% of the run) and 226 times on Boon (93%), and it is where Eco-8 stops.
- **Cost of the exact check** (Tables 1–2, Singular 3-1-2):
  - Homogenized Cyclic-7 takes 3,436 s with the check and 52 s without. The check is "G is a Gröbner basis of ⟨G⟩" (S-pairs over ℚ) plus "I ⊆ ⟨G⟩".
  - Cyclic-8 is 8,271 s against 7,929 s without it.
  - Plain `std` runs out of memory on Cyclic-8. On Paris-ilias13 it takes 37,734 s against 1,159 s for modStd.
- **Without the check, the result can be wrong.** A footnote shows Magma V2.16 returning a wrong basis for Cyclic-5 with the constant replaced by a product of all primes below 2³². This supports decision 66's exact check.
- **Zero-dimensional associated primes** (§3):
  - Take a random linear form r. Its minimal polynomial F is computed modulo primes and lifted, then checked exactly: F(r) ∈ I and no proper factor of F(r) is in I.
  - Lemma 3.6 shows three routes to F are the same: elimination (Eisenbud–Huneke–Vasconcelos), the shape lemma (Gianni–Trager–Zacharias), and the characteristic polynomial of multiplication by r (Monico). The last is our RUR's f.
  - The radical uses Seidenberg's lemma, here via Krick–Logar (Proposition 3.3).
  - The authors find the expensive step is the check F(r) ∈ I. Expanding F(r) as a polynomial is costly; evaluating it in the quotient by Horner with the multiplication matrix is an option to raise.
- **Fit:**
  - Choosing primes by majority vote, and the fresh-prime test, decide only which candidate goes to the check. The exact check decides the answer, so this fits decision 66.
  - **For the handoff (Q2):** is "Gröbner basis of ⟨G⟩, inputs reduce to zero, leading monomials equal to one basis mod p" the cheaper certificate we want? What does each part cost at our sizes? Theorem 2.4 removes the cofactors, but the S-pair check over ℚ remains, and here it dominates.

### (Not on the list) Hofstadler, Levandovskyy, "Modular algorithms for computing Gröbner bases in free algebras" (arXiv:2502.11606, 2025; read in full)

- **The setting:** noncommutative, where bases can be infinite and lucky primes may not exist at all (Example 22, Theorem 23). So the classical modStd fails there. They make it work with signatures:
  - compute the reduced strong Gröbner basis up to a signature σ modulo primes, matching elements across primes by signature;
  - define σ-lucky primes, of which only finitely many fail (Corollary 28);
  - choose primes by weighted majority vote;
  - reconstruct by the Chinese remainder theorem and the Farey map.
- **The check, which carries over to the commutative case and matters to us:**
  - **The cover criterion** (Gao–Volny–Wang; Theorem 36) decides that a candidate is a strong Gröbner basis from leading data alone, with no polynomial arithmetic.
  - **Proposition 39:** a candidate of polynomials with their signatures is the reduced signature basis if and only if two things hold. It satisfies the cover criterion, and each signature µ, reduced regularly by the candidate, gives back its polynomial up to a constant.
  - So the arithmetic of the check grows **linearly** with the size of the basis, against quadratically many S-pair reductions for Buchberger's criterion. It also proves membership in the input ideal without storing cofactors.
- **Results:** checking the cover criterion took under a second; the signature–polynomial correspondence took the rest. The check was under 15% of the run except becker-niermann (32%).
- **For the handoff (Q2 and Q3):**
  - A signature basis computed modulo primes and checked this way over ℚ could replace both the tracked cofactors and Buchberger's criterion in the verifier.
  - The commutative source of the cover criterion is Gao–Volny–Wang (Math. Comp. 85, 2016), not on our list.
  - Ask: does a signature run per prime (Q3), checked by the cover criterion over ℚ (Q2), beat plain Buchberger per prime with Theorem 2.4's check, at our sizes?

### (Not on the list) Moreno Maza, "Modular algorithms for computing triangular decompositions of polynomial systems" (invited-talk abstract; read in full)

- **The modular method** (Dahan, Moreno Maza, Schost, Wu, Xie, ISSAC 2005): decompose modulo a prime; convert to the canonical equiprojectable decomposition; lift it with Schost's techniques. It controls coefficient swell but not swell in the number of terms.
- **Where term swell comes from:** extraneous factors in iterated resultants (the Poisson formula: only the last factor is meaningful). The fix is the normalized chain, computed by evaluation and rational reconstruction (Chen–Moreno Maza 2012, batch 2).
- **New work:** a modular Intersect for one-dimensional quasi-components (Brandt et al., CASC 2023), with deterministic and probabilistic variants.
- **For dimension zero:** Lazard's Lextriangular applied to a lex Gröbner basis gives the triangular decomposition at negligible cost (Moreno Maza–Rioboo 1995).
- **For us:** this confirms that the Q5 candidates (regular chains) have modular versions. It adds nothing to build in dimension zero.

### (Not on the list) Suzuki, "Computing Gröbner bases within linear algebra and its implementation" (ISSAC 2009 poster; read in full)

- **The idea:** compute the basis as sparse linear algebra, with no explicit S-polynomials or reductions, choosing the term order as it goes. It is written in PARI/GP.
- **Results:** 1.5–9 s on toy systems with three unknowns, by the author's account slower than existing systems.
- **For us:** nothing to build.

### (Not on the list) Ma, "A new type of Gröbner basis and its complexity" (arXiv:2202.09493, 2022; read in full)

- **The method:** treat the least unknown x₁ as a parameter and compute over K[x₁], with pseudo-divisions. This gives a pseudo-eliminant.
- **Splitting the pseudo-eliminant:**
  - The part coprime to every multiplier is a true factor of the eliminant (Theorem 4.5).
  - The rest is handled over K[x₁]/(q), which may have zero divisors (Algorithm 5.7, Theorem 5.10).
  - The result is a decomposition I = (I + ⟨d⟩) ∩ ⋂ (I + ⟨θ_q⟩) (Theorem 6.7).
- **The claim:** O(m log² m log log m) word operations per S-polynomial against O(m⁶ log² m) for Buchberger's equivalent. This is per S-polynomial; there is no whole-algorithm bound, no implementation and no timings.
- **For us:** exact and deterministic, and close in spirit to dynamic evaluation (D5) over K[x₁]/(q). Too unproven to build on.

### What batch 4 settles for the handoff

- **Q2 now has two concrete candidates for the certificate of ⟨G⟩ = I without cofactors:**
  1. **Theorem 2.4 (Arnold; Idrees–Pfister–Steidel).** Needs: G is a Gröbner basis of ⟨G⟩ (S-pairs over ℚ), the inputs reduce to zero by G, and LM(G) equals the leading monomials of one basis computed modulo a prime.
  2. **The signature check** (cover criterion and Proposition 39). Needs: leading data, and one regular reduction per basis element over ℚ. It requires a signature basis.

  Both are proven and deterministic, and both fit the ground rules.
- **Decision 66's frame is the published one:** majority vote on leading monomials, Farey reconstruction, a fresh-prime pre-test, then the exact check.
- **Sources to add** (the user decides):
  - Gao, Volny, Wang, "A new framework for computing Gröbner bases" (Math. Comp. 85, 2016), the cover criterion;
  - Böhm, Decker, Fieker, Pfister, "The use of bad primes in rational reconstruction" (Math. Comp. 84, 2015).

## The arXiv fetches (2026-12-12): the quotient's linear algebra

### 8. Faugère, Mou, "Sparse FGLM algorithms" (arXiv:1304.1238; J. Symbolic Comput. 80, 2017; read in full)

- **The multiplication matrices are sparse even for dense input.** Most columns are unit vectors. For generic systems the share of nonzero entries in T₁ shrinks like √(6/(nπ))/d (Corollary 6.10), and building T₁ is free (Theorem 6.2).
- **Shape position, probabilistic (Algorithm 2):**
  - Berlekamp–Massey on the sequence ⟨r, T₁ⁱe⟩ for i < 2D gives a factor f̃₁ of the eliminant.
  - **If deg f̃₁ = D, then f̃₁ is the eliminant and the ideal is in shape position. The degree certifies it.** Otherwise the algorithm reports failure; it is never wrong.
  - The other coordinates come from D × D Hankel systems built from the same sequence.
  - Cost O(D(N₁ + n log D)) against FGLM's O(nD³), where N₁ is the number of nonzero entries of T₁.
- **Deterministic version** (Algorithm 3, Theorem 3.6): run Wiedemann with the unit vectors, piece the factors together by the Chinese remainder theorem, and return the lex basis of √I. Cost O(D(N₁ + D(log D log log D + n))).
- **General position:** Berlekamp–Massey–Sakata (Algorithm 4); it can fail, and failure is detected. The top-level Algorithm 5 is deterministic: it tries these in turn and falls back to FGLM.
- **Results:** implemented in C over ℚ and finite fields. Random13 (D = 8,192) changes order in 193.5 s, against 10,757 s in Magma and 19,820 s in Singular.
- **For us (Gate 0's candidate B, Q1):**
  - Our eliminant is a characteristic polynomial from D + 1 determinants, and the Hermite form costs O(D⁴).
  - For a separating t with deg = D, a Wiedemann sequence of M_t gives the same f in O(D·N) per prime or over ℚ. The degree check certifies it.
  - **For the handoff:** does this carry over to the RUR's gᵥ (the traces of v·tⁱ come from the same Krylov vectors)? Ask for the coefficient sizes over ℚ, against multi-modular computation.

### 9. Dumas, Pernet, Wan, "Efficient computation of the characteristic polynomial" (arXiv:cs/0501074; ISSAC 2005; read in full)

- **Over a finite field:**
  - LU-Krylov (Algorithm 2.2, Theorem 2.1) takes O(n³) operations by recursion on invariant subspaces. The random vector affects only speed, not the result.
  - The improved Keller-Gehrig branching algorithm takes O(n^ω log n).
  - Keller-Gehrig's third algorithm takes O(n^ω) for generic matrices and is faster than LU-Krylov from order about 1,500.
- **Over ℤ, deterministic:** a proven bound on the coefficients of the characteristic polynomial (Lemma 4.1: about (n/2)·log₂ n + log₂(B²) + 1.67 bits) fixes enough primes for the Chinese remainder theorem. No final check is needed, because the bound proves it.
- **Over ℤ, faster but Monte Carlo:** early termination (stop when the coefficients stop changing) is about 27% faster. The CIA algorithm (integer minimal polynomial, its factors, then multiplicities from one prime) is "quasi-Las-Vegas".
- **Results:** a dense integer matrix of order 400 takes 92 s deterministically, against 70 s in Magma and 74,970 s in Maple.
- **For us:**
  - Our characteristic polynomials over ℚ (the RUR's f, the eliminants) are D + 1 determinants plus interpolation, O(D⁴).
  - The deterministic multi-modular route, with the bound, fits the ground rules **without** a separate exact check. Early termination does not fit, unless it is followed by a check.
  - Our matrices have rational entries; clearing denominators scales the bound.

### 13. Berthomieu, Neiger, Safey El Din, "Faster change of order algorithm for Gröbner bases under shape and stability assumptions" (arXiv:2202.09226; ISSAC 2022; read in full, 10 pages)

- **The setting:** the ideal is in shape position, and its grevlex leading terms are "stable" (checkable from those terms, Lemma 2.2). Then the multiplication matrix by y can be read from the grevlex basis.
- **The method:**
  - The t basis elements whose leading term y divides form a t × t matrix P over K[y]. It is a compressed y·I − M (Corollary 5.4; Theorem 5.2 builds P from a border basis in general).
  - **The Hermite normal form of P contains the lex basis** {h(y), xᵢ − gᵢ(y)} (Theorem 4.1).
  - Cost Õ(t^(ω−1) D), against O(tD²) for Sparse-FGLM.
  - Shape position can be read from the degrees in a kernel basis, with a fallback to a slower method otherwise.
- **Results** (single-threaded, modulo a 30-bit prime): up to about five times faster than msolve's Sparse-FGLM on large instances. Change of order falls to about 10% of the solve, from 25–40%.
- **Over ℚ:** msolve runs F4 with a *tracer* modulo the first prime: it learns which rows reduce to zero and skips them modulo the other primes (Traverso's idea, source 18). Then it applies the Chinese remainder theorem.
- **For us (Q1):** shape position and stability are what a generic linear change of coordinates gives; we already choose a separating element from a fixed family. Ask whether, at our sizes (D up to a few hundred), this pays over Sparse-FGLM, or over the trace route of Q1.

### What the fetches settle for the handoff

- **Q1 (the quotient's linear algebra) now has three published replacements for our O(D⁴) determinants:**
  1. Wiedemann on the sparse multiplication matrix (Faugère–Mou), certified by the degree;
  2. LU-Krylov per prime, with Chinese remaindering under a proven coefficient bound (Dumas–Pernet–Wan), deterministic with no check;
  3. the polynomial-matrix Hermite form (Berthomieu–Neiger–Safey El Din), under conditions that can be checked.

  All three are exact. The first two fit the ground rules as they stand. The third does once its fallback is the current route.
- **To ask:** which one suits D ≤ ~250 with coefficients of hundreds to thousands of bits (Gate 0's shapes), and how each interacts with the RUR's gᵥ and with the Hermite form's traces.

## Batch 5 (2026-12-12): rational reconstruction and good primes

### 11. Wang, Guy, Davenport, "P-adic reconstruction of rational numbers" (SIGSAM Bull. 16(2), 1982; read in full, 2 pages)

- **RATCONVERT(c, m):** run the extended Euclidean algorithm on (m, c) and stop at the first remainder below √(m/2). The answer is v₃/v₂ if |v₂| < √(m/2), and otherwise none exists.
- **The proof is by continued fractions.** If a/b ≡ c (mod m) with |a|, |b| < √(m/2), then d/b lies within 1/(2b²) of c/m, so it is a convergent (Hardy–Wright, Theorem 184) and the iteration reaches it. That representation is unique.
- **A fix found later** (Collins–Encarnacion, recalled by Monagan, Remark 2): the output must also be checked for gcd(n, d) = 1, equivalently gcd(d, m) = 1. Otherwise an invalid fraction can come out, for example m = 12, u = 5.
- **For us:** this is the classical reconstruction behind decision 66. Under a proven bound it is deterministic.

### 10. Monagan, "Maximal quotient rational reconstruction: an almost optimal algorithm for rational reconstruction" (ISSAC 2004; read in full)

- **The general bound:** Wang's method with N = D = √(m/2) needs m > 2·max(|n|, d)². Any method with bounds N and D needs m > 2ND (Theorem 1, Wang–Guy–Davenport).
- **MQRR:** output rᵢ/tᵢ at the **largest** quotient q_{i+1} of the Euclidean run.
  - It rests on m/3 < q_{i+1}·|tᵢ|·rᵢ ≤ m (Lemma 1). That quotient is unique once |n|d < √m / 3 (Lemma 2).
  - With a threshold T = 2^c·log₂ m (c = 20 in Maple), it succeeds with high probability once m is a few bits longer than 2|n|d, and fails with high probability before that.
  - When numerators and denominators differ in size, this needs up to half the primes Wang's method needs. On numbers of the same size it saves little.
- **The success probabilities are heuristic** (the distribution of the largest quotient, Lemma 3, Tables 3–4). So MQRR decides only **when to try** the exact check; the check decides the answer. That fits decision 66.
- **Results:** Magma's fast reconstruction (half-gcd) takes 1–9 s on 50,000–200,000-digit moduli, against 6–98 s in Maple 9.
- **For us:** Gate 0's coefficients are unbalanced. The RUR's gᵥ/g′ against its inverted form, and the eliminants, run to hundreds to thousands of bits. So the number of primes depends on |n|d rather than on max(|n|, d)². Our bigint crate already has a digit-level Lehmer and a half-gcd (decision records 2b), which can serve the Euclidean run.

### (Not on the list) Pauer, "Gröbner bases with coefficients in rings" (J. Symbolic Comput. 42, 2007; read in full)

- **What it covers:** a tutorial definition of Gröbner bases over a commutative Noetherian ring R in which linear equations can be solved. It uses Trinks's ideal-of-leading-coefficients definition, rather than Buchberger's 1984 "strong" one.
  - Division (Proposition 2), the S-polynomial criterion through syzygies of leading coefficients (Proposition 9), and the algorithm (Proposition 10).
  - Reduced bases, unique once canonical generators and remainders are fixed in R (Definition 17, Proposition 19).
  - Over a PID, pairwise S-polynomials suffice.
- **For us:** background to source 15 (Pauer 1992, lucky ideals: bases over ℤ and ℤ_p decide which primes are lucky). Nothing to build.

### (Not on the list) Abbott, Bigatti, Robbiano, "Ideals modulo a prime" (arXiv:1801.06112v3, 2019; read in full)

- **Good primes:** p is σ-good for I if it divides no denominator of I's **reduced** σ-basis G_σ.
- **For a good prime:**
  - π_p(G_σ) is the reduced basis of the ideal it generates, with the same leading terms. Normal forms commute with reduction mod p (Theorem 2.1).
  - Reducing any generators F gives ⟨π_p(F)⟩ ⊆ I_(p), with equality when G_σ = F·M over ℤ_δ (Theorem 2.2).
- **A universal denominator ∆(I)** (the lcm over the finite Gröbner fan) makes "I mod p" independent of the order. It can be enormous: over 10^379,530 for a four-unknown example with nearly 37,000 cones.
- **Pauer-lucky for prim(F) implies good** (Proposition 3.1). The converse fails, for example 7 in Example 3.8.
- **Pauer-lucky for prim(G_σ) is equivalent to good** (Corollary 3.1). Arnold's homogeneous result is recalled: Pauer-lucky ⇔ Hilbert-lucky and good (Remark 3.3).
- **Detecting bad primes deterministically** (Theorem 4.1, Corollary 4.2):
  - Order the tuples of minimal leading terms lexicographically by σ.
  - A prime good for σ but bad for τ gives a tuple strictly **before** the true one.
  - So whenever a prime's tuple precedes another's, that prime is bad for certain. But no rule shows that the "best tuple seen" is good (Example 4.7).
  - Separately, a strictly smaller ideal gives a tuple strictly **after** (Corollary 4.1). So the two ways a prime fails push the tuple in opposite directions.
- **For us:**
  - **Decision 66's prime selection can be partly deterministic:** drop the primes whose tuples are provably bad, instead of a bare majority vote. The exact check still decides the answer.
  - The paper also cites Abbott, "Fault-tolerant modular reconstruction of rational numbers" (J. Symbolic Comput. 80, 2017), on reconstruction despite undetected bad primes. Not added; noted in case the reviews raise it.

### What batch 5 settles for the handoff

- **Reconstruction (decision 66):**
  - Wang–Guy–Davenport with a proven bound is deterministic.
  - Without a bound, MQRR decides when to try the exact check and saves up to half the primes on unbalanced coefficients.
  - Bad primes are filtered by majority vote (Idrees–Pfister–Steidel; Hofstadler–Levandovskyy), or partly by Abbott–Bigatti–Robbiano's ordering of leading-term tuples, or tolerated (Böhm–Decker–Fieker–Pfister, source 36).
- **To ask:** which combination keeps the number of primes and the cost of the check lowest at Gate 0's sizes, given that the check (Theorem 2.4, or the cover criterion) is what decides the answer.

## Batch 6 (2026-12-12): coefficient sizes and duality

### 6. Dahan, Schost, "Sharp estimates for triangular sets" (ISSAC 2004; read in full)

- **The setting:** a zero-dimensional V over ℚ, or over K(Y) for parameters, whose lex basis is a triangular set T₁, …, T_n.
- **Theorem 1 (over ℚ):** the height of T_ℓ grows **quadratically** in V's intrinsic size, roughly h(V)·#V plus (#V)². Previous bounds were exponential. The rational form N_ℓ = D_ℓ·T_ℓ mod (T₁, …, T_{ℓ−1}) grows **linearly**, where D_ℓ is the product of ∂Tᵢ/∂Xᵢ. The same holds over K(Y) for degrees (Theorem 2).
- **The univariate case is the RUR's:** if X₁ separates, Tᵢ = Xᵢ − Pᵢ(X₁) has coefficients of size about h(V)·#V. **Qᵢ = Pᵢ·T₁′ mod T₁** has coefficients of size about h(V) alone. That is Rouillier's and Kronecker's rational form, "dramatic reductions in bit-size" (citing Alonso et al. and Rouillier).
- **Measured:** P19's T_ℓ have numerators of 1,444–1,467 digits, against 94–117 for N_ℓ. Hawes is 1,560 digits against 78–118. Bershenko and J1J2J3 also shrink.
- **How to compute N_ℓ without T_ℓ:** compute modulo p, Hensel-lift, and stop once N_ℓ reconstructs (Conclusion).
- **This is the theory behind Gate 0's candidate A.** The verifier inverts the RUR to rᵥ = gᵥ·g′⁻¹ mod f, which is the Pᵢ form. Its coefficients were 13–17 times the solver's gᵥ/g′ (Reimer-4 133 → 2,253 bits; Katsura-5 110 → 1,411; Noon-3 77 → 785), which fits a quadratic size against a linear one.
- **For the handoff (Q1 and Q4):** keep every computation in the gᵥ/g′ form, including substitution and coordinate matching. This is now backed by a theorem, not only by Gate 0's numbers.

### 5. Bostan, Salvy, Schost, "Fast algorithms for zero-dimensional polynomial systems using duality" (AAECC 14, 2003; read in full)

- **Minimal polynomial** (Theorem 1): use the dual of A = k[X]/I as an A-module (u∘ℓ: v ↦ ℓ(uv), the transposed product, Lemma 1). Run Berlekamp–Massey on the sequence ℓ(uⁱ). The cost is O(δD²) from the multiplication matrix of u, or O(2ⁿ δ^(1/2) D²) from the whole multiplication table (Shoup's baby-step/giant-step "power projection", Proposition 5).
- **Parametrization** (Theorem 2, Proposition 3): xⱼ = G_{u, xⱼ∘ℓ}(u) / G_{u,ℓ}(u), where G_{u,ℓ} is m_u·Σℓ(uⁱ)/U^(i+1). It works for **any** linear form ℓ with G_{u,ℓ} coprime to m_u, which generalizes Rouillier's formulas. Rouillier's are the trace case, which needs no extra hypothesis.
  - Outside the radical case, the formulas need the characteristic to exceed I's exponent, and m_u to have the degree of a generic element's minimal polynomial.
  - The cost is O(δD² + nD²) from the matrices of u and the xⱼ, or O(n2ⁿδ^(1/2)D²) from the table.
- **What is random, and how it is certified:** only the choice of ℓ (Zippel–Schwartz bound δ/|Γ|). An output of degree δ = D is correct; otherwise one checks m_u(u) = 0. In the radical case the output can be checked directly (§3.1).
- **Results** (Magma, 𝔽₉₀₀₁):
  - Cyclic-7 (D = 962): the Gröbner basis takes 309 s, the matrices plus power projection 63 s, the table version 100 s.
  - With D = 1,296–1,728, power projection takes 700–1,220 s naively, against 164–370 s with baby steps and giant steps (but the table costs 24–1,330 s).
- **For us (Q1):**
  - Our RUR forms traces of v·tⁱ from powers of M_t; this paper needs only the forms ℓ(uⁱ) and (xⱼ∘ℓ)(uⁱ).
  - It is the same Krylov/Wiedemann core as Faugère–Mou (source 8), with sizes per prime, or over ℚ through multi-modular computation.
  - Using the trace keeps it deterministic, as Rouillier's is.

### (Not on the list) Dehghani Darmian, Hashemi, "Parametric FGLM algorithm" (J. Symbolic Comput. 82, 2017; read the algorithmic part in full, the benchmarks skimmed)

- **What it does:** converts a zero-dimensional comprehensive Gröbner basis (bases valid under parameter conditions: null set N, non-null set W) to the target order. The output is branches (N_i, W_i, G_i) covering the parameter space.
- **How:**
  - FGLM with a linear-dependency test on normal forms (Algorithm 2, LDS), which splits on whether coefficient polynomials vanish.
  - A Gaussian-elimination system for parametric matrices that avoids computing comprehensive systems (GES, Algorithm 3).
  - Minimal-polynomial systems of parametric matrices (MPS, Algorithm 4).
  - The branches' conditions are checked for consistency, a radical-membership test.
- **Results:** in Maple, faster than computing comprehensive systems with Kapur et al.'s algorithm on its benchmarks. For example, a minimal-polynomial system with 26 branches takes 8.2 s, where the comprehensive-system route does not finish in 180 s.
- **For us:** this concerns systems with parameters, the "cases with conditions" form of our `ParamCase` answers. It is the zero-dimensional companion to the Thomas decomposition (batch 2). It is exact, with branching decided by exact zero tests. It belongs to the positive-dimensional and parametric question (Q5), not to the W2e walls.

### What batch 6 settles for the handoff

- **Q1 and Q4:**
  - Dahan–Schost proves what Gate 0 measured: the inverted parametrization is quadratically larger than the rational one. **The verifier should never invert g′.**
  - Bostan–Salvy–Schost gives the parametrization from linear forms on powers of one element. Deterministic with the trace, Las Vegas with a random form, and the degree certifies it.
- **To ask:** at Gate 0's sizes, does power projection with baby and giant steps beat our D + 1 determinants? Does it beat Wiedemann on the sparse matrix (source 8), given that we need the trace form for Hermite's signature anyway?

## Batch 7 (2026-12-12): the RUR, its certificate and the trace form (the last batch)

The user closed the reading with this batch (decision 71): "last batch. tell me the result and final picture for gemeni so we see his suggestions where relevant".

### 1. Rouillier, "Solving zero-dimensional systems through the rational univariate representation" (Inria report RR-3426, 1998; read in full from page images, since its text layer does not extract)

- **The representation:** for a separating t, χ_t is the characteristic polynomial of M_t, and g_t(v, T) = Σ_α µ(α)·v(α)·Π_{β≠α} (T − t(β)). The coordinates are xᵢ = g_t(xᵢ, T)/g_t(1, T) at the roots of χ_t's square-free part. Every g_t(v, T) is a combination of Trace(v·tⁱ) with the Horner polynomials Hⱼ(T) of χ_t, so all of it comes from traces.
- **The algorithms (§4), given the multiplication table** (the normal forms of every product ωᵢωⱼ of basis monomials):
  - **χ_t by Newton sums:** Nᵢ = Trace(tⁱ) = ⟨coords(tⁱ), Vtr(1)⟩, with coords(tⁱ) = M_t·coords(tⁱ⁻¹). That is D matrix–vector products, O(D³), plus Newton's identities. Here Vtr(1) = (Trace(ω₁), …, Trace(ω_D)).
  - **The trace form:** Q₁[i, j] = Trace(ωᵢωⱼ) = ⟨NF(ωᵢωⱼ), Vtr(1)⟩, from the table.
  - **The g's:** through the Horner polynomials, with Vtr(v) = M_vᵀ·Vtr(1).
  - **Cost:** O(D³ + nD²) operations with a known separating element (Proposition 4.1), O(nD⁵) when candidates are searched (Proposition 4.2). Intermediate sizes do not exceed the output's (Remark 4.1).
- **Measured (Figure 1):** the RUR's coefficients are 5–25% of the lex basis's.
- **Multiplicities** (Proposition 5.3): µ(α) = g_t(1, t(α))/χ̄_t′(t(α)). The RUR of √I comes from the square-free part (Proposition 5.2).
- **Real roots only:** Compute-RUR-Real separates only the real roots, checked by Hermite's signature (Theorem 5.1).
- **A modular separating element (§6):**
  - for a prime p > nd² that is compatible with G, φ_p(G) is a Gröbner basis and normal forms commute with reduction (Theorem 6.2);
  - #V_ℚ ≥ #V_p, and when they are equal, an element that separates modulo p separates over ℚ (Proposition 6.1);
  - only finitely many primes fail (Proposition 6.2). The algorithm is Compute-RUR-Rat.
- **For us (Q1):**
  - Our `systems/zero_dim.rs` computes these formulas with full matrices over ℚ. `charpoly` takes D + 1 Bareiss determinants and interpolates (line 228). `hermite` builds a full matrix for every basis monomial, then takes D² trace products (line 353). `univariate` keeps every full power of M_t (line 504). Each is O(D⁴), and each candidate separating element costs another characteristic polynomial.
  - **Rouillier's own algorithms are O(D³).** So Gate 0's candidate B is first an implementation factor of D, before any change of method.
  - **One gap:** Rouillier takes the multiplication table as given. Our quotient builds only the n matrices M_{xᵢ}. Building Vtr(1), or the table, from them is a cost of its own (the handoff's Q1).
  - §6 is decision 66's separating element: chosen modulo a prime, with an exact condition for carrying it over to ℚ.

### (Not on the list) Parisse, "Certifying a probabilistic parallel modular algorithm for rational univariate representation" (arXiv:2106.10912v3, 2021; read in full)

- **The pipeline (Giac):** modulo 30-bit primes in parallel:
  - a grevlex basis (F4, with the reductions learnt on the first prime);
  - the minimal polynomial of the separating form by Berlekamp–Massey;
  - the numerators Qᵢ from Hankel linear systems;
  - then the Chinese remainder theorem and Farey reconstruction of the RUR in its rational form xᵢ = Qᵢ(t)/m′(t). The separating form is the same for every prime.
- **The certificate (§2.5, Theorem 2):**
  - Substitute xᵢ = Qᵢ/m′ into every input. To stay in ℤ[t], multiply an input of total degree δ by m′^δ, then reduce mod m; every remainder must be 0.
  - **Cost:** O(δ²·d·N·l) up to logarithms, memory O(δ²·d·N), where d = D, N is the number of primes and l the input's number of monomials.
  - **Completeness when I is radical,** by Arnold's Theorem 7.1. Add t and t − ℓ(x) to the system. Then S = {xᵢ − Qᵢ·m′⁻¹ mod m, m(t)} is a lex Gröbner basis over ℚ (its S-polynomials reduce to zero), and the substitution shows that the inputs lie in ⟨S⟩.
  - When I is not radical, the points found are solutions, but nothing proves that none is missing.
- **Results:**
  - Certification time tracks N·d·Σδ² (a log–log regression with R² = 0.984). Benchmarks run Katsura 9–14, Noon 7–8, Henrion 6–7, Eco 10 and others.
  - Katsura-10 takes 20 s on one thread.
  - Bad primes are rare: one in 1,352 for Noon-7, five in 4,060 for Noon-8.
- **The author's conclusion:** an efficient Las Vegas RUR for radical ideals; "the question of an efficient deterministic algorithm is still open, it may be impossible".
  - For us, fixed primes make the run deterministic and identical everywhere (rule 2).
  - A failed check adds primes or falls back.
- **For us (Q2), the main finding of the reading:**
  1. **The substitution is in the rational form,** with no inverse of m′. That is Dahan–Schost's small form (batch 6) and Gate 0's candidate A.
  2. **With Theorem 2.4 (Idrees–Pfister–Steidel's statement of Arnold's result, batch 4), the radical assumption can be checked instead of assumed.** Our reading, for the reviewer to check:
     - S's leading monomials x₁, …, x_n, t^D are pairwise coprime, so S is a Gröbner basis of ⟨S⟩ by Buchberger's first criterion, with no S-pair arithmetic.
     - The substitution gives I′ ⊆ ⟨S⟩, where I′ = I + ⟨t − ℓ(x)⟩.
     - Take one prime p that divides no input denominator. Suppose I′_p is in shape position, with deg m_p = dim 𝔽_p[x]/I_p = deg m. Then LM(S) equals the leading monomials of I′_p's reduced lex basis.
     - Theorem 2.4 then gives I′ = ⟨S⟩: exactly deg m points, all simple.
     - If the condition fails (I is not radical, or no prime tried gives shape position), nothing is concluded and the route falls back.
  3. **What this certificate does not need:** a Gröbner basis over ℚ, cofactors, the S-pair check over ℚ (Cyclic-7's 3,436 s in Idrees–Pfister–Steidel), the Hermite recount, or an inverse mod m.
  4. **The real count needs no signature when the certificate holds.** ℓ has rational coefficients, so the real roots of m are exactly the real points.

### (Not on the list) Cox, "Stickelberger and the eigenvalue theorem" (arXiv:2007.12573v3, 2020; read in full)

- **Stickelberger's theorem:** m_f has the single eigenvalue f(a) on each local algebra A_a. So χ_{m_f} = Π (T − f(a))^{µ(a)}, and Tr(m_f) = Σ µ(a)·f(a) (Corollary 4.2).
- **History:**
  - the trace formula descends from Stickelberger's 1897 theorem on traces in number fields, through Scheja and Storch's 1988 textbook (Lemma 94.6);
  - it was rediscovered in 1991 by Pedersen, Roy and Szpirglas (source 2) and by Becker and Wörmann.
- **Corollary 5.2:** the trace form Q_A(α) = Tr(m_{α²}) has type (r₁ + r₂, r₂), so its signature is the number of real solutions.
- **Theorem 5.3:** with a polynomial h, σ(Q_{A,h}) = #{h > 0} − #{h < 0} over the real solutions.
- **For us:**
  - This is the theorem our real count rests on, with a short proof: source 2's main result, which was not brought.
  - Theorem 5.3 is the sign count that a system with a side condition would use.
  - Nothing new to build; it is the handoff's citation.

### (Not on the list) Basu, "Algorithms in real algebraic geometry: a survey" (arXiv:1409.1534v1, 2014; §§1–2 read in full, §§3–5 skimmed)

- **§2 covers:**
  - Tarski–Seidenberg;
  - the critical-points method: a point in every connected component in singly exponential time, through deformations to smooth bounded hypersurfaces with finitely many critical points;
  - univariate representations and Thom encodings of real algebraic points;
  - sign determination from Tarski queries, which in several variables are Hermite's quadratic forms;
  - quantifier elimination by blocks;
  - roadmaps for connectivity.
- **§§3–5:** topological invariants (Betti numbers, the Euler–Poincaré characteristic), sums of squares and semidefinite programming (numerical), and hardness.
- **For us (Q5 over ℝ):**
  - Deciding whether a positive-dimensional real set is empty, or finding a point in each connected component, is the critical-points method of sources 33 and 34 (batch 1).
  - Sign conditions at those points are Tarski queries from the trace form (Cox, Theorem 5.3).
  - Roadmaps (connectivity) are beyond W2e.
- **Source 3** (Basu–Pollack–Roy's book) is covered only by this survey. The book's chapters on Berkowitz's characteristic polynomial and on univariate representations were not read.

### What batch 7 settles for the handoff (the final picture)

1. **Q1, the linear algebra:**
   - Rouillier's own algorithms are O(D³ + nD²) given the multiplication table; ours are O(D⁴) with full matrices.
   - Modulo a prime, coefficient size does not matter, and the reconstructed rational form is small (Dahan–Schost).
   - So the linear algebra moves modulo primes:
     - sparse: Wiedemann or Berlekamp–Massey (Faugère–Mou, Bostan–Salvy–Schost);
     - or dense O(D³): Krylov or Hessenberg (Dumas–Pernet–Wan).
   - The numerators come from Hankel systems (Parisse, Faugère–Mou) or traces (Rouillier).
   - In the certified case there is no D × D work over ℚ.
2. **Q2, the certificate:** Parisse's substitution in the rational form, plus Theorem 2.4 at one prime in shape position.
   - It replaces the tracked basis, the Hermite recount and the inverse.
   - The exact work left over ℚ is O(δ²·D·N·l).
3. **Q3, the basis:**
   - In the certified case, no basis over ℚ is needed, only bases modulo primes. So the question becomes what runs per prime: Buchberger with a learnt trace (Traverso, Parisse's F4 with learning), F4 or signatures.
   - Zero dimension needs no walk: grevlex, then the multiplication matrix, then the RUR.
4. **Q4, matching:** in the rational form. A claimed coordinate's minimal polynomial m_c is tested as m′^(deg m_c)·m_c(Qᵥ/m′) mod m, or mod a factor of m.
5. **Fallbacks:** when I is not radical, or no prime tried gives shape position, today's route stays (the Hermite count, the tracked basis), made faster by Rouillier's O(D³) formulas.
6. **Q5:** unchanged by this batch, apart from Basu's survey for ℝ.

## Correction after the review (2026-12-12)

Gemini's review found that the handoff's §6.2 certificate is unsound (`review-evaluation.md`). The cause is Theorem 2.4 above, which holds for homogeneous input only.
- **For inhomogeneous input,** a count is proven by substitution plus a homogeneous check: the homogenized inputs modulo p must have Hilbert polynomial D.
- **That check covers only systems without solutions at infinity,** which in our suite means the Katsura family.
- **The batch 7 synthesis** ("the final picture", item 2) is withdrawn for every other system.

## Batch 8 (2026-12-12, after the review): F4, Noro's lecture notes, and two more

The user brought four sources for decision 74 ("not sure if all of them are correct but they maybe useful").
- **F4 (19)** is the paper asked for.
- **Noro's lecture notes** cover Traverso's trace lifting (18) second-hand, and Noro–Yokoyama's modular RUR (4) with its proofs.
- **Hashemi–Kapur and Bodrato–Zanoni** are new.
- **Gao–Volny–Wang (35)** was not among them.

### 19. Faugère, "A new efficient algorithm for computing Gröbner bases (F4)" (J. Pure Appl. Algebra 139, 1999; read in full)

- **The algorithm (§2.3–2.4):**
  - select a set of critical pairs: the normal strategy takes every pair of minimal total degree (§2.5);
  - symbolic preprocessing collects the reducers for every term that occurs, linear in its output (Remark 2.3);
  - the polynomials become the rows of a matrix over the terms, which is put in row echelon form. The rows whose leading terms are new join the basis.
  - `Simplify` replaces a product m·f by a row of an earlier matrix with the same leading term. In 95% of cases this gives a variable times an earlier row (Remark 2.6).
  - The Gebauer–Möller criteria are kept unchanged.
- **Correctness:** Theorem 2.2 (the result is a Gröbner basis of the input ideal, and every element lies in it); Theorem 2.4 (with `Simplify`). With one pair per step it is Buchberger's algorithm (Remark 2.5).
- **Inhomogeneous input:** truncated bases have no degree structure (Theorem 2.5 is false without homogeneity). The normal strategy still works best. Homogenizing adds solutions at infinity: Cyclic-9 runs 3.2 times slower homogenized.
- **Linear algebra (§3):**
  - modulo p: structured Gaussian elimination by default, with Wiedemann and Lanczos discussed;
  - over ℤ: the rank is found modulo p first, a nonsingular square block is extracted, and the system is solved p-adically (Dixon, Theorem 3.1; O(n³ log²(nB)));
  - many right-hand sides favour multi-modular solving.
- **Results (Pentium Pro 200 MHz, 1999):**
  - modulo p: Katsura-7 0.8 s, Katsura-8 4.1 s, Cyclic-7 4.6 s, Cyclic-8 1 min 55 s;
  - over ℤ: Katsura-8 23 s, Cyclic-7 39.7 s, Cyclic-8 24 min.
  - The cost over ℤ is roughly the modular time times the output's coefficient size (§4.2).
- **A footnote on Rouillier's PoSSo version:** it "uses a prime p to avoid syzygies… checks that the result was correct", and "sometimes does not detect bad primes".
- **For us (Q3):**
  - F4 is not a signature algorithm; F5 adds the criterion (Eder–Faugère survey, batch 3).
  - Running F4 over ℚ with each matrix solved modulo primes and checked exactly is a sound way to compute a basis over ℚ, as Noro's notes describe.

### (Not on the list) Noro, 計算機代数入門 (Introduction to computer algebra; lecture notes, 2005, in Japanese; chapters 10–11 and the RUR in §9.3 read in full, the rest skimmed)

- **§10.3 Trace lifting** (Traverso, ISSAC '88, the notes' reference [43]; Algorithms 10.12–10.14):
  - Buchberger runs over ℚ, but each S-polynomial is first reduced modulo p. When that is 0, the rational reduction is skipped.
  - Every element produced is a rational normal form of S-polynomials, so G ⊆ I by construction.
  - The result is then tested: G is a Gröbner basis (S-pairs over ℚ), and every input reduces to 0.
  - The trade: the cost of reducing useless pairs over ℚ is replaced by a basis modulo p plus the two tests. Unlucky primes are finitely many, so the loop ends.
- **§10.4 Homogenized trace lifting** (Algorithm 10.16): guess on the homogenized input, dehomogenize, then test. It is cheaper to test after dehomogenizing, since redundant elements drop out.
  - Example 10.15: coefficients peak at 1,489 bits with homogenization against 10,258,121 bits with the sugar strategy alone.
- **§10.5.3 F4 over ℚ with modular linear algebra:**
  - choose independent rows and a nonsingular square block modulo p;
  - solve modularly (Chinese remainders, or Hensel as in Algorithm 11.30);
  - **check exactly by substituting the result into every row of the matrix.**
  - The check proves that the result equals the rational row echelon form, and so that it lies in the span of the matrix's polynomials. It is worth it when the solution's coefficients are small next to det(A″).
  - Table 10.1 (one hard system): Buchberger 264,710 s, F4 with homogenization 32,880 s, F4 without 39,970 s.
- **§11.2 Modular change of ordering** (Noro–Yokoyama, source 4 and [33]):
  - **Algorithm 11.9:** take the terms of each element of the target basis computed modulo p, and solve for rational coefficients with Σ c_t·NF(t, G₀) = 0, where G₀ is a known basis over ℚ.
  - **Definitions:**
    - p is *compatible* with F when φ_p(Id(F) ∩ ℤ[X]) = Id(φ_p(F));
    - *permissible* for G when p divides no leading coefficient of G;
    - a *p-compatible candidate* is G ⊆ Id(F) ∩ ℤ[X], with p permissible and φ_p(G) a basis of Id(φ_p(F)).
  - **Theorem 11.20:** a known Gröbner basis over ℚ with p permissible, whose image lies in Id(φ_p(F)), makes p compatible.
  - **Theorem 11.22:** p compatible, and G a p-compatible candidate ⇒ G is a Gröbner basis of Id(F). **No basis test and no membership test.**
  - **Theorem 11.28:** Algorithm 11.9's output is such a candidate.
  - **Why the reviewed flaw does not arise here:** the candidate's elements are proven members of I, by construction from normal forms modulo a known basis over ℚ. The flawed Theorem 2.4 instead assumes I ⊆ ⟨G⟩ and infers the rest from one prime.
- **§9.3, the RUR** (Proposition 9.36): the basis {m′·xᵢ − gᵢ(z), m(z)}. The notes say gᵢ's coefficients stay near m's size in practice, and that the RUR can be computed by modular change of ordering in time near the output's size [34].
- **§11.3 Timings** (Pentium II 300 MHz):
  - the modular RUR from a known DRL basis: Katsura-8 1,209 s, Cyclic-7 1,643 s, Katsura-7 69 s, Cyclic-6 4.6 s;
  - "quick test" of the separating element modulo p: Katsura-8 26 s;
  - the RUR's coefficients are about 1/60 of the lex basis's for Katsura-7;
  - change of ordering by linear algebra (LA) beats trace lifting by far: Katsura-7 6,813 s against 1.6·10⁵ s.

### (Not on the list) Hashemi, Kapur, "A new algorithm for Gröbner bases conversion" (J. Symbolic Comput., 2024, accepted manuscript; read in full except the later examples)

- **Conversion for ideals of any dimension:**
  - the "truncated part" of each source-basis element keeps the terms that may lead in the target order;
  - an extended Buchberger algorithm on the truncated parts records G-coefficients;
  - lifting them gives members of I;
  - repeat until the leading terms stabilize (Theorem 3.9, a variant of Buchberger's criterion; Theorems 4.4–4.5).
- **Results (Maple 17):**
  - usually one iteration;
  - Maple's `Walk` is faster on almost every example (§4.1, item 6); the new algorithm wins on a few, for example 18.8 s against `Walk`'s 106.7 s.
- **For us:** a simpler alternative to the Gröbner walk, for positive dimension only (Q5). Zero dimension needs no order change (the review's answer to Q3). Nothing to build now.

### (Not on the list) Bodrato, Zanoni, "Intervals, syzygies, numerical Gröbner bases: a mixed study" (CASC 2006; read the method)

- **What it does:** Buchberger with floating-point coefficients carried as two precisions plus an interval. Zero tests are decided from the computation's syzygies and user-set thresholds.
- **For us:** numerical and heuristic, so ground rules 1 and 5 exclude it. Nothing to build.

### What batch 8 settles

- **Why Theorem 2.4 fails, in Noro's terms:** a sound modular method needs the candidate's elements to be proven members of I. Then, given compatibility, nothing more is needed (Theorem 11.22). Substitution proves only the other inclusion, I ⊆ ⟨S⟩.
- **So the count of an affine system is proven by a certified basis over ℚ.** Once G₀ is proven to be a basis of I:
  - dim ℚ[x]/I is G₀'s number of standard monomials;
  - substitution with deg m equal to that number proves I′ = ⟨S⟩;
  - G₀ modulo any permissible prime is a basis modulo p (Corollary 11.21), so the RUR modulo p comes from G₀ directly.
- **A sound way to certify G₀, now fully sourced:** F4 over ℚ, with each matrix solved modulo primes and checked exactly by substitution (Faugère §3.3; Noro §10.5.3). The result is a basis by F4's correctness (Theorem 2.2), with no prime assumed. It is a different route from decision 72's cover criterion, whose paper is still unread.

## Batch 9 (2026-12-12): not the paper asked for

### (Not on the list) Verron, "On the computation of Gröbner bases for matrix-weighted homogeneous systems" (arXiv:2202.05742v3, 2024; abstract, introduction and algorithm outline read)

- **The user brought it as a candidate for Gao–Volny–Wang (35). It is not that paper;** it cites it.
- **What it does:** Matrix-F5 (signatures over Macaulay matrices, after Bardet–Faugère–Salvy) adapted to systems that are homogeneous for several weight systems at once. It offers a dedicated algorithm, a reduction to the multihomogeneous case, and sparse-Matrix-F5. It adds a signature criterion that drops whole matrices (Proposition 4.9).
- **For us:** our systems are not weighted homogeneous. Matrix-F5 is one form a "signature algorithm with F4-style reductions" (decision 73) could take. Nothing to build from this paper.

## Batch 10 (2026-12-12): Gao–Volny–Wang

### 35. Gao, Volny, Wang, "A new algorithm for computing Gröbner bases" (IACR ePrint 2010/641, the earlier version of "A new framework for computing Gröbner bases", Math. Comp. 85, 2016; read in full)

- **The setting:** M = {(u, v) ∈ Rᵐ × R : u·gᵗ = v}, generated by (Eᵢ, gᵢ). A pair's *signature* is lm(u), in a module order ≺₂ that may be chosen freely.
- **Reductions:**
  - *regular* top-reductions keep the signature;
  - *super* ones lower it.
- **J-pairs:** the analogue of S-polynomials. The J-pair t₁p₁ is defined when t₁lm(u₁) ≠ t₂lm(u₂), or when the leading coefficients do not cancel.
- **Proposition 2.2:** a strong Gröbner basis of M gives a Gröbner basis of I (the v's) and of the syzygy module's leading terms (the u's with v = 0).
- **Theorem 2.3, the cover criterion.** Let G ⊆ M, with every term of Rᵐ a multiple of some signature in G (true once G holds the (Eᵢ, gᵢ)). These are equivalent:
  - (a) G is a strong Gröbner basis of M;
  - (b) every J-pair is eventually super top-reducible by G;
  - **(c) every J-pair (u, v) has some (u₁, v₁) ∈ G with lm(u₁) | lm(u) and t·lm(v₁) ≺ lm(v), where t = lm(u)/lm(u₁).**
  - (c) uses leading data only. The theorem is algebra over a field, with no prime and no homogeneity, so the flaw found in Theorem 2.4 does not touch it.
- **What G ⊆ M requires:** every pair must really lie in M. The algorithm keeps only (signature, v) and relies on construction.
  - §3 shows how to rebuild pairs from signatures alone. In increasing signature order, take T = t·lm(uⱼ) with t·lm(vⱼ) minimal, and regularly top-reduce t(uⱼ, vⱼ) by the pairs already rebuilt.
  - Done over ℚ, that proves membership by construction: one top-reduction chain per element, which is Hofstadler–Levandovskyy's Proposition 39 in the commutative case.
- **The algorithm (Figure 3.1):**
  - the smallest J-pair first, discarded when (c) holds;
  - otherwise regular top-reductions;
  - a zero result records a syzygy's signature;
  - principal syzygies' leading terms (v₂u₁ − v₁u₂) are recorded too, and prune J-pairs.
  - **Termination** holds exactly when ≺₁ and ≺₂ are compatible (Huang, Theorem 3.2).
- **Signature orders:** POT (this is G2V, incremental), TOP, g1 (degree of xᵅgᵢ, then TOP) and g2 (lm(xᵅgᵢ), then POT).
  - g2 processes the fewest J-pairs: Cyclic-7 974 against F5's 3,905, Katsura-8 191 against F5's 691 (Table 3.2).
  - The authors recommend g2. No super top-reductions occurred on these examples (Table 3.3).
- **F4-style reductions:** "possible within the context of our algorithm, but the question remains as to how to implement it efficiently" (§5).
- **§4:** the algorithm over quotient rings and for modules.

### (Not on the list) Lu, Wang, Xiao, Zheng, "Signature-based standard basis algorithm under the framework of GVW algorithm" (J. Symbolic Comput. 127, 2025; abstract, §3 and the cover theorem read)

- **Theorem 27 restates the cover theorem** (G ⊆ M finite containing the (eᵢ, fᵢ): strong basis ⇔ every J-pair eventually super top-reducible ⇔ every J-pair covered). It extends the theorem to every semigroup order (global, local, mixed) with a Mora-style proof. It attributes the global case to Gao et al. 2016, Theorem 2.4.
- **For us:** it confirms that the ePrint's Theorem 2.3(c) is the published cover theorem. The local and mixed orders are not needed.

### What batch 10 settles (decision 72's certificate, now sourced)

For a basis computed modulo primes, the cover certificate over ℚ is:
1. **Rebuild every pair over ℚ from its signature** by regular top-reductions, in increasing signature order: one chain per basis element, plus one per syzygy found by a reduction to zero. This proves G ⊆ M by construction.
2. **Check (c) on every J-pair** with the rebuilt pairs' exact leading data. There are no S-pair reductions.
3. **Then the v's are a Gröbner basis of I** (Proposition 2.2), and dim ℚ[x]/I is their number of standard monomials.
4. **With the RUR rebuilt from primes,** substitution (I′ ⊆ ⟨S⟩) and deg m = that number prove I′ = ⟨S⟩.

If a rebuilt leading term differs from the one modulo p, the check fails, and more primes or the fallback decide. Nothing is assumed from the primes.

## Batch 11 (2026-12-13): Kredel–Weispfenning

### 30. Kredel, Weispfenning, "Computing dimension and independent sets for polynomial ideals" (J. Symbolic Comput. 6, 1988, 231–247; the user's PDF; read in full)

- **Independence** (§1): S ⊆ X is independent modulo I when K[S] ∩ I = {0}. The dimension of I is the largest such |S| (Lemma 1.3, after Gröbner). Maximal independent sets can differ in size: in Example 1.4, I = (XY, XZ) has {X} and {Y, Z}.
- **Strong independence** with respect to a term order: no polynomial of I has its head term in T(S) (the terms in S's variables alone).
- **Theorem 2.1 (any admissible order):** with G a Gröbner basis, S is strongly independent modulo (G) exactly when T(S) ∩ HT(G) = ∅. It needs leading data only.
- **Theorem 2.3:** for a lex order, the largest S with T(S) ∩ HT(G) = ∅ is maximal independent, and |S| = dim(I). For an arbitrary order it holds when |S| ≥ n − 2.
  - Remark 2.4(ii): Carra-Ferro (1987, Theorem 3.1) extends it to every admissible order **for a reduced Gröbner basis**, which step 3 now certifies in grevlex.
  - Corollary 2.5: dim(G) = dim(HT(G)). Corollary 2.6 is Buchberger's zero-dimension test.
- **Hidden components** (Example 1.6, Example 2.7): a maximal strongly independent set can be strictly smaller than the dimension of another component. In Example 2.7, I = (X) ∩ (X + 1, Y) has only {Y, Z} as maximal set; the component (X+1, Y), of dimension 1 with {Z}, is hidden. So one independent set does not describe every component; a decomposition must recurse (Gianni–Trager–Zacharias, source 29).
- **Algorithms DIMENSION and DIMREC** (§3): recursive enumeration of all maximal S with T(S) ∩ HT(G) = ∅. They test at most C(n,1) + … + C(n,d+1) subsets, with recursion depth d + 1; for d = 0 only n singletons.
- **Examples** (§4): Runge–Kutta, Gerdt, Geddes, cyclohexane, Macaulay curves. All take milliseconds on head terms; different orders give different sets but the same d.
- **For us** (step 4, decision 75):
  - dim I and the maximal independent sets come from the certified reduced grevlex basis's leading monomials, with no new basis.
  - A maximal set U of size d makes I·ℚ(U)[X∖U] zero-dimensional: Gianni–Trager–Zacharias's localization.
  - Lower-dimensional and hidden components need the recursion on I + ⟨h⟩.

## Batch 12 (2026-12-13): Kapur–Sun–Wang, comprehensive Gröbner systems (decision 94)

### Kapur, Sun, Wang, "A new algorithm for computing comprehensive Gröbner systems" (ISSAC 2010, 29–36; the user's PDF; read in full)

- **The object** (Definition 2.1): for F ⊂ k[U][X], a comprehensive Gröbner system (CGS) is a finite set of triples (Eᵢ, Nᵢ, Gᵢ).
  - Aᵢ = V(Eᵢ) ∖ V(Nᵢ) are constructible sets of parameter values covering the whole parameter space.
  - σ(Gᵢ) is a Gröbner basis of ⟨σ(F)⟩ for every specialization σ in Aᵢ.
  - **Minimal** (Definition 2.2): the leading coefficients do not vanish on the branch, σ(Gᵢ) is a minimal basis, and the Aᵢ are non-empty and pairwise disjoint.
- **Theorem 4.3:**
  - G is the reduced Gröbner basis of ⟨F⟩ ⊂ k[U, X] in a block order with U ≪ X.
  - G_r = G ∩ k[U], and G_m = Noncomparable(G ∖ G_r) are the elements whose leading power products in X are minimal.
  - h = ∏ lc_X(g) over g ∈ G_m.
  - **Then** for every σ with σ(G_r) = 0 and σ(h) ≠ 0, σ(G_m) is a Gröbner basis of ⟨σ(F)⟩.
  - The proof uses t-representations (Lemma 4.4) and builds on Kalkbrener's stability theorem.
- **Algorithm PGBMain(E, N, F)** (§4.1):
  1. Return nothing if V(E) ∖ V(N) is empty.
  2. G = the reduced basis of F ∪ E. If 1 ∈ G, the branch (E, N, {1}).
  3. G_r = G ∩ k[U]. If V(E) ∖ V(N) is not covered by V(G_r), the branch (E, G_r ∧ N, {1}): a nonzero element of G_r specializes to a nonzero constant in ⟨σ(F)⟩.
  4. Otherwise G_m, the hᵢ = lc_X(G_m), and h = lcm(hᵢ). The branch (G_r, N ∧ {h}, G_m) when it is consistent.
  5. Recurse: PGBMain(G_r ∪ {hᵢ}, N ∧ {h₁⋯hᵢ₋₁}, G ∖ G_r) for i = 1…s.
  - The branches are disjoint by construction. Only the minimal leading coefficients are branched on (Weispfenning, Suzuki–Sato and Nabeshima branch on more).
- **Consistency of (E, N)** (§5): V(E) ∖ V(N) ≠ ∅ exactly when some f ∈ N is not in √⟨E⟩. The checks, in order:
  - **Normal form:** f ∈ ⟨E⟩ means inconsistent. This settles 61% of the checks in Table 2.
  - **Zero-dimensional E:** the characteristic polynomial p_f of multiplication by f. Proposition 5.3: p_f = λ^d exactly when f ∈ √⟨E⟩. This check is complete.
  - **Positive dimension:**
    - CCheck specializes a maximal independent set of variables at a random point. A positive answer is a proof of consistency (Theorem 5.5), whatever the point.
    - ICheck tests f^(2^k) ∈ ⟨E⟩. A positive answer is a proof of inconsistency.
  - **The general check, last:** the basis of E ∪ {fy − 1} (Rabinowitsch), which is complete. It was used in about 3% of cases.
- **Fit for us:**
  - Every step is a Gröbner basis in a block order. Step 4a certifies those, so each branch's basis is certified from its recipe.
  - CCheck's random point can be a fixed point: it is used only to prove consistency, and any point serves.
  - A branch whose emptiness is not proven stays. It is never wrong, only possibly a case that never happens. Over ℝ, a branch with no real parameter value likewise never applies.

### Kapur, Sun, Wang, "An efficient method for computing comprehensive Gröbner bases" (J. Symbolic Comput. 52, 2013, 124–142; the user's PDF; read in full)

- **The expanded version of ISSAC 2011.** Its aim is a *faithful* comprehensive Gröbner basis (every element in ⟨F⟩). Each polynomial is kept as a tuple (nonzero part, zero part), so the parts that vanish under a branch's specialization are not lost.
  - **Module form** (§3.2, Theorem 4.6, CGSMainMod): computed through a Gröbner basis of the module generated by (f, 0) and (e, −e), in a position-over-term order.
  - **Polynomial form** (§3.3, Theorem 4.8, CGSMainPoly): one extra variable y, with fy and ey − e, in a block order U ≪ X ≪ y.
- **Theorem 4.1, a generalized stability condition:** σ(G_m) is a Gröbner basis exactly when every g ∈ G₀ reduces to 0 modulo σ(G_m). It strictly generalizes Kalkbrener (Corollary 4.2).
  - **Corollary 4.4:** any G₀ ⊆ G with G_r its coefficients.
  - **Corollary 4.5:** the ISSAC 2010 theorem.
- **Proposition 4.7:** termination by König's lemma. Each recursive call strictly enlarges ⟨E⟩, since hᵢ ∉ ⟨G_r⟩ for a reduced basis.
- **Fit for us:**
  - **Faithfulness is not needed.** Our verifier re-derives each branch's basis from certified bases with inputs it builds itself.
  - **The partition argument we rely on** is §4.1's: V(E) ∖ V(N) = (V(E) ∖ (V(G_r) ∪ V(N))) ∪ (V(G_r) ∖ V(h)) ∪ (V(G_r, h) ∖ V(N)).

### What batch 12 settles (decisions 94 and 96)

- **A target x with several equations** (the group B_x in the gated route) is passed to PGBMain with X = {x} and the later targets as parameters. With one unknown, each branch's basis is one polynomial, {1}, or empty (x free).
- **The main branch** (G_r = 0, h ≠ 0) gives x by the parameters gate, with h ≠ 0 kept.
- **Each degenerate branch** (hᵢ = 0) becomes a new system, the piece plus hᵢ, solved by the whole decomposition (decision 96). The recursion ends because each step adds an equation that is not in the ideal (the paper's Proposition 4.7, and the split's own chain argument).
- **Checked by hand on Gemini's three lines** {(x−z)(x−2z), (y−z)(y−2z), (x−z)(y−z)} with x's group and parameters (y, z):
  - the block basis is {x² − 3xz + 2z², (y − z)x − z(y − z)}, so h = y − z;
  - the main branch, y ≠ z, gives x = z;
  - the branch y = z gives x² − 3xz + 2z² = 0.

  Composed with y ∈ {z, 2z}, this gives the three lines.


## Batch 13 (2026-12-13): real-root isolation for step 5 (decision 97)

### Rouillier, Zimmermann, "Efficient isolation of polynomial's real roots" (J. Comput. Appl. Math. 162, 2004, 33–50; the user's PDF; read in full)

- **One framework for every Descartes variant:**
  - the subdivision tree Tree(P) of intervals (k, c) ↦ (c/2ᵏ, (c+1)/2ᵏ);
  - each node's polynomial P_{k,c}, and the test DesBound = var(T₁R(P_{k,c})), i.e. Descartes' rule after the reversal and the shift by 1.
  - The variants differ only in how they visit the tree and rebuild P_{k,c}.
- **REL, the memory-optimal variant:**
  - each node's polynomial comes from the previous one (Proposition 7: P_{k′,c′} = 2^{−nd}·H_{2^d}·T_{2^d·c′−c}(P_{k,c}));
  - in the depth-first "<back" order, only shifts by 0 and 1 are ever needed (Proposition 8);
  - a jump uses HTranslate (Proposition 9).
- **HYB, the hybrid** (§4):
  - coefficients are intervals of 53 bits, then doubled up to 1024, then exact;
  - DesInterv keeps an Error list of nodes whose sign pattern the precision could not settle, and they are redone at the next precision;
  - Lemma 11 proves termination, and ReduceIfCan keeps the coefficients short.
- **Experiments:**
  - cyclic7 (degree 924, 56 real roots): HYB 42 s against REL 189 s;
  - katsura9 (degree 512): HYB 27 s against REL 49 s.
- **Fit for us:**
  - exact in the end (an unsettled sign falls back to exact arithmetic) and deterministic;
  - our `isolate01` is a REL-like depth-first visit with exact coefficients.

### Sagraloff, Mehlhorn, "Computing real roots of real polynomials" (J. Symbolic Comput. 73, 2016, 46–86; arXiv:1308.4088v2, fetched; read in full)

- **ANewDsc:** Descartes' method combined with Newton iteration and quadratic interval refinement (QIR), on approximate but certified arithmetic. It isolates the real roots of a square-free P ∈ ℝ[x] given by coefficient approximations.
  - Bit complexity: Õ(n³ + n²τ) for integer polynomials (Theorems 1–3, restated as 31, 32 and 36).
  - Tree size: O(n·log(nτ)) (Theorem 27); O(k·log(nτ)) for k nonzero coefficients (Theorem 29).
- **Admissible points** (Definitions 7 and 9, Algorithm Admissible Point, Lemmas 8 and 10, Corollary 11):
  - m[ε] is the multipoint of 2⌈n/2⌉+1 equidistant points around m;
  - x* ∈ m[ε] is admissible when |P(x*)| ≥ ¼·max over m[ε];
  - found by approximate multipoint evaluation at doubling precision (Theorem 5).
  - They matter **only for the complexity bound**: correctness needs only P ≠ 0 at the subdivision points.
- **The 0-Test and 1-Test** (§2.4, Lemmas 15 and 19, Corollaries 16–21):
  - Descartes on the two halves with absolute L-bit approximations of P_{I′} and P_{I″};
  - L comes from |P(a)|, |P(b)|, |P(m)|, which the admissible points keep large;
  - a test that succeeds is a proof (sign pattern with every |p̃ᵢ| > 2^{−L}).
  - Lemma 14: the Descartes count of P_I equals the Bernstein coefficients' sign variations. Theorem 12: the Obreshkoff lens and area bound var from both sides. Theorem 13: var is subadditive over disjoint subintervals.
- **Newton-Test and Boundary-Test** (§3.2, Lemma 23):
  - three admissible points ξ₁, ξ₂, ξ₃ at ¼, ½, ¾ of I;
  - for each pair, the Newton step for a k-fold cluster, solved for its center λ (equation 33);
  - I′ of width w(I)/N_I around it, accepted when the 0-Test proves both sides root-free;
  - N_I squares on success (quadratic step) and falls to max(4, √N_I) on a bisection (linear step), as in Abbott's QIR.
- **Initialization** (§3.1): the paper splits (−2^Γ, 2^Γ) into 2γ+3 pieces only to simplify the analysis, and recommends the plain interval in practice. Γ is a bound on log of the root moduli. A tight Γ is assumed throughout.
- **Refinement** (§5, Theorem 35): with one root per interval, two-point multipoints and a sign test suffice.
- **Kobel, Rouillier, Sagraloff (source 24) re-read:** their Algorithm 5, "Find Pseudo-Admissible Point", draws m_j **at random** from a multipoint 2^λ times denser, at precision ρ = 63, 127, …. This is a Las Vegas setting: the result is certain, only the cost is random. A fixed order of points keeps it certain and makes it deterministic, without Lemma 1's probability bound.
- **Fit for us:**
  - exact results, since every test that succeeds is a proof;
  - deterministic once the point choice is fixed;
  - no heuristic decides an answer.
  - It is a large piece of new code: approximate Taylor shifts with error control, multipoint evaluation, and the Newton and Boundary tests.

### What batch 13 and the measurements settle (step 5's design, for the user's decision)

- **Measured** (the dossier's `step5.md`): with the root bound tight, plain Descartes is 0.6–4% of each stopped case. The cost was the bound, the Sturm cross-check and the complex catalog, not the Descartes method.
- **Both papers assume a tight root bound**: Γ in Sagraloff–Mehlhorn, and the initial interval in Rouillier–Zimmermann. Our port starts from Cauchy's bound 1 + max|aᵢ|/|aₙ|. That is 2⁴⁷⁶ for Reimer-5's f, whose roots lie within 2¹¹ by Fujiwara's bound.
