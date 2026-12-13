# CAD speed: fibres over ℚ(α), exact zero tests, sign decisions, verifier orders and homogeneity — handoff for review (W2d)

Date: 2026-12-12. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository.
- **We ask for corrections, risks and better alternatives** where they are relevant (§9). Please give real, checked citations, and say plainly when you are not sure.
- **The references in §11 are not yet read by us** (this environment reaches no publisher); the project owner will read or bring any that your answers rest on. Please say which ones matter most.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters and quantifiers.
- **Its exact engine is in Rust** (`crates/rezanova-equation`). It runs compiled to WebAssembly in a Web Worker on web and desktop, and natively in tests. Its big integers are our own crate: 64-bit digits natively, 32-bit digits in WebAssembly.
- **Phase 2** of the roadmap adds the machinery the solver lacks, in waves W1–W6. **W2 is "the algebra and CAD speed spine",** in five gates:
  1. W2a, the factoring base (merged);
  2. W2b, number fields (merged);
  3. W2c, several variables (merged);
  4. **W2d, CAD speed (this handoff);**
  5. W2e, multi-modular F4 with the Gröbner walk.

  CAD speed came before F4 because a profile (§4) showed that Gröbner bases cost almost nothing in any recorded run, while cylindrical algebraic decomposition (CAD) still stops on the owner's test cases.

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
3. **Our own code only.** No outside crates or libraries, not even in tests. Other systems (QEPCAD B, Giac, Maxima, PARI/GP, SymPy) are run as separate programs for cross-checks and never decide anything.
4. **A deterministic work budget, not time.** Every step charges a context. The page's budget is 2·10¹⁰ units. A run that exhausts it ends with a typed "stopped", never a partial or guessed answer.
5. **No heuristic decides an answer.** Heuristics may choose only speed: which complete method runs, which variable order, which sample. Every result is proven or checked exactly.
6. **Schanuel's conjecture is never assumed.**
7. **Time is measured and published, never a grade or a limit.**

## 2. What W2a–W2c built (merged 2026-12-11 and 12)

In `crates/rezanova-equation/src/core/`:
- **Factoring in one variable over ℤ (W2a):** Zassenhaus below a threshold of modular factors and van Hoeij's recombination above it, with an exact integral LLL and a certified cut.
- **Number fields (W2b):**
  - `algebra/number_field.rs`: K = ℚ[z]/(m), K[y] division, Euclid's gcd, Yun's square-free decomposition, norms.
  - `algebra/number_field_factor.rs::factor_over_k`: factoring in K[y] by Trager's norms or Belabas's relative van Hoeij (the default).
  - `decision/primitive_element.rs`: one field for several algebraic numbers, built as a tower. Each new generator's minimal polynomial is factored over the field so far; a shift θⱼ = θⱼ₋₁ + c·γ is accepted when its characteristic polynomial is square-free and the gcd that recovers γ is linear; every image is checked exactly and by certified disks.
  - `decision/number_field_zeros.rs`: the zeros of a polynomial whose coefficients lie in one field, with an exact count stop.
- **Several variables (W2c):** factoring in ℤ[x₁…xₙ] (Wang's EEZ, Lee's hybrid), wired into CAD's projection, so the projection basis is made of irreducible factors.

## 3. Today's CAD

