# Polynomial systems: the RUR's linear algebra, a certificate without cofactors, bases modulo primes, and positive dimension — handoff for review (W2e)

Date: 2026-12-12. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository.
- **We ask for corrections, risks and better alternatives** where they are relevant (§9). Please give real, checked citations, and say plainly when you are not sure.
- **We have read 21 of the 36 sources on our reading list, and 16 more that came to hand** (§11). The other fifteen were never obtained; §11 marks them as unread. Please say which of them your answers rest on, so the project owner can bring them.
- **§6 is a draft direction drawn from that reading,** not a decision. Its central claim (§6.2) combines two published results in a way we have not seen stated together. Please check it first.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters and quantifiers.
- **Its exact engine is in Rust** (`crates/rezanova-equation`). It runs compiled to WebAssembly in a Web Worker on web and desktop, and natively in tests. Its big integers are our own crate: 64-bit digits natively, 32-bit digits in WebAssembly.
- **Phase 2** of the roadmap adds the machinery the solver lacks, in waves W1–W6. **W2 is "the algebra and CAD speed spine",** in five gates:
  1. W2a, the factoring base (merged);
  2. W2b, number fields (merged);
  3. W2c, several variables (merged);
  4. W2d, CAD speed (merged);
  5. **W2e, polynomial systems (this handoff).**

  W2e was planned as "multi-modular F4 with the Gröbner walk". A probe, then a stress suite and its profile (§4), showed that the basis is only one of three walls. So W2e became "polynomial systems", scoped by the profile.

**Every answer is graded on a ladder,** strongest first:
1. an exact answer, verified;
2. a proof of impossibility;
3. an exact representation (a root of a polynomial);
4. a certified numeric answer;
5. a typed refusal, or a stop on the work budget;
6. anything wrong, always a failure.

**Ground rules (decided by the project owner; please design within them):**
1. **Exact only.** Which algorithm runs may change speed, never a result.
2. **Deterministic and identical everywhere:** the same output and the same work count, natively and in WebAssembly, with 64-bit and 32-bit digits. No hardware floating point may influence a result. Fixed seeds only.
3. **Our own code only.** No outside crates or libraries, not even in tests. Other systems (Singular, msolve, Giac, Maxima, PARI/GP, SymPy) are run as separate programs for cross-checks and never decide anything.
4. **A deterministic work budget, not time.** Every step charges a context. The page's budget is 2·10¹⁰ units. A run that exhausts it ends with a typed "stopped", never a partial or guessed answer.
5. **No heuristic decides an answer.** Heuristics may choose only speed: which complete method runs, which variable order, which sample. Every result is proven or checked exactly.
6. **Schanuel's conjecture is never assumed.**
7. **Time is measured and published, never a grade or a limit.**

