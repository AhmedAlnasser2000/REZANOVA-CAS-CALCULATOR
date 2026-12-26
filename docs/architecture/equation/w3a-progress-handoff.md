# Letters in systems (W3a): what is built, and what we ask next — handoff for review

Date: 2026-12-25. For an outside reviewer. You reviewed the plan for this stage on 2026-12-24; this reports what its first gate, W3a, has built since, and asks about the problems that came up.

**You do not have our code, and you do not need it.** Everything relevant is described here. If an answer depends on a detail that is missing, state your assumption or ask us. Please do not guess how our code works.

**§2 and §3 are built and measured,** on a branch that is not yet merged. §4 is the problem we most need help with. §5 asks about it and about the parts of W3a that are not built yet.

**What we ask for, most important first:**
1. the best exact way out of the problem in §4, with sources;
2. a way in which a method of §3 could give a wrong or incomplete answer, with a small example;
3. answers to the other questions in §5;
4. problems with known answers that would catch a mistake in §3 (§5.9).

Please give real, checked citations (title, year, theorem or section), and say plainly where you are not sure.

## 1. Background and rules

REZANOVA solves equations, inequalities and systems exactly, over ℝ or ℂ, in the user's browser. The engine is our own Rust code, compiled to WebAssembly.

**The rules it is built by:**
- **Exact only.** Exact arithmetic, or intervals with proven bounds, decide everything. No sampling, guess or probability decides an answer. A choice among exact methods (an order of variables, which method runs first) may change the time, never the result.
- **All or nothing.** The solver answers completely, or it refuses and says why. It never shows part of an answer.
- **Our own code.** No outside mathematics libraries.
- **A work limit, not a time limit.** A request may use 2·10¹⁰ units, roughly one unit for each operation on a machine word, counted the same on every computer.
- **Unproven conjectures are never assumed,** Schanuel's among them.
- **Answers that are already right stay as they are** (owner's decision for W3a): the new methods run only where today's routes refuse or stop.

**The checker** is a separate step that checks each answer. It reports one of four results: verified exactly (proven, with nothing missing), tested but not proven, not checked, or failed. For an answer given as cases, it decomposes the original rows again, together with every polynomial that occurs in the answer, and makes one exact test on each cell. This proof has a work cap of its own: 1.5·10⁸ units (raised from 4·10⁷ on 2026-12-25). When the cap is reached, the answer reads "tested".

**Letters** are the names in a problem that are not solved for: a, b, c in ax² + bx + c = 0. The answer is a list of cases with conditions on the letters.

## 2. What we took from your review of the plan

- **Constants beside letters:** all the constants are located at once, in a box with rational ends narrowed until no projection polynomial can vanish on it. Not built yet (§5.7).
- **Candidates for conditions outside the decomposition** are added to it, and the decomposition is refined (closure). Built for root-counting polynomials (§3.3).
- **Joins of cases hold both ways.** Kept.
- **Symmetric unknowns** become the elementary symmetric polynomials and one polynomial in T. Built (§3.2).
- **Owner's decisions since:**
  - conditions with one letter stay as they are;
  - (y + 1)x = s, (x + 1)y = s keeps today's 5 cases;
  - a numbered-root condition is built, but only where signs fail (§5.5);
  - hidden linear equations from a certified Gröbner basis are built, on the refusal path only (§5.6);
  - stored conditions are multiplied out, with no −(…) around a sum.

## 3. What W3a has built

**The measurement group** has 32 systems with letters (group A). Before W3a, most of them were refused.

| | Proven | Tested | Refused |
| --- | --- | --- | --- |
| After W3a so far | 24 | 5 | 3 |

- Four of the tested ones are two unknowns with two to four letters: x² + y² = r², y = mx + c; the ellipse x²/a² + y²/b² = 1 with y = mx + c; mx + ny = p, mx² + ny² = q; and ax + by = c, x² + y² = 1.
- The fifth is Vieta's system x + y + z = a, xy + yz + zx = b, xyz = c, answered with the design's four cases (§3.2).
- The refused ones need W3b: √x + √y = a and eˣ + eʸ = a have letters inside functions, and in ax + by = e the letter e is read as Euler's number.

### 3.1 Task 1: systems with letters go to the decomposition

- A nonlinear system with letters that today's routes refuse goes to the cylindrical algebraic decomposition (CAD), with the letters as the outer variables.
- The CAD is Lazard's projection (McCallum, Parusiński and Paunescu 2019), with equational constraints at the top level, early truth, and exact algebraic samples. The letters are taken in alphabetical order, then the unknowns.
- Joining opposite cases computes each case's key once. The ellipse and the line finish in 4.8 s.

### 3.2 Task 2: linear unknowns first, and symmetric unknowns

**Linear unknowns.**
- An unknown that occurs linearly, with a coefficient free of the unknowns, is substituted. It is split into g ≠ 0, and g = 0 with h = 0.
- Unknowns whose coefficient is a number come first.
- A substitution that would raise another row's degree is left to the decomposition.
- Only polynomial rows are used, since a row with a denominator carries a condition of its own.

**Symmetric unknowns.**
- A system is reduced when each row is unchanged by exchanging its unknowns: one transposition and one cycle are checked.
- The rows are rewritten in e₁, …, e_k and decided there. The unknowns become the roots of T^k − e₁T^(k−1) + … ± e_k, in every distinct order.
- A polynomial in T of degree 3 or more with two or more letters goes to the decomposition. A quadratic keeps radicals: x + y = s, xy = p gives "If p = s²/4: (s/2, s/2); if p > s²/4: no solution; otherwise ((s − √(s² − 4p))/2, (s + √(s² − 4p))/2) and the other order".
- **The checker caught one wrong answer during the build.** x + y = 1, x² + y² = a came out as "no solution". Two root formulas meet at a = 1/2, and the point taken for the case was a = 1/2 itself, where each formula looked like a double root. Now, n formulas for a polynomial of degree n are the n roots; with fewer, multiplicities are read at a point, and formulas that meet there make the step refuse.

### 3.3 Task 3: conditions as signs

**For cases whose conditions involve two or more letters:**
1. **The regions are grouped.** Regions are the merged descriptions of the decomposition. Regions with the same answer form a group.
2. **The candidates.** First, the decomposition's own projection polynomials in the letters. They are sign-invariant on its cells, so a sign read at a cell's sample holds on the whole cell.
3. **SIMPLECAD drop** (Brown 2001). A candidate is left out when the cells that agree in the signs of the others still have one answer each. Candidates are tried highest degree first.
4. **A cover.** For each group, cell by cell, the sign conditions that exclude the most cells of the other groups are chosen. Among equals, the weaker form (≥, ≠) wins.
5. **Cases never overlap.** Each case also excludes the cells of its group that earlier cases hold on.
6. **Cells cut short by early truth** have no sign above their level. Where one is needed, the decomposition is lifted in full.
7. **Root-counting polynomials** are used only where steps 2–6 cannot tell two answers apart **and** today's bounds refuse. For each atom f of degree d ≥ 3 in the unknown, they are the leading coefficients of the subresultants S_{d−2}, …, S₁ of f and f′. They are added beside the decomposition's own polynomials, and the decomposition is rebuilt with every cell lifted. Example: x³ − ax² + bx − 1 needs a² − 3b, which its decomposition does not hold. It is now answered in four cases and proven (the proof takes between 8·10⁷ and 1.5·10⁸ units).
8. **Values where roots meet,** in the cases on a boundary:
   - a double root −c₀/c₁ from S₁ = c₁x + c₀, and for a cubic the simple root by the sum of the roots;
   - one root of multiplicity n, −aₙ₋₁/(n·aₙ), when the case's equations, put into f, make it aₙ(x − β)ⁿ exactly;
   - the roots evaluated, when the case's equations fix every letter at a number.
   (Caravantes, Diaz-Toca and González-Vega, arXiv:2303.02780, §2–3.)
9. **Each cell is located by its own coordinate** among the ends of the merged pieces, at its parent's sample. Reading cell numbers from a merged region had hidden the triple point a = b = 3 of x³ − ax² + bx − 1; the checker caught it.

**Results:**
- x³ + ax + b, x³ + bx + a and x⁵ + ax + b each give four cases, proven.
- For x³ + ax + b: the double root −3b/(2a) and the simple root 3b/a where 4a³ + 27b² = 0 and a ≠ 0.
- a(x + b)⁴ + c = d gives 6 cases (7 before).
- (x⁵ + a)/(x − m) = 0 was refused and is now answered and proven.

**Not taken:** u(x)ⁿ = b pairs the cases of u = w with those of u = −w, and does not remove pairs that contradict each other. With sign conditions, ((z⁴ + z + 1)/(z − m))² = b took 54 s and its check stopped. That step keeps today's bounds and refusal.

**Recorded answers.** We keep a record of 5,695 answers. 18 problems change their answer (42 records, with their page copies):
- 10 have conditions on two or more letters, now written as signs;
- 1 was refused and is answered;
- 7 change only how one equation is stored (0 = X becomes X = 0).

Every changed answer is proven. All other records are byte for byte the same.

## 4. The problem: the checker's strength depends on the letters' names

**The test.** Every problem with two or more letters in our benchmark is solved again twice: with its letters in reverse order, and with each letter moved on by one. The answer must be found within the same limit and reach the same checker result. One problem was a known exception: its reversed form was refused.

**That problem is x³ + ax² + bx + c = 0, for x.** Let D = a²b² − 4b³ − 4a³c + 18abc − 27c², its discriminant.
1. D = 0 and b ≠ a²/3: x = d twice, and x = −a − 2d, where d = (ab − 9c)/(6b − 2a²).
2. b = a²/3 and D ≤ 0: x = r₁, the one real root (−a/3, three times, where D = 0).
3. D < 0: x = r₁.
4. D > 0: x = r₁, r₂, r₃.

Proven. The solver and the checker together take about 0.45 s.

**Reversed, it becomes a³ + xa² + ca + b = 0, for a, with letters b, c, x.** It was refused; root counting (§3.3, step 7) now answers it correctly, in five cases. Let D′ = x²c² − 4c³ − 4x³b + 18xcb − 27b².
1. D′ = 0 and c ≠ x²/3: a = d twice, and a = −x − 2d, where d = (xc − 9b)/(6c − 2x²).
2. b = 0, c = x²/3 and D′ ≤ 0: a = 0. This is only the point b = c = x = 0.
3. c = x²/3, D′ ≤ 0 and b ≠ 0: a = r₁.
4. D′ < 0: a = r₁.
5. D′ > 0: a = r₁, r₂, r₃.

The solver takes 0.3 to 0.5 s. **The checker's proof reaches its cap, so the answer reads "tested":** after about 2 s at 1.5·10⁸ units, and still after 4 s at 4·10⁸.

**Why, as far as we can tell:**
- The checker always takes the letters in alphabetical order: here b, c, x, then a.
- In the original order, the case equation b = a²/3 is a section over a one-dimensional cell, with rational samples.
- In this order, c = x²/3 is a section in x over (b, c). Its samples x = ±√(3c) are algebraic of degree 2, and so is everything lifted above them.
- The answer also differs in shape: 5 cases instead of 4. The point b = c = x = 0 is a cell of its own in this order, since b is one of the decomposition's polynomials. There every letter is fixed, so the value comes out as 0 rather than r₁. In the original order no case is split at the corresponding point.

**What exists already.**
- Our checker for quantified statements (a different path) ranks up to 24 orders of the free names. It takes the order whose first projection has the least sum of total degrees (sotd), then the fewest polynomials, and uses one other than the solver's.
- The case checker described in §1 does not do this. For systems it only reorders the unknowns, never the letters.

**The test's rule is now broken both ways.** The reversed form is no longer refused, so it cannot stay a known exception as written. It is not proven, so it does not match the original either.

## 5. Questions

**§4: letter names**
1. **What is the best exact way to make the proof's strength independent of the letters' names?** Options we see:
   - (a) rank orders of the letters by sotd, as our quantifier checker does, and use the best one, or try several within one cap;
   - (b) use each case's own equations: as equational constraints in the proof's projection, or substituted where linear in a letter with a numeric coefficient;
   - (c) prove each case on its own cylinder instead of one decomposition for all cases;
   - (d) something else.

   Is any of these known to remove this kind of order sensitivity, rather than move it to other problems? Are there published measurements of how strongly CAD-based checking depends on the order, for problems of our size (3 or 4 letters, degree 3 or 4)? We know of Dolzmann, Seidl and Sturm 2004 on projection orders, and of England et al. on order choice; please correct or add to this.
2. **Is it sound for the checker to choose any order of the letters at all?** We believe that any order gives a valid proof, because the claim does not depend on the order. Please confirm, or show what can go wrong (for example with a case whose conditions are written for one order).
3. **The answer's shape depends on the names** (5 cases against 4). How can the written cases be made the same whatever the names? One idea: join a group into another when its value is the other group's formula evaluated on its cells (here 0 = r₁ at the origin), proven both ways. Is there a known canonical form for such case lists, or a rule that does this?
4. **What should our letter-name test demand?** Today: the same checker result. Possible: never refuted and never failed, but "tested" allowed where the proof's cost depends on the order. Which rule would you use for a solver with our rules?

**Proofs that stay "tested"**

5. **Vieta's system** (six variables: a, b, c, x, y, z) reaches the proof's cap. Is this a sound proof by reduction?
   - (i) prove the classification of T³ − aT² + bT − c over (a, b, c) in four variables;
   - (ii) use the algebraic identity that (x, y, z) solves the system exactly when x, y, z are the roots of that cubic with multiplicity;
   - (iii) the listed triples are all the distinct orders of the roots.

   Is it standard? What is the smallest certificate for it? The same question applies to the four tested systems of §3.

**Parts of W3a not built yet**

6. **The numbered-root condition.** Where signs fail even with the root-counting polynomials and closure, a case is written "If b > r₁:", with "r₁: the largest real root of P(a, b) = 0 in b" under the answer.
   - Our research note says this is never needed with one letter. With two or more letters, it is the only candidate that adds no polynomial. It says ∀x (x⁴ − x² + ax + b ≥ 0) needs it. Please confirm or correct this, and give the smallest problems you know that truly need it once root-counting polynomials are available.
   - Is "the largest real root" always enough, or is the k-th root in some order needed?
   - The checker would prove such a condition like a numbered-root end of a region. Is there a pitfall when P has a multiple root or changes its number of real roots inside the case?
7. **Hidden linear equations.** Our plan:
   - compute a certified Gröbner basis in degree reverse lexicographic order, with the letters as ordinary variables;
   - search it (and its span) for elements g·x + h, with g and h free of x;
   - substitute x = −h/g, with the split g ≠ 0, or g = 0 with the original rows kept in that branch;
   - only on the refusal path.

   Is this sound and complete? When must it be replaced by a comprehensive Gröbner system (Suzuki and Sato 2006; Kapur, Sun and Wang 2013)? Which kinds of refused systems would it solve?
8. **Constants beside letters.** Our plan:
   - a transcendental constant becomes the outermost letter;
   - the joint box narrows until no projection polynomial can vanish on it, proven by certified intervals;
   - a polynomial that vanishes at the constants means a stop at the work limit, with its reason; known identities (ln 4 = 2 ln 2) are applied first;
   - an algebraic constant becomes a letter with its equation and sign.

   Our research note says: for one constant proven transcendental, the narrowing always ends; for π and e together it may have to stop, since their algebraic independence is not known. Please confirm. Is there a case where the box is correct but putting the constant back makes the answer wrong or incomplete?
9. **Cases that overlap.** Our cases never overlap. Our note says the case counts are already the fewest possible under that rule. Allowing cases with the same answer to overlap could shorten some answers. Is that usual in published solution formulas? Would you allow it in a calculator, where a person reads the cases?
10. **Problems to test with.** Please give five to ten problems with letters, each with its exact and complete answer, that you expect §3 to get wrong. Aim for root counting where today refuses, values where roots meet, symmetric systems, and the letter-name test. Please choose problems other than those in this handoff and in your previous review.

## 6. Sources

- **Read for W3 (brought by the owner):** Hong 1992; Brown's thesis 1999 (§1.5–1.6, §2.3, §4.1–4.2, §4.6, §5.2–5.3, §7.2, §7.5.2); Yang and Xia 2005; the 2007 talk on comprehensive triangular decomposition (slides only).
- **Read for W3a:**
  - Brown 2001 (simple CAD), only as Nalbach and Kremer (arXiv:2411.03070) describe it;
  - Caravantes, Diaz-Toca and González-Vega, arXiv:2303.02780;
  - McCallum, Parusiński and Paunescu 2019;
  - Gallego-Hernández and Mansutti, arXiv:2502.02220;
  - Chen, Li, Xia, Zhao and Zheng, arXiv:2301.05847;
  - Bernasconi et al. 2013 (disjoint two-level minimisation is NP-hard).
- **Read in earlier gates:** Lazard and Rouillier 2007; Kapur, Sun and Wang 2010 and 2013; Dolzmann and Sturm 1997; Weispfenning 1994 (the cubic case).
- **Wanted, but we could not open them** (the owner can bring any you rely on):
  - Brown 2001 itself; Brown 1999 (guaranteed solution formulas);
  - Yang, Hou and Zeng 1996; Yang 1999; González-Vega, Lombardi, Recio and Roy on Sturm–Habicht sequences; Liang and Jeffrey 2006 and 2009;
  - Basu, Pollack and Roy, *Algorithms in Real Algebraic Geometry*;
  - Kalkbrener 1997; Weispfenning 1992; Suzuki and Sato 2006; Montes and Wibmer 2010;
  - McCallum and Weispfenning 2012; Strzeboński 2011 and 2012; Richardson 1997 and 2007.
