# Letters, quantifiers and proofs: the plan for the next stage of our equation solver

Date: 2026-12-24. For an outside reviewer. This is the first handoff about this stage, and it covers all of it. Each of the later parts gets its own, more detailed handoff before it is built.

**You do not have our code, and you do not need it.** Everything relevant is described here. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works.

**Nothing in §4 is built.** §3 was measured on the real solver.

**What we ask for, most important first:**
1. a way in which one of the methods of §4 could give a wrong or incomplete answer, with a small example;
2. a simpler or cheaper method that is just as exact;
3. whether the four parts are cut and ordered well: does an early part need something that is planned later?
4. answers to the questions in §5.

## 1. Background

REZANOVA solves equations, inequalities and systems exactly, over ℝ or ℂ, in the user's browser. The engine is our own Rust code, compiled to WebAssembly.

**The rules it is built by:**
- **Exact only.** Exact arithmetic, or intervals with proven bounds, decide everything. No sampling, guess or probability decides an answer. A heuristic may choose the faster of two exact methods, never the result.
- **All or nothing.** The solver answers completely, or it refuses and says why. It never shows part of an answer.
- **Our own code.** No outside mathematics libraries.
- **A work limit, not a time limit.** A run may use 20 billion units, roughly one unit for each operation on a machine word. The count is the same on every computer. That is about two minutes on our test computer, compiled for it directly; the browser is slower.
- **Unproven conjectures are never assumed,** Schanuel's among them.

A separate step, the **checker**, checks each answer. An answer is verified exactly (proven, and nothing missing), tested but not proven, not checked, or failed.

**Letters** are the names in a problem that are not solved for: a, b, c in ax² + bx + c = 0. The answer is a list of cases with conditions on the letters.

## 2. What the solver has today

- **Polynomials in one or several variables:** factoring over ℚ and over number fields, resultants, subresultants, real root isolation.
- **Cylindrical algebraic decomposition (CAD)** with Lazard's projection (McCallum, Parusiński, Paunescu 2019). One equation at the top level reduces the projection. When that equation vanishes on a whole cell, the full projection is used instead. Truth is propagated early, and samples are exact algebraic numbers.
- **Quantifiers (∀, ∃) over polynomials,** by that CAD. The answer is written as a region in the free names, with roots of polynomials as bounds when needed.
- **Polynomial systems without letters:** Gröbner bases modulo primes with a proof over ℚ, the rational univariate representation, a split of systems with infinitely many solutions, one step of Kapur, Sun and Wang's comprehensive Gröbner systems.
- **One unknown with letters:** polynomials of any degree, or one single root, exponential, logarithm, sine, cosine or absolute value, with everything else a polynomial in the letters.
- **The checker's proof for regions and cases:** the original rows are decomposed again, together with the polynomials that occur in the answer. Each cell then needs one exact test.

## 3. What we measured

204 problems of the kind that people type, read and answered exactly as on the page:

| Group | Problems | Answered |
|---|---|---|
| Systems with letters | 32 | 5 |
| Roots, logarithms, absolute values, sines, with letters | 37 | 7 |
| Constants such as π beside letters | 16 | 1 |
| One unknown, degree 3 and more, with letters | 24 | 19 |
| Quantifiers over polynomials, everyday ones | 34 | 24 |
| Quantifiers, hard ones, several from the literature | 37 | 36 |
| Systems and regions without letters | 24 | 20 |

**Refused today:**
- x + y = s with xy = p; x² + y² = r² with y = mx + c; v = u + gt with s = ut + gt²/2;
- A = πr² for r; F = kqQ/(4πεr²) for r; √2·x = a;
- √(x + a) = x; |x − a| + |x − b| = c; ln(x − a) + ln(x + a) = ln b; A = P(1 + r)ᵗ for t; a·sin x + b·cos x = c;
- x³ + bx + a = 0, although x³ + ax + b = 0 is answered. The letters are ordered by the alphabet, and a condition on the letters cannot be written when its bound is a root of degree 3 or more;
- quantified rows with ⇒, |x|, √x, or a fraction.

**Two experiments, without new code:**

1. *The systems with letters, with the row x² + y² ≥ 0 added.* That sends them to the CAD, with the letters as the outer variables. 20 of 25 were answered, most within two seconds. x + y + z = a, xy + yz + zx = b, xyz = c ran into the work limit.
2. *Roots, absolute values and constants rewritten by hand:* t² = x + a with t ≥ 0 in place of √(x + a), and a letter p with 3 < p < 4 in place of π. All 26 rewritten problems were answered.

