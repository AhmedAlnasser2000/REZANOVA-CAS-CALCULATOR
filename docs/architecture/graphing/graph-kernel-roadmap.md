# Graphing Kernel in Rust — Roadmap

Date: 2026-12-04. Status: **proposed roadmap; nothing built.** It sets out the build order and the advanced technique behind each part of Graphing's numeric kernel in Rust. Open choices are listed in §6.

Corrected the same day after a full re-read of `AGENTS.md`, `.memory/PROTOCOL.md` and `docs/workflow/commit-first-gates.md`: the first version had skipped them (the session dossier records the fault). The corrections: the build order (§5), parity on the outcome ladder (§1), own rationals for the oracle, no ported heuristics, determinism and depth bounds (§7), how each part is run (§1), and the dependencies on other sessions' work (§5).

Sources:
- the user's Graphing decisions of 2026-12-02 (`AGENTS.md`, Native core; `.memory/decisions.md`);
- the user's decisions of 2026-12-04 (the six kernel recommendations), and the standing rule of advanced methods only: no heuristics without approval (`AGENTS.md`, 2026-11-16) and research-grade machinery (2026-12-02), restated on 2026-12-04;
- the [Graphing research handoff](graphing-research-handoff.md), whose literature survey (§7) was checked on 2026-12-02;
- a live literature search on 2026-12-04 (§8).

## 1. Decisions

1. **The crates.**
   - `rezanova-graph` is a pure library: `no_std`, `#![forbid(unsafe_code)]`, no outside crates. It depends only on `rezanova-bigint`, `rezanova-input` and pure-data contracts.
   - `rezanova-graph-wasm` is the thin boundary with raw exports, following `rezanova-input-wasm` and `rezanova-integration-wasm`. It joins the policy's list of crates allowed `unsafe`.
   - Both are built natively and as plain and SIMD WebAssembly, on the pinned toolchain.
