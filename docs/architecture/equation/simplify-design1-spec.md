# SIMPLIFY-DESIGN1: Equation's full simplifier (adopted design)

Date: 2026-12-05. Status: **approved by the user (2026-12-05) after the outside review.** It is built in W5, in Rust (`rezanova-equation`), in the tiers of §10. The review handoff is [simplify-design1-handoff.md](simplify-design1-handoff.md); what the review changed is in §12.

## 1. Purpose

Equation's answers are correct but often untidy. TIDY1 took the deterministic, local part:
- signs;
- factors of known sign;
- isolation for one name;
- "Otherwise".

This design covers the rest: canonical and factored forms, simpler conditions and merged cases, conditional rewriting of radicals, absolute values, exp/log and quotients, denesting, and the presentation items of the Phase 2 plan §4.6. The starting cases are the handoff's §1 table, plus bookmarks from the user's live testing:
- the common factor 2 in (−2 ± √(4 − 4a))/(2a);
- the perfect square under √((−1 − 2x)² − 4x(3 − 3x));
- the redundant `kT ≠ 0` in "Conditions used".

## 2. Fixed constraints

1. **Equation-only.** Nothing is shared with Integration's normal forms.
2. **The safety rule.** A simplified form is shown only when an independent check certifies, under the assumptions A and the case condition C:
   - value equality;
   - domain and branch preservation;
   - condition equivalence, A ⊨ (C ⇔ C′).

   The checker shares only the trusted arithmetic (polynomials, CAD, certified numerics), never the rewriting code.
3. **The Risch structure theorem** is used only with its constant-field caveat (§7).
4. **E-graphs** (changed after the review, user decision 2026-12-05):
   - our own deterministic implementation in Rust;
   - **one copy of a base e-graph per case** (§4.3);
   - polynomials in canonical form, never saturated with associativity and commutativity rules.

   Colored e-graphs stay the upgrade path behind the same interface, only if measurement shows the copies cost too much.
5. **Refusal over guessing.** An uncertified step is not made. Simplification never changes an outcome kind and never moves an answer down the outcome ladder.
6. **Determinism.** The same problem gives the same text on every run, machine and thread count. Work is metered in deterministic work units.
7. **The answer format is unchanged.** Schema 7 and `equation-outcome` stay as they are.

## 3. Goals and acceptance

**Goals:**
- **G1:** canonical and factored forms of values and conditions.
- **G2:** simpler conditions and merged cases.
- **G3:** conditional rewriting.
- **G4:** radicals and algebraic numbers.
- **G5:** the §4.6 presentation items.
- **G6:** every change certified and reported on the corpus.

**Non-goals:**
- a general `Simplify`;
- Integration's normal forms;
- trigonometric identity rewriting beyond §6.4;
- heuristics that cannot be certified.

**Acceptance per tier:**
- its cases pass;
- the corpus before/after report shows no outcome change and no worse text;
- every rule family's planted faults are caught: side condition skipped, domain enlarged, branch moved, trace step forged, analysis merge forged.

## 4. The layers

### 4.1 L0: canonical forms

- **Representation:**
  - a hash-consed DAG of polynomial nodes (sparse distributed over ℚ, fixed variable order) and kernels (√u, u^{p/q}, exp u, ln u, |u|, arcsin u, …, and root binders rₖ);
  - every value is a rational function in variables and kernels, with numerator and denominator coprime and a sign-normalised lead.
  - Canonical when the kernels are algebraically independent (Caviness 1970). Relations between kernels are L2's and L3's work.
- **Factored forms beside expanded ones** (review §1.3):
  - wherever a polynomial sits inside a radical, a power or a denominator, L0 adds its square-free factored form, with its integer content, to the same e-class (e.g. 4(c − a)², (b² − 3ac)³);
  - certified by multiplying back;
  - this is what lets √(u²) and √(c·u) match.