**Answers have more cases than they need,** for two reasons:
- *The conditions follow the order of the letters.* For x + y = s, xy = p, experiment 1 gives eight cases, because the sign of p is split first. Two are enough: s² ≥ 4p, and otherwise no solution. For ∀x: x⁴ + px² + qx + r ≥ 0 we print eight rows with numbered roots of the discriminant. Hong's method (1992) gives five sign conditions.
- *A value is written with a denominator that can vanish.* For (y + 1)x = s, (x + 1)y = s, we print five cases. Two are enough: x = y = (−1 ± √(4s + 1))/2 for s ≥ −1/4, and otherwise no solution. We write y as s/(x + 1), so s = 0 becomes a case of its own.

**Slow ones** (seconds): ∃x∃t∃u: t² = (x − a)² ∧ u² = (x − b)² ∧ t ≥ 0 ∧ u ≥ 0 ∧ t + u ≤ c (126); ∃x∃y∃z: x² + y² + z² = 1 ∧ x³ + y³ + z³ = a (54); ∃x∃y: x + y = a ∧ xy = b ∧ x² + y² = c (34); ∃x∃y∃z with six linear inequalities in x, y, z, a, b, c (29). And two ran into the work limit: ∃x∃y∃z: x + y + z = 0 ∧ x² + y² + z² = 1 ∧ xyz = a, and the triangle problem T4 of §7.

## 4. The plan

The owner decided the four parts and their order: the letters come first, because most refused problems are there.

### 4.1 Part A: systems with letters, constants, names of letters

**A1. Linear unknowns first.** An equation g·x + h = 0, with g and h free of the unknown x, is replaced by two branches that together say the same:
- g ≠ 0, and x = −h/g in every other row. A row of degree k in x is multiplied by g^k, or by g^(k+1) when k is odd and the row is an inequality, so no inequality turns around;
- g = 0 and h = 0, and x stays in the other rows.

g and h may hold letters and other unknowns. An unknown whose coefficient g is a nonzero number is taken first, then one whose g holds only letters, then the others.

*Hidden linear equations.* In the example above, the difference of the two rows is x − y = 0. A Gröbner basis over ℚ with the letters as ordinary variables finds such equations. Its elements are combinations of the rows, so they hold for every value of the letters and may be added without a condition.

*Uniting the branches.* When g holds only letters, the two branches are different cases. When g holds other unknowns, both branches can contribute solutions for the same letters. Their answers must then be put on one common division of the letters.

**A2. The rest by CAD,** letters outside, unknowns inside, as in experiment 1.

**A3. Few conditions, as signs of polynomials.** We want "4a³ + 27b² < 0" in place of "a < 0 and −2√(−3a³)/9 < b < 2√(−3a³)/9". The plan follows Hong (1992) and Brown's thesis (1999), with one change. They separate true cells from false ones. We separate as many groups of cells as there are different answers.
1. The cells of the letters are grouped by their answer, that is, by the same list of values.
2. For each group we look for sign conditions that hold on its cells and fail on all others. Few of them are chosen by a covering problem, for one cell at a time (Brown, §5.2). Conditions that the whole group shares are written once (§5.3). One group may be written as "otherwise".
3. The candidates come in this order:
   - factors of the border polynomial (Yang and Xia 2005), which do not depend on the order of the letters;
   - the factors of their "discrimination polynomial", whose signs give the number of real solutions;
   - the other projection polynomials;
   - derivatives, but only of polynomials whose signs fail to separate two cells, and one at a time (Brown, chapter 4);
   - a numbered root as a bound (Brown, chapter 7), which always works.
4. Where a sign is constant on every cell, one exact evaluation for each cell proves the choice (but see question 7). Which conditions are chosen is a matter of length, never of correctness.

**A4. Values that hold on more of the letters.**
- On a boundary: for x³ + ax + b = 0 with 4a³ + 27b² = 0 and a ≠ 0, today's answer names two roots of the cubic. They are 3b/a and −3b/(2a). Subresultants of f and f′ give such values whenever the common factor is linear.
- Without vanishing denominators: among the equations that hold (the rows and the basis of A1), a value is taken from the one whose leading coefficient vanishes for the fewest letters. Two neighbouring cases are joined when the values of one also satisfy the other, exactly.

**A5. Constants.** A constant such as π becomes a new outermost letter p with p in an interval (l, u) that has rational ends and holds the constant. The interval is narrowed until no critical value of p alone lies in it. Then only one cell of p matters, and any rational p in it is a valid sample. At the end p is replaced by the constant. For several constants (π and e), the same is done one after the other, each critical value being compared with the constant by certified digits. If a critical value *is* the constant, the comparison never ends, and the run stops at the work limit with a refusal. An algebraic constant such as √2 is a letter with its equation and interval.

