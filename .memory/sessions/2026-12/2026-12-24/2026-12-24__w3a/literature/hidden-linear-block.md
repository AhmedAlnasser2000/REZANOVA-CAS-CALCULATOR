# Hidden linear equations from a Gröbner basis in a block order

Research note for decision 13 of the W3a design. No repository file was changed.

The setting: rows F in Q[A, X], with letters A = (a, b, …) and unknowns X = (x, y, …). I = ⟨F⟩ is the ideal
of the polynomial equation rows, with the letters treated as variables. "Block order" means
DRL(X) ≫ DRL(A): unknown monomials are compared first, by degree reverse lexicographic order, and the
letters only break ties. This is the engine's `TermOrder::Block(n)` with the n unknowns packed first.

This note builds on the dossier's `literature/hidden-linear.md` ("the earlier note"). That note's
Lemma 2 (x first), Lemma 3 (unknowns first), its §2.3 branch rules and its timing runs are not repeated
here. Only what is new, or what the block order changes, is written out.

## Tags

- **[read: source §]** I read it in a copy I opened.
- **[secondary: citing source]** I read it only as quoted or cited by another source.
- **[checked: script]** I verified it by computation (scripts in `hl-scripts/`, listed in §8), or by a
  proof written out here.
- **[memory]** From memory of a source I could not open. Section numbers need checking.
- **[own proposal]** My suggestion, not taken from a source.

---

## 0. Short answer

1. **Soundness of the elements.** Every element of a basis of I is valid for every value of the
   letters, real or complex, including values where its coefficient g vanishes [checked: §1.1].
2. **Completeness in the block order.** DRL(X) ≫ DRL(A) shows every element that is affine in all
   unknowns jointly with letter coefficients, g(A)·x + Σ cᵢ(A)·yᵢ + h₀(A). That is exactly the class the
   linear-unknowns step can substitute without raising any row's degree [checked: §1.3, proof and
   window test]. The outside review's counterexample is in that class. Degrevlex over all variables
   misses it, because letter monomials then lead [checked: §1.2].
3. **Branches.** Use g ≠ 0 with x = −h/g put into **every** row, g ≠ 0 kept. Use g = 0 with **every
   original row** plus the rows g and h. No solution is lost or added. This is Wu–Ritt's zero
   decomposition step and one Suzuki–Sato step [read: §1.5; checked: §2, five examples].
4. **Do not divide the element by a letter factor.** a(a⁴x − b⁴) is in the ideal, but a⁴x − b⁴ is
   not. Dividing loses a whole family of solutions at a = 0 [checked: E5].
5. **A progress guard is needed in the g = 0 branch.** The branch condition g = 0 must be an input of
   the next basis, and a coefficient g that already lies in the ideal must be skipped. Without both,
   the same choices come back in a cycle. I modelled this on the step as it is now written in the
   working tree, and the cycle appears there [checked: §6, model only; the engine was not run].
6. **Cost.** The block basis always contains the letter relations I ∩ Q[A], which can be large: for
   x² = aⁿ, x³ = bⁿ it holds a³ⁿ − b²ⁿ. FGLM does not apply, since I has positive dimension. A
   Gröbner walk does apply, but published results are mixed. Computing directly in the block order
   (already built) is the simplest route [read, checked: §4].

---

## 1. What a block-order basis says about elements linear in an unknown (question 1)

### 1.1 Validity for all values of the letters

- If p ∈ I, then p = Σ cᵢ fᵢ with cᵢ ∈ Q[A, X]. Putting in any letter values a gives
  p(a, X) = Σ cᵢ(a, X) fᵢ(a, X). So p vanishes at every solution for every a, including values where
  p's coefficients vanish [checked: proof; the earlier note's Proposition 1].
- So for p = g·x + h ∈ I: at every solution, g·x + h = 0. Where g = 0 this says h = 0 there too
  [checked: same].
- An element must be in I **as an ideal of Q[A, X]**. A basis computed with the letters as a
  coefficient field Q(A) gives elements that hold only off a denominator. Kudo–Yokoyama build the
  generic basis over the field of the parameters and name the product Δ of denominators. The
  specialized basis is the basis only where Δ ≠ 0 [read: arXiv 2611.39419, Prop. 2.6 and its proof].
- Comprehensive-system algorithms differ on this. Kapur–Sun–Wang's polynomials lie in the input ideal
  ("faithful"). Those of the Montes–Wibmer Gröbner cover need not [secondary: the earlier note, citing
  Kapur–Yang arXiv 2003.07957 §1]. The block basis of I is faithful by construction.

### 1.2 Why degrevlex hides the review's element

