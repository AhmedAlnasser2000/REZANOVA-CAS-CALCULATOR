# Equation — Phase 1 Overview and Phase 2 Plan (handoff for review, round 2)

Date: 2026-11-30 (round 1 was 2026-11-19). Status: **Phase 1 complete; Phase 2 scope agreed but not yet ordered; two proposals open for review (§5).**

**Outcome of round 2 (2026-11-30):** both §5 proposals were adopted (positive-dimensional systems inside option A with a saturation split; certified pavings with guardrails), with the reviewer's upgrades and corrections. The decisions are recorded under "Round-2 review decisions" in the roadmap.

Written for an outside reviewer (another AI or a person) who has **not** seen the repository. Everything here comes from the repository's specifications, measurements and recorded decisions; the authoritative record is the [roadmap](equation-reconstruction-roadmap.md). Please read the ground rules (§2) first: several "obvious" suggestions are ruled out on purpose. §7 lists what we did with your round-1 review.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence; TypeScript and React, as a browser app and a Linux desktop app through Tauri). It has several workspaces. Equation, Integration, Graphing and Notebook are open; the others are retired until they are rebuilt. Integration is a separate program run by another agent.

**Equation was rebuilt from scratch in Phase 1** (17 stages, 3–16 October 2026). The old engine grew family by family: special routes for each equation shape, held together by 45 shape caps and a "peel" depth cap. The new core uses general decision procedures from the first day. It lives in `src/lib/symbolic-engine/equation/`.

**Development is paused** while the owner studies; it resumes next year. Phase 2 is being planned now so the plan is ready.

| Phase | Contents |
| --- | --- |
| Phase 1 (done) | The rebuild: exact algebra to cylindrical decomposition, certified numerics, the page, retirement of the old engine |
| **Phase 2 (this document)** | Speed and quantifier elimination, parametric systems, complex numbers, kernels and floors, native factorization and Galois work, presentation, certified numerics, verification, benchmark; ODEs and recurrences last |
| Phase 3 | Special functions on the holonomic layer (full pFq, Meijer G, Γ/Lambert W/elliptic/ζ modules), PDEs, then stochastic, delay, fractional and integral equations; the integer domain and Diophantine equations; floor tiers T2–T4 |
| Place to be decided | Matrix equations, sums of floors (a future Number Theory workspace), global History, step-by-step explanations, one editor bug |
| Later | A native Rust core (desktop and WebAssembly) after the other workspaces are rebuilt |

## 2. Ground rules (binding; please do not suggest breaking them)

1. **Exact and verified.** Every answer is checked independently before it is shown as verified.
2. **No partial answers, ever.** A problem is decided completely, or ends with a typed refusal naming the reason, or with a proof that no answer of the requested kind exists. There is no "found these; completeness not proven" outcome, opt-in or otherwise.
3. **No caps.** Runs end only at typed work, memory or user-Stop limits. Timing figures ("under 0.5 s typical") are comparison targets against other systems, never limits in code. The 10 s line that splits test runs (§4.10) schedules tests; it never limits the engine.
4. **No heuristics without the owner's approval.** A heuristic here means a method that may find answers but cannot prove it found all of them. Where only heuristics seem available, the literature is searched first for a complete method, and the owner decides. Choosing among complete methods (variable orders, which engine runs first) only changes time, never the answer, so it is not a heuristic.
5. **No shared math logic between workspaces, and no copying.** Each workspace rebuilds the logic it needs natively. Copying another workspace's code is allowed only where needed, after a discussion with the owner and their approval. App infrastructure (result contract, display, runtime, app state, input reading) is shared. **One approved exception:** Equation's ODE work calls Integration's public service for indefinite integrals, read-only.
6. **Pure TypeScript now, Rust later.** No external CAS, no new runtime math dependencies; files stay under 1,000 lines.
7. **New answer kinds need an approved extension of the result contract.** Nothing new may be smuggled through titles, prose or LaTeX.
8. **Galois-group work is approved for Phase 2** (it was gated in round 1).

## 3. Phase 1: what exists today

### 3.1 Pipeline

