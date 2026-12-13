# Polynomial systems, part 2: what W2e built, positive dimension, and the walls left — handoff for review (W2e)

Date: 2026-12-13. Status: **steps 1–3 and the first part of step 4 are built and measured, on a branch not yet merged.** Step 4 (positive dimension) is designed and approved, then amended by decision 91, and its build continues while this review runs.

This handoff is written for an outside reviewer who has seen neither the repository nor the first W2e handoff.
- **We ask for corrections, risks and better machinery,** where better machinery exists (§9). Please give real, checked citations, and say plainly when you are not sure.
- **§2–§5 report what is built,** with measurements. **§6 is step 4's design,** and §9 asks whether it is sound, complete, and the best choice for our rules.
- **The sources we read are listed in §12,** and so are the ones we did not. Please say which unread ones your answers rest on, so the project owner can bring them.

## 1. Context and rules

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page in a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters.
- **Its exact engine is in Rust.** It runs as WebAssembly in a Web Worker, and natively in tests. Its big integers are our own crate: 64-bit digits natively, 32-bit digits in WebAssembly.
- **W2 is "the algebra and CAD speed spine",** in five gates: W2a factoring (van Hoeij), W2b number fields (Trager, relative van Hoeij), W2c multivariate factoring (Lecerf, Wang's EEZ) and W2d CAD speed are merged. **W2e, polynomial systems, is this handoff.**

**The rules every answer obeys:**
- **Exact only.** Every answer is proven, and every heuristic only chooses a route that an exact check then decides.
- **Deterministic, and identical in both builds.** Primes, separating forms and probe vectors come from fixed sequences.
- **Our own code only.** No outside computer algebra system or library runs in the product. Singular and msolve are used only to confirm the test suite's reference counts.
- **An independent verifier** re-checks every answer before it is shown.
- **A work budget of 2·10¹⁰ units per request,** counted deterministically. There is no time limit in the app. The three-minute ceiling below exists only in measurements.

## 2. Where W2e started

**The stress suite** has 37 cases: Katsura 3–8, Cyclic 4–7, Eco 5–8, Noon 3–5, Reimer 3–5, Chandra 4–7, boon, heart, ipp, d1 and bacillus, and eight complex twins.
- Each case's reference is its published solution count, complex and, where published, real.
- Singular 4.3.2 and msolve 0.6.5 confirm every count; they are black boxes, never referees.

**Gate 0** profiled the suite on the engine as it was. Every stop had one of three walls:
1. **Buchberger's basis:** Katsura-8, Cyclic-7 and ipp.
2. **The quotient's dense linear algebra over ℚ,** of order D⁴: eight stops.
3. **The verifier,** which recomputed the basis with cofactors, recounted by the Hermite form, and checked the points in their number field: six stops.

13 of the 37 were solved within three minutes, and 18 with no time limit. Positive-dimensional systems that are not triangular (Cyclic-4) were refused.

**The first handoff** asked how to remove those walls. Gemini's review found its draft certificate unsound: Idrees–Pfister–Steidel's Theorem 2.4 fails for inhomogeneous input, and we confirmed two counterexamples. The certificate became Gao–Volny–Wang's cover criterion (decision 72).

## 3. What W2e built

### 3.1 Step 1: the verifier in the rational form

- **The rational univariate representation (RUR)** is kept as xᵢ = gᵢ(t)/g₁(t) modulo f(t), and g₁ is never inverted.
- **The checks:**
  - the separating identity and every input substituted, multiplied through by powers of g₁, as remainders modulo f in ℤ[t] (Parisse 2021, Theorem 2);
  - each claimed coordinate matched to a root of its eliminant's irreducible factor, with certified disks.
- **Result:** all six verifier stops of Gate 0 end.

### 3.2 Step 2: the linear algebra modulo primes

- **For each word prime from a fixed list:**
  - sparse multiplication matrices from the basis;
  - a trace vector and Krylov power sums;
  - f by Newton's identities, the gᵥ by Rouillier's formula, and each eliminant by Berlekamp–Massey.
- **Rebuilt over ℚ** by the Chinese remainder theorem and maximal-quotient rational reconstruction (Monagan). An image is kept once one more prime agrees.
- **Proven exactly, in the solver and again in the verifier,** which receives the representation as a claim:
  - degree and gcd;
  - the separating identity;
  - every input substituted;
  - each eliminant proven by membership.
- **Systems outside shape position** keep the route over ℚ.

### 3.3 Step 3: the basis modulo primes, certified over ℚ

- **Packed monomials:** each monomial is one 128-bit word with guard bits, so a product, a quotient and a divisibility test are each one word operation.
- **Gao–Volny–Wang (ePrint 2010/641) modulo a word prime,** in their g2 order (Schreyer's):
  - lc(u) is tracked for the equal-signature cases;
  - only the minimal syzygy signatures are kept;
  - one reduction at a time;
  - the run's *recipe* (each candidate and what it became) is recorded.

  Cyclic-7 processes exactly the 974 candidates of the paper's Table 3.2, in 0.35 s.
- **The cover certificate over ℚ:**
  - the recipe is followed with fraction-free regular reductions, dividing out the content every four scalings;
  - then Theorem 2.3(c) is checked on every J-pair;
  - the certified basis is reduced, which gives the ideal's reduced basis.

  A wrong recipe can only fail the check, or certify the true basis anyway.
- **The certified exact basis** replaces Buchberger in the solver (kept as the fallback) and the tracked cofactors in the verifier. The verifier follows the solver's recipe and repeats the rebuild and the cover check.
- **Checks:** 20,000 random systems were all certified, each equal to Buchberger's basis. Eleven of fourteen planted bugs were caught; the three survivors were explained.

### 3.4 Step 4a: certified bases in lex and block orders

- **Term orders** are grevlex, lex, and block orders (grevlex in each block). Each compares by a key built from the packed word.
- **The signature run, the rebuild, the cover check and the reduction** take the order as a parameter. The g2 order is compatible with every term order, so the run terminates (Huang, Theorem 3.2, as cited by Gao–Volny–Wang).
- **Checks:** on 4,995 random systems the certified lex basis equals Buchberger's lex basis.

### 3.5 The suite now

All 37 cases ran under the three-minute ceiling and the work budget.

| Outcome | Gate 0 | Now | Cases now |
| --- | --- | --- | --- |
| Solved within three minutes, with the published count | 13 | **24** | Cyclic-6 (24 points, 5.0 s) and Eco-8 (8 points, 4.4 s) among the new |
| Verified, over the answer's 10,000-node limit | 1 | 5 | Katsura-5, Katsura-6, Chandra-5, Chandra-6, D1 (deferred: decision 83) |
| Stopped, or over three minutes, in Gate 0's three walls | 22 | 0 | — |
| Stopped in real-root isolation | — | 4 | Katsura-7 (D = 128), Reimer-5 (144), Chandra-7 (64), Bacillus (44) |
| Stopped in the representation at large D | — | 2 | Katsura-8 (D = 256), Cyclic-7 (D = 924) |
| Stopped in the rebuild over ℚ | — | 1 | ipp |
| Refused | 1 | 1 | Cyclic-4 (positive dimension) |

**Faster as well:** Heart 11.3 s → 0.1 s, Boon 4.0 s → 0.1 s, Eco-7 13.8 s → 0.9 s.

**Every recorded output and work pin outside the suite is unchanged** under both digit sizes.

## 4. Today's answers, and today's positive-dimensional route

**An answer is one of these:**
- a finite set of exact points (algebraic numbers with isolating intervals or certified disks);
- a parametric set: values as expressions in free parameters, with constraints;
- a union of those;
- a case tree, where each case is exact conditions on the parameters leading to a set.

**The parameters gate** decides an equation or a small system in one unknown whose coefficients carry free parameters. Its answer is such a case tree.
- With one parameter, it uses exact cells. Discriminants, leading coefficients and resultants are projected; roots are named by their place on each cell; adjacent cells with equal answers merge.
- With several parameters, it uses sign-condition trees.
- It refuses some conjunctions of several equations in the unknown with several parameters. One is xy = 0 with xz = 0, solved for x.
- Its verifier specializes every case at a sample.

**Today's route for a positive-dimensional system** (from before W2):
1. A lex basis, with the targets in their order.
2. **U** is the longest run of trailing targets such that no basis element lies in ℚ[U].
3. The last dependent target goes through the parameters gate, with U as parameters.
4. **Every earlier dependent must have exactly one basis element, x + r(later targets),** so x = −r. Anything else is refused.

It solves, for example, xy = 0, the circle, and Cyclic-4's piece once it is split off (§6.3).

**It refuses:**
- Cyclic-4 itself;
- Kredel–Weispfenning's Example 1.4 (xy = xz = 0), because the gate refuses the two equations in x;
- natural systems such as x² + y² = 1, z² = 1 in x, y, z.

## 5. The decisions so far (57–91)

- **57–64, the suite:**
  - the build is decided by Gate 0;
  - classic families and application systems, with published counts confirmed by two tools;
  - Cyclic-4 enters the suite;
  - complex twins;
  - ipp is referenced by its real count.
- **65–71, the build and the first handoff:**
  - all four parts are built: the verifier, the linear algebra, the basis and positive dimension;
  - multi-modular arithmetic is allowed only with an exact check;
  - the order is verifier, linear algebra, basis;
  - the reading is closed after seven batches.
- **72–75, after the first review:**
  - Gao–Volny–Wang's cover criterion;
  - a signature algorithm modulo primes;
  - F4, Traverso and Gao–Volny–Wang are read first;
  - **proving that a positive-dimensional piece has no real point waits for W3,** with a typed refusal until then.
- **76–83, steps 1 and 2:**
  - the design is approved;
  - claimed points are matched through the eliminants' factors;
  - the verifier checks the solver's representation as a claim;
  - systems outside shape position keep the route over ℚ;
  - a three-minute ceiling in measurements only;
  - **a new step 5, fast exact real-root isolation;**
  - answers over the node limit are deferred.
- **84–86, step 3:**
  - one modular reduction at a time first;
  - the verifier rebuilds from the solver's recipe;
  - **the certified exact basis.** A route that used the modular basis alone stopped proving eliminants by substitution on Eco-8, D1 and Cyclic-6.
- **87–90, step 4:**
  - **decompose only until each piece can be written** (embedded components and primality are skipped; full primary decomposition is recorded for later);
  - a split certificate for the verifier;
  - certified bases in lex and block orders;
  - the design of §6 is approved.
- **91 (this handoff):**
  - **every dependent target goes through the parameters gate,** not only the last (§6.2);
  - W2e's progress goes out for review, and the build continues meanwhile.

## 6. Step 4: positive dimension (designed; 4a built, the rest in progress)

### 6.1 The decomposition

Today's route runs first, so every answer it gives today is unchanged. When it refuses:

1. **Dimension and the free targets (Kredel–Weispfenning).**
   - From the certified reduced grevlex basis's leading monomials, DIMREC enumerates the maximal sets U with no leading monomial in U's variables alone. dim I is the largest |U| (Theorem 2.1, with Carra-Ferro's extension to a reduced basis in any order, their Remark 2.4(ii)).
   - **U is chosen by a fixed rule:** a set of size dim I, preferring the targets latest in the targets' order. The targets are then reordered so that X∖U comes first and U last.
2. **The split (Gianni–Trager–Zacharias, Proposition 3.7 and §8).**
   - G is the certified lex basis with X∖U first. Read over ℚ(U), it is a zero-dimensional basis.
   - h is the square-free part of the product of its leading coefficients in ℚ[U].
   - **The piece J = I : h^∞** is the basis of I + ⟨1 − t·h⟩ in a block order with t first, keeping the elements free of t. That basis is certified, then J's lex basis.
   - **The rest R = I + ⟨h⟩** goes through the whole procedure again: as a finite system (steps 1–3) or as a positive-dimensional one. That recursion catches hidden components (Kredel–Weispfenning, Example 2.7).
   - If h is constant, J = I and there is no rest.
3. **Each piece is written by the gated triangular route** (§6.2).
4. **Redundancy:** a piece or point contained in another piece is dropped, proven by membership. Either the other piece's generators reduce to zero by its basis, or the point satisfies them exactly.
5. **The answer** is the union, mapped back to the targets' order. Over ℝ, a piece whose real emptiness is hard to prove gets a typed refusal (decision 75).

### 6.2 The gated triangular route (decision 91)

For a piece with free targets U and dependent targets x₁, …, x_d (in that order, all before U), with lex basis B:
1. **Back-substitution.** For v = d, d−1, …, 1, the elements of B whose lowest variable is xᵥ involve only xᵥ and later variables. They go to the parameters gate, solved for xᵥ, with U and the later dependents as parameters.
2. **Composition.** Each case's values are expressions in the parameters. The later dependents' values are substituted into the case's values and conditions, so the result is in terms of U alone.
3. **Exactness** follows from the lex basis's structure. A point is in V(B) exactly when, for every v, its xᵥ solves the v-group at its later coordinates. So the composition lists exactly the points of V(B), provided the gate is exact for each group and refuses rather than guesses.

**Examples, all refused today:**
- **x² + y² = 1, z² = 1** in x, y, z: U = {y}. z = ±1 comes from the gate; then x = ±√(1 − y²) with |y| ≤ 1, from the gate with y as parameter.
- **xz = y, y² = z:** lex basis {xy − 1, xz − y, y² − z}, U = {z}.
  - y = ±√z with z ≥ 0, from the gate.
  - x from {xy − 1, xz − y} with y and z as parameters: the gate answers "x = 1/y when z = y² and y ≠ 0, otherwise nothing".
  - After substitution the conditions read, for example, z − (√z)² = 0 and √z ≠ 0. **They are true or decidable on each branch, but they must be simplified or decided exactly** (Q3).
- **x² = ½, y² = ½** with z free: x = ±√½ and y = ±√½. Here the last target does not separate the points over ℚ(U), and factoring over ℚ(U) cannot make x linear.

### 6.3 Cyclic-4, computed

All with certified bases, in a scratch probe:
- **Dimension:** the grevlex leading monomials are c²d⁴, c³d², bd⁴, bcd², bc², b² and a. The maximal independent sets are {c} and {d}, so dim = 1, and U = {d} by the rule.
- **The split:** the lex basis's leading coefficients in ℚ[d] are 1, d⁴ − 1, d² and d²(d⁴ − 1), so h = d(d⁴ − 1).
- **The piece:** J = ⟨a + c, b + d, c²d² − 1⟩. Today's route solves it exactly: (∓1/d, −d, ±1/d, d) for d ≠ 0, two curves. Over ℂ these are Singular's two minimal primes, ⟨a + c, b + d, cd ∓ 1⟩.
- **The rest:** R = I + ⟨h⟩ has the lex basis
  - a + b + c + d,
  - b² + 2bd + d²,
  - bc − bd + c² + cd − 2d²,
  - c³ + c²d − cd² − d³,
  - d⁴ − 1.

  It is finite, and each of its points lies on the curves (b = −d, a = −c, c = ±1/d), so each is dropped by containment.

**Kredel–Weispfenning's Example 1.4** (xy = xz = 0; worked by hand, not yet run):
- The split comes before any gate. U = {y, z} and h = yz, so the piece is ⟨x⟩ (the plane x = 0).
- The rest ⟨xy, xz, yz⟩ recurses into the three axes.
- The y- and z-axes lie in the plane and are dropped, so the answer is {x = 0} ∪ {y = z = 0}.

### 6.4 The split certificate (decision 88)

**The claim** carries each split (I, h, J, R) and every basis's recipe. **The verifier:**
- certifies each basis from its recipe, in its order;
- **soundness:** each input reduces to zero by J's basis, so V(J) ⊆ V(I);
- **completeness:** h^k·g reduces to zero by I's certified basis for every generator g of J, with k recorded. So J ⊆ I : h^∞, and V(I) ⊆ V(J) ∪ V(R). This applies down the recursion, and the finite leaves are verified as in steps 1–3;
- checks each dropped part's containment;
- re-runs the gated triangular route on each piece's certified basis, and checks the formulas shown with the parameters gate's own verifier.

## 7. The zero-dimensional walls that remain

1. **Real-root isolation** (the planned step 5; decision 82). Four cases stop here: Katsura-7 (D = 128, 87% of its work in isolating the RUR's f), Reimer-5 (144, 78%), Chandra-7 (64), Bacillus (44).
   - Bacillus and Chandra-7 spend 89% and 51% on the eliminants' roots, which are found over ℂ for matching.
   - **Today's isolation:**
     - complete factorization over ℚ (van Hoeij);
     - then Vincent–Collins–Akritas with Descartes' rule, by Taylor shifts on big integers;
     - cross-checked by an independent Sturm count;
     - complex roots by certified disks;
     - each point's coordinates matched to its eliminants' roots, refined once per width.
2. **The representation at large D** (Katsura-8, D = 256; Cyclic-7, D = 924): `zd_modular` is 74% and 91% of their work. The cost is the Krylov power sums with sparse matrices, over as many primes as the rebuild needs (Cyclic-7's basis has 209 elements, 27,187 terms and coefficients up to 292 bits). Both answers would also exceed the node limit (84 and 56 real points).
3. **ipp's rebuild over ℚ:** following the recipe needs about 1.5·10¹¹ units of intermediate coefficient swell, while reducing the final basis costs only 3·10⁸.
4. **The answer's size** (five cases): deferred (decision 83). A compact answer form is the lasting fix, outside this review.

## 8. Out of scope for this review

- The answer's node limit (§7.4).
- CAD and quantifier elimination (W3), except where Q5 asks what W3 must provide.
- Input of matrices, and special functions.
- F4-style batching of the modular reductions: no measurement calls for it yet (decision 84).

## 9. Questions

Q1. **The decomposition (§6.1):**
- Is it sound and complete for the solution set, over ℂ and over ℝ?
- Does the recursion on I + ⟨h⟩ terminate in every case, and does it reach every hidden component?
- Is choosing U by "latest targets first" ever worse than another rule for the pieces' simplicity or the cost?
- Is the saturation by one extra variable in a block order the cheapest certified way to get J at our sizes? The alternatives we know of are Bayer's trick when h is a variable, a basis over ℚ(U) contracted directly, and Shimoyama–Yokoyama's localization.

Q2. **Better machinery for positive dimension.** Our reading (§12) found three exact families:
1. Gröbner splitting by independent sets (Gianni–Trager–Zacharias): our design, closest to the code we have.
2. Lazard–Wu regular chains (Lazard 1991; Chen–Moreno Maza 2012): factorization-free, with every point's description.
3. The Thomas decomposition (Bächler–Gerdt–Lange-Hegermann–Robertz): disjoint simple systems, with inequations native, which is the shape of our case trees.

For answers that must list every point, with an independent exact verifier, in our own code: is one of them clearly superior to §6 at our sizes? What would its certificate be, beside our cover-certified bases? Is there machinery we have not considered, such as comprehensive triangular decompositions or comprehensive Gröbner systems?

Q3. **The gated route's conditions (§6.2):**
- Is back-substitution through the parameters gate, with later dependents as parameters, exact as argued?
- After substitution, conditions hold radicals or root objects, such as z − (√z)² = 0 or √z ≠ 0. How should they be decided or simplified exactly? Is there a canonical form for such answers, for example regular semi-algebraic systems (Chen–Davenport–May–Moreno Maza–Xia–Xiao)?
- **Groups of several equations.** Today's gate refuses some groups of several equations in one target with several parameters, such as xy = 0 with xz = 0 for x. The split usually removes such groups first (Example 1.4, §6.3), but not always. How should a group be reduced exactly: by its gcd over ℚ(parameters) with the parameter cases where that gcd changes, or by another method? And what blow-up of cases should we expect?

Q4. **The split certificate (§6.4):** is it sound as written? Does it need anything more, such as a bound on k, a check on h itself, or a check that R is exactly I + ⟨h⟩? Is there a cheaper certificate for J ⊆ I : h^∞ than the reductions of h^k·g?

Q5. **Over ℝ:** decision 75 defers proving a piece's real emptiness to W3. Which pieces can §6 decide without that, for example when every case of the gate is decided exactly? Which method should W3 provide for the rest: critical points (Safey El Din–Schost, Rouillier–Roy–Safey El Din), CAD over the free targets, or another?

Q6. **Real-root isolation (§7.1):**
- For square-free integer polynomials of degree 44–256 with coefficients of hundreds to thousands of bits, which exact, deterministic method should replace Vincent–Collins–Akritas with a Sturm cross-check? Candidates: Descartes with asymptotically fast Taylor shifts (Rouillier–Zimmermann), continued fractions (Tsigaridas–Emiris), ANewDsc (Sagraloff–Mehlhorn; Kobel–Rouillier–Sagraloff), and complex root isolation by the Pellet test (Becker–Sagraloff–Sharma–Yap).
- Is the Sturm cross-check worth its cost, or is Descartes' certificate enough on its own?
- For matching, can each coordinate's real values be read from the RUR at isolated real roots of f, without isolating every eliminant over ℂ?

Q7. **The representation at large D, and ipp (§7.2, §7.3):**
- For D = 256 and 924, what is the cheapest exact route to the RUR modulo primes from our certified basis: block Wiedemann, Faugère–Mou's sparse FGLM, or Berthomieu–Neiger–Safey El Din's change of order?
- For ipp, is there a sound certificate for a basis rebuilt by the Chinese remainder theorem and rational reconstruction, rather than following the recipe over ℚ? The cover criterion needs every pair proven to lie in the module, which our rebuild proves by construction.

Q8. **Anything else** the measurements and the reading suggest, within the rules in §1.

## 10. How to answer

- **Please answer per question,** with citations you have checked (author, title, venue, year, and the theorem or section).
- **Mark each claim** as proven in a source, checked by you, or your opinion.
- **Where you suggest other machinery,** say what it needs that we lack (§2–§4 list what we have) and how its answers would be verified independently.
- **Counterexamples are the most valuable answers,** to §6.1's completeness, §6.2's exactness or §6.4's certificate.

## 11. What we have, for reference

- **Exact arithmetic:** big integers and rationals; polynomials over ℚ in any number of variables; algebraic numbers (minimal polynomial with isolating interval or disk).
- **Algebra:** univariate factoring over ℚ (van Hoeij) and over number fields (Trager, relative van Hoeij); multivariate factoring over ℚ (Lecerf, EEZ).
- **Gröbner bases:** Buchberger; certified signature bases in grevlex, lex and block orders.
- **Zero-dimensional route:** modular RUR, Hermite counts, number-field point checks.
- **Real algebraic geometry:** CAD with lifting over algebraic sample points; the parameters gate; real-root isolation (§7.1).

## 12. References

### Read by us (for this handoff's questions)

1. F. Rouillier, "Solving zero-dimensional systems through the rational univariate representation", AAECC 9(5) (1999) 433–461 (Inria RR-3426).
2. M. Monagan, "Maximal quotient rational reconstruction: an almost optimal algorithm for rational reconstruction", ISSAC 2004, 243–249.
3. J.-C. Faugère, C. Mou, "Sparse FGLM algorithms", J. Symbolic Comput. 80 (2017) 538–569.
4. J. Berthomieu, V. Neiger, M. Safey El Din, "Faster change of order algorithm for Gröbner bases under shape and stability assumptions", ISSAC 2022.
5. J. Berthomieu, C. Eder, M. Safey El Din, "msolve: a library for solving polynomial systems", ISSAC 2021.
6. N. Idrees, G. Pfister, S. Steidel, "Parallelization of modular algorithms", J. Symbolic Comput. 46 (2011) 672–684.
7. B. Parisse, "Certifying a probabilistic parallel modular algorithm for rational univariate representation", arXiv:2106.10912v3.
8. J.-C. Faugère, "A new efficient algorithm for computing Gröbner bases (F4)", J. Pure Appl. Algebra 139 (1999) 61–88.
9. S. Gao, F. Volny IV, M. Wang, "A new algorithm for computing Gröbner bases", IACR ePrint 2010/641 (published as "A new framework for computing Gröbner bases", Math. Comp. 85 (2016) 449–465).
10. C. Eder, J.-C. Faugère, "A survey on signature-based algorithms for computing Gröbner bases", J. Symbolic Comput. 80 (2017) 719–784.
11. M. Noro, 計算機代数入門 (lecture notes, 2005), chapters 10–11 (Traverso's trace lifting; Noro–Yokoyama's modular RUR).
12. P. Gianni, B. Trager, G. Zacharias, "Gröbner bases and primary decomposition of polynomial ideals", J. Symbolic Comput. 6 (1988) 149–167.
13. H. Kredel, V. Weispfenning, "Computing dimension and independent sets for polynomial ideals", J. Symbolic Comput. 6 (1988) 231–247.
14. D. Lazard, "A new method for solving algebraic systems of positive dimension", Discrete Appl. Math. 33 (1991) 147–160.
15. C. Chen, M. Moreno Maza, "Algorithms for computing triangular decomposition of polynomial systems", J. Symbolic Comput. 47 (2012) 610–642.
16. T. Bächler, V. Gerdt, M. Lange-Hegermann, D. Robertz, "Algorithmic Thomas decomposition of algebraic and differential systems", arXiv:1108.0817 (2011).
17. W. Decker, G.-M. Greuel, G. Pfister, "Primary decomposition: algorithms and comparisons", *Algorithmic Algebra and Number Theory*, Springer (1999) 187–220.
18. G. Lecerf, "Computing the equidimensional decomposition of an algebraic closed set by means of lifting fibers", J. Complexity 19 (2003) 564–596.
19. F. Rouillier, M.-F. Roy, M. Safey El Din, "Finding at least one point in each connected component of a real algebraic set defined by a single equation", J. Complexity 16 (2000) 716–750.
20. M. Safey El Din, É. Schost, "Polar varieties and computation of one point in each connected component of a smooth real algebraic set", ISSAC 2003, 224–231.
21. A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials … and now for real!", arXiv:1605.00410 (ISSAC 2016).
22. A. Dehghani Darmian, A. Hashemi, "Parametric FGLM algorithm", J. Symbolic Comput. 82 (2017).
23. X. Li, M. Moreno Maza, É. Schost, "Fast arithmetic for triangular sets: from theory to practice", J. Symbolic Comput. 44 (2009).

### Not read by us (named in §9; please say if your answer rests on them)

- M. Kalkbrener, "A generalized Euclidean algorithm for computing triangular representations of algebraic varieties", J. Symbolic Comput. 15 (1993) 143–167.
- P. Aubry, D. Lazard, M. Moreno Maza, "On the theories of triangular sets", J. Symbolic Comput. 28 (1999) 105–124.
- C. Chen, J. H. Davenport, J. P. May, M. Moreno Maza, B. Xia, R. Xiao, "Triangular decomposition of semi-algebraic systems", J. Symbolic Comput. 49 (2013) 3–26.
- T. Shimoyama, K. Yokoyama, "Localization and primary decomposition of polynomial ideals", J. Symbolic Comput. 22 (1996) 247–277.
- G. Carra-Ferro, the 1987 result cited as Remark 2.4(ii) by Kredel–Weispfenning.
- F. Rouillier, P. Zimmermann, "Efficient isolation of polynomial's real roots", J. Comput. Appl. Math. 162 (2004) 33–50.
- E. Tsigaridas, I. Emiris, "On the complexity of real root isolation using continued fractions", Theoret. Comput. Sci. 392 (2008) 158–173.
- M. Sagraloff, K. Mehlhorn, "Computing real roots of real polynomials", J. Symbolic Comput. 73 (2016) 46–86.
- R. Becker, M. Sagraloff, V. Sharma, C. Yap, "A near-optimal subdivision algorithm for complex root isolation based on the Pellet test and Newton iteration", J. Symbolic Comput. 86 (2018) 51–96.
- C. Traverso, "Gröbner trace algorithms", ISSAC '88, LNCS 358 (1989) 125–138 (read second-hand in Noro's notes).
- The first W2e handoff's other unread sources remain unread: Pauer 1992, Arnold 2003, Winkler 1988, Collart–Kalkbrener–Mall 1997, Böhm–Decker–Fieker–Pfister 2015, and Noro–Yokoyama 1999 (second-hand in Noro's notes).
