# Simplifying the conditions of case answers ("clutter"): literature and exact rules

Researcher's notes, 2026-12-25. Research only; no repository file was changed.

## Tags

- **[read: source §]**: I read it in the full text of that source (arXiv PDF, converted with pdftotext).
- **[secondary: X]**: I saw it only as a description or citation in paper X, which I did read.
- **[checked]**: I verified it myself, by hand or with sympy 1.14 / Python 3.11 (`python -I`, exact rationals). Scripts:
  - `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cc-scripts/checks.py`
  - `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cc-scripts/check2.py`
  - `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/cc-scripts/check3.py`
- **[memory]**: a detail I recall but did not see in any source opened in this session. Treat it as a lead.
- **[own proposal]**: my design recommendation. It is not a literature claim.

**Access.** Only arxiv.org was usable. hal.science returns a bot page. api.archives-ouvertes.fr, usna.edu, uwo.ca, unm.edu, semanticscholar, zbmath, ACM, Springer and the others were refused, and I stopped trying them. So the four named primary papers of question 1 were **not opened**:

- Dolzmann–Sturm 1997;
- Brown 2009/2012;
- Brown–Strzeboński 2010;
- Chen–Moreno Maza 2015.

Their content below is [secondary] where a citing arXiv paper describes it, and [memory] otherwise. The downloads are in their own folders, `.../scratchpad/research/cc-dl-<arXiv id>/`.

---

## 0. Short answers

1. **QF-formula simplifiers.**
   - Every simplifier in this line is *equivalence-preserving* by design. None claims a minimal or canonical output.
   - The exact, cheap rules are:
     - normalising each atom;
     - combining atoms on the same polynomial (sign-set intersection);
     - Gröbner reduction of the other atoms modulo the conjunction's equations;
     - factor-sign reasoning.
   - Deciding that an atom is implied by the rest is a real-algebra decision problem (CAD-hard in general). The tools therefore use only sound, incomplete tests for it.
   - A cautionary case: an unproven simplifier (the RegularChains one) once silently dropped needed positivity conditions [read: Bradford et al. 2019, arXiv 1902.04882, §4.1.1, Software Remark 1].
2. **Using a case's own equations.**
   - Replace the equations by a (reduced) Gröbner basis G. Reduce every other atom modulo G: "adding/subtracting a multiple of an element of G is adding/subtracting 0" [read: Wilson–Bradford–Davenport 2012, arXiv 1205.6285, §4.3].
   - A pseudo-remainder variant keeps the sign only with an even power of a leading coefficient that is non-zero on the case [read: same, §3.2; the counterexample without that condition is checked].
   - Comprehensive-Gröbner-system (CGS) codes keep the null conditions as a radical ideal given by its reduced Gröbner basis, and the non-null conditions as distinct irreducible factors, none of which vanishes on a whole component [read: Montes 2007, arXiv math/0601674, Def. 4].
3. **Branch combination and CGS presentation.**
   - The g ≠ 0 / g = 0 branching is the Suzuki–Sato / Kapur–Sun–Wang pattern. Children receive the *Gröbner basis* of the parent's equations plus the new one, not a list [secondary: Cagliero et al. 2026, arXiv 2611.26457, §4.3, describing KSW13 Ex. 6.1].
   - Montes's canonical forms, the can-specification and the P-tree, make the conditions *unique* over ℂ by prime decomposition [read: math/0601674, Thm 12; Manubens–Montes, arXiv math/0611948, Thm 7].
   - The MCCGS / Gröbner cover groups segments that share one basis, which is "merge cases with the same answer" [read: math/0611948, §2 step ii].
   - These canonical forms cover only = and ≠ over an algebraically closed field. Nothing comparable exists for real sign conditions.
4. **Readability.**
   - I found **no** empirical or user study.
   - The stated guidance is informal:
     - DNF guards are easier to read [read: Seiler–Seiß–Sturm 2020, arXiv 2003.00740, §5].
     - "it is non-trivial to define what 'optimal' actually should mean" [read: same, §4].
     - A canonical description is wanted "to have a final simple description" and to compare outputs [read: math/0611948, §2].
   - The criteria the owner asks for (no duplicates, solved forms, no wrapped negatives, fewer atoms) all follow from the exact normal forms below.
