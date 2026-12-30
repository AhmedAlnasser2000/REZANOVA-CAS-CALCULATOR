# Equation Reconstruction Roadmap

Date: 2026-10-04
Status: provisional direction approved with the design gate. `EQUATION-RECONSTRUCTION-DESIGN1`, `EQUATION-EXACT-ALGEBRA1`, `EQUATION-ALGEBRAIC-NUMBERS1`, `EQUATION-REPRESENTATION1`, `EQUATION-POLYNOMIAL-DECISION1`, `EQUATION-GENERATORS1`, `EQUATION-CONSTRAINTS1`, `EQUATION-PERIODIC1`, `EQUATION-COMPOSITION1`, `EQUATION-PARAMETERS1`, `EQUATION-SYSTEMS1`, `EQUATION-PROOF-PERFORMANCE1`, `EQUATION-RESULT-CONTRACT1`, `EQUATION-PRESENTATION1`, `EQUATION-ADOPTION1` and `EQUATION-CERTIFIED-NUMERICS1` are complete. Each later gate needs its own approval, and gates may be split, merged or reordered when evidence requires; the reason must be recorded.

Companion: [design](equation-reconstruction-design.md), [blueprint](equation-reconstruction-blueprint.md), [inventory and baseline](equation-reconstruction-inventory.md).

## Immediate next task

**Phase 1 is closed** (stages 1–17). The work now follows the [Phase 2 roadmap](equation-phase2-roadmap.md): Wave 0 (Rust first), then Phase 2's waves W1–W5, U1–U3 and W6. W0-PREP (unhooking the locked workspaces from startup) and W0A-1 BIGINT1 (our own big integers in Rust, [specification](w0a1-bigint1-spec.md)) are built. W0A-2 SPIKE1 (the speed spike, [report](w0a2-spike1-report.md)) is measured, and its checkpoint paused before W0C: the CAD kernel is below 1.5× on Chromium. The user decided on W0A-3 BIGINT2 next, with the CAD checkpoint added to its acceptance, plus a separately planned faster sign refinement (W0A-6). BIGINT2 part 2a (fast multiplication, [specification](w0a3-bigint2-spec.md)) is built. CAD is now 1.65× on Chromium and every kernel passes; part 2b (division, half-GCD, conversion) is next.

## Implementation sequence

| Stage | Milestone | Prerequisites and work | Exit evidence |
| --- | --- | --- | --- |
| 1 (complete) | `EQUATION-RECONSTRUCTION-DESIGN1` | Design, blueprint, inventory, baseline probe, roadmap, first specification | Docs and memory recorded; memory/file-size/diff checks |
| 2 (backend verified) | `EQUATION-EXACT-ALGEBRA1` | Execution context with typed stops; rationals; modular tools; dense univariate polynomials; modular GCD; Yun; subresultants; Bareiss; private wire; isolation and no-caps ratchets | Law and identity tests, adversarial sizes, tiny-budget stops, isolation |
| 3 (backend verified) | `EQUATION-ALGEBRAIC-NUMBERS1` | Factorization over ℚ (Cantor–Zassenhaus, Hensel, Zassenhaus); real and complex root isolation; RootOf arithmetic and sign; certificates | Product/isolation certificates, mutation rejection, high-degree cases (degree 20, 50, 100) |
| 4 (backend verified) | `EQUATION-REPRESENTATION1` | Expression graph, relation problem, transform records, solution-set algebra, replay codec, verifier | Hash-consing laws, replay of recorded chains, tampering rejection |
| 5 (backend verified) | `EQUATION-POLYNOMIAL-DECISION1` (slice 1) | Univariate polynomial and rational equations over ℝ and ℂ; exclusions; exact reduced forms; six outcomes | Corpus P/R cases exact, including degree ≥ 5 as RootOf; empty sets proven |
| 6 (backend verified) | `EQUATION-GENERATORS1` (slice 2) | Kernel collection, exponent lattice, basis choice, exp/log inverse relations, Lambert W; also nested exp/log chains (C6/C7) | Corpus E cases exact (ln 2, ln 3; W₀(1)); equivalent forms converge |
| 7 (backend verified) | `EQUATION-CONSTRAINTS1` (slice 3) | Sign intervals, lazy branch manager, absolute values and radical generators (same-base lattice, tower elimination), real only; range contractors moved to stage 9 | Corpus A/S/M cases exact, including the two old false negatives |
| 8 (backend verified) | `EQUATION-PERIODIC1` (slice 4) | Trig algebraization, periodic families, Diophantine intersection, interval restriction; complex exp/log families ln c + 2πik (moved from stage 6) | T cases exact; sin x = 0 on [0,100] as 32 exact roots kπ |
| 9 (backend verified) | `EQUATION-COMPOSITION1` (slice 5) | Range/injectivity reasoning over the graph at any depth; HC4 range contractors (moved from stage 7); inequalities with families not affine in their parameter, several complex logarithms and non-affine complex intersections (moved from stage 8) | Remaining C cases with exact constants (no decimals; C6/C7 done in stage 6); depth 3 and depth 25 by the same code |
| 10 (backend verified) | `EQUATION-PARAMETERS1` | Case trees over ℚ(p…) | Quadratic with a = 0 cases; x⁵ + ax + 1 as parametric RootOf |
| 11 (backend verified) | `EQUATION-SYSTEMS1` (slice 6) | Multivariate polynomials, resultants, Gröbner bases, FGLM, RUR, triangular decomposition | Zero- and positive-dimensional systems with exact output |
| 12 (backend verified) | `EQUATION-PROOF-PERFORMANCE1` | Fast replay verification; measured hot paths | Recorded medians; no correctness regression |
| 13 (verified) | `EQUATION-RESULT-CONTRACT1` | Canonical-result V6 for solution sets and outcomes | Authority, bounds, conversions, compatibility |
| 13b (verified) | `EQUATION-PRESENTATION1` | Display normalization of V6 answers (radical simplification, numeric order of complex roots, distribution, residue normalization), as integration's contract → presentation → adoption | Presentation tests on the corpus; no change to canonical V6 |
| 14 (verified) | `EQUATION-ADOPTION1` (ui) | New Equation workspace, worker host, capability ID, OOE shell, drafts and replay | Playwright evidence on answers, conditions, statuses and overflow |
| 15 (verified) | `EQUATION-CERTIFIED-NUMERICS1` (slice 8) | Interval Newton and Krawczyk on bounded intervals, exclusion proofs. PR A: one variable (isolated real roots, range rows). PR B: square systems | N cases certified; numerical results typed as numerical |
| 16 (verified) | `EQUATION-SEMIALGEBRAIC1` (slice 7) | CAD for real systems with inequalities; rows with ∧ ∨ ¬; ∀ ∃ by quantifier elimination; parameters through the decomposition | Feasibility and decision cases |
| 17 | `EQUATION-RECONSTRUCTION-CLOSEOUT1` | Corpus parity, then retirement of the old Equation engine | Capability ledger; no regression versus the baseline table |

**Order change (user decision, 2026-10-07):** certified numerics now comes before the semialgebraic gate, and the stage numbers were swapped (15 ↔ 16); the gate names and slice numbers are unchanged. Numerics serves common single equations that end in "Not solved yet" today (cos x = x, eˣ + x³ = 5), while CAD mostly serves inequality systems and several-parameter problems; neither blocks the other.

Stages 15 and 16 may move before adoption if the user wants them in the first product release. Adoption can also happen earlier with fewer slices, because V6 is designed to grow by kinds.

## Native core (user decision, 2026-10-07)

The Equation core is to be rewritten in Rust: a native desktop build (Tauri) and a WebAssembly build for the web from the same code, desktop-first, giving identical answers everywhere; matching desktop speed on the web for demanding cases is not a priority. This is far off: it is not the step after this roadmap, but comes after the other workspace reconstructions (Integration first). Differential equations are a separate future roadmap as well.

**Revised 2026-12-01 (user decisions): the Rust core comes first, before Phase 2.**
- **Order:** Wave 0 replaces "after the other workspace reconstructions":
  - 0a: a measured speed spike (one hot part ported and timed in TypeScript, WebAssembly and native), then the shared math input language (parser and binder) with its acceptance cases;
  - 0b: wiring declaration rows, chips and the lightbulb to it, plus the result-contract extension;
  - also in 0a–0b, from the symbol-meanings decisions (2026-12-01; specification §15):
    - the meaning menu, with meanings stored inside each token (`\mathrm{e}`, `\htmlData{sym=…}{e}`);
    - a MathLive prototype checking Backspace on a marked letter and typing just after one;
    - the keypad's log key changed to log₁₀;
  - Wave 0 also reserves unit tokens in the parser and surface tree, and fixes the unit registry's format. The units pass, conversions, the answer-unit chip and the unit checker rules are a Phase 2 wave ([units and dimensions specification](../input/units-dimensions-spec.md) §13);
  - 0c: Equation's Phase 1 core ported to parity.

  Phase 2 is then written once, in Rust.
- **WebAssembly first, on web and desktop alike,** running in the existing worker. This replaces "desktop-first". A native desktop build comes later, once parity holds.
- **Sharing (rule 5):** only big integers are shared between workspaces, as the replacement for JavaScript's built-in BigInt. Fractions, polynomials and everything above stay per workspace.
- **Big integers are our own,** with no outside library, not even in tests:
  - inline small values;
  - schoolbook, Karatsuba, Toom–Cook 3 and FFT multiplication;
  - Knuth and Burnikel–Ziegler division;
  - Euclid, Lehmer and half-GCD;
  - Newton roots and perfect-power tests;
  - divide-and-conquer decimal conversion;
  - Montgomery arithmetic;
  - 32-bit digits in WebAssembly, 64-bit natively.

  They are tested and timed against JavaScript's BigInt and checked by algebraic identities.
- **Parity:** each of the 3,080 corpus runs must give the same mathematics (the same solution set, checked by the verifier, not by text) and be never worse on the outcome ladder. Solving what TypeScript stopped on is welcome; a wrong answer is never allowed. The TypeScript engine stays as the referee until every run passes, then it is retired.
- **Graphing's complex sampling no longer holds Equation back** (user decision, 2026-12-02, replacing the earlier condition):
  - when the TypeScript engine is retired, the link between Graphing and the complex-sampling module under Equation is dropped;
  - if Graphing's complex features stop working, that is accepted: Equation is the priority, and the user handles Graphing later.
