# Equation's Full Simplifier — Design Handoff for Review (SIMPLIFY-DESIGN1)

Date: 2026-12-05. Status: **a proposal for review; nothing here is decided** beyond the constraints in §2.

**Outcome (2026-12-05):** reviewed by Gemini and adopted with changes; the result is the [SIMPLIFY-DESIGN1 specification](simplify-design1-spec.md), approved by the user. The review found one wrong rule in §4.3's table (√(a^c) over ℂ) and two gaps in certification (merges made by the e-class analysis, and denesting with parameters). Constraint §2.4 changed by the user's decision: one e-graph copy per case first.

Written for outside reviewers. We ask for:
- an assessment of the design in §4–§6;
- answers to the questions in §7;
- alternatives where you know better ones.

Please give **real, checked citations**: author, title, venue, year. The references in §8 were checked against publisher, DOI or indexing records. Where this text states what a paper shows, it states only what those records and abstracts say; finer claims are marked "to confirm".

## 1. Context

**REZANOVA** is an open-source mathematics workbench (TypeScript and React; browser, and Linux desktop through Tauri). Its **Equation** workspace decides equations, inequalities and systems over ℝ and ℂ:
- parameters become exact case trees;
- roots without a closed form are named as root binders (r₁: "the smallest real root of …") with isolating intervals;
- every answer is independently verified before it is shown.

**The answer** is a typed document (wire schema 7, answer kind `equation-outcome`). It holds:
- the outcome (solved, empty, stopped, …) and the solution set;
- case trees whose conditions are polynomial sign conditions in the parameters;
- root binders;
- assumptions on the parameters.

Every mathematical leaf is a standard MathJSON tree. A separate presentation layer prints it as LaTeX and plain text.

**The engine:**
- **Today:** TypeScript.
- **W0C:** a Rust core, `rezanova-equation`, is being ported part by part. It already holds univariate factoring over ℚ (square-free decomposition, Cantor–Zassenhaus, Hensel lifting, Zassenhaus recombination), subresultant resultants and gcds, exact signs at real algebraic points, Gröbner bases, and real-root refinement.
- **Waves after the port:**
  - W2: multivariate factoring, number fields, F4;
  - W3: single-cell CAD, NuCAD, witness certificates;
  - W4: complex numbers, unwinding numbers, ball arithmetic;
  - W5: the simplifier designed here.

**What is already tidied (TIDY1, December 2026).** Four deterministic steps, each certified independently:
1. **Signs and double negatives** (layout identities, and one ring identity in a solving route).
2. **Factors whose sign the assumptions fix,** dropped from case conditions. The verifier accepts the tidied condition C′ only by proving, with satisfiability checks over the cylindrical decomposition (CAD), that A ∧ C ∧ ¬C′ and A ∧ C′ ∧ ¬C are both unsatisfiable (A = the assumptions).
3. **A linear condition read for one name** (`I + c > 0` reads `I > −c`).
4. **"Otherwise"** for two complementary cases.

Across a corpus of 1,540 problems (3,080 runs over ℝ and ℂ), TIDY1 changed 183 answer texts and no outcome.

**What it deliberately does not do** is the subject of this handoff. These are real outputs today:

| Corpus row (problem) | Printed today | A tidy form | What it needs |
| --- | --- | --- | --- |
| L60: 1/(z−a) + 1/(z−b) + 1/(z−c) = d, case b = a, c > a, d = 0 | z = (2c + √(4c² − 8ac + 4a²) + 4a)/6 | z = (2c + a)/3 | a perfect square found by factoring; √(u²) = \|u\|; \|c − a\| = c − a under the case condition |
| L651: ax³ + bx² + cx + d = 0, a case of a > 0 | d = (9abc − 2√(b⁶ − 27a³c³ − 9ab⁴c + 27a²b²c²) − 2b³)/(27a²) | d = (9abc − 2(b² − 3ac)^{3/2} − 2b³)/(27a²) | multivariate factoring ((b² − 3ac)³); the case gives b² − 3ac > 0 |
| L135: cos(z² + x) = 100 + 400n | If 9999 + 160000n² + 80000n > 0: No solution | If n < −101/400 or n > −99/400: No solution | factoring (400n + 99)(400n + 101); condition simplification |
| L209: x² + y = 10 | x = √(−4(y − 10))/2 | x = √(10 − y) | content and sign moved out of a radical |
| L358: sin((x + 1)²) = 0 | x = (√(4 − 4(1 − πk)) − 2)/2, k ≥ 1 | x = √(πk) − 1 | expansion inside a radical, then content |
| L517: \|az\| = b, case a ≠ 0, b = 0 | z = 0/a | z = 0 | 0/u = 0 where u ≠ 0 holds |
| L400: ln(√(log₃((x + 1)²))) = 2 | x = (√(4 − 4(1 − e^{e⁴ ln 3})) − 2)/2 | x = 3^{e⁴/2} − 1 | e^{c ln a} = a^c for a > 0; √(a^c) = a^{c/2} for a > 0 |
| L426: log₄(4x) + log₁₀(6x) = 5 | x = e^{(4 − ln 6/ln 10)/(1/ln 10 + 1/(2 ln 2))} | x = (5000/3)^{ln 4/ln 40} | logarithms of positive rationals combined exactly |
| §4.6 of the Phase 2 plan | "ax − cx² = 0 and x³ = 0" | x = 0 | condition simplification with the target |
| ℂ | √(−3) | √3·i | a branch-aware radical rule |