2. **Only advanced methods** (standing rule: `AGENTS.md`'s no-heuristics rule, 2026-11-16, and the research-grade direction, 2026-12-02; restated 2026-12-04). Each layer uses the most rigorous technique available (§3). Anything cheaper appears only as a proved fallback for edge ranges, or as the parity referee.
3. **Nothing new for the kernel in TypeScript.** The TypeScript engine stays as the parity referee in tests. The scene, renderers, GPU path and UI stay in TypeScript.
4. **Input, for now.**
   - **Today:** TypeScript keeps compiling Compute Engine's MathJSON into the evaluation tape and hands it to Rust as a versioned data contract (`rezanova-graph/tape`, version 1).
   - **Why not straight from the bound problem:** the input infrastructure is still being built (W0A/W0B, the input language spec §16), so Rust takes Graphing's input from `rezanova-input` only in K7.
5. **Typed refusal.** A tape the kernel cannot yet evaluate exactly is refused with a reason, and that curve stays on the TypeScript path. There is no interim approximation.
6. **Parity: the same mathematics, never worse on the outcome ladder** (the Native core rule in `AGENTS.md`).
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
- **Addition and subtraction:**
  - `s = fl(a + b)`, and the error-free transformation TwoSum gives the exact error `e`;
  - then RD = `e < 0 ? pred(s) : s` and RU = `e > 0 ? succ(s) : s`.
- **Multiplication:**
  - `p = fl(a · b)`, with the exact error from Dekker's TwoProduct and Veltkamp splitting;
  - WebAssembly has no scalar fused multiply-add, the relaxed SIMD `madd` is not guaranteed fused, and Rust's `core::f64::math::mul_add` is nightly-only, so the split form is the rigorous one.
- **Division and square root:** the exact remainder (`a − q·b`, `a − s²`), built from TwoProduct, gives the sign that fixes the rounding direction.
- **`pred` and `succ`:** exact neighbours computed from the bit pattern.
- **Edge ranges** (overflow, and products or remainders too close to the underflow range for the error to be representable): the proved predecessor and successor bounds of Rump and Zimmermann (2007) apply there, so containment never depends on the fast path.
- **References:** Rump and Zimmermann, *Interval operations in rounding to nearest* (2007); Rump, Ogita, Morikura and Oishi, *Interval arithmetic with fixed rounding mode* (2016); Park, Lim and Nagarakatte (2026), on wider conditions under which FastTwoSum is error-free; the 2024 analysis of double-word addition under directed rounding.

### 3.2 Exact inputs

- **Literals are rational.** The tape carries decimal literals exactly, as their decimal text, and the kernel encloses each in `[RD(v), RU(v)]`.
- **Parameters.** Slider values are exact binary64 values and enter as point intervals.

### 3.3 Decorations

- **The standard:** IEEE 1788 decorations (`com`, `dac`, `def`, `trv`, `ill`) are carried through every operation, including partial domains (`√` of a negative part, `ln` near 0, poles of `tan`).
- **Mapping:** they replace TypeScript's "defined / continuous / smooth" flags, with a stated mapping.
- **Status of the standards:** IEEE 1788-2015 has been inactive-reserved since 2026-03-26; IEEE 1788.1-2017 is active (research handoff §7).

### 3.4 Elementary functions: correctly rounded in both directions

- **The target:** each function returns the correctly rounded **round-down and round-up** values, so its enclosure is the tightest possible, with no assumed ulps. Covered: `exp`, `ln`, `log`, `sin`, `cos`, `tan`, `sec`, `csc`, `cot`, the inverse trigonometric functions, `sinh`, `cosh`, `tanh`, the inverse hyperbolic functions, and `pow` with real exponents.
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
- **Certification:** meromorphic functions are certified by the argument principle, as today.
- **Deadline:** this must exist before W0C-2 retires Equation's TypeScript engine, which Graphing's complex features currently borrow.

### 3.7 Finders and certification

- **Real roots and intersections:**
  - built on the complete isolator (subdivision with exclusion tests);
  - certified by the interval Krawczyk test or interval Newton, with multiple roots handled as in the research handoff §7;
  - this folds in the PIECEWISE2 false-intersection fix.
- **Clusters and complex roots:** clusters of roots by soft zero tests (Yap, Sagraloff and Sharma); complex roots certified rather than seeded.
- **Undecided cases:** where no certified method exists, such as singular points of non-polynomial implicit curves, the kernel says "undecided" instead of guessing (research handoff §7).

### 3.8 Budgets

Work is bounded by counted work (cells, subdivisions, Newton steps), never by wall-clock time. Timing figures are benchmarks only.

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
| **K1** core | crate pair and policy entries; tape contract v1 with exact literals and `MAX_DEPTH`-bounded decoding; Graphing's own rationals on `rezanova-bigint` (the exact oracle); exact directed-rounding arithmetic (§3.1); decorations; the batch evaluator for the arithmetic operators (+, −, ×, ÷, √, integer powers, abs, min, max, floor, ceil, sign, mod); the WebAssembly boundary (plain and SIMD, identical results); the parity harness; Graphing's own benchmark of the interval workload | `rezanova-bigint` | §4 for those operators; refusal of the others; outcome ladder never worse |
| **K2** functions | double-word and triple-word arithmetic; correctly rounded round-down and round-up elementary functions (§3.4) with argument reduction; the oracle extended with rational series | K1 | error analyses, hard cases, oracle comparison |
| **K3** forms | dual intervals, mean-value and affine forms (§3.5) | K1, K2 | tighter widths on the corpus, containment kept |
| **K4** complex | complex rectangles with exact rounding, polyarc products, argument-principle certification (§3.6) | K1–K3 | containment and certification tests; ready before W0C-2 |
| **K5** finders | complete isolator, Krawczyk and Newton certification, multiple roots and clusters, certified complex roots; PIECEWISE2 fixed (§3.7) | K1–K4 | complete root lists on the dataset, undecided cases reported |
| **K6** samplers | samplers and deterministic, size-normalised work-count budgets in Rust; Graphing's workers call the kernel; TypeScript kernel paths leave production and stay as test referee | K1–K5; the app-side WebAssembly loader decision (W0C-1, shared or per workspace; Integration's PORT-DESIGN1 parks it there) | Graphing's visible output unchanged or better, Playwright evidence |
| **K7** input | compile straight from `rezanova-input`'s bound problem: Graphing's default profile, lists, points, ranges (input spec §16), with `MAX_DEPTH` tree walks | the input infrastructure (W0A/W0B, contract v2), built by the input sessions; coordinated, not planned here | the tape compiler retired from the input path |

