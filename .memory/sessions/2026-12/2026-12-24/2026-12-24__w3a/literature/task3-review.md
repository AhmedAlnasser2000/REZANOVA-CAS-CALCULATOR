# Review of the task 3 researcher notes

Reviewer's file. Date: 2026-12-25. No repository file was changed; no cargo, npm or writing git command was run.

Tags:
- **[read: source §]**: I opened the source and read the place named.
- **[checked: script]**: I re-derived it with my own exact script (sympy), in `research/t3r-scripts/`.
- **[derived]**: my own argument, given in the text.
- **[memory]**: from background knowledge, not confirmed in a source this session.
- **[own judgement]**: an opinion.

My scripts (run with `research/venv/bin/python -I`):
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r1_common.py`: psc_j of (p, p′) as a Sylvester determinant; a copy of the engine's chain (`subresultant_prs`).
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r1_psc_chain.py`: the chain's leading coefficients against the determinants, defective chains included.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r1_maths.py`: the note's facts, formulas, worked examples and counterexamples.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r1_coincide.py`: what the guard proves when listed roots may meet inside a case.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r1_examples.py`: two concrete shapes the guard accepts wrongly.

---

# Note 1: multiplicity patterns (`multiplicity-patterns.md`)

## 1. Verdict

- **The note is reliable.** Every citation I opened says what the note claims. Every formula, example and counterexample I recomputed is right. I found no false statement.
- **One condition in the note carries more weight than the note shows.** Rule R2 (no nonzero tests when the counts add up to n) is proven only under the note's "assumption for all rules": the listed roots are pairwise distinct at every point of the case. The note states this assumption but treats it as given by the one-unknown answer. The engine does not promise it (its own comment in `root_cases` says formulas may meet inside a case), and the guard does not prove it. For degree 4 the rule can then accept a wrong pattern (§4.2).
- **The guard as coded matches R1 and R2**, with R3 only for e₁/n. Its "no solution" branch (the psc test) is sound, also for defective chains and when roots meet. Its "all real" branch has two gaps:
  1. counts that add up to **more** than n pass the guard and the case is written as empty (§4.1);
  2. it proves nothing about the listed roots being distinct, which degree 4 needs (§4.2).
- **Both gaps need a one-unknown answer that lists two formulas which are equal somewhere in a case.** I could not run the engine, so I do not know whether such an answer can occur with fewer than n roots. The second verifier (`verify_cad_outcome`) is a backstop either way. Both fixes are small (§4.4).

## 2. Citation table

| Claim in the note | Source | Result |
|---|---|---|
| Collins's delineability asks for ordered continuous root functions, exactly the real roots, and constant multiplicities | arXiv:2212.09309, Def. 2.1 (`papers/levelwise.txt`, lines 223–229) | Correct [read: Def. 2.1] |
| Order-invariance is stronger than sign-invariance | same, §2.4 (lines 246, 265–269) | Correct [read] |
| Analytic delineability is defined only on connected analytic submanifolds | same, lines 258–259, 618–619 | Correct [read]. This is the best support in the downloads for "only on connected sets" |
| Lazard delineability: same three things plus constant Lazard valuation | arXiv:1607.00264, Def. 2.10 | Correct [read]. Small point: the definition allows any subset S; connectedness enters in Thm. 5.1 |
| Prop. 2.11, valuation (v, m) on a section of multiplicity m | same, Prop. 2.11 and its proof | Correct [read]; the (v, m) form is in the proof, not the statement |
| Thm. 5.1: D, l, t valuation-invariant on a connected analytic submanifold ⇒ Lazard analytic delineable | same, Thm. 5.1 | Correct [read] |
| McCallum's theorem, via TTICAD | arXiv:1401.0645, Thm. 4 | Correct [read]. The paper says "connected submanifold", the note says "connected analytic submanifold"; harmless |
| m distinct roots ⇔ psc₀ … psc_{n−m−1} = 0 and psc_{n−m} ≠ 0 | arXiv:2301.00315, §1 (lines 91–94); arXiv:2303.02780, eqs. (2)–(3) | Correct [read] |
| Subresultants specialise correctly when the degree does not drop; Sturm remainders do not | arXiv:2303.02780, p. 6 (lines 297–305) | Correct [read] |
| Degree-4 closed forms, five cases; (3,1) against (2,2) by the discriminant of Sres₂ | arXiv:2303.02780, §3.1, cases 1–5 | Correct [read] |
| Degree 6–7 patterns with no such formula; Thm. 9 | same, §3.3, Thm. 9 | Correct [read] |
| Eight complete multiplicity structures of a quartic | arXiv:2412.20332, §1 | Correct [read] |
| Def. 2, Thm. 16, Def. 29–30, Thm. 31, eq. (11), Algorithm 1 | arXiv:2412.20332 | They exist where cited and are about what the note says [read: headings and statements; proofs not read] |
| Thm. 3.5: one chain of equalities and one inequation gives the complex multiplicity | arXiv:2301.00315, Thm. 3.5 | Correct [read: statement] |
| Degree principle, system form, half-degree principle | arXiv:1001.4464, Thm. 1.1, Remark 1.2, Thm. 1.3 | Correct [read] |
| Rank and signature of the Newton-sum matrix; Procesi's equivalence | arXiv:1001.4464, Thm. 2.6, 2.7 | Correct [read]. The note's remark that the paper writes "positive definite" where semidefinite is meant is also right |
| Orbit types; type of a fibre from the square-free factorisation | arXiv:2009.00847, Lemma 2.11 and lines 651, 689–703 | Correct [read] |
| Colin, Faugère–Rahmany, Faugère–Svartz as refs [7], [15], [17] | arXiv:2009.00847, reference list | Correct [read] |
| Equivariant sets: empty or a point with at most 2d − 1 distinct coordinates | arXiv:1806.08121, abstract | Correct [read] |
| arXiv:2306.03855 §2.2 on orbit types | arXiv:2306.03855 | The paper does represent an orbit "of type λ" by one point [read: line 194]; I did not check the section number |
| Collins's theorem: constant degree and constant number of distinct complex roots on a connected set ⇒ delineable, multiplicities included | tagged [memory] by the note | Still [memory]. I know it the same way (Collins 1975; Arnon–Collins–McCallum 1984) and found no copy of the statement in any downloaded paper. Nothing in the guard depends on it; only the optional "larger alternative" in §7 does |

