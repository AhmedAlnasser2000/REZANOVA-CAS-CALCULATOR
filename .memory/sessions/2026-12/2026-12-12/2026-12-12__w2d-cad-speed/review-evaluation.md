# W2d: evaluation of the outside reviews

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-12. The user named two reviews of `docs/architecture/equation/w2d-cad-speed-handoff.md`, from Gemini and from GPT Astra 6.3. **Review A** (`review-a.md`) is evaluated here. The second upload was the handoff itself, byte for byte, so **review B is still to come**. Which reviewer wrote A is to be confirmed by the user. Decisions wait until both reviews are evaluated.

**How review A was checked:**
- **Exactly:** every algebraic claim that can be computed, in SymPy 1.14.0 (a scratch environment, used as a cross-check tool only).
- **Against our code:** every claim about today's behaviour, by reading `cad/verify.rs`, `cad/fiber.rs`, `cad/sign.rs` and `cad/decompose.rs`.
- **By reasoning:** the soundness arguments, checked step by step.
- **Not checked:** the literature claims. No publisher is reachable here; they are listed for the user below.

**Overall:**
- Review A approves the gate's priority and the embedded number fields. It revises the lifting design in a way we accept.
- It found three errors of ours: the IMO case's equality point, the parity claim in the homogeneity draft, and the precision schedule.
- It found one real gap in today's verifier.
- Every computation it states is exact.

## Checked exactly: all correct