- **How Equation reaches Integration for ODE integrals** is decided before the first ODE gate (Phase 3 since 2026-12-30). The user is still developing Integration before then.
- **Wave 0 details (user decisions, 2026-12-01, after an outside review):**
  - **The speed spike** times three kernels in TypeScript, WebAssembly and native:
    - univariate factorization over ℚ at degrees 20, 50 and 100;
    - subresultants and exact algebraic signs from CAD lifting;
    - sparse Buchberger reduction in 3–4 variables.

    It runs at small, medium and heavy sizes after warm-up, reports the median, 95th percentile and memory, and measures WebAssembly with and without the cost of crossing into it. Checkpoint: if WebAssembly is under 1.5× faster on the medium and heavy kernels after profiling, pause and diagnose before Wave 0c. This is a planning checkpoint, not a limit.
  - **Big integers in two steps, both in Wave 0.**
    - **Step 1, the complete simple set:** schoolbook multiplication, Knuth division with a precomputed reciprocal (Möller–Granlund), Euclid and Lehmer GCD, Newton roots, Montgomery arithmetic, simple decimal conversion. It unblocks the spike and the parser.
    - **Step 2, fast tiers above size thresholds:** Karatsuba, Toom–Cook 3 (Bodrato), an exact three-prime NTT with Garner reconstruction, Burnikel–Ziegler division, Möller's half-GCD, divide-and-conquer decimal conversion. The NTT primes are 2,013,265,921 = 15·2²⁷ + 1, 1,811,939,329 = 27·2²⁶ + 1 and 469,762,049 = 7·2²⁶ + 1; they cover 32-bit digits up to 2²⁵ digits per operand, with every product fitting in 64 bits.

    Each fast tier is tested against step 1 and JavaScript's BigInt at its threshold boundaries. Small values are stored inline. The classic pitfalls are asserted: leading zero digits, negative zero, unbalanced operands, negating the smallest 64-bit value.
  - **Crates:**
    - `rezanova-bigint` (shared integers), `rezanova-input` (the shared input language) and `rezanova-contract` (result-contract data, no math);
    - `rezanova-equation`, depending only on those three;
    - a small WebAssembly build for reading rows and a worker build for solving.

    Reading stays apart from solving, as today's reader worker already is. Only requests and schema-7 result documents cross into WebAssembly.
  - **Determinism:**
    - work ticks count size-normalized work, so 32-bit WebAssembly and 64-bit native stop at the same point;
    - ordered or fixed-seed maps only, wherever order can affect an answer;
    - no platform math library decides a branch or an order.
  - **Stop and parity tooling:**
    - Stop terminates the worker and swaps in a ready spare;
    - the 3,080 runs are exported as fixtures and compared by meaning (ladder rung, solution sets), never by text;
    - budget tests are kept separate from parity runs.
- **Numbers, memory and crashes on the web (user decisions, 2026-12-01):**
  - **Rounding:** certified proofs stay on exact interval arithmetic built on our own big integers (dyadic rationals rounded outward in integer arithmetic, as Phase 1 already does). Phase 2's ball arithmetic also keeps an exact centre and a radius rounded upward in integer arithmetic. Hardware floating point is used only for guesses that are then proven exactly, so the platform's rounding rules never affect an answer.
  - **Memory:** each solve runs in its worker with a WebAssembly memory maximum we set, well below the platform's ceiling. Reaching it gives the typed memory stop; the worker is discarded and a spare takes over, so the tab survives.
  - **Crashes:** an engine crash ends the worker and is shown as "internal error, please report", never a frozen page or a silent state.
  - These hold until the OOE resource design replaces them.
- **The OOE resource design (disposable sandboxes, pressure and stops)** is place to be decided (user decision, 2026-12-02); it must be tested on a local machine; see the 2026-08-13 resource-breaker audit for its existing boundaries.

## After this roadmap: certified-numerics expansion (user decision, 2026-10-07)

This roadmap rebuilds Equation and retires the old engine. Certified numerics keeps only what PR B needs; the rest waits for the expansion roadmap that follows.

**In PR B (stage 15)**: the Krawczyk uniqueness test; a floating-point Newton guess inflated into a box and proven once exactly (ε-inflation; the floats only guess); HC4 contraction (shrinking boxes by the equations before splitting); mean-value ranges on small boxes.

**Later (expansion roadmap)**, roughly by value:
1. Speed substrate: dyadic ball arithmetic (midpoint and radius with outward rounding) instead of growing rational endpoints.
2. Fewer refusals: bounds proven automatically (fewer "add a range row"), Descartes/Rolle root counting for exponential sums, the Hansen–Sengupta contractor.
3. Numbers back to exact: PSLQ/LLL recognition of a closed form from certified digits, then an exact proof.
4. Hard cases, each needing a policy decision first: exp-log root isolation conditional on Schanuel's conjecture (tangent roots, over-determined systems), deflation and topological degree for multiple roots.
5. New answer kinds: certified curves (under-determined systems) and pavings (non-polynomial inequality systems).
6. Heavy tools when needed: Taylor models, homotopy continuation with certified path tracking.

## Phases (user decisions, 2026-10-14)

