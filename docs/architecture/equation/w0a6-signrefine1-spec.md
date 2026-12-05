# W0A-6 SIGNREFINE1: quadratic interval refinement for exact signs

Date: 2026-12-05. Status: **built and measured (§6). The exact-zero cases are now 13.6–84× of TypeScript on Chromium, so the exact-zero test is not needed.** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It answers the [SPIKE1 checkpoint](w0a2-spike1-report.md) §4–§6, which BIGINT2 and BIGINT3 left open for the CAD exact-zero cases.

## 1. Decisions

**Why this gate:**
- After the three big-integer gates, the spike's CAD **exact-zero cases** were still 0.67–0.72× of TypeScript on Chromium ([BIGINT3](w0a7-bigint3-spec.md) §8).
- The census in the spike report (§4) traced the remaining time to one loop.
  - To prove a value is exactly zero, `sign_at_point` doubles its precision W up to the Liouville bound, which is several thousand bits.
  - At each W it narrows every algebraic coordinate's isolating interval **by bisection**: one bit per evaluation of the coordinate's minimal polynomial, on numbers that grow with W.
  - So reaching 4,096 bits costs about 4,000 evaluations per coordinate. That is an algorithm cost, not a big-integer one, and TypeScript pays it too.

**The owner's decisions (2026-12-04):**
- **This gate comes before W0B-1.**
- **Algorithm:** Abbott's quadratic interval refinement (QIR), rather than interval Newton or a combination of the two.
- **Engine:** Rust only (`rezanova-equation`, the engine W0C completes).
  - TypeScript keeps bisection. It stays the independent referee for the exact signs.
  - Its other `refineReal` users (root display, certified numerics) keep their exact intervals and outputs.