- Rows x² − a⁴, x³ − b⁴. In degrevlex over (x, a, b), in any variable order, total degree decides
  first. So the leading terms are a⁴ and b⁴. They are coprime, so their S-polynomial reduces to 0
  (Buchberger's first criterion). The rows are already the reduced basis, and nothing linear in x
  shows [checked: `t0.py`, `hl_examples.out`, `hl_ideals.out`].
- In the block order the leading terms are x² and x³. The first S-polynomial,
  x·(x² − a⁴) − (x³ − b⁴) = b⁴ − a⁴x, is the hidden element. The reduced block basis is
  {x² − a⁴, a⁴x − b⁴, b⁴x − a⁸, a¹² − b⁸} [checked: same scripts; sympy and Singular agree].
- The mechanism in general: when the letters carry more degree than the unknowns, degrevlex makes
  pure letter monomials lead. The block order forbids that, so a letter monomial can never lead an
  element that contains an unknown [checked: by the definition of the order].

### 1.3 Completeness of the block order for the class the step can use

**Lemma (unknowns first).** Let > be a block order X ≫ A that orders the unknown part by degree first
(DRL(X) ≫ DRL(A) qualifies). Let G be the reduced basis of I, G₀ = G ∩ Q[A], and G₁ the elements of
G of total unknown-degree exactly 1. Then every f ∈ I of total unknown-degree ≤ 1 is
f = Σ_{g∈G₁} c_g(A)·g + Σ_{q∈G₀} (c_q(A) + Σᵢ d_{q,i}(A)·xᵢ)·q.

*Proof [checked].* The leading monomial of an element has the largest unknown-degree that occurs in
it. Divide f by G. Each step uses a divisor whose leading monomial divides the current leading
monomial, so the divisor has unknown-degree ≤ 1. A divisor of unknown-degree 1 then gets a quotient
term free of unknowns. A divisor in G₀ gets a quotient term of unknown-degree ≤ 1. The remainder is 0
because f ∈ I. ∎ The earlier note states the same lemma as its Lemma 3.

Consequences:

- **The coefficient ideal.** For each unknown xᵢ, the letter polynomials g for which some
  g·xᵢ + (affine in the other unknowns) lies in I form the ideal Cᵢ. Cᵢ is generated by the
  xᵢ-coefficients of the elements of G₁ together with G₀. Off V(Cᵢ), xᵢ is an affine function of the
  other unknowns. On V(Cᵢ), no element of this class determines it [checked: from the lemma].
- **The coefficient of the leading unknown is never in I.** If p ∈ G₁ has leading unknown x and
  coefficient g ∈ I, then g ∈ I ∩ Q[A] = ⟨G₀⟩. G₀ is a basis of the elimination ideal [read: BPT
  arXiv 2404.13514, Alg. 4.1 step 2.4 note]. So LT(g) is divisible by some LT(q), q ∈ G₀, and then so
  is LT(p) = LT(g)·x, which a reduced basis forbids [checked: proof]. This holds **only for the
  leading unknown**. The coefficient of another unknown in the same element may lie in I, or in its
  radical.
- **Why this class is the right one for the engine.** The step as designed takes a row g·x + h with g
  in letters only. It declines h of degree ≥ 2 in the other unknowns when x occurs in another row
  (`linear_unknowns.rs`, `choose`) [read: code]. A hidden element never stands alone: the original
  rows still contain x. So the usable hidden elements are exactly the affine ones, and the block order
  shows all of them [checked: from the lemma].
- **Window test of the lemma [checked: `hl_lemma3.py`].** For each example I computed every element of
  I of the form m(A)·{1, x, y} with letter degree ≤ D, as the kernel of the normal-form map. I compared
  its dimension with that of the span of the multiples of G₁ ∪ x·G₀ ∪ G₀:

  | Example | D | Affine elements in I | Spanned by block basis | Spanned by degrevlex basis |
  |---|---|---|---|---|
  | E1 | 4 / 6 / 8 | 1 / 6 / 16 | 1 / 6 / 16 | 0 / 0 / 0 |
  | E3 | 2 / 3 / 4 | 3 / 6 / 10 | 3 / 6 / 10 | 3 / 6 / 10 |
  | E4 | 4 / 6 | 2 / 20 | 2 / 20 | 0 / 0 |
  | E5 | 5 / 6 | 1 / 3 | 1 / 3 | 0 / 0 |

- **What the block order does not promise.**
  - An element g(A, y)·x + h whose coefficient contains another unknown is guaranteed only in an order
    with x first (the earlier note's Lemma 2). The earlier note's random example has none in either
    degree-type basis [secondary: the earlier note, §1.2].
  - An element with a letter coefficient but h of higher degree in y is not guaranteed either. E2's
    b·x + y³ − a·y is an example: x ≫ rest shows it, and the step would decline it anyway [checked: E2].

### 1.4 Specialization: when a block basis stays a basis

- **Kalkbrener's theorem**, in the form Suzuki and Sato used. Let τ be an X-elimination order, G a
  τ-basis of I, and P a point where LC_X(g) ≠ 0 for every g ∈ G \ (G ∩ K[A]). Then eval_P(G) is a
  basis of eval_P(I) [read: BPT arXiv 2404.13514, Thm 3.1, citing Kalkbrener 1997 and Suzuki–Sato 2006;
  the originals were not opened].
- **Refinements.** It suffices to keep one nonzero leading coefficient per minimal leading monomial:
  Kapur–Sun–Wang choose one element per monomial, and Nabeshima allows any element with that monomial
  [read: BPT Thm 3.5]. BPT's iterative algorithm collects, for each minimal monomial t, the ideal
  c_t of all leading coefficients with that monomial. The generic segment is V(g) \ ∪ V(c_t). Then
  it recurses on c_t + g [read: BPT Alg. 4.1, steps 2.6.3–2.6.5]. Termination follows from strictly
  increasing letter ideals and Noetherianity [read: BPT Thm 4.2, proof of (1)].
- **The definition behind all of these.** A comprehensive system is a set of triples (Gᵢ, Nᵢ, Wᵢ).
  For any specialization σ with σ(Nᵢ) = 0 and σ(Wᵢ) ≠ 0, σ(Gᵢ) is a basis. Here Nᵢ is the null
  conditions and Wᵢ the non-null ones (Weispfenning 1992). The order used is the product order
  ≺x,a, which compares the unknown part first [read: Gerdt–Hashemi arXiv 1206.0181, §2, Def. 1 and
  the definition of ≺x,a]. That is our block order.
- **Generic stability.** There is a nonempty Zariski-open set of parameter values where the reduced
  basis specializes, and the leading monomials stay the same [read: Kudo–Yokoyama arXiv 2611.39419,
  Prop. 2.6, citing Kalkbrener Thm 3.1 and Nabeshima 2024].
- **Older work on specialization.** Gianni 1987 (lex bases), Bayer–Galligo–Stillman 1991 ("Gröbner
  bases and extension of scalars") and Fortuna–Gianni–Trager 2001 (degree reduction under
  specialization) are cited as the classical sources [secondary: Wibmer arXiv math/0608019, intro and
  refs. 5, 8; Montes arXiv math/0601674, intro]. I found no paper by "Bayer–Galligo–Mora". The
  specialization paper with Bayer and Galligo that I can find is with Stillman. Please confirm which
  one was meant.

**What this means for the step [checked: from §1.1 and the theorem].**

- Soundness needs **membership only**. A basis that fails to specialize at some letter values can never
  make the step wrong there. It can only miss a simplification that exists at those special values.
- With the element's leading unknown x, g = LC_X(p). The split g ≠ 0 / g = 0 is **one Suzuki–Sato
  branching step**, restricted to the elements we can substitute.

### 1.5 What the branch g = 0 needs

- **Exactly:** V(F) ∩ {g = 0} = V(F ∪ {g}) = V(F ∪ {g, h}), because h = p − g·x and p ∈ I. As ideals,
  I + ⟨g⟩ = I + ⟨g, h⟩ [checked: `hl_ideals.out`, all five examples]. So the branch keeps **every
  original row** and adds g and h. Inequalities and ≠ conditions stay as they were.
- **The same rule in the literature.** Wu–Ritt's well-ordering principle: for a characteristic set CS of
  PS with initial product IP, Zero(PS) = Zero(CS/IP) ∪ ⋃_{p∈CS} Zero(PS ∪ {I_p}). The branch where an
  initial vanishes keeps the whole original set PS [read: Xiao et al. arXiv 2604.14912, Thm 5, eq. (1),
  machine-checked in Lean 4].
- The hierarchical comprehensive triangular decomposition does the same with a letter polynomial B:
  "the solutions satisfying B(U) = 0 are obtained through adding B(U) = 0 to the system" [read: Chen–
  Tang–Xia arXiv 1406.0599, §1].
- Inside the branch, the ideal is now I + ⟨g⟩. New linear elements can appear there, so the block basis
  should be recomputed **with g among its inputs** (§6) [own proposal, following BPT Alg. 4.1 step 2.2,
  which computes the basis of I + a with the new letter ideal a; read].

---

## 2. Forming the branches so that nothing is lost or added (question 2)

Let p = g·x + h ∈ I, with g in letters only and h affine in the other unknowns Y.

### 2.1 The partition and the bijection

- V(I) = (V(I) ∩ {g ≠ 0}) ⊔ V(I + ⟨g, h⟩). The two parts are disjoint by their conditions
  [checked: §1.5].
- On g ≠ 0, the map (a, x, Y) ↦ (a, Y) is a bijection onto
  {(a, Y) : g(a) ≠ 0 and f(a, −h/g, Y) = 0 for every row f}. Its inverse is x = −h/g. The map is
  defined over Q, so real points go to real points [checked: proof; the earlier note §2.3].
- The rows must be **all** rows of F, or of any basis of I. p itself is not a row, so no row may be
  dropped because "p came from it". A substituted row that becomes identically 0 may be dropped: it is
  implied [checked: E4′ below shows what dropping a needed row does].

### 2.2 Saturation I : g^∞ against I + ⟨g⟩

- Over C, V(I : g^∞) is the Zariski closure of V(I) \ V(g) [memory: Cox–Little–O'Shea, *Ideals,
  Varieties, and Algorithms*, Ch. 4 §4]. So V(I) = V(I : g^∞) ∪ V(I + ⟨g⟩). The two may overlap. The
  condition g ≠ 0 in the first branch makes them disjoint, and over R we need nothing about closures.
- **Ideal form (splitting).** I = (I : g^s) ∩ (I + ⟨g^s⟩), where s is the exponent at which
  I : g^s = I : g^∞ [memory: Gianni–Trager–Zacharias 1988, the splitting step of their primary
  decomposition; checked: `hl_ideals.out`, all five examples].
  - In E1, E3, E4 and E4′, s = 0: g is not a zero divisor, and the g = 0 points lie in the closure of
    the rest.
  - In E5, s = 1: the line {a = 0, x = 0, b free} is a component of its own inside g = 0.
- **The substituted rows need g ≠ 0.** Let J be the ideal of the rows g^k·f(x = −h/g). I checked
  whether (I : g^∞) ∩ Q[A, Y] equals J : g^∞, and whether it equals J itself [checked: `hl_ideals.out`]:
  - J : g^∞ is equal in all five examples;
  - J itself is equal in E1, E3 and E4′, but **not** in E4 and E5.

  So without the condition g ≠ 0 (or the saturation), the substituted rows can have extra solutions
  inside g = 0.
- **Rabinowitsch's trick** encodes g ≠ 0 as the equation 1 − t·g = 0 with a new unknown t. Eliminating
  t gives I : g^∞ [memory: Cox–Little–O'Shea Ch. 4 §2 and §4; secondary: the dossier's
  `clutter-review.md`, confirmed there by test]. The engine carries ≠ conditions directly, so it does
  not need the trick. It is useful only as a membership test for g ∈ √I (§3).

### 2.3 Multiplying by powers of g

- Let k = deg_x f, the degree **in the substituted unknown**, not the total degree. Then
  g^k·f(−h/g, Y) is a polynomial.
- For = and ≠, any power works when g ≠ 0.
- For >, ≥, <, ≤, use the even power g^k when k is even and g^(k+1) when k is odd. g^(2m) > 0 when g
  is real and nonzero, so the sign is kept. That is the design's rule [checked: proof].
- **Odd power, wrong answer [checked: `hl_examples.out`, "broken rules"].** Take E3 with x > 0 and
  letters (a, b) = (−2, 1). The inequality x > 0 is of degree 1:
  - with g², a(1 − b·y) > 0 keeps nothing, which is right: E3 with x > 0 has no solution at (−2, 1)
    [corrected after `task3-review.md`, note 2; the note first said it keeps (0.8, −0.6)];
  - with g¹, (1 − b·y) > 0 keeps y = −0.6, so x = −0.8, a point with x < 0.
- The step as built substitutes the rational value −h/g symbolically and leaves the denominators to
  the deciding code (`store.substitute`) [read: code]. That is equivalent provided rational relations
  are decided with their denominators' signs. I did not check that code path.

### 2.4 Rules, and what breaking each one does

Each line below is [checked: `hl_examples.py`, section "broken rules"].

| Rule | Broken how | Example | Effect |
|---|---|---|---|
| Substitute into every row | y² − b⁴ dropped in branch c ≠ 0 | E4′ at (1, 1, 2) | spurious y = ±16, where the original has no solution |
| Keep g ≠ 0 in branch 1 | a = 0 allowed | E3 at (0, 2) | y = 1/2 with x = 0/0; the two true points (±√3/2, 1/2) come only from branch a = 0 |
| Keep the rows in branch g = 0 | only h = 0 kept | E1 at (0, 0) | x free instead of x = 0 |
| Never divide p by a letter factor | a(a⁴x − b⁴) → a⁴x − b⁴ | E5 at (0, 1) | the solution x = 0 is lost (a⁴x − b⁴ ∉ I) |
| Even power for odd inequalities | g¹ used | E3, x > 0, at (−2, 1) | spurious (−0.8, −0.6) |

The value itself may be simplified: x = −h/g = b⁴/a⁴ in E5. The branch condition may be written with
the square-free part of g (a ≠ 0 for a⁵ ≠ 0). But the element p is never replaced by p/(common letter
factor) [checked: E5].

---

## 3. Which element to choose (question 3)

### 3.1 What the literature does

- **Wu–Ritt.** Polynomials are ordered by main variable, then by degree in it. Lower rank comes first,
  so linear polynomials in a variable come before higher-degree ones of the same class [read: arXiv
  2604.14912, Defs. 2 and 5 and Example 1].
- **Regular chains.** In a triangular set, init(p) is the leading coefficient in the main variable. The
  saturated ideal is sat(T) = ⟨T⟩ : h_T^∞, where h_T is the product of the initials. The
  quasi-component is W(T) = V(T) \ V(h_T). A chain is regular when each initial is regular (not a zero
  divisor) modulo the saturated ideal of the chain below it [read: Chen et al. arXiv 1002.4784, §2].
  - Our branch g ≠ 0 is the quasi-component of the one-element chain {g·x + h} over the remaining
    system.
  - Regularity of g is what makes the branch non-empty and keeps it from being degenerate.
- **Comprehensive triangular decompositions** (Chen, Golubitsky, Lemaire, Moreno Maza, Pan, CASC 2007)
  are the triangular analogue of comprehensive systems [secondary: arXiv 1406.0599, §1]. The 2012
  paper of Tang–Xia on their stability was **withdrawn by its authors** "due to a crucial error in a
  proof" [read: arXiv abstract page 1110.6275]. Do not rely on it.
- **Comprehensive systems.** One element per minimal leading monomial (Kapur–Sun–Wang), or any element
  whose leading coefficient stays nonzero (Nabeshima). BPT use all of them together through the ideal
  c_t [read: BPT Thm 3.5, Alg. 4.1].
- **Constant coefficients.** An element x − tail with a constant coefficient is a "z-separating"
  polynomial in Kreuzer–Long–Robbiano's sense [secondary: the earlier note, citing arXiv 2010.08378].
- I found no paper that ranks linear elements by the factor count of their coefficient. The ranking
  below is my proposal.

### 3.2 Proposed ranking [own proposal]

1. **Candidates.** Pairs (p, x), where p ∈ G has total unknown-degree 1 and x occurs in p. The
   coefficient g of x must be letters only, and must **not** reduce to 0 modulo the basis (g ∉ I).
   Optionally skip g ∈ √(I) by the Rabinowitsch test 1 ∈ I + ⟨1 − t·g⟩: its branch g ≠ 0 is empty.
2. **Constant g first.** There is only one branch.
3. **Then the square-free part of g:** fewest distinct irreducible factors, then lowest degree, then
   fewest terms. The engine's present rank uses degree and terms of g itself, which mostly agrees.
   - In E4 both pick g = 2b⁴, whose condition is b ≠ 0, over 2(a² − c²)(a² + c²) with three factors.
4. **Tie-break.** Prefer an element whose branch g = 0 is empty (1 ∈ I + ⟨g⟩), if a basis check is
   affordable. Then fewer terms in h. Then the engine's later-unknown rule.
5. **Several elements for one unknown.** The g = 0 branch of the first one finds the next one by
   itself, because the next level's basis contains it. The case chain g₁ ≠ 0; g₁ = 0 ∧ g₂ ≠ 0; …
   ends on V(Cᵢ), where no affine element exists. This is BPT's segment V(g) \ ∪ V(c_t), reached one
   branch at a time [checked: §1.3 and §6 model].

---

## 4. Cost (question 4)

- **The block basis contains the letter relations.** G ∩ Q[A] generates I ∩ Q[A], the closure of the
  letter values that have solutions. It can be large [checked: `hl_timing.out`]:
  - for x² − aⁿ, x³ − bⁿ the block basis has maximum degree 3n (the element a³ⁿ − b²ⁿ), while the
    degrevlex basis is the rows (degree n);
  - for E4 with exponent n: degree 2n against n.

  All runs in that file took under 1 ms. These systems are small.
- **Harder systems.** The earlier note's runs, with random rows quadratic in x₁, show the block order
  about 3 times slower than degrevlex at (3 unknowns, 3 letters, degree 3), with 2 of 6 runs over
  10 s. Lex timed out in all 6 [secondary: the earlier note §3.3, its own Singular runs]. The engine
  now caps this basis at 200 million units of work (`HIDDEN_CAP`) and goes on without it past the cap
  [read: code, uncommitted].
- **Converting instead of recomputing.**
  - FGLM needs a zero-dimensional ideal. I in Q[A, X] has positive dimension (the letters are free), so
    FGLM does not apply. Over Q(A) it would apply, but the result would not be faithful (§1.1).
  - The Gröbner walk works for ideals of any dimension and any orders. In the OSCAR implementation's
    benchmarks the results are mixed: the walk beats the direct basis on some examples and loses on
    others, including elimination orders for implicitization [read: Ferry–Nowell arXiv 2503.09254,
    §§4–5, Table 2]. The generic walk exists for any ideal [read: title and abstract only, arXiv
    math/0501345].
  - Traverso's Hilbert-driven conversion needs homogeneous input [memory].
- **Recommendation for the engine [own proposal].**
  - Compute the block basis directly with the modular signature basis and the cover certificate in
    `TermOrder::Block(n)`. This is already built (`cover.rs::certified_basis_in`, decisions 89 and 95)
    [read: code].
  - A walk gains little here: the degrevlex basis is often just the rows, as in E1, E4 and E5.
  - Where the cap is hit, the earlier note's fallback still applies: normal-form linear algebra in a
    degree window on a cheaper certified degrevlex basis. In E1 the window must reach degree 5
    [checked: the DRL normal form of a⁴x − b⁴ is 0, `hl_examples.out`].

---

## 5. Worked examples (question 5)

Each example was checked in sympy 1.14 and cross-checked in Singular.

- In every example, the elements used reduce to 0 modulo the degrevlex basis and have explicit
  cofactors from Singular's `lift`. I expanded and checked each cofactor identity.
- At every sample point, the real solutions of the original system equal the union of the two
  branches. The sample points include points on g = 0 and on the letter relations, and fourth roots
  where a letter occurs only to the fourth power [checked: `hl_examples.out`, `hl_ideals.out`].

| # | Rows | Degrevlex shows | Block order shows (affine, letter coefficient) | Element used, cofactors | Branch g ≠ 0 | Branch g = 0 | Points agree |
|---|---|---|---|---|---|---|---|
| E1 (outside review) | x² = a⁴, x³ = b⁴ | nothing | a⁴x − b⁴, b⁴x − a⁸; letter relation a¹² − b⁸ | a⁴x − b⁴ = −x·f₁ + f₂ | x = b⁴/a⁴, with b⁸ = a¹² from both rows | rows + a + b⁴: x = 0, b = 0 | 11/11 |
| E2 | x² + y² = a, xy = b | b·x + y³ − a·y (h cubic) | no affine element (x is not affine in y) | b·x + y³ − a·y, shown only | rows of degree 6 in y: the reason the step declines it | rows + b + (y³ − ay): (±√a, 0), (0, ±√a) | 10/10 |
| E3: tangents from P = (a, b) to the unit circle | x² + y² = 1, x² + y² = ax + by | a·x + b·y − 1 (a constant combination) | the same | a·x + b·y − 1 = f₁ − f₂ | x = (1 − by)/a, (a² + b²)y² − 2by + 1 − a² = 0 | rows + a + (by − 1): y = 1/b, x = ±√(1 − 1/b²) | 11/11; with x > 0 also 11/11 |
| E4: the element exists only in the block order | x² = a⁴, y² = b⁴, (x + y)² = c⁴ | nothing (leading terms a⁴, b⁴, c⁴ are coprime) | 2b⁴x + (a⁴ + b⁴ − c⁴)y and 2(a⁴ − c⁴)x + (3a⁴ − b⁴ + c⁴)y; letter relation (a² ± b² ± c²) product | the first = −y·f₁ − (2x + y)·f₂ + y·f₃ | x = −(a⁴ + b⁴ − c⁴)y/(2b⁴) | rows + b + h: y = 0, x = ±a² when c⁴ = a⁴ | 17/17, and 17/17 with g = c⁴ − a⁴ − b⁴ |
| E4′ | x² = a⁴, y² = b⁴, xy = c⁴ | xy − c⁴ (coefficient y, an unknown) | c⁴x − a⁴y, b⁴x − c⁴y | c⁴x − a⁴y = y·f₁ − x·f₃ | x = a⁴y/c⁴ | rows + c + a⁴y | 10/10 |
| E5: a family inside g = 0 | x² = a⁴, a·x³ = a·b⁴ | nothing | a⁵x − ab⁴, ab⁴x − a⁹ | a⁵x − ab⁴ = −ax·f₁ + f₂ | x = b⁴/a⁴ | rows + a: x = 0 for every b | 9/9 |

Notes on the examples:

- **E1.** The answer is: x = a² exactly when b⁴ = a⁶ (b⁸ = a¹² with b⁴, a⁶ ≥ 0). That includes
  a = b = 0, where branch 2 gives x = 0.
- **E2** is answered and proven today (the review evaluation's problem 3), so it never reaches this step.
  - It shows the limit of the class: the only letter-coefficient element is cubic in y.
  - The rows linear in x with coefficient y (an unknown) would branch on an unknown, which the step does
    not do.
- **E3** is the "line through a parameter point". The polar line a·x + b·y = 1 of P is a hidden linear
  equation: neither row is linear in an unknown. Degrevlex finds it too, because it is a constant
  combination of the rows. Real tangent points exist exactly when a² + b² ≥ 1. A plain line through P,
  y − b = m(x − a), is already linear, and today's step takes it.
- **E4** is the system the task asked for: two unknowns, no row linear in any unknown. The affine
  elements appear only in the block order. The window test (§1.3) shows that degrevlex spans none of
  the 2 such elements of letter degree 4, nor the 20 of degree 6.
- **E5.** I : a^∞ ≠ I. The g = 0 branch carries a whole line of solutions (a = 0, x = 0, b free), which
  the formula x = b⁴/a⁴ never sees.

---

## 6. The step as now written in the working tree (read, not run)

`with_hidden_linear` exists in `crates/rezanova-equation/src/core/systems/linear_unknowns.rs`. It is an
uncommitted change that I read on 2026-12-25.

**What agrees with this note [read: code].**

- The basis is computed in `TermOrder::Block(n)` with the unknowns first.
- Its inputs are the equation rows with constant denominators. A subset of the rows is sound: every
  solution satisfies them.
- The hidden rows are appended and the original rows stay.
- In branch g ≠ 0, every other row and condition is substituted and g ≠ 0 is added.
- In branch g = 0, the hidden row is replaced by h = 0, every original row stays, and g = 0 is added.
- Through `choose`, only letter coefficients with h of unknown-degree ≤ 1 are taken. That is exactly the
  class of §1.3, which the block order shows completely.

**Points to check.**

1. **Progress in the branch g = 0 [checked: `hl_recursion.out`, `hl_trace.out`, a model of the code's
   logic that ignores the other routes; I could not run the engine].** The next level's basis is built
   from the equation rows only, so the condition g = 0 is not an input.
   - E1, followed down its g = 0 branches: the level-2 basis offers a⁴·x (h = 0, with a⁴ ∈ √I but
     a⁴ ∉ I) at every later level. Its branch a⁴ ≠ 0 is empty, and its branch a⁴ = 0 adds the row 0.
   - E4 (no row linear): the rows return to those of level 0 after four g = 0 branches, and the same
     four choices repeat (period 4).
   - In `solve.rs` the linear-unknowns step runs before the decomposition on every nonlinear system
     with letters. So a sub-problem of the g = 0 branch comes back to this step unless the symmetric
     step takes it first.
   - Only the work budget, or the stack, would end such a cycle. Whether it actually happens depends on
     whether the deciding code answers a sub-problem first. A test with E4 would show it.
2. **Fix [own proposal; checked in the model, `hl_trace_fixed.out`].**
   - Put the problem's letter equations (its `Equal` conditions, among them every earlier g = 0) into
     the basis inputs.
   - Skip a pair (element, unknown) whose g reduces to 0 modulo that basis. This matters for an unknown
     that is not the element's leading one, where reducedness gives no guarantee.

   With both guards, E4 takes three branchings and then stops. The basis is then {x², xy, y², a⁴, b⁴,
   c⁴}, and that case goes to the other routes. Termination in general: each g = 0 branch strictly
   enlarges the ideal of rows and letter equations (g ∉ that ideal), and each g ≠ 0 branch removes an
   unknown.
3. **Optional.** Elements with a letter coefficient but h of higher degree (E2's b·x + y³ − a·y) are
   appended as rows, though `choose` never takes them while x occurs elsewhere. They are sound, but they
   enlarge every substituted row below. Filtering them to unknown-degree 1 in `with_hidden_linear`
   would save work [own proposal].
4. **Display.** The condition is written with g itself (2b⁴ ≠ 0). The square-free part (b ≠ 0) is
   equivalent. That is a matter for the stored-form rules of decision 15 [own proposal].

---

## (a) Recommended rule

Each step is followed by why it is sound.

1. **Inputs.** Take the polynomial equation rows with constant denominators, plus the problem's letter
   equations (the conditions g = 0 of enclosing branches).
   *Why:* every solution satisfies all of these, so their ideal I vanishes on every solution (§1.1).
   Leaving rows out never adds a wrong element. Adding the letter equations is what makes the recursion
   progress (§6).
2. **Basis.** Compute the certified reduced basis G of I in DRL(unknowns) ≫ DRL(letters)
   (`TermOrder::Block(n)`), within the work cap. Past the cap, go on without hidden elements.
   *Why:* the cover certificate proves G is the basis (decisions 86, 89, 95), so each element is in I.
   The block order shows every affine element with letter coefficients, which degrevlex can hide (§1.2,
   §1.3).
3. **Candidates.** Pairs (p, x) with p ∈ G of total unknown-degree 1 and x in p. The coefficient g must
   be letters only and must not reduce to 0 modulo G. Optionally skip g ∈ √I.
   *Why:* p ∈ I holds for every letter value (§1.1). g ∉ I makes the branch g = 0 a strictly larger
   ideal, so the recursion terminates (Noetherian), and g ∉ √I makes the branch g ≠ 0 non-empty (§3.2).
   Unknown-degree 1 means h is affine in the other unknowns, so no row's degree rises (§1.3).
4. **Choice.** Constant g first. Then the fewest distinct factors of g, the lowest degree of its
   square-free part, fewest terms. Then an empty g = 0 branch if cheaply known. Then the engine's
   tie-breaks.
   *Why:* the choice affects only the shape and cost of the answer, never its correctness. Any candidate
   gives an exact partition (§2.1).
5. **Branch g ≠ 0.** Put x = −h/g into **every** row and condition, including rows the element was built
   from. Clear denominators by g^k (k = degree in x), or g^(k+1) for an inequality with odd k. Keep
   g ≠ 0, written with g's square-free part. Rows that become identically 0 may go.
   *Why:* on g ≠ 0, forgetting x is a bijection onto the substituted system, defined over Q (§2.1).
   Even powers of a nonzero real g keep every sign (§2.3). Without g ≠ 0, the substituted rows can have
   extra solutions (E4, E5 in §2.2).
6. **Branch g = 0.** Keep **every original row and condition**. Add g = 0 as a letter equation (it then
   enters the next basis, step 1) and add the row h = 0.
   *Why:* V(I) ∩ {g = 0} = V(I + ⟨g, h⟩) (§1.5). This is Wu–Ritt's decomposition step and one
   Suzuki–Sato step. Dropping rows adds solutions (E1 in §2.4).
7. **Never** replace p by p divided by a common letter factor. The value −h/g may be simplified.
   *Why:* p/(factor) need not be in I, and its g = 0 branch then loses solutions (E5).
8. **Recursion.** Decide each branch as its own problem.
   *Why it ends:* branch g ≠ 0 has one unknown fewer, and branch g = 0 has a strictly larger ideal of
   rows and letter equations (step 3).
9. **Check.** Verify the joined answer against the original rows, as the step already does through the
   decomposition's verifier.
   *Why:* this is independent of all of the above.

## (b) Sources I could not open (for the owner to bring)

arXiv worked, and so did the arXiv listing pages. The export API host (export.arxiv.org) was refused,
and I tried no publisher site after that, following the earlier notes' record. The withdrawn paper
1110.6275 has no PDF, only its abstract page.

- M. Kalkbrener, "On the stability of Gröbner bases under specializations", *J. Symbolic Comput.* 24
  (1997) 51–58. Needed: Thm 3.1 in its original form, used here through BPT's restatement.
- P. Gianni, "Properties of Gröbner bases under specializations", EUROCAL '87, LNCS 378 (1989) 293–297.
- D. Bayer, A. Galligo, M. Stillman, "Gröbner bases and extension of scalars", in *Computational
  Algebraic Geometry and Commutative Algebra* (Cortona 1991), Symposia Math. 34 (1993) 198–215. If
  "Bayer–Galligo–Mora" names a different paper, please bring that one.
- E. Fortuna, P. Gianni, B. Trager, "Degree reduction under specialization", *J. Pure Appl. Algebra*
  164 (2001) 153–163.
- V. Weispfenning, "Comprehensive Gröbner bases", *J. Symbolic Comput.* 14 (1992) 1–29.
- A. Suzuki, Y. Sato, "A simple algorithm to compute comprehensive Gröbner bases using Gröbner bases",
  ISSAC 2006, 326–331.
- D. Kapur, Y. Sun, D. Wang, ISSAC 2010, 29–36, and *J. Symbolic Comput.* 49 (2013) 27–44.
- K. Nabeshima, "Generic Gröbner basis of a parametric ideal and its application to a comprehensive
  Gröbner system", *AAECC* 35 (2024) 55–70.
- A. Montes, M. Wibmer, "Gröbner bases for polynomial systems with parameters", *J. Symbolic Comput.*
  45 (2010) 1391–1425.
- C. Chen, O. Golubitsky, F. Lemaire, M. Moreno Maza, W. Pan, "Comprehensive triangular decomposition",
  CASC 2007, LNCS 4770.
- P. Aubry, D. Lazard, M. Moreno Maza, "On the theories of triangular sets", *J. Symbolic Comput.* 28
  (1999); D. Wang, *Elimination Methods* (Springer 2001); S.-C. Chou, *Mechanical Geometry Theorem
  Proving* (1988): for initials as nondegeneracy conditions.
- P. Gianni, B. Trager, G. Zacharias, "Gröbner bases and primary decomposition of polynomial ideals",
  *J. Symbolic Comput.* 6 (1988) 149–167. Needed: the splitting lemma I = (I : g^s) ∩ (I + ⟨g^s⟩).
- D. Cox, J. Little, D. O'Shea, *Ideals, Varieties, and Algorithms*, 4th ed. Needed: Ch. 3 §1 and
  exercises (elimination orders), Ch. 4 §2 and §4 (Rabinowitsch, saturation, closure), Ch. 6 §3
  (comprehensive systems).
- C. Traverso, "Hilbert functions and the Buchberger algorithm", *J. Symbolic Comput.* 22 (1996).
- S. Collart, M. Kalkbrener, D. Mall, "Converting bases with the Gröbner walk", *J. Symbolic Comput.*
  24 (1997).

---

## 8. Files

Papers, each in its own folder under
`/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/`:

- `hl-2611.39419` (Kudo–Yokoyama)
- `hl-1206.0181` (Gerdt–Hashemi)
- `hl-2604.14912` (Wu–Ritt in Lean 4)
- `hl-2503.09254` (Gröbner walk in OSCAR)
- `hl-math_0501345` (generic walk, abstract only)
- `hl-2305.12451` (real QE with comprehensive systems, scanned only)
- `hl-1110.6275` (withdrawn, abstract page)

I also read copies already present: `cc-dl-2404.13514` (BPT), `cc-dl-1002.4784` (regular chains),
`cc-dl-1406.0599` (hierarchical CTD), `cc-dl-math_0608019` (Wibmer), `cc-dl-math_0601674` (Montes).
Search pages are in `hl-search/`.

Scripts and outputs, in `hl-scripts/` (Python run with the venv and `-I`):

- `hl_lib.py`: block order, bases, substitution, and a 100-digit real solver for zero-dimensional
  fibres.
- `hl_examples.py` → `hl_examples.out`: E1–E5, the bases in three orders, the branch checks at sample
  points, and the broken-rule demonstrations.
- `gen_sing.py` → `hl_ideals.sing` → `hl_ideals.out`: Singular membership, cofactors,
  I + ⟨g⟩ = I + ⟨g, h⟩, splitting, saturation of the substituted rows.
- `hl_lemma3.py` → `hl_lemma3.out`: the window test of the lemma.
- `hl_timing.sing` → `hl_timing.out`: basis sizes and degrees in three orders.
- `hl_recursion.py`, `hl_trace.py`, `hl_trace_fixed.py` → `.out`: the model of the g = 0 recursion,
  without and with the guards.
- `t0.py`, `t1.py`: smoke tests.
