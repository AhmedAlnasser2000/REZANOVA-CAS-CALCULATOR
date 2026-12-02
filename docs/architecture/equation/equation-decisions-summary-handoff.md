# Equation — Decisions Summary (handoff for review)

Date: 2026-12-01. Status: **a summary of decisions already taken, shared for suggestions.** Written for an outside reviewer who has not seen the repository.

It summarises what was decided after the round-2 review of Phase 2:
- the settled Phase 2 plan;
- the math input language;
- the lightbulb design;
- the move to a native Rust core.

The authoritative records are the [Equation roadmap](equation-reconstruction-roadmap.md) and the [math input language specification](../input/math-input-language-spec.md). We ask for suggestions, risks and better alternatives (§8), with real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence; React and TypeScript in the browser, and the same page inside a Tauri desktop shell).
- **Equation**, the universal solver, was rebuilt in Phase 1: 17 stages, about 25,800 lines of TypeScript.
- **Results on a 1,540-problem corpus** (3,080 runs over ℝ and ℂ):
  - no failed verifications, crashes or internal errors;
  - a median of 6 ms per run.
- **Development is paused.** When it resumes, the order is the native Rust core (Wave 0), then Phase 2.

## 2. Ground rules (current)

1. **Exact and verified:** every answer is checked independently.
2. **No partial answers, ever:** a complete answer, a typed refusal, or a proof of impossibility.
3. **No caps:** runs end only at typed work, memory or user-Stop limits. Timing figures are comparison targets, never limits.
4. **No heuristics and no silent guessing.** Every inferred reading is visible and switchable. Choosing among complete methods is not a heuristic.
5. **No shared math logic between workspaces, and no copying**; each workspace rebuilds what it needs natively. Three approved exceptions:
   - **the math input language** (grammar, symbol table, built-in registry, binder) is shared language infrastructure that never evaluates, simplifies or solves;
   - **big integers** are shared, replacing JavaScript's built-in BigInt;
   - **Equation's ODE work** reads Integration's indefinite integrals, read-only.
6. **Our own code:** no outside math libraries (no GMP, FLINT, PARI or big-integer crates), at runtime or in tests. Files stay under 1,000 lines.
7. **New result structures** need an approved contract extension.
8. **Galois-group work** is approved for Phase 2.

## 3. Phase 2 (settled; written once, in Rust, after Wave 0)

**Waves:**
1. **Housekeeping and the benchmark harness, with ladder grading, early.**
2. **The algebra and CAD speed spine:**
   - native factorization: Monagan–Tuncer sparse Hensel lifting; Trager plus relative van Hoeij over number fields; van Hoeij recombination;
   - multi-modular F4 with the Gröbner walk, always ending in exact checks;
   - Strzebonski's exact zero test, homogeneity by cases, several verifier orders;
   - virtual substitution.
3. **Real quantifier elimination and parametric systems:**
   - a single-cell core shared by CAlC-1 (satisfiability) and NuCAD (parametric quantifier elimination; the app's fallback after a CAD work stop and the tests' cross-check);
   - one `RootOf` design;
   - option A: Generic RUR plus the discriminant variety plus KSW comprehensive Gröbner systems, with a saturation split for positive dimension.
4. **Complex numbers and certified numerics:**
   - C1–C7, composed sums, unwinding numbers, contour-proven complex roots;
   - certified pavings on explicit bounded boxes (rung 4, with guardrails);
   - Strzebonski's decomposition for systems transcendental in the first variable.
5. **Kernels, families and presentation:**
   - kernels and families (implicit-root interval ends), floor tier T1 and the single-floor rewrite;
   - radical forms and Galois work: Cardano, Viète and Ferrari; subfields before Ferrari; abelian roots as cosines; BFHT → Blömer → Landau denesting; Galois groups with two-half proofs;
   - presentation.
6. **Last:**
   - the verification report and the benchmarks (Kamke, Mathematica and SageMath examples, olympiad tests on a per-PR or weekly split by measured time);
   - then ODEs and recurrences: the holonomic layer, core pFq, d'Alembertian solutions.

**Out of Phase 2:** matrix equations, deflation, floor tiers T2–T4, PDEs and special functions beyond core pFq go to Phase 3. Results conditional on Schanuel's conjecture stay off.

**The outcome ladder:** exact; impossibility proof; exact representation; certified numeric; typed refusal (scope or resource); wrong. Grades: pass, weaker form, gap, fail. Time is never a grade.

## 4. The math input language (adopted 2026-12-01)

- **Two layers:** natural typeset math rows, and declaration rows: `let`, `var`, `param`, `function`, `sequence`, `index`, and later `field` and `matrix`, with an optional `where` clause.
- **Binding:**
  - a typed symbol table with simple sorts and guards;
  - two passes, so declarations work in any row order;
  - local binders for Σ, ∫ and ∀;
  - no recursive `let`; redeclaration is an error.
- **Binding order:**
  1. explicit declarations and `@name`;
  2. strong built-ins (log_b, Li_s, Γ, ζ, ₚF_q);
  3. inference;
  4. weak built-ins (W, J, P, H, L), bound only when undeclared and the call matches their signature;
  5. defaults: ISO 80000-2 subscripts, commas for multiple indices, adjacent letters as a product.