5. **Algorithms with a checkable proof obligation.**
   - Every rule I recommend below produces a certificate that is a **polynomial identity** (cofactors), a **sign-table fact**, or a **perfect-square identity**. The checker can verify each by expansion, without CAD.
   - Only the general "drop an atom implied by the rest" needs the full CAD checker.
   - Literature precedents:
     - parametric Gauss with a sound deduction procedure, whose disjointness proof does not depend on how strong the deduction is [read: 2003.00740, §3, Alg. 1, Props 6–7];
     - simplification under a context, "Gi satisfies ¬C ⇒ (Gi ⇔ W)" [read: Brown 2024, arXiv 2412.00963, Alg. 2, line 18];
     - formally verified (Isabelle/HOL) atom rules [read: Scharager et al. 2021, arXiv 2105.14183, §4.1 and App. C.1–C.2].

---

## 1. Simplifying quantifier-free formulas over the reals

### 1.1 Dolzmann & Sturm 1997, "Simplification of quantifier-free formulae over ordered fields", J. Symbolic Comput. 24(2):209–231

- Redlog's "standard simplifier for ordered fields" is described in **§5.2** of this paper. It is the one used in practice; a later improvement is the special treatment of positive variables [secondary: Seiler–Seiß–Sturm 2020, arXiv 2003.00740, §5].
- It "implicitly discovers" constraints that are entailed by the other constraints and removes them, e.g. positivity side conditions created by substitution [secondary: Bradford et al. 2019, arXiv 1902.04882, §5.3; England et al. 2017, arXiv 1706.08794, §3].
- Output style: Redlog writes atoms as `p = 0`, `p ≠ 0` with everything on the left, e.g. `v̇ − w = 0 ∧ u − 1 = 0 ∧ w − 1 ≠ 0` [read: 2003.00740, §5, guards Γ2, Γ3].
- Rules as I recall them [memory; please verify against the paper]:
  - (a) **Atom normal form**: right side 0; left side a primitive integer polynomial with positive head coefficient; the relation is flipped when multiplying by a negative constant. Constant atoms are evaluated. Trivially definite left sides (e.g. sums of even powers with positive coefficients) are evaluated.
  - (b) **Boolean normal form**: flatten; propagate true/false; remove duplicate subformulas.
  - (c) **"Smart simplification"**: within one conjunction (dually, disjunction), atoms whose left sides agree up to a constant factor are combined, e.g. `f ≥ 0 ∧ f ≤ 0 → f = 0`, `f ≥ 0 ∧ f ≠ 0 → f > 0`, `f > 0 ∧ f < 0 → false`. Additive variants handle left sides that differ by a constant. Knowledge from a conjunction's atoms is passed down as a "background theory" when simplifying nested subformulas.
  - (d) **Gröbner simplification**, an optional and more expensive step: the equations of a conjunction are replaced by a Gröbner basis; 1 in the basis means false; the left sides of the other atoms are replaced by their normal forms.
  - (e) **Tableau simplification**: case splits on the sign of a term.
- Exactness: all of these are equivalence-preserving over ordered fields. The choice of which to apply is heuristic and affects form only [memory].
- Cost [memory]:
  - (a)–(c) are polynomial, roughly quadratic in the number of atoms per conjunction;
  - (d) costs a Gröbner basis per conjunction;
  - (e) can be exponential.

### 1.2 Brown, "Fast simplifications for Tarski formulas" (ISSAC 2009) and "… based on monomial inequalities" (J. Symbolic Comput. 47, 2012); Brown–Strzeboński, "Black-box/white-box simplification and applications to quantifier elimination" (ISSAC 2010)

- Tarski's quick simplification command is `bbwb`. It is used before linear substitution and QEPCAD B [read: Brown–Kovács–Vajda 2022, arXiv 2201.00544, §3, steps (a)–(c)].
- The follow-up paper is Brown & Vale-Enriquez, "From simplification to a partial theory solver for non-linear real polynomial constraints", J. Symbolic Comput. 100 (2020) [secondary: Nalbach–Kremer, arXiv 2411.03070, ref. 19 and §6.4].
- Content [memory]:
  - *Black-box*: each irreducible factor is an opaque variable with an unknown sign. Atoms become "monomial inequalities" (a sign condition on a product of factors).
  - Inference rules derive implied sign conditions on factors and remove implied atoms.
  - Deciding satisfiability of a conjunction of monomial inequalities is NP-complete; the "fast" procedures are polynomial-time and incomplete.
  - *White-box*: adds facts derived from the polynomials themselves, e.g. definiteness, or the sign of a polynomial whose terms all have known signs.
  - Everything is sound (equivalence-preserving); nothing is claimed minimal.
