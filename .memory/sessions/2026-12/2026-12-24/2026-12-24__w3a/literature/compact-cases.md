# Compact case answers from a CAD sign table (cells × candidates)

Researcher's notes, 2026-12-25. Research only; no repository file was changed.

## Status tags

- **[READ: source §]**: I read it in the full text of the source named.
- **[SNIPPET]**: I saw it only in a search-engine summary or snippet; the page itself was refused. Treat it as a lead, not a verified citation.
- **[STANDARD]**: a textbook fact of logic minimisation or complexity that I know but did not re-read in this session. The original reference is given.
- **[CHECKED]**: I verified it myself with a script (Python 3.11, sympy 1.14, exact rational arithmetic). The scripts are in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/scripts/`, listed at the end.
- **[OWN]**: my own reasoning; I found no source for it.

**Access.** The primary sources for question 1 were all refused:

- Hong 1992, Brown's thesis 1999, Brown 2001, Collins–Hong 1991, Chen–Moreno Maza 2014–2016, Strzebonski 2010, Dolzmann–Sturm 1997, Iwane et al.
- dl.acm.org, usna.edu, link.springer.com, csd.uwo.ca, people.bath.ac.uk, kyushu-u.ac.jp, github.io and sambuz.com do not resolve.
- ScienceDirect and ResearchGate answer 403.
- hal.science answers with a bot-protection page.

So question 1 rests on accessible arXiv papers that describe these works, plus search snippets, each marked. Questions 2–5 rest mostly on accessible papers and on my own checked computations.

---

## 0. Short answers

1. **Literature algorithms.**
   - Hong (1992) treats each projection factor as a three-valued propositional variable and reduces solution-formula construction to three-valued Boolean minimisation [SNIPPET]. Brown (1999, 2001) adds a hitting-set choice of the projection factors that are used [SNIPPET], and the SimpleSF procedure of thesis §5.2 [READ: Nalbach–Kremer §5.1, which cites it].
   - Newer tree-based tools only merge neighbouring cells with the same label and encode the smaller of the true and false sets [READ].
   - None of the accessible sources gives an optimality guarantee for the conjunctions. Exact two-level minimisation is NP-hard, and so is its disjoint variant [READ: Bernasconi et al. 2013, Thm 1].
   - At the engine's sizes (≤ 6 candidates, ≤ a few hundred cells), exact minimisation is cheap [CHECKED].
2. **Logic minimisation.** The six sign conditions are exactly the six non-empty proper subsets of {−, 0, +}. A case is therefore a multiple-valued cube, and the task is multiple-valued two-level minimisation with don't-cares [OWN mapping; MV minimisation is STANDARD].
   - Unrealised sign vectors may safely be don't-cares, because the cells partition the letter space [OWN, elementary].
   - Don't-cares save much: in a random benchmark, forbidding them cost +1.1 cases and +5.4 conditions per answer on average [CHECKED].
   - The engine's cell-based greedy already uses them implicitly.
3. **Disjointness.**
   - Cases of *different* groups are automatically disjoint on cells, so the checker's pairwise-disjointness rule binds only *within* a group, where overlapping cases share the same answer [OWN, 2-line proof in §3].
   - Disjointness costs between nothing and an exponential factor. One function needs 2 overlapping cases or 3 disjoint ones, and the family 2^{n/2} − 1 versus n/2 [CHECKED for n = 4; READ for the general family].
   - An ordered "if / else if" list (a decision list) is an exact equivalent: case i means cᵢ ∧ ¬c₁ ∧ … ∧ ¬cᵢ₋₁. It is standard in logic, and the CAD output language of cylindrical algebraic formulas is disjoint by construction [READ].
4. **Heuristics.**
   - Choose a *minimum* candidate set, not just a minimal one, by exact hitting set.
   - Solve the cover exactly, or at least make each case prime: widen every literal (≥ instead of >, ≠ instead of >) while no other group's cell enters, then remove redundant literals.
   - Apply the exact merge rule (cases equal except one literal: take the union of the literals).
   - Break ties by total degree, then by symmetry.
   - In the random benchmark: greedy optimal in 9/28 tables; greedy plus post-pass in 15/28; mean conditions 12.6 → 10.7, against an exact 8.75 [CHECKED].
5. **Worked examples.**
   - a(z² + 1)³ + c = d: 6 cases and 12 conditions are the exact minimum. After candidate pruning the optimum is unique and symmetric [CHECKED].
   - The x⁴-like table reproduces the engine's "If a = 0 ∧ z ≠ 0 / If z = 0". That answer *is* optimal for disjoint covers; "a = 0 | z = 0" needs the overlap [CHECKED].
   - The quadratic ax² + bx + c = 0, a paper example: "∃x ⟺ b² − 4ac ≥ 0", as printed in one paper, is wrong at a = b = 0 ≠ c [CHECKED]. The exact minimum is c = 0 ∨ b² − 4ac > 0 ∨ (a ≠ 0 ∧ b² − 4ac ≥ 0).

---

## 1. Solution formula construction from a CAD: what the literature does

| Work | How the conjunctions are chosen | Guarantee / cost | Status |
|---|---|---|---|
| Collins 1975 (original QE by CAD) | Each true cell is described by its defining formula from the *augmented projection*: projection factors plus derivatives, closed under projection, Thom-coded. No minimisation. | Always possible, but large. The augmented projection is "typically too large to use". | READ second-hand: Nalbach–Kremer arXiv 2411.03070 §5.2; R. Chen arXiv 2311.10515 §6.3.2. SNIPPET (ISSAC 2004 companion) for "typically too large". |
| **Hong 1992** (ISSAC, "Simple solution formula construction…") | Works only with projection factors, for *projection-definable* CADs. "The idea is to view each projection polynomial as a propositional variable, taking one of three logic values." The formula is obtained by "three-valued logic minimization". Summarised later as: "He reduced the problem to the combinatorial optimization problem of boolean formula minimization". An earlier session's snippet adds that signatures not occurring in the CAD are "don't care". | Main improvements: "does not use the expensive augmented projection", and "produces simple solution formulas by using three-valued logic minimization". It *assumes* the projection factors separate true from false cells. Whether the minimiser is exact or heuristic: **not seen**. | SNIPPET only (abstract and ISSAC 2004 companion). Full text refused. |
| **Brown 1999, PhD thesis** ("Solution formula construction for truth invariant CAD's") | Defines *projection definable* (no two cells with the same signature and different truth). Handles conflicting pairs by adding derivatives (also ISSAC '99, "Guaranteed SFC"). **§5.2 SimpleSF** is the simple-formula construction; Nalbach–Kremer call it "promising" for their output. §5.3 (shared conditions) was not seen. | Thesis goals: completeness, efficiency and simple output, which no earlier method met together [SNIPPET]. Exact algorithm and bounds: **not seen**. | READ: Chan et al. arXiv 2410.05471 §4.1 (definition, Algorithm 2 = naive disjunction of cell signatures); Nalbach–Kremer §5.1 (cites "SimpleSF, [Brown thesis, Section 5.2]"). Rest SNIPPET. |
| **Brown 2001, JSC 31** ("Simple CAD construction and its applications") | SIMPLECAD: from a sign-invariant CAD, choose a *subset* of projection factors, closed under projection, that keeps the CAD truth-invariant. Fewer factors give coarser cells and "a formula containing few polynomials". The subset is a hitting set, computed level by level. Brown notes it is a *minimal* hitting set and that he would want hitting sets "of minimum cardinality rather than just minimal". | Speeds up solution-formula construction (its examples). Minimum hitting set is NP-hard; a minimal one is computed. | SNIPPET only. |
| Collins–Hong 1991 (partial CAD, JSC 12) | Truth propagation and lazy lifting. I saw nothing specific on formula minimisation. | — | Not accessible. |
| Chen–Moreno Maza 2014/2016 (QE via regular chains) | Adapt Brown's conflicting pairs. Algorithm 6 "repeatedly takes a conflicting pair at the highest level, refines the CAD". | Makes the tree projection definable. | SNIPPET (earlier session and this one). |
| Chen–Moreno Maza 2015, CASC ("Simplification of cylindrical algebraic formulas") | "Generalized CAF" (GCAF). A multi-level heuristic with four simplification levels on the CAD tree. Goal: "reduce the number of conjunctive CAF clauses while keeping the case distinctions". | Heuristic; no optimality claim seen. | SNIPPET (abstract, slides). |
| Strzebonski (CAF: ISSAC 2010; arXiv 1405.4925, 1704.06856) | Output is a *cylindrical algebraic formula*: nested by level, with Root_{y,λ} f bounds. | "D(F) is a finite collection of pairwise disjoint cylindrically arranged cells": disjoint by construction; needs indexed roots. | READ: arXiv 1704.06856 §2, Def. 3 and the note after it. |
| Brown–Strzebonski 2010 ("Black-box/white-box simplification…") | Black-box simplification treats "each factor as a variable" (factor structure only); white-box uses more. | — | SNIPPET (a thesis describing it). |
| Dolzmann–Sturm 1997 (JSC 24, "Simplification of quantifier-free formulae over ordered fields") | Combination rules for atoms on the same polynomial, plus Boolean simplification. | — | SNIPPET (title and bibliography only). |
| Iwane–Higuchi–Anai 2013 (CASC, sign definite condition) | "logical formula simplification" of special-QE output. | — | SNIPPET (title only). |
| **Nalbach–Kremer 2024/25** (CAlC QE, arXiv 2411.03070) **§5.1** | Store true and false cells in a tree. (1) Merge neighbouring leaf children with the same label. (2) Replace a node whose only child is a leaf by that label. (3) Per node, encode the *smaller* of the true and false leaf sets, negating if false was encoded. | No optimality. §9.5, Fig. 5: "Clearly, QEPCAD B is superior to CAlC" in atom count, i.e. Brown's SimpleSF output is smaller than tree merging. | READ: §5.1, §9.5. |
| NuCAD variant (arXiv 2508.00505, App. A.2) | The same post-processing as CAlC. | — | READ. |
| Michel–Mathonet–Zénaïdi (arXiv 2411.13218, 2601.09548) | Coarsest (minimal) adapted CADs by a reduction (merge) relation. A minimum exists for n ≤ 2 but not always for n ≥ 3. | Concerns cells, not formulas. Relevant only as a limit on merge-based approaches. | Abstract READ. |

**Complexity background.**

- Absolute SOP minimisation "is as complex as set covering". DSOP minimisation compares to minimal exact cover. **MIN PARTIAL DSOP** (cover the on-set exactly once, don't-cares any number of times, at most k products) is NP-complete [READ: Bernasconi, Ciriani, Luccio, Pagli, "Compact DSOP and partial DSOP forms", arXiv 1204.5306, §2, Thm 1].
- The engine's problem contains partial Boolean functions as a special case [OWN]. Take realised vectors in {−, +}^m, labelled on or off, and make every other vector unrealised. Then cubes restricted to realised vectors are Boolean cubes, and disjointness on cells is exactly partial-DSOP disjointness. So exact minimisation is NP-hard in general.
- That does not matter at engine sizes (§4).

**What I could not establish.** Hong's exact cover algorithm (exact prime-implicant cover or greedy), Brown's SimpleSF details, and the content of §5.3 all need the texts (see "Could not access").

---

## 2. The analogy with logic minimisation

**Exact mapping [OWN; the MV framework is STANDARD: Rudell & Sangiovanni-Vincentelli, "Multiple-valued minimization for PLA optimization", IEEE TCAD 1987; Rudell, Berkeley ERL-86-65].** Each candidate pᵢ is a 3-valued variable with values {−, 0, +}. An MV *literal* is a subset of the values, and the six sign conditions are exactly the six non-empty proper subsets:

| Condition | Subset | Condition | Subset |
|---|---|---|---|
| p > 0 | {+} | p ≥ 0 | {0, +} |
| p = 0 | {0} | p ≤ 0 | {−, 0} |
| p < 0 | {−} | p ≠ 0 | {−, +} |

"No condition" is {−, 0, +}. A case (a conjunction) is an MV cube. Each group is the on-set of one output; the other groups' cells are its off-set; unrealised vectors are don't-cares. "Every cell of the group satisfies one case, no cell of another group satisfies any case" is exactly "a cover of the on-set by implicants".

- **Quine's theorem carries over [OWN; Boolean version STANDARD: Quine 1952/1955].** Widening a literal never increases the literal count, and widening to {−, 0, +} removes it. So every implicant lies inside a prime implicant with at most as many conditions. A minimum SOP (overlaps allowed) can therefore be built from primes only: Quine–McCluskey prime generation plus a set cover, as with Petrick's method or ILP.
- **Disjoint covers do not have that property.** A minimum DSOP may need non-prime cubes [READ: Bernasconi et al. §2, Fig. 1].

**Don't-cares and realisability.**

- *Justification [OWN, elementary].* A sign-invariant CAD of the letter space partitions it, and each point has the signature of its cell. So the set of realisable sign conditions of the candidates is exactly the set of cell signatures. Two formulas built from candidate signs define the same set iff they agree on every cell signature. The value on unrealised vectors is irrelevant, so those vectors are genuine don't-cares, and the CAD gives realisability for free. The same holds after dropping candidates: the realised vectors are then the projections of the cell signatures.
  - Caveat: if the cells cover only part of the space (an assumption, a partial CAD), don't-cares are relative to that domain, and the answer is valid only there.
- *In the papers.* Hong's three-valued minimisation is described with "don't care" for signatures that do not occur [SNIPPET]. Brown's *projection definable* is defined on cell signatures [READ: Chan et al. §4.1]. Bernasconi et al. formalise don't-cares as the part that "can be covered any number of times" [READ: abstract, §2].
- *Does it pay?* Yes, much [CHECKED, `random_bench.py`]. On 44 random tables (4 lines in 2 letters, 3 answers, owner's candidate pruning first), the exact disjoint optimum is 3.77 cases and 6.91 conditions with don't-cares. When cases may contain only own realised vectors it rises to 4.86 cases and 12.30 conditions.
  - Quadratic example (§5, E3): "no solution ⟸ b² − 4ac < 0" alone is correct only because a = 0 forces b² − 4ac = b² ≥ 0, so sign vectors with a = 0 and b² − 4ac < 0 are unrealised.
- *The engine already does it.* Its greedy counts excluded *cells*, so it already treats unrealised vectors as don't-cares. This stays correct as long as the checker validates on cells, not syntactically. One trap: a syntactic checker would see the cases "b² − 4ac < 0" (no solution) and "c = 0" (solution) as overlapping at the unrealised vector (c = 0, b² − 4ac < 0) [CHECKED: no cell has it].
- *Side effect.* Pure literal counting with don't-cares can pick unnatural conditions [CHECKED, E3]. The exact optimum for "every x" came out as a = 0 ∧ c = 0 ∧ b² − 4ac ≤ 0 instead of a = 0 ∧ b = 0 ∧ c = 0. A third tie-break on the total degree of the polynomials used fixes it.

---

## 3. Disjointness

**Cross-group disjointness is automatic [OWN].** Let case X belong to group G and case Y to group H ≠ G. A cell satisfying both would be a cell of some group K. Rule 2 for X forces K = G, and rule 2 for Y forces K = H, a contradiction. So the checker's pairwise-disjointness rule constrains only cases *with the same answer*, and overlap there causes no ambiguity. Two ways out at zero verification cost:

- (a) Require disjointness only between cases of different groups, which the other two rules already imply.
- (b) Print same-answer cases joined by "or" ("If a = 0 or z = 0: No solution") while keeping them as separate conjunctions internally.

**What disjointness costs.**

- E2 below: "No solution" on {a = 0} ∪ {z = 0} takes 2 cases and 2 conditions overlapping (a = 0 | z = 0), against 2 cases and 3 conditions disjoint [CHECKED].
- E2-B: 4 cases against 5 [CHECKED].
- In general the gap can be exponential. Bernasconi et al. (§1) cite a function with |SOP| = n/2 and |DSOP| = 2^{n/2} − 1. I verified the instance f = (p₁ > 0 ∧ p₂ > 0) ∨ (p₃ > 0 ∧ p₄ > 0) on all of {−, 0, +}⁴: minimum overlapping cover 2, minimum disjoint cover 3 [CHECKED, `dsop_blowup.py`]. My naive exact search did not finish n = 6 (729 vectors) within 11 CPU-minutes, so I stopped it. The general 2^{n/2} − 1 claim is only READ.
- On random tables the price was small: 0 extra cases and +0.48 conditions on average [CHECKED].
- The deeper cost is algorithmic. Prime implicants are no longer enough, and the exact problem becomes exact cover (partial DSOP, NP-complete [READ: Thm 1]). Bernasconi et al.'s heuristic starts from a good SOP, fragments overlapping cubes, chooses products by a "cube weight" (fragments induced on other cubes), and recomputes the SOP of the residual function [READ: §3–4].

**Ordered "if / else if" (decision lists).**

- *Equivalence [STANDARD: Rivest, "Learning decision lists", Machine Learning 2 (1987)].* A list (c₁ → A₁; c₂ → A₂; …; otherwise A_k) defines the disjoint family Dᵢ = cᵢ ∧ ¬c₁ ∧ … ∧ ¬cᵢ₋₁. It is exactly equivalent, and every input gets exactly one answer.
- *Size.* Expanding Dᵢ back into conjunctions can blow up, because ¬(p > 0 ∧ q > 0) = p ≤ 0 ∨ (p > 0 ∧ q ≤ 0). That is the 2^{n/2} − 1 example, where the list has n/2 lines. A final "otherwise" saves the largest group entirely, the same as Nalbach–Kremer's "encode the smaller of true/false and negate" [READ: §5.1, step 3].
- *Checking.* Per cell, find the first case whose condition holds and compare answers. Rule 2 becomes "no cell of another group *reaches* case i".
- *Readability.* A reader who looks at one line ("If z = 0: …") may miss the implicit exclusions. Within one group that does not matter (same answer). Across groups it does, which is why I recommend overlaps only within a group rather than a global else-if.
- *In the CAD literature.* Strzebonski's CAFs are disjoint by construction, level by level: nested disjunctions of disjoint level-k constraints, effectively if/else on each letter, but with Root bounds [READ: arXiv 1704.06856, Def. 3]. Tree encodings (Nalbach–Kremer §5.1) nest on the CAD tree. I found no paper that uses a flat else-if list as the official output format.

---

## 4. Practical heuristics

1. **Candidate set: minimum, not just minimal.**
   - The owner's rule (drop highest degree first, keep only if needed) gives an *irredundant* set, i.e. a minimal hitting set of the conflict pairs. These are pairs of signatures in different groups; the set of a pair is the candidates on which they differ. This matches Brown 2001's remark that minimum cardinality is what one wants [SNIPPET].
   - With ≤ 10 candidates, enumerate subsets by size [CHECKED, `minimum_hitting_sets`]. Break ties by total degree.
   - In E3's existence version there are two minimum sets, {a, c, b² − 4ac} and {b, c, b² − 4ac}; the owner's rule keeps the first.
2. **Exact cover is affordable.**
   - Enumerate all 7^m cubes (m ≤ 6: 117 649), keep the implicants, take the primes for SOP, then branch and bound on (cases, conditions, Σ degree).
   - In pure Python with m ≤ 5 and up to 325 cells: mean 0.17 s, maximum 2.3 s per answer [CHECKED, `random_bench2.py`]. Rust should be about 100× faster.
   - For larger m, generate primes by expansion from each on-set signature, or by iterated consensus [STANDARD: Quine's consensus method; MV version in Rudell–Sangiovanni-Vincentelli].
3. **If greedy stays:**
   - Use essential primes first. A cell covered by exactly one prime forces that prime (Quine–McCluskey / Petrick) [STANDARD].
   - Then take the most constrained cell (fewest covering primes) as the next seed, rather than "full-dimensional first".
   - Per seed, prefer the *widest* literal that excludes the same forbidden cells (p ≥ 0 over p > 0, p ≠ 0 over p > 0). This is the EXPAND step of two-level minimisers [STANDARD: Brayton et al., *Logic minimization algorithms for VLSI synthesis*, 1984].
   - Then remove redundant literals and redundant cases (EXPAND and IRREDUNDANT). In my reimplementation of the owner's greedy, the greedy sometimes keeps a literal that later ones make redundant. Example: "a < 0 ∧ d − c < 0 ∧ d − c − a < 0" in E1, where d − c < 0 follows from the other two [CHECKED, `robust.py`].
   - Score candidates by distinct *signatures*, not by cells. A CAD splits regions asymmetrically according to the letter order, and counting cells can bias ties [OWN hypothesis; not reproduced on E1, where my greedy came out symmetric].
4. **Merge rule (exact) [OWN, elementary].** If two same-group cases are identical except on one candidate, with literals L₁ and L₂, then (L₁ × R) ∪ (L₂ × R) = (L₁ ∪ L₂) × R, so replace them by one case:

   | L₁ | L₂ | Result |
   |---|---|---|
   | > | < | ≠ |
   | > | = | ≥ |
   | < | = | ≤ |
   | ≥ | < | drop the condition |
   | ≤ | > | drop the condition |
   | ≠ | = | drop the condition |

   - Disjointness from other cases is preserved, since nothing new is covered.
   - Also: absorption (drop a case contained in another case of the same group), and the consensus (L₁ ∪ L₂) × (R₁ ∩ R₂), which is an implicant and may replace two cases if it covers both.
5. **Symmetry.** Detect signed permutations of the candidates that preserve the realised set and the labels. E1: (a, d − c − a) ↦ (−a, −(d − c − a)). Among optimal covers, prefer an orbit-closed one; break the remaining ties lexicographically in candidate order (lowest degree first) [OWN]. In E1 the optimum after pruning is unique and already symmetric [CHECKED].
6. **Costs to minimise, in order:** cases, then conditions, then total degree of the polynomials used, then a fixed preference for = / > / < over ≥ / ≤ / ≠ if wanted [OWN].

**Benchmark [CHECKED; the greedy is my reimplementation from the prose, not the engine's code].**

| Test set | Method | Mean cases | Mean conditions | Optimal |
|---|---|---|---|---|
| 44 tables: 4 lines, 3 answers | greedy | 4.80 | 9.27 | 15/44 |
| | greedy + post-pass (expand / redundant literals / merge) | 4.25 | 8.00 | — |
| | exact disjoint | 3.77 | 6.91 | — |
| | exact overlapping | 3.77 | 6.43 | — |
| 28 tables: 6 lines, 4 answers | greedy | 5.89 | 12.57 | 9/28 |
| | greedy + post-pass | 5.07 | 10.68 | 15/28 |
| | exact disjoint | 4.39 | 8.75 | — |

On the 4-line set the greedy's worst table had +4 cases and +13 conditions.

---

## 5. Worked examples (all [CHECKED]: `e1_cubic.py`, `e2_x4.py`, `e3_quadratic.py`, `e3_weighted.py`)

### E1. a(z² + 1)³ + c = d (owner's example), letters a ≺ c ≺ d

- Projection: disc_z = −46656 a⁵ (c − d)⁴ (a + c − d), lc = a, tc = a + c − d.
- Candidates: a, d − c, e := d − c − a.
- CAD: 13 cells, all samples rational. 13 of 27 sign vectors are realised.

| Cell (a, d − c, e) | Answer |
|---|---|
| (−,−,−) | two roots z = ±√(∛((d−c)/a) − 1) |
| (−,−,0), (+,+,0) | z = 0 |
| (−,−,+), (−,0,+), (−,+,+), (0,−,−), (0,+,+), (+,−,−), (+,0,−), (+,+,−) | no solution |
| (0,0,0) | all z |
| (+,+,+) | two roots |

Each answer was checked against the number of distinct real roots at the sample. The minimum candidate set is {a, e}; the owner's rule gives the same in every drop order. The exact minimum, unique, overlapping or disjoint, syntactically disjoint as well:

```
If a = 0 ∧ e = 0: all z
If a ≤ 0 ∧ e > 0: no solution
If a ≥ 0 ∧ e < 0: no solution
If a > 0 ∧ e > 0: two roots
If a < 0 ∧ e < 0: two roots
If a ≠ 0 ∧ e = 0: z = 0
```

- That is 6 cases and 12 conditions, symmetric under (a, e) ↦ (−a, −e).
- So the engine's 6 cases are already the minimum count. The asymmetry must come from literal choices or tie-breaks, or from a different candidate set.
- My greedy reimplementation, under random tie orders, produced 12 distinct answers. All had 6 cases; half had 14 conditions because of redundant literals.

### E2. "x⁴-like", letters a ≺ z, candidates a, z, all 9 vectors realised

**Variant A.** Groups: N = {a = 0 or z = 0}, P = {az > 0}, M = {az < 0}.

- The greedy gives the owner's output exactly: "If z = 0: N; If a = 0 ∧ z ≠ 0: N".
- The exact disjoint optima for N are {a = 0, a ≠ 0 ∧ z = 0} and {z = 0, a = 0 ∧ z ≠ 0}: 2 cases and 3 conditions. **The engine's answer is optimal under disjointness.**
- Only overlap gives "a = 0 | z = 0" (2 conditions).

**Variant B.** N = complement of {az > 0}.

| Method | Cases for N | Answer for N |
|---|---|---|
| exact overlapping | 2 | (a ≤ 0 ∧ z ≥ 0) ∨ (a ≥ 0 ∧ z ≤ 0) |
| exact disjoint | 3 | z = 0 \| (a ≤ 0 ∧ z > 0) \| (a ≥ 0 ∧ z < 0), symmetric |
| greedy | 3 | a ≤ 0 ∧ z ≥ 0 \| a > 0 ∧ z ≤ 0 \| a = 0 ∧ z < 0 (asymmetric, one condition more) |

### E3. The quadratic ax² + bx + c = 0 (paper example), letters a ≺ b ≺ c

- *Source of the problem:* Davenport & England, "Recent advances in real geometric reasoning", arXiv 1504.06484, §3 (CAD by regular chains), parabola example. "The first projection identifies the coefficients a, b, c and the discriminant … b² − 4ac" [READ]. Also Huang, England, Wilson, Bridge, Davenport, Paulson, "Using machine learning to improve CAD", arXiv 1804.10520, §2.3, which uses ∃x ax² + bx + c = 0 as its ordering example [READ].
- *Error in a paper [CHECKED].* Geiger & Meek, "Quantifier elimination for statistical problems", arXiv 1301.6698 (UAI 1999), §2 [READ], writes "∃x(ax² + bx + c = 0) ↔ (b² − 4ac ≥ 0) is true". My table shows it fails on the two cells a = b = 0, c ≠ 0. Its companion in the introduction, "∀x ax² + bx + c > 0 ⟺ b² − 4ac < 0 ∧ a > 0", fails at a = b = 0 < c (by hand).
- *CAD:* 35 cells in the letters, 35 of 81 sign vectors realised. Groups: two roots (14 cells), x = −b/(2a) (6), x = −c/b (6), every x (1), no solution (8).
- *Solve version.* The minimum candidate set is {a, c, b² − 4ac}. The exact minimum, with the degree tie-break:

  ```
  If a = 0 ∧ b = 0 ∧ c = 0: every x
  If a = 0 ∧ b = 0 ∧ c ≠ 0: no solution
  If b² − 4ac < 0: no solution
  If a ≠ 0 ∧ b² − 4ac > 0: two roots
  If a ≠ 0 ∧ b² − 4ac = 0: x = −b/(2a)
  If a = 0 ∧ b ≠ 0: x = −c/b
  ```

  That is 6 cases and 13 conditions, the same as my greedy. Without the degree tie-break the solver chose "a = 0 ∧ c = 0 ∧ b² − 4ac ≤ 0" for "every x".
- *Existence version (true/false):*

  | Method | Cases | Conditions |
  |---|---|---|
  | greedy | 5 | 10 |
  | exact disjoint | 5 | 9 |
  | exact overlapping | 5 | 8 |

  The exact overlapping answer: **true ⟺ c = 0 ∨ b² − 4ac > 0 ∨ (a ≠ 0 ∧ b² − 4ac ≥ 0)**; **false ⟺ b² − 4ac < 0 ∨ (a = 0 ∧ b = 0 ∧ c ≠ 0)**.

### E0. Sphere (Chan et al., arXiv 2410.05471, Example 3 and Algorithm 2) [READ; trivial check OWN]

- The naive construction outputs one conjunction of all factor signs per true cell: 6 cells on x² + y² + z² − 1 = 0.
- Truth depends on the sign of x² + y² + z² − 1 alone, so the minimum candidate set is that one polynomial, and the minimal formula is one case.
- This is the step the owner's candidate pruning already does.

---

## 6. Recommendation [OWN, based on §2–5]

1. Collapse cells to signatures and check projection definability.
2. Pick a *minimum* candidate set by exact hitting set, with ties broken by degree.
3. Per group, compute primes and solve the cover exactly on (cases, conditions, Σ degree). Treat unrealised vectors as don't-cares, which is valid because the cells cover the space.
4. Change the checker's disjointness rule to "different answers only". The other two rules already imply it, so this changes nothing semantically. Alternatively, print same-answer cases joined by "or".
5. If disjointness within a group must stay, use exact partial-DSOP search over all implicants, not only primes, and keep the merge rule.
6. Keep the greedy only as a fallback for large m, with the post-pass (expand, drop redundant literals, merge).

## Scripts (all in `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/scripts/`)

- `cc_min.py`: tiny rational CAD; the greedy reimplemented from the prose; exact SOP, disjoint-on-cells and syntactically disjoint covers; merge pass; redundant-literal pass; minimum hitting sets.
- `e1_cubic.py`, `e2_x4.py`, `e3_quadratic.py`, `e3_weighted.py`: the examples.
- `robust.py`: greedy under random tie orders.
- `random_bench.py`, `random_bench2.py`: benchmarks.
- `dsop_blowup.py`: price of disjointness (n = 2, 4). `dsop_blowup6.py` is the n = 6 run, which I stopped unfinished.

## Could not access (please supply)

1. H. Hong, "Simple solution formula construction in cylindrical algebraic decomposition based quantifier elimination", Proc. ISSAC '92, ACM, pp. 177–188, doi:10.1145/143242.143306. Reprinted in Caviness & Johnson (eds.), *Quantifier Elimination and Cylindrical Algebraic Decomposition*, Springer 1998, doi:10.1007/978-3-7091-9459-1_10.
2. C. W. Brown, *Solution Formula Construction for Truth Invariant CAD's*, PhD thesis, University of Delaware, 1999. Chapter 5: §5.2 SimpleSF, §5.3 shared conditions.
3. C. W. Brown, "Simple CAD construction and its applications", J. Symbolic Comput. 31(5) (2001) 521–547, doi:10.1006/jsco.2000.0394.
4. C. W. Brown, "Guaranteed solution formula construction", Proc. ISSAC '99, doi:10.1145/309831.309890.
5. C. W. Brown, Companion to the tutorial "Cylindrical Algebraic Decomposition", ISSAC 2004 (handout).
6. G. E. Collins, H. Hong, "Partial cylindrical algebraic decomposition for quantifier elimination", J. Symbolic Comput. 12 (1991) 299–328.
7. C. Chen, M. Moreno Maza, "Quantifier elimination by cylindrical algebraic decomposition based on regular chains", ISSAC '14, doi:10.1145/2608628.2608666; JSC 75 (2016) 74–93.
8. C. Chen, M. Moreno Maza, "Simplification of cylindrical algebraic formulas", CASC 2015, LNCS 9301, doi:10.1007/978-3-319-24021-3_9.
9. A. Strzebonski, "Computation with semialgebraic sets represented by cylindrical algebraic formulas", ISSAC 2010, doi:10.1145/1837934.1837952.
10. C. W. Brown, A. Strzebonski, "Black-box/white-box simplification and applications to quantifier elimination", ISSAC 2010.
11. A. Dolzmann, T. Sturm, "Simplification of quantifier-free formulae over ordered fields", J. Symbolic Comput. 24(2) (1997) 209–231.
12. C. W. Brown, "Fast simplifications for Tarski formulas based on monomial inequalities", J. Symbolic Comput. 47 (2012).
13. H. Iwane, H. Higuchi, H. Anai, "An effective implementation of a special quantifier elimination for a sign definite condition by logical formula simplification", CASC 2013, LNCS 8136.
14. H. Iwane, H. Yanami, H. Anai, K. Yokoyama, "An effective implementation of symbolic–numeric cylindrical algebraic decomposition for quantifier elimination", Theor. Comput. Sci. 479 (2013).
15. R. Rudell, A. Sangiovanni-Vincentelli, "Multiple-valued minimization for PLA optimization", IEEE TCAD 6(5) (1987); R. Rudell, Berkeley tech. report ERL-86-65 (1986).
16. R. Rivest, "Learning decision lists", Machine Learning 2 (1987) 229–246.
17. D. Lazard, "Quantifier elimination: optimal solution for two classical examples", J. Symbolic Comput. 5 (1988) 261–266.
18. D. J. Wilson, *Advances in Cylindrical Algebraic Decomposition*, PhD thesis, Bath 2014 (summarises Brown's SFC). Z. Tonks, PhD thesis, Bath (ZPT-Thesis).