No citation is wrong. Nothing is tagged [read] that was not read, as far as I can tell.

## 3. Maths checks

All with my own code, not the researcher's.

- **F1** (deg gcd(p, p′) = d ⇔ psc₀ … psc_{d−1} = 0, psc_d ≠ 0): 0 failures on 153 polynomials, every structure of degree 2–6 three times. [checked: `r1_maths.py` 1]
- **F2, the key fact** (k distinct real roots; all real ⇔ psc₀ = … = psc_{n−k−1} = 0): 0 failures on the same 153. The note's proof is correct. [checked: `r1_maths.py` 1] [derived]
  - **A point the note does not make, and the guard needs:** F2 stays sound when the list over-counts. If two listed roots meet at a point, the point has k′ < k distinct real roots. All real there means psc₀ … psc_{n−k′−1} = 0, which includes psc₀ … psc_{n−k−1} = 0. So "some psc_j ≠ 0, j < n − k" still excludes it. The "no solution" branch needs only "the list holds every real root". [derived]
- **F3** (all real with l distinct ⇒ leading minors D₁ … D_l > 0, the rest 0): 0 failures on 84 all-real polynomials, degree 2–6, with the Newton-sum matrix. [checked: `r1_maths.py` 6]
- **Specialisation** for a monic quartic: 0 failures at 80 points. [checked: `r1_maths.py` 2]
- **"The nonzero tests are unnecessary when the counts add up to n" (F4, R2).** True when the listed roots are pairwise distinct at the point: the lower bounds then add up to deg p. [derived] It is not true without that; see §4.2. The old rule (b) with its nonzero tests had the same hole, so dropping them lost nothing.
- **Closed formulas** (§6.2), all confirmed as identities [checked: `r1_maths.py` 3]:
  - cubic (2,1): r = (e₁e₂ − 9e₃)/(2(e₁² − 3e₂)); the denominator is −psc₁;
  - quartic (3,1): r = (e₁e₂ − 6e₃)/(3e₁² − 8e₂); the denominator is −psc₂ and equals 3(u − v)² on the stratum;
  - quartic (2,2): 3e₁² − 8e₂ = 4(u − v)², and p is the stated square;
  - quartic (2,1,1): the long formula gives the double root; σ and π give the cofactor; the denominator is exactly psc₁, which is −2(v² − 4w)(u² − uv + w)² on the family, so it is nonzero exactly where the pattern is (2,1,1) or (2)+pair;
  - e₁/n: the derivative of order n − 1 is identically 0 and the n-th is n!, for n = 2, 3, 4. The three quartic conditions reduce to 3e₁² = 8e₂, e₁³ = 16e₃, e₁⁴ = 256e₄.