- Closely related verified rules [read: Scharager et al., "Verified Quadratic Virtual Substitution for Real Arithmetic", arXiv 2105.14183]:
  - `p·xⁿ = 0 → x = 0 ∨ p = 0`.
  - For even n: `p·xⁿ < 0 → p < 0 ∧ x ≠ 0` and `p·xⁿ ≤ 0 → p ≤ 0 ∨ x = 0`.
  - For odd n: `p·xⁿ < 0 → (p < 0 ∧ x > 0) ∨ (p > 0 ∧ x < 0)` (App. C.1, "Unpower").
  - Constant atoms are evaluated, with Boolean shortcuts (App. C.2).
  - `p = q` is normalised to `p − q = 0`, "which can afford simplifications" (§4.1).
  - All of these are proven in Isabelle/HOL.

### 1.3 Chen & Moreno Maza, "Simplification of cylindrical algebraic formulas", CASC 2015, LNCS 9301

- Not opened. The earlier note (`compact-cases.md`, §1 table) has it at snippet level only: generalized CAFs; four levels of simplification on the CAD tree; the goal is to reduce the number of conjunctive clauses while keeping the case distinctions; heuristic, no optimality claim seen [secondary: compact-cases.md, snippet].
- What it simplifies is a CAD output (cells with root bounds), not a conjunction with equations. It is relevant to merging CAD cells, which the earlier note covers, more than to the "c = a ∧ c = 0" clutter.

### 1.4 Other CAD-based exact simplifiers

- QEPCAD B is "a Tool for Real Quantifier Elimination and Formula Simplification" (Brown 2003, J. JSSAC 10(1)) [secondary: 2201.00544, ref. 4].
- SLFQ, "simplifying large formulas with QEPCAD B" (Brown 2005) [secondary: 1205.6285, bibliography].
- QEPCAD B "performs better than Redlog at simple solution formula construction" [read: 1902.04882, §3.3; it cites Brown 2003].
- CAD-based simplification is exact and gives small formulas, but costs a CAD. It is the general fallback, not a per-case cleanup.

### 1.5 Parametric Gaussian elimination with a deduction procedure (closest to our g ≠ 0 / g = 0 branching)

From Seiler, Seiß & Sturm, "A logic based approach to finding real singularities of implicit ODEs", arXiv 2003.00740:

- **§3, Alg. 1 `ParametricGauss`**:
  - It branches on a pivot A_mn: (Γ ∧ A_mn ≠ 0) and (Γ ∧ A_mn = 0).
  - It does *not* branch when the deduction procedure ⊢K shows `Γ ⊢K A_mn ≠ 0`.
  - It drops a branch when `Γ ⊢K false`.
  - ⊢K need only be **sound (D1)** and able to derive literal premises **(D2)**.
  - The guards form a disjoint partition (Prop. 7), and the proof "does not refer to ⊢K except for the termination result", so any sound simplifier may be plugged in [read].
- **§4, Alg. 2**: each guard is put in DNF; its satisfiability is checked by QE; unsatisfiable cases are deleted [read].
- Ballarin and Kauers [their ref. 5, §5.3] observed that Sit's well-known parametric solver does not give disjoint guards [secondary: 2003.00740, §3].

---

## 2. Using a case's equations to rewrite and prune its other conditions

### 2.1 Gröbner reduction of atoms modulo the equations

- Wilson, Bradford & Davenport, "Speeding up CAD by Gröbner bases", CICM 2012, arXiv 1205.6285:
  - §1: "Can the fact that B is in the context of a1 = 0 ∧ ⋯ ∧ ak = 0 ∧ B be used to simplify B?" [read].
  - §4.3: having reduced the equations to a Gröbner basis G, "it is now possible to reduce the inequalities by G, since adding/subtracting a multiple of an element of G is adding/subtracting 0". Reduction can be with respect to the main variable, the secondary variables, or all variables (Maple `NormalForm`) [read].
  - §7: "Gröbner reduction of inequalities with respect to equalities has never, in our examples, made things worse … the Gröbner side is generally cheap" [read].
  - The earliest source, Buchberger–Hong 1991 (Gröbner bases of the equations before CAD), was not opened [secondary: 1205.6285, ref. BH91].
- **Pseudo-remainder variant** (Phisanbut 2011, thesis ch. 8) [read: 1205.6285, §3.2]:
  - `g = 0 ∧ f > 0` may become `g = 0 ∧ rem(c^{(d−e+1)*} f, g) > 0`, where c = lc(g) and n* is n rounded up to even.
  - On g = 0 this equals c^{2k}·f, so it has f's sign **only where c ≠ 0** [checked].
  - Counterexample without that condition: f = x² − a, g = c·x gives prem = −a·c², which is 0 at c = 0. There the case `g = 0 ∧ f > 0` is `x² > a`, satisfiable, but the rewritten atom is `0 > 0`, false (`check2.py`) [checked].
  - So the rule needs "lc(g) ≠ 0 is implied by the case".