- **The user's three changes to the reviewed spec:**
  - an undeclared letter before brackets is a product shown with a switch, not a blocking question;
  - no "looks like a word" hint, because that would be a dictionary;
  - inferences are documented as visible defaults, never as certainties.
- **Notation:**
  - differential forms (M dx + N dy = 0) are their own node, so no solution curve is lost;
  - fractional derivatives name their convention (Caputo or Riemann–Liouville).
- **Representation:** a lossless surface tree, then bound symbols that record where each meaning came from.
- **Compute Engine** is removed from Equation's input, because it reorders letters even in raw mode (mass → a·m·s·s).
- **Completion** is a prefix lookup in declared names, keywords and the built-in registry; never AI.

## 5. The lightbulb (adopted 2026-12-01)

- **The page stays quiet:** readings are not printed under rows.
- **Yellow bulb:** only on the row being edited, when that row contains a reading with an alternative.
- **Blue bulb with a red wavy underline** under the exact symbol: a problem that blocks solving. It shows on any row until fixed, and Solve waits.
- **The menu** (click or Ctrl+.) has four kinds of line:
  - **reading:** what was understood, and the rule;
  - **switch:** the alternative reading, saved as a declaration and undoable;
  - **fix:** problems only; rewrites the row so it has one reading;
  - **explain:** a card with the reason; changes nothing.

  Only these fixed actions; never AI.
- **The Names chips** remain the overview of every reading.

## 6. The native core (adopted 2026-12-01; revises the October plan of "Rust after the other workspaces, desktop-first")

- **Rust first, before Phase 2.**
  - **0a:** a measured speed spike (one hot part, such as univariate factorization or CAD lifting, timed in TypeScript, WebAssembly and native), then the math input language in Rust with its acceptance cases.
  - **0b:** wiring the declaration rows, chips and lightbulb, plus the result-contract extension (`problemContext`: declarations, bound symbols with origins, binding notes).
  - **0c:** Equation's Phase 1 core ported to parity.
- **WebAssembly first, on web and desktop alike,** in the existing worker, with the existing Stop and runtime shell. A native desktop build comes later.
- **Big integers, our own:**
  - inline small values;
  - schoolbook, Karatsuba, Toom–Cook 3 and FFT multiplication;
  - Knuth and Burnikel–Ziegler division;
  - Euclid, Lehmer and half-GCD;
  - Newton roots and perfect-power tests;
  - divide-and-conquer decimal conversion;
  - Montgomery arithmetic;
  - 32-bit digits in WebAssembly, 64-bit natively.

  Tested by randomized comparison against JavaScript's BigInt and by algebraic identities, and timed against it.
- **Sharing:** only big integers. Fractions, polynomials and everything above stay per workspace.
- **Parity:**
  - each of the 3,080 corpus runs must give the same mathematics (the same solution set, checked by the verifier, not by text) and be never worse on the ladder;
  - solving what TypeScript stopped on is welcome, and wrong is never allowed;
  - the TypeScript engine is the referee until every run passes, then it is retired.
- **When the TypeScript engine is removed,** Graphing's link to the complex sampling under Equation is dropped (revised 2026-12-02: Equation does not wait for Graphing's rewrite). How Equation reaches Integration for ODE integrals is decided separately.

## 7. Still open

- **Further editor features,** beyond completion and the lightbulb.
- **Each contract extension**, approved when built.
- **The shape of the speed spike** (§8).
- **Merging the planning records.**

## 8. Questions for the reviewer

1. **The speed spike.**
   - Which kernels best predict real performance?
   - How do we compare TypeScript, WebAssembly and native fairly (warm-up, sizes, the corpus versus micro-benchmarks)?
   - What result would argue against the plan?
2. **Big integers.**
   - Thresholds between the multiplication and division algorithms.
   - Small-value representation.
   - 32-bit digits in WebAssembly without 64×64→128 multiplication.
   - Test design against JavaScript's BigInt.
   - Known pitfalls.
3. **Rust layout under the sharing rules:** the crates (language, integers, per-workspace engines), and what crosses the WebAssembly boundary (LaTeX rows in, schema-7 result documents out).
4. **Stop and work budgets in WebAssembly:** cancellation inside long computations, and threads later (shared memory, cross-origin isolation in Tauri and on the web).
5. **Determinism:** identical answers in WebAssembly and in a later native build, when floating point is used only for guesses that are then proven exactly.
6. **Parity tooling:** exporting the corpus as fixtures, comparing solution sets semantically, and handling changed work counts.
7. **Risks** of porting before Phase 2, and how to keep Phase 2 from stalling.
8. **The lightbulb design**, critiqued against editors you know.
9. **Conflicts** between the input language specification and the Rust plan.

## 9. Please do not propose

- outside math libraries or CAS, at runtime or in tests (GMP, FLINT, PARI, num-bigint and similar);
- shared or copied math logic beyond the three exceptions in §2;
- heuristics, partial answers, or AI suggestions in the editor;
- time caps.
