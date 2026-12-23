# Integration stage 9A: mixed towers

**Status (2026-12-23):** plan approved by the owner; C0 (these records) built on `claude/integration-9a` from `main`
`33591108d`; G0a (the study before the outside review) is under way. No engine code yet. Dossier:
`.memory/sessions/2026-12/2026-12-23/2026-12-23__integration-9a/`. Papers and reading notes (`literature-notes.md`)
stay in the branch's git-ignored `.task_tmp/integration-9a/`.

## 1. What 9A is

Stage 9 decides integrals that mix algebraic functions (√, roots of polynomials) with eˣ and log, such as e^{√x} or
√(1 + eˣ). 9A builds the fields those integrands live in and carries symbolic constants through the existing layers.
9B (e^/log over an algebraic base), the research step, 9C (algebraic over an e^/log base) and 9D (both orders)
integrate in them.

Today Rust has towers of e^/log over Q(x) (PORT2–3) and towers of algebraic levels over Q(x) with complete algebraic
decisions (PORT4). Neither may sit on the other, and every constant is rational or algebraic.

## 2. Owner decisions

2026-12-15:
1. **Transcendental constants (e³ from e^{x+3} beside eˣ, log 2 from log(2x) beside log x): full support in 9A**, as
   named symbols, through every layer (rational, exponential and logarithmic towers, algebraic curves).
2. **Constants of a mixed tower by the algebraic route:** they are the tower's elements algebraic over its constant
   base (Bronstein, *Symbolic Integration I*, Corollary 3.3.1), found by specialization, PORT4's constant field and
   lifting, completeness by equal degrees. The roadmap's route (orders, then the kernel of D by Barkatou's solver) is
   replaced; the roadmap row is reworded.
3. **The builder is in 9A:** integrand expression → certified mixed tower. The page refuses mixed integrals until
   9B/9C.
4. **An outside review of this plan before building**, its points checked against the literature and recorded.

2026-12-16:
5. **Assumed independence blocks only "not elementary".** An antiderivative found over constants assumed independent
   stays correct if they are dependent (Bronstein 1990, p. 171, citing Davenport 1981); it is returned, verified by
   differentiation, with every denominator built from those constants stated as a nonzero condition. "Not elementary"
   needs proved independence, otherwise "undecided" with the constants named.
6. **Branch constants are fixed by a stated region.** log(x²) − 2·log x is 2πi times an unwinding number (Corless,
   Jeffrey, Watt, Bradford, Davenport); the engine's local-branch practice states the region where it is 0 (x > 0) as
   a condition. No π symbol.
7. **Reduced towers** (Cherry 1985, Appendix, Theorem A.1): the builder rewrites fractional powers of logarithms as
   radicals, e^{½·log x + x} → √x·eˣ. This does not bring special functions in: answers in Ei, erf or elliptic
   integrals stay outside New Integration (owner, 2026-10-12, a separate future workspace). Reduced towers give
   readable answers, one canonical tower per integrand, and keep that future work possible without rebuilding towers.
   Side effect, stated: an integrand like e^{½·log x + x} becomes mixed (√x below eˣ), so its decision waits for 9B;
   nothing users see changes, since the app does not adopt logarithmic towers yet and 9B–9D come before wiring.
8. **12 gates, three pull requests:** G1–G5 (the towers), G6–G10 (the layers over symbolic constants), G11 (the
   finale).