- **Equational constraints** (England, Bradford & Davenport, "CAD with equational constraints", J. Symbolic Comput. 2020, arXiv 1903.08999):
  - §1.3, Def. 2: an EC is an equation *implied* by the formula, explicit or implicit [read].
  - §1.3, Ex. 1(c): `f² + g² ≤ 0` has implicit ECs f = 0 and g = 0 [read].
  - Collins 1998: a CAD need only be sign-invariant for the EC polynomial, and for the others only where the EC holds [read: §1.3].
  - §2.6, Ex. 3: the resultant of two ECs is −2y², "so we may simplify the EC to y = 0" [read].
  - Applied to presentation [own proposal]: inside a case with equations E, the other atoms only matter on V(E). So they are shown modulo E, and implied equations, such as squares that must vanish, are made explicit.

### 2.2 The CGS way of storing a case's = and ≠ conditions

- **Red-specification** [read: Montes 2007, "On the canonical discussion of polynomial systems with parameters", arXiv math/0601674, §2, Def. 4]. A case is a pair (N, W):
  1. N is a radical ideal, given by its reduced Gröbner basis;
  2. W is a set of distinct irreducible polynomials (the ≠ 0 conditions);
  3. h = ∏W lies in no prime component of N.

  The set is V(N) \ V(h).
- A basis polynomial is *reduced* on the case if it equals its normal form modulo N, has content 1, and has leading coefficient in W*, the products of the W's [read: same, Def. 5]. This is the analogue of reducing our unknown values modulo the case's equations, with denominators made of the case's non-null factors.
- Representation and consistency [read: Cagliero et al., "Comprehensive Gröbner Bases in Macaulay2", arXiv 2611.26457, Def. 2.1]:
  - (E, N) represents V(E) \ V(N). N = {ab} means a ≠ 0 *and* b ≠ 0.
  - (E, N) is consistent iff some f ∈ N lies outside √⟨E⟩.
- Children of a branch [read: 2611.26457, §4.2–4.3]:
  - Suzuki–Sato as implemented there recurses on the **irreducible factors** h′ᵢ of the leading coefficients.
  - KSW passes "Gröbner bases of the ideals ⟨Gr ∪ {h′ᵢ}⟩ instead of the lists Gr ∪ {h′ᵢ}"; "the consistency checks rely on such bases".
  - So duplicates such as `b = 0 and b = 0` cannot appear, because the guard is absorbed into a basis.
- **Saturation** [checked]. On the set V(E) \ V(h) the equations may be replaced by the saturation E : h^∞, since both define the same set off V(h).
  - Certificate: E ⊆ S by cofactors, and hᵏ·s ∈ ⟨E⟩ by cofactors for each new s.
  - Example: `a ≠ 0 ∧ a·b = 0 → a ≠ 0 ∧ b = 0` (`checks.py` §6).
  - Montes's condition 3 (h in no prime component) has the same effect at the level of components [read: Def. 4(3)].
- **Implied non-null** [checked]. `w ≠ 0` is redundant on V(G) if 1 ∈ ⟨G, w⟩.
  - Certificate: 1 = Σ qᵢgᵢ + q·w. For example, ab − 1 = 0 implies a ≠ 0, since 1 = −(ab − 1) + b·a (`checks.py` §5, `check3.py`).
- **Implied equation** [checked]. `f = 0` is redundant if f ∈ √⟨G⟩.
  - Certificate: fᵏ = Σ qᵢgᵢ.
  - After reduction modulo G, an f in ⟨G⟩ itself becomes `0 = 0` and drops out automatically.
- **Real-only gap** [checked]. Ideal methods are sound over ℝ but incomplete:
  - a² + b² = 0 has the same real zeros as {a = 0, b = 0}, yet a ∉ ⟨a² + b²⟩ (`checks.py` §7).
  - a² = 0 versus a = 0 needs the radical (`checks.py` §8).
  - Cheap exact patch: a sum of squares with positive coefficients that equals 0 (or is ≤ 0) means every square's base equals 0. This is the EC example above [read: 1903.08999, Ex. 1(c)].

### 2.3 Cheap redundancy avoidance in CGS codes

- Bigatti–Palezzato–Torielli 2024, arXiv 2404.13514, §3.1 and §4, Thm 4.3: they avoid redundant branches with "comparatively-cheap" ideal-membership (inclusion) tests instead of radical-membership tests. The to-do list of vanishing ideals is kept inclusion-minimal [read].
- Nabeshima's check, "whether V(a) actually contains some new point not yet considered", is the earlier version [secondary: 2404.13514, §3.1].

---

## 3. Combining branches and presenting comprehensive systems