**Considered instead of A2:**
- *Comprehensive Gröbner systems* (Kapur, Sun, Wang) and *comprehensive triangular decomposition* (Chen, Golubitsky, Lemaire, Moreno Maza, Pan 2007). Both divide the letters completely, but over an algebraically closed field. The real solutions must still be counted in each part. In the authors' talk, a general linear system "3-3" gives 116 parts, and 1,097 of the 1,109 seconds go into making the parts disjoint.
- *Counting first:* border polynomial and stepwise refinement (Yang and Xia 2005), or Hermite's quadratic form (Le and Safey El Din 2022; Gaillard and Safey El Din 2024 with inequalities), or a generic rational univariate representation (Corniquel 2026). These describe the letters away from a boundary. Yang and Xia then add each boundary as an equation and start again with one letter fewer.

### 4.2 Part B: roots, logarithms, absolute values, exponentials and sines, with letters

Each such function of an unknown becomes a new unknown with its exact condition:

| In the problem | New unknown | Condition |
|---|---|---|
| √u | t | t² = u, t ≥ 0 |
| ∛u | t | t³ = u |
| \|u\|, u linear | none | two branches, u ≥ 0 and u < 0 |
| \|u\| otherwise | t | t² = u², t ≥ 0 |
| e^(kx) for several rational multiples k | t = e^(gx) | t > 0, and x = ln(t)/g at the end |
| ln u₁, ln u₂, … | none | combined into one logarithm, every uᵢ > 0 |
| sin x and cos x of one angle | s, c | s² + c² = 1, and the angle at the end |
| (1 + r)ᵗ with the unknown t in the exponent | the letter m = ln(1 + r) | 1 + r > 0, and m has the sign of r |

The last row makes a function of the letters into a new letter, and keeps only some of the facts about it (here its sign, and m = 0 exactly when r = 0).

### 4.3 Part C: quantifiers

- **C1. More rows:** ⇒, and the functions of part B under a quantifier.
- **C2. Virtual substitution in front of the CAD** for quantified variables of degree 1 and 2 (Weispfenning 1997), and the linear equation as its simplest case.
- **C3. More than one equation used by the projection,** also at lower levels (McCallum 2001; Davenport, Nair, Sankaran, Uncu 2023), with their treatment of curtains.
- **C4. Cells built around a sample** instead of a whole decomposition: cylindrical algebraic coverings for true-or-false questions, and non-uniform CAD for quantifier elimination. We would decide this only after measuring C2 and C3.

### 4.4 Part D: proofs, and groundwork

- **D1. The solver writes a certificate,** a list of small steps, and a small independent checker confirms each one. Today the checker decomposes the problem a second time.
- **D2. Systems with infinitely many complex solutions and no real one** are refused today when that is hard to see. The candidates are critical points (Rouillier, Roy, Safey El Din 2000; Safey El Din, Schost 2003) and our CAD.
- **D3. One representation of algebraic numbers,** with arithmetic inside one field, in place of several.

## 5. Questions

**About the whole plan**
1. Is the order right? In particular, should virtual substitution (C2) come before part B, since |x − a| + |x − b| = c needs nothing else?
2. Is there one known method that would replace several of these pieces?

**Part A**
3. A1: is the branching complete and exact as written, also when g holds other unknowns, and with ≠ and strict inequalities? Can the number of branches explode on ordinary systems, and what order of the unknowns prevents it?
4. A1: what is the cheapest exact way to unite branches that overlap in the letters? Making the parts disjoint is what costs most in the 2007 talk.
5. A2: what is the cheapest exact method for T4 of §7, and for x + y + z = a, xy + yz + zx = b, xyz = c over ℝ, with all boundary cases?
6. A3: is it sound to carry Hong's and Brown's construction from two groups (true, false) to many? Is the order of the candidates a good one? In particular, are derivatives or numbered roots easier to read for a person, when plain signs are not enough?
7. A3: our CAD decides truth early, so on some cells the sign of a projection polynomial is not known. Brown allows "undetermined" there. Is that enough for us, or must these cells be divided further?
8. A4: is there a known method that chooses values without vanishing denominators, so that fewest cases remain? Is there a general rule for writing the coinciding roots on a boundary in terms of the letters, for any degree and any pattern of multiplicities?
9. A5: is the argument sound, for one constant and for several? Is there a case in which the answer for all p in the interval is right, and putting the constant back makes it wrong or incomplete?
10. The counting methods return to the boundary by adding it as an equation and starting again. Is there anything better for the exact boundary, or is the CAD of the letters the right tool there?

