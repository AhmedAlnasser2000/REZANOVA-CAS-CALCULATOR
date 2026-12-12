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