- **Grouping segments with one common basis** = merging cases with the same answer [read: Manubens–Montes, "Minimal Canonical Comprehensive Gröbner Systems", arXiv math/0611948, §1–2]:
  - MCCGS = BUILDTREE (a disjoint, reduced CGS), then grouping of segments with the same lpp that "admit a common reduced basis", then a canonical description of the union.
  - Minimality (Def. 1 iv) means the number of segments is minimal.
  - Existence depended on a conjecture (Montes 2007, Conj. 7). Wibmer proved existence and uniqueness of the canonical Gröbner cover by locally closed "parametric sets" [read: Wibmer 2006, arXiv math/0608019, abstract and intro].
  - The Gröbner cover is "a canonical comprehensive Gröbner system whose parameter sets are disjoint and locally closed" [read: 2611.26457, §1, citing Montes–Wibmer 2010].
- **Canonical form of one segment** [read: math/0601674, §4, Def. 11 and Thm 12]:
  - S = V(N) \ V(M) = ∪ᵢ (V(Nᵢ) \ ∪ⱼ V(Mᵢⱼ)), with Nᵢ the prime components of N and Mᵢⱼ those of √(M + Nᵢ). The representation is unique.
  - Algorithm DIFFTOCANSPEC: for each prime Nᵢ, discard it if √(M + Nᵢ) = Nᵢ; otherwise subtract the primes of √(M + Nᵢ).
  - Over ℂ, the closure of S is V(N).
- **Canonical form of a union** [read: math/0611948, Defs 3–5, Thm 7]: a "P-tree" (generalized canonical specification) with alternating union and difference levels. Condition (4), C(P) = V(P) ∩ S or its complement, forces uniqueness.
  - The paper's own example shows the price: a point that belongs to S must be hung under a branch where it is "subtracted back". So canonical ≠ short.
- **Coverage test** [secondary: 2611.26457, §4.2, "analogous to that of [MW10, Table 6]"]:
  - For each minimal prime P, find a branch (Eⱼ, Nⱼ) with Eⱼ ⊂ P and Nⱼ ⊄ P.
  - If one exists, recurse on P + ⟨Nⱼ⟩; if none exists, P is not covered.
  - This is an exact test of whether a new branch is already covered.
- **Comprehensive triangular decomposition (CTD)** [secondary: Chen–Tang–Xia, "Hierarchical CTD", arXiv 1406.0599, §2, spec of HCTD with m = d]:
  - The parameter space is split into pairwise disjoint sets V(Aᵢ) \ V(Bᵢ). On each, a set of regular systems [T, H] specializes well and describes the solutions.
  - The original CTD paper (Chen, Golubitsky, Lemaire, Moreno Maza, Pan, CASC 2007) was not opened.
  - Real version: Chen et al. 2010, "Triangular decomposition of semi-algebraic systems", arXiv 1002.4784, §1:
    - A *regular semi-algebraic system* [Q, T, P>] needs Q to be a QF formula in the free variables defining a non-empty open set, [T, P] specializing well on it, and a real zero at each point.
    - Its "border polynomial" bp is exactly where specialization fails (Prop. 1).
    - They note that "after some simplification" one obtains 4a³ + 27b² > 0 from their output, so the final cleanup is done separately [read].
- **KSW 2010/2013** (not opened). It branches on the irreducible factors of the leading coefficients of a minimal Dickson basis. It typically gives fewer branches than Suzuki–Sato, but the system "need not be faithful" [secondary: 2611.26457, §1 and §4.3].

**Lesson for REZANOVA** [own proposal]. No CGS or CTD method makes *real sign* conditions canonical. They make the = and ≠ part canonical by:

1. a reduced Gröbner basis of the radical of the equations;
2. irreducible ≠ factors reduced modulo it;
3. dropping ≠ factors that are units modulo it;
4. optionally, prime decomposition.

That is what our cases need for their = and ≠ atoms. Sign atoms are then reduced modulo the same basis.

---

## 4. Readability

- I found no user study or stated guideline on how people read parametric case answers.
- What the sources say:
  - Guards in DNF read as "union of basic semialgebraic sets"; "without some simplifications … the guards would be much harder to read" [read: 2003.00740, §5].
  - It is "non-trivial to define what 'optimal' actually should mean"; in their small examples they reached a form "where no clause can be simplified any more" [read: 2003.00740, §4].
  - A canonical description serves "comparing different outputs for the same problem, and also to have a final simple description of the segments" [read: math/0611948, §2].
  - Division semantics should follow "standard mathematical practice". Guarding `D ≠ 0 ∧ … ∨ D = 0 ∧ …` introduces polynomials that would otherwise not appear [read: Brown 2024, arXiv 2412.00963, §1–2].