1. **Input.** The user types rows (equations, inequalities, ≠, ∧/∨/¬, ∀/∃) in a math editor. Unknowns are chosen automatically (x, y, z, t, then alphabetical) and are editable as "Solve for" chips. Other settings: Real | Complex, and Exact | Decimal | Both.
2. **Lowering.** The rows become a hash-consed expression graph and a relation problem: targets, parameters, conditions and assumptions. All walks use explicit stacks, so depth is never limited by recursion.
3. **Decision.** The core chooses a decision layer by the problem's mathematical shape, not by named equation families.
4. **Verification.** An independent verifier checks the answer: substitution, number-field checks, certificates, or a second decomposition in another variable order. The answer may be shown first and marked "Verified exactly" or "Certified" once checked.
5. **Result.** The answer is projected into the unified result contract (one document type, schema 7, typed answer kinds), then presented by proven display rewrites.
6. **Runtime.** Solving runs in a worker thread, with a Stop button and per-tab drafts.

**Execution context.** Every algorithm ticks a work counter. Exhaustion is a typed stop (`work`, `allocation`, `cancelled`, `result-size`). Tests use small explicit budgets to exercise the stop paths.

**Outcomes (6):** `solved` (with a set), `empty` (with a proof), `undecided`, `incomplete` (a typed refusal naming the stage or phase that owns the problem), `unsupported`, `stopped`.

**Answer kinds (14):** `finite`, `intervals`, `cofinite` ("all except …"), `union`, `case-tree` (cases on parameters), `periodic-set`, `interval-family`, `root-set` (every complex root of a polynomial), `periodic` (families in integer parameters), `parametric` (families in free continuous parameters), `reduced-form` (a proven-equivalent problem left unsolved), `cylindrical` (`Reduce`-style regions), `truth` (True/False), and `unconfirmed` (see §8).

**Value kinds:** `RootOf` (real or complex algebraic numbers with an isolating interval or box); the j-th real root of a polynomial with parameters, valid inside a case that fixes the root count; certified isolated roots and points for non-algebraic problems.

### 3.2 Machinery by stage