The decomposition is a port of our earlier TypeScript engine (`core/cad/`):
- **Projection** (`cad/projection.rs`): Lazard's projection, with McCallum, Parusiński and Paunescu's evaluation for nullified fibres (J. Symbolic Comput. 92, 2019). Equational constraints reduce the projection. The basis at each level is square-free and coprime, and since W2c made of irreducible factors.
- **Lifting** (`cad/decompose.rs`): over each cell's sample point α ∈ ℝ^(k−1), the fibres of the level-k basis are merged into one ascending list of roots. Sections take the roots as samples; sectors take a simple rational between them. Every atom of level k gets its sign at the new sample (`signs_at`), and the formula is evaluated with truth propagation when quantifiers allow it.
- **Sample points** are exact values. A coordinate is a rational, or a real algebraic number given by its minimal polynomial over ℚ and an isolating interval (`algebraic/root_of.rs`). Coordinates are not put into a common field.
- **Fibres** (`cad/fiber.rs::fiber_roots`):
  1. Rational coordinates are substituted exactly.
  2. With algebraic coordinates left, the norm N(xₖ) = res_{x₁}(m₁, … res_{x_{k−1}}(m_{k−1}, f)) is formed, with mⱼ the minimal polynomial of αⱼ (or, when it vanishes identically, the norm over the field of f(α, xₖ)'s coefficient values).
  3. N's real roots are isolated (Vincent–Collins–Akritas, checked against a Sturm count, in `algebraic/real_roots.rs`), and the intervals are made pairwise disjoint.
  4. Each root of N is a candidate root of f(α, ·). A sign change of f(α, ·) across the candidate's interval proves it is a root of odd multiplicity. Otherwise the exact sign test below decides f(α, candidate) = 0.
- **Signs** (`cad/sign.rs::sign_at_point`): rational coordinates are substituted, then the value is enclosed by fixed-point interval Horner evaluation at doubling precision. The coordinates are refined by bisection or quadratic interval refinement (`algebraic/refine.rs`). This continues until the enclosure excludes 0, or until it lies below Liouville's lower bound for a nonzero value; the value is then 0 (Waldschmidt, Prop. 3.14). A zero is therefore always decided at the Liouville precision: thousands of bits in these cases.
- **Known zeros are not used.** At a section's sample, the polynomial whose root defines the section is zero by construction, but `signs_at` decides its sign with the full refinement. The same holds for any atom sharing a basis factor with it.
- **The verifier** (`cad/verify.rs`):
  - every answer cell's sample is checked against the original rows exactly;
  - an independent second decomposition in the reversed variable order must agree with the answer (quantifiers lifted in full, every cell, no early truth).

## 4. The profile (measured before this handoff)

Native, our "vectors" profile (optimised with overflow checks, about 3–4 times slower than release).

**Where Gröbner bases and CAD cost work in the recorded runs:**
- Gröbner bases took at most 2,275 work units in any of the 23,018 recorded runs or 278 benchmark cases; Katsura-3 solves in 0.16 s.
- CAD (projection, lifting and verification) is about 0.1% of the recorded responses' 9.1·10¹⁰ units.
- **So CAD's problem is the cases that stop, not the recorded total.**

**The owner's stress cases** (eight, now benchmark cases, decision 37), solved for x, y, z with the page's limits:

| Case | Rows | Time | Work | Outcome | Fibres over algebraic samples | Zero signs | Nonzero signs | Verifier |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | xy + yz + zx = 1, x² + y² + z² < 4, z ≤ (x² − y²)/(x + 2) ∨ y > x² | 21 s | 2.0·10¹⁰ | stopped | 7.7·10⁹ (175 calls) | 10.2·10⁹ (355) | 2.5·10⁹ | — |
| 2 | (x² + y²)² − 4(x² − y²) + z² = 0, x² + y² + z² < 3, z > (x² − y²)/y ∨ x + z ≤ 0 | 35 s | 7.4·10⁹ | solved | 1.3·10⁹ (6,602) | 3.7·10⁹ (2,866) | 1.1·10⁹ | 3.1·10⁹ |
| 3 | xyz + xy + yz + zx = 0, x² + y² + z² < 4, z² ≤ x − y ∨ x² + y² ≥ 1 | 20 s | 2.0·10¹⁰ | stopped | 19.9·10⁹ (34) | 0.07·10⁹ | 0.01·10⁹ | — |
| 4 | z/(x − y) < x/(x + y), x² + y² + z² < 2, z ≥ xy ∨ x² + y² > 1 | 36 s | 2.0·10¹⁰ | stopped | 12.4·10⁹ (1,043) | 6.5·10⁹ (2,093) | 2.6·10⁹ | — |
| 5 | (x² + y² + z² + 3)² − 16(x² + y²) = 0, z > xy, x > 0, y > 0 | 12 s | 1.9·10¹⁰ | solved | 7.9·10⁹ (383) | 10.7·10⁹ (601) | 0.9·10⁹ | 18.6·10⁹ |
| 6 | z³ − 3xz + 2y = 0, x² + y² < 2, z > x ∨ yz < 0 | 43 s | 2.0·10¹⁰ | stopped in the verifier | 18.5·10⁹ (1,198) | 1.1·10⁹ | 0.9·10⁹ | 2.0·10¹⁰ |
| 7 | x² + y² + z² = 2, xy + z = 1, x³ − y + z > 0, z > 0 ∨ x < y | 25 s | 2.0·10¹⁰ | stopped in the verifier | 14.7·10⁹ (367) | 0.8·10⁹ | 4.7·10⁹ | 2.0·10¹⁰ |
| 8 | IMO 2006 P3: ∀a ∀b ∀c: ab(a² − b²) + bc(b² − c²) + ca(c² − a²) ≤ M(a² + b² + c²)² | 10 s | 2.0·10¹⁰ | stopped | 14.7·10⁹ (15) | 0.0·10⁹ | 5.3·10⁹ | — |

How to read the table:
- **The columns overlap:** they are inclusive, so a sign decided inside a fibre counts in both columns.
- **By file:** 72–99% of each stopping case's work is in `algebraic/refine.rs`, `algebraic/real_roots.rs` (on the norms), `algebra/factor.rs` (factoring the norms) and `algebraic/root_of.rs`. The sign code itself takes 0–3%.
- **Projection and fibres over rational samples cost almost nothing.**
- **QEPCAD B (1.74)** decides all eight on the same machine in 0.1–29 s (seven of them in under 8 s), with formulas that agree with our hand-derived answers. Its solution formulas are cross-checks only.

## 5. W2d: the project owner's decisions (2026-12-12)

- **33.** CAD speed comes before F4 (the gates renamed: W2d CAD speed, W2e F4).
- **34.** A review before any code (this handoff).
- **35.** **Fibres over ℚ(α)** are part of W2d. They use W2b's primitive element and factoring over number fields instead of the tensor-product norm.
- **36.** Virtual substitution moves to W3 (real quantifier elimination).
- **37.** The eight cases enter the benchmark.

## 6. The draft design

The design keeps the decomposition itself unchanged: the projection, the cells and their order, and the answer. Only how fibres and signs are computed at sample points changes, plus the verifier's order and a homogeneity front. Each new path is a setting, measured against the old one.

### 6.1 Fibres over ℚ(θ)

For a sample point α with algebraic coordinates α₁ … α_{k−1}:
1. **One field.** Build θ with ℚ(α₁, …, α_{k−1}) = ℚ(θ) by W2b's tower, keeping each αⱼ = Pⱼ(θ) and θ's isolating interval.
   - Built once per cell and extended by one coordinate per level: the child's field is the parent's field with the new coordinate added. The tower already works one generator at a time.
   - A section sample's new coordinate is a root of a factor already known over the parent's field (step 3), so its minimal polynomial over ℚ(θ) is that factor, not a polynomial over ℚ to be factored again.
2. **The fibre polynomial.** f(α, xₖ) becomes g(xₖ) ∈ ℚ(θ)[xₖ] by substitution. Its leading coefficient is decided exactly (zero iff it reduces to 0 in ℚ(θ)); a nullified fibre is detected the same way and goes to the Lazard evaluation as today.
3. **Factors.** The square-free decomposition and factoring of g over ℚ(θ) use `factor_over_k`.
4. **Real roots of each factor h.** Two candidates:
   - **(a) the norm of h only.** N(h) = Res_θ(μ(θ), h) has degree deg h·[ℚ(θ):ℚ] instead of the full tensor norm's ∏ deg mⱼ · deg f. Its real roots are isolated; each is a root of h at α or at a conjugate of α. The roots of h(α, ·) are picked by certified disks around θ's interval, which W2b's `number_field_zeros` already does with an exact count stop: h has exactly the number of roots its count says.
   - **(b) isolation directly in ℚ(θ)[x].** Descartes' rule of signs with interval coefficients from θ's interval, refined until certified (Strzeboński–Tsigaridas, ISSAC 2011 and 2012).

   We propose (a) first, since it reuses W2b's machinery, and (b) only if measured.
5. **No candidate filtering.** Every root found is a root of g with its multiplicity known from the square-free decomposition. Each section records which basis polynomials vanish on it (all those with a factor having that root), for §6.2.

### 6.2 The exact zero test

1. **Known zeros.** At a section's sample, every basis polynomial in the root's section list is zero there by construction. An atom's sign is the product of its basis factors' signs with multiplicities (the basis is coprime and square-free), so any atom with such a factor has sign 0 without computation. Lazard-evaluated sections keep their own list.
2. **Other zero decisions in ℚ(θ).** For a polynomial p of level k at a sample whose coordinates all lie in ℚ(θ), p(α) is an element of ℚ(θ) computed exactly: substitute Pⱼ(θ), reduce modulo θ's minimal polynomial μ. It is 0 iff it reduces to 0. This replaces refinement to Liouville's bound.
3. **Nonzero signs** are decided by interval evaluation as today, but without a Liouville threshold: a value already known to be nonzero is refined until its enclosure excludes 0, which terminates.
4. **Equality of fibre roots** (merging fibres of different basis polynomials) uses the same test: two roots in ℚ(θ)(β), or a common factor found by a gcd over ℚ(θ).

### 6.3 Nonzero signs

Case 8 spends 5.3·10⁹ units on 173 nonzero signs.

Proposed:
- **Each coordinate keeps its tightest interval for the whole run,** not per call. Today refinement is cached per context; it would be cached per cell and its children.
- **Quadratic interval refinement everywhere** (Abbott; already built).
- **A precision schedule that starts from a separation bound** for the value, instead of doubling from 32 bits.
- **The sign of p(α) as an element of ℚ(θ):** its sign can be decided by isolating it as an algebraic number, or by evaluating its polynomial representative at θ's interval, whichever is cheaper.

### 6.4 Verifier orders

Today the independent second decomposition always uses the reversed variable order; in cases 5–7 it costs as much as the whole budget.

Proposed:
1. **Rank the other orders** (never the solver's) by a projection measure computed cheaply: the sum of total degrees of the projection set (Dolzmann–Seidl–Sturm's sotd), or Brown's degree measure.
2. **Try them in that order, each with a share of the remaining budget** (for example half, then a quarter …).
3. **Keep the verifier's independence:** a different order, the full lifting, every cell.
4. **An order that stops is not evidence;** a finished one that disagrees is a failure.

The rule "a heuristic chooses only speed" holds: every order gives the same set when it finishes.

### 6.5 Homogeneity by cases

For a problem whose polynomials are homogeneous in a set of variables S (case 8 is homogeneous of degree 4 in a, b, c), with all atoms homogeneous in S:
- **Pick v ∈ S and split v > 0, v < 0, v = 0.** Under v > 0 (or v < 0), scaling to v = 1 (or v = −1) preserves each atom's sign up to the factor v^d, so the sign is known from d's parity. This removes one variable.
- **v = 0** leaves a homogeneous problem in S ∖ {v}, recursively.
- **Quantified statements** (∀ or ∃ over S): the three cases are combined by "and" for ∀ and "or" for ∃.
- **Regions:** the answer is rebuilt as a cone from the cases' answers.
- **Weighted homogeneity:** the same with weights.

We have not settled when this is complete for non-strict relations and mixed quantifier blocks (§9).

### 6.6 Measurement and acceptance

- **Benchmark:** the eight cases are graded, with QEPCAD B as a cross-check only.
- **`tests/cad_measure.rs`:** each case and every recorded CAD run, old paths against new, in work and time. The owner sets the defaults.
- **Recorded answers:** expected to stay unchanged byte for byte; any change is listed for approval.
- **Mutation tests:**
  - a known zero taken for a nonzero;
  - a field zero test skipped;
  - a fibre root assigned to the wrong factor;
  - the verifier given the solver's own order;
  - a homogeneity case dropped.

## 7. What we already know we will need later (context only)

- **W2e:** multi-modular F4 and the Gröbner walk for systems.
- **W3:**
  - virtual substitution in front of the quantifier-elimination stack;
  - one `RootOf` design;
  - the single-cell core for CAlC-1 and NuCAD.
- **W4:**
  - ANewDsc and ball arithmetic for real root isolation;
  - the decomposition for systems transcendental in the first variable.

## 8. Out of scope for this review

- **Virtual substitution** (W3).
- **F4 and the Gröbner walk** (W2e).
- **Changes to the projection operator** (Lazard's projection stays, with McCallum–Parusiński–Paunescu's evaluation).
- **Single-cell methods, CAlC and NuCAD** (W3).
- **Any outside library or code,** including QEPCAD B's or Mathematica's. Their published descriptions and papers are welcome.
- **Any heuristic that would decide an answer,** and timing limits.

## 9. Questions

Q1. **Fibres over ℚ(θ) (§6.1):**
- Is the design sound as written: one field per cell, extended level by level, the fibre polynomial factored over it, and roots picked by the norm of each factor with certified disks?
- When is the tensor-product norm still cheaper than a primitive element? For example, when the coordinates generate fields of coprime degree, or have low degree.
- Is building ℚ(θ) incrementally per cell (parent's field plus one coordinate) what Collins's original CAD and QEPCAD B do, and what does the literature report about its cost?
- Is Strzeboński–Tsigaridas's isolation in an extension field worth building now, given the norm route?

Q2. **The exact zero test (§6.2):**
- What exactly is "Strzeboński's exact zero test" for CAD signs? Our roadmap cites it from an earlier review without a precise reference. Is it the exact fallback of his validated-numerics CAD (J. Symbolic Comput. 41, 2006), or something else?
- Is field arithmetic in ℚ(θ) the right exact test, or is a cheaper one known: for example, the gcd of p's fibre with the section's factor, or a resultant with μ?
- Are known zeros (§6.2, step 1) complete for the zeros a CAD meets, given Lazard's projection and our coprime irreducible basis? Which zeros can occur that are not known by construction?

Q3. **Nonzero signs (§6.3):**
- Which separation bound should start the precision schedule?
- Is per-cell caching of refined coordinates safe as described?
- Is deciding a sign through the element's representation in ℚ(θ) better than direct interval evaluation in the coordinates?

Q4. **Verifier orders (§6.4):**
- Which cheap order measure ranks orders best for our sizes: sotd, Brown's, or the newer published comparisons (England et al.)?
- Is a geometric budget split sound and reasonable?
- Must the verifier's order differ from the solver's in every variable, or only overall?

Q5. **Homogeneity (§6.5):**
- When are the three cases complete and sound for strict and non-strict relations, for ∀ and ∃ blocks, and for region answers?
- How should a region's answer be rebuilt as a cone in a presentable form?
- Is weighted homogeneity worth building now?
- Please give sources: we found none ourselves.

Q6. **What does QEPCAD B do that makes these eight cases fast** (0.1–29 s against our stops), as far as its papers describe? Partial CAD with trial evaluation (Collins–Hong 1991), McCallum's projection, primitive elements for samples? Which of these does our draft miss?

Q7. **Anything else the profile suggests,** within the rules in §1.

## 10. How to answer

Please answer Q1–Q7 in order. For each point:
- say whether you agree with the draft;
- give a better alternative where you have one;
- give real citations (authors, title, venue, year, and the theorem or algorithm number);
- mark anything you are not sure of.

Pitfalls reported for QEPCAD B, Mathematica, Redlog or Maple's RegularChains are welcome as descriptions only.

## 11. References (none read by us yet; the owner will bring those your answers rest on)

- G. E. Collins, H. Hong, "Partial cylindrical algebraic decomposition for quantifier elimination", J. Symbolic Comput. 12 (1991).
- A. Strzeboński, "Cylindrical algebraic decomposition using validated numerics", J. Symbolic Comput. 41 (2006).
- A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in an extension field", ISSAC 2011; and "Univariate real root isolation in multiple extension fields", ISSAC 2012.
- C. W. Brown, "Improved projection for cylindrical algebraic decomposition", J. Symbolic Comput. 32 (2001).
- A. Dolzmann, A. Seidl, T. Sturm, "Efficient projection orders for CAD", ISSAC 2004.
- M. England, R. Bradford, J. H. Davenport, D. Wilson, "Choosing a variable ordering for truth-table invariant cylindrical algebraic decomposition by incremental triangular decomposition", ICMS 2014; and related work on variable orders.
- J. Abbott, "Quadratic interval refinement for real roots" (ACM Commun. Comput. Algebra, 2014).
- S. McCallum, A. Parusiński, L. Paunescu, "Validity proof of Lazard's method for CAD construction", J. Symbolic Comput. 92 (2019) (used today).
- M. Waldschmidt, *Diophantine Approximation on Linear Algebraic Groups* (Springer, 2000), Prop. 3.14 (used today).