- Lazard–Rouillier 2007 argue that a full case list is often unreadable and propose the discriminant variety plus the generic case; Corless–Jeffrey 1992 discuss generic versus complete answers [memory].
- Readability criteria that the exact normal forms deliver [own proposal]:
  1. No atom twice. No two atoms on the same polynomial; they are merged into one sign condition.
  2. Equations in **solved form**: the reduced lex Gröbner basis, i.e. reduced row echelon form when linear. Each equation is solved for its leading letter, so `a = 0, c = 0`, not `c = a, c = 0`. The reduced Gröbner basis is unique for the ideal and order [memory: standard, Cox–Little–O'Shea ch. 2 §7].
  3. Atoms with no outer minus: a primitive polynomial with positive leading coefficient, or the solved inequality `b < a²/4` when the letter occurs linearly with a constant coefficient.
  4. No atom that the case's own equations decide.
  5. Fewest atoms first, then fewest terms. Showing either p or NF_G(p) is a form-only choice, since both are exact on the case.

---

## 5. Exact, deterministic rules with checkable proof obligations

| Operation | Literature precedent | Certificate the checker verifies | Cost |
|---|---|---|---|
| Normalise atom (constant factor, flip relation) | DS97 [memory]; 2105.14183 §4.1 [read] | k·p identity with rational k ≠ 0 and the sign of k | linear |
| Deduplicate | DS97 Boolean simplifier [memory] | syntactic equality after normalisation | n log n |
| Same-polynomial sign sets | DS97 smart simplification [memory] | finite lattice on {−,0,+} | n log n |
| Equations → reduced Gröbner basis | DS97 Gröbner simplification [memory]; KSW children [secondary: 2611.26457 §4.3]; Montes Def. 4 [read] | cofactor matrices both ways, ⟨E⟩ = ⟨G⟩ | GB: doubly exponential worst case [memory], tiny in practice; linear case: Gaussian elimination |
| Saturate by ≠ factors | Montes Def. 4(3) [read] | E ⊆ S; hᵏ s ∈ ⟨E⟩ by cofactors [checked] | one GB with a Rabinowitsch variable |
| Reduce other atoms mod G | 1205.6285 §4.3 [read] | p − NF = Σ qᵢ gᵢ | division, cheap |
| Pseudo-remainder variant | 1205.6285 §3.2 [read] | identity c^{2k} f − prem = q·g, plus "c ≠ 0" implied [checked] | cheap |
| Evaluate a decided atom | DS97 [memory]; 2105.14183 C.2 [read] | constant, or p = ±Σ cᵢ sᵢ² with cᵢ > 0 by identity [checked] | square-free factorisation |
| Drop implied ≠ | Rabinowitsch / Nullstellensatz [checked] | 1 = Σ qᵢ gᵢ + q w | one GB per atom |
| Factor-sign propagation | Brown–Strzeboński black box [memory]; 2105.14183 C.1 [read] | factorisation identity and sign table | factorisation |
| Drop atom implied by the rest (general) | Dillig–Dillig–Aiken 2010 "simplified form": no leaf can be replaced by true or false [memory] | R ∧ ¬a unsatisfiable, by the CAD checker | CAD, budgeted |
| Simplify under a context | 2412.00963 Alg. 2 line 18 [read] | ¬C ⇒ (G ⇔ W) | depends |
| Merge cases with the same answer | MCCGS grouping [read]; DS97 dual smart simplification [memory] | distributivity: (A ∧ f∈S₁) ∨ (A ∧ f∈S₂) = A ∧ f∈S₁∪S₂ | linear |
| Prune an empty branch | 2003.00740 Alg. 1 line 7 [read]; consistency, 2611.26457 Def. 2.1 [read] | 1 ∈ G, or an empty sign set | as above |

---

## 6. The owner's examples, worked [checked: `checks.py`, `check3.py`]

1. **`If b = 0 and b = 0 and c = a and c = 0`.**
   - The reduced lex Gröbner basis (c > b > a) of ⟨b, b, c − a, c⟩ is {c, b, a}.
   - Display: `a = 0 and b = 0 and c = 0`.
   - Certificates: a = c − (c − a) and c − a = c − a, so the ideals are equal.
2. **`c = x²/3 and D′ ≤ 0`.** Here D′ is taken to be the discriminant of t³ + x t² + c t + b, which matches the stated restriction:
   - D′ = −27b² + 18bcx − 4bx³ − 4c³ + c²x².
   - Its normal form modulo c − x²/3 is −(x³ − 27b)²/27, i.e. −27(b − x³/27)².
   - Cofactor identity: D′ + 27(b − x³/27)² = q·(c − x²/3), with q = −(x⁴ + 3cx² + 36c² − 162bx)/9.
   - −27·s² ≤ 0 holds identically, so the case is `c = x²/3`.
   - The other directions: `c = x²/3 ∧ D′ ≥ 0` (or `= 0`) is equivalent to `c = x²/3 ∧ b = x³/27`, and then t³ + x t² + c t + b = (t + x/3)³. `D′ > 0` is false.
3. **`−(b − a²/4) > 0`.**
   - It equals (1/4)(a² − 4b) > 0, i.e. `a² − 4b > 0`, or in solved form `b < a²/4`.
   - Certificate: the factor 1/4 > 0.
4. **Unknown values.** x = (c − a)/b on a case containing c = a reduces to x = 0. This is Montes's "reduced" requirement applied to the answer.

---

## (a) Recommendation: rules for REZANOVA case conditions [own proposal, built on §1–§5]

Run these on **each case** as one conjunction, in this order. Repeat from R3 whenever a step creates a new equation; this terminates because the ideal strictly grows and polynomial ideals satisfy the ascending chain condition. Fix one term order on the letters for the whole answer, e.g. lex with the CAD's last letter highest, so that the output is deterministic.

- **R0 Normalise atoms.**
  - Rewrite each atom as `p σ 0`, with p primitive in ℤ[letters] and positive leading coefficient. The relation is flipped iff the scaling factor is negative.
  - *Condition:* none.
  - *Proof:* p_new = k·p_old with k ∈ ℚ∖{0}, and the sign of k.
  - Fixes wrapped negatives.
- **R1 Deduplicate and sort.**
  - Collapse equal atoms. Sort by (main letter, degree, polynomial).
  - *Proof:* idempotence of ∧.
- **R2 One sign condition per polynomial.**
  - Intersect the allowed sign sets of all atoms on the same p.
  - ∅ means the case is empty, so delete it. {0} makes p an equation. {−,+} makes `p ≠ 0`. {−,0,+} drops the atom.
  - *Proof:* finite sign lattice.
- **R3 Equations → reduced Gröbner basis G.** For linear equations, use reduced row echelon form.
  - *Condition:* none.
  - *Proof:* cofactors both ways, ⟨E⟩ = ⟨G⟩.
  - G = {1} means the case is empty.
  - Display each element solved for its leading letter when that letter's coefficient is a constant. When it is not a constant (`l·v = r`), show `v = r/l` only if `l ≠ 0` is certified by R6.
- **R3′ (optional) Saturate** by h, the product of the case's ≠ polynomials and strict-inequality polynomials, all of which are non-zero on the case.
  - *Proof:* ⟨E⟩ ⊆ ⟨S⟩ and hᵏ·s ∈ ⟨E⟩, both by cofactors.
  - Gives `a ≠ 0 ∧ ab = 0 → a ≠ 0 ∧ b = 0`.
- **R4 Reduce every other atom modulo G**, then apply R0 again.
  - *Condition:* G is the basis of *this* case's equations.
  - *Proof:* p − NF_G(p) = Σ qᵢ gᵢ.
  - For display, keep whichever of p and NF_G(p) is shorter; both are exact on the case.
  - Pseudo-remainder variant only with an even power of a leading coefficient c, and `c ≠ 0` certified.
- **R5 Decide atoms.**
  - If NF is a constant, evaluate it.
  - If NF = ±Σ cᵢ sᵢ² with rational cᵢ > 0, recognised structurally (e.g. by square-free factorisation p = c·q²):
    - `≥` becomes true or false by the sign;
    - `≤ 0` (for +) or `≥ 0` (for −) gives the new equations sᵢ = 0, so go to R3;
    - the strict forms become false or `≠`.
  - *Proof:* the identity, plus the trivial sign of a square.
  - Removes `D′ ≤ 0` on `c = x²/3`.
- **R6 Drop implied ≠.**
  - Drop `w ≠ 0` if 1 ∈ ⟨G, w⟩, or if `w`'s sign is fixed by R2/R7.
  - *Proof:* 1 = Σ qᵢ gᵢ + q·w.
- **R7 Factor signs.**
  - Split an atom on p = κ·∏ fᵢ^{eᵢ} by the verified rules (2105.14183 App. C.1).
  - Drop it when the other atoms fix every factor's sign. Derive a factor's sign when p's sign and the other factors' signs are fixed.
  - *Proof:* factorisation identity and sign table.
- **R8 General implied atom (optional, budgeted).**
  - Drop atom a if (rest ∧ ¬a) is proven empty by the CAD checker.
  - If the budget runs out, keep the atom. That is safe: the form changes, correctness does not.
- **R9 Reduce the answer values modulo G.**
  - Numerators become normal forms; every denominator factor must be certified non-zero on the case (R6, or a ≠/strict atom).
  - *Proof:* as in R4.
- **R10 Branch combination.**
  - When the guard Γ (g ≠ 0, or g = 0 ∧ h = 0) is prepended to a sub-answer's case C, build the single conjunction Γ ∧ C and run R0–R9 on it. Never concatenate the texts.
  - A branch whose G = {1} or whose sign set is ∅ is deleted.
  - *Proof:* each rule's certificate, plus case-wise equivalence. The disjointness of the case list is unaffected, as in 2003.00740 Prop. 7.
- **R11 Merge cases with the same answer.**
  - Merge two cases when, after R0–R9:
    - their answers are identical as normalised expressions; and
    - their conditions are identical except for the sign set of one polynomial p.
  - Replace them with the union of the sign sets; drop the atom if the union is full.
  - *Proof:* distributivity. Disjointness from the other cases is automatic.
  - Wider merges, where the union is not a single conjunction, go to the minimisation of `compact-cases.md` with a CAD equivalence proof.

The "tidy" proof obligation then becomes a list of polynomial identities and sign-table facts, which can be checked by expansion. Only R8 and wide merges need CAD. Keep R8 optional because a wrongly dropped condition is exactly the RegularChains bug [read: 1902.04882, §4.1.1].

---

## (b) Sources I could not open (please bring)

1. A. Dolzmann, T. Sturm, "Simplification of quantifier-free formulae over ordered fields", J. Symbolic Comput. 24(2):209–231, 1997. Needed: §5.2 (standard simplifier), the Gröbner-simplification section and the atom normal form.
2. C. W. Brown, "Fast simplifications for Tarski formulas", Proc. ISSAC 2009, and "Fast simplifications for Tarski formulas based on monomial inequalities", J. Symbolic Comput. 47 (2012).
3. C. W. Brown, A. Strzeboński, "Black-box/white-box simplification and applications to quantifier elimination", Proc. ISSAC 2010.
4. C. W. Brown, F. Vale-Enriquez, "From simplification to a partial theory solver for non-linear real polynomial constraints", J. Symbolic Comput. 100 (2020), doi:10.1016/j.jsc.2019.07.020.
5. C. Chen, M. Moreno Maza, "Simplification of cylindrical algebraic formulas", CASC 2015, LNCS 9301.
6. A. Montes, M. Wibmer, "Gröbner bases for polynomial systems with parameters", J. Symbolic Comput. 45 (2010). Needed: the P-representation and Table 6 (coverage test). Also A. Montes, *The Gröbner Cover*, Springer 2018.
7. D. Kapur, Y. Sun, D. Wang, "A new algorithm for computing comprehensive Gröbner systems", ISSAC 2010; J. Symbolic Comput. 49/50 (2013).
8. C. Chen, O. Golubitsky, F. Lemaire, M. Moreno Maza, W. Pan, "Comprehensive triangular decomposition", CASC 2007, LNCS 4770.
9. A. Suzuki, Y. Sato, "A simple algorithm to compute comprehensive Gröbner bases using Gröbner bases", ISSAC 2006. K. Nabeshima, "A speed-up of the algorithm for computing comprehensive Gröbner systems", ISSAC 2007.
10. V. Weispfenning, "Comprehensive Gröbner bases", J. Symbolic Comput. 14 (1992); "Canonical comprehensive Gröbner bases", J. Symbolic Comput. 36 (2003).
11. I. Dillig, T. Dillig, A. Aiken, "Small formulas for large programs: on-line constraint simplification in scalable static analysis", SAS 2010.
12. C. W. Brown, "An overview of QEPCAD B", J. JSSAC 10(1), 2003; "SLFQ: simplifying large formulas with QEPCAD B", 2005.
13. C. Ballarin, M. Kauers, "Solving parametric linear systems: an experiment with constraint algebraic programming", ACM SIGSAM Bull. 38(2), 2004. W. Y. Sit, "An algorithm for solving parametric linear systems", J. Symbolic Comput. 13 (1992).
14. D. Lazard, F. Rouillier, "Solving parametric polynomial systems", J. Symbolic Comput. 42 (2007). R. M. Corless, D. J. Jeffrey, "Well… it isn't quite that simple", SIGSAM Bull. 26(3), 1992.
15. N. Phisanbut, PhD thesis, Bath 2011, ch. 8 (pseudo-remainder preconditioning). B. Buchberger, H. Hong, RISC report 91-06 (1991). G. E. Collins, "Quantifier elimination by CAD — twenty years of progress" (1998).
16. H. Iwane, H. Higuchi, H. Anai, CASC 2013, LNCS 8136 (logical formula simplification for the sign definite condition).