2026-12-23:
9. **The plan is approved.**
10. **The study comes before the review** (the owner's proposal): G0 is split, G0a before the outside review and G0b
    after it, so the handoff states what the repository has and what was measured. It still comes before any building
    (decision 4).
11. **Proved theorems only; Schanuel's conjecture is not assumed.**
    - A claimed proof posted in December 2026 is unreviewed.
    - Independence is certified only by the theorems in §3.
    - Where only Schanuel would give independence, the constants count as assumed under decision 5: an antiderivative is still returned, verified by differentiation; "not elementary" becomes "undecided".
12. **Certified numerics come from the shared certified-numerics crate,** a deliberate exception to the no-shared-math rule, built and owned by its own session (owner, 2026-12-23 and 2026-12-24). Integration is its first user.
    - G1's proofs that a quantity is nonzero, and its logarithms for relation finding, use it.
    - Those numeric parts wait for the crate's ball core and its exp and log.

## 3. The mathematics it rests on (sources read; details in `literature-notes.md`)

- **The structure theorem with algebraic levels.** Bronstein's book, Theorem 9.3.1 (Risch 1979) and Corollary 9.3.1
  with the algorithm on p. 285: in an elementary extension of C(x) (algebraic generators allowed) with constants C, a
  new log a or e^b is a monomial exactly when a rational linear system has no solution; a solution gives the
  dependency and the constant it introduces (Example 5.2.1: log(2x² + 2x) = log 2 + log x + log(x + 1)). Hebisch
  2018 (Lemma 12) states it for any l-closed field: algebraic levels add nothing to the span W. Blake 2026 (Part III,
  p. 6) found 7 false "not elementary" certificates without it. Theorem 9.4.1 is Rothstein–Caviness.
- **Constants.** Corollary 3.3.1 (constants of an algebraic extension = algebraic closure of the old constants) and
  monomials keep constants, so a tower's constants are its elements algebraic over its constant base. Chèze–Lecerf
  2007: the same field is the field of definition of the absolute factors.
- **Regular extensions** (Bronstein 1990, p. 128): each algebraic level needs the algebraic closure of the field
  below in it (y² = x over Q(x)(eˣ) lives over Q(x)(√x)); 9B–9D assume it.
- **Blake does not check the constants** (Part II, (T4) "out of scope"): 9A does, with a certificate.
- **Independence that can be proved.** The full table, with pages, is in `literature-notes.md`.
  - **Exponentials:** e^{α₁}, …, e^{αₙ} with algebraic αᵢ that are linearly independent over Q are algebraically independent (Lindemann–Weierstrass). Baker 1975, Thm 1.4 (p. 6), also decides whether Σβᵢe^{αᵢ} = 0.
  - **One logarithm:** log α is transcendental for algebraic α ≠ 0, 1 (Hermite–Lindemann), π included.
  - **Several logarithms:** only linearly independent over Q̄, together with 1, when the αᵢ are multiplicatively independent (Baker 1975, Thm 2.1, p. 10). Also β₀ + Σβᵢ log αᵢ ≠ 0 whenever β₀ ≠ 0 (Thm 2.2, p. 11). So once the multiplicative relations are known (G1), whether a linear form in logarithms is zero is decided exactly.
  - **π with e^{π√d}:** algebraically independent (Nesterenko 1996, Cor. 6, p. 1322; Gramain, ICM 1998, Cor. 5, p. 176).
  - **Gel'fond's α^β, α^{β²} (β cubic):** independent (Baker, Cor. of Thm 12.1, p. 118). These are not met in 9A's integrands.
  - **Open:**
    - two logarithms, algebraically;
    - e^{a} with log b (e with log 2);
    - e with π;
    - log π, even its transcendence (Baker, p. 119).

    Each would follow from Schanuel's conjecture.
  - **Schanuel is not assumed** (owner, 2026-12-23). The December 2026 AI-generated claimed proof is unreviewed. FLINT's development head relies on it; 9A does not.
- **Zero tests (decision 5's split).**
  - Numerics prove only that a quantity is nonzero: a certified ball that excludes 0. The balls come from the shared certified-numerics crate, owned by the numerics session (owner, 2026-12-23/24).
  - Zero comes only from the theorems above or from exact algebra.
- **Relations (G1).**
  - **Rational arguments:** exact by factoring (logarithms of primes; every e^{p/q} a power of one e^{1/L}).
  - **Algebraic arguments:** candidates by LLL or PSLQ, each checked exactly in the number field. Proving that no other relations exist needs a complete algorithm: Ge 1993, to which Lenstra–Silverberg 2018 (Prop. 8.2) defer.

## 4. The gates (build order; each reported before its commit)

| Gate | Content | Exit evidence |
| --- | --- | --- |
| C0 (built) | Records: 9A planned (spec, roadmap row reworded, decisions 1–9, journal, current state, dossier); INTEGRATION-TS-REMOVAL (#119) and DEAD-CODE-REMOVAL1 (#142) closed; the 2026-12-20 answer lifecycle in the roadmap. | Memory check green. |
| G0a (done 2026-12-24, §8) | Study, read-only, before the outside review: where each Rust layer assumes constants in Q or a number field and what it needs over Q(c₁, …), with sizes; the fixture corpus checked exactly (scratch); both constants methods over Q(c₁, …) tried on real cases; the independence table drafted; the review handoff refined with these results. | G0a report; the refined handoff. |
| G0b | The outside review checked against the literature; the constants method and the independence table settled. | G0 report; the gate list confirmed or changed (recorded the same day). |
| G1 | Symbolic constants: Q(c₁, …, c_k) and its algebraic extensions as one exact field type; each symbol's source (e^α, log β) and independence certificate or "assumed"; relations found and normalized (e⁶ = (e³)², log 4 = 2·log 2, e^{3/2}). | Field laws, relation normal forms, certificates replayed. |
| G2 | The mixed field: levels of any kind in any order over Q(x), coefficients in G1's field; arithmetic, the derivation (implicit for algebraic levels) checked by dual numbers; embeddings; algebraic levels proved irreducible and separable over their actual parent. | Laws, derivation checks, irreducibility certificates. |
| G3 | Constants of a mixed tower (the algebraic route) and each algebraic level's regular extension (the algebraic closure of the field below in it). | P4 finds √2; y² = x over Q(x)(eˣ) adds no constant and lives over Q(x)(√x); certificates replayed. |
| G4 | e^/log admission by the structure theorem: W kept along the tower; the rational-coefficient system with number-field and symbolic constants; a dependent level's invariant (replacement, refined generator θ = θ′ᵈ, or a new constant symbol); branch constants fixed by region. | Every admission replayed with producers refused; dependent cases give their invariants. |
| G5 | The builder: expression → reduced, certified mixed tower (structure theorem before each new e^/log; fractional refinement; radicals of exponentials absorbed, Blake II Lemma 3.2; Cherry's reducedness; irreducibility over the actual parent); the integrand as an element. | Blake's dependent cases, the review's P1–P9 and N1–N8 built; first pull request. |
| G6 | The rational and exponential layers (PORT1–2) over symbolic constants. | Frozen vectors unchanged; new constant cases. |
| G7 | The logarithmic and exponential towers (PORT3) over symbolic constants: each descent to Q classified (rational unknowns stay over Q, constant unknowns over Q(c₁, …)). | Same. |
| G8 | Number fields over symbolic constants (GCD, norms, factoring, splitting and rupture fields over Q(c₁, …)(α)). | Same, with exact checks. |
| G9 | Algebraic curves over symbolic constants: integral bases, constants, places, divisors, Riemann–Roch, Hermite reduction, residues. | Same; `records-alg.jsonl` unchanged. |
| G10 | Torsion and non-torsion over symbolic constants: specialize the constants at a good rational point and reuse PORT4's proofs there (torsion injects under good specialization; non-torsion there proves non-torsion); torsion witnesses by Riemann–Roch over Q(c₁, …); the decision. | Same; second pull request. |
| G11 | The finale: the corpus end to end (towers built and certified; integrals the existing layers decide, decided over symbolic constants); proof formats and replay; 9A's frozen vectors and canonical records; both WebAssembly builds. | Third pull request. |

## 5. Why these gates

- **One certified object per gate.** Each gate ends with something that has its own checker and proof replay: a
  field, a constant field, an admission, a builder, one layer over symbolic constants. Gates are reported before
  their commits, and a reportable unit has to be checkable on its own.
- **Strict dependency order.** G1 before G2: every coefficient lives in the constant field, so the mixed field is
  built on symbolic constants once instead of being rebuilt on them later. G3 before G4: Theorem 9.3.1 assumes the
  constants of the tower so far are known. G4 before G5: the builder composes admissions. G6–G10 follow the
  layers' own dependencies: only the algebraic layer uses number fields (G8 before G9), and torsion comes last
  because it needs curves and reuses PORT4 at a specialization.
- **Size.** The layers that must work over symbolic constants hold about 55,000 code lines (rational 2.1k,
  exponential 2.4k, towers 8.8k, number fields 5.0k, algebraic curves 27.2k, finite fields and reduction 6.3k). My
  first list put them in three gates; one gate per slice keeps each review bounded and lets each slice's frozen
  vectors prove nothing changed. G9 is still the largest; if G0 shows it must split, the split is recorded the same
  day.
- **Not more.** The tower gates are each one object whose parts are only testable together (arithmetic and
  derivation in G2; the system and its invariants in G4).
- **G0 can change the list.** The constants method over Q(c₁, …) and the review's findings are settled there.

## 6. Delivery and verification

- Three pull requests (G1–G5, G6–G10, G11), opened when you say. Each gate committed once verified and reported.
- Rust only: the touched modules' tests and their dependents; new vectors from exact computations; every certificate
  replayed with producers refused; the frozen vectors and canonical records unchanged; clippy, fmt, file sizes,
  license headers, the memory check; planted faults and the full check list once on the final code; WebAssembly
  parity where exported.

## 7. The outside review (between G0a and G0b)

The outside review: a self-contained handoff (claims M1–M8, seven questions, the gate list, the literature status) is
refined with G0a's results and goes to an outside reviewer through the owner. Each answer is checked against the literature and recorded, with what is
adopted, refined or dropped, in G0b.

## 8. G0a results (2026-12-23 and 2026-12-24)

Read-only study on `main` `33591108d`. Scratch work is in the branch's git-ignored `.task_tmp/integration-9a/`.

- **Size.** 71,904 code lines in 176 modules, test harness left out.
- **Towers (PORT3) are flat:** fractions of polynomials over Z (`tower.rs`, `zmv.rs`).
  - Independent transcendental constants can be extra innermost variables with derivative zero. Z[c, x, t] is still a unique factorization domain, so canonical forms, equality and GCD carry over.
  - The descent to Q (`coefficients.rs`) then gives exactly the rational solutions. Unknowns that are themselves constants need monomials in x and t only, with coefficients in Z[c].
  - Towers have no algebraic constants today.
  - `AlgebraicTower<B>` is generic over its base, so the mixed field can be a finite extension of Q(c)(x, t₁, …).
- **The curve layer over Q(c₁, …),** by a compiler experiment repeated on 2026-12-24.
  - **Method:** its constant-field aliases were pointed at a stand-in field that has only the generic field traits (no reduction mod p, no ordering).
  - **Errors:** 470 in the library (386 in the crate, 84 in the harness), plus 92 in tests only.
  - **The crate's 386 places by class:**
    - 232 change only types;
    - 110 need G8's machinery (factoring, GCD, norms, splitting fields over Q(c)(α)): 52 functions, 2,235 lines, calling into G8;
    - 10 need new code over Q(c);
    - 34 can specialize c at a good rational point: 29 functions, 990 lines, plus 10,182 reused lines. Non-torsion carries over, and in characteristic 0 torsion injects.
  - **What compiles unchanged:** about 7,000 curve lines (Hermite reduction, Riemann–Roch, ideals, valuations, maximality).
  - **The new code:**
    - a Q-coordinate map for Q(c)(α): a common denominator in Z[c], then the numerators' monomial coefficients (about 400 lines);
    - integer row units (47 lines);
    - a Round 2 residue-field seam (63 lines).
  - **All three come from the flat view,** by reusing `mv_factor`'s certified multivariate factoring and `zmv`. New mathematics is needed only in G8 (fast GCD over Q(c)(α)) and in G10 (choosing and certifying a good specialization point).
  - **Limits:** the compiler hides follow-up errors, and code that type-checks is not yet code that works.
- **The constants of a curve over Q(c)** (exact trials on 7 curves).
  - **Fixing c can break the field:** √c splits at c = 4. It can also add constants: √2 appears at c = 2.
  - **Fixing x (and t) and keeping c bounds the constant degree** by the residue degree. The bound held in 21 of 21 trials but was often too high. Closing the gap needs one of:
    - a lifted generator whose degree meets the bound;
    - intersecting residue fields at several points;
    - a place of degree one.
  - **Hess's route** gives the constants directly, but needs integral bases over Q(c)[x], about 2,500 lines of the curve layer, in G3.
  - The certifiable route is a question for the review.
- **Fixtures.** 19 cases pass exact differentiation: the seven earlier review cases, hidden constants (√2, √c), dependent exponentials needing refinement, forced symbolic constants (e³, log 2), the reduced-tower rewrite, and the branch case. The branch case gives −2πi at x = −1 without the stated region.
  - Missing: a case where a wrong constants computation gives a false "not elementary".
- **Literature.** Five batches, read in full with pages recorded. The independence table, zero tests and relation finding are in §3.
- **Proposed gate change** (decided at G0b):
  - **Split G9 in three:**
    - G9a, the curve over C(x) and places: 6,090 lines, 39 places;
    - G9b, divisors and Riemann–Roch: 4,390 lines, 42 places;
    - G9c, Hermite reduction, residues, the logarithmic part and the proof: 7,176 lines, 101 places, holding all the new code.
  - **If G3 takes Hess's route,** the integral-model stack and factoring over Q(c) move into G3.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: claude / claude-opus-5-5 / opus-5.5 (the research and the plan, 2026-12-15 and 2026-12-16)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
