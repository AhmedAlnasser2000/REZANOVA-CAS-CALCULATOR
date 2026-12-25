# Numbered-root conditions: when they are needed, real problems that need them, proofs, display

Researcher's notes, 2026-12-25. Research only: no repository file was changed, and no cargo, npm or writing git command was run.

## Tags

- **[read: source §]**: I read it in the full text (or the source code) named.
- **[secondary: citing source]**: I read it only in another source that cites it. The original was out of reach.
- **[checked: script]**: I checked it myself with exact arithmetic (sympy 1.14, rationals, Sturm counting), sometimes also with 50-digit numerics. Scripts: `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/nr-scripts/`.
- **[memory]**: from my own knowledge, or from the earlier notes of this dossier. Not re-read this session.
- **[own proposal]** / **[own]**: my reasoning or suggestion. No source.

**Access.** arxiv.org worked. raw.githubusercontent.com served the Tarski source (C. W. Brown's system, built on QEPCAD B). The Wolfram documentation came through the Context7 documentation tool. These hosts were refused: usna.edu (QEPCAD B pages), maplesoft.com, citeseerx, pdfs.semanticscholar.org, export.arxiv.org, the GitHub API. The ACM, Springer and ScienceDirect papers were not tried again; the earlier notes record them as refused.

**What was already known (not repeated here).** `literature/solution-formulas.md` (with its correction), `compact-cases.md`, `root-classification.md`, and `review-evaluation.md` (Q6). In short: one letter never needs a numbered root; Example C turned out to need none once root-counting polynomials are candidates; x³ − 3x + a = 0 ∧ x > b needs one in the letter order (a, b) only.

---

## 0. Short answers

1. **When is a numbered root needed?**
   - **Only relative to a fixed set of polynomials.** That is when two cases share the signs of every polynomial that may be used ("not projection-definable").
   - **Absolutely, never.** Every case region is semialgebraic, so it has a sign-only description, as long as new polynomials may be added. Three explicit ways to do it are checked below:
     - Thom's ordering by derivative signs;
     - the Sturm sequence of the boundary polynomial in its own letter;
     - Collins' augmented projection.
   - **What it costs.** The new polynomials must keep their sign on the cells where they are used. Measured on 8 problems, that adds between 0 and 24 new polynomials in the outer letter.
2. **Real problems.** In every letter order, the engine's candidates (Lazard projection factors, root-counting polynomials and their closure) fail on two families:
   - problems whose letters enter only through **one combination** (a + b, x − a, a homogeneous form);
   - problems whose boundary curve has **two branches running off to infinity side by side**, with no candidate between them.
   - Best checked examples:
     - **(x − a)²(x + 2a) = 1 ∧ x > b**, which is x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b;
     - **x³ − 3x + 1 = 0 ∧ a − b < x < a + b** ("roots within distance b of a");
     - (x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b;
     - x³ − 3x + 1 = 0 ∧ (x − a)² < b.
   - **Random screens.** No problem failed in every order in 60 random cubic problems. In 83 random problems where the letters enter nonlinearly, 2 failed in every order.
   - **When an order always works.** If a letter enters every boundary polynomial linearly, the order with that letter last always works (proof in §1.6).
3. **Proof of a numbered-root condition.** In a decomposition that holds the condition's polynomial f, the condition is free:
   - f is delineable over each cell of the outer letters, so "b ⋛ rₖ" has one truth value per cell;
   - that value is read at the cell's sample by counting the roots of f below it.
   - The engine already does this for the numbered-root ends of regions. Pointwise, the Thom and Sturm certificates are exact and were checked.
4. **Display.**
   - QEPCAD B and Tarski write `b > _root_2 b^3 - 3 b + a`; a negative index counts from the top.
   - Mathematica writes Root[f, k] inline.
   - Strzeboński writes R₁(x) = Root_{y,1} f in a "where" list. That is the owner's chosen format.
   - Maple writes RootOf(…, index = real[k]).
   - SymPy has CRootOf only for numeric coefficients.

---

## 1. When does a solution formula need a numbered root?

### 1.1 Terms

- **Projection-definable.** "A system is projection-definable if no two cells that have different truth values share the same sign for any projection factor. In this case, the solution formula can be constructed purely using the signs of the projection factors." [read: Chan et al., arXiv 2410.05471 §4.1, citing Brown 1999] Read "the same sign for any" as "the same signs on all".
- **Extended Tarski formula (QEPCAD B, Tarski).** An atom `var relop _root_k F`: the variable compared with the k-th real root of F in that variable. A negative k counts from the top (`_root_-1` is the largest root). [read: Tarski source, `interpreter/src/formula/formula.h`, class `TExtAtomObj`, its `write` and `detTruth`]
  - If F has fewer than k roots, `detTruth` treats the missing k-th root as +∞ for k > 0, and as −∞ for k < 0. [read: same, `detTruth`]
- **Indexed root expression** root_{p,j}: the j-th real root of p in its last variable, as a function of the others. It is undefined where it does not exist. [read: Nalbach–Kremer, arXiv 2411.03070 Def. 5.1; Promies et al., arXiv 2512.14269 §2, which writes ⊥ and counts distinct roots ascending]
- **Cylindrical algebraic formula (Strzeboński).** Bounds Root_{y,p} f, "the p-th real root of f(a, y)", with "real roots … ordered by the increasing value and counted with multiplicities". The function is defined where f(a, ·) has at least p real roots. [read: Strzeboński, arXiv 1405.4925 §2, (2.1) and Def. 4]
- **Root[f, k] in Mathematica.** "The indexing of roots takes the real roots first, in increasing order." [read: Wolfram Language, `ref/Root`, via Context7]
- **This engine** counts distinct real roots in ascending order (`fiber_roots`: "the distinct real roots of f(α, xₖ), ascending"). It treats an index beyond the count as undefined (`region.rs`, `bound_at`). [read: `crates/rezanova-equation/src/core/cad/fiber.rs`, `region.rs`]
- **So the conventions differ.** Multiplicity counts: Strzeboński yes; Promies–Nalbach and this engine no. Tarski probably no: its `detTruth` takes the numbers of roots below, at and above the point, with at most one at the point [read; my inference]. A missing root: Tarski uses ±∞, Nalbach "undefined". The owner's condition kind must fix both conventions [own proposal; see §4].

### 1.2 Hong 1992

- Hong's simple solution formula construction uses only the projection factors. It treats each factor as a three-valued variable and minimises a three-valued logic function. Unrealised signatures are "don't care". It **assumes** the projection factors separate true from false cells. [secondary: search snippets recorded in `literature/solution-formulas.md` §1 and `compact-cases.md` §1]
- So Hong 1992 has no remedy when the set is not projection-definable. Collins' augmented projection was the earlier guaranteed method. [secondary: same]

### 1.3 Brown 1999 (thesis, ISSAC '99) and Brown 2001

- Brown defines projection-definable (thesis, Definition 3). [secondary: Nalbach–Kremer §5.2; Chan et al. §4.1]
- When a CAD is not projection-definable, his method finds the conflicting pairs and adds derivatives of projection factors until the pairs are separated. [secondary: Chen–Moreno Maza 2014/2016, as quoted in `solution-formulas.md` §2]
- Alternatively, the extended language is used: "we can always construct solution formulas from the elements of the projection factor set if we extend the language to allow indexed roots", and "the extended language never requires adding polynomials to the projection factor set". [secondary: QEPCAD B documentation snippets, in `solution-formulas.md` §2]
- Nalbach–Kremer describe three ways to remove indexed roots: [read: arXiv 2411.03070 §5.2]
  - (i) sign conditions on all derivatives in the main variable, cell by cell;
  - (ii) "the augmented projection of P, that is the closure of the CAD projection and partial derivatives w.r.t. the respective main variable, as described in [Collins 1975, p. 144]. This projection yields a CAD that is projection definable";
  - (iii) Brown's techniques, which add fewer derivatives.
  - They add: "obtaining a small output formula without indexed root expression requires additional computational cost … formulas containing indexed root expressions allow for smaller encodings."
- Brown 2001 (SIMPLECAD) picks a *subset* of the projection factors that still separates the answers. It is the engine's "drop candidates that separate nothing". [secondary: `compact-cases.md` §1] It does not add polynomials.

### 1.4 Strzeboński's cylindrical algebraic formulas

- Every CAD cell has a description by Root_{y,p} f bounds of the polynomials that define the cell. A CAF is a nested disjunction of such cells. [read: arXiv 1405.4925 §2, Def. 4 and Example 5]
- No sign-only conversion is attempted there. Mathematica's CAD output bounds "are always rational functions, quadratic radical expressions, or Root objects". [read: Wolfram tutorial `RealPolynomialSystems`, via Context7]

### 1.5 Is a numbered root ever strictly necessary? No.

**Statement.**
- A set is semialgebraic if it is "a solution set of a quantifier-free real polynomial system". By Tarski's theorem, "solution sets of arbitrary (quantified) real polynomial systems are semialgebraic". [read: Wolfram tutorial `RealPolynomialSystems`, via Context7] The textbook statement is the Tarski–Seidenberg theorem, BPR Thm 2.77 [memory; BPR not opened].
- With rational input the polynomials can be taken over ℚ, because the elimination is algorithmic over ℚ (Collins 1975; Perrucci–Roy's elementary recursive algorithm, which builds on Thom encodings) [read: arXiv 1609.02879 abstract and §1].
- The numbered-root condition is first-order definable: b > r_k(a) ⟺ ∃y₁ < … < y_k < b with f(a, yᵢ) = 0 for all i. Here r_k(a) is the k-th distinct real root of f(a, ·). So its set has a sign-only description over ℚ [own, from the statement above].

**Three explicit constructions, all checked on cubics.**

1. **Thom ordering.**
   - Rule: let ε₁, ε₂ be the signs of Der(P) = (P, P′, …, P^(p−1)) at two numbers, extended by the sign of the leading coefficient. Let q be the largest index where they differ. If ε₁(q) < ε₂(q) and ε₁(q+1) = 1, or ε₁(q) > ε₂(q) and ε₁(q+1) = −1, then the first number is smaller. [read: Perrucci–Roy, arXiv 1609.02879 §2.2, Notation 3, Proposition 4, citing BPR §2.1]
   - Use: b > r_k becomes a Boolean combination of the signs of f, ∂_b f, …, ∂_b^{d−1} f at (a, b), once the Thom code of r_k is known.
   - Check: 1 517 comparisons (on (b − a)²(b + 2a) − 1) and 1 851 (on b³ − 3b + a), including points on the curve, all right. [checked: `certs.py`]
   - Caveat: the code of r_k is fixed only where res_b(f, ∂_b^j f) ≠ 0. For the middle root of b³ − 3b + a it changes at a = 0. [memory: `solution-formulas.md` §3, L1]
2. **Sturm sequence in the letter.**
   - Statement: #(roots of f(a, ·) below b) = V(−∞) − V(b), where V counts the sign changes of the Sturm sequence of f in b, evaluated at the point.
   - The Sturm sequence of b³ − 3b + a in b is (b³ − 3b + a, 3(b − 1)(b + 1), 2b − a, (3/4)(4 − a²)). So b > r₂ is a sign condition on these four polynomials in (a, b).
   - For (b − a)²(b + 2a) − 1 the sequence is (R, −3(a − b)(a + b), −2a³ + 2a²b + 1, 3(4a³ − 1)/(4a⁴)).
   - Check: wrong 0 times (Sturm counts at points that are not roots of f). [checked: `certs.py`]
   - The polynomials are the subresultants of f and ∂_b f, **evaluated at the letter**, not just their leading coefficients. The engine's root-counting candidates are only the leading coefficients, and only for the unknown, not for the letters [own].
3. **Augmented projection.** All derivatives in each level's own variable, closed under projection, give a projection-definable CAD. [secondary: Nalbach–Kremer §5.2, citing Collins 1975 p. 144] Brown adds only the derivatives a conflict needs [secondary].

**Relative necessity.**
- Over a *fixed* polynomial set, a numbered root can be unavoidable. Example: x³ − 3x + a = 0 ∧ x > b in the order (a, b), with the candidates a, a ± 2, b³ − 3b + a and b: 4 conflicting signatures. [checked: `probA.py`]
- A numbered root is the only one of these options that needs no new polynomial and no new cell. [secondary: QEPCAD B snippet "never requires adding polynomials"; checked: §3, by how the condition is proven]

**The cost of the sign-only alternatives** (measured, `fixes.py`). For each problem and order:
- the conflicts that remain with the engine's candidates;
- whether each fix removes them at the sample points;
- how many new polynomials in the outer letter the Lazard projection of the fix's polynomials brings. These are the cuts needed to keep them sign-invariant, the price of the engine's rule 4.

| Problem | Order | Conflicts | Numbered roots | Derivatives: new outer polys | Sturm polys: new outer polys |
|---|---|---|---|---|---|
| x³ − 3x + a = 0 ∧ x > b | (a, b) | 4 | 0 left | 0 left; **0 new** | 0 left; 0 new |
| | (b, a) | 0 | — | — | — |
| (x − a)²(x + 2a) = 1 ∧ x > b | (a, b) | 1 | 0 left | 0 left; **0 new** | 0 left; 0 new |
| | (b, a) | 1 | 0 left | 0 left; 4 new | 0 left; 5 new |
| (x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b | (a, b) | 4 | 0 left | 0 left; 0 new | 0 left; 1 new |
| | (b, a) | 5 | 0 left | 0 left; 18 new | 0 left; 14 new |
| x³ − 3x + 1 = 0 ∧ a − b < x < a + b | (a, b) | 3 | 0 left | 0 left; 6 new | 0 left; 10 new |
| | (b, a) | 9 | 0 left | 0 left; 9 new | 0 left; 15 new |
| x³ − 3x + 1 = 0 ∧ (x − a)² < b | (a, b) | 8 | 0 left | 0 left; 9 new | 0 left; 12 new |
| | (b, a) | 10 | 0 left | 0 left; **24 new** (degrees up to 9) | 0 left; 34 new (degrees up to 21) |
| x³ − 3x + 1 = 0 ∧ a < x < b | both | 3 | 0 left | 0 left; 2 new (a ± 1) | 0 left; 3 new |
| x³ − 3x + 1 = 0 ∧ x > a + b | both | 4–5 | 0 left | 0 left; 2 new | 0 left; 3 new |
| x³ − 3a²x + a³ = 0 ∧ x > b | both | 2 | 0 left | 0 left; 0 new | 0 left; 0 new |

[checked: `fixes.py`, `fixes.out`; "0 left" was measured at 3 000 random rational points]

Reading of the table:
- **Derivatives in the inner letter are always enough at the samples.** Their cost ranges from nothing to 24 new outer polynomials.
- **(x − a)² < b in the order (b, a) is the closest to "only a numbered root works".** A sign formula exists, but it costs 24 new polynomials in b of degree up to 9. That means many more cells and a larger proof.

### 1.6 When signs suffice, and why some problems fail in every order [own, checked on all examples]

**Lemma.** Take an order (u, v), u outer and v inner. Suppose every level-2 candidate has degree ≤ 1 in v. Then no two cells of one stack have the same signs.
- Proof. On a base cell, each leading coefficient keeps its sign, since Lazard's projection keeps it. So each candidate has at most one section, and its sign says on which side of it the point lies. So conflicts can only be between stacks, from polynomials in u alone. ∎
- Consequence. If some letter enters all boundary polynomials linearly, the order with that letter last almost always works. That is why the next order (decision 21) rescues most problems:
  - Gemini's problem 8 in (b, a);
  - x³ − 3x + a = 0 ∧ x > b², ∧ bx > 1, ∧ b < x < b + 1;
  - x³ + ax + b = 0 ∧ x > c and x³ − 3x + a = 0 ∧ b < x < c (with b or a last). [checked: `batch1.out`, `batch2.out`, `batch3.out`]

**Why both orders can fail.** The union of all orders' candidates holds:
- the boundary curves;
- vertical lines through every vertical tangent, crossing and asymptote (from projecting b);
- horizontal lines through every horizontal tangent and crossing (from projecting a).

So two regions with the same signs lie in one "grid rectangle", unless an irreducible factor in one letter (such as b² − 3) has the same sign on separate intervals. Two pieces of the same irreducible curve can share a rectangle in two ways:

1. **One combination.** The answer depends only on t = φ(a, b): a + b, b − a, or b/a for homogeneous problems. The curve is then several parallel lines (or lines through 0), irreducible over ℚ. They have no tangents or crossings that would make cuts.
2. **Branches side by side at infinity.** Beyond the last cut lines, the far rectangle a > A, b > B contains every branch that goes to infinity in that quadrant. If two branches of one factor go there with different slopes, the regions below both and above both have the same signs.
   - Example: (x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b has branches b ≈ a, 2a, 3a.
   - At a = 10, 100 and 1000, the points b = a/2 (3 solutions) and b = 5a/2 (1 solution) have the same signs on all 11 candidates of both orders. So do b = 3a/2 (2 solutions) and b = 7a/2 (none). [checked: `farfield.py`]
   - No constant cut b = s can fix this, because the branches diverge. A separator must itself have a branch between the slopes, such as the derivative factor b − a [own].

---

## 2. Real problems that need it in every letter order

### 2.1 Method [checked: `nrlib.py`]

- **Candidates, per order.**
  - The Lazard projection of the atoms in x: lc, tc, discriminants and resultants, with the equational-constraint reduction. I also add the unreduced projection, a superset, so a conflict found is a conflict for the engine too.
  - The root-counting polynomials psc(S_{d−2}), …, psc(S₁) of each atom of degree ≥ 3 in x.
  - The problem's polynomials in the letters alone.
  - Then the Lazard projection of all of these down through the letters, in that order: the engine's closure.
- **Answer at a rational point.** Which distinct real roots of f satisfy the conditions, computed exactly with Sturm counting and exact interval bisection. Conflicts are counted only on the **number** of solutions, which is coarser than the engine's groups.
- **Certificate.** Two rational points with the same sign on every candidate of **every** order (the union) and a different number of solutions. Then no Boolean combination of signs separates them, in any order. Each count was re-checked with 50-digit numerical roots. [checked: `pairs.py`, `pairs.out`]

### 2.2 Results

| Problem | Conflicts (a, b) | Conflicts (b, a) | Union | Verdict |
|---|---|---|---|---|
| x³ − 3x + a = 0 ∧ x > b (Gemini 8) | 4 | 0 | 0 | (b, a) works (known) |
| **(x − a)²(x + 2a) = 1 ∧ x > b** | 1 | 1 | 1 | **every order fails** |
| **(x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b** | 4 | 5 | 5 | **every order fails** |
| **x³ − 3x + 1 = 0 ∧ a − b < x < a + b** | 3 | 9 | 6 | **every order fails** |
| **x³ − 3x + 1 = 0 ∧ (x − a)² < b** | 8 | 10 | 11 | **every order fails** |
| x³ − 3x + 1 = 0 ∧ a < x < b | 3 | 3 | 3 | every order fails (one-letter roots only) |
| x³ − 3x + 1 = 0 ∧ x > a + b | 5 | 5 | 7 | every order fails (one combination) |
| (x − a)³ − 3(x − a) + 1 = 0 ∧ x > b | 8 | 23 | 23 | every order fails (one combination) |
| x³ − 3a²x + a³ = 0 ∧ x > b | 2 | 2 | 2 | every order fails (homogeneous) |
| x³ − 3x + a² = 0 ∧ x > a − b (random screen) | 3 | 1 | 1 | every order fails |
| x³ − 3x + a² + b² − 3 = 0 ∧ x > b² − a (random screen) | 1 | 4 | 0 | every order fails; the union separates |
| x³ − 3x + a = 0 ∧ x² < b; ∧ bx > 1; ∧ x > b²; x³ − 3x + a² = 0 ∧ x > b; x³ − 3ax + 1 = 0 ∧ x > b; x³ − 3ax + a = 0 ∧ x > b; x⁴ − x² + ax + b = 0 ∧ x > 0 | some | 0 in one order | 0 | one order works |
| x³ + ax + b = 0 ∧ x > 1, ∧ x > a; x³ + ax² + b = 0 ∧ x > 1; x⁴ + ax + b = 0 ∧ x > 0; x³ − ax + a = 0 ∧ x > b; x³ − 3x + ab = 0 ∧ x > a | 0 | 0 | 0 | both work |
| Three letters: x² + ax + b = 0 ∧ x > c; x³ + ax + b = 0 ∧ x > c; x³ + ax² + b = 0 ∧ x > c; x³ − 3x + a = 0 ∧ b < x < c | some orders | — | 0 | 2 to 4 of the 6 orders work |

Sources: [checked: `batch1.out`, `batch2.out`, `batch3.out`, `search2.out`, `pairs.out`; 2 500–5 000 random rational points per problem]

**Random screens.**
- 60 random problems x³ + Ax + B = 0 ∧ x > g, with A, B, g small polynomials in a and b: **none** failed in every order, and none conflicted on the union. [checked: `search1.py`]
- 83 random problems with the letters entering nonlinearly: **2** failed in every order (rows above). [checked: `search2.py`, `search2.out`]
- So the condition is rare on generic problems. It is common on the two structured families of §1.6.

### 2.3 Certificates for the problems that fail in every order

All the pairs below agree in sign on every candidate of both orders. [checked: `pairs.out`, exact, and recounted with 50-digit roots]

1. **(x − a)²(x + 2a) = 1 ∧ x > b**, i.e. x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b.
   - Candidates (a, b): 2a³ − 1, 4a³ − 1, R = b³ − 3a²b + 2a³ − 1, b, a.
   - Candidates (b, a) add: b − 1, b² + b + 1, 4b⁶ − 27, b³ − 2, 4b³ + 1.
   - (a, b) = (1, 2): no solution. At a = 1 the equation is x³ − 3x + 1, with roots −1.879, 0.347, 1.532.
   - (a, b) = (2, 3/2): two solutions (roots −3.972, 1.577, 2.395).
   - All 10 candidates are positive at both points.
2. **x³ − 3x + 1 = 0 ∧ a − b < x < a + b.**
   - (−2, 4): 3 solutions. (−2, 7/3): 1 solution.
   - The 15 candidates include the polynomials q(a ± b) and 8a³ − 6a ± 1, 8b³ − 18b ± 9, 8b³ − 6b ± 1. Here and below, q(t) = t³ − 3t + 1.
3. **(x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b.**
   - (2, 4): 2 solutions. (2, 6): none. Also the far-field pairs of §1.6.
4. **x³ − 3x + 1 = 0 ∧ (x − a)² < b.**
   - (0, 1): 1 solution. (0, 4): 3 solutions. Both lie on the line a = 0, which is a candidate's zero, with the same signature.
5. **x³ − 3x + a² = 0 ∧ x > a − b.**
   - (−1/2, −7/3): no solution. (−4/3, −2): two.
6. **One combination.**
   - x³ − 3x + 1 = 0 ∧ x > a + b: (0, 2) none, (0, 1/3) two.
   - x³ − 3a²x + a³ = 0 ∧ x > b: (1, 2) none, (1, 1/3) two.
7. **x³ − 3x + 1 = 0 ∧ a < x < b.** (0, 2): two. (0, 1/3): none.
   - The conflict lies in the letters' own cubics q(a), q(b), so the numbered roots are constants.
   - Today's bounds may already answer it: a bound that is a constant algebraic number has a condition form in `cases.rs` (`bound_expr`). It must be run to know.

### 2.4 The cases of problem 1, both ways [checked: `problem1.py`, `problem1_forms.py`]

Notation:
- D = 4a³ − 1 (the discriminant of f in x is 27D);
- R = (b − a)²(b + 2a) − 1;
- r₁ < r₂ < r₃ are the distinct real roots of R in b.

R(a, b) is f(a, x) with x renamed b, so rₖ is exactly the k-th solution x. "b < r₂" reads "b is below the second solution".

**With numbered roots** (5 620 exact points, 0 wrong, including 298 points on R = 0 from the rational parametrisation t = b − a, a = (1 − t³)/(3t²)):

| Case | Solutions |
|---|---|
| D > 0, b < r₁ | 3 (x = r₁, r₂, r₃) |
| D > 0, r₁ ≤ b < r₂ | 2 |
| D > 0, r₂ ≤ b < r₃ | 1 |
| D = 0 (a = 4^(−1/3)), b < −a | 2 (x = −a, 2a) |
| D = 0, −a ≤ b < 2a | 1 (x = 2a) |
| D < 0, b < r₁ | 1 |
| b ≥ the largest real root of R in b (every a) | none |

- The last row is one case for all a, because "the largest root" exists for every a. With "r₃" it would need one case per sign of D. [checked: `farfield.py`, 3 198 points, 0 wrong]
- The D = 0 rows come from algebra, not from sampling: there f = (x + a)²(x − 2a), because 4a³ = 1 [own; consistent with the sampled rows on both sides].

**With signs only**, using the two factors b − a and b + a of ∂R/∂b = 3(b² − a²). Their projection adds no new outer polynomial, because R(a, a) = −1 and R(a, −a) = 4a³ − 1. Again 5 620 points, 0 wrong:

| Solutions | Condition |
|---|---|
| 3 | D > 0 ∧ R < 0 ∧ b < −a |
| 2 | (D > 0 ∧ R > 0 ∧ b < a) ∨ (D > 0 ∧ R = 0 ∧ b < −a) ∨ (D = 0 ∧ b < −a) |
| 1 | (R < 0 ∧ (D < 0 ∨ b ≥ −a)) ∨ (R = 0 ∧ D ≥ 0 ∧ −a ≤ b < a) |
| 0 | R ≥ 0 ∧ (D < 0 ∨ b > a) |

The sign table uses only the four polynomials D, R, b − a and b + a, and it is unambiguous. D = 0 is irrational (a = 4^(−1/3)), so no sample lies on it. Its rows rest on f = (x + a)²(x − 2a) there, which I checked by hand against both tables [own]. This is a fair test for the owner: the numbered-root form is shorter to read, but the sign form needs no new condition kind [own].

---

## 3. How a numbered-root condition is proven true on a region

1. **Inside the checker's decomposition: the cheapest, and it costs nothing extra** [own, from the engine's code].
   - The condition's polynomial f(a, b) is a projection factor by construction (or is taken "beside").
   - Over every cell of the outer letters, Lazard's projection makes f delineable: the number of distinct real roots is constant, and the roots are continuous and never cross. [read: `projection.rs` module comment, citing McCallum–Parusiński–Paunescu, J. Symbolic Comput. 92 (2019)]
   - So "b ⋛ rₖ" has one truth value on each cell. It is read at the cell's sample by counting the roots of f(α, ·) below the sample's b.
   - The checker already does exactly this for a region's numbered-root end (`region.rs`, `bound_at`: `fiber_roots_in`, then `roots[index − 1]`). [read]
   - No new polynomial, no new cell, no interval arithmetic.
   - What must hold:
     - (i) The index counts f's own distinct roots, not all the sections of the stack.
     - (ii) f's leading coefficient in b is non-zero on the base cell, and f is not nullified there. Otherwise a root escapes to infinity and the index shifts. Lazard's lc is in the projection, so the cell tells.
     - (iii) The case's other conditions guarantee that f has at least k roots on the whole case, or the "missing root" convention is fixed (§1.1).
2. **A region certificate without the full decomposition.**
   - (a) Delineability of f over the region C: the signs of lc_b f and of the first non-vanishing principal subresultant coefficient of (f, ∂_b f) are constant on C. This is the root-counting machinery of `root-classification.md`.
   - (b) One sample point, then the same count as in item 1.
   - This is the decomposition's argument, limited to one region [own].
3. **At a point: three exact certificates, all checked.**
   - Plain root isolation of f(α, ·) at a rational α, then comparison with b. One univariate Sturm or Descartes isolation; the cheapest at a point.
   - Sturm sign changes in the letter: V(−∞) − V(b) ≥ k. [checked: `certs.py`]
   - Thom ordering: sign(Der f)(b) compared with the Thom code of rₖ. [read: Perrucci–Roy Prop. 4; checked: `certs.py`]
   - The parametric version uses Hermite matrices and Tarski queries; it is costly. [read: Perrucci–Roy §2.3, §3.1]
4. **For a planted wrong bound.** If the index is off by one, the count at the sample of some cell disagrees. This is the same test as for wrong region ends. The design's §6 already plans it [memory: w3a-spec §6, decision 12].

---

## 4. How other systems display such conditions

| System | Form | Index convention | Source |
|---|---|---|---|
| QEPCAD B / Tarski (Brown) | `b > _root_2 b^3 - 3 b + a` | from 1, ascending; −1 = largest; a missing root counts as ±∞ | [read: Tarski `formula.h` `TExtAtomObj::write`, `detTruth`]; QEPCAD's own pages [secondary] |
| Maple QuantifierElimination (Tonks) | extended Tarski formulas as output | — | [read: Davenport–Tonks–Uncu, arXiv 2302.06814 §IV.A] |
| Maple RegularChains | `RootOf(_Z^3-3*_Z+a, index = real[2])` | real roots ascending | [memory] |
| Mathematica Reduce / CylindricalDecomposition | inline `Root[a - 3 #1 + #1^3 &, 2]` as a cell bound | "real roots first, in increasing order" | [read: Wolfram `ref/Root`, `RealPolynomialSystems`, via Context7]; exact Reduce output for this problem [memory] |
| Strzeboński's papers | R₁(x) < y < R₂(x) "where R₁(x) = Root_{y,1}(x² + y² − 1) = −√(1 − x²)" | with multiplicity | [read: arXiv 1405.4925 Example 5; extracted text is garbled] |
| SMT-RAT / CAlC, NLSAT (levelwise) | root_{p,j}, root_{xᵢ}[p, j], ⊥ when missing | distinct, ascending | [read: arXiv 2411.03070 Def. 5.1; 2512.14269 §2] |
| SymPy | `CRootOf(x**3 - 3*x + 1, 1)`, also inside `reduce_inequalities` output | from 0; numeric coefficients only (a letter raises "only univariate polynomials are allowed") | [checked] |
| Redlog | Tarski formulas only (virtual substitution) | — | [memory] |

**For readability, my suggestions** [own proposal]:
- The owner's form ("If b > r₂:" with "r₂: the 2nd real root of … = 0 in b" listed under the answer) is Strzeboński's "where" style. It reads better than an inline Root[…] or `_root_2`.
- Say "in b", "counted from the smallest, without repeats", and where it exists ("4a³ > 1").
- Prefer "the largest real root" where that is meant. It stays the same root when lower roots appear or vanish, so it saves cases (§2.4, last row). Tarski's negative index is the precedent.
- When the polynomial is R(a, b) = f(a, b) (the problem's own equation with x renamed), say so: "r₂ is the second solution". The reader then sees why it is a boundary.
- When the polynomial has no other letter, the root is a constant. Show its decimal value too (r₂ ≈ 0.347).
- When the polynomial is q(ℓ) for a linear ℓ (a + b), a + b > ρ₂ with ρ₂ a root of t³ − 3t + 1 reads better than a root in b.

---

## (a) The best real problems for the numbered-root condition, each checked

Each is two letters, a cubic in one unknown, and fails in **both** letter orders with the engine's candidates. Each has a pair of rational points that agree in sign on every candidate of every order and have different numbers of solutions.

1. **x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b**, i.e. (x − a)²(x + 2a) = 1 ∧ x > b.
   - The smallest problem with a genuinely two-letter root. At a = 1 it becomes x³ − 3x + 1.
   - Pair (1, 2): none, against (2, 3/2): two.
   - Full case table in §2.4, checked at 5 620 points. "No solution ⟺ b ≥ the largest root" makes one case for all a.
   - Recommended as the main test.
2. **x³ − 3x + 1 = 0 ∧ a − b < x < a + b** ("how many roots lie within distance b of a").
   - Natural wording. Pair (−2, 4): 3 solutions, against (−2, 7/3): 1.
3. **(x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b.**
   - Shows the "branches side by side" mechanism. Far-field pairs at a = 10, 100, 1000.
   - Derivatives would cost 18 new outer polynomials in (b, a), and none in (a, b).
4. **x³ − 3x + 1 = 0 ∧ (x − a)² < b.**
   - Where a sign-only answer is most expensive: 24 new polynomials in b, up to degree 9, in (b, a). Pair (0, 1) against (0, 4).
5. **Secondary.**
   - x³ − 3x + 1 = 0 ∧ a < x < b (one-letter constant roots; may already be answered today).
   - x³ − 3x + a² = 0 ∧ x > a − b (from the random screen).
   - The one-combination problems x³ − 3x + 1 = 0 ∧ x > a + b and x³ − 3a²x + a³ = 0 ∧ x > b.
6. **Caveat.** These verdicts come from my model of the engine's candidate set (§2.1), not from running the engine. The engine also groups cells by value formulas, which can only add conflicts. Before building, run problems 1–4 through the solver to confirm that every order refuses today.

## (b) Is the condition ever strictly necessary?

- **No, as a matter of what can be written.**
  - Every case region is semialgebraic, so it has a description by signs of polynomials over ℚ. [read: Wolfram `RealPolynomialSystems` (definition and Tarski's theorem); memory: BPR Thm 2.77]
  - Explicit forms: Thom's ordering (Perrucci–Roy, arXiv 1609.02879, Prop. 4), the Sturm sequence of the boundary polynomial in its own letter, and Collins' augmented projection (Nalbach–Kremer, arXiv 2411.03070 §5.2). All checked on the cubics here.
- **Yes, relative to the engine's fixed candidates.** Problems 1–5 above have no sign formula in the projection factors and root-counting polynomials, in any letter order [checked].
- **Why it is still the cheapest choice.** It is the only remedy that needs no new polynomial and no new cell. Its proof is the count the checker already does for region ends. [secondary: QEPCAD B "never requires adding polynomials"; read: `region.rs`]
- **The trade-off, measured.** Derivatives in the inner letter also always worked at the samples, at a cost of 0 to 24 new outer polynomials (§1.5 table).

## (c) Sources I could not open (for the owner to bring)

1. C. W. Brown, *Solution formula construction for truth invariant CADs*, PhD thesis, University of Delaware, 1999: Definition 3, chapter 4 (derivatives), §5.2–5.3.
2. C. W. Brown, "Guaranteed solution formula construction", ISSAC '99, doi:10.1145/309831.309890.
3. C. W. Brown, "Simple CAD construction and its applications", J. Symbolic Comput. 31 (2001) 521–547.
4. H. Hong, "Simple solution formula construction in CAD based quantifier elimination", ISSAC '92, doi:10.1145/143242.143306.
5. G. E. Collins, "Quantifier elimination for real closed fields by CAD", LNCS 33 (1975), p. 144 (augmented projection).
6. M. Coste, M.-F. Roy, "Thom's lemma, the coding of real algebraic numbers …", J. Symbolic Comput. 5 (1988) 121–129.
7. S. Basu, R. Pollack, M.-F. Roy, *Algorithms in Real Algebraic Geometry*: §2.1 (Thom encodings and their ordering), Thm 2.77 (Tarski–Seidenberg), §9 (Sturm–Habicht and Cauchy index).
8. QEPCAD B online documentation on usna.edu (refused): the "extended language" and "solution formula construction" pages, and the exact `_root_` syntax in QEPCAD's own output.
9. C. Chen, M. Moreno Maza, ISSAC '14 and J. Symbolic Comput. 75 (2016) (conflicting pairs, Algorithm 6); CASC 2015 (simplifying CAFs).
10. A. Strzeboński, "Computation with semialgebraic sets represented by cylindrical algebraic formulas", ISSAC 2010.
11. Maple help pages for RegularChains `RootOf(…, index = real[k])` and for QuantifierElimination output (maplesoft.com refused).
12. The full Mathematica `Reduce` page with a worked parametric example. Context7 gave only excerpts.

## Files

- **Scripts** (in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/nr-scripts/`):
  - `nrlib.py`: candidates per order, exact answers, conflicts;
  - `probA.py`: Gemini 8;
  - `batch1.py`, `batch2.py`, `batch3.py`: hand-picked problems;
  - `search1.py`, `search2.py`: random screens;
  - `fixes.py`: numbered roots, derivatives and Sturm polynomials, with their cost;
  - `pairs.py`, `hits.py`: certificates;
  - `problem1.py`, `problem1_forms.py`: the case table of problem 1, both forms;
  - `certs.py`: Thom and Sturm checks;
  - `farfield.py`: far-field pairs and the largest-root case.
  - Outputs are the matching `.out` files.
- **Downloads** (data only, never run):
  - `nr-2410.05471/` (Chan et al.);
  - `nr-tarski-src/` (Tarski `formula.h`, `formula.cpp`, README);
  - `nr-qepcad-src/` (README of a QEPCAD B mirror);
  - `nr-search/` (arXiv search pages).