| Stage | Delivered | Machinery |
| --- | --- | --- |
| 1 | Design | Design, blueprint, inventory of the old engine (45 shape caps found), baseline probe |
| 2 | Exact algebra | Execution context with typed stops; rationals; modular tools; dense univariate polynomials; modular GCD with CRT; Yun square-free decomposition; subresultants; Bareiss elimination |
| 3 | Algebraic numbers | Factorization over ℚ (Cantor–Zassenhaus mod p, Hensel lifting, Zassenhaus recombination, Mignotte bound); real (Descartes / Vincent–Collins–Akritas) and complex root isolation; `RootOf` arithmetic through resultants and minimal polynomials; exact signs; certificates. Tested at degree 20, 50 and 100 |
| 4 | Representation | Hash-consed expression graph, relation problems, transform records, solution-set algebra, replay codec, verifier |
| 5 | Polynomial decision | Univariate polynomial and rational equations, inequalities and conjunctions over ℝ and ℂ, with rational or algebraic coefficients (√2, i, ∛5, `RootOf`); exclusions; `RootOf` for degree ≥ 5; radical forms for quadratic factors and pure binomials; proven empty sets |
| 6 | Generators | exp, log, the unknown in an exponent, Lambert W: kernel collection, the exponent lattice (multiplicative relations among bases), basis choice, inverse relations, the full Lambert class with exact branches, nested exp/log chains (answers such as ln 2, e^{∛4}, e^{e^e}, W₀(1)) |
| 7 | Constraints | Absolute values and real radicals nested at any depth: sign intervals, a lazy branch manager, same-base lattices, multi-base elimination and radical towers through norms; every candidate checked exactly |
| 8 | Periodic | sin, cos, tan and their inverses: trig algebraization, periodic families (π/6 + 2πk), periodic intervals, families on half-lines, intersections of families as Diophantine problems, restriction to intervals (sin x = 0 on [0, 100] gives the 32 exact roots kπ); complex exp/log/trig families (ln c + 2πik) with principal values |
| 9 | Composition | Range and injectivity reasoning at any depth: certified interval arithmetic with exact kernel bounds, a symbolic derivative, exact limits; injective cancellation (atan(eˣ) = atan(x + 1) gives {0}); a range-based zero finder; HC4 contractors; interval families through monotone pieces. Depth 3 and depth 25 are solved by the same code |
| 10 | Parameters | Case trees over ℚ(p, …): every pivot on a parameter becomes a case. One parameter gives exact intervals and points with algebraic breakpoints; several give polynomial sign conditions. Parametric roots ("the j-th real root of P(x; p)"): x⁵ + ax + 1 = 0 splits at the real zero of 256a⁵ + 3125 |
| 11 | Systems | Sparse multivariate polynomials (grevlex/lex); Buchberger with Gebauer–Möller criteria, giving reduced bases checked independently (Buchberger's criterion, cofactor certificates); FGLM; RUR; triangular infinite solution sets; elimination of kernels; exact points in one number field |
| 12 | Proof performance | Fast replay verification; measured hot paths (a depth-25 chain went from about 100 s to 0.6 s) |
| 13 | Result contract | Typed Equation outcomes and sets in the unified contract: authority, bounds, validation |
| 13b | Presentation | Proven display rewrites (radical simplification, numeric order of complex roots, residues); the `RootOf` view: a certified decimal plus "the 2nd smallest real root of …" |
| 14 | Adoption | The page: rows, chips, modes, the verified line, conditions used, copy, Stop, worker, drafts, a Guide article; browser tests |
| 15 | Certified numerics | One variable: interval Newton and Krawczyk, floating guesses inflated and proven exactly, mean-value forms, range rows, an independent exclusion cover, the "Certified" line. Square systems: HC4, Krawczyk, branch and prune, an independent cover |
| 16 | Semialgebraic | Cylindrical algebraic decomposition: Lazard projection; equational constraints (Nair–Davenport–Sankaran); Lazard evaluation over nullified cells (McCallum–Parusiński–Paunescu); partial CAD (Collins–Hong); exact algebraic samples; cell merging. ∧ ∨ ¬ rows; ∀/∃ by quantifier elimination, with True/False for closed statements; parameters through the decomposition. Verified by exact checks at each claimed cell's sample plus an independent decomposition in the reversed variable order |
| 17 | Closeout | A 1,540-problem corpus; the old engine and workspace retired |

### 3.3 Measured results (corpus: 1,540 problems, 3,080 runs over ℝ and ℂ)

| Class | ℝ | ℂ |
| --- | ---: | ---: |
| Exact (decided and verified) | 1,053 | 694 |
| Certified (isolated numeric roots or points) | 16 | — |
| Refused with a typed reason (including 247 inputs the row reader rejects) | 383 | 758 |
| Failed (verification failure, crash or internal error) | 0 | 0 |
| Killed by the 60 s development probe | 0 | 0 |
| Unreadable (not equations) | 88 | 88 |

- **Timing:** median 6 ms per run, 90th percentile 131 ms, 99th percentile 4.6 s; 14 runs take 10–60 s.
- **Largest refusal groups:**
  - absolute values and radicals of the unknown over ℂ (224 runs, C1);
  - inequalities over ℂ (195, by design: ℂ is not ordered);
  - transcendental constants with parameters (160);
  - kernels with parameters over ℂ (112);
  - non-affine kernel arguments with parameters (66);
  - mixed kernels with parameters (55).

  All of them are owned by Phase 2 rows.
- **Olympiad measurements:**
  - proven by showing the negation is empty: IMO 1983 P6, IMO 1984 P1, Nesbitt's inequality, IMO 1995 P2 (about 13 s), IMO 2008 P2(a);
  - typed `incomplete-implementation`: IMO 2001 P5 (radicals in several unknowns);
  - work stop after about 114 s in four variables: IMO 2006 P3.

### 3.4 Weak spots Phase 1 left (all owned by Phase 2)

- **Radical forms only for quadratics and pure binomials.** Every other irreducible polynomial of degree ≥ 3 is a `RootOf`:
  - x³ + x + 1, where Cardano gives a real radical;
  - x³ − 3x + 1, whose roots are 2cos(2π/9), 2cos(4π/9) and 2cos(8π/9);
  - x⁴ − 10x² + 1, whose roots are ±√2 ± √3;
  - typing x = √(5 + 2√6) returns "the largest real root of x⁴ − 10x² + 1 = 0".
- **Exact zero signs in CAD** are proven by bisecting to the Liouville bound (4,700–9,300 bits on four measured cases), although every nonzero sign is decided at 32 bits.
- **The verifier's reversed variable order** runs out of work on three cases that other orders finish in 0.2–1.3 s.
- **Four or more unknowns** often end in a work stop (CAD is doubly exponential in the number of variables).
- **Nested absolute values** (|x − |x − 1|| = 1) end in an internal error: a bug.
- **Exact real and imaginary parts** of algebraic numbers off the unit circle use resultants of degree d², which reach the work stop on sin 4x + sin 6x = 1 over ℂ.
- **Only univariate factorization** over ℚ: polynomials in several variables keep "k-th root" bounds where a factored form would give closed forms.

## 4. Phase 2: agreed scope

The order inside Phase 2 is **not** decided. Known dependencies:
- ODEs and recurrences come last;
- floor tier T1 follows the root-valued conditions of §4.2;
- radical denesting follows factorization over number fields (§4.5).

### 4.1 Cylindrical decomposition: speed and the quantifier-elimination stack

**Speed (each fix targets a measured stop):**
- **Exact zero test** (Strzebonski): prove a sign is exactly zero from the sample point's defining polynomials, instead of bisecting to the Liouville bound.
- **Verifier variable order:** try several orders, ranked by the projection's degree sum (sotd), each with a share of the work budget.
- **Homogeneity by cases:** when every term has the same degree, set one variable to 1, −1 and 0 in turn and lose one dimension (IMO 2006 P3); weighted homogeneity likewise.
- **Witness certificates:** one exact counterexample disproves ∀; one exact witness proves ∃.
- **Other speed items:** answers with parameters also checked at samples of each claimed case; cell merging decided symbolically; cases still over 1 s (a speed target, low priority).

**The quantifier-elimination stack (decided):**
1. **Virtual substitution** (Weispfenning, Košta) in front, for quantified variables of degree ≤ 2.
2. **CAD** (Lazard plus equational constraints) stays the canonical engine for region answers.
3. **One single-cell construction core inside Equation**, used by two engines:
   - **CAlC-1** for satisfiability and True/False statements (Ábrahám–Davenport–England–Kremer; Nalbach–Kremer for quantifiers);
   - **NuCAD** for parametric quantifier elimination (Brown; Nalbach–Ábrahám, arXiv 2508.00505).

   There is no CAlC-2.
4. **NuCAD's roles:**
   - **In the app, it is the fallback.** When CAD ends with a typed resource stop, NuCAD runs. Its answer is a complete, exact union of locally cylindrical cells. It is shown in strip form with one or two free parameters and as a list of cells otherwise; each cell's sample is re-checked exactly.
   - **In the tests, it is the cross-check.** Every parametric case both engines finish is compared by exact sample checks in both directions, plus a full same-set proof where that finishes.
5. **Later:** set covering inside CAlC-1 (arXiv 2601.14424).
6. **Optional, Phase 3 if ever needed:** critical-point methods and QSMA.

### 4.2 Systems

- **Nonlinear systems with parameters: option A** (a one-time choice of foundation):
  - Generic RUR (Corniquel, arXiv 2602.06817, on the Demin–Rouillier RUR core) for the main parameter branch;
  - the discriminant variety (Lazard–Rouillier 2007) for the special parameter values, with recursion on each special component;
  - comprehensive Gröbner systems (Kapur–Sun–Wang) as the fallback.
- **Root values inside conditions:** cases bounded by a root of degree ≥ 3 in the other parameters, in the style of Mathematica's `Root`. They are needed by option A, by outer-power decompositions (((z³ + z + 1)/(z − m))ⁿ = b) and by floor T1.
- **One `RootOf` design** serves both root values in conditions and roots inside kernels.
- **Nested case trees:** option A's recursion produces cases inside cases, so every internal walk must handle any depth with explicit stacks.
- **Multi-modular arithmetic** for Gröbner bases and resultants, always ending in an exact check (unlucky primes).
- **Positive-dimensional systems that are not triangular:** see the open proposal in §5.1.
- **Other system rows:**
  - complex or algebraic coefficients;
  - kernels (eˣ, sin, …) with parameters, conditions or ≠ rows, and over ℂ;
  - several targets or interval answers after elimination;
  - over- and under-determined non-polynomial systems (the latter need a certified-curve answer kind);
  - a numeric solution exactly on a range-row boundary;
  - excluding the roots of a parametric polynomial of degree ≥ 3 over ℂ;
  - verification speed for points with transcendental coordinates and for positive-dimensional and parametric systems.

### 4.3 Complex numbers (C1–C7)

- **C1:** |z|, Re z, Im z, arg z and z̄ on unknowns (the largest refusal group today).
- **C2:** such rows turned into real problems (z = a + bi) and decided by CAD, **only** when Re, Im, |z| or z̄ appear.
- **C3:** regions in ℂ as answers (discs, half-planes, annuli).
- **C4:** quantifiers and parameters over ℂ, decided directly in n complex variables (algebraically closed field), with constructible sets (equations plus ≠) as answers.
- **C5:** certified roots of non-polynomial functions over ℂ. Krawczyk on complex boxes, completeness by the argument principle, with the contour **proven** free of poles and branch cuts (no fixed radius). It replaces a temporary module Graphing still imports (an uncertified seed-grid Newton). Under rule 5, Graphing rewrites its own complex sampling natively; nothing is shared afterwards.
- **C6:** principal values (decided) extended to z^w with symbolic w, inverse trig over ℂ and Lambert W branches, with unwinding numbers (Corless–Jeffrey) tracking branches.
- **C7:** a + bi display by default, optional polar form.
- **Also:**
  - exact Re/Im of algebraic numbers through composed sums of degree d(d−1)/2 (Bostan–Flajolet–Salvy–Schost) instead of d²;
  - the complement of an infinite family over ℂ (cos x ≠ 0 means every complex number except π/2 + πk), a new answer kind;
  - the constant i in Real mode with parameters, several unknowns or orders.

### 4.4 Kernels, families, floors and input

**Kernels with parameters:**
- sin/cos inequalities with parameters;
- tan, arcs and Lambert W with parameters;
- kernel levels of degree ≥ 2 (e^{2x} + a·eˣ = 1);
- nested kernels;
- non-affine arguments (|1/(z − a)| = b);
- the unknown in an exponent (aᶻ + bᶻ = c);
- non-unit rational powers;
- mixed kernels (eˣ + a·sin x, √x + √(x + a), z + eᶻ = a);
- transcendental constants with parameters (π·x = a);
- a `RootOf` node inside kernels (e^{3x} + π·eˣ = e);
- wider Lambert W and logarithm lattices;
- tan inside mixed expressions (tan x = x, cutting at tan's poles).

**Periodic families:**
- **Interval-family ends as implicit roots.** On a piece where the inner function φ is strictly monotone, each end is "the unique solution of φ(x) = c on that piece": a `RootOf` with a transcendental coefficient when φ is algebraic, for example sin(x³ + x) > ½. No closed-form inverse of φ is needed; one, when it exists, is a display upgrade.
- **Trig arguments related by integer multiples** are reduced to one argument. Unrelated arguments (sin x > sin x²) have no periodic description, so they get a typed refusal or a bounded range with certified numerics.
- **Other family rows:**
  - families in several integer parameters under further conditions;
  - nested families (a level quadratic in its parameter, a non-quadratic inner equation);
  - complex intersections and exclusions with non-affine families;
  - two closed forms of one value ordered only by refinement.

**Radicals and absolute values:**
- dependent radicals (√(x² + 2x + 1));
- radicals in several unknowns (IMO 2001 P5);
- the nested-absolute-value bug.

**Floors, ceilings and mod (E5):**

| Tier | Scope | Placement |
| --- | --- | --- |
| T1 | One unknown; ⌊·⌋, ⌈·⌉, {·} and mod of affine arguments with rational coefficients; solved by the LCM-period method (x = L·m + r) | Phase 2, after root-valued conditions |
| Rewrite | One floor or ceiling against a constant: ⌊E⌋ = c ⇔ c ≤ E < c + 1 (ceilings likewise), for any E the engine handles | Phase 2, no dependency |
| T2 | One unknown, non-affine or irrational arguments (hides Pell-type Diophantine problems) | Phase 3 |
| T3a | Several unknowns, linear (decidable: Weispfenning, mixed real-integer linear QE, ISSAC 1999) | Phase 3 |
| T3b | Several unknowns, nonlinear (Diophantine) | Phase 3 |
| T4 | Integers only, modular equations | Phase 3 |
| T5 | Sums of floors (Σ ⌊n/k⌋) | Place to be decided |

**Input (the row reader):** `M(…)` is read today as a function application; subscripted names, ±, ∪, Max/Min, factorial, degree signs, integrals and overbars are refused.

### 4.5 Algebra foundations: native factorization, radicals and Galois work

**Factorization**, Equation's own and built natively:
- polynomials in several variables over ℚ (Wang's EEZ or sparse Hensel lifting);
- factorization over number fields (Trager's norm method);
- van Hoeij's LLL recombination, removing Zassenhaus's exponential worst case.

**Radical forms and Galois work (approved for Phase 2):**
- **R1, elementary:**
  - Cardano for cubics with one real root;
  - Viète's trigonometric form for three real roots;
  - biquadratic quartics as nested square roots;
  - Ferrari for general quartics;
  - square-root denesting by Borodin–Fagin–Hopcroft–Tompa (√(5 + 2√6) = √2 + √3).

  Large radical forms are offered as a view beside the `RootOf`, never cut off by size.
- **R2, Galois groups:**
  - Stauduhar's resolvent method (Fieker–Klüners for any degree);
  - solvability;
  - **proofs that no radical form exists** (x⁵ − x − 1 has group S₅);
  - radical forms for solvable polynomials (Dummit for quintics, Lagrange resolvents beyond).
- **R3, Landau denesting:** radicals of any index and depth, to minimal depth (∛(∛2 − 1) = ∛(1/9) − ∛(2/9) + ∛(4/9)). Blömer's depth-two algorithm is to be checked as a middle option.
- **Verification:** every radical form is checked against its `RootOf` by exact algebraic arithmetic.

### 4.6 Presentation

- Case conditions simplified and factored ("ax − cx² = 0 and x³ = 0" becomes "x = 0").
- Proven radical simplification with free symbols (√(−4(y² − 1)) → 2√(1 − y²)).
- √3·i instead of √(−3).
- Quotients cancelled (2ac/c² → 2a/c), radical products joined, signs tidied ((1 − z)/2).
- Closed forms of binomial roots inside larger values.
- Definition rows show the typed equation.
- Cells merged when equal after simplification; integer cell ends without decimals; ordering ties among non-real decimals.

### 4.7 Certified-numerics expansion

1. **Ball arithmetic** (midpoint and radius, outward rounding) first, as the foundation for complex roots and holonomic evaluation. CAD's nonzero signs are already fast, so CAD is not the reason.
2. **Fewer refusals:**
   - bounds proven automatically;
   - Descartes/Rolle counting for exponential sums;
   - the Hansen–Sengupta contractor;
   - completeness covers for inequalities and for systems after elimination;
   - exact double roots next to numeric ones.
3. **PSLQ/LLL recognition:** it proposes a closed form from certified digits, which is then proven exactly. It is never evidence that no closed form exists.
4. **Gated cases (owner decision first):** results conditional on Schanuel's conjecture; deflation or topological degree for tangent and double roots.
5. **New answer kinds:** certified curves (under-determined systems), and pavings if allowed (§5.2).
6. **Deferred until needed:** Taylor models and certified homotopy continuation.

### 4.8 Non-polynomial systems with inequalities

- **Exact class:** Strzebonski's cylindrical decomposition for systems transcendental in the first variable (J. Symbolic Comput. 2011). exp, log or trig may involve one chosen variable, with polynomials in the rest.
- **Beyond it:** see §5.2.

### 4.9 Verification

- Witness certificates (§4.1).
- The NuCAD cross-check in tests (§4.1).
- A design for independently checking impossibility proofs ("no Liouvillian solution", "no radical form").
- The detailed verification report: "Verified exactly" opens into one entry per check, which needs a new contract structure.

### 4.10 Benchmark and tests (E1)

**Suites:**
- the Kamke ODE collection (about 1,900);
- Mathematica's `Solve`/`Reduce`/`DSolve` documentation examples;
- SageMath's `solve` doctests.

Parity with other systems is claimed only from these numbers.

**The outcome ladder** (decided), strongest first:
1. exact answer, verified;
2. proof of impossibility (no solution, no elementary antiderivative, no Liouvillian solution, no radical form);
3. exact representation (`RootOf`, holonomic object, series with exact terms);
4. certified numeric (proven digits or boxes, completeness proven);
5. typed refusal, split into *scope* and *resource*;
6. wrong (always a fail; target 0).

Each case records a reference rung, the strongest known to be achievable. Grades:
- **pass:** reached the reference rung, verified;
- **weaker form:** a lower verified rung (complete and correct, but less explicit than known possible, such as `RootOf` where 2cos(2π/9) exists);
- **gap:** a refusal where more is known possible;
- **fail:** wrong.

For open research cases an honest refusal is the pass. Time is measured and published but never decides a grade.

**Olympiad cases become permanent tests:**
- up to 10 s per case on the CI runner they run on every pull request; above that, weekly;
- they run in their own CI job;
- no test fails for being slow: only a wrong answer, a crash or a step down the ladder fails a test;
- cases that do not pass yet are tested for "never wrong, never worse".

### 4.11 ODEs and recurrences (last in Phase 2)

- **S1, the holonomic layer:** functions held as a linear ODE plus initial conditions; Ore algebras; closure (sum, product, algebraic substitution); an exact zero test; series by recurrences; certified evaluation (Mezzarobba).
- **Linear ODEs:**
  - rational solutions (Abramov, Barkatou);
  - operator factorization (van Hoeij);
  - Liouvillian solutions (Kovacic for order 2, Singer–Ulmer beyond);
  - ₂F₁-type solutions (Imamoglu–van Hoeij);
  - a *proof* when no solution of a kind exists (differential Galois theory);
  - otherwise the solution as a holonomic object.
- **Core pFq:** ₀F₁, ₁F₁, ₂F₁ and their named cases (Bessel, Airy, Kummer/Whittaker, Legendre, erf).
- **E2, recurrences** (the analogue of `RSolve`): van Hoeij's finite-singularities method, preferred over Petkovšek's Hyper.
- **Indefinite integrals** come from Integration (rule 5's exception). Equation re-differentiates every antiderivative and checks it on real intervals, because Integration returns formal complex primitives (ln x where an ODE over ℝ needs ln|x|). An integral Integration cannot decide stays a typed refusal or an unevaluated, checked integral.
- **Nonlinear ODEs** are mostly heuristic territory (rule 4); class-complete methods are searched first.

## 5. Open proposals: we ask for your suggestions, ideas and alternatives

Neither is decided. Please assess the proposal, name risks, and suggest alternatives, with citations. Please double-check every citation (round 1 had one misattribution).

### 5.1 Positive-dimensional systems: inside option A, or regular chains?

**The problem.** One ledger row covers positive-dimensional polynomial systems that are not triangular, or whose dependent unknown needs a root of degree ≥ 3. It also wants a cheaper pre-reduction before CAD. The measured case is w² + x² − yz = 1, wy − xz = 0, w² + x² + y² + z² < 3, w > z ∨ y < 0, which runs out of work in 7 s today. The row was written naming regular-chain triangular decomposition (as in Maple's RegularChains). Option A, decided for parametric systems, deliberately does not build regular chains as a second framework.

**The proposal.** Handle these systems inside option A:
1. Take a maximal set of independent variables (with respect to a monomial order) as parameters, so the system is generically zero-dimensional over them.
2. The Generic RUR describes the dependent variables through one root of one univariate polynomial whose coefficients depend on the free variables. That is exactly the "dependent unknown needs a root of degree ≥ 3" case, using the shared `RootOf` design.
3. Components where that choice is not independent lie over a proper subvariety of the free-variable space, so they fall into the special set handled by the discriminant variety and recursion.
4. The same triangular form is the pre-reduction before CAD (fewer variables, equational constraints).

**What we are unsure about:**
- mixed-dimensional and non-radical ideals (multiplicities, embedded components);
- how to choose the independent set well;
- the cost of recursing on positive-dimensional special components;
- whether real-geometry questions (the number of real solutions per parameter region) stay efficient compared with RealTriangularize-style methods;
- whether the output stays readable.

**Alternatives we know of:**
- regular chains for this class only (a deliberate exception to option A);
- Gröbner-based triangular decompositions (Lazard's lextriangular, Kalkbrener, Wang's characteristic sets);
- equidimensional decomposition first.

Better ones are welcome.

### 5.2 Non-polynomial systems with inequalities: are certified pavings acceptable?

**The problem.** Regions such as eˣ + y > 1 ∧ x² + y² < 4, or sin x < y < x².
- The exact class in §4.8 covers systems transcendental in one variable.
- Beyond it, no complete method exists in general. The real exponential field is decidable only assuming Schanuel's conjecture (Macintyre–Wilkie 1996), and with sin over all of ℝ the problem is undecidable (Richardson 1968).

**The proposal.** A **certified paving** on a bounded range: boxes proven inside, boxes proven outside, and a thin undecided boundary layer whose width is stated. We argue it is an enclosure, like the certified digits of a root (ladder rung 4), not a partial list, so it would respect rule 2.

**The concern.** The boundary layer is undecided at any finite precision, which some would call partial. The owner has not decided.

**Alternatives we know of:**
- only the exact class, plus typed refusals;
- Schanuel-conditional exact methods (a gated decision);
- δ-decision procedures (Gao–Avigad–Clarke, as in dReal), which answer a δ-weakened question. Is that a different but complete statement, or a weakened answer?

We would value:
- a principled answer kind for such regions;
- how other systems present them;
- any complete method for wider classes (Pfaffian or tame functions, restricted domains).

### 5.3 Other questions

1. **An order for the Phase 2 workstreams,** with reasons (dependencies, risk, value). ODEs stay last.
2. **Missing items,** or items that belong elsewhere.
3. **Design advice for the new answer kinds Phase 2 needs**, each a contract extension:
   - regions in ℂ;
   - constructible sets;
   - complements of families;
   - implicit-root interval ends;
   - certified curves;
   - pavings (if allowed);
   - holonomic objects and series;
   - radical views;
   - the verification report.
4. **The Galois work (§4.5):** practical advice on Stauduhar/Fieker–Klüners in exact, verified form, and on presenting huge radical forms.
5. **Risks:** where the ground rules will be hardest to keep, and how to keep them.

## 6. Out of Phase 2 (for orientation)

- **Phase 3:**
  - full special functions on the holonomic layer (pFq, Meijer G);
  - non-holonomic modules (the Γ family, Lambert W branches, elliptic functions, ζ/polylog, Painlevé);
  - PDEs (classical linear first), then stochastic, delay, fractional and integral equations;
  - the integer domain and Diophantine equations;
  - floor tiers T2–T4;
  - a cross-domain benchmark;
  - optional critical-point methods and QSMA.
- **Place to be decided:** matrix equations (Equation would use its own private linear algebra); sums of floors (a future Number Theory workspace); global History; step-by-step explanations; an editor bug.
- **Later:** the Rust native core.

## 7. What we did with your round-1 review

**Accepted:**
1. the exact zero test;
2. witness certificates;
3. homogeneity by cases;
4. ℂ quantifier elimination directly;
5. composed sums;
6. contour proofs;
7. unwinding numbers;
8. one `RootOf` design;
9. the multi-modular backend with exact checks;
10. re-differentiating Integration's antiderivatives;
11. verifying impossibility proofs;
12. the ODE and recurrence algorithm list;
13. the deferrals (Taylor models, homotopy; PSLQ never proves non-existence).

Virtual substitution and the ladder refinements (scope versus resource refusals, exact representations as passing rungs) were adopted too.

**Accepted with corrections:**
- **Ball arithmetic:** first, but for complex roots and holonomic evaluation, not CAD signs, which are already fast.
- **sotd:** already in use; the fix is several orders with shared budgets.
- **E5 undecidability:** overstated. One unknown is decidable, and linear several-unknown floors are too (T3a).
- **The modular backend:** must end in exact checks and be Equation's own.
- **A second engine:** became NuCAD instead of CAlC-2, since your citation (Nalbach & Ábrahám) shows NuCAD competitive for quantifier elimination and CAlC faster for satisfiability.

**Rejected:**
- `VerifiedPartialSet`: rule 2;
- the fixed "radius < 0.25" for contours.

**New decisions since round 1:**
- option A;
- the quantifier-elimination stack;
- the ladder and the olympiad test tiers;
- stochastic, delay, fractional and integral equations in Phase 3 after PDEs;
- the floor tiers;
- Galois work in Phase 2;
- the no-copying policy (rule 5).

## 8. Known conflicts and housekeeping

- **The `unconfirmed` answer kind** ("candidates whose verification could not be decided") still exists in the core and the result contract from Phase 1. No decision path produces it, but it contradicts rule 2. Proposed: remove it (pending the owner's confirmation).
- **Every new answer kind in §5.3** needs an approved contract extension. This is real, hidden size in Phase 2.
- **"Four or more unknowns"** is an ongoing row. It is eased by §4.1 and later by the native core, never closed by one stage.
- **Sharing from before the no-copying policy is rewritten natively.** Graphing imports Equation's temporary complex-sampling module in five files; Graphing will rebuild that code as its own, and Equation's C5 replaces the module.
- **Gated decisions remain:** results conditional on Schanuel's conjecture; deflation and topological degree for multiple roots.

## 9. Please do not propose

- time caps;
- heuristics presented as complete methods;
- partial-answer kinds;
- shared or copied code between workspaces (beyond the one exception);
- external CAS or new runtime math dependencies.