## 2. Fixed constraints (decided by the project owner)

These were set after a first outside review and are not open, though comments are welcome.

1. **Equation-only.** This simplifier serves Equation. Integration has its own normal forms; nothing is shared.
2. **The safety rule.** A simplified form is shown only when an independent check certifies, under the assumptions A and the case condition C:
   - **value equality;**
   - **domain and branch preservation:** the set where the expression is defined, and the branch of every multivalued function, are unchanged;
   - **condition equivalence:** A ⊨ (C ⇔ C′).

   "Independent" means the check is not the simplifier. Today the checker shares only the trusted arithmetic (polynomial arithmetic, CAD), never the rewriting code.
3. **The Risch structure theorem** is used only with its constant-field caveat stated (§4.6).
4. **E-graphs:**
   - our own deterministic implementation in Rust, not the `egg` library;
   - colored e-graphs for rewrites guarded by assumptions or case conditions;
   - polynomials kept in canonical form, **never** saturated with associativity and commutativity rules.
5. **Refusal over guessing.** If a step cannot be certified within its work limit, the verified unsimplified answer stands. Simplification never changes an outcome kind, never turns an answer into a non-answer, and never moves an answer down the project's outcome ladder (verified exact answer, proof of impossibility, exact representation, certified numeric, typed refusal).
6. **Determinism.** The same problem gives the same text on every run, machine and thread count. All work is metered in deterministic work units and stops cleanly.
7. **The answer format is unchanged.** Schema 7 and the `equation-outcome` answer kind stay as they are; the simplifier changes which trees fill them.

## 3. Goals, non-goals, acceptance

