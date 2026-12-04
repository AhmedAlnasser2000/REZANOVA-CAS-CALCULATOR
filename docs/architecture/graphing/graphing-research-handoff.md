# Graphing research handoff: current engine, literature survey and open questions

Date: 2026-12-02. Prepared by Claude (Fable 5.2) with the project owner.

This document is for an outside reviewer who has not seen the repository. It is self-contained: it describes the Graphing workspace as it exists today, the project rules any proposal must respect, the decisions already taken, a literature survey checked on 2026-12-02, and the questions we want you to research.

## 1. What we ask of you

The owner wants Graphing to be **research-grade**: every picture and every reported point should be proved correct, or clearly marked as not decided. We surveyed the literature (section 7) and found where the engine matches published methods, where it is behind, and three areas where we found no certified method at all.

Please:

1. **Check our survey.** Tell us where a claim in section 7 is wrong, outdated or incomplete.
2. **Find what we missed**, especially work from 2023 to today, for each question in section 8.
3. **Look hardest at the three open areas** (section 7.3). A certified method there, even a partial one, changes our plan.
4. **Suggest a better design** where you see one, within the rules in section 5.

### Rules for your answer

- **Search live.** Do not answer from memory. Give a link for every paper, standard or tool you cite, and say whether you read the abstract, the full text, or only a search snippet.
- **Never invent a reference.** An earlier outside review of another part of this project contained a made-up citation. If you cannot find a source, say so.
- **Separate certified from heuristic.** For each method say exactly what it guarantees: existence, uniqueness, completeness (nothing missed), correct topology, termination. Say what it assumes (polynomial input, smooth curves, simple roots, a conjecture such as Schanuel's).
- **Say what class of functions it covers.** Most certified results are for polynomials. Our users type `sin`, `exp`, `log`, `floor`, `abs`, powers and compositions of them.
- **Report absences.** "I searched for X and found nothing" is a useful result. Say which queries you ran.
- You have not seen the code. Where your advice depends on a detail this document does not give, ask.

## 2. The product in brief

REZANOVA (internal name Calcwiz) is a desktop computer-algebra calculator. It is written in TypeScript with React, packaged with Tauri (the desktop window is WebKitGTK on Linux), and also runs in a browser. It is a preview release, Linux first.

It is organised as **workspaces**. Four matter: Equation (an exact solver being rebuilt), Integration (symbolic, Risch-style), Notebook (documents) and **Graphing**. The rest are being replaced.

Heavy computation runs in web workers under a scheduler the project calls OOE (Order of Execution). OOE launches jobs, cancels outdated ones and decides which results may be shown. It owns no mathematics.

## 3. Graphing today

Graphing was built in 32 planned steps ("moves") plus about a dozen extra gates, from July to October 2026. Its code is about 170 source files and 62 test files. Nothing has changed since 2026-10-07.

### 3.1 What a user can graph

- **Explicit curves:** `y = f(x)` and `x = g(y)`. A bare expression such as `sin x` is read as `y = sin x`.
- **Implicit curves:** any equation in x and y, for example `x² + y² = 9` or `sin(x − y) = 6x`.
- **Inequality regions,** including chains such as `x < y ≤ 2`. Strict edges are dashed.
- **Parametric curves** `(x(t), y(t))` and **polar curves** `r = f(θ)`, with optional parameter ranges.
- **Piecewise functions.** The first branch whose condition holds is drawn (as in Desmos). Conditions accept `and`, `or` and `≠`. Up to 32 branches. Polar curves can be piecewise.
- **Point sets** (up to 2,000 points), text notes, and **sliders** created from any unknown symbol.
- **Real surfaces** `z = f(x, y)` in an interactive 3D view.
- **Complex maps** `f(z)`, shown as domain colouring or as four linked panels (Re, Im, modulus, argument).
- **Complex loci** on an Argand plane, for example `|z − 1| = 2` or `Arg z = π/4` (up to 4 clauses).
- **Complex roots** of an equation in z.
- An optional overlay that shows the real and imaginary parts of `y = f(x)` where it becomes complex.

There are **no lists** of any kind (no `[1, 2, 3]`, ranges, list arithmetic, tables, regression or statistics). Adding general lists is planned; see section 6.

**Functions supported by the real evaluator (34 operations):** add, multiply, divide, negate, power, root, square root, rational constants, abs, sign, floor, ceil, round, mod, max, min, exp, natural log, log, the six trigonometric functions, arcsin, arccos, arctan, sinh, cosh, tanh, arsinh, arcosh, artanh.

**Functions supported by the complex evaluator:** the arithmetic operations, power, root, square root, exp, log, sin, cos, tan, sinh, cosh, tanh, the inverse trigonometric and hyperbolic functions, abs, arg, conjugate and real part.

There are no special functions (gamma, Bessel, erf and so on).

### 3.2 Architecture

```
typed LaTeX → parser → structured relation → evaluator plans
            → samplers (workers) → renderer-neutral scene → renderers
            → finders and Analyze (workers) → evidence
```

- **Parser.** MathLive supplies the editor and Compute Engine parses LaTeX to MathJSON. Graphing's own classifier turns that into a structured relation (explicit, implicit, inequality, parametric, polar, piecewise, complex map, complex locus). Nothing downstream reads LaTeX strings.
- **Scene.** Samplers produce a renderer-neutral scene: paths, regions, point batches and labels, in typed arrays. The same scene feeds every renderer and the headless tests.
- **Renderers.** SVG is the exact reference. A WebGL2 layer draws fields per pixel. Three.js draws 3D.
- **Three sampling passes per change:** preview, settled, polished. Outdated passes are cancelled.
- **Versioned contracts** (validated with zod) for the graph document, session, samples, scene and analysis results.

### 3.3 Numeric machinery

All arithmetic is IEEE double precision (about 16 digits) unless stated.

| Component | What it does |
|---|---|
| Real evaluator | Compiles an expression to a flat postfix tape of at most 512 instructions. |
| Automatic differentiation | Forward mode on the same tape; exact derivatives up to rounding. |
| Interval evaluator | Outward-rounded enclosures for all 34 operations, with enclosures of the derivative. Each result also carries three flags: defined on all, part or none of the input; continuous; continuously differentiable. |
| Rounding | `+ − × ÷ √` are widened by one unit in the last place per operation. Library functions (`sin`, `exp`, `log`, …) are widened by **3 units, as an assumed safety margin**. |
| Affine arithmetic and mean-value form | Tighter ranges where a variable occurs several times. The enclosures are intersected. |
| Complex interval arithmetic | Rectangles `[re] + i[im]`, for meromorphic operations only (sums, products, quotients, integer powers, exp, trigonometric and hyperbolic functions). Logarithms, roots and non-integer powers are not supported. |
| Double-double | About 32 digits with a running error bound. Used only for trace readouts where doubles cancel, such as `(eˣ − 1)/x` near 0. |
| Arbitrary precision | **None.** |

### 3.4 How each kind is drawn

- **Explicit curves.** Adaptive sampling in screen space (seed spacing 12 to 32 pixels, refined until the midpoint error is 0.2 to 1.5 pixels). Between neighbouring samples an interval enclosure checks for a spike narrower than the sampling and refines there. Curves are not joined across poles. This is reliable in practice but **not proved**: the picture is a sampled polyline.
- **Parametric and polar curves.** Adaptive sampling in the parameter, with the same tolerances. Not proved.
- **Implicit curves.** A viewport grid of cells (6 to 32 pixels) is refined adaptively. An interval enclosure of F over a cell rules the cell out when it excludes 0. A **Plantinga–Vegter test** on the gradient enclosure certifies that a cell holds at most one simple arc. Cells that might contain the curve without a sign change (a touching curve such as `(x − y)² = 0`, or an isolated point such as `x² + y² = 0`) are still drawn. Crossings such as `x² = y²` are joined through their singular point by a special case, not by a certified method. When the budget runs out, the result is marked "reduced detail".
- **Regions.** `y > f(x)` and `x > g(y)` are drawn as one boundary closed against the viewport edge. Other inequalities use the implicit grid.
- **Piecewise.** Each condition is solved for the intervals where it holds. Polynomial conditions use an exact solver; every other condition uses the complete isolator described in 3.5. Boundaries get exact forms where possible (`√2`, not 1.414…). Open and filled circles mark which branch owns each end.
- **Complex maps.** On the GPU the function is evaluated per pixel in a fragment shader. On the CPU it is evaluated on coarse tiles; that path is kept for tracing, Analyze and fallback.
- **Surfaces.** A vertex shader draws the surface; a CPU mesh is kept for picking and tracing.

### 3.5 Finding points of interest

The module that finds and certifies points is called PTX.

- **Finders for roots, extrema and intersections** evaluate the function at **400 equally spaced points** across the view, then refine: bisection where the sign changes, golden-section search for extrema and for touching roots. A root between two samples that does not change sign there can be missed.
- **Proofs afterwards.** Each point found is then tested:
  - **Krawczyk test:** proves that exactly one root lies in a small interval.
  - **Sign change on a continuous interval:** proves at least one root.
  - **Exact polynomial factorisation:** gives exact roots for polynomial cases.
- **Nothing proves the list is complete**, except in the one place below.
- **Complete isolator** (`isolate.ts`, used only for piecewise conditions). It splits an interval until every piece is decided: the enclosure excludes 0; or the function is continuous and monotone with opposite signs at the ends (exactly one root); or the function is identically 0; or the piece is narrowed to a discontinuity. Pieces still undecided when the work budget ends are **counted, never guessed**. Touching roots are located but not proved.
- **Curve features for every kind:** axis crossings, points with horizontal or vertical tangent, curve ends, passes of a polar curve through the origin, intersections between any two kinds of curve (reduced to a one-variable root search where possible, otherwise a 2-D Newton solve), region corners.
- **Asymptotes:** exact for rational functions; numeric otherwise, from values that settle at large |x|. Poles of `tan`, `sec` and `cot` are named as multiples of π.
- **Zero stretches and coinciding curves:** where a function is 0 on a whole interval, or two curves coincide, one finding is reported for the stretch.
- **Complex maps:** the argument principle counts zeros minus poles in a box. Each piece of the box edge is accepted only when a complex interval enclosure excludes 0, so the count cannot be wrong. This applies only to meromorphic maps.
- **Complex roots:** polynomials get all n roots (exact where the polynomial splits exactly). Every other equation uses **Newton's method from a grid of starting points**, reported as "not a complete list". Equations with conjugates, Re, Im, modulus or arg use a real 2-D Newton solve with finite-difference derivatives.

### 3.6 Evidence levels

Every finding and every trace readout carries one of these levels: `exact-proved`, `interval-proved`, `conditional`, `numeric-validated`, `sampled-estimate`, `suspected`, `inconclusive`, `unsupported`.

Analyze can report: root, x-intercept, y-intercept, extremum, intersection, hole, pole, vertical, horizontal and oblique asymptotes, domain boundary, piecewise continuity (continuous, jump with its size, removable, asymptote, with both one-sided limits), level contour, stationary point, local extremum, complex zero, complex pole, branch point, turning point, curve endpoint, origin crossing, region corner.

### 3.7 GPU path

- WebGL2 fragment shaders draw implicit curves, regions, domain colouring and complex loci per pixel. A vertex shader draws surfaces.
- GPU arithmetic is 32-bit floating point. A guard switches to the CPU path when a pixel spans too few float steps (deep zoom).
- **GPU pixels are display only.** Tracing, Analyze, export and every evidence claim use the CPU evaluation. A fallback to CPU is shown to the user.
- The GPU does no interval arithmetic.

### 3.8 Limits and budgets

- Per sampling pass: at most 4,096 to 160,000 samples (scaled to the viewport) and **250 ms (preview), 1,000 ms (settled) or 1,500 ms (polished)**.
- Analyze: **600 ms in total**, shared between curves. When one curve uses up its share, its finder stops and returns what it has; that path does not mark the list incomplete.
- Document: 100 items, 64 free symbols, 32 piecewise branches, 64 condition clauses.
- Measured speed (4× CPU throttle): first preview 84 to 151 ms, settled picture 205 to 272 ms. A complex zoom updates in about 40 ms on the GPU.

### 3.9 Known weaknesses

1. Finders search by sampling, so lists of roots, extrema and intersections can be incomplete.
2. A false intersection is reported where the open end of a piecewise branch touches another curve (for `x` if `x < 1`, `x + 1` if `x ≥ 1`, against `y = 1`, a false meeting at `x = 1`).
3. Complex roots of non-polynomial equations are heuristic.
4. Proofs rest on an unproved margin for library functions (section 3.3).
5. Precision stops at 16 digits (32 in a few readouts).
6. Results depend on machine speed, because the budgets are clock times.
7. Drawing of explicit and parametric curves is not proved.
8. Not yet done: self-crossings of parametric and polar curves, asymptotes of non-explicit curves, region facts, tracing on 3D surfaces, Riemann sheets and surfaces, export.

## 4. How it compares with other tools (measured earlier)

- **Desmos** (observed in a browser, July 2026): one 2D canvas and one long-lived worker; about 16.7 ms per frame while zooming. Its internals are not documented. We found only speculation that it uses interval arithmetic.
- **GeoGebra** (source read and run locally, September 2026): implicit curves by an adaptive quadtree on the CPU, with a Bernstein-basis route for polynomials; it gives up on extreme workloads.
- **Equation.io** (run locally, September 2026): evaluates every pixel in a GPU shader, so it is very fast (first update in 32 to 47 ms where our CPU path took about 520 ms). It **draws false regions**: for `x·y^(sin x − cos x) = y^(3x)` it paints a band where the two sides are about 40 and 1.3 × 10³⁶.

A matched benchmark against these three is planned and has not been run. Adding Graphest to it as a correctness reference is under consideration.

## 5. Project rules a proposal must respect

1. **No shared mathematics between workspaces.** Graphing keeps its own private solver and numeric code and rebuilds any logic natively. Code is never copied from another workspace without the owner's approval. Only big integers may be shared.
2. **No heuristic methods without the owner's approval.** Where only a heuristic seems available, search the literature for a complete method first and bring the findings to the owner.
3. **Timing figures are targets, never caps.** A time budget must not limit what the engine can compute. *Superseded for Graphing on 2026-12-04:* this document said "Limits are counts of work done, plus a user Stop." The user decided that Graphing has no work counts and no Stop; see the [outcome ladder](graphing-outcome-ladder.md) §2.
4. **Our own code.** No outside mathematics library at runtime. Arb/FLINT in particular may be used only if needed and only with the owner's explicit permission. Published algorithms may be implemented from the papers.
5. **Evidence honesty.** Never present a sampled or estimated result as proved. An undecided case is reported as undecided.
6. **GPU pixels are never evidence.**
7. **A Rust core is planned.** The Equation workspace is moving to Rust (compiled to WebAssembly) now. Graphing stays in TypeScript for the moment; its numeric kernel may move to Rust later.

## 6. Decisions already taken

- **Rebuild the finder layer on the complete isolator**, so every list is "all of them in view, proved" or "N places undecided". This also removes the false-intersection bug.
- **Replace the heuristic complex root finder** with a certified one. *Amended on 2026-12-04:* built from the Krawczyk test, Pellet-type tests and certified discs, not the argument principle ([kernel roadmap](graph-kernel-roadmap.md) §3.6).
- **Graphing gets its own complex arithmetic and its own directed rounding.**
- **Replace clock budgets.** *Superseded on 2026-12-04:* "with work counts and a Stop" no longer holds. Graphing finishes by the rule in the [outcome ladder](graphing-outcome-ladder.md) §2, with no Stop button and no work limit.
- **Write our own elementary functions with proved error bounds**, so proofs no longer rest on the 3-unit margin.
- **Order:** finder rebuild, then the complex rewrite, then general lists.
- **Add general lists** to Graphing. The scope (list values and ranges; indexing, filters and list functions; lists in every feature; tables, regression and statistics) is not yet decided.
- **Higher precision on demand** is wanted. It waits for the shared big integers.

## 7. Literature survey (checked 2026-12-02)

Method: 25 web searches and 16 primary pages read (arXiv abstract pages, IEEE status pages, the ECMAScript specification, project pages). We read abstracts, not full papers, unless noted.

### 7.1 Where the engine stands

| Capability | Best published method we found | Graphing today |
|---|---|---|
| Smooth implicit curves | Plantinga–Vegter (2004). Complexity analyses (Burr et al.; Cucker et al. 2020) cover polynomials only. | Matches; applied to non-polynomial functions too. |
| Real roots of general functions | Subdivision methods complete for simple roots, with other roots output in bounded boxes: Xu–Yap "Miranda" (2019), Cheng–Wen (2022). | The isolator matches this design but is used in one place. |
| Proved drawing of any relation | Tupper (SIGGRAPH 2001). Graphest (open source, Rust) implements most of it and states the goal "never gives an incorrect result". | Behind. |
| Several curves with all their crossings | Burr–Byrd (2023, revised 2024): certified for any number of plane curves that cross transversally. | Behind. |
| Complex roots | Root clustering with soft zero tests (Yap–Sagraloff–Sharma 2013); Krawczyk for systems of analytic functions (Burr–Lee–Leykin 2019). | Behind; the counting part exists. |
| Global extrema | Interval branch-and-bound. A 2026 paper states that Taylor models are still not used in global optimisation solvers. | Behind. |
| Elementary functions | CORE-MATH: correctly rounded double-precision functions, with written proofs for some (sin, asin, sinh). | Behind. |
| Precision | Ball arithmetic in FLINT (Arb was merged into FLINT 3). | Behind. |

### 7.2 Recent work (2024 to 2026)

- **IEEE 1788-2015**, the interval arithmetic standard, is listed as **Inactive-Reserved since 2026-03-26**, with no active project. **IEEE 1788.1-2017** (the simplified standard) is active.
- **FLINT pull request 2851** (merged September 2026): a new limb-radix ball arithmetic with elementary functions reported 1.3 to 3.9 times faster than Arb's, marked experimental.
- **Burr, Hauenstein, Lee (February 2026):** certified surface approximation by a generalised interval Krawczyk test, for systems of analytic equations.
- **Certified path tracking:** Duff–Lee (ISSAC 2024); Guillemot–Lairez with the Rust tool Algpath (2024); Lee, a priori step bounds (December 2025); a certified monodromy computation for 1,111 Belyi maps (April 2026). All for algebraic (polynomial) systems.
- **Burr, Byrd, Lee (2025):** certified projections of smooth algebraic space curves by path tracking.
- **Xu and others (March 2026):** a labelled dataset of nonlinear systems for subdivision solvers.
- **Raffalli (October 2026):** root isolation for analytic functions by cubic Hermite interpolation. Its abstract says it "cannot, in general, provide a rigorous certification". We treat it as heuristic.
- **Geréb–Sándor (2024):** polyarc-bounded complex intervals, tighter than rectangles or discs.
- **Ziv (November 2026):** a language and sound compiler for writing correctly rounded function libraries.
- **ECMAScript specification:** the behaviour of `Math.sin`, `Math.exp` and the rest "is not precisely specified"; no error bound is given. fdlibm is recommended but not required.

### 7.3 Open areas: we found no certified method

1. **Singular points (crossings, cusps, isolated points) of non-polynomial implicit curves.** The certified method we found (Burr, Choi, Galehouse, Yap) is for algebraic curves. Burr–Byrd note that the Plantinga–Vegter predicates fail on regions that contain singular points.
2. **Self-crossings and cusps of parametric curves that are not rational** (for example `(sin 3t, cos 5t)`). PTOPO (Katsamaki, Rouillier, Tsigaridas, Zafeirakopoulos; JSC 2023) is certified for rational parametrisations only.
3. **Tangential contact** (curves that touch without crossing, and touching roots) for non-polynomial functions. Deflation methods that certify multiple roots (Mantzaflaris–Mourrain and later work) are for polynomial systems.

### 7.4 What we could not verify

- Desmos's algorithms.
- Whether Strzeboński's complete root isolation for exp–log–arctan functions (JSC 2012) depends on Schanuel's conjecture. A search snippet from a later paper says it does; we did not read the paper.
- Graphest's arithmetic library and its latest release date.
- Any follow-up to Keeter's GPU method (SIGGRAPH 2020), which evaluates intervals on the GPU and simplifies the expression per region. We found none.
- Certified analytic continuation for non-algebraic functions (`log`, non-integer powers), needed for Riemann sheets.

## 8. Research questions

For each, we want the best certified method, its exact guarantee and assumptions, its newest improvement, and whether it can be implemented from the paper without an outside library.

**A. Proved drawing**
1. Is there anything newer or stronger than Tupper's 2001 method for pixel-exact drawing of arbitrary relations? What does Graphest add or leave out?
2. For `y = f(x)` and parametric curves specifically, is there a cheaper proved method than treating them as general relations?
3. Tupper's method needs intervals that track definedness and continuity. Ours carry three such flags. Is that the right set? What do IEEE 1788 decorations add?

**B. Complete finders**
4. Complete isolation of real roots of elementary functions: what is the strongest unconditional result? Which results depend on Schanuel's conjecture?
5. Touching roots and roots of even multiplicity: can anything be proved for non-polynomial functions, or is "located, not proved" the limit?
6. Proved global maximum and minimum of a function over an interval: the best practical method and its stopping rule.
7. Periodic functions over an unbounded range: methods that return families of roots (we know of one for mixed trigonometric polynomials, JSC 2023).

**C. Curves together**
8. All intersections of two curves of different kinds (implicit with implicit, implicit with parametric), non-polynomial, certified complete. Does Burr–Byrd extend beyond transversal crossings or beyond polynomials?
9. The three open areas in 7.3. Any certified method, partial result, or proof that the problem is undecidable in general.

**D. Complex**
10. Certified, complete root finding for analytic and meromorphic functions in a box: the best current algorithm, and the right output for multiple roots (clusters with a count).
11. Functions with branch cuts (`log`, roots, non-integer powers): how to count and isolate zeros rigorously when the function is not meromorphic in the box.
12. Non-holomorphic equations (with conjugate, modulus, Re, Im): certified solving of the real 2-D system.
13. Tighter complex enclosures than rectangles: are polyarc or disc intervals worth it?
14. Certified analytic continuation and sheet tracking for Riemann surfaces of non-algebraic functions.

**E. Arithmetic foundation**
15. Correctly rounded or rigorously bounded `sin`, `cos`, `tan`, `exp`, `log`, inverse and hyperbolic functions in double precision, **implementable from papers** in TypeScript or Rust. Which algorithms have complete written proofs?
16. Arbitrary-precision interval or ball arithmetic built from our own big integers: the best design, and the best algorithms for elementary functions at 30 to 1,000 digits.
17. Range bounding: affine arithmetic, mean-value forms, Taylor models, Chebyshev models. Which gives the best cost for 1 and 2 variables at our expression sizes (a tape of up to 512 operations)?
18. The status of IEEE 1788 and what conforming to 1788.1-2017 requires.

**F. GPU**
19. Interval or otherwise rigorous evaluation on the GPU in WebGL2 (32-bit floats): any work after Keeter 2020? Can a GPU picture ever be proved, or only used to prune work?

**G. Lists and data** (lower priority)
20. How Desmos and GeoGebra define list semantics: lengths that differ, nesting, broadcasting, filters, comprehensions, limits. Any formal description?

**H. Testing**
21. Benchmark sets and hard cases for reliable graphing: known failure galleries for Desmos, GeoGebra and others; datasets such as the 2026 subdivision dataset.

**I. Anything we did not ask.** A method, standard or tool that would change this plan.

## 9. Answer format we would like

1. A short verdict: what in our plan (section 6) you would change, and why.
2. Corrections to section 7, each with a source.
3. Answers to section 8 by question number. For each method: citation with link, year, guarantee, assumptions, function class, how you verified it.
4. A list of what you searched for and did not find.
5. Open questions for us.

## 10. Sources for section 7

- Burr, Byrd. Certified simultaneous isotopic approximation of curves via subdivision. https://arxiv.org/abs/2302.04908
- Burr, Hauenstein, Lee. Certified surface approximations using the interval Krawczyk test. https://arxiv.org/abs/2602.07718
- Burr, Byrd, Lee. Certified algebraic curve projections by path tracking. https://arxiv.org/abs/2502.05357
- Burr, Choi, Galehouse, Yap. Complete subdivision algorithms, II: isotopic meshing of singular algebraic curves. https://www.researchgate.net/publication/221564193_Complete_subdivision_algorithms_II_isotopic_meshing_of_singular_algebraic_curves
- Tupper. Reliable two-dimensional graphing methods for mathematical formulae with two free variables. https://www.dgp.toronto.edu/~mooncake/papers/SIGGRAPH2001_Tupper.pdf
- Graphest. https://github.com/unageek/graphest
- Xu, Yap. Effective subdivision algorithm for isolating zeros of real systems of equations. https://arxiv.org/abs/1905.03505
- Cheng, Wen. Certified numerical real root isolation of zero-dimensional multivariate real nonlinear systems. https://arxiv.org/abs/2211.05266
- Raffalli. Root isolation for analytic functions using cubic Hermite interpolation. https://arxiv.org/abs/2610.02934
- Strzeboński. Real root isolation for exp–log–arctan functions. https://portal.mardi4nfdi.de/wiki/Publication:765861
- Isolating bounded and unbounded real roots of a mixed trigonometric-polynomial. https://arxiv.org/pdf/2301.05847
- Yap, Sagraloff, Sharma. Analytic root clustering: a complete algorithm using soft zero tests. https://link.springer.com/chapter/10.1007/978-3-642-39053-1_51
- Burr, Lee, Leykin. Effective certification of approximate solutions to systems of equations involving analytic functions. https://arxiv.org/abs/1901.10384
- Geréb, Sándor. Polyarc bounded complex interval arithmetic. https://arxiv.org/abs/2402.06430
- Katsamaki, Rouillier, Tsigaridas, Zafeirakopoulos. PTOPO: computing the geometry and the topology of parametric curves. https://arxiv.org/abs/2101.01925
- Mantzaflaris, Mourrain. Deflation and certified isolation of singular zeros of polynomial systems. https://arxiv.org/abs/1101.3140
- A cubic underestimator for deterministic global optimization. https://arxiv.org/abs/2610.33836
- Xu, Lai, Cheng, Yang, Chen. A dataset of nonlinear equations for subdivision. https://arxiv.org/abs/2603.27499
- Cucker, Ergür and coauthors. On the complexity of the Plantinga–Vegter algorithm. https://arxiv.org/abs/2004.06879
- IEEE 1788-2015 status. https://standards.ieee.org/ieee/1788/4431/
- IEEE 1788.1-2017 status. https://standards.ieee.org/ieee/1788.1/6074/
- ECMAScript specification, Math object. https://tc39.es/ecma262/multipage/numbers-and-dates.html
- CORE-MATH. https://core-math.gitlabpages.inria.fr/
- Zimmermann. The CORE-MATH sin is correctly rounded. https://core-math.gitlabpages.inria.fr/sin.pdf
- Lee, Hwang, Lee. Ziv: a language for correctly rounded math libraries. https://arxiv.org/abs/2611.30346
- FLINT pull request 2851, Limb-radix ball arithmetic. https://github.com/flintlib/flint/pull/2851
- Duff, Lee. Certified homotopy tracking using the Krawczyk method. https://arxiv.org/abs/2402.07053
- Guillemot, Lairez. Validated numerics for algebraic path tracking. https://arxiv.org/abs/2401.17973
- Lee. A priori bounds for certified Krawczyk homotopy tracking. https://arxiv.org/abs/2512.01355
- Belyi map verification using certified path tracking. https://arxiv.org/abs/2604.15562
- Keeter. Massively parallel rendering of complex closed-form implicit surfaces. https://www.mattkeeter.com/research/mpr/