- **Worked examples** [checked: `r1_maths.py` 4]: psc₀ = −D₃ and psc₁ = −2(a² − 3b) for Vieta; p′(r) = −9D₃/(4(a² − 3b)²); p″(r) as stated; the psc's of T⁴ + aT² + b, of (T² + u)², of T³ − a and of its variant. All as in the note.
- **The cusp curve** p = T³ − 3s²T + 2s³ = (T − s)²(T + 2s): psc₀ ≡ 0, psc₁ = −18s² (the note's 6u with u = −3s²). [checked: `r1_maths.py` 5]
- **The index switch:** at s = −2, −1 the double root is the smaller root; at s = 1, 2 it is the larger. So a numbered double root changes its number between the two parts, with the psc pattern and k constant. Correct. [checked: `r1_maths.py` 5]
- **The degree ≤ 4 table and the necessity claims** (§2.3–2.4): I re-derived each row by hand from F1 and F2 and agree. The researcher's `t2_patterns.py` reproduces the note's numbers when run. [derived]

## 4. Fit to the code and the hard rules

Read: `symmetric.rs` (working tree, `root_cases`, `multiplicities`, `by_derivatives`, `pattern_holds`, `principal_coefficients`), `parameters/surd.rs`, `algebra/recursive.rs` (`subresultant_prs`, `pseudo_remainder`, `next_h`), `parameters/mpoly.rs` (`fraction_of`), `systems/verify.rs`.

### 4.0 What matches

- **R1** is `pattern_holds` with counts below n: it tries psc₀, psc₁, … below n − k and accepts on the first one proven nonzero on the case. Numbered roots are allowed. [read]
- **R2** is the other branch: each root of count ≥ 2 must be a formula, and p^(j)(r) = 0 on the case for j < count. No nonzero test, no test for simple roots. The code also asks j = 0 for every formula, which is stricter than R2 and harmless. [read]
- **R3** is coded only for e₁/n. The other formulas of §6.2 are not coded, so a numbered multiple root in (2,1), (3,1), (2,2) or (2,1,1) refuses. That is safe. [read]
- **R0** is stricter in the code: a quadratic with one root must still prove e₁² = 4e₂ on the case. Safe; it can refuse where the note says no check is needed. [read]
- **Hard rules.** The sample only proposes the pattern; a proof on the whole case decides. The order psc₀, psc₁, … is a fixed choice among exact tests. Work is counted by ticks. No outside crate. The outcome is marked `by_cad`, so `verify_cad_outcome` checks it independently (cell by cell, then a second decomposition in another order). [read: `systems/verify.rs` lines 84–88] I did not read that verifier itself.

### 4.1 The psc's taken from the chain: sound, also when the chain is defective

- The engine's chain is Brown's: each member is, up to sign, the subresultant S_{d−1}, where d is the degree of the member before it. [read: `subresultant_prs` and its doc comment]
- **Regular step** (the member has degree d − 1): its leading coefficient is ±psc_{d−1}. [checked]
- **Defective step** (the member has degree j < d − 1): its leading coefficient L is not psc_j. The relation is L^δ = ± psc_j · psc_d^(δ−1) with δ = d − j, and the psc's strictly between are identically zero. [checked: `r1_psc_chain.py`, 16 families of degree 3–6, among them T³ − a, T⁴ + aT + b, T⁴ + a, (T − u)⁴ + aT + b, T⁵ + aT + b; 0 failures]
- **Consequence:** L ≠ 0 at a point ⇒ psc_j ≠ 0 at that point. That is the direction the guard needs. The other direction can fail (psc_j ≠ 0 but psc_d = 0 gives L = 0), which only causes a refusal. [derived] Random points confirm: no point with L ≠ 0 and psc_j = 0 in 300 tries per member. [checked]
- **The doc comment of `principal_coefficients` is slightly wrong:** "psc_j is the leading coefficient of the chain's member of degree j" holds only up to the factor above. It should say "nonzero only where psc_j is nonzero". [own judgement]
- **Non-monic input.** `principal_coefficients` takes only the numerator of p. When the e-values are fractions in the letters, the numerator is D·p with D a polynomial in the letters. Every psc of (Dp, (Dp)′) is a power of D times the psc of (p, p′), so a nonzero value still proves psc_j(p, p′) ≠ 0 there. [checked: two non-monic families in `r1_psc_chain.py`] [derived]
- **e-values with radicals or algebraic numbers:** `fraction_of` returns nothing, the list of psc's is empty, and the branch refuses. Safe. [read]

So the "no solution" branch is sound relative to one thing only: the one-unknown answer lists every real root of p at every point of the case.

### 4.2 Soundness problem 1: counts that add up to more than n are written as "no solution"

- `multiplicities` returns nothing when two formulas meet at the sample. `root_cases` then calls `by_derivatives`, which counts each formula on its own. Two formulas that meet at a root of multiplicity m both get m. [read: lines 302–309, 412–415, 497–528]
- `pattern_holds` sends only "sum < n" to the psc branch. A sum above n runs the derivative tests, and they pass when both formulas are that root on the whole case.
- `root_cases` then writes points only when the sum equals n, and an empty set otherwise. [read: lines 321–338]
- **Shape:** p = (T − u)⁴ on a case where the answer lists two formulas that are both u there (for example u and u + w on w = 0). Counts (4, 4); every test passes; the case is written as empty. The truth is the solution x = y = z = t = u. [checked: `r1_examples.py` (B)]
- This is a wrong "no solution", the dangerous kind. It existed before the working-tree edit (the old code also wrote an empty set for any sum other than n); the new guard does not close it.
- **I do not know that it can be reached.** It needs a one-unknown answer with fewer than n formulas, two of them equal on a whole case.
- **Fix:** refuse when the sum is above n. One line in `pattern_holds` (or in `root_cases` before it).

### 4.3 Soundness problem 2: the "all real" branch assumes the listed roots are distinct on the case

- The counting argument (F4, R2) needs the listed roots to be pairwise distinct at every point. The guard does not prove that. The engine's comment at the top of the loop in `root_cases` says formulas may meet inside a case ("where two of them meet as well").
- I enumerated every way listed roots can meet, for each count pattern with fewer than n roots, keeping only what the guard proves (each multiple root has at least its count; the list is the set of all real roots). [checked: `r1_coincide.py`]
  - **n = 2 and n = 3: no wrong acceptance is possible**, whichever roots meet.
  - **n = 4, counts (3,1): none.**
  - **n = 4, counts (2,2):** if the two double-root formulas meet, the truth may be one double root and a non-real pair, while the answer writes that value four times.
  - **n = 4, counts (2,1,1):** three ways.
    - All three meet: the truth may be a double root and a non-real pair.
    - The two simple roots meet: the truth may be (3,1) while the answer writes (2,2).
    - The double root meets a simple one: the truth may be (2,2) while the answer writes (3,1).
- **A concrete instance of the first:** p = (T − u)²((T − u − w)² + 1 − w²), list [u, u + w], case {w = 0 or w = 1}.
  - At w = 1, p = (T − u)²(T − u − 1)², pattern (2,2).
  - p and p′ vanish at both formulas on the whole case, so every test of the branch passes.
  - At w = 0, p = (T − u)²((T − u)² + 1): no real solution, but the answer would write (u, u, u, u). [checked: `r1_examples.py` (A)]
- **Reach.** As in 4.2, it needs a case whose list has formulas that meet somewhere in it. With numbered simple roots of p itself the danger is smaller, since a numbered root exists only where enough distinct roots do, but a mixed list is not safe in general. [derived]
- **Backstop.** A wrong point here does not satisfy the original rows, so the independent verifier should reject it. But the guard is meant to be a proof by itself, and the note says it is one.

### 4.4 Smaller points

- **Definedness.** `surd.rs` says at its head: "All of it is for values that exist: a proof asks `Under::defined` first." `Value::of` reads n/d as n·d, so `Under::zero` can be proven at points where d = 0. `pattern_holds` never asks `defined` for a formula root. This is sound only if the one-unknown answer's conditions already make every listed formula defined and real on its case, and if e₁ is defined on the case of the e-system. Both are likely, neither is checked here. One call to `case.defined` per formula would close it. [read] [own judgement]
- **The automatic tests for e₁/n** (orders n − 1 and n) are still run for order n − 1. They are identically zero, so they cost almost nothing. [read]
- **Changes 1–3 proposed by the note are in the working tree; 4 and 5 are not.** Change 5 (the number of points should be n!/∏mᵢ!) would not catch either problem above.

### 4.5 Suggested repairs [own judgement]

1. Refuse when the counts add up to more than n (problem 1).
2. For n = 4 with counts (2,2) or (2,1,1), prove distinctness or avoid needing it:
   - **Best when every listed root is a formula: prove Vieta on the case.** Show e_j of the written multiset equals e_j for j = 1 … n with `Under::zero`. Then p = ∏(T − rᵢ)^mᵢ at every point, whether or not formulas meet. It needs n proofs, about as many as the derivative tests, and it replaces them. It is the natural certificate for a symmetric system, and the note does not mention it.
   - Otherwise prove `Under::nonzero(rᵢ − rⱼ)` for the pairs the enumeration names, or refuse.
3. Ask `case.defined` for each formula root.
4. Correct the doc comment of `principal_coefficients`.

## 5. What the note missed

- That R2's soundness rests on distinct listed roots, and that degree 4 is where it bites (§4.3). The note lists the assumption but calls R2 "sound" without it as a proof duty.
- That F2 and R1 do **not** need distinct listed roots (§3). This is why the "no solution" branch is the safe one.
- The Vieta identity as a certificate (§4.5).
- The chain against the determinants. The note speaks of psc_j throughout; the code reads leading coefficients of chain members, which differ in defective steps (§4.1). The result is sound, but nobody had checked it.
- Counts adding up to more than n (§4.2).
- The definedness contract of `Under` (§4.4).

## 6. Sources still worth bringing

Only one matters for what is coded:
- **Basu, Pollack, Roy, *Algorithms in Real Algebraic Geometry*, the structure theorem for subresultants** (Ch. 8), or Brown–Traub 1971 / Brown 1978 ("The subresultant PRS algorithm"). It gives the relation between a defective member and psc_j that §4.1 confirms only by computation. With it, the doc comment of `principal_coefficients` can cite a theorem.

Needed only if the optional "read every cell and group by pattern" alternative is ever built:
- Collins 1975 (LNCS 33), Theorem 1, or Arnon–Collins–McCallum 1984, for delineability from a constant number of distinct roots on a connected set. The note and I both have it from memory only.

The rest of the note's list of 19 is background. None of it would change the rules.

---

# Note 2: hidden linear equations from a block-order basis (`hidden-linear-block.md`)

My scripts for this note:
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r2_hidden.py`: block bases of E1–E5, membership, the branch g ≠ 0 at sample points, coefficients against the ideal.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r2_chain.py`: my own model of the g = 0 chain of the step as now coded.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r2_small.py`: the odd-power example of §2.3.

I used sympy only (a product order built from two degree-reverse-lexicographic blocks). I did not use Singular, so the note's Singular-only results are marked below as not re-derived. The engine was not run.

## 1. Verdict

- **The note is sound and its rule (a) is right.** Every citation I opened matches. The examples, the lemma and the branch rules check out with my own code.
- **One small false sentence** (§2.3): at (a, b) = (−2, 1) the system E3 with x > 0 has no solution. The even power keeps nothing; it does not "keep exactly the true point (0.8, −0.6)". The point of the example stands: the odd power keeps the wrong point (−0.8, −0.6). [checked: `r2_small.py`]
- **One statement is more cautious than needed** (§1.3 and §6): the letter coefficient of a non-leading unknown cannot lie in the ideal either, when the basis is fully reduced (§3 below).
- **The code is sound for your question (1), and the g = 0 chain ends in my model for question (2).** The cycle the note found is closed by the two guards now in the code. What remains is cost and leftovers, not correctness (§4).

## 2. Citation table

| Claim in the note | Source | Result |
|---|---|---|
| Kalkbrener's theorem in Suzuki–Sato's form | arXiv:2404.13514, Thm 3.1 | Correct [read] |
| One element per minimal leading monomial (Kapur–Sun–Wang); any with that monomial (Nabeshima) | same, Thm 3.5 | Correct [read] |
| Algorithm steps 2.4, 2.6.3, 2.6.5; termination by growing letter ideals | same, Alg. 4.1, Thm 4.2 and its proof | Steps are as cited [read]; I read the proof only where it names the steps |
| Generic stability; the product Δ of denominators | arXiv:2611.39419, Prop. 2.6 and proof | Correct [read] |
| Comprehensive system as triples (G, N, W); the order ≺x,a compares the unknown part first | arXiv:1206.0181, §2, Def. 1 | Correct [read] |
| Wu–Ritt well-ordering principle; initial; ordering | arXiv:2604.14912, Thm 5, Defs. 2 and 5, Example 1 | Correct [read: statement of Thm 5 and the headings] |
| "solutions satisfying B(U) = 0 are obtained through adding B(U) = 0 to the system" | arXiv:1406.0599, §1 (line 85) | Correct, the quotation is exact [read] |
| Saturated ideal, quasi-component, regular chain | arXiv:1002.4784, §2 | Present where cited [read: lines 37, 214] |
| Tang–Xia stability paper withdrawn "due to a crucial error in a proof" | arXiv abstract page 1110.6275 | Correct [read] |
| Gröbner walk benchmarks are mixed | arXiv:2503.09254, Table 2 | The table exists [read: line 330]; I did not read the numbers |
| Bayer–Galligo–Stillman and Fortuna–Gianni–Trager as classical sources; Gianni 1987 | arXiv:math/0608019 refs. 5, 8; arXiv:math/0601674 refs. | Correct [read]. The paper with Bayer and Galligo is indeed with Stillman |
| Saturation and Zariski closure; Rabinowitsch; the splitting I = (I : g^s) ∩ (I + ⟨g^s⟩) | tagged [memory] by the note | Still [memory]. I know both as standard and true; no copy was opened. Soundness of the step does not use them |

Nothing is tagged [read] that I found unread. The earlier note's results are used as [secondary] and I did not re-open that note.

## 3. Maths checks

- **Block bases of E1–E5 and E4′** agree with the note, element for element. [checked: `r2_hidden.py` 1]
  - E1: {x² − a⁴, a⁴x − b⁴, b⁴x − a⁸, a¹² − b⁸}.
  - E4: the two affine elements and the letter relation (a² ± b² ± c²) product.
  - Degrevlex shows no affine element with a letter coefficient in E1, E2, E4, E4′, E5. It shows one in E3.
- **Every hidden element is in the ideal of the rows** (it reduces to 0 modulo the degrevlex basis). [checked: same]
- **E5:** a⁵x − ab⁴ is in the ideal; a⁴x − b⁴ is not. So an element must never be divided by a letter factor. [checked: `r2_hidden.py` 2]
- **Branch g ≠ 0.** At 305 sample points with g ≠ 0 (202 for one unknown, 103 for two), the real solutions of the rows equal the points x = −h/g that satisfy every substituted row. 0 mismatches. [checked: `r2_hidden.py` 3]
- **Branch g = 0** needs no computation: with g = 0, the element g·x + h = 0 is the same statement as h = 0, and every row is kept. [derived]
- **The lemma (unknowns first), §1.3.** The proof is correct: in this order the leading monomial has the largest unknown-degree, so every divisor used on an element of unknown-degree ≤ 1 has unknown-degree ≤ 1. [derived] I did not repeat the window test; the researcher's output file shows the table as printed in the note. [read: `hl_lemma3.out`]
- **A stronger fact than the note states.** In a fully reduced block basis, the letter coefficient g of a term g·t (t an unknown, any unknown) is never in the ideal. [derived]
  - Reason: I ∩ Q[A] is generated by the basis elements free of unknowns. If g were in it, the leading monomial m of g would be divisible by a leading monomial of one of them, and then the term m·t of the element would be reducible.
  - The note proves this only for the leading unknown and says another unknown's coefficient "may lie in I".
  - Check: 0 of 162 (element, unknown) pairs from random systems, and none in E1–E5. [checked: `r2_hidden.py` 4]
  - A coefficient can still lie in the radical, as a⁴ does in the note's E1 trace. That is what the code's "not implied by the conditions" test is for.
- **Not re-derived:** the saturation comparisons of §2.2 (J against J : g^∞), the timings of §4, and the Singular cofactors. None of them carries the soundness of the step.

## 4. The code: `with_hidden_linear` and its use

Read: `linear_unknowns.rs` (working tree, whole file), the test in `systems/tests.rs`, the doc comments of `cover.rs::certified_basis_in`, `execution.rs::capped`, the head of `prover.rs::implies`.

### 4.1 Question (1): is adding the elements as rows sound? Yes

- **Same solution set.** [read] [derived]
  - The inputs are equation rows with constant denominators and the problem's `Equal` conditions. Every solution of the problem satisfies all of them.
  - The certified basis is rebuilt over the rationals from those inputs (`rebuild` follows the recipe over ℚ), so each element is a polynomial combination of them. [read: doc comment of `certified_basis`; I did not read `rebuild`]
  - So each added row holds at every solution, for every value of the letters, also where its coefficient vanishes. Adding it changes nothing.
  - Leaving out rows with denominators, and rows that are not equations, only makes the ideal smaller. That is safe.
- **The branches cover every point.** [read] [derived]
  - Branch g ≠ 0: the chosen row is dropped and x = −h/g goes into every other row and condition, the original rows included. On g ≠ 0 the dropped row says exactly x = −h/g.
  - Branch g = 0: the chosen row becomes h = 0, every other row stays, and g = 0 becomes a condition.
  - g ≠ 0 and g = 0 together are all letter values. This is the note's rule (a) 5–6.
- **Skipping an element is always safe**, so the "g = 0 not implied" filter and the "not an input row" filter cannot make an answer wrong. [derived]
- **The outcome is built on the original problem** (`case_outcome(store, original, …)`) and marked `by_cad`, so the independent verifier checks it against the original rows. [read]
- **One thing I did not check**, and the note did not either: in branch g ≠ 0 the rows keep the denominator g after `store.substitute`. For equations and ≠ that is harmless. A condition that is an inequality and contains x would need the sign of g for odd powers. This path existed before the hidden rows; the hidden rows only send more problems through it.

### 4.2 Question (2): can it loop or blow up?

- **It does not loop in my model.** [checked: `r2_chain.py`]
  - I followed the g = 0 branch at every level, with the weakest reading of "implied" (only a condition literally present). A weaker test gives longer chains.
  - E1, E5 and E3 end after 2 branchings; E4′ and E4 after 4. Each ends with "no linear row and no hidden row", which hands the sub-problem to the decomposition.
- **Why it ends in general.** [derived]
  - A g ≠ 0 branch removes an unknown.
  - A g = 0 branch that takes an explicit row replaces it by h, which has one unknown fewer. That can happen only finitely often.
  - A g = 0 branch from a new basis has g outside the ideal of rows and conditions (§3), and g then enters the next basis as a condition. The ideal grows strictly, which can happen only finitely often.
  - `implies` answers yes for a condition that is literally present, so the same g is not offered twice by the hidden step. [read: `prover.rs` lines 211–215]
- **Wasted branchings remain.** `choose` has no "g = 0 already implied" test. Hidden rows stay in the sub-problem as ordinary rows, so a later level can pick a row whose g is already zero by the conditions.
  - E4′ step 3 picks c⁴·x with c⁴ = 0 already a condition. E4 step 3 picks g = a⁴ + b⁴ − c⁴ with b⁴ = 0 and a⁴ = c⁴ already conditions. [checked: `r2_chain.py`]
  - The g ≠ 0 branch is then empty. It is still decided as a problem of its own, which costs work but not correctness.
  - Fix: the same `implies` test in `choose` for a non-numeric g (then take the g = 0 side only), or drop it from the candidates.
- **Blow-up.** [read] [own judgement]
  - Each basis is capped at 200 million units, and past the cap the step returns nothing and the decomposition decides the problem whole. But the units spent are still charged to the problem's own budget (`capped` narrows the budget; it does not refund).
  - Every nonlinear system with letters, two or more polynomial equation rows and no explicit linear row now pays for a block basis before the decomposition starts. The block basis always contains the letter relations, which can be much larger than the rows (degree 3n against n in the note's family).
  - A work stop inside a branch is a stop of the whole problem (`?`), not a fall back to the decomposition.
  - So the risk is not a wrong answer. It is a problem answered today that now stops, or is answered in a different form. I could not measure this. It needs a run of the recorded problems.

### 4.3 Question (3): what the note says that the code misses

| Note | Code | Matters? |
|---|---|---|
| Rule 1: `Equal` conditions among the basis inputs | Done | — |
| Rule 3: skip g that reduces to 0 modulo the basis | Replaced by "g = 0 not implied by the conditions" (`implies`) | Fine. By §3 a reduced basis never offers g in the ideal, so the note's test would never fire. The code's test is the useful one (it can catch g in the radical) |
| Rule 3: only elements of total unknown-degree 1 | Not done. Any element linear in some unknown with a letter coefficient is added (E2's b·x + y³ − a·y would be) | Cost only. `choose` declines it, but it stays as a row in every sub-problem |
| Rule 3, optional: skip g in the radical by the Rabinowitsch test | Not done | Cost only (an empty g ≠ 0 branch) |
| Rule 4: rank by the square-free part of g | Rank is degree and term count of g itself | Shape of the answer only |
| Rule 5: g ≠ 0 written with g's square-free part | Written with g (a⁴ ≠ 0, 2b⁴ ≠ 0) | Display only; decision 15's stored forms |
| Rule 5: even powers of g for inequalities | Symbolic substitution, denominators left to the deciding code | Not checked by anyone (see 4.1) |
| Rule 7: never divide the element by a letter factor | Elements are taken as the basis gives them | Fine [read]. I did not check that `reduced_over_q` only scales by numbers |
| §6 point 2: skip a pair (element, unknown) whose g is already zero | Done where hidden rows are made; not in `choose`, which picks among them later (my finding, not the note's) | The wasted branchings of 4.2 |

### 4.4 Leftovers in the working tree

- `eprintln!("ZZH hidden rows found: …")` in `with_hidden_linear` (line 294). It must go before a commit.
- Two ignored tests `zz_e4` and `zz_circle` in `systems/tests.rs` that only print. Either make E4 a real test or remove them.
- The test `hidden_linear_equations_come_from_a_block_order_basis` covers E1 at four letter points and the circle (E3) at two. It accepts `Tested` as well as `Proven` for the circle. It has no case where the g = 0 branch carries a whole family (E5), and none with no solution on g ≠ 0 but one on g = 0 beyond E1 at (0, 0). E5 at (0, 1) with answer {0} would be a good addition, since it is the case that a wrong division by a letter factor loses. [own judgement]
- The equality test against the input rows (`inputs[..rows_only].iter().any(|i| i == element)`) is exact. An element that equals a row up to a number factor is added again. Harmless.

### 4.5 Fit to the hard rules

- Exact: yes; every element is in the ideal and both branches are kept.
- No partial answer: a refusal anywhere returns nothing and the problem is decided whole.
- No heuristic decides an answer: the rank only chooses among exact, equivalent splittings.
- Work limits: the cap is in units of work. See 4.2 for what the cap does not cover.
- No outside crate; independent check by the decomposition's verifier.

## 5. What the note missed

- The false sentence in §2.3 (verdict above).
- That reducedness protects every unknown's coefficient, not only the leading one (§3). This makes its rule "skip g that reduces to 0" empty, and shifts the real work to the "implied by the conditions" test.
- That hidden rows live on as ordinary rows in sub-problems, where `choose` applies no such test (4.2).
- That the cap does not refund work, so the hidden step can turn an answered problem into a stopped one (4.2).
- It says rational relations after substitution were not checked. They still are not.

## 6. Sources still worth bringing

None is needed for soundness, which rests on ideal membership alone. Useful only as references for the Guide or the design text:
- Cox, Little, O'Shea, *Ideals, Varieties, and Algorithms*, Ch. 3 §1 (elimination ideal from a block order) and Ch. 4 §4 (saturation). The step's doc comment could cite the elimination theorem for "the block order keeps the letters out of the leading terms".
- Kalkbrener 1997 and Suzuki–Sato 2006, the originals behind the restatement used.

---

# Note 3: numbered-root conditions (`numbered-roots.md`)

My scripts for this note:
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r3_pairs.py` (output `r3_pairs.out`): my own candidate model for both letter orders, deliberately larger than the engine's; the note's point pairs; an independent random search.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r3_strict.py`: the same with Lazard's projection proper (leading and trailing coefficients only).
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r3_which.py`: which candidate separates a pair.
- `/tmp/claude-0/-home-user-REZANOVA-CAS-CALCULATOR/801bfb58-7271-5d86-9fc6-3b12c2e46f7e/scratchpad/research/t3r-scripts/r3_table.py`: both case tables of problem 1, and the per-cell statement of Q3.

The engine was not run. Downloads were read as text only.

## 1. Verdict

- **The four main problems are confirmed.** With my own code, each of the note's point pairs has the same sign on every candidate of both letter orders and a different number of solutions. The model matches the code where it matters (§4.1).
- **Q3 is sound, but one condition is missing from the note's list.** "b ⋛ r_k has one truth value per cell" holds only when the letter of the root (b) is the inner letter of the checker's decomposition, after every other letter of f. Holding f in the projection is not enough. The checker ranks the letters' order itself, so this must be fixed when the condition kind is built (§4.2).
- **One overstatement** in the short answers: "the order with that letter last always works". The lemma of §1.6 proves only that no two cells of one stack collide; §1.6 itself says "almost always".
- **The display advice is good.** Two cautions in §4.3.
- No citation is wrong.

## 2. Citation table

| Claim in the note | Source | Result |
|---|---|---|
| Definition of projection-definable; solution formula from signs of projection factors | arXiv:2410.05471, §4.1 (lines 457–460) | Correct, the quotation is exact [read] |
| Extended atom `var relop _root_k F`; negative index counts from the top | Tarski source `formula.h`, `TExtAtomObj` (lines 148–174, 192–195) | Correct [read] |
| A missing root counts as +∞ (k > 0) or −∞ (k < 0) | same, `detTruth` | Correct. With k beyond the count the code returns "var < root"; with a negative index beyond the count it returns "var > root" [read] [derived] |
| Tarski counts at most one root at the point, so probably distinct roots | same | The inference is reasonable; the code takes three counts and does not say how the caller counts [read] |
| Indexed root expression, undefined where missing | arXiv:2411.03070, Def. 5.1; arXiv:2512.14269, §2 (lines 151–154, ⊥) | Correct [read] |
| Three ways to remove indexed roots; augmented projection "yields a CAD that is projection definable"; "smaller encodings" | arXiv:2411.03070, §5.2 (lines 695, 713) | Correct [read] |
| Strzeboński's roots are "ordered by the increasing value and counted with multiplicities" | arXiv:1405.4925, §2 (line 160 of the raw text) | Correct [read] |
| Thom ordering rule | arXiv:1609.02879, Proposition 4 | The proposition is there with this content [read: statement] |
| Maple QuantifierElimination gives extended Tarski formulas | arXiv:2302.06814 (line 230) | Correct [read] |
| The engine counts distinct roots ascending; an index beyond the count is undefined | `cad/fiber.rs` (`fiber_roots` doc comment), `cad/region.rs` `bound_at` (lines 451–457) | Correct [read] |
| Mathematica's Root indexing and output forms | Wolfram documentation through a documentation tool | Not re-opened by me; taken as the note states it |
| Hong 1992, Brown 1999/2001, Collins 1975 p. 144 | tagged [secondary] by the note | Still secondary. Nothing built depends on their exact wording |

## 3. Maths checks

- **The point pairs** [checked: `r3_pairs.py`, `r3_strict.py`]. "Same signs" below means on every candidate of both orders together.

  | Problem | Pair | Same signs, Lazard candidates | Same signs, my larger set | Solutions |
  |---|---|---|---|---|
  | 1. x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b | (1, 2), (2, 3/2) | yes (10 candidates, the note's list exactly) | yes | 0 and 2 |
  | 2. x³ − 3x + 1 = 0 ∧ a − b < x < a + b | (−2, 4), (−2, 7/3) | yes (15) | yes (19) | 3 and 1 |
  | 3. (x − a)(x − 2a)(x − 3a) + 1 = 0 ∧ x > b | (2, 4), (2, 6) | yes (11) | yes | 2 and 0 |
  | 3, far field | (a, a/2), (a, 5a/2) and (a, 3a/2), (a, 7a/2) at a = 10, 100 | yes | yes | 3 and 1; 2 and 0 |
  | 4. x³ − 3x + 1 = 0 ∧ (x − a)² < b | (0, 1), (0, 4) | yes (10) | no: b − 1 separates them | 1 and 3 |
  | x³ − 3x + a² = 0 ∧ x > a − b | (−1/2, −7/3), (−4/3, −2) | yes | no: a + 1 separates them | 0 and 2 |
  | x³ − 3x + 1 = 0 ∧ x > a + b | (0, 2), (0, 1/3) | yes | no: b − 1 separates them | 0 and 2 |
  | x³ − 3a²x + a³ = 0 ∧ x > b | (1, 2), (1, 1/3) | yes | yes | 0 and 2 |
  | x³ − 3x + 1 = 0 ∧ a < x < b | (0, 2), (0, 1/3) | yes | yes | 2 and 0 |

  - "My larger set" adds every coefficient (not only the leading and trailing ones) and every psc. Lazard's projection, which the engine uses, does not hold those extra polynomials, so the three "no" entries do not weaken the note for this engine. The polynomials b − 1 and a + 1 come only from middle coefficients. [checked: `r3_which.py`, `r3_strict.py`]
  - Even with the larger set, problems 4 and x > a + b still have other conflicting pairs on the union of both orders (4 and 3 signatures in 700 random points). So "every order fails" holds for them also under a McCallum-style projection. For x³ − 3x + a² = 0 ∧ x > a − b my larger set showed no conflict in 700 points; that problem fails only under Lazard's candidates. [checked: `r3_pairs.out`]
  - Problems 1, 2 and 3 are the robust ones: the same pairs conflict under both models.
- **My independent search** (700 random rational points per problem, grouped by signature) finds conflicts in each order and on the union for problems 1–4, and none for the control x³ − 3x + a = 0 ∧ x > b. The control's known conflicts in order (a, b) need small b with |a| < 2, which my coarse sample missed; the search is a lower bound only. [checked]
- **Both case tables of problem 1** (§2.4): 2 800 exact points, 300 of them on R = 0. The numbered-root table is wrong 0 times. The sign table with D, R, b − a, b + a is wrong 0 times and always has a row. The row "no solution ⟺ b ≥ the largest root" holds for every a tested. [checked: `r3_table.py`] The D = 0 rows cannot be sampled at rational points; I did not check them.
- **The lemma of §1.6** is correct as stated: a candidate of degree ≤ 1 in the inner letter has at most one section over a base cell, and its sign tells the side. [derived] It says nothing about two cells in different stacks whose base cells share all outer signs. So "always works" in §0 is not proven.
- **"Never strictly necessary"** (§1.5): correct. The condition is first-order definable, so its set has a sign description. [derived] I did not re-run the Thom and Sturm checks or the cost table.
- **Not re-derived:** the random screens (60 and 83 problems), the cost table of §1.5, and the three-letter rows.

## 4. Fit to the code and the hard rules

Read: `cad/conditions.rs` (`sign_cases`, `root_counting`), `cad/cases.rs` (`by_cad`, `newly`, `in_order`, `signed`, `by_root_counting`), `cad/letter_order.rs`, `cad/projection.rs` (module comment), `cad/region.rs` (`bound_at`), `cad/fiber.rs` (`fiber_roots`), `cad/prove_region.rs` (module comment, `prove`, `prove_within`), `cad/answer_polys.rs` (module comment).

### 4.1 Does the note's candidate model match the code? Yes, on the safe side

- **Candidates.** `sign_cases` takes the decomposition's projection basis of the letter levels and nothing else. [read: `conditions.rs` lines 145–163] The note's list (projection factors, the problem's letter polynomials, the root-counting polynomials and their projection) is that set.
- **The basis is square-free and pairwise coprime, not necessarily irreducible.** [read: `projection.rs`] The note and I use irreducible factors, which can only separate more. A conflict in the model is a conflict in the code.
- **Equational constraint.** The engine may project less; the note adds the unreduced projection. Again the model is the larger set.
- **Root-counting polynomials.** `root_counting` takes the leading coefficients of the chain members of degree 1 … d − 2 for every atom of degree ≥ 3, and `by_root_counting` decomposes with them beside. [read] The model takes the psc's; by the identity checked for note 1, a chain member's leading coefficient has no factor outside those psc's.
- **Groups.** The code groups cells by the whole answer, the note by the number of solutions. The code's groups are finer, so it has at least the note's conflicts.
- **Orders.** `newly` tries the best order, then the others within 500 million units, each with signs first and root-counting polynomials second, then refuses. [read: `cases.rs`] With two letters that is both orders, as the note assumes.
- **The order "lowest degree first"** only chooses among conditions that work. It cannot create or remove a conflict.
- **What the model cannot tell:** whether the engine reaches this code for these problems at all. `by_cad` first tries today's bounds, and refuses to `newly` only when a case is "bounded by a root of degree ≥ 3 in the other parameters". Problems 1–4 should take that path, but only a run shows it. The note says so itself (its caveat 6). The last problem of the table (a < x < b, constant roots) may be answered by today's bounds, as the note also says.

### 4.2 The proof in the checker (your point 2, the note's Q3)

- **The statement.** Over a cell of the outer letters where f is delineable, f's distinct real roots in b are continuous functions that never meet, and the cells of the stack are those roots and the gaps between them. So b's place among the roots is the same at every point of a cell, and the count at the sample decides "b ⋛ r_k". [derived] [read: MPP Thm 5.1, opened for note 1]
- **This is what the checker already does for a region's end.** `bound_at` takes `fiber_roots_in` at the sample's outer coordinates and reads `roots[index − 1]`. It gives no value when the polynomial vanishes identically there or the index is beyond the count. `prove_region.rs` says an end "keeps its place among the boundaries" on each cell, and that an end whose polynomial vanishes over a whole cell is not proven. [read]
- **The note's three conditions:**
  - (i) the index counts f's own distinct roots: needed, and it is the engine's convention;
  - (ii) the leading coefficient is nonzero on the base cell: **not needed** for the per-cell statement. Lazard's projection keeps f delineable also where the leading coefficient vanishes on the whole cell; only "f does not vanish identically there" is needed, and `fiber_roots` reports that. [derived] The index may mean a different root in a neighbouring cell, which is harmless because every cell is tested by itself. It matters for wording only (§4.3);
  - (iii) the root exists on the whole case, or the missing-root convention is fixed: needed.
- **The missing condition (iv): b must be the inner letter.** The argument needs f delineable **in b** over cells of f's other letters. A decomposition in the order (b, a) holds f as a polynomial in a, and its cells do not keep "b ⋛ r_k(a)" constant.
  - Example: f = b³ − 3b + a in the order (b, a). At b = 3/2 the cell a < 9/8 holds a = 0 and a = −10. At a = 0, r₁ = −1.73 and "b > r₁" is true. At a = −10, r₁ = 2.61 and it is false. Both points lie in one cell with f < 0. [checked: `r3_table.py`]
  - Why it matters here: `prove` ranks the letters' order itself (`letter_order_with`, by the projection of the rows and the answer's polynomials), so it may pick (b, a). The module comment of `answer_polys.rs` describes every function of an answer as "a function of the variables before it". A condition between two letters breaks that unless the order is pinned.
  - Two ways to repair it: [derived]
    - make the checker take an order in which the root's letter comes after every other letter of f; or
    - put the leading coefficient and all psc's of (f, ∂f/∂b) in b beside the rows. They are polynomials in the other letters; with them sign-invariant, f is delineable in b over each cell in any order. In the example that adds the cut a² = 4, which separates a = 0 from a = −10.
  - The first is cheaper. The second is needed when two conditions of one answer want opposite orders.
- **On the solver's side** the condition arises where today's walk meets a bound on b that is a root in b over a, so b is the inner letter there. The order must be carried into the answer so that the checker uses the same one.

### 4.3 The display advice (your point 3)

- **"In b, counted from the smallest, without repeats"**: right, and it matches `fiber_roots`. The words "without repeats" matter, because Mathematica and Strzeboński count with multiplicity; a user comparing answers would otherwise see a different number at a double root. [read] [own judgement]
- **"The largest real root"**: confirmed on problem 1; it makes one case for all a. [checked] Cautions:
  - it is a second index convention (from the top). `bound_at` and the condition kind would both need it, with the same undefined-when-missing rule;
  - it is stable only while no root leaves to infinity, that is while the leading coefficient in b is nonzero on the case. For a polynomial monic in b, as in all the note's examples, that always holds. Otherwise the case needs the leading coefficient's sign among its conditions. This is where the note's condition (ii) belongs.
- **"r₂ is the second solution"** when the polynomial is the problem's equation with x renamed: true, and helpful.
- **"a + b > ρ₂"** for a polynomial q(a + b): equivalent, and clearer. With a − b the comparison turns round (the k-th root in b of q(a − b) is a minus the k-th root from the top), so the rewrite must be made by rule, not by pattern. [derived]
- **Decimal value for a constant root**: fine as an aid beside the exact form; the exact form must remain the answer.

### 4.4 Hard rules

- Exact: the condition is an exact statement, proven by an exact count at a sample of each cell.
- No heuristic decides: the count is a proof once (i), (iii) and (iv) hold.
- No new polynomial and no new cell on the solver's side, which is the note's main argument for it. On the checker's side the second repair of §4.2 does add polynomials.
- A design point for the owner, from the note's own §2.4: problem 1 also has a sign-only answer with the two factors b − a and b + a of ∂R/∂b, at no new outer polynomial. So "needs a numbered root" is true of today's candidates, not of the problem. Problem 4 in the order (b, a) is where signs cost most (the note measures 24 new polynomials; I did not re-measure).

## 5. What the note missed

- Condition (iv) of §4.2, with the checker's own reordering of letters.
- That its condition (ii) is not needed for the proof, and belongs to "the largest root" instead.
- That three of its pairs depend on the projection being Lazard's (leading and trailing coefficients only). This is fine for this engine, but the note's sentence "a conflict found is a conflict for the engine too" should name that.
- The overstatement "always works" in §0.
- The reversed index for q(a − b) in the display advice.

## 6. Sources still worth bringing

- **Brown's thesis (1999), chapter 4 and §5**: how he adds derivatives only where a conflict needs them. It is the direct alternative to the numbered-root condition, and problem 1 shows it can be free. Worth reading before the condition kind is built.
- **Collins 1975, p. 144** (augmented projection), only if the sign-only route is ever wanted as a guarantee.
- The QEPCAD B pages on the extended language, for the exact wording other systems show. Display only.

---