**Added for W2e (owner's decision 66):** multi-modular arithmetic is allowed. Images modulo a fixed list of primes are rebuilt by the Chinese remainder theorem and rational reconstruction. **An exact check over ℚ then decides;** nothing is assumed from the images.

## 2. What W2a–W2d built (merged 2026-12-11 and 12)

In `crates/rezanova-equation/src/core/`:
- **Factoring in one variable over ℤ (W2a):** Zassenhaus below a threshold of modular factors and van Hoeij's recombination above it, with an exact integral LLL.
- **Number fields (W2b):** arithmetic in K = ℚ[z]/(m), factoring in K[y] (Trager's norms, Belabas's relative van Hoeij), and primitive elements built as a tower.
- **Several variables (W2c):** factoring in ℤ[x₁…xₙ] (Wang's EEZ, Lee's hybrid).
- **CAD speed (W2d):** fibres over lazily built number fields, exact zero decisions, adaptive precision for signs, and ranked orders for the verifier's decomposition.
- **Real and complex roots** of a polynomial in ℚ[x]: Vincent–Collins–Akritas isolation checked by a Sturm count, and certified disks for complex roots.

## 3. Today's systems route

**The solver** (`systems/solve.rs`, `systems/zero_dim.rs`):
1. **The basis:** Buchberger's algorithm over ℚ with the Gebauer–Möller criteria and the normal selection strategy, in grevlex (`systems/groebner.rs`).
2. **Zero-dimensional systems:**
   - The quotient's normal set has D monomials. The n multiplication matrices M_{xᵢ} are built over ℚ.
   - **Hermite's form** (the trace form): a full D × D matrix is multiplied out for every basis monomial, then D² trace products are taken. Its rank is the number of distinct complex solutions, and its signature the number of real ones.
   - **The rational univariate representation (RUR):**
     - A separating element t = Σ aᵛ·xᵥ is tried for a = 0, 1, 2, …
     - Each candidate's characteristic polynomial takes D + 1 Bareiss determinants and an interpolation. The first whose square-free part f has degree equal to the rank is kept.
     - The numerators gᵥ come from the traces Tr(xᵥ·tⁱ), from the D − 1 full powers of M_t.
     - Each coordinate is xᵥ = gᵥ(t)/g′(t) at the roots of f.
   - **Each kept unknown's eliminant** (the characteristic polynomial of M_{xᵥ}) is computed, made square-free, and its roots isolated. Coordinates are matched to the roots of f by certified disks, and given radical forms where possible.
3. **Positive-dimensional systems** are solved only when the lex basis is already triangular: one polynomial in the last free targets, with the others linear in it. Anything else is refused, Cyclic-4 among them.

**The verifier** (`systems/verify_nonlinear.rs`, `systems/verify_zero_dim.rs`) is independent of the solver:
1. **It proves ⟨G⟩ = I with cofactors.** It recomputes the basis, tracking every input's cofactor in every basis element. It then checks the cofactors, reduces the inputs to zero, and checks Buchberger's criterion.
2. **It recounts.** It builds its own multiplication matrices and Hermite form, which gives N distinct solutions.
3. **It builds its own RUR, inverted:** g′ is inverted mod f, giving rᵥ = gᵥ·g′⁻¹ mod f. It checks Σ cᵥ·rᵥ ≡ t and every input ≡ 0 in ℚ[t]/(f). So the N roots of f give N distinct solutions: all of them.
4. **It matches each claimed coordinate** (`same_root`). The coordinate's minimal polynomial m must vanish at rᵥ(t) mod f, evaluated by Horner over ℚ, and certified disks must single out the same root.

## 4. The measurements (Gate 0)

**The suite** (`benchmarks/equation/w2e-stress.jsonl`; 37 cases):
- Katsura 3–8, Cyclic 4–7, Eco 5–8, Noon 3–5, Reimer 3–5 and Chandra 4–7, generated from their definitions;
- five application systems with rational coefficients (boon, heart, ipp, d1, bacillus), transcribed from MIT-licensed listings;
- eight complex twins.

Reference counts are the published ones, confirmed by msolve 0.6.5 (distinct complex solutions) and Singular 4.3.2 (`vdim`, with multiplicity). The two agree on all 28 zero-dimensional systems. **So, by the two tools' counts, every zero-dimensional system in the suite is radical.** The tools decide nothing; this only tells us which route the suite would take.

**Today's engine, at the page's budget:**
- 18 runs give the expected points;
- 17 stop at 2·10¹⁰ units;
- Cyclic-4 is refused;
- Chandra-5 is solved and verified, then refused by the answer document's 10,000-node limit.

**Exclusive profile sections over every step** show three walls. Shares are of each stopped run's work.

| Case | Complex solutions | D reached | Largest basis coefficient (bits) | Where it stops |
| --- | --- | --- | --- | --- |
| Katsura-8 | 256 | — | — | the basis over ℚ (100%) |
| Cyclic-7 | 924 | — | — | the basis over ℚ (100%) |
| ipp | 64 | — | — | the basis over ℚ (100%) |
| Katsura-7 | 128 | 128 | 395 | basis 68%, then the Hermite form |
| D1 | 48 | 48 | 2,113 | basis 59%, then the Hermite form |
| Cyclic-6 | 156 | 156 | 34 | basis 39%, Hermite form 25%, RUR 36% |
| Katsura-6 | 64 | 64 | 156 | RUR 75%, Hermite form 25% |
| Chandra-7 | 64 | 64 | 159 | RUR 73%, Hermite form 27% |
| Noon-5 | 233 | 233 | 20 | the Hermite form (100%) |
| Reimer-5 | 144 | 144 | 52 | the Hermite form (100%) |
| Bacillus | 44 | 44 | 763 | the Hermite form (98%) |
| Eco-8 | 64 | 64 | 48 | eliminants 55%, then the tracked basis |
| Katsura-5 | 32 | 32 | 88 | verifier: inverted RUR 40%, `same_root` 50% |
| Cyclic-5 over ℂ | 70 | 70 | 8 | verifier: `same_root` 71% |
| Noon-4 | 73 | 73 | 15 | verifier: inverted RUR 68% |
| Chandra-6 | 32 | 32 | 120 | verifier: inverted RUR 74% |
| Reimer-4 | 36 | 36 | 19 | verifier: inverted RUR 83%, substitution 13% |

1. **The solver's basis over ℚ** (3 stops, and most of 3 more).
2. **The quotient's dense linear algebra over ℚ, of order D⁴** (8 stops). The Hermite form, every characteristic polynomial (the RUR's and one eliminant per unknown) and the powers of M_t.
3. **The verifier** (6 stops):
   - **Its inverted RUR is far larger than the solver's rational one.** Largest coefficient in bits, solver → verifier: Reimer-4 133 → 2,253; Katsura-5 110 → 1,411; Noon-3 77 → 785; Katsura-4 46 → 251; Cyclic-5 262 → 1,085.
   - **`same_root` costs per call:** Cyclic-5 makes 106 calls (34 of them between different roots) for 28% of its work.
   - **The cofactor-tracked basis** costs 23–226 times the plain one where it matters: Heart ×130 (99% of its run), Boon ×226 (93%), Eco-8 at least ×69 (where it stops).

