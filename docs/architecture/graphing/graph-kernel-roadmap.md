# Graphing Kernel in Rust — Roadmap

Date: 2026-12-04. Status: **proposed roadmap; nothing built.** It sets out the build order and the advanced technique behind each part of Graphing's numeric kernel in Rust. Open choices are listed in §6.

**Amended on 2026-12-04 by GRAPH-ROADMAP1** (user decisions of that day). The order of all Graphing work, across the kernel, the exact tier and the experience track, is now in the [Graphing roadmap](graphing-roadmap.md); the states a result may claim and the finishing rule are in the [outcome ladder](graphing-outcome-ladder.md); the reading behind the changes is in the [research record](graphing-exact-tier-research.md). This document remains the technique reference for the kernel parts K1 to K7. Amended here: the ladder (§1), the elementary functions' target (§3.4), complex certification (§3.6), the finders (§3.7), budgets (§3.8), the build table (§5) and determinism (§7).

Corrected the same day after a full re-read of `AGENTS.md`, `.memory/PROTOCOL.md` and `docs/workflow/commit-first-gates.md`: the first version had skipped them (the session dossier records the fault). The corrections: the build order (§5), parity on the outcome ladder (§1), own rationals for the oracle, no ported heuristics, determinism and depth bounds (§7), how each part is run (§1), and the dependencies on other sessions' work (§5).

Sources:
- the user's Graphing decisions of 2026-12-02 (`AGENTS.md`, Native core; `.memory/decisions.md`);
- the user's decisions of 2026-12-04 (the six kernel recommendations), and the standing rule of advanced methods only: no heuristics without approval (`AGENTS.md`, 2026-11-16) and research-grade machinery (2026-12-02), restated on 2026-12-04;
- the [Graphing research handoff](graphing-research-handoff.md), whose literature survey (§7) was checked on 2026-12-02;
- a live literature search on 2026-12-04 (§8).

## 1. Decisions

1. **The crates.**
   - `rezanova-graph` is a pure library: `#![forbid(unsafe_code)]`, no outside crates, and the standard library linked for five float operations only (square root, floor, ceiling, truncation, round-to-even; user decision, 2026-12-05, [K1 specification](k1-core-spec.md) G1). It depends only on `rezanova-bigint`, `rezanova-input` and pure-data contracts.
   - `rezanova-graph-wasm` is the thin boundary with raw exports, following `rezanova-input-wasm` and `rezanova-integration-wasm`. It joins the policy's list of crates allowed `unsafe`.
   - Both are built natively and as plain and SIMD WebAssembly, on the pinned toolchain.