**Goals:**
- **G1:** canonical polynomial and rational-function forms, with multivariate factoring, for answer values and conditions.
- **G2:** simpler, equivalent case conditions, and merged cases.
- **G3:** conditional rewriting of radicals, absolute values, exp/log, and quotients, guarded by A and the case condition.
- **G4:** radicals and algebraic numbers: denesting (the plan's R1–R3), and i·√ forms over ℂ.
- **G5:** the presentation items of the Phase 2 plan §4.6:
  - conditions simplified and factored;
  - radicals with free symbols;
  - √3·i for √(−3);
  - quotients cancelled and radical products joined;
  - binomial roots in closed form;
  - definition rows showing the typed equation;
  - equal cells merged.
- **G6:** every change certified per §2.2, and measured on the corpus with a before/after report of every changed answer, as TIDY1 was.

**Non-goals:**
- a general-purpose `Simplify` for arbitrary expressions;
- Integration's normal forms;
- trigonometric identity rewriting beyond what Equation's periodic families need (a question in §7);
- any heuristic that cannot be certified.

**Acceptance.** The table in §1 is the starting set. For each case, the proposal states the tidy form, the rule chain, and the certificate that must pass. A tier (§5) is done when:
- its cases pass;
- the corpus report shows no outcome change and no worse text;
- each rule family's planted faults are caught: a rule applied without its side condition, a wrong domain, a flipped branch.

## 4. Proposal

Each layer lists: what it does, the algorithm, the data in `rezanova-equation`, how its results are certified, its cost, and what it refuses.

### 4.1 L0: canonical forms

- **Representation:**
  - a hash-consed expression DAG whose nodes are either polynomial nodes or **kernels**;
  - polynomial nodes are sparse distributed polynomials over ℚ in a fixed variable order;
  - kernels are the non-polynomial subterms: √u, u^{p/q}, exp u, ln u, |u|, arcsin u, …, and root binders rₖ;
  - every value is a rational function in the variables and kernels, numerator and denominator coprime, with a sign-normalised leading coefficient.

  This is the classical "rational canonical form over kernels". It is canonical when the kernels are algebraically independent (Caviness 1970 is our reference for canonical and normal forms). Relations between kernels (√2·√2 = 2, e^{ln u} = u) are not L0's job; they belong to L2 and L3.
- **Factoring:**
  - square-free decomposition, then full factoring over ℚ in several variables;
  - W2 plans Monagan–Tuncer's sparse Hensel lifting (CASC 2018), with Wang's EEZ (1978) as the classical reference;
  - univariate factoring is already in the crate.
- **Perfect powers** (u = v^k) are read off the square-free decomposition. Row L60 needs this.
- **Certification:**
  - an L0 rewrite is an identity in ℚ[variables, kernels], checked by multiplying back (a factorization) or by cross-multiplying and comparing canonical forms (a cancellation);
  - a cancellation u·v/(u·w) → v/w is allowed only where u ≠ 0 is certified under A ∧ C. Otherwise the factor stays and its zero set is kept as a domain condition. The crate's `mpoly` convention already keeps a vanishing denominator as a recorded condition and never divides it out silently.
- **Cost and refusal:** factoring is metered. On budget exhaustion the unfactored polynomial stays.

### 4.2 L1: conditions and case trees

- **Inputs:** a case tree of conjunctions of polynomial sign conditions in the parameters, and the assumptions A.
- **Steps:**
  1. **Factor** every condition polynomial (L0). Drop or flip factors whose sign A ∧ (the rest of the case) fixes. This generalises TIDY1's step 2 from one parameter's sign facts to sign facts proven over the CAD.
  2. **Simplify the conjunction** with the simplification of quantifier-free formulas over ordered fields of Dolzmann and Sturm (J. Symbolic Comput. 1997, implemented in Redlog). Which of its techniques suit this setting is a question in §7.
  3. **Rebuild a formula when the case structure is large,** from the CAD of parameter space that the decision procedure already builds, by solution formula construction (Brown, ISSAC 1999; Brown's thesis on solution formulas for truth-invariant CADs).
  4. **Merge cases** whose solution sets are equal: their conditions are joined, then re-simplified. "Otherwise" becomes a special case of this. The TypeScript engine already merges E > 0 with −E > 0 into E ≠ 0 and joins adjacent CAD cells with one description; L1 generalises both.
- **Certification:**
  - **every rewritten condition:** A ⊨ (C ⇔ C′), by two unsatisfiability checks over the CAD (TIDY1's verifier rule);
  - **every rewritten tree:** the cases still tile the parameter space, by the existing parameters verifier's tiling check, made exact rather than sampled;
  - **merged cases:** the set equality is checked by the solution-set comparison already used for verification.
- **Cost and refusal:** CAD is doubly exponential in the number of parameters in the worst case. L1 runs under its own budget and leaves the verified tree untouched when the budget runs out.

### 4.3 L2: conditional rewriting with a colored e-graph

**Why an e-graph.** The order in which local rules apply changes the result. TIDY1 already had to fence one rule ("move a −1 into a fraction only when that leaves fewer minus signs"). Equality saturation (Tate, Stepp, Tatlock and Lerner, POPL 2009) keeps every equal form and chooses at the end. Rebuilding and e-class analyses (Willsey et al., POPL 2021) make it practical.

**Design:**
- **E-classes** are built over L0's DAG. An **e-class analysis** holds, for each class:
  - its canonical polynomial or rational form (so polynomial arithmetic is canonicalisation, not rewriting);
  - sign and interval facts;
  - its definedness condition.
- **Colors** follow Singher and Itzhaky's colored e-graphs (arXiv:2305.19203, 2023): one congruence per assumption context, without duplicating shared terms.
  - The base color holds what A alone implies.
  - One color per case condition Cᵢ (a child of the base).
  - A rule with side condition S fires in color i only when A ∧ Cᵢ ⊨ S. That is proven by L1's entailment check and cached per (color, S).
- **Rule families,** each a fixed, reviewed table entry with its side condition. ℝ means the real domain; ℂ means the principal branches:

| Family | Rule | Side condition |
| --- | --- | --- |
| absolute value | \|u\| → u; \|u\| → −u | u ≥ 0; u ≤ 0 |
| square roots | √(u²) → \|u\| (ℝ); √(c·u) → √c·√u | always (ℝ); c ∈ ℚ, c > 0 |
| square-root products | √u·√v → √(uv) | ℝ: wherever both sides are defined (u, v ≥ 0); ℂ: a condition on the arguments of u and v, to confirm (§4.5) |
| powers | √(a^c) → a^{c/2}; (u^p)^q → u^{pq} | a > 0; side conditions by parity and sign |
| exp/log | e^{ln u} → u; ln(e^u) → u; e^{c ln a} → a^c | u > 0 (ℝ) or u ≠ 0 (ℂ); u real (ℝ) or Im u ∈ (−π, π] (ℂ); a > 0 |
| log combination | ln u + ln v → ln(uv) | u > 0 and v > 0 |
| quotients | u/u → 1; 0/u → 0 | u ≠ 0 holds (it is part of the original's domain) |
| ℂ radicals | √(−c) → i·√c | c ∈ ℚ, c > 0 |

- **Extraction** picks, in each color, the term of least cost.
  - **Cost:** a lexicographic tuple — number of radicals and transcendental kernels, then node count, then minus signs, then nesting depth — with ties broken by a fixed total order on terms. "Which is simpler" is a question in §7.
  - **Algorithm:** greedy bottom-up extraction by tree cost, which is deterministic. Extraction that is optimal with sharing is not attempted.
- **Saturation** has node and iteration caps and a deterministic scheduler. Running out of budget extracts the best term found so far, and that term still has to pass the certificate.

**Certification:**
- **The certificate is the rewrite trace:** the chain of rule instances from the verified term T to the extracted term T′, in a color. Explanation-producing e-graphs record exactly this.
- **The checker replays the chain step by step,** independently of the saturation engine. Each step must be:
  - an instance of a table rule;
  - with its side condition re-proven by the checker's own entailment call (A ∧ Cᵢ ⊨ S, over the CAD);
  - with congruence steps checked syntactically.
- **Domain:** the definedness condition of T′ must be equivalent to that of T under A ∧ Cᵢ (L1's two checks). A rule that enlarges the domain (u/u → 1) is admissible only where the missing condition (u ≠ 0) is already implied.
- **Branch:** every ℂ rule carries its branch side condition. No rule moves a principal branch without one.

### 4.4 L3: algebraic numbers and radicals

- **Root binders.** An rₖ with a minimal polynomial of degree ≤ 4, or with a solvable Galois group (the plan's R2), may be replaced by radicals. The replacement is certified by exact comparison: the same minimal polynomial and the same isolating interval or box, using the core's existing algebraic-number machinery.
- **Denesting:**
  - **R1:** square-root denesting, Borodin, Fagin, Hopcroft and Tompa (J. Symbolic Comput. 1985);
  - **depth two:** Zippel (J. Symbolic Comput. 1985);
  - **R3, general:** Landau's algorithm (SIAM J. Comput. 1992), which is exponential in the nesting depth.

  Each denested form is certified as an algebraic number: minimal polynomial and isolating interval, as above.
- **Radicals with free symbols:** content and perfect powers come out of radicals by L0 and L2. Row L60 is √(4(c − a)²) → 2|c − a| → 2(c − a) under c > a.
- **Cost and refusal:** Landau's algorithm is used only within its budget. Otherwise the nested form stays.

### 4.5 Branches over ℂ

- Rules over ℂ use principal branches and carry side conditions expressed with the **unwinding number** of Corless and Jeffrey (SIGSAM Bulletin 1996), which corrects identities such as ln(e^z) = z by an integer multiple of 2πi.
- Bradford, Corless, Davenport, Jeffrey and Watt (Ann. Math. Artif. Intell. 2002) survey why simplification of elementary functions over ℂ needs such reasoning.
- We propose that an ℂ rule fires only when its unwinding-number side condition is proven zero under A ∧ C. That is decidable when the condition reduces to polynomial sign conditions on real and imaginary parts, which W4's complex machinery supplies. Whether this suffices for every rule in the table is a question in §7.

### 4.6 Transcendental constants and the Risch structure theorem

- **The theorem.** Risch's structure theorem (Amer. J. Math. 1979; Bronstein's *Symbolic Integration I*, ch. 9) shows that an algebraic relation among elementary functions must be of a special kind. This yields normal forms for exp/log towers and decides whether a new exponential or logarithm is algebraic over the previous ones.
- **The caveat:** it does so **over a constant field in which zero is decidable**. For constants such as e, π and ln 2 that is not known in general. Richardson's zero test for elementary constants (J. Symbolic Comput. 1997) is guaranteed to terminate only assuming Schanuel's conjecture.
- **Policy proposed:**
  - **Algebraic numbers (ℚ̄)** are decided exactly.
  - **Transcendental constants** (π, e, ln p for primes p, e^{(rational)}) are treated as **formal indeterminates**. An identity proven formally is true. Failing to prove one formally means "unknown", never "unequal", and the simplification is not made.
  - **Certified numerics** may prove that a constant is **nonzero** (an interval excluding 0), never that it **is** zero.
  - **No result is conditional on Schanuel's conjecture.** The project already reserves such results for an explicit owner decision.
- **Example,** row L426:
  - writing ln 6, ln 10, ln 4, ln 40 and ln(5000/3) as rational combinations of ln 2, ln 3, ln 5 (ln(ab) = ln a + ln b for positive rationals);
  - both exponents become the same rational function of the indeterminates ln 2, ln 3, ln 5: 2·ln 2·(3 ln 2 + 4 ln 5 − ln 3)/(3 ln 2 + ln 5);
  - a **formal** identity, so the tidy form is certified without the constant problem arising.
- **Only one direction is free.** Formal identity proves equality. Formal difference proves inequality only for linear combinations of logarithms of primes, which are linearly independent over ℚ by unique factorisation. For anything nonlinear, a formal difference means "unknown".

### 4.7 L4: presentation

- **Layout identities.** TIDY1's layout identities move to Rust and extend to the §4.6 items: signs, isolation for one name, "Otherwise", ordering, definition rows, merged cells, integer cell ends.
- **Layout never changes a value.** Its decisions read MathJSON structure, never rendered text; a test already scans the layout source for this.
- **Stored or shown.** L0–L3 change the trees stored in the answer, after certification. L4 changes only what is printed.

### 4.8 Where it runs

The pipeline per answer:
1. The decision procedure produces a verified outcome.
2. L0 → L1 → L2/L3 propose; the certifier checks; certified pieces replace their originals.
3. L4 prints.

The verified unsimplified outcome stays the reference that each certificate is checked against, as in TIDY1. Partial success is per subterm and per condition: whatever is certified is used, and the rest stays as it was.

## 5. Tiers, mapped to W5 gates

| Tier | Content | Depends on | Acceptance cases (from §1) |
| --- | --- | --- | --- |
| S1 | L0 canonical forms and factoring of answers and conditions | W2 (multivariate factoring) | L135, L651, L209, L358 |
| S2 | L1 condition simplification, solution formulas, case merging | W3 (single-cell CAD) | L135, the §4.6 condition |
| S3 | L2 e-graph with the ℝ rule families; the trace checker | S1, S2 | L60, L517, L400, L426 |
| S4 | L3 algebraic numbers and R1–R3; §4.5 ℂ rules | W4 (complex, unwinding numbers) | √(−3), denesting examples |
| S5 | L4 presentation items of §4.6 | S1–S4 | the §4.6 list |

Each tier is its own pull request, with:
- the corpus before/after report;
- planted-fault checks per rule family: a side condition skipped, a domain enlarged, a branch moved, a trace step forged;
- the speed measured against the decision's own time.

## 6. Performance and limits

- **Budgets.** The simplifier has its own work budget, separate from the decision's; its size is a question in §7. Running out keeps the verified form.
- **Determinism:**
  - terms ordered by a fixed total order;
  - e-graph ids by creation order;
  - no iteration over hash order;
  - a deterministic rule scheduler.
- **Stopping.** Stop and the memory maximum work as in the rest of the core. A stopped simplification shows the verified unsimplified answer, never a half-applied one.

## 7. Questions for reviewers

1. **Colors.** Colored e-graphs, one e-graph per case, or a single e-graph with condition-annotated equalities? Are there newer approaches to contextual equality saturation we should read?
2. **Certification by trace replay.** Is replaying the rewrite trace against a fixed rule table, re-proving side conditions, an adequate independent certificate? Or should value equality also be checked by an independent normal form where one exists?
3. **Condition simplification.** Which of Dolzmann–Sturm's techniques suit sign conditions coming from a CAD? When should solution formula construction (Brown) take over?
4. **Multivariate factoring.** Is the W2 choice (Monagan–Tuncer, with Wang's EEZ as reference) right for condition polynomials of the sizes we see: degree ≤ 6, up to 5 variables?
5. **Constants.** Is the policy of §4.6 sound: formal indeterminates, numerics only for nonzero, nothing conditional on Schanuel? What are its practical limits?
6. **ℂ branches.** Do unwinding-number side conditions cover every ℂ rule in §4.3? Which rules need more?
7. **"Simpler".** Is the cost in §4.3 reasonable? Should denominators be rationalised? Should ln 3/ln 2 print as log₂ 3?
8. **Stored or shown.** Should certified L0–L3 rewrites change the stored answer, as proposed, or should only presentation change?
9. **Case merging.** Should cases merge when it changes the set's shape (a finite set beside an interval)?
10. **Root binders.** When should rₖ be replaced by radicals, given that radical forms of quartics are long? Is a length limit or a reader preference better?
11. **Trigonometry.** Should Equation's periodic families get trigonometric simplification (arcsin and arccos combinations, shifts), or should they stay as they are?
12. **Testing.** Beyond the corpus report and planted faults, what property-based or differential tests would you add? Comparing against another system is limited by licences; which open systems would you trust as oracles?
13. **What is missing.** Which important simplification for equation answers does this design miss?

## 8. References

All checked against publisher, DOI or indexing records (2026-12-05).

- B. F. Caviness. On Canonical Forms and Simplification. *Journal of the ACM* 17(2):385–396, 1970. doi:10.1145/321574.321591.
- A. Dolzmann, T. Sturm. Simplification of Quantifier-Free Formulae over Ordered Fields. *Journal of Symbolic Computation* 24(2):209–231, 1997.
- C. W. Brown. Guaranteed Solution Formula Construction. *Proc. ISSAC 1999*, pp. 137–144. doi:10.1145/309831.309890.
- R. Tate, M. Stepp, Z. Tatlock, S. Lerner. Equality Saturation: A New Approach to Optimization. *POPL 2009*; extended version in *Logical Methods in Computer Science* (2011), arXiv:1012.1802.
- M. Willsey, C. Nandi, Y. R. Wang, O. Flatt, Z. Tatlock, P. Panchekha. egg: Fast and Extensible Equality Saturation. *Proc. ACM Program. Lang.* 5 (POPL), Article 23, 2021. doi:10.1145/3434304.
- E. Singher, S. Itzhaky. Colored E-Graph: Equality Reasoning with Conditions. arXiv:2305.19203, 2023 (preprint; venue not confirmed).
- A. Borodin, R. Fagin, J. E. Hopcroft, M. Tompa. Decreasing the Nesting Depth of Expressions Involving Square Roots. *Journal of Symbolic Computation* 1(2):169–188, 1985. doi:10.1016/S0747-7171(85)80013-4.
- R. Zippel. Simplification of Expressions Involving Radicals. *Journal of Symbolic Computation* 1(2):189–210, 1985. doi:10.1016/S0747-7171(85)80014-6.
- S. Landau. Simplification of Nested Radicals. *SIAM Journal on Computing* 21(1):85–110, 1992. doi:10.1137/0221009.
- R. H. Risch. Algebraic Properties of the Elementary Functions of Analysis. *American Journal of Mathematics* 101(4):743–759, 1979. doi:10.2307/2373917.
- M. Bronstein. *Symbolic Integration I: Transcendental Functions*, 2nd ed. Springer, 2005 (ch. 9, "Structure Theorems"). doi:10.1007/b138171.
- D. Richardson. How to Recognize Zero. *Journal of Symbolic Computation* 24(6):627–645, 1997. doi:10.1006/jsco.1997.0157.
- P. S. Wang. An Improved Multivariate Polynomial Factoring Algorithm. *Mathematics of Computation* 32(144):1215–1231, 1978. doi:10.1090/S0025-5718-1978-0568284-3.
- M. Monagan, B. Tuncer. Factoring Multivariate Polynomials with Many Factors and Huge Coefficients. *CASC 2018*, LNCS 11077, pp. 319–334. doi:10.1007/978-3-319-99639-4_22.
- R. M. Corless, D. J. Jeffrey. The Unwinding Number. *SIGSAM Bulletin* 30(2):28–35, 1996.
- R. Bradford, R. M. Corless, J. H. Davenport, D. J. Jeffrey, S. M. Watt. Reasoning about the Elementary Functions of Complex Analysis. *Annals of Mathematics and Artificial Intelligence* 36:303–318, 2002. doi:10.1023/A:1016007415899.