**What Gate 0 does not show:**
- Each stopped run shows only its first wall.
- No alternative was measured.
- S-pairs and zero reductions were not counted.
- Positive dimension has one case, Cyclic-4.

## 5. The owner's decisions

- **57.** W2e became "polynomial systems"; its build is decided by Gate 0.
- **58, 58a.** The suite's application systems come only from MIT-licensed listings or papers the owner brings, never from GPL-3 data files.
- **59.** References are published counts, confirmed by Singular and msolve as black boxes, never as referees.
- **60.** Positive-dimensional systems that are not triangular enter the suite, graded as gaps.
- **61.** A handoff for outside review after Gate 0. We evaluate the reviews against the literature before any build.
- **62.** The suite is in no graded lane until W2e's build.
- **63, 64.** ipp is referenced by its real count. Eight complex twins are included.
- **65. W2e builds all four:**
  - the verifier's arithmetic;
  - the quotient's linear algebra;
  - the Gröbner basis (F4 or multi-modular Buchberger, with the walk where an order change is needed);
  - positive-dimensional systems that are not triangular.
- **66.** Multi-modular arithmetic is allowed, with an exact check over ℚ (§1).
- **67.** The order is: verifier, then linear algebra, then basis, then positive dimension. After each step only the cases it targets are re-run and compared with Gate 0.
- **68, 70. Five questions** for this review (§9).
- **69, 71.** The handoff was to wait until every listed source was read. The owner closed the reading after seven batches; the unread sources are marked in §11.

## 6. Draft direction (from the reading; nothing built)

### 6.1 One route for zero-dimensional systems in shape position

This is the msolve and Giac design (Berthomieu–Eder–Safey El Din 2021; Parisse 2021), restated within our rules.

1. **A fixed list of word-sized primes,** the same in both builds. The separating form ℓ is the same for every prime, chosen from a fixed sequence (Rouillier 1998, §6).
2. **For each prime p:**
   1. compute the grevlex basis of I_p and its normal set, of size D_p;
   2. build the multiplication matrix M_t of t = ℓ(x), which is sparse (Faugère–Mou 2017);
   3. compute t's minimal polynomial m_p (Berlekamp–Massey or Wiedemann, or a dense Krylov or Hessenberg method);
   4. accept the prime only if deg m_p = D_p (shape position);
   5. compute the numerators Q_{i,p} = P_{i,p}·m_p′ mod m_p (Hankel systems, or traces).
