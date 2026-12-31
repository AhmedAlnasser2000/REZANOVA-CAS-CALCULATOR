# Graphing Roadmap

Date: 2026-12-04, updated 2026-12-31. Status: **decided by the user on 2026-12-04.** Built so far, all on the experience track: GRAPH-E0 stages 1 and 2 (the measurements) and GRAPH-MOTION1 (the grapher's waits redefined); E0's rest settled the look on 2026-12-25 ([the look](graphing-look.md); GRAPH-TRUTH1 builds its first group, and its first three steps, points and labels, 3D numbers and controls, and axis numbers, are built; its last three, T4 to T6, start later). The kernel's first part, K1, is being built since 2026-12-09 (in three pull requests; so far its crates and their checks, the exact rationals, exact directed rounding, intervals with decorations, the tape with its evaluator, lists and shortening, the WebAssembly boundary, the comparison with today's evaluator on a corpus of the repository's formulas, exact typed numbers inside operations, exact values on a cell, and the fast paths for both with a first short run of its speed). The exact tier's first part, X1, is built and merged (pull request #120, 2026-12-16; [X1 specification](x1-exact-spec.md)), in three gates: X1a (the prime fields: primes, arithmetic modulo 31-bit and 62-bit primes, transforms, the per-point subresultant chain and its tiles), X1b (one variable over Z: the resultant and the subresultant chain, the certified gcd and square-free split, with the fast algorithms per prime above their measured crossovers) and X1c (two variables over Z: the resultants in y and in x, the subresultant chains with those of the truncations in y, the certified gcd and square-free split of curves). X2's methods were chosen by a benchmark (2026-12-16 to 2026-12-24; §1), with Dsc's hand-over by equal turns; X2 is built on the shared certified-numerics crate and pauses for its parts if needed. This is the order of all Graphing work: the numeric kernel, the exact tier and the experience track.

Companion documents:

- [Outcome ladder and finishing rule](graphing-outcome-ladder.md): the contract for what a result may claim and when a picture is finished.
- [Kernel roadmap](graph-kernel-roadmap.md): the technique behind each kernel part (K1 to K7). This roadmap sets the order; that document keeps the kernel's technical detail.
- [Research record](graphing-exact-tier-research.md): the papers behind this roadmap, what each is used for, and the corrections made along the way.
- [Research handoff](graphing-research-handoff.md): the state of today's TypeScript engine and the first survey (2026-12-02).
- [Motion rules](graphing-motion-rules.md): how a moving value or view reaches the picture and when a picture is finished (GRAPH-MOTION1, 2026-12-09).
- [Expansions after K6](graphing-expansions.md): the new kinds in 3D and 2D, simulations, geometry and data plots, and their order (2026-12-31).
- [The look](graphing-look.md): how the graph, its answer states and its frame look in 2D and 3D, and the order of that work (GRAPH-E0, 2026-12-25).

## 1. Decisions

All by the user. Earlier Graphing decisions (2026-12-02) are in `AGENTS.md` (Native core) and `.memory/decisions.md`.

| Date | Decision |
| --- | --- |
| 2026-12-04 | **The grapher never stops by hand.** No Stop button and no work limit. It stops only when nothing is left to graph. A faster machine finishes sooner. Work on a view the user has left gives way to the new view. Memory remains a limit (see the ladder). |
| 2026-12-04 | Kernel parts K1 to K5 are built and checked in tests only. **The app switches to the Rust kernel at K6, directly after K5.** The exact parts X4 to X7 are added to the running app afterwards. |
| 2026-12-04 | **Graphing gets its own exact (algebraic) infrastructure in Rust.** No mathematics is shared with another workspace; only `rezanova-bigint` and, later, `rezanova-input`. |
| 2026-12-04 | Graphing gets its own outcome ladder, not Equation's. |
| 2026-12-04 | **K2:** every one-variable function is correctly rounded downward and upward. The two-variable functions (`pow` with a real exponent, `atan2`) return proved enclosures. |
| 2026-12-04 | **Any precision, in two steps:** for polynomial work before the switch (X3a); for the elementary functions after it (X3b). |
| 2026-12-04 | **Finishing:** an undecided pixel is refined to 1/16 of a device pixel, then marked undecided. Zooming restarts the work. |
| 2026-12-04 | **Coordinates** are independent of pixel size: exact where the input is in an exact class, otherwise every shown digit proved, more on request. |
| 2026-12-04 | **Sliders:** the curve is drawn at once each frame; proved labels catch up when the movement pauses. **Still pictures:** the curve is drawn at once and then confirmed; a label appears only once proved. No estimate is ever part of a finished picture. |
| 2026-12-04 | **X5:** the three published routes for the special lines of a curve sit behind one interface and are compared on our own curves. |
| 2026-12-04 | **X7:** rational parametric curves get their own exact method. Points reached only by non-real parameter values are not drawn. |
| 2026-12-04 | **Experience track:** an investigation gate runs beside K1. Parts that are pure UI are built before the switch; parts that depend on the kernel wait for it. |
| 2026-12-04 | **`rezanova-bigint`:** the Equation session extends it in two gates; the Graphing session reviews the interface (§5). |
| 2026-12-08 | **The grapher's drawing waits are redefined (GRAPH-MOTION1):** nothing waits on a timer before it is drawn. A live lane carries moving sliders and the moving view; sliders are continuous; Play runs on a frame clock; the finished picture comes when its work is done. The bar is Equation.io measured in the same run. Rules: [motion rules](graphing-motion-rules.md). |
| 2026-12-08 | **Graphing's complex arithmetic is rebuilt once, in Rust at K4,** from the literature; nothing is ported, and the old module borrowed from Equation's engine folder is left untouched until the app switches (§5). |
| 2026-12-08 | **The sampling worker stays** until the switch; a sampled curve is shown one frame later than a GPU-drawn graph. The kernel must be able to answer a moving picture inside the frame (K1, G6). |
| 2026-12-09 | **Waits and limits are different things.** Only the waits went in GRAPH-MOTION1; the TypeScript engine's work limits stay until K6 retires them (§2.1). |
| 2026-12-09 | **K1's code comes first after GRAPH-MOTION1;** E0's remaining stages (the look, the state mock-ups, the report) follow it. E0's stage 3, the experiments, is dropped: GRAPH-MOTION1 answered its questions. |
| 2026-12-16 | **X2, decided with the user:** the kernel first (Rust and WebAssembly exports, nothing visible; labels come with the kernel's wiring). Its methods are chosen by reading, then a benchmark, then the user's decision. X2 includes a real algebraic-number type: a square-free polynomial with an isolating interval, which can be compared, refined, and asked the sign of another polynomial at the root. Exact NewDsc and ANewDsc are both benchmarked; the root-radius filter is benchmarked only, and adopting its setting comes back to the user. |
| 2026-12-24 | **X2's methods, from the benchmark** (results in the X2 dossier, `.memory/sessions/2026-12/2026-12-24/2026-12-24__graph-x2/`): real roots by Descartes' method (Dsc) first, because on typed input it is 10 to 100 times faster; when its work passes a limit set from the polynomial's size, the root-radius filter with the authors' setting δ = 1/d², feeding ANewDsc, finishes the job. δ changes only speed, never an answer. The limit is designed, measured and brought to the user. The sign of a polynomial at a root is found by the cascade alone (a quick ball filter, one prime, the exact gcd, refinement); Sturm–Habicht stays as the tests' referee. This revises the 2026-12-16 choice of both methods in the product, because the cascade was faster at every size measured. |
| 2026-12-24 | **Any-precision polynomial work moves from X3a into X2 and comes from the shared certified-numerics crate** (the owner's exception of 2026-12-23, `AGENTS.md`, Sharing): exact dyadic numbers, the fixed-point polynomial steps with proved error bounds (shifts and evaluations) and balls are built by the numerics session. X2 asks for them in writing and pauses for them if needed. X3a keeps the certified complex roots. With that exception Graphing shares `rezanova-bigint` and the numerics crate; the 2026-12-04 row on shared mathematics predates it. |
| 2026-12-24 | **Dsc's hand-over is by equal turns** ("Take turns after the limit"; results in the X2 dossier, `x2-handover-results.md`). Dsc runs alone until its work reaches the least work the root-radius filter can ever take, which depends on the degree only. Past that point Dsc and the filter take equal turns, each keeping its progress, and the first to finish gives the answer. Work is counted by a deterministic meter from operand sizes, never by a clock, so every engine and browser gives the same answer. The total is never more than twice the faster method's, the best any strategy can guarantee (Kao, Ma, Sipser, Yin 1998, citing Azar, Broder, Manasse 1993). Every typed input measured finishes in Dsc before the turns start. The alternative, stopping Dsc at that point, was 15 to 20 times slower where Dsc would have finished just after it. |
| 2026-12-24 | **K2 stays Graphing's own** ("K2 stays Graphing's own"). Its double-word and triple-word arithmetic and its correctly rounded elementary functions work at fixed double precision for drawing; the shared certified-numerics crate covers any precision (X2, X3a, X3b). |
| 2026-12-24 | **The turns go by the step rule** that the numerics plan proposed (`docs/architecture/numerics/numerics-roadmap.md` §3; "Accept, cover counts first"). At each step, the method whose total work would be smaller after its next step runs. The faster method's total stays within its own full cost until it finishes, so the slower one never passes it, and the total stays within twice the faster method's. No step is cut in half, because the numerics crate charges each step's cost before it runs. The filter's first step is its whole cheapest cover (its δ = 1/d² Graeffe steps at 64 bits), so Dsc runs alone until its total would pass that, as decided. |
| 2026-12-25 | **The look is settled** ([the look](graphing-look.md)), from a mock sheet: proof is quiet; an undecided place gets four corner brackets; labels show six digits and more on a click; one slim bar; three backgrounds, a plain or glowing line and eight colours; a medium grid with a setting for Light, Medium and Strong; satin 3D surfaces. **3D is part of E0** (owner, 2026-12-24). |
| 2026-12-25 | **What is untrue or broken comes first** in the interface work, before the new look ([the look](graphing-look.md) §6). |
| 2026-12-31 | **Graphing is expanded after K6, in 3D and in 2D** ([expansions](graphing-expansions.md)): a shared base of rows that use each other, then 3D (all kinds, an endless world, light), simulation, the rest of 2D, draggable geometry, and data plots last. Live sensors come later; bar and pie charts are left out. Simulations get Graphing's own numerical solver in Rust. The exact steps X4 to X6b come after the 3D part. |

## 2. The three tracks

### 2.1 Kernel (K)

Graphing's numeric kernel in Rust: crates `rezanova-graph` and `rezanova-graph-wasm`. Techniques are in the [kernel roadmap](graph-kernel-roadmap.md) §3.

| Part | Contents | What this roadmap adds to the kernel roadmap |
| --- | --- | --- |
| **K1** core | crates; tape contract with exact literals; Graphing's own rationals; exact directed rounding; decorations; the batch evaluator; exact typed numbers inside operations and exact values on a cell; the WebAssembly boundary | The evaluator is written once for any interval type, so one tape runs on double intervals and on any-precision intervals. Lists are designed into the tape. Tapes are shortened per cell where a `min`, `max`, `abs` or piecewise condition is decided on that cell. |
| **K2** functions | double-word and triple-word arithmetic; elementary functions | Correct rounding for one-variable functions; proved enclosures for `pow` and `atan2`. Graphing's own code at fixed double precision (owner, 2026-12-24); any precision comes from the shared certified-numerics crate. |
| **K3** forms | dual intervals, mean-value and affine forms | — |
| **K4** complex | complex rectangles; certification | A proved pole-free disc first; then root counts by Pellet-type tests and certified discs. Poles are found as zeros of the reciprocal. The argument principle is not the proof. |
| **K5** finders | the complete isolator; Krawczyk and Newton certification | Results carry ladder states, including "exactly k roots here". The exact tier is called when the input is in an exact class. Roots are never merged by a tolerance. |
| **K6** app switch | samplers in Rust; Graphing's workers call the kernel | The finishing rule replaces work counts. The memory ceiling is a ladder state. |
| **K7** input | compile from `rezanova-input`; lists, points, ranges | — |

**Limits of the TypeScript engine that K6 retires** (recorded 2026-12-09; the user's rule is no work limit, and until the kernel's finishing rule and memory state exist a limit is the only thing that ends a hard search): sampling stops an item after 250 ms (preview), 1,000 ms (settled) or 1,500 ms (polish), after 160,000 samples or 100,000 vertices (`sampling/adaptive-policy.ts`); the marker search stops after 300 ms plus 150 ms per item, at most 1.5 s (`ptx/usePtxPointsOfInterest.ts`); the analysis panel after 600 ms (`useGraphAnalysis.ts`). Since GRAPH-MOTION1 M3 the page says so when the marker search or the analysis stops at its limit. K6's checklist names each of these as removed.

### 2.2 Exact tier (X)

Graphing's own Rust code on `rezanova-bigint` and, from X2, the shared certified-numerics crate (§1, 2026-12-24). Each part names what the user gains.

| Part | What it gives the user | Built from (research record) | Needs |
| --- | --- | --- | --- |
| **X1** base | Nothing visible. Polynomials in one and two variables over the integers: exact gcd, resultants and subresultants, square-free splitting, by computing modulo word-size primes and recombining | 6 §5; 11 §2 | big integers, with the early-stopping gcd (§5) |
| **X2** one variable | Every real root of a polynomial, proved, with its multiplicity and digits on request. So: exact roots, extrema, inflections and intersections of polynomial and rational `y = f(x)`. Methods (benchmark, 2026-12-24): Dsc first; past the filter's least possible work, Dsc and the root-radius filter (δ = 1/d², feeding ANewDsc) take turns by the step rule on a deterministic work count (at most twice the faster method), and the first to finish answers; refinement; the sign of a polynomial at a root by the cascade; a real algebraic-number type | 1, 2, 3 | X1; the shared certified-numerics crate (exact dyadic numbers, fixed-point polynomial steps, balls) |
| **X3a** certified complex roots | Certified complex roots of a polynomial whose coefficients are known only approximately: all roots (Aberth-type iteration with certified discs) and roots in a box (subdivision with Pellet tests). Intervals at any precision for polynomial work moved to X2, from the shared certified-numerics crate (2026-12-24) | 6 App. A; B; 16; G5, G6 | X1, K1, X2; complex balls from the shared certified-numerics crate |
| **X4** two curves | Every real intersection of two polynomial curves, tangencies included | 4, 6 | X1, X2, X3a |
| **X5** one curve | Every special point of a polynomial curve (crossing, cusp, isolated point, turning point, vertical asymptote) and the number of branches there. Three routes for the special lines, compared: paper 6's, paper 11's, CurveTopology's | 6, 11, G1, G8 | X4 |
| **X7** parametric | Exact cusps, self-crossings, turning points and poles of rational parametric curves, and of polar curves rational in sin θ and cos θ | G3 | X4 |
| **X3b** any precision, functions | Any-precision enclosures of the elementary functions: deep zoom on sin, exp and log curves, and proved digits beyond 16 | G12, G11 | X3a, K2 |
| **X6a** exp, log, arctan | Complete roots, with multiplicity, of one-variable functions built from exp, log, arctan and algebra | C, D | X2, X3b |
| **X6b** x, sin x, cos x | Complete roots of polynomials in x, sin x and cos x, including infinitely many roots as periodic families | 13 | X6a; factoring of two-variable polynomials |

Corrections to three earlier inferences of ours are carried into the parts (research record §6): turning points in both directions are events for the drawing (X5); a proved label under a slider also changes at a zero of a leading coefficient and at the viewport edge; an implicit equation of a parametric curve is not used as its graph (X7).

### 2.3 Experience (E)

Slider animation, the look of the graph, syntax, lists in the interface, and 3D. It is UI work in TypeScript and follows the theme token contract.

| Part | Contents |
| --- | --- |
| **E0** investigation | Why slider animation feels static; what Desmos, GeoGebra, Equation.io and Graphest do; what the look needs; mock-ups for how visibly the ladder's states show. It splits the later parts into "pure UI" and "needs the kernel". |
| **GRAPH-MOTION1** the waits redefined | Built (2026-12-09), pure UI. The live lane for sliders, Play and the view; continuous sliders with an optional step; Play on a frame clock with four modes and five speeds; the finished picture, the markers and the analysis without fixed waits; pan and zoom on the lane. Rules and results: [motion rules](graphing-motion-rules.md). |
| E0, the rest | Done (2026-12-25), 3D included: the look, the mock-ups of the ladder's states and the report. The decisions and the order of the work are in [the look](graphing-look.md). Stage 3, the experiments, is dropped. |
| later parts, kernel-bound (at K6) | The moving picture of a sampled curve inside the frame (K1's frame interface makes it possible; K6 decides which pictures are computed where). Markers that travel with the curve while a slider moves (K5). Heavy and implicit curves at the full rate (K1 to K3, K5). |
| later part: zooming without an end | Its own step in Rust (owner, 2026-12-25). Zooming in ends today where the computer's ordinary numbers have nothing in between (about 16 digits). Going on needs the view's position kept in as many digits as the zoom asks for, and curves computed around it with that precision: X3a for polynomials, X3b for sin, exp and log, after K6. The axis numbers are ready for it, because their lines are counted in whole numbers. |
| later parts, pure UI | Ordered in [the look](graphing-look.md) §6: first what is untrue or broken, then the look and the handling. The slider candidates below are recorded, not ordered. |

#### Candidates recorded for the slider and its parameter (user, 2026-12-09)

Recorded, not ordered and not started. The user decides when to start them after GRAPH-MOTION1 is finished; his present thinking is after the switch to Rust. The aim: the experience stays as simple as Desmos, and power users, engineers and researchers get deeper analysis of a parameter without a crowded interface.

**The slider row** (owner, 2026-12-25: built with the new rows, [the look](graphing-look.md) §6, item 18; the analysis below still waits). Compact as in Desmos: the range and the step open on demand (in Desmos, by clicking the track's end labels), and one "Advanced" header with a dropdown arrow holds everything else, closed by default. Candidates for it: the sweep time typed in seconds; steps as a count; a decreasing direction; a hold at each end; Play between two marks inside the range; limits, step and value typed as mathematics (a step of π/6, a limit that depends on another slider), which needs the shared input layer.

**Analysis of a parameter.** The answers are shown on what is already on screen: the track, the graph, and at most one small optional plot.

| Candidate | What the user sees | Machinery | Needs |
| --- | --- | --- | --- |
| Critical values on the track | Ticks where the graph changes kind (for `y = x² + ax + 1`, at a = −2 and 2); the knob snaps to them | The discriminant variety and real root classification for polynomial inputs; for others the finders on F = 0, ∂F/∂x = 0 | Exact tier; K5 |
| Regimes on the track | The track coloured between the ticks; "3 real roots for −2 < a < 2" | The same computation: the count is constant between critical values | Exact tier; K5 |
| Plot against the parameter | A small second plot of the roots, or of any measured feature, against a | The implicit curve F(x, a) = 0 in the (a, x) plane, drawn by the implicit plotter | K6 |
| Tolerance band | a = 2 ± 0.05 draws the band that holds every curve in that range | The parameter evaluated as an interval; thick sets | K1–K3 |
| Solve for the parameter | "Pass through this point", "tangent to this line": every such value in range, each proved | The finders on the one-parameter equation; set inversion by intervals (SIVIA) for two or more parameters | K5 |
| The family and its envelope | Faint curves for several values, and the curve they all touch | The discriminant of F in a (resultant of F and ∂F/∂a) | Exact tier |
| Locus of a feature | The path of a vertex, a root or an intersection as a varies | Elimination, or certified following of the feature (paper 12 among the leads of §6) | Exact tier; K5 |
| Two-parameter map | For two sliders, a pad in (a, b) coloured by regime; dragging in it moves both | The discriminant variety drawn by the implicit plotter; a SIVIA paving otherwise | Exact tier; K6 |
| Guaranteed fit to data | Every (a, b) consistent with measurements ± error, beside the usual best fit | Bounded-error estimation by set inversion | K5 |
| Travelling markers | Roots, intersections and turning points that move with the curve during a drag or Play | Certified following of each feature | K5, K6 |

Sources found by search on 2026-12-09 and not yet read in full (they are read before any of this is specified): Lazard and Rouillier, "Solving parametric polynomial systems" (2004/2007); Le and Safey El Din (arXiv 2011.14136); Gaillard and Safey El Din (arXiv 2402.07782); Liang and Jeffrey on complete root classification; Jaulin and Walter, "Set inversion via interval analysis" (1993); Kieffer, Braems, Walter and Jaulin on subpavings; Desrochers and Jaulin, "Thick set inversion" (2017). Known cost: a discriminant variety is exponential in general, so beyond one or two parameters of modest degree the certified numeric route answers, with honest ladder states.

## 3. Order

Each step needs the steps it names. This is an order of prerequisites, not a schedule.

| Step | Built | Needs |
| --- | --- | --- |
| 0 | This records gate (GRAPH-ROADMAP1) | — |
| 1 | K1, X1 and E0. Order (user decisions, 2026-12-04 and 2026-12-09): E0's stages 1 and 2 and GRAPH-MOTION1 (built), then K1's code, then X1; E0's rest (the look, the mock-ups, the report; done 2026-12-25) after K1's code. K1's specification: [k1-core-spec.md](k1-core-spec.md) | big-integer gate 1, W0A-9 BIGINT4 (§5; built) |
| 2 | K2; X2 | step 1; for X2, the parts of the shared certified-numerics crate it needs (X2 pauses for them if needed) |
| 3 | K3; X3a | step 2; big-integer gate 2 if the measurement asks for it |
| 4 | K4 | K1–K3, X3a |
| 5 | K5 | K1–K4, X2, X3a |
| 6 | **K6: the app switches to Rust**, with the experience parts that need the kernel | K1–K5; the WebAssembly loader decision (W0C-1) |
| 7 | [Expansions](graphing-expansions.md) A and B: the shared base, then 3D (owner, 2026-12-31) | K6; K7 for the way rows are typed |
| 8 | X4 → X5 → X7 → X3b → X6a → X6b | step 7 (the owner's order); each the one before |
| 9 | Expansions C to F: simulation → the rest of 2D → draggable geometry → data plots | step 7; each the one before. Whether C waits for step 8 or runs beside it is open |
| when ready | K7 | the shared input layer (W0A/W0B, contract v2) |

## 4. Evidence

- Each kernel part brings the evidence of the kernel roadmap §4.
- Each exact part is checked against an exact referee. Plain numerics are never the referee: a double-precision method gave 21 wrong answers with no warning in one of the papers read (research record §2).
- At K5 and K6, a corpus of everyday graphs (the examples gallery and typical inputs) is run and the share of pixels and labels in each ladder state is reported. The user sets the bar.
- Each part is its own milestone and pull request, with a results report before commit, as the kernel roadmap §1.8 describes.

## 5. What other sessions provide

| Need | Provider | State |
| --- | --- | --- |
| **Big-integer gate 1, W0A-9 BIGINT4:** `shr_round`, `to_f64_scaled` with `to_f64_round`, `ext_gcd_until` | Equation session builds; Graphing reviews the interface | decided 2026-12-04 (`.memory/decisions.md`, "The `rezanova-bigint` extension for Graphing"); built and merged on 2026-12-04, with Graphing's review requests folded in |
| **Big-integer gate 2:** an opaque fixed-capacity magnitude type and an exact rounded product | Equation session, only if Graphing's measurement asks for it | Graphing measures before X3a; the user sets the bar. Probably not needed: BIGINT8 (#167) built `Fixed`, numbers of 1 to 25 words without the heap, for the numerics crate, and X3a's arithmetic comes from that crate (N7). Confirmed at X3a. |
| The WebAssembly loader (shared or per workspace) | W0C-1, Equation session | open |
| The shared input layer | the input sessions | W0B-1, after the strip-and-theme pause |
| The theme foundation (semantic tokens) that the experience track's look work reads | G2 THEME1, Equation session | after BIGINT4 there |
| **The shared certified-numerics crate:** exact dyadic numbers, the fixed-point polynomial steps with proved error bounds and balls for X2; complex balls for X3a | the numerics session builds and owns it (`AGENTS.md`, Sharing) | In the crate's plan (`docs/architecture/numerics/numerics-roadmap.md`, #163): X2's exact dyadic numbers in N1, balls in N2, Graeffe steps and interval values in N3, fixed-point steps and the work cost's version 1 in N4 ("X2 can start"), the meter in N0; complex balls in N7. Graphing reviews each part's interface before N1–N4 and N7 land. The benchmark's 18 polynomials and the prototype's times went to the numerics session through the owner on 2026-12-24 (X2 dossier, `x2-numerics-inputs-and-times.md`). |
| **`rezanova-primes`** (shared number theory, owner's exception of 2026-12-24): Graphing needs nothing new from it. Its word primes (`exact/primes.rs`: the prime test, Fourier primes, primitive roots) may move to it after its P1 and P7 gates, when the Graphing session chooses | the primes session builds and owns it (`AGENTS.md`, Sharing); Graphing reviews every interface | no request; the move is Graphing's choice. P0 and P1 are merged (#165); primitive roots wait for P7 |
| Graphing's own complex code before W0C-2 retires Equation's TypeScript engine | K4 | step 4 |
| **A safeguard for the meantime:** W0C-2 does not delete `src/lib/symbolic-engine/equation/numeric/complex-sampling/` or `src/lib/numeric/complex.ts` while the app's Graphing still runs on them (five Graphing files import the first). Graphing does not move, improve or copy them (user, 2026-12-08). | Equation session; told by a note from the Graphing session | to be confirmed by the Equation session when W0C-2 is planned |

Not requested from `rezanova-bigint`: word-size prime fields and polynomial types; those are Graphing's own code. Any-precision floats, balls and elementary functions come from the shared certified-numerics crate (row above); new number theory comes from `rezanova-primes` (row above). (The line written on 2026-12-04 named any-precision floats and intervals as Graphing's own; both shared crates postdate it.)

## 6. What is not built, and why

| Not built | Why |
| --- | --- |
| A Sturm solver as the root method | Expected cost Õ(d²τ) against Õ(d² + dτ) for the Descartes method; "rarely used" in practice (3 p. 22). Sturm–Habicht sequences keep their narrow uses inside the curve methods. |
| Lattice-based factoring (paper 14) | Its own algorithm falls back to Zassenhaus at ten or fewer modular factors; the curve methods need only square-free splitting and gcds. |
| The tropical method (paper 10) | Smooth curves only; "none of the hypotheses … is certified" (p. 23). |
| The argument principle as the proof for complex roots | It "may fail when roots lie on the box boundary" (B). |
| Merging roots by a tolerance | A threshold test has no stated guarantee (16 p. 2). Certified discs give a proved count instead. |
| Work-count budgets and a Stop button | The user's rule of 2026-12-04. |
| An "estimated" result in a finished picture | The user's rule of 2026-12-04 (ladder §4). |
| Arb, FLINT, MPFR | Own code only. Arb and FLINT would need the user's explicit permission. |
| A truncated product in the shared crate | Its result would differ between 32-bit and 64-bit digits. |

**Leads, to test once the base exists:**

| Lead | Possible use |
| --- | --- |
| The rational univariate representation, in its 2016 form (G8) | Already one of X5's three routes; also the solver inside the parametric method. |
| Massri's projection (E) | Sparse curves of high degree. Theory only today; "nobody implemented it" is not a reason to leave it out. |
| Paper 10's coefficient test | A proof that a curve has the shape of its tropical limit. |
| Paper 7 | Curves that are themselves a resultant or discriminant. |
| Paper 9 | Grouping close singular points into natural clusters. |
| Paper 12 | Certified tracking of smooth arcs. |
| Paper 15 | The Bernstein sign test for polynomial cells. |
| Paper 17 | Roots of polynomials of very high degree. |
| A gcd-based variant of paper 13 | Would avoid factoring two-variable polynomials in X6b. Unproved; our own idea. |

## 7. Open

1. **Settled (2026-12-25):** how visibly the ladder's states show. Quietly: [the look](graphing-look.md) §2.
2. The bar for the everyday corpus (§4) and for the big-integer gate 2 measurement.
3. **Settled (2026-12-15, X1 specification §4):** X1 needs no rule for rebuilding fractions (the question was Monagan 2004's stop at the largest quotient). It works over Z with primitive polynomials and proven bounds, so every recombination is of integers, by Chinese remaindering. The question returns only if a later part rebuilds fractions; the rule would then be its own function in the shared crate (decided 2026-12-04). **Returned in X1b (2026-12-15):** the gcd and the square-free split rebuild the monic factors' fractions as a second candidate (the plan's measurement 2), by the balanced rule through `rezanova-bigint`'s `ext_gcd_until` as its documentation gives it; the answer is proved separately, so the rule decides speed only, and no largest-quotient rule is needed.
4. The WebAssembly loader (W0C-1).
5. The kernel roadmap's own open choices (§6 there).
6. When the parameter analysis of §2.3 starts, and which of it. The compact slider row is settled: with the new rows (2026-12-25).
7. The open points of the expansions ([expansions](graphing-expansions.md) §6).