- **The exact-zero test** (α's minimal polynomial divides p when one coordinate is algebraic): **measure first.**
  - It is added in this gate only if the zero cases are still below target after QIR, and only with the owner's OK.
  - §6 decides it.

## 2. The algorithm

QIR is from J. Abbott, "Quadratic Interval Refinement for Real Roots" (2006); M. Kerber and M. Sagraloff analysed its cost (2011).

**The setting:**
- I = (a, b) isolates the only root of an irreducible integer polynomial f in it, with f(a)·f(b) < 0.
- Every coordinate's polynomial is irreducible: it comes from the complete factorization in `real_roots`. So its roots are simple, and f never vanishes at a rational point inside I.

**One step,** with a grid of N cells (N a power of two, starting at 4):
1. **Secant guess.**
   - Put a and b over one common scale s (`refine_real` already keeps them that way).
   - Take the scaled values F(a) = sᵈ·f(a) and F(b) = sᵈ·f(b). Their ratio is f's ratio.
   - The grid point is m = a + k·w, with w = (b − a)/N and k = round(N·F(a)/(F(a) − F(b))). The ratio lies strictly between 0 and 1, so 0 ≤ k ≤ N.
2. **One cell beside m.**
   - If sign f(m) equals sign f(a), the root lies right of m and the cell is [m, m + w]; otherwise the cell is [m − w, m].
   - It is accepted only if f changes sign across it, checked by a second exact sign.
3. **Success:** I becomes the cell, so the width falls by a factor N, and N becomes N².
4. **Failure:** one bisection step of I, and N becomes max(4, √N).
5. **Cap:** each step's N is capped at the power of two that would reach the requested width in one success, so the last step does not overshoot by much. The uncapped N is what the cache keeps (§3).

**Why it is exact:** an interval is only ever replaced by a part of it across which f changes sign. So every result isolates the same root that bisection's would. Signs come from exact homogeneous Horner evaluation, as before. The secant only chooses where to look.

**Why it is fast:** once the guesses land, the width squares every step. In the tests (§5), narrowing to 2⁻⁴⁰⁹⁶ takes 13–15 steps against about 4,097 for bisection.

**Arithmetic:** the whole loop works on integers in the common-scale form.
- Grid points stay dyadic over the scale: the scale grows by N per success and by 2 per bisection, and each cell is b − a wide at the finer scale.
- An end's value carries over to a finer scale by a shift (×N^d or ×2^d), so no evaluation is repeated.
- A step evaluates f at most twice, three times when it falls back to bisection.
- Work is metered as everywhere else: `imul` charges the cost model, and each step ticks once.

## 3. What changes, and what does not

**Changes (Rust, `crates/rezanova-equation`):**
- **`src/refine.rs` (new):**
  - `quadratic`, the QIR loop;
  - `bisection`, today's loop moved out of `refine_real` unchanged, which keeps its exact metering;
  - `value_scaled`, the Horner value that `sign_scaled` now takes the sign of.
- **`src/real_roots.rs`:** `refine_real` keeps its signature and its contract: the result has width at most the target, and the per-context cache keeps the narrowest interval. It dispatches on the context's refinement.
- **`src/execution.rs`:**
  - `Refinement { Quadratic (the default), Bisection }`, with `Ctx::set_refinement` for tests and measurements;
  - `Ctx::refinement_steps`, a step count that is not charged as work;
  - the cache entry now also keeps QIR's grid exponent, so `sign_at_point`'s precision doublings resume where the last refinement stopped instead of restarting at N = 4.
- **`crates/rezanova-spike`:** `spike-native --bisection` runs the old refinement, to separate the algorithm's gain from the engine's (§6).

**Unchanged:**
- **`sign.rs`:** its doubling loop, the Liouville threshold and the interval Horner evaluation.
- **`compare_real` and `bisect_real`:** they do not use the cache.
- **Every output:** the spike's outputs are signs, so they stay byte-identical to TypeScript's.
- **TypeScript.**

## 4. Not in this gate

- **The exact-zero test:** §6 did not ask for it. It remains an option if a later workload needs it.
- **A wider rework of the zero path,** such as interval Horner with directed rounding by BIGINT4's `shr_round`, or a smarter precision schedule than doubling. Each would be its own decision.
- **Any change to TypeScript.**

## 5. Proof

**Tests** in `crates/rezanova-equation/tests/refine.rs`, run with 64-bit and 32-bit digits:
- **QIR against bisection:**
  - 60 deterministic random polynomials of degree 2–12, through the crate's own `real_roots`, give over 60 algebraic roots;
  - each is refined to 2⁻⁸, 2⁻⁶⁴ and 2⁻⁵¹² by both methods;
  - both results are no wider than the target, change sign across their ends and overlap, so they hold the same root.
- **Step count to 2⁻⁴⁰⁹⁶:** at most 24 steps for √2, the real root of x⁵ − x − 1 and ∛3, where bisection needs at least 4,000. Measured: 13–15 against 4,097–4,098.
- **Close roots:** Mignotte's x⁵ − 2(100x − 1)² (irreducible by Eisenstein at 2) has two roots within about 10⁻⁵ of 1/100. QIR falls back to bisection there and still agrees with it.
- **Clamped guesses:** √2 in [1.414213, 2] and in [1, 1.414214], where the guess lands on the first or the last cell.
- **The cache:**
  - an interval already narrower than asked is returned with no step;
  - a wider request after a narrow one reuses the cached interval with no step;
  - doubling the precision from the cache takes 1 step (bound: 3).
- **Exact signs:** `sign_at_point` gives the same sign under both refinements. The points are the ported test's (x² + y² − 4 at (√2, √2), (√2, 1), (√2, 3/2)), a zero built as the spike's ((y³ − 3)(x + 2) at (√2, ∛3)), and a sweep of 40 random polynomials at (√2, ∛3) and (∛3, √2).
- **The existing tests** (`tests/ported.rs`, 17) pass unchanged, including the decimal check on x⁵ − x − 1's root.

**Mutation checks:** each was applied, made the tests fail, and was reverted.
1. Accepting the guessed cell without its second sign check: four tests fail.
2. Never squaring N: the step-count and cache tests fail.
3. The fallback bisection keeping the wrong half: four tests fail.

**Parity:**
- All 14 spike cases are byte-identical to TypeScript natively, for 64-bit and 32-bit digits.
- The 8 cases the WebAssembly parity check runs are identical in both WebAssembly modules.

**Static checks:** `cargo fmt`, clippy `-D warnings` (the workspace, 32-bit digits, wasm32 plain and SIMD), and the Rust core policy pass.

## 6. Measurement

**Setup:** every spike case in the BIGINT3 protocol (`tools/spike1/run-node.mjs` and `run-chromium.mjs` with `--suffix signrefine1`, the SIMD build picked at load). Chromium 158.0.8127.36, Node v24.22.3, rustc 1.100.1, on the same 4-core Xeon as before.

**Files in `benchmarks/spike1/`:**
- `results-{chromium,node,native}-signrefine1.json`;
- `results-native-signrefine1-bisection.json`, from `spike-native --bisection`, the algorithm's own baseline.

**Medians, TypeScript against WebAssembly** (crossing included; ratio = TypeScript ÷ WebAssembly):

| Case | Chromium now | Chromium BIGINT3 | Node now | Node BIGINT3 |
| --- | --- | --- | --- | --- |
| cad-small-zero | 46.1 / 3.40 ms = **13.6×** | 1.20× | 91.0 / 3.44 ms = **26.5×** | 2.25× |
| cad-medium-zero | 474.8 / 11.0 ms = **43.2×** | 0.72× | 878.4 / 10.8 ms = **81.1×** | 1.39× |
| cad-heavy-zero | 1234.6 / 14.7 ms = **84.0×** | 0.67× | 2127.4 / 14.0 ms = **152.3×** | 1.23× |
| cad-small | 2.08× | 1.88× | 2.52× | 2.37× |
| cad-medium | 4.12× | 3.58× | 3.62× | 3.55× |
| cad-heavy | 6.27× | 6.02× | 6.39× | 6.23× |

Factor and Gröbner are the controls: refinement is not on their path, and their ratios match BIGINT3 within run-to-run noise (S₅: Chromium 0.95× against 1.14×, Node 1.36× against 1.47×; WebAssembly's own time is unchanged, 1,263 ms against 1,258 ms on Chromium).

**Natively, QIR against bisection:** the same build, so this isolates the algorithm.

| Case | QIR | Bisection | Gain |
| --- | --- | --- | --- |
| cad-small-zero | 1.89 ms | 14.69 ms | 7.8× |
| cad-medium-zero | 5.15 ms | 202.68 ms | 39.4× |
| cad-heavy-zero | 6.62 ms | 503.40 ms | 76.1× |
| cad-small, cad-medium, cad-heavy | 3.4–3.5, 19.9–20.3, 118.8–121.6 ms | 3.6, 20.2–21.1, 121.9–123.6 ms | 1.0–1.06× (three runs each) |

**Reading it:**
- **Rust (QIR) against TypeScript (bisection) is not like for like.** Most of the zero cases' gain is the algorithm: a dozen evaluations instead of thousands. TypeScript would gain from QIR too, but it stays on bisection by decision (§1).
- **The ordinary cases do not slow down.** They refine only to low precision, where a QIR step costs about as much as a bisection step.
- **Every CAD case is now above 1.5× on both engines.** S₅ factorization (Hensel lifting on large moduli) stays near parity, as it was after BIGINT3; it is not on the refinement's path.

**The "measure first" rule (§1):** the zero cases are far above the 1.5× target on both engines, so the exact-zero test is not built. It stays a possible later improvement, recorded in §4.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