| Phase | Contents |
| --- | --- |
| **Phase 1** | This roadmap: stages 1–17, ending with `EQUATION-RECONSTRUCTION-CLOSEOUT1`. |
| **Phase 2** | The follow-up ledger below; recurrences, with the ODEs' operator algebra (the ODEs themselves were last in Phase 2 until 2026-12-30, when the owner gave Phase 3 to them); |z|, Re, Im, arg and conj on unknowns (C1); ⌊x⌋, ⌈x⌉ and mod as kernels (E5: tier T1 and the single-floor rewrite, user decision 2026-11-30); wider ℂ coverage (C2–C7); the certified-numerics expansion above; the quantifier-elimination stack (decided 2026-11-30, below); the benchmark stage (E1); triangular chains, UNSAT, the largest and smallest value, and whole-number equations (user decision, 2026-12-29, [roadmap](equation-phase2-roadmap.md)); other enhancements. |
| **Phase 3** | **Ordinary and partial differential equations, in five parts** (DE1–DE5, [below](#phase-3-odes-and-pdes-owner-2026-12-30); owner, 2026-12-30); after them, delay, fractional, integral and stochastic equations (user decisions, 2026-11-30 and 2026-12-30); new kinds of equations (E11–E17, owner, 2026-12-30); solving with special functions (S8, S9); floor tiers T2–T4 (E5); matrix and vector equations (E6, user decision 2026-11-30, kept there 2026-12-26); equations whose unknown is a function, piecewise definitions, and sums and products with an unknown limit (E8–E10, user decision 2026-12-26); five transformations, functions people define, and maps with several outputs (T4–T8, F1, F3, user decision 2026-12-29). |
| **Place to be decided** | Items that need another workspace or a decision on where they live: sums of floors (E5 tier T5, which belongs to a future Number Theory workspace; user decision 2026-11-30), screen-reader support for rows, answers and messages (user decision, 2026-12-01), global History, step-by-step explanations through MCP, the shared-editor MathLive bug. Not scheduled until the place is chosen. |

Rules for the ledger:
- An "unassigned" row that is plain Equation work goes to Phase 2.
- A row that needs another workspace goes to "place to be decided".

**Holonomic foundation (changed 2026-12-29, user):** Equation no longer builds the operator algebra, pFq, Meijer G or function values. They come from the shared [special functions crate](../special-functions/special-functions-handoff.md). Bigint, numerics, primes and special functions are finished before W6 begins. Equation keeps solving, inverting functions, starting values and cases, and showing the answer.

**No shared logic between workspaces (user decision, 2026-10-16).** Every workspace keeps its own private math logic, even where two would do the same thing. Parallel agents each work on one workspace; logic shared between workspaces would be edited by several of them at once and drift apart. Code that should be shared is extracted later, in a deliberate rewrite, once the private versions are stable. This supersedes the earlier plans for a shared Matrix/Equation core ("option 3") and a Meijer G layer shared with Integration. App infrastructure (result contract, display, OOE runtime, app state) is not workspace logic. **No copying either (user decision, 2026-11-30):** the logic is rebuilt natively in the workspace that needs it; copy-pasting another workspace's code is allowed only where needed, after a discussion with the user and their approval. Sharing that predates the policy is rewritten natively in each workspace: Graphing's use of Equation's temporary complex-sampling module first (see C5).

**Exception for ODEs (user decision, 2026-11-17).** ODE answers contain indefinite integrals (y′ + p(x)y = q(x) gives y = e^{−∫p}(∫q·e^{∫p} + C); reduction of order nests them). Equation will not rebuild indefinite integration: its ODE work calls the Integration workspace's public service as a read-only consumer. Integration (Codex) remains the only owner; Equation never edits, copies or forks that code, and requests changes from its owner. ODEs therefore come after Integration has covered more integrands (last in Phase 2 until 2026-12-30; in Phase 3 since, by the owner); integrals Integration cannot yet decide stay as typed refusals or unevaluated, checked integrals in ODE answers.

**Matrix equations (direction only, not scheduled):**
- Equation solves matrix rows with its own private linear algebra; the Matrix workspace keeps its own;
- the Matrix workspace is the native home and shows the full detail;
- a shared core may be extracted later, once both are stable (see the rule above).

The Matrix workspace itself has no design and no schedule yet; it will be designed from scratch.

## Migration and verification rules

- The old engine is untouched until stage 17. New Equation and old Equation coexist after adoption.
- No gate may introduce a shape cap. Exhaustion is a typed resource stop; every new algorithm declares its progress measure.
- Every positive answer carries a replayable certificate. Every negative answer (`EMPTY`) carries a proof, not a failed search.
- No partial-root results. Exact reduced forms only when they are proven equivalent.
- Tests use explicit small budgets to exercise stop paths and never assert that default budgets stop a large problem.
- Stress cases are measurable properties, such as "25 nested functions solved by the same code as 3", not aspirations.
- Follow AGENTS.md resource-safe verification. Focused core tests per gate; full suites only at closeout.

## Decisions remaining before later gates

- The exact interface of the future OOE resource subsystem that replaces the core's budgets.
- When, if ever, to extract a shared exact-arithmetic layer with the integration core.
- ~~Whether complex modulus and complex radicals (`unsupported` since stage 7, by user decision) get a gate of their own.~~ Decided 2026-10-14: Phase 2 (C1).
- Multivalued functions over ℂ (C6) are decided: the principal value, as already used since stage 9 (log z = ln|z| + i·Arg z with Arg ∈ (−π, π], √z with Re ≥ 0, z^w = e^{w·log z}), matching Mathematica.
- **Open, asked 2026-11-16; the user decides later. Agents must raise these again at the next Equation planning discussion if they are still open:**
  1. ~~**Core pFq in Phase 2 or not.**~~ **Decided 2026-11-19: option A** (the crate builds it since 2026-12-29; Equation uses it). A core pFq layer (₀F₁, ₁F₁, ₂F₁ and their named cases: Bessel, Airy, Kummer/Whittaker, Legendre, erf) is built in Phase 2 with the ODE work; the full pFq machinery, Meijer G and S4–S9 stay in Phase 3.
  2. ~~**Where stochastic, delay, fractional and integral equations live.**~~ **Decided 2026-11-30:** Phase 3, after PDEs.
  3. ~~**Whether the measured olympiad cases enter the regression corpus now.**~~ **Decided 2026-11-30:** they become permanent tests (see "Phase 2 decisions" below).
- **Open, carried 2026-11-30 (the user answers later; raise them again at the next Equation planning discussion):**
  4. ~~**Regular chains versus option A.**~~ **Decided 2026-11-30:** inside option A, with the saturation split (see "Round-2 review decisions" below); no regular-chains framework. **Reopened 2026-12-29 (owner):** a small trial before W3d, then a gate after W5 ([roadmap](equation-phase2-roadmap.md)).
  5. ~~**Pavings and "no partial answers".**~~ **Decided 2026-11-30:** certified pavings are allowed as certified-numeric answers, with guardrails (below).
  6. ~~**Owners not yet "Phase 2".**~~ **Decided 2026-11-30:** moved to Phase 2 in the ledger (marked "owner moved 2026-11-30"); the interval-families row is reworded.
  7. ~~**Subscripts and variable names.**~~ **Decided 2026-12-01:** the [math input language specification](../input/math-input-language-spec.md) is adopted. It covers declaration rows, a typed symbol table, a shared binder, built-in strengths, inferences as visible defaults, and Compute Engine removed from Equation's input. Its acceptance cases join the Phase 2 work.
  8. ~~**Editor features for rows.**~~ **Decided 2026-12-01:** answered by the page features plan, completion, the lightbulb and the meaning menu (details below). New editor ideas are raised as new items. Raised 2026-12-01: which code-editor-style helps to build. Not a full code editor: the worthwhile features plus some nice-to-haves. Candidates:
     - completions while typing (declared names, keywords, built-in functions);
     - hover cards showing a name's type;
     - error underlines on the offending symbol;
     - quick fixes that write a declaration ("declare M as a function");
     - jump from a name to its declaration row;
     - rename across rows.

     Proposed architecture: a shared editor (app infrastructure) asks Equation's own language service (the binder and type checker) for completions, types and errors, so rule 5 holds. Decided 2026-12-01: declaration rows are a keyword picker plus a MathLive field, and completion is a prefix lookup in declared names, keywords and the built-in registry, never AI prediction. Decided 2026-12-01: the [page features plan](equation-page-features.md):
     - a problem checker (linter) with a Problems panel;
     - a command palette;
     - answer parts linked to rows;
     - folding long answers;
     - try values;
     - progress during long solves;
     - Plot in Graphing (with requirements for Graphing's owner);
     - errors that teach.

     Accessibility (full keyboard use, contrast and zoom; screen readers are place to be decided) was added the same day; Arabic right-to-left mixing is not included for now.
  9. ~~**A native Rust core before Phase 2.**~~ **Decided 2026-12-01:** Rust first, WebAssembly first, only big integers shared, our own big integers, parity as defined (see "Native core" above).
  10. ~~**Units and dimensions.**~~ **Decided 2026-12-01:** the [units and dimensions specification](../input/units-dimensions-spec.md), from four rounds of user decisions. Summary:
      - activation by presence;
      - the registry and dimension check shared, conversion per workspace;
      - convert to coherent SI, solve plain, convert back;
      - explicit upright unit tokens; `[unit | dimension | kind]` declarations;
      - deduced dimensions (several possible: solved anyway, with a note);
      - declared kinds only; rad = 1; temperature points versus differences;
      - logarithmic units after the ordinary ones;
      - measured factors and constants handled like CODATA values;
      - Exact, Decimal and Both for constants;
      - Wave 0 reserves unit tokens; a Phase 2 wave builds the rest;
      - Equation first.

      It awaited one outside review ([handoff](../input/units-dimensions-handoff.md)).
      - **Revised 2026-12-02 after the review** (outcome note in the handoff).
      - **Measurement uncertainty decided the same day** (specification §16):
        - an explicit uncertainty token;
        - standard, expanded, bounds and relative kinds;
        - exact range for bounds, and the GUM first-order law for standard uncertainties, labelled and evaluated exactly;
        - independent by default, shown on a chip;
        - no Monte Carlo;
        - built right after units in Phase 2.

        It was revised after one outside review (2026-12-02): whole-system propagation, and the exact k-σ ellipsoid range in the wave. Round-2 questions are in the [outcome handoff](../input/uncertainty-review-outcome-handoff.md).

      Points raised while discussing it, all covered in the specification:
      - **Dimensions:** vectors of rational powers of the seven SI base dimensions.
      - **Scale factors are not always rational:** the degree, rpm and the oersted involve π, and the dalton is measured.
      - **Not plain scalings:** affine units (°C) and logarithmic units (dB, neper, pH).
      - **Quantity kinds** (energy versus torque, frequency versus angular rate) are declared, never guessed.
      - **An unknown whose dimension the rows do not fix** asks, rather than being assumed dimensionless.
      - **Sharing:** whether unit arithmetic is a new sharing exception, or the dimension check sits in the shared binder while conversion stays in each workspace.
      - **The answer unit:** the Solve-for chip's "answer in" slot becomes the target-unit slot.

- **Place to be decided (user decision, 2026-12-02):**
  - the OOE resource design;
  - screen-reader support;
  - floor tier T5 (sums of floors);
  - global History for Equation (export, open and verify saved problems);
  - step-by-step explanations.
- **Decided (user, 2026-12-02): the units, logarithmic-units and uncertainty waves come after W5 and before W6** ([plan recap](equation-plan-recap-handoff.md)).

## Phase 2 decisions (user decisions, 2026-11-30)

Recorded after an outside review of the [Phase 2 handoff](equation-phase2-handoff.md).

- **No partial answers, ever.** A problem is decided completely or ends with a typed refusal (or a proof that no answer of the requested kind exists). There is no "found these; completeness not proven" outcome, opt-in or otherwise; the reviewer's `VerifiedPartialSet` is rejected.
- **Nonlinear systems with parameters (option A, one-time choice of foundation):**
  - the Generic Rational Univariate Representation (Corniquel, arXiv 2602.06817, on the Demin–Rouillier RUR core) for the main parameter branch;
  - the discriminant variety (Lazard–Rouillier 2007) for the special parameter values, with recursion on each special component;
  - comprehensive Gröbner systems (Kapur–Sun–Wang) as the fallback inside the same stack.

  Regular chains are not built as a second framework; adding them for a class A cannot handle would be a new decision.
- **Quantifier-elimination stack:**
  1. virtual substitution (Weispfenning, Košta) in front, for quantified variables of degree ≤ 2 (in W3, with real quantifier elimination; W2 decision 36, 2026-12-12);
  2. CAD (Lazard projection with equational constraints) stays the canonical engine for region answers;
  3. one single-cell construction core inside Equation, used by CAlC-1 (satisfiability and True/False statements, Nalbach–Kremer) and by NuCAD (parametric quantifier elimination, Nalbach–Ábrahám arXiv 2508.00505). There is no CAlC-2;
  4. later, set covering inside CAlC-1 (arXiv 2601.14424);
  5. optional, Phase 3 if ever needed: critical-point methods and QSMA.

  Choosing among complete engines (variable orders, set covering, which engine runs) changes time, never the answer, so it is not a heuristic under the rule below.
- **NuCAD's roles.** In the app it is the fallback: CAD runs first, and when CAD ends with a typed resource stop, NuCAD runs. Its answer (a disjoint union of exact cells, complete) is shown in strip form with one or two free parameters and as a list of cells otherwise; each cell's sample point is re-checked against the original problem exactly. If both stop, the answer is the typed resource stop. In the tests it is the cross-check: every parametric case both engines finish is solved by both and compared by exact sample-point checks in both directions, plus a full same-set proof where that finishes. Running both engines side by side is a later speed choice.
- **Floors, ceilings and mod (E5), by tier:**

  | Tier | Scope | Placement |
  | --- | --- | --- |
  | T1 | one unknown; ⌊·⌋, ⌈·⌉, {·} and mod of affine arguments with rational coefficients; solved by the LCM-period method (x = L·m + r) | Phase 2, after the root-valued conditions of the parametric-systems work |
  | rewrite | one floor or ceiling against a constant: ⌊E⌋ = c ⇔ c ≤ E < c + 1, ⌈E⌉ = c ⇔ c − 1 < E ≤ c, for any E the engine handles | Phase 2, no dependency |
  | T2 | one unknown, non-affine or irrational arguments | Phase 3 |
  | T3a | several unknowns, linear (decidable: Weispfenning, mixed real-integer linear QE, ISSAC 1999) | Phase 3 |
  | T3b | several unknowns, nonlinear (Diophantine) | Phase 3 |
  | T4 | integers only, modular equations | Phase 3 (E4) |
  | T5 | sums of floors (Σ ⌊n/k⌋) | place to be decided (a future Number Theory workspace) |

- **Benchmark outcome ladder (E1),** strongest first:
  1. exact answer, verified;
  2. proof of impossibility (no solution, no elementary antiderivative, no Liouvillian solution);
  3. exact representation (`RootOf`, holonomic object, series with exact terms);
  4. certified numeric (proven digits or boxes, completeness proven);
  5. typed refusal, split into *scope* (`incomplete-implementation`) and *resource* (work, memory or Stop);
  6. wrong: always a fail, target 0.

  Each case records a reference rung, the strongest known to be achievable. Grades: **pass** (reached the reference rung, verified), **weaker form** (a lower verified rung, complete and correct but less explicit than known possible, such as `RootOf` for x³ − 3x + 1 = 0 where 2cos(2π/9) exists), **gap** (a refusal where more is known possible), **fail** (wrong). For open research cases an honest refusal is the pass. Time is measured and published but never decides a grade.
- **Olympiad cases become permanent tests.** Each case is timed on the CI runner: up to 10 s per case it runs on every pull request, above that in a weekly run. The line only schedules tests, never limits the engine, and no test fails for being slow: a test fails for a wrong answer, a crash, or a step down the ladder. The weekly run times every case, and the two lists are updated from those timings at stage closeouts. The olympiad tests run in their own CI job. Cases that do not pass yet (IMO 2001 P5, IMO 2006 P3) are tested for "never wrong, never worse", and their expected grade is raised when the engine improves.
- **Review items accepted** (from the outside review of the handoff):
  1. an exact zero test for decomposition signs, replacing bisection to the Liouville bound (attributed here to Strzebonski; W2d's review, 2026-12-12, found no such named test, and W2d designs it under its own name);
  2. witness certificates: one exact counterexample disproves ∀, one exact witness proves ∃;
  3. homogeneity by cases (one variable set to 1, −1 and 0) and weighted homogeneity;
  4. quantifier elimination over ℂ directly in n complex variables, splitting z = a + bi only when Re, Im, |z| or z̄ appear (C4);
  5. exact Re/Im of algebraic numbers via composed sums of degree d(d−1)/2 (Bostan–Flajolet–Salvy–Schost);
  6. complex root certificates need a proof that the contour avoids poles and branch cuts, never a fixed radius (C5);
  7. unwinding numbers (Corless–Jeffrey) to track branches (C6);
  8. one `RootOf` design for root values in conditions and inside kernels;
  9. multi-modular arithmetic for Gröbner bases and resultants, always ending in an exact check (Equation's own);
  10. ODE work re-differentiates every antiderivative from Integration and checks it on real intervals (ln|x| versus ln x);
  11. a design for independently checking "no solution of this kind" proofs;
  12. the ODE and recurrence algorithms: Abramov, Barkatou, van Hoeij's operator factorization, Kovacic, Imamoglu–van Hoeij, and van Hoeij's finite-singularities method preferred over Petkovšek's Hyper;
  13. Taylor models and certified homotopy wait until needed; PSLQ/LLL only proposes candidates and is never evidence that no closed form exists; ball arithmetic comes first in the numerics work for complex roots and holonomic evaluation.
- **Radical forms and Galois work, approved for Phase 2.** Today radicals are shown only for quadratics and pure binomials; every other irreducible polynomial of degree ≥ 3 is a `RootOf` (x³ + x + 1; x⁴ − 10x² + 1, whose roots are ±√2 ± √3).
  - **R1, elementary:** Cardano for cubics with one real root; Viète's trigonometric form for three real roots (x³ − 3x + 1 = 0 gives 2cos(2π/9), 2cos(4π/9), 2cos(8π/9)); biquadratic quartics as nested square roots; Ferrari for general quartics; square-root denesting by Borodin–Fagin–Hopcroft–Tompa (√(5 + 2√6) = √2 + √3). Large radical forms are offered as a view beside the `RootOf`, never cut off by size.
  - **R2, Galois groups:** Stauduhar's resolvent method (Fieker–Klüners for any degree), solvability, proofs that no radical form exists (x⁵ − x − 1 has group S₅), and radical forms for solvable polynomials (Dummit for quintics, Lagrange resolvents beyond).
  - **R3, Landau denesting:** radicals of any index and depth to minimal depth; Blömer's depth-two algorithm to be checked as a middle option.
  - Every radical form is checked against its `RootOf` by exact algebraic arithmetic.
- **Factorization:** Equation builds its own, natively: polynomials in several variables over ℚ, factorization over number fields (Trager's norm method), and van Hoeij's LLL recombination (per the no-copying rule above).
- **Math input language (user decision, 2026-12-01):** the [specification](../input/math-input-language-spec.md) is adopted with the user's three changes:
  - an undeclared letter before brackets is a product shown on a chip, not a blocking question;
  - no "looks like a word" hint;
  - inferences are documented as visible defaults.

  The binder (declaration grammar, symbol table, built-in registry, binding rules) is shared language infrastructure that never evaluates, simplifies or solves. Equation's input is parsed from MathLive's LaTeX by our own lossless parser, without Compute Engine; Compute Engine elsewhere is a later discussion. Placed early in Phase 2's input work, before recurrences and ODEs.
- **Round-2 review decisions (user decisions, 2026-11-30, after a second outside review of the [handoff](equation-phase2-handoff.md)):**
  - **Machinery upgrades:** multi-modular F4 (Faugère 1999; msolve) with the Gröbner walk (Collart–Kalkbrener–Mall 1997) for order changes in positive dimension, always ending in an exact check over ℚ; Monagan–Tuncer sparse Hensel lifting (ICMS 2018) instead of Wang's EEZ; Trager's norm method plus relative van Hoeij factoring (Belabas–van Hoeij–Klüners–Steel 2009) over number fields; d'Alembertian solutions (Abramov–Petkovšek) added to recurrences.
  - **Radical presentation pipeline:** subfields before Ferrari or Lagrange resolvents (quartics with group V₄, C₄ or D₄ solve as two quadratics; van Hoeij–Klüners–Novocin, JSC 52, 2013; Elsenhans–Klüners, JSC 93, 2018, and J. Comput. Algebra 15, 2025, for quadratic and cyclic cubic subfields); roots with an abelian Galois group as sums of cosines (Kronecker–Weber, Gauss periods: x³ − 3x + 1 gives 2cos(2π/9)); Viète's form for other three-real-root cubics; `polredbest` only to choose a small generator for a system's number field (it cannot simplify a single `RootOf`, whose minimal polynomial is unique); denesting by Borodin–Fagin–Hopcroft–Tompa, then Blömer (Algorithmica 2000, ESA 1997), then Landau.
  - **Radical display:** a user setting, "prefer radical forms: always / when short / never", default "when short". "Short" is a display measure defined in the presentation stage, never a computation limit; the other form is always one click away and nothing is discarded.
  - **Positive-dimensional systems inside option A:** a maximal strongly independent set U (Kredel–Weispfenning 1988); h from the leading coefficients of a Gröbner basis under a block order (or over ℚ(U)[X]); the split V(I) = V(I : h^∞) ∪ V(I + ⟨h⟩) (as ideals, I = (I : h^∞) ∩ (I + ⟨h^s⟩) for s large enough); Generic RUR on the saturation, recursion on the rest, comprehensive Gröbner systems as the fallback. Real problems then reduce dimension: the measured four-variable case becomes two variables with a root-valued condition (or three with an equational constraint).
  - **Certified pavings allowed** (set inversion via interval analysis, Jaulin–Walter 1993), only on an explicit bounded box (proven from the rows or given by the user); unbounded regions get a typed refusal; boxes proven inside, proven outside, and undecided boxes reported as "width ≤ ε" (a box size, not a distance to the boundary), never merged into inside or outside; regions defined by equations get only outer enclosures (the certified-curve case). δ-decision (dReal) is rejected as an answer.
  - **Galois proofs in two halves:** the upper bound from exact resolvent roots, with a square-free guard (a Tschirnhaus transformation when a resolvent has a repeated root); the lower bound from Frobenius cycle types modulo unramified primes (x⁵ − x − 1: irreducible mod 5 gives a 5-cycle, mod 2 it splits as 2 + 3, whose cube is a transposition, so the group is S₅).
  - **New answer kinds, consolidated:** four kinds (`constructible-set`, `certified-enclosure` for curves and pavings, `holonomic-object` with series, `set-complement`), one value kind (an implicit root on a monotone piece), regions in ℂ as `cylindrical` with a complex frame, and radical views and the verification report as typed, validated contract fields (never untyped metadata). Each still needs its contract extension approved when built.
  - **Housekeeping:** the unused `unconfirmed` answer kind is deleted (it contradicts "no partial answers"); results conditional on Schanuel's conjecture stay off in Phase 2; deflation and topological degree move to Phase 3; nonlinear-ODE classes stay gated until "complete" is defined (singular solutions, as for y′ = y^(2/3)).
  - **Order (waves):** housekeeping first (the `unconfirmed` kind, the nested-absolute-value bug) with the benchmark harness and ladder grading early; then the algebra and CAD speed spine (native factorization, F4, the exact zero test, homogeneity, verifier orders, virtual substitution); real quantifier elimination and parametric systems (single-cell core with CAlC-1 and NuCAD, one `RootOf` design, option A); complex numbers and certified numerics (C1–C7, pavings, the transcendental-first-variable decomposition); kernels, families, floor T1, Galois work R1–R3 and presentation; the verification report, benchmarks, then ODEs and recurrences last. Whether a native Rust core comes first is a separate, open decision.

## Heuristics need the user's approval (user decision, 2026-11-16)

Some territory has no complete method today: most nonlinear ODEs and PDEs, parametric torsion, nonlinear boundary-value problems. Heuristics there may find answers but cannot prove they found all of them. They are never added on an agent's own judgement. Before proposing one, search the recent literature for a decision procedure or newer complete method, then bring the findings to the user, who decides. Until then such problems end with a typed refusal naming the reason, or (where a theorem allows it) a proof that no closed form exists. A heuristic outcome ("found these; completeness not proven") will not exist: no partial answers (user decision, 2026-11-30).

The [Phase 2 handoff](equation-phase2-handoff.md) collects the agreed Phase 2 scope and the open questions for outside review.

## Research leads (found 2026-11-16)

Read before planning the matching Phase 2 work. Adopted on 2026-11-30: the Generic RUR (option A) and non-uniform CAD (NuCAD); the others are not decisions.

- **Parametric systems:** the Generic Rational Univariate Representation (Corniquel, arXiv 2602.06817, 2026) parametrises the solutions of a generically zero-dimensional system for generic parameter values, with degree and height bounds. It covers the main case, not the special parameter values; a complete answer still needs the discriminant variety of the system (Lazard–Rouillier) and a recursive treatment of the special values, or comprehensive Gröbner systems / regular chains. Parametric RUR with a full partition of the parameter space: Wang, Wei, Xiao, Zheng (arXiv 2403.16519).
- **Quantifier elimination:** CAD-based QE with multiple equational constraints and parameter-aware output (arXiv 2604.23873, 2026); QE exploiting treewidth of the variable graph (arXiv 2601.00312, TACAS 2026); minimum CADs of algebraic sets in dimension three (ISSAC 2026); non-uniform CAD for QE (arXiv 2508.00505).
- **Holonomic layer (S1):** reduction-based creative telescoping for holonomic functions (Brochet, thesis 2026); faster multivariate integration in D-modules (Brochet, Chyzak, Lairez, arXiv 2504.12724); partial Weyl closure (arXiv 2602.06209).
- **Certified numerics:** a priori bounds for certified Krawczyk homotopy tracking (arXiv 2512.01355).
- No new general algorithms were found for linear ODE solving (latest: third-order Liouvillian solutions, arXiv 2402.05143) or for Meijer G / pFq.

## Deferred follow-ups (all gates)

The user asked for one ledger of everything the gates deferred (2026-10-04, `EQUATION-PARAMETERS1`). Each item names where it came from and the gate or phase that owns it (since 2026-10-14, former "unassigned" rows read "Phase 2" or "place to be decided"; see Phases above). Later gates append to this table and strike items they close. None of these is a cap: each is refused honestly today, naming its owner.

| Item | From | Owner |
| --- | --- | --- |
| ~~Non-real points ordered by canonical identity, not numerically (display order)~~ (closed by `EQUATION-PRESENTATION1`) | `EQUATION-POLYNOMIAL-DECISION1` | `EQUATION-PRESENTATION1` |
| ~~Radical presentation: √D unsimplified (½·√8), √12 rather than 2√3, −(1 − e) not distributed, asin/atan residues not normalized~~ (closed by `EQUATION-PRESENTATION1`) | slices 1, 2 and 4 | `EQUATION-PRESENTATION1` |
| Two different closed forms of one value ordered only by refinement under the budget (the gate-6 caveat) | `EQUATION-GENERATORS1`, `EQUATION-PERIODIC1` | Phase 2 |
| Wider Lambert W simplification (several log bases) and algebraic bases with non-binomial minimal polynomials in the exponent lattice | `EQUATION-GENERATORS1` | Phase 2 |
| Dependent radicals (norm identically zero, e.g. √(x²+2x+1)) | `EQUATION-CONSTRAINTS1` | Phase 2 |
| Complex modulus and complex radicals (`unsupported` by decision) | `EQUATION-CONSTRAINTS1` | Phase 2 (C1, user decision 2026-10-14) |
| ~~Transcendental constants inside a radical tower (√x + √(x+1) = ln 2)~~ (closed by `EQUATION-CERTIFIED-NUMERICS1` PR A: √x + √(x+1) = ln 5 gives a certified root) | `EQUATION-CONSTRAINTS1` | `EQUATION-CERTIFIED-NUMERICS1` |
| ~~Radical forms beyond quadratic and pure binomial roots (S4 stays a RootOf)~~ (closed by `EQUATION-PRESENTATION1`) | `EQUATION-CONSTRAINTS1` | `EQUATION-PRESENTATION1` |
| Families in several integer parameters under further conditions | `EQUATION-PERIODIC1` | Phase 2 |
| The complement of an infinite family over ℂ (cos x ≠ 0 over ℂ: every complex number except π/2 + πk). Needs a new answer kind in the result contract, approved when built | `EQUATION-PERIODIC1` (part B) | Phase 2, with complex exclusions with families (owner moved 2026-11-30) |
| Complex intersections and exclusions with non-affine families; nested families whose level is quadratic in its parameter | `EQUATION-PERIODIC1`, `EQUATION-COMPOSITION1` | Phase 2 |
| Interval families: ends as implicit roots (the unique solution of φ(x) = c on a monotone piece, a `RootOf` when φ is algebraic), so no closed-form inverse of φ is needed (a closed form becomes a display upgrade); trig arguments related by integer multiples reduced to one by multiple-angle formulas. Unrelated arguments (sin x > sin x²) have no periodic description: a typed refusal, or a bounded range with certified numerics (reworded 2026-11-30) | `EQUATION-COMPOSITION1` | Phase 2 |
| ~~Non-closed-form boundaries and isolated numeric roots (eˣ + sin x > 0)~~ (closed by `EQUATION-CERTIFIED-NUMERICS1` PR A, with a range row when there are infinitely many) | `EQUATION-COMPOSITION1` | `EQUATION-CERTIFIED-NUMERICS1` |
| ~~Depth-25 periodic chains cost about 100 s with verification~~ (closed: about 0.6 s, `EQUATION-PROOF-PERFORMANCE1` part A) | `EQUATION-COMPOSITION1` | `EQUATION-PROOF-PERFORMANCE1` |
| Recursive walks of nested solution sets (normalization, keys, wire). The parameters gate builds flat case trees (one level), so the walks stay shallow; nested case trees need explicit stacks, at any depth; option A's recursion and the floor families produce them | `EQUATION-REPRESENTATION1` | Phase 2, inside the parametric-systems work (owner moved 2026-11-30) |
| ~~Conjunctions of several relations in the target with several parameters; real roots of degree ≥ 3 with several parameters; deciding whether a several-parameter case is empty~~ (closed by `EQUATION-SEMIALGEBRAIC1` PR B, over ℝ for polynomial rows) | `EQUATION-PARAMETERS1` | `EQUATION-SEMIALGEBRAIC1` |
| Excluding the roots of a parametric polynomial of degree ≥ 3 over ℂ | `EQUATION-PARAMETERS1` | Phase 2 |
| Mixed kernels with parameters (eˣ + a·sin x, eˣ + a·x, √x + √(x+a)) | `EQUATION-PARAMETERS1` | Phase 2 |
| Kernel levels of degree ≥ 2 in the kernel with parameters (e^{2x} + a·eˣ = 1), nested kernels, non-affine kernel arguments, the target in an exponent, tan/arcs/Lambert W with parameters, non-unit rational powers | `EQUATION-PARAMETERS1` | Phase 2 |
| sin/cos inequalities with parameters (parametric arcs per period) | `EQUATION-PARAMETERS1` | Phase 2 |
| Kernels with parameters over ℂ (e^{az} = b as (ln b + 2πik)/a) | `EQUATION-PARAMETERS1` | Phase 2 |
| A RootOf expression node, so roots with transcendental coefficients can sit inside kernels (e^{3x} + π·eˣ = e; ln(x³ + x) = 1 at degree 3) | `EQUATION-PARAMETERS1` | Phase 2 |
| Transcendental constants together with parameters (π·x = a); several relations or ≠ with transcendental constants over ℂ | `EQUATION-PARAMETERS1` | Phase 2 |
| ~~Choosing the target automatically (prefer x, then other conventions); today the caller names it~~ (closed by `EQUATION-ADOPTION1`: x, y, z, t, then alphabetical, editable) | `EQUATION-PARAMETERS1` (user question) | `EQUATION-ADOPTION1` |
| Complex or algebraic coefficients in systems (the polynomial atoms read rational coefficients) | `EQUATION-SYSTEMS1` | Phase 2 |
| Nonlinear systems with parameters (option A, decided 2026-11-30: Generic RUR, discriminant variety, comprehensive Gröbner systems as the fallback). Example x² − yz = a, y² − zx = b with a > 0, b > a: eliminating z (linear in z when y ≠ 0) leaves one equation in four variables that the decomposition decides in 1.7 s; the answer then needs the root-in-conditions row below (measured 2026-10-16) | `EQUATION-SYSTEMS1` | Phase 2 |
| Kernels with parameters or extra conditions in a system; elimination that leaves several targets or interval answers | `EQUATION-SYSTEMS1` | Phase 2 |
| Positive-dimensional systems that are not triangular, or whose dependent target needs a root of degree ≥ 3 (regular-chain triangular decomposition; also a pre-reduction before the decomposition: w² + x² − yz = 1, wy − xz = 0, w² + x² + y² + z² < 3, w > z ∨ y < 0 runs out of work in 7 s today) | `EQUATION-SYSTEMS1` | Phase 2 |
| ~~Systems with no exactly isolable target among kernels (eˣ + sin y = 1, eʸ + sin x = 1)~~ (closed by `EQUATION-CERTIFIED-NUMERICS1` PR B: square systems, with range rows where unbounded) | `EQUATION-SYSTEMS1` | `EQUATION-CERTIFIED-NUMERICS1` PR B |
| Evidence cases still over 1 s to decide and verify (atan x + atan 2x = π/4 at 1.8 s; the depth-25 ln chain at 1.1 s); the user accepted them for now (2026-10-04). A speed target, never a limit | `EQUATION-PROOF-PERFORMANCE1` | Phase 2, speed work, low priority (owner moved 2026-11-30) |
| Radical simplification inside expressions with free symbols (√(−4(y² − 1)) is not shown as 2√(1 − y²)); rewrites are proven only on constant subexpressions | `EQUATION-PRESENTATION1` | Phase 2 |
| Closed forms for pure binomial roots inside larger values (e^{r₁} with r₁ = ∛4 shows r₁ and its definition) | `EQUATION-PRESENTATION1` | Phase 2 |
| The detailed verification report (one entry per check behind "Verified exactly"); needs a new structure in the result contract, approved when built | `EQUATION-ADOPTION1` (user decision) | Phase 2, as `EQUATION-VERIFICATION-REPORT1` (owner moved 2026-11-30) |
| Global History for New Equation; export, open and verify of saved problems | `EQUATION-ADOPTION1` (user decision) | place to be decided |
| Step-by-step explanations, by an agent through MCP in Notebook | `EQUATION-ADOPTION1` (user decision) | place to be decided |
| ~~Assumptions coupling several parameters beyond monomials (cases kept as they are, with a note)~~ (closed by `EQUATION-SEMIALGEBRAIC1` PR B for polynomial conditions over ℝ: decided by a partial decomposition) | `EQUATION-ADOPTION1` | `EQUATION-SEMIALGEBRAIC1` |
| Nested absolute values (\|x − \|x − 1\|\| = 1) stop with an internal "division-by-zero: rational inverse" error instead of an answer | user test cases, 2026-10-05 | Phase 2 (constraints slice) |
| Complex radicals shown as √(−3) and √(−16) instead of √3·i and 4i in roots of quadratics over ℂ | user test cases, 2026-10-05 | Phase 2 (presentation) |
| Parametric system values laid out as −(z − 1)/2 and −(−1 − a)/2 instead of (1 − z)/2 and (a + 1)/2 | user test cases, 2026-10-05 | Phase 2 (presentation) |
| ~~Finite system points checked by substituting separate algebraic coordinates (composed resultants: x³y² + x = 4y, x + y = 7 − x² took 11 s over ℝ and 66 s over ℂ to verify, then over a minute to lay out over ℂ)~~ (closed by `NEW-EQUATION-RESPONSIVE1`) | user test cases, 2026-10-07 | `NEW-EQUATION-RESPONSIVE1` |
| Points whose coordinates are not exact algebraic numbers (closed forms with transcendental parts) still verify by exact substitution, which can be slow for high degrees | `NEW-EQUATION-RESPONSIVE1` | Phase 2 (systems) |
| Non-real decimals and order fall back to exact real and imaginary parts (slow for high degrees) on a rounding tie, a real part that may be zero, or equal real parts of different numbers | `NEW-EQUATION-RESPONSIVE1` | Phase 2 (presentation) |
| Positive-dimensional and parametric systems still verify by re-deriving at samples; their timing was not measured in this gate | `NEW-EQUATION-RESPONSIVE1` | Phase 2 (systems) |
| MathLive keeps a phantom open fence after an unbalanced `\left(` is set programmatically: every later `setValue` (even `''`) ends in `\left(\right.`. Typing is unaffected (typing `(` inserts a balanced pair); select-all and delete clears it. Reproduced on a bare `math-field` outside the app | post-merge Playwright check, 2026-10-07 | Wave 0b, in our MathLive extension package (user decision, 2026-12-01): first a minimal reproduction reported upstream, then our own workaround (balancing `\left`/`\right` before any programmatic `setValue`, and resetting a field stuck with the phantom), with a regression test. Both cover every delimiter MathLive fences with `\left`/`\right` ((), [], {}, |·|, ⟨⟩, ⌊⌋, ⌈⌉). The bug was reproduced with `(` only, so the reproduction checks each type (user question, 2026-12-02). The problem checker's "invisible closing bracket" warning reports it if it ever slips through ([page features](equation-page-features.md) §1). **Fixed by MATHLIVE-UPGRADE1 (2026-12-03):** the trigger is a programmatic `setValue` of an open fence with nothing after it (`x=\left(`). On a bare field, MathLive 0.108.3 then keeps the phantom for all ten fence spellings tried, `(`, `[`, `\{`, `|`, `\langle`, `\lfloor`, `\lceil`, `\lbrace`, `\vert` and `\lVert`, and every later value ends in `\left…\right.`. MathLive 0.111.4, now pinned exactly, keeps none: the change is probably 0.110's `setValue` fix for incomplete LaTeX (#2964), though no release names this bug. W0A-5 keeps a regression test per fence type instead of a workaround |
| Case conditions are not simplified: x²yc + x³ = axy shows "If ax − cx² = 0 and x³ = 0" where x = 0 says the same, and ax − cx² is not shown factored as x(a − cx) | user test case, 2026-10-07 | Phase 2 (presentation) |
| ~~"Some cases could not be checked against the assumptions" appears whenever case conditions couple several parameters (x²yc + x³ = axy with a ≠ 0, a < 0 or a > 0)~~ (closed by `EQUATION-SEMIALGEBRAIC1` PR B) | user test case, 2026-10-07 | `EQUATION-SEMIALGEBRAIC1` |
| ~~A stray vertical scrollbar beside tall answer rows (fractions), from `overflow-x: auto` on the math row~~ (fixed 2026-10-07, `overflow-y: hidden`) | user test case, 2026-10-07 | `NEW-EQUATION-RESPONSIVE1` follow-up |
| Over-determined non-polynomial systems (an extra equation cannot be certified exactly zero at a numeric point) | `EQUATION-CERTIFIED-NUMERICS1` (plan) | Phase 2 |
| Under-determined non-polynomial systems (the answer is a curve; needs a representation gate) | `EQUATION-CERTIFIED-NUMERICS1` (plan) | Phase 2 |
| Tangent or double non-polynomial roots (no sign change, so uniqueness cannot be proven; one variable runs to the work limit, systems are refused when detected: eˣ + sin y = 1, eʸ + sin x = 1 at (0, 0)); needs deflation or topological degree | `EQUATION-CERTIFIED-NUMERICS1` | Phase 3 (user decision, 2026-11-30: deflation and topological degree deferred; ball Krawczyk covers simple roots in Phase 2) |
| Non-polynomial systems with inequalities. Exact class: Strzebonski's cylindrical decomposition for systems transcendental in the first variable; beyond it, certified pavings only if the user allows them (open question 5) | `EQUATION-CERTIFIED-NUMERICS1` (plan) | Phase 2 (owner moved 2026-11-30) |
| tan inside mixed expressions (tan x = x) is still refused: the finder does not cut at the poles of tan | `EQUATION-CERTIFIED-NUMERICS1` PR A | Phase 2 |
| Definition rows show the normalized expression (10 − e^{x ln 3} − e^{x ln 2} = 0 for 2ˣ + 3ˣ = 10) rather than the typed one | `EQUATION-CERTIFIED-NUMERICS1` PR A | Phase 2 (presentation) |
| Numeric roots over ℂ (complex isolation of non-polynomial expressions) stay refused | `EQUATION-CERTIFIED-NUMERICS1` PR A | Phase 2 |
| The independent completeness cover applies to one equation plus constant range rows; inequalities and other shapes rely on each root's certificate plus re-derivation | `EQUATION-CERTIFIED-NUMERICS1` PR A | Phase 2 |
| Systems after exact elimination (and systems where it reduces to one numeric root) are proven by certificates, identity and re-derivation; the independent box cover runs only for systems decided wholly numerically | `EQUATION-CERTIFIED-NUMERICS1` PR B | Phase 2 |
| ~~Range rows on exact polynomial systems (x² + y² = 5, xy = 2 with 0 ≤ x ≤ 3) are refused as inequalities in a system~~ (closed by `EQUATION-SEMIALGEBRAIC1` PR A: decided by cylindrical decomposition) | `EQUATION-CERTIFIED-NUMERICS1` PR B | `EQUATION-SEMIALGEBRAIC1` |
| Conditions and ≠ rows in systems with kernels; systems with kernels over ℂ | `EQUATION-CERTIFIED-NUMERICS1` PR B | Phase 2 |
| A numeric system solution exactly on a range-row boundary (not an exact rational point) is refused | `EQUATION-CERTIFIED-NUMERICS1` PR B | Phase 2 |
| Solutions exact but not rational, such as (0, 0, ±√3), are shown as certified decimals (only wholly rational points are recognised exactly; PSLQ recognition is in the certified-numerics expansion) | `EQUATION-CERTIFIED-NUMERICS1` PR B | Phase 2 (certified numerics, PSLQ step) (owner moved 2026-11-30) |
| ~~Systems reduced by elimination to one numeric root verified forever (y = sin x, x + eʸ = 2)~~ (fixed in PR B: zero by identity in the root's variable) | `EQUATION-CERTIFIED-NUMERICS1` PR A | `EQUATION-CERTIFIED-NUMERICS1` PR B |
| An exact root where f′ = 0 (a closed-form double root next to numeric roots) skips the cover | `EQUATION-CERTIFIED-NUMERICS1` PR A | Phase 2 |
| Decomposition answers are verified at re-derivation strength (exact checks at each claimed cell's sample and a decomposition in the reversed variable order), not by a certificate. Witness certificates (accepted 2026-11-30) cover True/False answers; certificates for region answers are research | `EQUATION-SEMIALGEBRAIC1` PR A | Phase 2 (owner moved 2026-11-30) |
| Exact zero signs in the decomposition are proven by bisecting each coordinate to the Liouville bound (4,700–9,300 bits): the solver runs out of work on xy + yz + zx = 1 ∧ x² + y² + z² < 4 ∧ (z ≤ (x² − y²)/(x + 2) ∨ y > x²), (x² + y²)² − 4(x² − y²) + z² = 0 ∧ x² + y² + z² < 3 ∧ (z > (x² − y²)/y ∨ x + z ≤ 0), xyz + xy + yz + zx = 0 ∧ x² + y² + z² < 4 ∧ (z² ≤ x − y ∨ x² + y² ≥ 1) and z/(x − y) < x/(x + y) ∧ x² + y² + z² < 2 ∧ (z ≥ xy ∨ x² + y² > 1). Profiled: every nonzero sign is decided at 32 bits; the work goes to zeros of a row's own polynomial at samples on its own section, which are zero by construction. Fix: zeros known from the cell's sections (and a row's factors), and Newton or quadratic interval refinement instead of bisection where an exact zero test remains | user test cases (with Gemini), measured 2026-10-16 | Phase 2 |
| The verifier's second decomposition uses the reversed variable order, which can cost far more than the solver's: (x² + y² + z² + 3)² − 16(x² + y²) = 0 ∧ z > xy ∧ x, y > 0; z³ − 3xz + 2y = 0 ∧ x² + y² < 2 ∧ (z > x ∨ yz < 0); x² + y² + z² = 2 ∧ xy + z = 1 ∧ x³ − y + z > 0 ∧ (z > 0 ∨ x < y) are solved in 0.2–1.4 s, but the reversed order runs out of work while other orders finish in 0.2–1.3 s. The projection's degree sum ranks orders well for two of the three, not for the first. Fix: try the other orders by that ranking, each with a share of the work budget | user test cases (with Gemini), measured 2026-10-16 | Phase 2 |
| Cylindrical algebraic coverings (fast feasibility for conjunctions) and single-cell or NLSAT-style search | `EQUATION-SEMIALGEBRAIC1` PR A | Phase 2 (the quantifier-elimination stack, decided 2026-11-30) |
| Four or more unknowns often end in a work stop (the decomposition is doubly exponential in the number of variables, by nature) | `EQUATION-SEMIALGEBRAIC1` PR A | ongoing: eased by the Phase 2 quantifier-elimination stack, later by the native core (E7); never closed by a single gate (owner moved 2026-11-30) |
| ~~Rows with only inequalities choose one unknown automatically (one per equation row)~~ (closed by `EQUATION-SEMIALGEBRAIC1` PR B, user decision 2026-10-07: with no equation, every free name is an unknown) | `EQUATION-SEMIALGEBRAIC1` PR A | `EQUATION-SEMIALGEBRAIC1` PR B |
| Cell merging is decided at one sample of the section between them; descriptions in three or more unknowns that differ only symbolically (equal after simplification) stay separate cells | `EQUATION-SEMIALGEBRAIC1` PR A | Phase 2 (presentation) |
| Decimal style shows integer cell ends as 1.000000 (as interval answers do) | `EQUATION-SEMIALGEBRAIC1` PR A | Phase 2 (presentation) |
| Quantifiers on non-polynomial rows, over ℂ, and with a denominator in a quantified variable | `EQUATION-SEMIALGEBRAIC1` | Phase 2 |
| Parameter cases bounded by a root of degree ≥ 3 in the other parameters have no condition form and are refused | `EQUATION-SEMIALGEBRAIC1` PR B | Phase 2 (needs a root value inside conditions) |
| ~~No multivariate factorization: only powers of the unknown split off, so a polynomial with other factors keeps "k-th root" bounds where a factored form would give closed forms~~ (closed by W2c, `w2-spec.md` §6: CAD's projection, the one-parameter cells and the zero-product split factor polynomials in several variables into irreducibles) | `EQUATION-SEMIALGEBRAIC1` PR B | Phase 2 (native factorization) (owner moved 2026-11-30) |
| Quotients with free symbols are not cancelled in closed forms (2ac/c² is not shown as 2a/c), and products of radicals are not joined (√a·√2/2) | `EQUATION-SEMIALGEBRAIC1` PR B | Phase 2 (presentation) |
| Answers with parameters through the decomposition are checked at every cell of a reversed-order decomposition (cases disjoint and covering), not also at samples of each claimed case | `EQUATION-SEMIALGEBRAIC1` PR B | Phase 2 |
| Input forms the old Equation tests used that New Equation's row reader refuses with a typed message: subscripted names, ±, ∪, Max/Min, factorial, degree signs, integrals inside equations ([capability ledger](equation-capability-ledger.md)) | `EQUATION-RECONSTRUCTION-CLOSEOUT1` | Phase 2 |
| IMO 2006 P3 as a quantified row (∀a, ∀b, ∀c: ab(a² − b²) + bc(b² − c²) + ca(c² − a²) ≤ M·(a² + b² + c²)², answer M ≥ 9√2/32) runs out of work after about 114 s in four variables. Both sides are homogeneous, so normalising a² + b² + c² = 1 removes a variable: a homogeneity reduction before the decomposition | user benchmark ledger (with Gemini), measured 2026-11-16 | Phase 2 |
| Inequalities with radicals in several unknowns (IMO 2001 P5: a/√(a² + 8bc) + … ≥ 1 for a, b, c > 0) stop with a typed incomplete-implementation reason | user benchmark ledger (with Gemini), measured 2026-11-16 | Phase 2 |
| `M(a² + b² + c²)²` is read as a function M applied to an argument ("Predicate is not supported here"), so a parameter before parentheses must be typed `M·(…)` | measured 2026-11-16 | Phase 2 (row reader) |
| The constant i in Real mode with parameters, several unknowns or orders (one unknown without parameters is decided over ℂ and intersected with ℝ) | `EQUATION-RECONSTRUCTION-CLOSEOUT1` | Phase 2 |
| Real roots of ((z³ + z + 1)/(z − m))ⁿ = b and similar: after outer-power decomposition the inner cubic in two parameters needs a root of degree ≥ 3 inside conditions (the row above, from `EQUATION-SEMIALGEBRAIC1`) | `EQUATION-RECONSTRUCTION-CLOSEOUT1` | Phase 2 |
| Exact real and imaginary parts of algebraic numbers off the unit circle compose resultants of degree d² (sin 4x + sin 6x = 1 over ℂ reaches the work stop) | `EQUATION-RECONSTRUCTION-CLOSEOUT1` | Phase 2 |
| x² + y² = z² + w², xy = zw solved for x and y over ℝ is refused: "two cases with different answers hold for these values" (w = −1, z = −2). It has four solutions: (z, w), (w, z), (−z, −w), (−w, −z) | found 2026-12-26 while trying problems for the plan | Phase 2 (W3b proposed) |
| w² + x² − yz = 1, wy − xz = 0 solved for all four unknowns, over ℝ and ℂ, lists a piece that can never hold (0/x ≠ 0) and shows y = (w² + x² − 1)/0 in it, under "Verified exactly"; the rest of the answer is right | found 2026-12-26 while trying problems for the plan | Phase 2 (W3b proposed) |

### Phase 2 and Phase 3 items (user decisions, 2026-10-14)

| # | Item | Owner |
| --- | --- | --- |
| S1 | Holonomic foundation: functions held as a linear ODE plus initial conditions; operator algebra, closure (sum, product, algebraic substitution), exact zero test, series via recurrences, certified evaluation | **Moved** to the shared [special functions crate](../special-functions/special-functions-handoff.md) (user decision, 2026-12-29) |
| S2 | pFq layer: names and recognition (₁F₁(½; 3/2; −x²) → erf), contiguous relations, the Kummer, Pfaff and Euler transformations, symbolic parameters | **Moved** to the shared [special functions crate](../special-functions/special-functions-handoff.md) (user decision, 2026-12-29) |
| S3 | Meijer G layer: definite integrals and transforms by Mellin convolution, products of special functions (Equation's own layer; Integration keeps its own until a later extraction, per the no-shared-logic rule) | **Moved** to the shared [special functions crate](../special-functions/special-functions-handoff.md) (user decision, 2026-12-29) |
| S4 | Modules for functions outside the holonomic class: the Γ family (Γ, ψ, B, Γ ratios); inverses (all branches of Lambert W, Wright ω, generalized W, Γ⁻¹); elliptic functions (sn, cn, dn, ℘, θ); ζ and the polylogarithm in s; Painlevé last | **Moved** to the shared [special functions crate](../special-functions/special-functions-handoff.md): definitions and values (user decision, 2026-12-29). Solving with them and inverting them stay in Equation, with today's Lambert W |
| S5 | What "covered" means for each function: certified evaluation at any precision (ℂ included, DLMF branch cuts); derivatives, series and asymptotics; identities; inverses and zeros; use in the solver and as an answer; verification | **Moved** to the shared [special functions crate](../special-functions/special-functions-handoff.md) (user decision, 2026-12-29) |
| S6 | Scope by tier: tiers 1–2 at full depth; tiers 3–4 with a name, numerics and a conversion rule; tier 5 belongs to other workspaces (number theory, combinatorics); tier 6 only on request ([list](special-functions-priority.md)) | Replaced: the crate's study sets the scope, and the list of functions is not its basis (user decision, 2026-12-29) |
| S7 | Ball arithmetic for special functions, built on the dyadic-ball step of the certified-numerics expansion | **Moved:** balls in the numerics crate, function values in the [special functions crate](../special-functions/special-functions-handoff.md) (user decision, 2026-12-29) |
| S8 | Contract and UI for every new function: expression nodes in the result schema, printer, keyboard keys and tooltips | Phase 3, on the special functions crate |
| S9 | Equations special functions unlock: x^x = a, aˣ = bx + c, polynomial–exponential mixes, Γ(x) = a, and e^z = z over ℂ (roots −W_k(−1), an infinite family) | Phase 3, on the special functions crate |
| C1 | \|z\|, Re z, Im z, arg z and z̄ on unknowns over ℂ (\|z − 1\| = 2, Re z > 0 ∧ \|z\| < 3) | Phase 2 |
| C2 | Turn \|z\|, Re and Im rows into real problems: z = a + bi, decided by the stage-16 decomposition | Phase 2 |
| C3 | Regions in ℂ as answers (discs, half-planes, annuli): the cylindrical kind over (Re, Im) shown in complex notation, or a new set kind | Phase 2 |
| C4 | Quantifiers and parameters over ℂ: quantifier elimination over ℂ (comprehensive Gröbner systems), constructible sets (equations plus ≠) as answers | Phase 2 |
| C5 | Certified roots of non-polynomial functions over ℂ: Krawczyk on complex boxes, with the argument principle to prove completeness. Replaces Graphing's seed-grid Newton, which stage 17 moved temporarily to `src/lib/symbolic-engine/equation/numeric/complex-sampling/` (temporary, must be replaced later). Under the no-copying policy (2026-11-30) Graphing rewrites its five importers natively (evaluator, sampling, locus, trace, roots); Equation's C5 then replaces the temporary module | Phase 2 |
| C6 | Multivalued functions over ℂ: the principal value (decided). Extend it consistently to z^w with symbolic w, inverse trig over ℂ and Lambert W branches; explicit branch functions such as W_k may come later | Phase 2 |
| C7 | Display a + bi by default, with an optional polar form re^{iθ} | Phase 2 |
| E1 | Benchmark stage (its comparison with Mathematica and Maple has [rules](#the-benchmark-against-mathematica-and-maple-owner-2026-12-30); owner, 2026-12-30): the Kamke ODE collection (about 1,900), the `Solve`/`Reduce`/`DSolve` documentation examples of Mathematica, SageMath's `solve` doctests. Count solved, refused with a typed reason, wrong (target 0), and time per case. Claim parity with other systems only from these numbers. Times are measured and published for comparison with other systems; target figures (for example under 0.5 s for typical queries and under 5 s for the heaviest cross-domain cases) are performance goals for that comparison, never limits in code (user decision, 2026-11-16). Every case is graded on the outcome ladder (user decision, 2026-11-30, in "Phase 2 decisions"). | Phase 2, W6; its ODE part after DE1 and DE2, in Phase 3 |
| E2 | Recurrences (the analogue of Mathematica's `RSolve`), with the ODE operator algebra | Phase 2 |
| E3 | Partial differential equations, classical linear ones first | Phase 3, now part DE5 of the [five parts](#phase-3-odes-and-pdes-owner-2026-12-30) (owner, 2026-12-30) |
| E4 | Integer domain: linear Diophantine and Pell equations, modular equations, finite fields | Phase 2, after History (user decision, 2026-12-29; Phase 3 before) |
| E5 | ⌊x⌋, ⌈x⌉ and mod as kernels the user can type | Phase 2: T1 and the single-floor rewrite; Phase 3: T2–T4; place to be decided: T5 (tiers in "Phase 2 decisions", 2026-11-30) |
| E6 | Matrix equations (AX = B, Sylvester, det(A − λI) = 0, X² = A): Equation's own private linear algebra, Matrix keeping its own (no shared logic, user decision 2026-10-16) | Phase 3 (user decision, 2026-11-30): M1 linear (AX = B, Sylvester, Lyapunov, Stein by exact Kronecker vectorization), M2 quadratic (Riccati, X² = A), M3 matrix functions; matrix input is built then. Numeric methods (Bartels–Stewart) only with certified enclosures |
| E7 | Native-core speed for scale (large Gröbner bases, decompositions in four or more variables): the Rust core above | Wave 0, before Phase 2 (user decision 2026-12-01); native desktop speed after parity |
| E8 | Equations whose unknown is a function, such as f(x + y) = f(x) + f(y). No general method exists, and the answer depends on what f may be (continuous, a polynomial, any function), so the row must say it. Only kinds with a complete method are answered; the rest is a typed refusal | Phase 3 (user decision, 2026-12-26) |
| E9 | Piecewise definitions typed in a row, such as f(x) = {x < 0: −x, x}. The typed form is planned for Graphing ([input language](../input/math-input-language-spec.md) §16.3); solving with it is Equation's | Phase 3 (user decision, 2026-12-26) |
| E10 | Sums and products with an unknown limit, such as 1 + 2 + … + n = 55. Needs W6's recurrences for closed forms and whole-number unknowns (E4). Sums of floors stay with E5's T5 | Phase 3 (user decision, 2026-12-26) |
| E11 | Sets. Sets of numbers, such as "for which a is [a, a + 1] inside {x : x² < 4}"; a set as the unknown, such as A ∪ X = B (A inside B, and X between B∖A and B), with true/false logic the same way; sizes of sets, such as \|A\| = 20, \|B\| = 15, \|A ∪ B\| = 28 giving \|A ∩ B\| = 7, which needs E4 | Phase 3 (owner, 2026-12-30) |
| E12 | Whole numbers with inequalities, on E4. Linear ones have a complete method; not every nonlinear one can be decided | Phase 3 (owner, 2026-12-30) |
| E13 | Matrices as letters, such as AX = B giving X = A⁻¹B when A can be inverted, with its conditions. Linear ones; no general method exists. With E6 | Phase 3 (owner, 2026-12-30) |
| E14 | Unknown polynomials, such as p(x + 1) − p(x) = x². Complete when the degree is known; otherwise case by case | Phase 3 (owner, 2026-12-30) |
| E15 | Equations with a very small letter, such as x³ + εx = 1 for ε near 0, answered as x ≈ 1 − ε/3 with the order of what is left out | Phase 3 (owner, 2026-12-30) |
| E16 | Fitting: the a and b that best match measured data. On the largest and smallest value (Phase 2) and measurement uncertainty (U3) | Phase 3 (owner, 2026-12-30) |
| E17 | Probability equations, such as k with P(X > k) = 0.05. On the special functions crate | Phase 3 (owner, 2026-12-30) |
| T1 | Scaling letters away: ax² + bx + c = 0 with x = (b/a)y is y² + y + ac/b² = 0, with b = 0 apart. Found by a Hermite normal form of the exponents (Hubert and Labahn) | Phase 2, a trial in W3c (user decision, 2026-12-29) |
| T2 | Half-angle, t = tan(θ/2), for systems with several angles (robot arms), as it is used for one unknown today | Phase 2, W5 (user decision, 2026-12-29) |
| T3 | Changes of variable for ODEs: t = ln x (Euler–Cauchy), v = y¹⁻ⁿ (Bernoulli), the Riccati substitution, the Laplace transform, Lie symmetries (a search; its failure proves nothing) | With the ODEs: Phase 3, DE1 and DE2 (owner, 2026-12-30; W6 before) |
| T4 | Matrix conditions P ≻ 0 and P ⪰ 0 as ordinary inequalities on determinants: the leading principal minors for ≻, all principal minors for ⪰. For Lyapunov, Riccati and Stein conditions, with E6 | Phase 3 (user decision, 2026-12-29) |
| T5 | Stability tests: "every root has Re(s) < 0" as inequalities (Routh–Hurwitz); the bilinear substitution for discrete systems (every root inside the unit circle); the Rekasius substitution for delays, exact where a root crosses the imaginary axis | Phase 3 (user decision, 2026-12-29) |
| T6 | Euler–Lagrange: "make this integral smallest" as an ODE with its conditions. A solution of the ODE is only a candidate; that it is smallest needs its own proof | Phase 3 (user decision, 2026-12-29) |
| T7 | Removing an integral of the unknown: a memory (Volterra) equation whose kernel satisfies a linear ODE, such as e^{−(x−t)}, becomes an ODE by differentiating, with the initial values it gives | Phase 3 (user decision, 2026-12-29) |
| T8 | Infinite sums recognized as functions, such as Σ xⁿ/n! = eˣ, with where they converge. Sums that need special functions wait for the owner's plan for those | Phase 3 (user decision, 2026-12-29) |
| F1 | Functions people define, used in other ways: f(x + 1), f(f(x)), f⁻¹(x), f′(x), domain and range. Today a `let` is expanded into every use. Beside E9 | Phase 3 (user decision, 2026-12-29) |
| F2 | Known functions rewritten in equal forms: one table (exponentials, half-angle, series, ODE, inverse functions), each form with the conditions under which it holds, usable by every part of the solver | Phase 2, W5 (user decision, 2026-12-29) |
| F3 | Maps with several inputs and outputs, such as T: ℝ³ → ℝ⁴, T(x, y, z) = (x + y, y − z, x + z, 2x), linear or not: typed as one definition; T(v) = b, the kernel, one-to-one, and which outputs are reached, all as equations. Needs vectors (E6); the border with the Linear Algebra workspace is being revised by the owner | Phase 3 (user decision, 2026-12-29) |

### The rule for mixing additions (user decision, 2026-12-29)

Owner: "we dont expect what might a user types so we need to be careful about this". Every addition to Equation, in either phase:
1. is one exact step that keeps its own conditions, such as b ≠ 0;
2. accepts any problem of its kind, not a fixed list of forms;
3. has its answer checked against what the person typed, not against the transformed problem;
4. ends a mix it cannot handle in a clear refusal, never in a partial answer;
5. is tested in pairs with the other additions, and on random mixed problems.

The crusher cases the owner made with Gemini show what is needed; they are not run without the owner's word. Some have no complete exact method known to us (Schrödinger–Poisson and its versions, the brachistochrone with an obstacle, Hung's version C): proven numerical answers or a refusal. Hung's version A over all of ℝ⁴ is false as written: at a = b = c = d = −1 it says −2 ≥ −1.

### Phase 3: ODEs and PDEs (owner, 2026-12-30)

Owner: "we will reserve phase 3 for them in which we will tremendously increase phase 3 scope and delay others such as fractional derivatives or delay functions later in phase 3 where relevant". Each part is large and is a release of its own. The sources are in the [findings](../../../.memory/research/architecture/ode-pde-findings-2026-12.md).

| Part | What it adds | What it promises |
| --- | --- | --- |
| **DE1: linear ODEs** | Any order; systems, with matrices (E6); solutions in named special functions; factoring, Kovacic, rational and exponential solutions, solutions around singular points | Complete for the kinds a method decides. Otherwise a refusal |
| **DE2: nonlinear ODEs** | A problem split into separate cases, so that no special solution is lost (y = 0 for y′ = y^(2/3)); first-order methods (rational and algebraic solutions, first integrals, Abel, Riccati); the test for an equation that is linear after a change of variables; Lie symmetries and integrating factors | Complete for some families. For the others, a wide search whose answer is then proven complete; otherwise a refusal |
| **DE3: proven numbers** | Starting-value, boundary and eigenvalue problems (y″ + λy = 0 with y(0) = y(π) = 0), and ODEs tied to ordinary equations | A value with a proven error, or a refusal. For nonlinear boundary problems, finding every solution is not promised |
| **DE4: facts without solving** | "Does it stay below 5 forever?", "can it ever reach zero?", on the quantifier-elimination stack | Whether a given region is never left is decidable for polynomial ODEs. Finding the region that proves a claim is a search, and reachability has no general method: proven, disproven or refused |
| **DE5: PDEs** | Linear systems with constant coefficients (heat, wave, Laplace); boundary problems; first-order PDEs; symmetries; travelling waves; proven numbers on simple shapes | Complete for homogeneous linear systems with constant coefficients. The rest family by family |

- **Search, then proof.** For a linear ODE of order n, n independent checked solutions are the complete answer, however they were found. For a nonlinear one, the uniqueness theorem shows where solutions may be missing, and those places are examined apart. So a search can be wide, and the answer is still complete or refused. Each search method is approved by the owner with its gate, under the [rule on heuristics](#heuristics-need-the-users-approval-user-decision-2026-11-16).
- **What nobody can do.** Whether a system of nonlinear ODEs has a convergent solution is undecidable, and so is the existence of power-series solutions for PDEs (Denef and Lipshitz, 1984).
- **First needed:** Integration, the four shared crates, and matrices (E6).
- **Every ODE waits for this phase,** the simplest ones too; W6 builds none (owner: "leave to the full ode and pde roadmap").
- **After the five parts:** delay, fractional, integral and stochastic equations.
- **Open:** where the proven solver of DE3 lives, Equation or a crate of its own (owner: decided once the four crates and W3 are done); where E6 and E11–E17 stand beside the five parts.

### The benchmark against Mathematica and Maple (owner, 2026-12-30)

The owner buys the licences, and the comparison uses the latest releases only. It replaces W1b's "Mathematica is not used" for this stage. Its rules:
1. The latest release of every system, on the same computer, with the same time limit.
2. Most problems come from published books and test sets, not from us.
3. Some problems stay hidden from the solver's development.
4. Every answer is checked by something other than our own checker.
5. Solved, refused, wrong and out of time are counted apart.
6. Everything is published, including where we lose.

- **Before buying,** the owner asks both companies in writing whether a published comparison is allowed and under which licence. Neither licence could be read in full from here. Maple's student and personal licences bar commercial use; Wolfram's terms of use restrict use with AI tools. If that covers Mathematica, the owner runs it, not an agent.
- **When:** close to W6's benchmark, so that the versions are current. The ODE and PDE problems are compared after DE1, DE2 and DE5.
- **Claims:** "superior" is said only for an area where these numbers show it.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live