**SPIKE1.** Its Graphing workload is a row in the Equation roadmap, and its harness (`crates/rezanova-spike`) belongs to the Equation and bigint session; the spike is paused for that session's own CAD checkpoint. K1 does not run code in that crate: Graphing measures the same workload with its own benchmark (never in CI, on `package.json`'s Node version), and the SPIKE1 row is updated in coordination with that session.

Alongside, not blocked by the kernel: smooth slider animation and visual quality, which are UI and stay in TypeScript.

## 6. Open choices

1. **Rounding (§3.1).** Recommended: exact emulation of directed rounding by error-free transformations, with proved fallbacks for edge ranges.
2. **Proof level for elementary functions (§3.4).** Recommended now: a written error analysis, hard-case tests and the bigint oracle for every function. Machine-checked proofs, as CORE-MATH does for some functions, would be a later tier.
3. **Exact rational literals in the tape (§3.2).** Recommended.
4. **K1's benchmark.** Recommended: Graphing's own benchmark of the workload that SPIKE1 defined (§5), with the SPIKE1 row updated together with the Equation session.

## 7. Constraints carried over

- **Rules:** `no_std`; `unsafe` forbidden outside the boundary crate; no outside crates; the pinned toolchain; the code-line file-size caps; every new kernel line is Rust (Rust first, to avoid double work); `npm run test:rust-core` covers both crates.
- **No shared math:** the kernel never imports another workspace's math (`rezanova-equation`, `rezanova-integration`). It shares only `rezanova-bigint` and, from K7, `rezanova-input`.
- **Determinism:** work budgets count size-normalised work, so WebAssembly and native stop at the same point. No randomly seeded hash maps where order can affect a result.
- **Depth:** anything that walks a user's tree keeps its stack use per level small and tests against `MAX_DEPTH`, never a literal (`AGENTS.md`, Native core).
- **Timing:** figures are benchmarks, never caps; timing never runs in CI.
- **Arb and FLINT:** they are not used. They would need the user's explicit permission.

## 8. Sources (2026-12-04 search; see also the research handoff §10)

- Rump, Zimmermann. Interval operations in rounding to nearest (2007). https://www.tuhh.de/ti3/paper/rump/RuZi07.pdf
- Rump, Ogita, Morikura, Oishi. Interval arithmetic with fixed rounding mode, NOLTA (2016). https://www.tuhh.de/ti3/paper/rump/RuOgMoOi16.pdf
- Rump, Ogita, Oishi. Accurate floating-point summation (SIAM). https://ogilab.w.waseda.jp/ogita/math/doc/2008_RuOgOi_02.pdf
- Park, Lim, Nagarakatte. Odd but error-free FastTwoSum (2026). https://arxiv.org/abs/2601.17198
- On the robustness of double-word addition algorithms (2024). https://arxiv.org/abs/2404.05948
- Correctly rounded evaluation of a function: why, how, and at what cost? ACM Computing Surveys (2025). https://dl.acm.org/doi/10.1145/3747840
- Melquiond, Zimmermann. The CORE-MATH sinh is correctly rounded. https://core-math.gitlabpages.inria.fr/sinh.pdf
- CORE-MATH. https://core-math.gitlabpages.inria.fr/
- Park, Kim, Nagarakatte. RLibm-MultiRound, PLDI 2025. https://arxiv.org/abs/2504.07409
- A performance enhancement of the Payne–Hanek range reduction algorithm (2026). https://arxiv.org/abs/2609.35015
- Geréb, Sándor. Polyarc bounded complex interval arithmetic (2024). https://arxiv.org/abs/2402.06430
- Rust `core::f64::math::mul_add` (nightly-only). https://doc.rust-lang.org/core/f64/math/fn.mul_add.html
- WebAssembly relaxed SIMD (`f64x2.relaxed_madd`, not guaranteed fused): proposal discussion. https://github.com/linebender/fearless_simd/issues/401