**Part B**
11. Does any row of the table lose or add solutions? Please look hardest at the logarithms, at a square root of a product, and at the last row, where facts about m are dropped.
12. For the last row: which facts about functions of the letters are needed, so that no case with an impossible condition is shown?

**Part C**
13. What should ∀x: √x ≥ 0 mean over ℝ? √x has no value for x < 0. Which conventions are in use, and which one is the least surprising in a calculator?
14. For problems of our size (2 to 4 quantified variables, 1 to 4 letters, degree up to 4), do published measurements show that coverings or non-uniform CAD beat a CAD with C2 and C3?

**Part D**
15. What is the smallest certificate, known in the literature, for the statement "these cases with these values are all the solutions"? How large does it get?
16. For D2, which method would you choose for up to four variables and degree up to six, given that singular and unbounded sets must be decided too?

**Please also give us**
- ten problems with letters, with the exact and complete answer, that you expect a solver built as in §4.1 and §4.2 to get wrong. Please choose problems other than those of §7;
- for each source that you rely on, its exact title and year, and the theorem or section. Please say so where you are not certain.

## 6. Sources we have read or have at hand

- **Read for this handoff:** Hong 1992 (simple solution formulas); Brown 1999 (thesis on solution formulas, chapters 1, 2, 4, 5 and 7 in the parts named above); Yang and Xia 2005 (real solution classification); the talk on comprehensive triangular decomposition, 2007 (the slides, not the paper).
- **Read earlier:** Lazard and Rouillier 2007 (parametric systems, in part); Kapur, Sun and Wang 2010 and 2013; Weispfenning 1994 (the cubic case); Dolzmann and Sturm 1997; McCallum, Parusiński and Paunescu 2019; Davenport, Nair, Sankaran and Uncu 2023; Safey El Din and Schost 2003.
- **Only in part or in summary so far:** Le and Safey El Din 2022; Gaillard and Safey El Din 2024; Corniquel 2026; Rouillier, Roy and Safey El Din 2000; Ábrahám, Davenport, England and Kremer 2021; Nalbach and Kremer, and Nalbach and Ábrahám, 2025; Davenport, Tonks and Uncu 2023.

## 7. Problems with known answers that we already use

"Now" is today's solver, natively, for T1 to T3 with the extra row of experiment 1.

| | Problem | Exact answer over ℝ | Now |
|---|---|---|---|
| T1 | x² + y² = 1, uy = vx, for x and y | (x, y) = ±(u, v)/√(u² + v²); for u = v = 0 the whole circle | right; 3 cases, 2 are enough |
| T2 | vxy + ux² + x = 0, uy² + x² = 0, for x and y | u > 0: only (0, 0). u = 0: x = 0, y free. u < 0: (0, 0) and two more points, but only one more when u³ + v² = 0 | right; 9 cases, 4 are enough |
| T3 | (y + 1)x = s, (x + 1)y = s, for x and y | x = y = (−1 ± √(4s + 1))/2 for s ≥ −1/4, otherwise none | right; 5 cases, 2 are enough |
| T4 | the triangles with side a, height h on it, circumradius R: ∃b∃c: 4a²h² = (a+b+c)(b+c−a)(c+a−b)(a+b−c) ∧ 2Rh = bc, with all lengths positive and the triangle inequalities | for a, h, R > 0: 2R ≥ a ∧ (8Rh ≥ 4h² + a² ∨ (8Rh ≤ 4h² + a² ∧ 4Rh ≤ a²)) | stops at the work limit |
| T5 | ∀x: x⁴ + px² + qx + r ≥ 0. With D the discriminant and L = 8pr − 9q² − 2p³ | r ≥ 0 ∧ ((D ≥ 0 ∧ L ≤ 0) ∨ (27q² + 8p³ ≥ 0 ∧ L ≥ 0)) | right, 0.4 s; 8 rows |

T1 to T3 come from the 2007 talk, T4 from Yang and Xia, T5 from Hong. We tested the answers of T4 and T5 with exact arithmetic at 4,000 points each, many of them on a boundary, and found no difference. T4 shows why the border polynomial is not enough: with q₁ = 2R − a and q₂ = 8Rh − 4h² − a², there are points with q₁ > 0 and q₂ < 0 that have a triangle, and others that have none.