- **Factoring:** square-free decomposition, then full factoring over ℚ in several variables (W2, §11). Perfect powers are read off the square-free decomposition. Irreducibility is not needed for safety: any certified factorization is a valid rewrite, and a missed factor only leaves the answer less tidy.
- **Content before cancellation** (review §2.13.3): integer content comes out of radicals (§4.3's √(c·u) rule) before rational-function gcd cancellation. So (−2 ± √(4 − 4a))/(2a) becomes (−2 ± 2√(1 − a))/(2a), then (−1 ± √(1 − a))/a.
- **Cancellation:** u·v/(u·w) → v/w only where u ≠ 0 is certified under A ∧ C. Otherwise the factor stays and its zero set stays a domain condition.
- **Certification:** an identity in ℚ[variables, kernels], checked by multiplying back or by LHS − RHS = 0 in canonical form.

### 4.2 L1: conditions and case trees

- **Steps, in order:**
  1. **Equation propagation** (review §2.13.2):
     - substitute the case's equalities (b = a, d = 0, x = 0);
     - reduce the other conditions modulo the Gröbner basis of the case's equations.

     This cleans L60 and "ax − cx² = 0 and x³ = 0".
  2. **Factor** each condition polynomial (L0). Drop or flip factors whose sign A ∧ (the rest of the case) fixes, proven over the CAD. This generalises TIDY1's step 2.
  3. **Simplify the conjunction:**
     - Dolzmann–Sturm's standard simplifier, always;
     - the Gröbner simplifier where the conjunction has equations;
     - the tableau simplifier under a tight budget when more than three atoms remain.

     These are the three simplifiers of Redlog.
  4. **Solution formula construction** (Brown 1999), only on a CAD built with its projection factors. L1 builds that CAD itself, within its budget, for few parameters. With W3's single-cell CAD or NuCAD (review §1.2), each cell's own description is the formula, simplified by step 3.
  5. **Merge cases** whose solution representation is the same and stays defined and exact on the shared boundary (a < 1 with a = 1 gives a ≤ 1; E > 0 with E < 0 gives E ≠ 0). Never merge different set shapes, such as a finite set beside an interval, or a degenerate case beside a generic one. "Otherwise" is a special case of merging.
  6. **Prune implied definedness conditions** (review §2.13.1): a condition in "Conditions used" that A ∧ C already implies is dropped (`kT ≠ 0` under k > 0 and T > 0).
- **Certification:**
  - each rewritten condition: two unsatisfiability checks, A ∧ C ∧ ¬C′ and A ∧ C′ ∧ ¬C (TIDY1's verifier rule);
  - each rewritten tree: the cases still tile the parameter space (exact tiling check);
  - merged cases: solution-set equality by the verifier's comparison;
  - pruned conditions: the entailment itself.
- **Cost:** CAD is doubly exponential in the parameters at worst, so L1 has its own budget. Running out leaves the verified tree as it is.

### 4.3 L2: conditional rewriting with one e-graph per case

- **Structure:**
  - a base e-graph is saturated under A alone;
  - for each case Cᵢ (Equation answers have 2–12, of 10–80 nodes), a copy of the base is saturated under A ∧ Cᵢ.

  A copy cannot leak one case's equality into another (user decision, §2.4). Ids are assigned in creation order; no iteration follows hash order.
- **E-class analysis:** each class holds its canonical polynomial or rational form, sign and interval facts, and its definedness condition.
- **Logged merges** (review §1.4): a merge made by the analysis (two classes whose canonical forms agree) is recorded as an explicit identity step with its LHS − RHS = 0 obligation. Nothing merges without a reason in the trace.
- **The rule table.** A rule fires in case i only when A ∧ Cᵢ ⊨ S, proven by L1 and cached per (case, S).

| Family | Rule | Side condition |
|---|---|---|
| absolute value | \|u\| → u; \|u\| → −u | u ≥ 0; u ≤ 0 (u real) |
| square roots | √(u²) → \|u\| | u real |
| content | √(c·u) → √c·√u | c ∈ ℚ, c > 0 (ℝ: u ≥ 0 by the domain; ℂ: always) |
| square-root products | √u·√v → √(uv) | ℝ: u, v ≥ 0. ℂ: uv = 0 or arg u + arg v ∈ (−π, π] (semi-algebraic in the real and imaginary parts) |
| ± pairs (set rule) | {±√(u²)} → {±u} | none, over ℝ and ℂ (review §2.6) |
| powers | √(a^c) → a^{c/2} | ℝ: a > 0, c real. ℂ: a ≠ 0, K(c·Ln a) = 0 (review §1.1) |
| powers | (u^p)^q → u^{pq} | ℝ: by parity and sign. ℂ: p, q rational and K(p·Ln u) = 0 (a sector condition); complex exponents refused until W4 can prove K = 0 |
| exp/log | e^{Ln u} → u; Ln(e^u) → u | u > 0 (ℝ) or u ≠ 0 (ℂ); u real (ℝ) or Im u ∈ (−π, π] (ℂ) |
| exp/log | e^{c·Ln a} → a^c | ℝ: a > 0. ℂ: a ≠ 0, by the definition of the principal power |
| log combination | ln u + ln v → ln(uv) | u, v > 0 (ℝ); over ℂ, K(Ln u + Ln v) = 0 |
| quotients | u/u → 1; 0/u → 0 | u ≠ 0 holds (it is part of the original's domain) |
| ℂ radicals | √(−c) → i·√c | c ∈ ℚ, c > 0 |
| trigonometry (§6.4) | special values; arcsin(−u) → −arcsin u, arctan(−u) → −arctan u, arccos(−u) → π − arccos u | ℝ: u ∈ [−1, 1] for arcsin and arccos. ℂ: to confirm on the branch cuts before S4 |

- **Rule entries.** Each entry has a written derivation and its own planted-fault tests, because trace replay trusts the table.
- **Extraction:**
  - **cost:** the lexicographic tuple (radicals and transcendental kernels, node count, minus signs, nesting depth, radicals in denominators), then a fixed total order on terms;
  - the denominator penalty is last, so 1/√2 reads √2/2 and 1/(1 + √2) reads √2 − 1, while 1/(√a + √b + √c) does not grow;
  - greedy bottom-up extraction, which is deterministic.
- **Saturation** has node and iteration caps and a deterministic scheduler.

### 4.4 L3: algebraic numbers and radicals

- **Root binders.** An rₖ may become radicals (user decision, from the review):
  - **degree ≤ 2:** always;
  - **degree 3–4,** or a higher degree with a solvable group, only when:
    - the radical form has no non-real radicals for a real root in Real mode (no *casus irreducibilis*), and
    - it fits a size limit (about 30 nodes after denesting; tuned in S4).
  - **Otherwise** rₖ stays, and the page offers "Show radical form". That action is a page feature with W5's radical display setting.

  The replacement is certified by the same minimal polynomial and the same isolating interval or box.
- **Denesting ladder** (review §1.5): stop at the first that succeeds within budget.
  1. The classical depth-two formula for √(a ± √b) (Jeffrey–Rich 1999).
  2. Borodin–Fagin–Hopcroft–Tompa (1985) for square roots.
  3. Blömer (ESA 1997; Algorithmica 2000) for depth two with real or bounded-degree radicals.
  4. Landau (1992) in general; exponential in the nesting depth, so budgeted.

  Zippel (1985) is cited with Landau's note, which fills a lacuna in its proof.
- **Certification:**
  - **constants:** a minimal polynomial and an isolating interval or box;
  - **parametric radicals** (√(a² + 2a√b + b) = a + √b for a, b > 0): T′² = T² as an identity over the kernels, plus T ≥ 0 and T′ ≥ 0 under A ∧ C. The non-negativity is proven with each radical as a new variable s with s² = radicand and s ≥ 0, a semi-algebraic check (review §1.5).

## 5. Certification stack (the checker's side)

Each proposed change carries its certificate; the checker never calls the simplifier.

| Change | Certificate |
|---|---|
| L0 identity | LHS − RHS = 0 in ℚ[variables, kernels]; factorizations multiplied back; cancellations with the u ≠ 0 entailment |
| L1 condition | the two unsatisfiability checks; tiling; set equality for merged cases |
| L2 rewrite | **trace replay:** each step an instance of a table rule, with its side condition re-proven by the checker's own entailment call; congruence checked syntactically; analysis merges checked as identities; every edge belongs to its case's copy. Traces shortened greedily (Flatt et al., FMCAD 2022). **Domain:** the definedness conditions equivalent under A ∧ Cᵢ |
| L3 constant | minimal polynomial and isolating interval or box |
| L3 parametric | squaring identity and non-negativity (§4.4) |
| Every changed answer | **re-verification** by the existing verifier, which substitutes the answer back (Rule 1); **refutation** by a certified ball or interval evaluation of T − T′ at fixed sample points of each case cell (real intervals once W0C ports the certified numerics; complex balls from W4). A ball excluding 0 stops the change; a ball containing 0 proves nothing |

## 6. Branches over ℂ, and trigonometry

### 6.1 Principal branches with unwinding numbers

ℂ rules use principal branches, with side conditions in the unwinding number K (Corless–Jeffrey 1996). A rule fires only when its K condition is proven zero under A ∧ C. Sufficient conditions are used: √(a^c) needs K even, and the design asks for K = 0.

### 6.2 What decides each K condition

- **Sign and sector conditions on real and imaginary parts:** semi-algebraic, decided by CAD. Examples: √u·√v; rational powers.
- **Transcendental conditions:** for example Im(p·Ln u) with complex p. These need W4's certified complex balls, which can prove K = 0 strictly inside a cell. Otherwise the rule refuses.

### 6.3 Reading

Bradford–Davenport (ISSAC 2002) and England–Bradford–Davenport–Wilson (CICM 2013): branch-cut decompositions.

### 6.4 Trigonometry (narrow, review §2.11)

- **Special-angle values:** arcsin(1/2) → π/6, arccos 0 → π/2.
- **Parity and principal-range normalisation** (§4.3's table).
- **Coalescing periodic families** into one progression: {π/2 + 2πk} ∪ {−π/2 + 2πk} → {π/2 + πk}, certified by residues modulo the period. Today's `mergeAffineFamilies` joins half-infinite families into one residue class; joining two residue classes into one of half the period is new.

No other trigonometric rewriting.

## 7. Transcendental constants

- **Algebraic numbers (ℚ̄)** are decided exactly.
- **Transcendental constants** (π, e, ln p, e^{r}) are **formal indeterminates.** A formal identity proves equality. A failed proof means "unknown", never "unequal", and nothing is rewritten.
- **Normal forms of the indeterminates** (review §2.5):
  - logarithms of positive rationals are written on the primes (ln(a/b) as Σ nₚ ln p);
  - rational powers of e on one generator t = e^{1/D}, D the lcm of the denominators, so that (e^{1/2})² = e is found.
- **Inequality is free in three proven cases**, all unconditional:
  - 1, ln p₁, …, ln pₙ are linearly independent over ℚ̄ (Baker 1966). They are independent over ℚ by unique factorisation, and Hermite's theorem adds the 1.
  - ln(−1) = iπ is a logarithm of an algebraic number, so Baker also separates π from such combinations.
  - e^{α₁}, …, e^{αₘ} for distinct algebraic αᵢ are linearly independent over ℚ̄ (Lindemann–Weierstrass).

  Anything nonlinear stays "unknown".
- **Certified numerics** may prove a constant **nonzero**, never zero.
- **Nothing is conditional on Schanuel's conjecture.** Richardson's zero test (1997) terminates only under it.
- **Honest limits:** mixed nonlinear relations (π with e or ln) are not recognised. A logarithm of an algebraic number is recognised only after L2's log combination has fired.

## 8. L4: presentation

- **Layout identities only.** They read MathJSON structure, never rendered text.
- **Carried over from TIDY1:** signs, isolation, "Otherwise".
- **Plus the §4.6 items:** definition rows showing the typed equation, merged cells, integer cell ends, ordering.
- **Logarithms:**
  - ln by default;
  - log_b is printed only where the user's own input used that base, as a display preference. The review's "only b ∈ {2, 10}" is declined as arbitrary.
- **Stored or shown:**
  - certified L0–L3 changes replace the stored trees, so copy, decimals and History inherit them;
  - L4 changes only what is printed;
  - the unsimplified reference stays inside the worker.

## 9. Pipeline, budgets, Stop

1. The decision procedure produces a verified outcome.
2. L0 → L1 → L2/L3 propose; the checker certifies; certified pieces replace their originals per subterm and per condition.
3. L4 prints.

**Budgets:**
- The simplifier's budget is max(floor, 0.25 × the decision's work units), with a hard ceiling (review §2.13.6). The numbers are measured in S1. Deterministic, because the decision's work units are.
- Each layer has its own share.

**Running out of budget, or Stop** (review §1.6):

| Trigger | What is shown |
|---|---|
| A layer's budget runs out (deterministic) | The certified results of the finished layers, and the rest unsimplified |
| Stop or the memory maximum | Everything in flight is discarded and the verified unsimplified answer is shown, because when Stop arrives is not deterministic |

## 10. Tiers (W5 gates)

**Amended 2026-12-23 (user):** S1 is taken before W3 by EQUATION-TIDY2, because it needs only W2, with one rule of S3: rational square factors come out of roots. S2–S5 stay in W5. [agent: claude | model: claude-opus-5-6 | agent_family: opus-5.6]

| Tier | Content | Depends on | Acceptance |
|---|---|---|---|
| **S1** | L0: canonical forms, factoring of values and conditions, perfect powers, factored forms beside expanded ones; budget calibration measured | W2 (multivariate factoring) | L135, L651 (factored), L209, L358 |
| **S2** | L1: equation propagation, the three simplifiers, Brown on projection-factor CADs, case merging, pruning implied conditions | W3 | L135, the §4.6 condition, `kT ≠ 0` |
| **S3** | L2 with one copy per case: the ℝ rule families, content out of radicals, the ± set rule, ℝ trigonometry (§6.4), the trace checker with logged analysis merges and shortened traces, re-verification, real-interval refutation | S1, S2, W0C's certified numerics | L60, L517, L400, L426, (−1 ± √(1 − a))/a, the (4x − 1)² discriminant |
| **S4** | L3: root binders to radicals, the denesting ladder, parametric denesting; ℂ rules with K conditions and complex-ball refutation | W4 | √(−3) → √3·i, denesting cases, a cubic kept as r₁ in Real mode |
| **S5** | L4: the §4.6 items, logarithm display | S1–S4 | the §4.6 list |

Each tier is its own pull request, with:
- the corpus before/after report;
- planted faults per rule family;
- the speed measured against the decision's own time.

## 11. Effects on other gates

- **W2 (multivariate factoring):** plan both (user decision 2026-12-05). Two factorizers, chosen by measurement when W2 is planned:
  - a dense factorizer for small dense inputs, the simplifier's case (degree ≤ 6, ≤ 5 variables): Lecerf 2007 with Lecerf 2010's bivariate recombination, or Wang's EEZ;
  - Monagan–Tuncer for sparse inputs with many variables.
- **W3:** L1 uses Brown's construction only where a projection-factor CAD exists; it does not assume W3 builds one.
- **W4:** complex balls for ℂ refutation and transcendental K conditions.
- **W0C:** real certified numerics in Rust, used by S3's refutation.

## 12. Review outcome

The review was by Gemini, 2026-12-05. The review and the full evaluation, each point checked, are kept in the dossier (`.memory/sessions/2026-12/2026-12-05/2026-12-05__simplify-design1/`: `gemini-review.md`, `review-evaluation.md`).

**Adopted:**
- the ℂ fix for √(a^c) and the clarified exp/log rows (§1.1);
- Brown's construction only on projection-factor CADs (§1.2);
- factored forms beside expanded ones, and content before cancellation (§1.3);
- color- or copy-tagged proof edges, logged analysis merges and shortened traces (§1.4);
- the corrected denesting references and the parametric certificate (§1.5);
- budget exhaustion separated from Stop (§1.6);
- re-verification and ball refutation (Q2);
- Redlog's three simplifiers (Q3);
- the constants refinements (Q5);
- the branch conditions and the ± rule (Q6);
- the denominator tie-breaker (Q7);
- stored rewrites (Q8);
- the merging rules (Q9);
- narrow trigonometry (Q11);
- the property tests (Q12);
- all six missing items (Q13).

**Declined:**
- an irreducibility certificate in the simplifier: not needed for safety;
- log_b only for b ∈ {2, 10}: arbitrary; log_b follows the user's own input instead.

**User decisions (2026-12-05):**
- one e-graph copy per case first; colored e-graphs only if measurement needs them. This changes constraint §2.4.
- outside systems as offline test oracles (§13);
- the review's root-binder rules (§4.4);
- both factorizers planned in W2 (§11).

**Corrections to the review:**
- Singher and Itzhaky's colored e-graph is also published, as Easter Egg (FMCAD 2024);
- Landau's note is pp. 41–45 (Crossref);
- Calcium's DOI and its present licence were not confirmed.

## 13. Testing

- **Per tier:** the corpus report, planted faults, and speed (§10).
- **Property tests:**
  - **Idempotence:** simplifying a simplified answer changes nothing, within budget.
  - **Determinism:** byte-identical MathJSON under shuffled row and condition orders, other hash seeds and other worker counts.
  - **Budget sweep:** the corpus at budgets 0, 1, 5, 20, 100, …; every result valid and verified, never lower on the ladder.
  - **Differential fuzzing:** every changed corpus answer evaluated with certified balls at sample points of each cell.
- **Offline oracles** (user decision 2026-12-05):
  - **Tools:** FLINT/Calcium for constant identities, REDUCE/Redlog for condition simplification, QEPCAD B for solution formulas, SymPy for denesting and factoring.
  - **How they run:** as separate programs in a manual or scheduled harness, outside per-pull-request CI.
  - **Licences:** they are never linked into or shipped with the app, so their licences do not reach it.

## 14. References

From the handoff:
- Caviness, JACM 1970.
- Dolzmann–Sturm, JSC 1997.
- Brown, ISSAC 1999.
- Tate, Stepp, Tatlock, Lerner, POPL 2009 and LMCS 2011.
- Willsey et al., POPL 2021.
- Singher–Itzhaky, arXiv:2305.19203.
- Borodin, Fagin, Hopcroft, Tompa, JSC 1985.
- Zippel, JSC 1985.
- Landau, SIAM J. Comput. 1992.
- Risch, Amer. J. Math. 1979.
- Bronstein, *Symbolic Integration I*.
- Richardson, JSC 1997.
- Wang, Math. Comp. 1978.
- Monagan–Tuncer, CASC 2018.
- Corless–Jeffrey, SIGSAM Bull. 1996.
- Bradford, Corless, Davenport, Jeffrey, Watt, AMAI 2002.

Added after the review (checked 2026-12-05):
- O. Flatt, S. Coward, M. Willsey, Z. Tatlock, P. Panchekha. Small Proofs from Congruence Closure. *FMCAD 2022*, pp. 75–83. doi:10.34727/2022/isbn.978-3-85448-053-2_13.
- E. Singher, S. Itzhaky. Easter Egg: Equality Reasoning Based on E-Graphs with Multiple Assumptions. *FMCAD 2024*. doi:10.34727/2024/isbn.978-3-85448-065-5_13.
- Y. Zhang, Y. R. Wang, O. Flatt, D. Cao, P. Zucker, E. Rosenthal, Z. Tatlock, M. Willsey. Better Together: Unifying Datalog and Equality Saturation. *PACMPL* 7 (PLDI), Art. 125, 2023. doi:10.1145/3591239.
- C. W. Brown. Open Non-uniform Cylindrical Algebraic Decompositions. *ISSAC 2015*, pp. 85–92. doi:10.1145/2755996.2756654.
- R. J. Bradford, J. H. Davenport. Towards Better Simplification of Elementary Functions. *ISSAC 2002*, pp. 16–22.
- M. England, R. Bradford, J. H. Davenport, D. Wilson. Understanding Branch Cuts of Expressions. *CICM 2013*, LNCS 7961, pp. 136–151.
- S. Landau. A Note on "Zippel Denesting". *J. Symbolic Comput.* 13(1):41–45, 1992. doi:10.1016/0747-7171(92)90004-N.
- D. J. Jeffrey, A. D. Rich. Simplifying Square Roots of Square Roots by Denesting. In M. J. Wester (ed.), *Computer Algebra Systems: A Practical Guide*, Wiley, 1999.
- J. Blömer. Denesting by Bounded Degree Radicals. *ESA 1997*, LNCS 1284, pp. 53–63; *Algorithmica* 28(1):2–15, 2000.
- G. Lecerf. Improved Dense Multivariate Polynomial Factorization Algorithms. *J. Symbolic Comput.* 42(4):477–494, 2007. doi:10.1016/j.jsc.2007.01.003.
- G. Lecerf. New Recombination Algorithms for Bivariate Polynomial Factorization Based on Hensel Lifting. *AAECC* 21(2):151–176, 2010.
- F. Johansson. Calcium: Computing in Exact Real and Complex Fields. *ISSAC 2021* (arXiv:2011.01728).
- A. Baker. Linear forms in the logarithms of algebraic numbers. I. *Mathematika* 13(2):204–216, 1966. doi:10.1112/S0025579300003971 (with parts II and III, *Mathematika* 14, 1967).
- The REDUCE manual, Redlog chapter: the standard, tableau and Gröbner simplifiers.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