| Claim | Check |
| --- | --- |
| IMO certificate 27(81Q⁴ − 512F²) = (4S − 3Q)²((4S − 15Q)² + 18Q²) + 512·S·T², S = (a + b + c)², T = (2a − b − c)(2b − a − c)(2c − a − b) | holds; 27 terms on each side |
| F = (a − b)(b − c)(a − c)(a + b + c) | holds (the same identity as our derivation's −(a − b)(b − c)(c − a)(a + b + c)) |
| Witness (√2 + 3, √2, √2 − 3): Q = 24, F = 162√2 = (9√2/32)·Q² | holds: equality at M = 9√2/32 |
| The tensor norm of (y + 2x)t at x = √2, y = 2√2 vanishes identically, though the specialization is 4√2·t | holds (today's code already falls back to the coefficient-field norm in this case) |
| Res_t(−2t + 1, t) = −1, and q(1/2) = 1/2 > 0: sign = sgn(Res)·sgn(A)^d | holds |
| N(t − √2) = t² − 2 and N(t − 1) = (t − 1)² over ℚ(√2): a field norm needs root selection, and its multiplicity is not the fibre's | holds |
| Case 5: real roots in z exactly for 1 ≤ x² + y² ≤ 9 | holds |
| Case 6: the cubic's discriminant in z is 108(x³ − y²) | holds |
| Case 3 regression point (1, 1, −1/3); case 7: the origin of the (x, y)-plane is off the compatibility curve | holds (by hand) |

## What review A corrected in our work

1. **Case 8's derivation had the wrong equality point.**
   - Ours: (1 − 3√2/2, 1, 1 + 3√2/2), where F/Q² = −9√2/32, the minimum.
   - The maximum is at (1 + 3√2/2, 1, 1 − 3√2/2), the review's witness scaled.
   - The expected answer M ≥ 9√2/32 is unchanged. Fixed in `benchmarks/equation/cases.jsonl` (`w2-cadspeed-008`).
2. **"Strzeboński's exact zero test" is not a named method.** The review found no such test. Its source is the 2006 validated-numerics CAD (with Mathematica's documented zero-test options), and we had no precise reference either. The attribution is removed from the roadmap and the spec; the design keeps "exact zero decisions" under its own name.
3. **Homogeneity needs no parity on the negative chart.** Scaling by λ = 1/|v| > 0 maps v to ±1 with a positive multiplier λ^d, so every atom keeps its sign. Our draft's "sign known from d's parity" applies only when the two charts are merged by a negative scale. Accepted.
4. **A separation bound is the wrong start for a sign's precision.** It bounds distances between distinct roots, not the size of a nonzero value, and predicts nothing about a typical sign. Rejected from our draft; adaptive precision stays.
5. **A geometric budget split can lose a success.** With 100 units left, an order needing 51 fails under a 50/25/… split. Accepted: one ranked attempt first.
6. **Our handoff misdefined sotd.** It sums the total degrees of the monomials of every projection set, not one degree per polynomial. Corrected in the spec.

## Checked against our code

- **The verifier already compares whole sets** (`verify.rs`, step 2). Every cell of the second decomposition is checked: the answer must contain its sample exactly when the rows hold there. The review's requirement (no symmetric difference; positive answer samples alone are not enough) is already met.
- **The verifier's "other order" is not always another order.** Only the free variables (parameters and unknowns) are reversed. Bound variables keep their place.
  - With one free variable, the second decomposition runs in the solver's own order. This covers IMO P3 (M) and every one-parameter quantified case, such as `w3-qe-001` to `013`.
  - The verifier claims an independence it does not have there. The review: respect quantifier blocks, permute within blocks, require a distinct whole tuple, and where only one legal order exists, a typed inability or a separate policy.
  - **This needs the user's decision.**
- **Lazard nullification:**
  - today, fibres on a nullified cell come from the Lazard evaluation;
  - signs for truth come from the original atoms through `sign_at`, so a nullified atom gets its true sign 0.
  
  This is what the review requires ("the residual controls lifting, the original controls truth"). The planned sign sweep must keep it.
- **The solver and the verifier share one context,** and with it the per-context refinement cache. The review recommends separate deterministic cache state for each. To be settled in the build; no decision needed.
- **Case 5 (order-1) in detail:**
  - the primary decomposition costs about 12M units;
  - the verifier costs 18.6·10⁹: 11.2·10⁹ in its second decomposition, the rest in its exact sample checks, where the zero signs are.

  The review's "a free primary solve saves about 2%" is, if anything, an overestimate: it saves under 0.1%.

## The review's design, point by point

**Q1, fibres.** Adopted, as a revision of our draft:
- **The structure:**
  - the parent's embedded field K is kept;
  - linear sections are taken directly (−B/A in K);
  - the projection's certified nonzero discriminants and resultants skip square-free and coprimality work;
  - otherwise a square-free, pairwise coprime basis over K by gcd splitting, with **no general factorization**;
  - each block's real roots are isolated directly, or by the norm of the block with endpoint signs;
  - the field is extended only when a child needs one field.
- **The endpoint test is sound** (checked by reasoning):
  - an isolator of one distinct real root of N(h) holds at most one root of the square-free block h, which is simple;
  - its rational ends are not roots of N, hence not of h, so h(l) and h(r) are nonzero elements of K whose signs terminate;
  - h has the root exactly when they differ.

  Today's code does this already, but on the unreduced fibre f: an even-multiplicity root then never changes sign and falls to the Liouville zero test. Making the fibre square-free first removes those zero tests.
- **N(h) is a power of β's minimal polynomial over ℚ** for irreducible h, so its square-free part is that minimal polynomial (checked by degree count; a standard fact), and no second factoring is needed.
- **The direct isolator is standard:** the Möbius-transformed Descartes test on (1 + u)^n·h((l + ru)/(1 + u)), with exact tests for ambiguous coefficients. The crossover between it and the norm is to be measured, as the review says.

**Q2, exact zeros and the stack sign sweep.** Adopted.
- **The sweep:**
  - each tracked, non-nullified specialization is written g = c·∏ bⱼ^mᵢⱼ with coprime, square-free, monic bⱼ;
  - signs then follow from the root order: c's sign on the right; zero at an owner's roots; a flip at odd multiplicities;
  - a check at the left end against (−1)^deg·sgn(c).

  This replaces most per-sample `sign_at` calls with sign bookkeeping. It is sound by continuity (checked by reasoning) and complete only for polynomials whose roots are all in the stack. Equational-constraint lifting skips roots, so those signs stay separate queries, as the review says.
- **The table of exact decisions is correct** (checked by reasoning):
  - remainder modulo an irreducible relative polynomial;
  - for a square-free reducible h, the gcd with p and its sign change on the isolator (a nonconstant gcd alone proves nothing);
  - field reduction modulo the minimal μ.

**Q3, hard nonzero signs.** Adopted:
- **The signed resultant.** At a linear section, sgn q(−B/A) = sgn(Res)·sgn(A)^d, and more generally when the section polynomial has exactly one real root; use it only when projection supplied the exact signed expression.
- **A local Sturm–Tarski query.** sgn q(β) = V(l) − V(r) on the signed remainder sequence of (h, h′q); the theorem is standard, Sturm–Tarski in Basu–Pollack–Roy. Signed remainders only: pseudo-remainders can flip signs.
- **The rest:** adaptive precision from 32 or 64 bits, safeguarded quadratic interval refinement, and enclosures keyed by exact root identity.

**Q4, verifier orders.** Adopted:
- legal orders only (quantifier blocks respected);
- a distinct whole tuple, not every position;
- ranking by the review's T1 greedy score (gmods first; from Pickering et al. 2024, unread), with Brown, sotd and the review's experimental score measured beside it;
- one ranked full attempt first, with bounded probes as a later experiment.

The single-legal-order case goes to the user (above).

**Q5, homogeneity.** Adopted for the method:
- positive scaling;
- the pivot is the first scaled quantified variable, with the other scaled variables bound later; the proof by bijection through the remaining quantifiers was checked by reasoning;
- v = 0 by substitution, and the origin checked explicitly.

The review's one-chart reduction for case 8 is sound (F and Q are invariant under cyclic permutation; degree 4 makes the multiplier positive), but it needs symmetry detection, which is new machinery. Two choices go to the user:
- **Region answers as cones:** this changes outputs and cell structure.
- **Weighted homogeneity:** deferred.

**Q6, QEPCAD B.** Agreed: the gap is shown, its cause is not.
- **Like-for-like:** comparisons must pin the same order, prefix and request, and report our primary solve apart from our verifier.
- **Trial evaluation:** we keep truth propagation and "lifted on demand" stacks for bound levels; whether we skip stacks by trial evaluation (Collins–Hong; Iwane et al. Lemma 3) is to be checked in the code at Gate 0.

**Q7, the order of work.** Adopted:
- **Gate 0 first:** exclusive work counts, and replayable captures of the worst fibres;
- **then three quick experiments:**
  - the worst case-3 fibre on both isolators;
  - every legal verifier order for cases 5–7;
  - how many exact sample signs the stack sweep removes.

  These decide when to build fields and when to keep norms.
- **The review's extra mutations are adopted:**
  - dropping an even multiplicity;
  - merging overlapping roots;
  - selecting the wrong conjugate;
  - treating a square-free quotient as a field;
  - erasing a leading sign;
  - using a Lazard residual for truth;
  - cancelling at a pole;
  - crossing quantifier blocks;
  - omitting a component;
  - merging the charts for an odd atom;
  - a warm cache across runs.

**Deferred, as the review advises:** dynamic evaluation at a chosen root, and one-sided modular certificates. Each needs a measured reason first.

## Not checked: papers for the user, by priority

1. A. Strzeboński, E. P. Tsigaridas, ISSAC 2011, Remark 6, §3.2, §5, Tables 1–4: norm filtering and the crossover between the norm and direct isolation.
2. H. Iwane, H. Yanami, H. Anai, SNC 2011, §4.2 (Lemma 3), §§5.1–5.3, Lemma 5: avoiding algebraic work in lifting, and trial evaluation.
3. J. H. Davenport, A. Nair, G. Sankaran, A. K. Uncu, ISSAC 2023 (arXiv 2302.05813), Theorems 3.3 and 4.1: whether our reduced equational-constraint projection is justified on nullified cells.
4. L. Pickering, T. del Río Almajano, M. England, K. Cohen, JSC 123 (2024), Tables 8–10: the T1 ordering heuristic.
5. C. W. Brown, MOTS 2002.1, §§2.3 and 6.2: the cost of primitive-element conversion.
6. S. McCallum, A. Parusiński, L. Păunescu, JSC 92 (2019), Definition 2.6: ordinary against Lazard specialization (used today; Definition 2.6 to re-read).

Optional:
- H. Baker's thesis, §7.1.2 (QEPCAD B's sample representations);
- Dolzmann–Seidl–Sturm 2004, §2.1 (sotd);
- del Río–England, CASC 2022;
- Abbott's quadratic interval refinement.

## Decisions pending (after review B)

1. **The lifting design:** review A's route (embedded parent field, coprime basis by gcd splitting, direct or norm isolation, deferred field extension), measured at Gate 0, against our draft's eager primitive element and full factoring.
2. **The verifier where only one legal order exists:**
   - a same-order second decomposition, recorded as such (today's behaviour);
   - a typed inability to verify;
   - or another independent check.
3. **Homogeneity's scope:** quantified statements only, or region answers as cones too (outputs change); weighted homogeneity deferred.
4. **Gate 0 and the three experiments before any new path is built.**