3. **Set aside primes** whose leading monomials or D_p disagree with the others: by majority, and where it applies by Abbott–Bigatti–Robbiano's ordering of leading-term tuples, which proves some primes bad.
4. **Rebuild m and the Qᵢ over ℚ:**
   - by the Chinese remainder theorem and rational reconstruction (Wang–Guy–Davenport, or Monagan's MQRR to decide when to try);
   - with agreement at one fresh prime as a cheap pre-test (Idrees–Pfister–Steidel's `pTestSB`).

   This is the rational form xᵢ = Qᵢ(t)/m′(t), whose height is linear in the solution set's size. The inverted form Pᵢ = Qᵢ·m′⁻¹ mod m has quadratic height (Dahan–Schost 2004, Theorem 1).
5. **Certify over ℚ** (§6.2).
6. **The points:**
   - m is factored over ℚ (W2a), and its real roots isolated;
   - each coordinate Qᵢ(τ)/m′(τ) is enclosed by interval evaluation;
   - complex roots are handled by certified disks.
7. **On failure:** more primes, the next ℓ, or the fallback route (§6.4).

**In this route, no Gröbner basis and no D × D matrix is ever computed over ℚ.** Every zero-dimensional system in our suite is radical (§4), so every one would take it.

### 6.2 The certificate (our reading; please check it first)

Write I′ = I + ⟨t − ℓ(x)⟩ in ℚ[x₁, …, xₙ, t], with lex order x₁ > … > xₙ > t. Let S = {x₁ − P₁(t), …, xₙ − Pₙ(t), m(t)}, with Pᵢ = Qᵢ·m′⁻¹ mod m. **Pᵢ is never computed.**

1. **m is square-free:** gcd(m, m′) = 1, checked exactly over ℚ.
2. **Substitution (Parisse 2021, §2.5 and Theorem 2):**
   - for every input f of total degree δ, the remainder of m′^δ·f(Q₁/m′, …, Qₙ/m′) mod m is 0, in ℤ[t];
   - and Σ cᵢ·Qᵢ ≡ t·m′ mod m.

   Since m′ is invertible mod m, this shows I′ ⊆ ⟨S⟩. Cost: O(δ²·D·N·l) up to logarithms, where N is the number of primes and l the number of input monomials.
3. **S is a Gröbner basis of ⟨S⟩** with no arithmetic: its leading monomials x₁, …, xₙ, t^D are pairwise coprime (Buchberger's first criterion).
4. **One prime p in shape position**, dividing no input denominator, with deg m_p = dim 𝔽_p[x]/I_p = deg m. This is exact arithmetic modulo p. Then I′_p's reduced lex basis has the leading monomials x₁, …, xₙ, t^D, the same as S's.
5. **Conclusion, by Theorem 2.4 of Idrees–Pfister–Steidel 2011** (Arnold 2003 for homogeneous ideals; the global-order case by weighted homogenization):
   - "Let G ⊆ ℚ[X] be a set of polynomials such that LM(G) = LM(G_p) where G_p is a standard basis of I_p for some prime number p, G is a standard basis of ⟨G⟩ and I ⊆ ⟨G⟩. Then I = ⟨G⟩."
   - So I′ = ⟨S⟩. The system has exactly D = deg m solutions, all simple. They are (Q₁(τ)/m′(τ), …) for the roots τ of m.
6. **The real count needs no signature.** ℓ has rational coefficients, so the real roots of m are exactly the real solutions.

**Parisse states completeness only for radical I, citing Arnold's Theorem 7.1.** Our addition is step 4: it checks radicality and shape position at one prime, instead of assuming them. When step 4 fails at every prime tried, nothing is concluded.

**If this is sound, it replaces three things:** the cofactor-tracked basis, the verifier's Hermite recount, and the inversion mod f. The exact work left over ℚ is step 2.

### 6.3 The linear algebra (Q1)

- **Today:** O(D⁴) over ℚ in all three steps (`zero_dim.rs`: `charpoly`, `hermite`, `univariate`), and again for every candidate ℓ.
- **Rouillier's own algorithms** (RR-3426, §4) are O(D³ + nD²) operations given the multiplication table:
  - χ_t from the Newton sums Tr(tⁱ) = ⟨coords(tⁱ), Vtr(1)⟩, with D matrix–vector products;
  - the trace form Q₁[i, j] = ⟨NF(ωᵢωⱼ), Vtr(1)⟩;
  - the g's from Horner polynomials and Vtr(v) = M_vᵀ·Vtr(1).

  Intermediate sizes stay below the output's (Remark 4.1). **We take only the n matrices M_{xᵢ}, not the table.**
- **Modulo a prime, size no longer matters:**
  - **Sparse:** Faugère–Mou's Wiedemann and Berlekamp–Massey, with Hankel systems for the numerators: O(D(N₁ + n log D)), where N₁ is M_t's number of nonzero entries. The degree certifies the result (deg = D).
  - **Duality:** Bostan–Salvy–Schost's power projection, deterministic with the trace as the linear form.
  - **Dense O(D³):** LU-Krylov or Hessenberg (Dumas–Pernet–Wan).
  - **Polynomial matrices:** Berthomieu–Neiger–Safey El Din's Hermite normal form, as in msolve.
- **The trace form over ℚ** is still needed in the fallback (§6.4), for the real count of systems outside shape position. There, Rouillier's formulas would replace the full matrices.

### 6.4 The fallback, and the verifier's independence

- **Outside shape position** (I not radical, or no shape at any prime tried), today's route stays: the basis over ℚ, the Hermite count and the RUR of √I (Rouillier, Proposition 5.2). It is made faster by §6.3. Its certificate is the open part of Q2. The candidates:
  - Theorem 2.4 for a basis rebuilt from primes, at the cost of S-pair reductions over ℚ (homogenized Cyclic-7: 3,436 s with that check against 52 s without, Idrees–Pfister–Steidel Tables 1–2);
  - Gao–Volny–Wang's cover criterion for a signature basis (unread; known to us through Hofstadler–Levandovskyy 2025, Proposition 39), whose check is linear in the basis size;
  - or today's tracked cofactors.
- **The verifier stays independent** by checking the solver's RUR as a claim, not by recomputing it:
  - it runs steps 1–4 of §6.2 itself, at its own prime, not on the solver's list;
  - it matches the claimed points in the rational form (§6.5).

### 6.5 Matching claimed coordinates (Q4)

- **Today:** a claimed coordinate (a minimal polynomial m_c and an isolating interval or disk) is matched by evaluating m_c(rᵥ(t)) mod f, through the inverted rᵥ.
- **In the rational form:** test m′^(deg m_c)·m_c(Qᵥ/m′) ≡ 0 mod m_k, where m_k is the irreducible factor of m whose root the point lies on. Then disks single out the root.
- **Or avoid the per-call evaluation altogether:** compute each coordinate's characteristic polynomial over each factor, res_t(m_k(t), m′(t)·X − Qᵥ(t)), and compare polynomials.

### 6.6 The basis modulo primes (Q3)

- **In §6.1, bases are computed only modulo primes.** So the question is what runs per prime. The candidates:
  - our Buchberger with Gebauer–Möller, made modular;
  - the same, with the reductions learnt on the first prime and replayed on the others (Traverso's Gröbner trace, unread; Parisse's "F4 with learning");
  - F4 (Faugère 1999, unread; Roune–Stillman's measured implementation choices);
  - a signature algorithm (the Eder–Faugère survey, which favours Schreyer-like orders).
- **The walk:** zero dimension needs no order change in §6.1 (grevlex, then M_t, then the RUR). It would matter only for positive dimension.

### 6.7 Positive-dimensional systems that are not triangular (Q5)

**Today:** a positive-dimensional answer is a "case with conditions": one polynomial in the last free targets, with the others linear in it, over ℂ or ℝ. Cyclic-4 is refused.

**The families we read:**
- **Gianni–Trager–Zacharias:** splitting I = (I : s^∞) ∩ (I + ⟨s⟩), so that each piece is in general position or triangular. This is the route nearest our code.
- **Regular chains:** Lazard 1991, and Chen–Moreno Maza 2012's Triangularize, with Kalkbrener's closures not enough on their own.
- **The Thomas decomposition** (Bächler et al.): disjoint cases, close to our case-split answers.
- **Lecerf's equidimensional decomposition** by lifting fibres.
- **Decker–Greuel–Pfister's comparison** of primary decomposition methods.
- **Parametric FGLM** (Dehghani Darmian–Hashemi 2017).
- **Over ℝ:**
  - a point in every connected component by critical points (Rouillier–Roy–Safey El Din 2000; Safey El Din–Schost 2003; Basu's 2014 survey);
  - sign conditions at those points as Tarski queries from the trace form (Cox 2020, Theorem 5.3).

## 7. Later needs

- **W3:** virtual substitution, one `RootOf` design, single-cell CAD.
- **W4:** ANewDsc and ball arithmetic for real roots.
- **W5:** simplification, including the answer document's node limit (Chandra-5).

## 8. Out of scope for this review

- **Numerical homotopy continuation** (PHCpack, Bertini, HomotopyContinuation.jl) as a solver; it may be a cross-check tool only.
- **CAD and quantifier elimination** (W2d is merged; W3 follows).
- **Any outside library or code,** including msolve's, Giac's, Singular's or Magma's. Their published descriptions and papers are welcome.
- **Any heuristic that would decide an answer,** randomness without a fixed seed, and timing limits.

## 9. Questions

Q1. **The quotient's linear algebra (§6.3):**
- At our sizes (D from 32 to 924, word primes, our own code), which method should compute t's minimal polynomial and the numerators modulo p? Wiedemann or Berlekamp–Massey on the sparse M_t, power projection, or dense O(D³) Krylov or Hessenberg? Does any of them need randomness that a fixed seed cannot make deterministic?
- Rouillier's O(D³) algorithms take the multiplication table as given. We have only the n matrices M_{xᵢ}. What is the cheapest exact way to build Vtr(1), the vector of the basis monomials' traces? And in shape position, can the traces be avoided entirely?
- **The separating form:** is a fixed sequence (we use Σ aᵛ·xᵥ for a = 0, 1, 2, …) enough with Rouillier's Proposition 6.1, or should ℓ be searched modulo p differently?
- **For the fallback's real count over ℚ:** the trace form's signature is the number of positive minus negative eigenvalues. Since the form is symmetric, all its eigenvalues are real. So Descartes' rule of signs on its characteristic polynomial, rebuilt over ℚ from primes and checked, would give the signature exactly. Is that sound and cheaper than an exact LDLᵀ over ℚ?

Q2. **The certificate (§6.2):**
- **Is §6.2 sound as written?** Does Theorem 2.4 need p to avoid the denominators of S (of m and the Qᵢ) as well as the input's? Is Idrees–Pfister–Steidel's global-order statement the right citation for lex in n + 1 variables, or is Arnold's Theorem 7.1 (unread) needed?
- **Outside shape position:** what is the cheapest exact certificate (§6.4)? Theorem 2.4 with S-pairs over ℚ, the cover criterion with a signature basis, Pauer's lucky primes (unread), or something else?
- **The number of primes and bad primes:**
  - Wang–Guy–Davenport with a proven bound, or MQRR with the exact check deciding?
  - Is Abbott–Bigatti–Robbiano's ordering of leading-term tuples worth building beside majority vote?
  - Is Böhm–Decker–Fieker–Pfister's use of bad primes (unread) needed?
- **Is the verifier's independence in §6.4 enough:** a certificate checked at its own prime, instead of a recomputation?

Q3. **The basis per prime (§6.6):**
- Since §6.1 needs bases only modulo primes, which algorithm should come first for Katsura-8 (D = 256), Cyclic-7 (924), Katsura-7 (128), ipp (64) and D1 (48, with a 2,113-bit basis over ℚ)? Buchberger made modular, a learnt trace replayed, F4, or a signature algorithm?
- **When a learnt trace is replayed at an unlucky prime,** how is that detected, and is detection exact?
- **Is the Gröbner walk needed at all in W2e,** given §6.1, or only for positive dimension?

Q4. **Matching claimed coordinates (§6.5):**
- Rational-form evaluation per claimed coordinate, or each coordinate's characteristic polynomial from the RUR compared as a polynomial?
- Should m be factored first, so that every test runs modulo an irreducible factor?

Q5. **Positive-dimensional systems that are not triangular (§6.7):**
- Which decomposition gives pieces our parametric answer can describe ("one polynomial in the free targets, the others linear in it"), exactly, over ℂ and over ℝ? Gianni–Trager–Zacharias splitting, regular chains, the Thomas decomposition, or equidimensional decomposition?
- Which needs the least new machinery beside a basis rebuilt from primes and our factoring?
- **For Cyclic-4,** what should the answer be, and how should each piece be certified?
- **Over ℝ,** when must a piece with no real point be detected, and is the critical-points method needed in W2e or can it wait for W3?

Q6. **Anything else the profile and the reading suggest,** within the rules in §1.

## 10. How to answer

Please answer Q1–Q6 in order. For each point:
- say whether you agree with the draft;
- give a better alternative where you have one;
- give real citations (authors, title, venue, year, and the theorem or algorithm number);
- mark anything you are not sure of.

Reports of pitfalls in msolve, Giac, Singular's `modStd`, Magma or Maple are welcome as descriptions only.

## 11. References

### Read by us

Notes are in the W2e dossier's `literature-notes.md`. The msolve paper was read for the suite's counts. Bouzidi et al. and Kobel–Rouillier–Sagraloff were read for an earlier review (W0C-1's slow runs).

**The quotient's linear algebra and the RUR:**
- F. Rouillier, "Solving zero-dimensional systems through the rational univariate representation", Inria report RR-3426 (1998); AAECC 9 (1999).
- A. Bostan, B. Salvy, É. Schost, "Fast algorithms for zero-dimensional polynomial systems using duality", AAECC 14 (2003).
- X. Dahan, É. Schost, "Sharp estimates for triangular sets", ISSAC 2004.
- J.-C. Faugère, C. Mou, "Sparse FGLM algorithms", J. Symbolic Comput. 80 (2017).
- J.-G. Dumas, C. Pernet, Z. Wan, "Efficient computation of the characteristic polynomial", ISSAC 2005.
- J. Berthomieu, C. Eder, M. Safey El Din, "msolve: a library for solving polynomial systems", ISSAC 2021.
- J. Berthomieu, V. Neiger, M. Safey El Din, "Faster change of order algorithm for Gröbner bases under shape and stability assumptions", ISSAC 2022.
- B. Parisse, "Certifying a probabilistic parallel modular algorithm for rational univariate representation", arXiv:2106.10912 (2021).
- D. A. Cox, "Stickelberger and the eigenvalue theorem", arXiv:2007.12573 (2020).

**Rational reconstruction and good primes:**
- P. S. Wang, M. J. T. Guy, J. H. Davenport, "P-adic reconstruction of rational numbers", SIGSAM Bull. 16 (1982).
- M. Monagan, "Maximal quotient rational reconstruction", ISSAC 2004.
- J. Abbott, A. M. Bigatti, L. Robbiano, "Ideals modulo a prime", arXiv:1801.06112.
- F. Pauer, "Gröbner bases with coefficients in rings", J. Symbolic Comput. 42 (2007).

**Modular bases and their certificates:**
- N. Idrees, G. Pfister, S. Steidel, "Parallelization of modular algorithms", J. Symbolic Comput. 46 (2011).
- C. Hofstadler, V. Levandovskyy, "Modular algorithms for computing Gröbner bases in free algebras", arXiv:2502.11606 (2025).

**Computing bases:**
- B. H. Roune, M. Stillman, "Practical Gröbner basis computation", ISSAC 2012.
- C. Eder, J.-C. Faugère, "A survey on signature-based algorithms for computing Gröbner bases", J. Symbolic Comput. 80 (2017).
- J.-C. Faugère, "A new efficient algorithm for computing Gröbner bases without reduction to zero (F5)", report version of ISSAC 2002.
- Also read and judged not to bear on the build: Dönch 2013; Kim et al., arXiv:1507.03217; Suzuki 2009; Ma, arXiv:2202.09493.

**Matching and isolation:**
- Y. Bouzidi, S. Lazard, G. Moroz, M. Pouget, F. Rouillier, M. Sagraloff, "Improved algorithms for solving bivariate systems via rational univariate representations", Inria report.
- A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials … and now for real!", arXiv:1605.00410.

**Positive dimension:**
- D. Lazard, "A new method for solving algebraic systems of positive dimension", Discrete Appl. Math. 33 (1991).
- C. Chen, M. Moreno Maza, "Algorithms for computing triangular decomposition of polynomial systems", J. Symbolic Comput. 47 (2012).
- P. Gianni, B. Trager, G. Zacharias, "Gröbner bases and primary decomposition of polynomial ideals", J. Symbolic Comput. 6 (1988).
- W. Decker, G.-M. Greuel, G. Pfister, "Primary decomposition: algorithms and comparisons" (1999).
- G. Lecerf, "Computing the equidimensional decomposition of an algebraic closed set by means of lifting fibers", J. Complexity 19 (2003).
- T. Bächler, V. Gerdt, M. Lange-Hegermann, D. Robertz, "Algorithmic Thomas decomposition of algebraic and differential systems", arXiv:1108.0817.
- X. Li, M. Moreno Maza, É. Schost, "Fast arithmetic for triangular sets", J. Symbolic Comput. 44 (2009).
- A. Dehghani Darmian, A. Hashemi, "Parametric FGLM algorithm", J. Symbolic Comput. 82 (2017).
- M. Moreno Maza, "Modular algorithms for computing triangular decompositions of polynomial systems" (invited-talk abstract).
- L. Bernasconi, E. Mayr, M. Mnuk, M. Raab, "Computing the dimension of a polynomial ideal" (TU München, 2002).

**Positive dimension over ℝ:**
- F. Rouillier, M.-F. Roy, M. Safey El Din, "Finding at least one point in each connected component of a real algebraic set defined by a single equation", J. Complexity 16 (2000).
- M. Safey El Din, É. Schost, "Polar varieties and computation of one point in each connected component of a smooth real algebraic set", ISSAC 2003.
- S. Basu, "Algorithms in real algebraic geometry: a survey", arXiv:1409.1534 (2014); §§1–2 read in full, the rest skimmed.

### Not read by us (on our list, never obtained)

- P. Pedersen, M.-F. Roy, A. Szpirglas, "Counting real zeros in the multivariate case" (1993). Its main theorem is read in Cox 2020.
- S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*, 2nd ed. Covered only by Basu's survey.
- M. Noro, K. Yokoyama, "A modular method to compute the rational univariate representation of zero-dimensional ideals", J. Symbolic Comput. 28 (1999).
- J.-C. Faugère, P. Gianni, D. Lazard, T. Mora, "Efficient computation of zero-dimensional Gröbner bases by change of ordering" (FGLM), J. Symbolic Comput. 16 (1993).
- F. Winkler, "A p-adic approach to the computation of Gröbner bases", J. Symbolic Comput. 6 (1988).
- F. Pauer, "On lucky ideals for Gröbner basis computations", J. Symbolic Comput. 14 (1992).
- E. A. Arnold, "Modular algorithms for computing Gröbner bases", J. Symbolic Comput. 35 (2003). Its result is read as Idrees–Pfister–Steidel's Theorem 2.4.
- C. Traverso, "Gröbner trace algorithms", ISSAC '88.
- J.-C. Faugère, "A new efficient algorithm for computing Gröbner bases (F4)", J. Pure Appl. Algebra 139 (1999).
- S. Collart, M. Kalkbrener, D. Mall, "Converting bases with the Gröbner walk", J. Symbolic Comput. 24 (1997).
- M. Kalkbrener, "A generalized Euclidean algorithm for computing triangular representations of algebraic varieties", J. Symbolic Comput. 15 (1993).
- P. Aubry, D. Lazard, M. Moreno Maza, "On the theories of triangular sets", J. Symbolic Comput. 28 (1999).
- H. Kredel, V. Weispfenning, "Computing dimension and independent sets for polynomial ideals", J. Symbolic Comput. 6 (1988).
- S. Gao, F. Volny IV, M. Wang, "A new framework for computing Gröbner bases", Math. Comp. 85 (2016). Its cover criterion is read in Hofstadler–Levandovskyy.
- J. Böhm, W. Decker, C. Fieker, G. Pfister, "The use of bad primes in rational reconstruction", Math. Comp. 84 (2015).
