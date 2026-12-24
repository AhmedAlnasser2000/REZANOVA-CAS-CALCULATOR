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

**Answers can be longer than they should be.** For x + y = s, xy = p, experiment 1 gives eight cases, because p comes before s and its sign is split first. Two are enough: s² ≥ 4p, and otherwise no solution.

**Slow ones** (seconds): ∃x∃t∃u: t² = (x − a)² ∧ u² = (x − b)² ∧ t ≥ 0 ∧ u ≥ 0 ∧ t + u ≤ c (126); ∃x∃y∃z: x² + y² + z² = 1 ∧ x³ + y³ + z³ = a (54); ∃x∃y: x + y = a ∧ xy = b ∧ x² + y² = c (34); ∃x∃y∃z with six linear inequalities in x, y, z, a, b, c (29). And ∃x∃y∃z: x + y + z = 0 ∧ x² + y² + z² = 1 ∧ xyz = a ran into the work limit.

## 4. The plan

The owner decided the four parts and their order: the letters come first, because most refused problems are there.

### 4.1 Part A: systems with letters, constants, names of letters

**A1. Linear unknowns first.** An equation g·x + h = 0, with g and h free of the unknown x, is replaced by two branches that together say the same:
- g ≠ 0, and x = −h/g in every other row. A row of degree k in x is multiplied by g^k, or by g^(k+1) when k is odd and the row is an inequality, so no inequality turns around;
- g = 0 and h = 0, and x stays in the other rows.

g and h may hold letters and other unknowns. The branches are solved separately and united. An unknown whose coefficient g is a nonzero number is taken first, then one whose g holds only letters, then the others.

**A2. The rest by CAD,** letters outside, unknowns inside, as in experiment 1.

**A3. Conditions as signs of polynomials.** Today a condition is a bound on one letter in terms of the earlier ones. We want conditions on signs instead, where they are enough: "4a³ + 27b² < 0" in place of "a < 0 and −2√(−3a³)/9 < b < 2√(−3a³)/9". They do not depend on the order of the letters, and textbooks write them this way. The candidates are the polynomials of the projection. Where their signs do not separate two cells with different answers, we would either add derivatives (Brown's thesis, Hong 1992) or keep a root of a polynomial as the bound.

**A4. Values on the boundary.** For x³ + ax + b = 0 with 4a³ + 27b² = 0 and a ≠ 0, today's answer names two roots of the cubic. They are 3b/a and −3b/(2a). Subresultants of f and f′ give such values whenever the common factor is linear.

**A5. Constants.** A constant such as π becomes a new outermost letter p with p in an interval (l, u) that has rational ends and holds the constant. The interval is narrowed until no critical value of p alone lies in it. Then only one cell of p matters, and any rational p in it is a valid sample. At the end p is replaced by the constant. For several constants (π and e), the same is done one after the other, each critical value being compared with the constant by certified digits. If a critical value *is* the constant, the comparison never ends, and the run stops at the work limit with a refusal. An algebraic constant such as √2 is a letter with its equation and interval.

**Considered instead of A2:** a comprehensive Gröbner system for the equations, with the number of real solutions from Hermite's quadratic form (Le and Safey El Din 2022; Gaillard and Safey El Din 2024 with inequalities), or the generic rational univariate representation (Corniquel 2026). As we read them, these papers describe the letters up to a set of measure zero. We need the boundary cases too.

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
4. A2: what is the cheapest exact method for x + y + z = a, xy + yz + zx = b, xyz = c over ℝ, with all boundary cases?
5. A3: when are the signs of the projection polynomials enough to describe the cells of the letters, and what is the cheapest exact way to choose few of them? Can the choice be made independent of the order of the letters?
6. A4: is there a general rule for writing the coinciding roots on a boundary in terms of the letters, for any degree and any pattern of multiplicities?
7. A5: is the argument sound, for one constant and for several? Is there a case in which the answer for all p in the interval is right, and putting the constant back makes it wrong or incomplete?
8. Do the Hermite and generic representation methods extend exactly to the boundary cases, or does one always return to a recursion on the boundary?

**Part B**
9. Does any row of the table lose or add solutions? Please look hardest at the logarithms, at a square root of a product, and at the last row, where facts about m are dropped.
10. For the last row: which facts about functions of the letters are needed, so that no case with an impossible condition is shown?

**Part C**
11. What should ∀x: √x ≥ 0 mean over ℝ? √x has no value for x < 0. Which conventions are in use, and which one is the least surprising in a calculator?
12. For problems of our size (2 to 4 quantified variables, 1 to 4 letters, degree up to 4), do published measurements show that coverings or non-uniform CAD beat a CAD with C2 and C3?

**Part D**
13. What is the smallest certificate, known in the literature, for the statement "these cases with these values are all the solutions"? How large does it get?
14. For D2, which method would you choose for up to four variables and degree up to six, given that singular and unbounded sets must be decided too?

**Please also give us**
- ten problems with letters, with the exact and complete answer, that you expect a solver built as in §4.1 and §4.2 to get wrong;
- for each source that you rely on, its exact title and year, and the theorem or section. Please say so where you are not certain.

## 6. Sources we have read or have at hand

Lazard and Rouillier 2007 (parametric systems); Kapur, Sun and Wang 2010 and 2013 (comprehensive Gröbner systems); Weispfenning 1994 (the cubic case); Dolzmann and Sturm 1997 (simplifying formulas); McCallum, Parusiński and Paunescu 2019; Davenport, Nair, Sankaran and Uncu 2023; Rouillier, Roy and Safey El Din 2000; Safey El Din and Schost 2003; Le and Safey El Din 2022; Gaillard and Safey El Din 2024; Corniquel 2026; Ábrahám, Davenport, England and Kremer 2021 (coverings); Nalbach and others on single cells; Nalbach and Kremer, and Nalbach and Ábrahám, 2025 (quantifiers by coverings and by non-uniform CAD); Davenport, Tonks and Uncu 2023 (virtual substitution with CAD).

Of the newest ones we have read only the parts named in §4 or their summaries so far.