2. **Only advanced methods** (standing rule: `AGENTS.md`'s no-heuristics rule, 2026-11-16, and the research-grade direction, 2026-12-02; restated 2026-12-04). Each layer uses the most rigorous technique available (§3). Anything cheaper appears only as a proved fallback for edge ranges, or as the parity referee.
3. **Nothing new for the kernel in TypeScript.** The TypeScript engine stays as the parity referee in tests. The scene, renderers, GPU path and UI stay in TypeScript.
4. **Input, for now.**
   - **Today:** TypeScript keeps compiling Compute Engine's MathJSON into the evaluation tape and hands it to Rust as a versioned data contract (`rezanova-graph/tape`, version 1).
   - **Why not straight from the bound problem:** the input infrastructure is still being built (W0A/W0B, the input language spec §16), so Rust takes Graphing's input from `rezanova-input` only in K7.
5. **Typed refusal.** A tape the kernel cannot yet evaluate exactly is refused with a reason, and that curve stays on the TypeScript path. There is no interim approximation.
6. **Parity: the same mathematics, never worse on the outcome ladder** (the Native core rule in `AGENTS.md`). The ladder is Graphing's own: the [outcome ladder](graphing-outcome-ladder.md) (user decision, 2026-12-04).
   - For every cell or sample, the kernel's decision (excluded, contains a root, undecided) is never worse than TypeScript's.
   - Every enclosure contains the true value, checked against an exact oracle (§4); its width is reported against TypeScript's.
   - For the basic operations it is never wider, because each endpoint is the tightest binary64 value. Identical output is not the bar, because the kernel's rounding is tighter by design.
7. **Batched boundary.** One call evaluates a tape over a whole batch of boxes (a viewport grid or a sample list), so the cost of crossing into WebAssembly is paid once per batch.
8. **Milestones and how they run.**
   - `GRAPH-KERNEL1` has parts K1 to K7 (§5). Each part is its own milestone and pull request, as INPUT1's parts were, with internal gates labelled `backend` or `ui` and evidence recorded before commit. It has one commit per part, unless the user asks for one per gate.
   - Route `CRITICAL` (architecture and high-risk correctness): each part needs the user's explicit go, root only.
   - Before each commit, a results report states the gains over TypeScript (tighter enclosures, cases TypeScript leaves undecided that the kernel decides, speed, memory) and waits for the user's OK.
   - A manual verification checklist is written for each finished part before the next starts (`.memory/PROTOCOL.md`).
   - Playwright evidence comes whenever visible output changes.
9. **No heuristics are ported** (`AGENTS.md`, user decision 2026-11-16). This covers the 400-point sampled finders, the seed-grid complex Newton imported from Equation, and the assumed 3-ulp bound. Each is replaced by a complete method or reports "undecided". Where no complete method is known, the recent literature is searched first and the findings go to the user for a decision.

## 2. Today's TypeScript kernel (what moves)

| Part | Lines | Contents |
| --- | --- | --- |
| `src/lib/graphing/evaluator/` | 1,631 | tape compiler (postfix, at most 512 instructions, 34 operators), intervals, elementary functions, complex intervals, double-double, derivatives (dual numbers), affine forms |
| `src/lib/graphing/ptx/` | 2,134 | the complete isolator, Krawczyk proofs, Plantinga–Vegter, features |
| `src/lib/graphing/sampling/` | 5,592 | samplers and the adaptive policy |
| `src/lib/graphing/analysis/` | 1,207 | roots, intersections, extrema |

Weak points the kernel replaces:
- **Outward rounding:** TypeScript steps one ulp outward per operation, which is wider than necessary.
- **Library functions** (`Math.sin`, `Math.exp`, …) are widened by an *assumed* 3 ulps. ECMAScript gives no accuracy bound for them.
- **Decimal literals** such as 0.1 enter as the nearest double, which is not an enclosure of the true value.
- **Finders** sample 400 points, so their lists can be incomplete.
- **Clock budgets** decide how much work is done.

## 3. The technique behind each layer

### 3.1 Arithmetic: exact emulation of directed rounding

WebAssembly offers only round-to-nearest. The kernel recovers the **exact** round-down and round-up results, equal to what hardware with directed rounding modes would give, so every endpoint is the tightest binary64 bound.

Corrected on 2026-12-10, with K1's gate G3 (`k1-core-spec.md` G3 has the details, the reading and the measurement):
- **The rule:** take the platform's result `c`, a double nearest to the exact result, and learn the exact sign of (exact result − `c`). The bounds are `c` itself, or `c` and its neighbour on that side. This holds at overflow, at underflow and on subnormals.
- **Addition and subtraction:** the sign of the sum's error from Fast2Sum, after ordering the operands by magnitude (it cannot overflow unless the sum does; TwoSum can).
- **Multiplication, division and square root:** an exact comparison of whole numbers (the 106-bit product of two significands against the result's significand). No floating-point splitting and no fused multiply-add: WebAssembly has no scalar fused multiply-add, the relaxed SIMD `madd` is not guaranteed fused, and Dekker's product is exact only under conditions on the operands and measured no faster.
- **`pred` and `succ`:** exact neighbours from the significand and the exponent.
- **No separate path at the edges of the range:** the comparison is exact for every input.
- **What the first version said, and why it changed.** It planned TwoSum, Dekker's TwoProduct with Veltkamp splitting, and "the proved predecessor and successor bounds of Rump and Zimmermann (2007)" for the edge ranges, and cited Rump, Ogita, Morikura and Oishi (2016) for exact directed results. Read in full, neither paper gives exact directed results in round to nearest: both give the enclosure from the double below `c` to the double above it, two places wide, and say nothing better follows from `c` alone. The rule above is Kashiwagi's (2014; his kv library, and RoundingEmulator.jl in Julia); the whole-number comparison for × ÷ √ in place of his scaled Dekker products is the kernel's own.
- **References:** Kashiwagi, *Emulation of directed rounding using round-to-nearest only* (2014, in Japanese); Boldo, Graillat and Muller, *On the robustness of the 2Sum and Fast2Sum algorithms* (2017); Boldo, Jeannerod, Melquiond and Muller, *Floating-point arithmetic*, Acta Numerica (2023); Boldo, *Kahan's algorithm for a correct discriminant computation at last formally proven* (2009), for the conditions of Dekker's product; Rump and Zimmermann, *Interval operations in rounding to nearest* (2007), and Rump, Ogita, Morikura and Oishi, *Interval arithmetic with fixed rounding mode* (2016), for what round to nearest alone can give.

### 3.2 Exact inputs

- **Literals are rational.** The tape carries decimal literals exactly, as their decimal text, and the kernel encloses each in `[RD(v), RU(v)]`.
- **Parameters.** Slider values are exact binary64 values and enter as point intervals.

### 3.3 Decorations

- **The standard:** IEEE 1788 decorations (`com`, `dac`, `def`, `trv`, `ill`) are carried through every operation, including partial domains (`√` of a negative part, `ln` near 0, poles of `tan`).
- **Mapping:** they replace TypeScript's "defined / continuous / smooth" flags, with a stated mapping.
- **Status of the standards:** IEEE 1788-2015 has been inactive-reserved since 2026-03-26; IEEE 1788.1-2017 is active (research handoff §7).

### 3.4 Elementary functions: correctly rounded in both directions

- **The target (user decision, 2026-12-04):** each one-variable function returns the correctly rounded **round-down and round-up** values, so its enclosure is the tightest possible, with no assumed ulps. Covered: `exp`, `ln`, `log`, `sin`, `cos`, `tan`, `sec`, `csc`, `cot`, the inverse trigonometric functions, `sinh`, `cosh`, `tanh` and the inverse hyperbolic functions.
  - **Why this is reachable:** the hardest-to-round cases are known over the full range for every one-variable binary64 function (CORE-MATH's worst-case page, read 2026-12-04; research record §6), so the accurate phase needs a bounded precision. The bounds rest on CORE-MATH's published searches, which we cannot re-run.
  - **Two-variable functions** (`pow` with a real exponent, `atan2`): no such bound is known, so they return **proved enclosures** with a written error bound, not correct rounding.
  - **Beyond 16 digits:** the any-precision functions (X3b in the Graphing roadmap) are a second production rung, not only a test oracle.
- **Algorithms:** CORE-MATH's published design.
  - A fast phase with a rigorous error bound, then an accurate phase in double-word or triple-word arithmetic when the fast result cannot be rounded safely.
  - Argument reduction: Cody–Waite for moderate arguments, Payne–Hanek for huge ones.
  - RLibm-MultiRound's rounding-invariant techniques are the reference for producing several rounding directions from one approximation.
- **Evidence:** every function ships with its written error analysis and with hard-to-round test cases. It is also compared against Graphing's own exact oracle: rational Taylor series with rigorous remainder bounds, built on Graphing's own rationals over `rezanova-bigint`. No shared math is used (`AGENTS.md`), and there is no shared exact-algebra layer (user decision, 2026-12-03).
- **References:** the CORE-MATH project and its correctness notes (`sinh` is proved with CoqInterval and Rocq); *Correctly Rounded Evaluation of a Function: Why, How, and at What Cost?* (ACM Computing Surveys, 2025); RLibm-MultiRound (PLDI 2025); the 2026 Payne–Hanek performance work.

### 3.5 Tighter enclosures

- **Forward-mode derivatives (dual intervals),** for monotonicity, mean-value forms and Newton steps.
- **Mean-value and affine forms,** to fight the dependency problem; centred forms are chosen per subexpression.
- Double-word arithmetic is not here: it is a prerequisite of the elementary functions' accurate phase and is built in K2 (§5).

### 3.6 Complex arithmetic

- **Representation:** complex intervals as rectangles, with exact directed rounding.
- **Products:** polyarc-bounded complex interval arithmetic (Geréb and Sándor, 2024) is the candidate for tighter bounds.
- **Certification (amended 2026-12-04):** first a proved pole-free disc (the `com` decoration on the disc); then root counts by Pellet-type tests and certified discs (Yap, Sagraloff and Sharma; research record B, 16, G6). Poles are found as zeros of the reciprocal. The argument principle is not the proof: it "may fail when roots lie on the box boundary" (B).
- **Deadline:** this must exist before W0C-2 retires Equation's TypeScript engine, which Graphing's complex features currently borrow.

### 3.7 Finders and certification

- **Real roots and intersections:**
  - built on the complete isolator (subdivision with exclusion tests);
  - certified by the interval Krawczyk test or interval Newton;
  - a multiple root or a cluster is reported as a proved count ("exactly k roots in this disc"), or exactly when the input is in an exact class and the exact tier decides it; roots are never merged, or called real, by a tolerance;
  - every result carries a state of the [outcome ladder](graphing-outcome-ladder.md);
  - this folds in the PIECEWISE2 false-intersection fix.
- **Clusters and complex roots:** clusters of roots by soft zero tests (Yap, Sagraloff and Sharma); complex roots certified rather than seeded.
- **Undecided cases:** where no certified method exists, such as singular points of non-polynomial implicit curves, the kernel says "undecided at this resolution", with the box it could not decide, instead of guessing (research handoff §7; research record §2).

### 3.8 Budgets

**Amended 2026-12-04 (user decision): Graphing has no work counts and no Stop.** Work on a view ends when every pixel and point is in a final state of the [outcome ladder](graphing-outcome-ladder.md): an undecided pixel is refined to 1/16 of a device pixel and then marked undecided. Work on a view the user has left gives way to the new view. Memory is the one remaining limit and has its own state. Timing figures are benchmarks only.

## 4. Evidence that every part must bring

- **Containment:** on a corpus of tapes and boxes, every enclosure contains the true value. The oracle is exact:
  - Graphing's own rationals on `rezanova-bigint` for the basic operations;
  - the in-house high-precision reference for elementary functions.
- **Tightness:** for the basic operations, endpoints equal the exact directed roundings. This is checked against the oracle, and against TypeScript's widths in a report.
- **Mutation checks:** each guard fails when its target is broken (one wrong rounding direction, one missing decoration, one edge-range fallback removed).
- **The boundary:**
  - native and WebAssembly results are identical byte for byte, in both WebAssembly builds;
  - the batch interface keeps working after a refused tape;
  - depth and size limits come from exported constants.
- **Visible output:** any milestone that changes what users see brings Playwright evidence, per `AGENTS.md`.

## 5. Build order (prerequisites first)

| Part | Contents | Needs | Exit evidence |
| --- | --- | --- | --- |
| **K1** core | crate pair and policy entries; tape contract v1 with exact literals and `MAX_DEPTH`-bounded decoding; Graphing's own rationals on `rezanova-bigint` (the exact oracle); exact directed-rounding arithmetic (§3.1); decorations; the batch evaluator for the arithmetic operators (+, −, ×, ÷, √, integer powers, abs, min, max, floor, ceil, sign, mod), written once for any interval type; lists designed into the tape; per-cell tape shortening where a `min`, `max`, `abs` or condition is decided on the cell; the WebAssembly boundary (plain and SIMD, identical results); the parity harness; Graphing's own benchmark of the interval workload | `rezanova-bigint`, with the rounded conversion to a double from W0A-9 BIGINT4 (Graphing roadmap §5) | §4 for those operators; refusal of the others; outcome ladder never worse |
| **K2** functions | double-word and triple-word arithmetic; correctly rounded round-down and round-up one-variable functions, and proved enclosures for `pow` and `atan2` (§3.4), with argument reduction; the oracle extended with rational series | K1 | error analyses, hard cases, oracle comparison |
| **K3** forms | dual intervals, mean-value and affine forms (§3.5) | K1, K2 | tighter widths on the corpus, containment kept |
| **K4** complex | complex rectangles with exact rounding, polyarc products, pole-free discs and certified root counts (§3.6) | K1–K3, X3a | containment and certification tests; ready before W0C-2 |
| **K5** finders | complete isolator, Krawczyk and Newton certification, proved counts for multiple roots and clusters, certified complex roots, ladder states; PIECEWISE2 fixed (§3.7) | K1–K4, X2, X3a | complete root lists on the dataset, undecided cases reported |
| **K6** samplers | samplers in Rust under the finishing rule (§3.8), with the memory ceiling as a ladder state; Graphing's workers call the kernel; TypeScript kernel paths leave production and stay as test referee | K1–K5; the app-side WebAssembly loader decision (W0C-1, shared or per workspace; Integration's PORT-DESIGN1 parks it there) | Graphing's visible output unchanged or better, Playwright evidence |
| **K7** input | compile straight from `rezanova-input`'s bound problem: Graphing's default profile, lists, points, ranges (input spec §16), with `MAX_DEPTH` tree walks | the input infrastructure (W0A/W0B, contract v2), built by the input sessions; coordinated, not planned here | the tape compiler retired from the input path |

**SPIKE1.** Its Graphing workload is a row in the Equation roadmap, and its harness (`crates/rezanova-spike`, removed 2026-12-24) belongs to the Equation and bigint session; the spike is paused for that session's own CAD checkpoint. K1 does not run code in that crate: Graphing measures the same workload with its own benchmark (never in CI, on `package.json`'s Node version), and the SPIKE1 row is updated in coordination with that session. Since then the core benchmark (`benchmarks/core/README.md`) runs four cases of Graphing's exact tier, beside Graphing's own benchmark.

X2 and X3a are parts of the exact tier; the order across the kernel, the exact tier and the experience track is in the [Graphing roadmap](graphing-roadmap.md) §3. K6 comes directly after K5 (user decision, 2026-12-04).

Alongside: smooth slider animation and visual quality, which are UI and stay in TypeScript. They are the experience track of the Graphing roadmap (§2.3).

## 6. Open choices

1. **Rounding (§3.1).** Recommended: exact emulation of directed rounding by error-free transformations, with proved fallbacks for edge ranges. *Decided on 2026-12-10 (K1's G3): exact everywhere, by the sign of the error; whole-number comparisons for × ÷ √, with no fallback needed.*
2. **Proof level for elementary functions (§3.4).** Recommended now: a written error analysis, hard-case tests and the bigint oracle for every function. Machine-checked proofs, as CORE-MATH does for some functions, would be a later tier.
3. **Exact rational literals in the tape (§3.2).** Recommended.
4. **K1's benchmark.** Recommended: Graphing's own benchmark of the workload that SPIKE1 defined (§5), with the SPIKE1 row updated together with the Equation session.

- **Recorded as a lead by K1's G4 (2026-12-10), not decided:** results in two pieces for a division across zero (interval sets, as in Tupper's method and in Graphest). K1's intervals are single intervals, as IEEE 1788's are: `1/x` on a box across zero is the whole line, marked partly defined. With two pieces a box could be ruled out where one interval cannot rule it out. Whether a later part of the kernel needs them is open.
- **Found by K1's G7a (2026-12-10), built as K1's G8 (user):** exact typed numbers inside operations. The tape carried every typed number exactly, but the operations used its two doubles, so `mod(x, 0.1)` on a cell whose edge lies within one last digit of a multiple of 0.1 could not be decided, and a step on a typed whole number beyond 2^53 neither. Since G8 a typed number, a slider's value and what the fraction-closed operations make of them are exact numbers (at most 65,536 bits long; longer results are enclosed, nothing is refused); `p·x + q` with exact p and q is one operation rounded once per end; and a step, a sign, a remainder and a comparison with an exact number are decided from the exact values at the cell's ends ([K1 specification](k1-core-spec.md) G8).
- **For K3, from the planning of K1's G9 (2026-12-10; user: "In K3, with the forms"):** lines in two variables, `p·x + q·y + r` with exact coefficients (`floor(x + y)`, `mod(x − y, 0.1)`, a typed line as an implicit curve). For the cell's own x and y the range is exactly the corner values; for two values that depend on each other the same formula is only a sound bound. The reference is Miné (2006), "Symbolic methods to enhance the precision of numerical abstract domains", whose general form has any number of variables; K1's G9 is its one-variable exact case.
- **For K6, moved from K1's G10 (user, 2026-12-10 and 2026-12-11):** the long benchmark run on Node, Chromium and WebKit by the method of Barrett et al. (2017), with the guards listed in the K1 specification's G10; the final values of the three document limits (stored tapes, list length, bits of an exact number), which stay provisional until then; the Graphing row's text for the SPIKE1 report. K1 closes on short runs in Node.
- **Recorded as a lead for K3 and K5, from the second outside review (2026-12-10), not read yet:** forward–backward contractors on the tape (Benhamou, Goualard, Granvilliers and Puget 1999, "Revising hull and box consistency"; Chabert and Jaulin 2009, "Contractor programming"): after a forward evaluation of `f(x, y) = 0` on a cell, a backward pass narrows the cell onto the curve.
- **Built as K1's G10 (2026-12-11): the fast paths, with the bits of G8 and G9.** An exact sum of products over one denominator, rounded once in whole numbers of a fixed size (the line `p·x + q` at a cell's end; the same code is ready for K3's forms in several variables); decisions from the tightest enclosures of the exact ends, and from fractions only where those do not tell; a remainder's tooth proposed by ordinary arithmetic and checked exactly; whole powers in machine words first; what a call fixes of a tape kept from call to call. A short run in Node ([report](k1-g10-short-run.md)): as one batch per call, 18 of 21 workloads at or below the level before G8, one above it (`mod(x, 0.1)` on round edges, 8%). **Leads for K6 from it:** a reciprocal kept per call for the division by a line's denominator (Möller and Granlund 2011; planned for G10 and not built, its measured gain being at most 14 ns of a line's 50); the memory a tape keeps between calls.
- **Built as K1's G9 (2026-12-10), from G8's leads:** a value that the evaluation has decided on a cell stays what it is, an exact number or a line of an earlier value (`max(x, 0.1) − 0.1` left of 0.1 is exactly 0), and two lines of the same value are added, subtracted and compared exactly ([K1 specification](k1-core-spec.md) G9; the method is Miné's of 2006).
- **Recorded as leads by K1's G8 (2026-12-10), still open:** from the review of G8's plan: forms of several variables and polynomials with exact coefficients (Bernstein form, K3), and fractions kept as a whole number over a power of two where that is what they are.

## 7. Constraints carried over

- **Rules:** no standard library beyond the five float operations of the K1 specification (G1), enforced by a check; `unsafe` forbidden outside the boundary crate; no outside crates; the pinned toolchain; the code-line file-size caps; every new kernel line is Rust (Rust first, to avoid double work); `npm run test:rust-core` covers both crates.
- **No shared math:** the kernel never imports another workspace's math (`rezanova-equation`, `rezanova-integration`). It shares only `rezanova-bigint` and, from K7, `rezanova-input`.
- **Determinism (amended 2026-12-04):** there are no work budgets. Native and both WebAssembly builds give the same ladder state for every pixel and point; only "out of memory" depends on the machine. No randomly seeded hash maps where order can affect a result.
- **Depth:** anything that walks a user's tree keeps its stack use per level small and tests against `MAX_DEPTH`, never a literal (`AGENTS.md`, Native core).
- **Timing:** figures are benchmarks, never caps; timing never runs in CI.
- **Arb and FLINT:** they are not used. They would need the user's explicit permission.

## 8. Sources (2026-12-04 search; see also the research handoff §10)

- Rump, Zimmermann. Interval operations in rounding to nearest (2007). https://www.tuhh.de/ti3/paper/rump/RuZi07.pdf (in round to nearest: a two-place enclosure, not exact directed results)
- Rump, Ogita, Morikura, Oishi. Interval arithmetic with fixed rounding mode, NOLTA (2016). https://www.tuhh.de/ti3/paper/rump/RuOgMoOi16.pdf (the same)
- Kashiwagi. 最近点丸めのみによる方向付き丸めのエミュレート (Emulation of directed rounding using round-to-nearest only) (2014, revised 2024). https://verifiedby.me/kv/rounding/emu.pdf
- RoundingEmulator.jl (2020), the same method in Julia. https://github.com/matsueushi/RoundingEmulator.jl
- Boldo, Graillat, Muller. On the robustness of the 2Sum and Fast2Sum algorithms, ACM TOMS 44(1) (2017). https://doi.org/10.1145/3054947
- Boldo, Jeannerod, Melquiond, Muller. Floating-point arithmetic, Acta Numerica 32 (2023). https://doi.org/10.1017/S0962492922000101
- Boldo. Kahan's algorithm for a correct discriminant computation at last formally proven, IEEE Transactions on Computers 58(2) (2009). https://inria.hal.science/inria-00171497
- Rump, Ogita, Oishi. Accurate floating-point summation (SIAM). https://ogilab.w.waseda.jp/ogita/math/doc/2008_RuOgOi_02.pdf
- Park, Lim, Nagarakatte. Odd but error-free FastTwoSum (2026). https://arxiv.org/abs/2601.17198
- On the robustness of double-word addition algorithms (2024). https://arxiv.org/abs/2404.05948
- Correctly rounded evaluation of a function: why, how, and at what cost? ACM Computing Surveys (2025). https://dl.acm.org/doi/10.1145/3747840
- Melquiond, Zimmermann. The CORE-MATH sinh is correctly rounded. https://core-math.gitlabpages.inria.fr/sinh.pdf
- CORE-MATH. https://core-math.gitlabpages.inria.fr/ and its worst-case page, https://core-math.gitlabpages.inria.fr/worst.html (read 2026-12-04)
- Zimmermann, lecture slides on correct rounding. https://members.loria.fr/PZimmermann/talks/module4.pdf
- Park, Kim, Nagarakatte. RLibm-MultiRound, PLDI 2025. https://arxiv.org/abs/2504.07409
- A performance enhancement of the Payne–Hanek range reduction algorithm (2026). https://arxiv.org/abs/2609.35015
- Geréb, Sándor. Polyarc bounded complex interval arithmetic (2024). https://arxiv.org/abs/2402.06430
- Rust `core::f64::math::mul_add` (nightly-only). https://doc.rust-lang.org/core/f64/math/fn.mul_add.html
- WebAssembly relaxed SIMD (`f64x2.relaxed_madd`, not guaranteed fused): proposal discussion. https://github.com/linebender/fearless_simd/issues/401
