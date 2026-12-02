# W0A-2 SPIKE1 — the speed spike

Date: 2026-12-02. Status: **built and measured**. The results and the checkpoint verdict are in the [report](w0a2-spike1-report.md); the user's own-machine run (JavaScriptCore) is described in the [local-run handoff](w0a2-spike1-local-run.md).

## 1. Decisions

**From the roadmap** ([Phase 2 roadmap](equation-phase2-roadmap.md), "Wave 0 details"):
- Time three kernels in TypeScript, WebAssembly and native:
  - univariate factorization over ℚ at degrees 20, 50 and 100;
  - CAD-lifting subresultants and exact algebraic signs;
  - sparse Buchberger reduction in 3–4 variables.
- Use small, medium and heavy sizes.
- Report each after warm-up: median, 95th percentile and memory, with WebAssembly timed both with and without the cost of crossing into it.
- **Checkpoint:** if WebAssembly is less than 1.5× faster than TypeScript on the medium and heavy kernels, pause after profiling and diagnose with the user before W0C.

**For this gate** (user, 2026-12-02):
- **Faithful ports become the seed of `rezanova-equation`.** The kernels are not throwaway: W0C keeps and extends them.
- **The checkpoint is per kernel.** For each kernel, take the geometric mean of its medium and heavy cases' speed-ups, where speed-up = TypeScript median ÷ WebAssembly median *with crossing*. If any kernel is below 1.5× after profiling, pause and report to the user.
- **Runtimes:**
  - here: Node 24 and headless Chromium (both V8), and native;
  - JavaScriptCore: a self-contained bench page that the user runs in a local VS Code session on their own computer.
- **The Swinnerton–Dyer stress cases** are measured and reported, but they don't count toward the checkpoint.
- **The Rust kernels are metered** through the execution context, exactly as production will be.

## 2. Layout

| Path | Contents |
| --- | --- |
| `crates/rezanova-equation/` | Equation's Rust core, seeded by this gate: `#![forbid(unsafe_code)]`, depends only on `rezanova-bigint` |
| `crates/rezanova-spike/` | the harness, which is not shipped: an own JSON reader, case preparation, the kernel runners, raw WebAssembly exports, a counting global allocator, and the `spike-native` binary |
| `src/lib/symbolic-engine/equation/core/bench/spike1-kernels.ts` | the same three kernels on today's TypeScript engine (benchmark code with no production caller) |
| `tools/spike1/cases.mjs` | writes `benchmarks/spike1/cases.json` (SplitMix64, seed `0x51ce1`; byte-identical on re-run) |
| `tools/spike1/expected.mjs` | runs every case once on TypeScript and writes `benchmarks/spike1/expected.json` (also byte-identical on re-run) |
| `tools/spike1/build.mjs` | builds `benchmarks/spike1/build/` (not committed): the esbuild bundle of the TypeScript kernels (one bundle for Node and browsers), the WebAssembly harness, the native binary and the bench page |
| `tools/spike1/page/` | the bench page plus its module worker, timing protocol, WebAssembly runner and checkpoint arithmetic. Shared by the Node runner, the Chromium runner and the user's local run |
| `tools/spike1/run-node.mjs`, `node-child.mjs` | the Node 24 and native runs → `results-node.json`, `results-native.json` |
| `tools/spike1/run-chromium.mjs`, `serve.mjs` | the headless Chromium run → `results-chromium.json`; a local static server for the page |
| `tools/spike1/report.mjs` | turns every `results-*.json` into the report's tables and the checkpoint verdict |
| `tools/spike1/wasm-parity.mjs` | checks the real WebAssembly build against TypeScript's outputs (in `test:rust-core`) |

**`unsafe` code:**
- It is allowed in `rezanova-spike` only, as it is in `rezanova-bigint-check`: the raw exports and the allocator wrapper need it.
- The policy allowlist (`tools/rust-core-policy-core.mjs`) names both crates.
- Every other crate keeps `#![forbid(unsafe_code)]`.

## 3. The port

These are faithful ports of the TypeScript modules the three kernels use:
- the same algorithms and branch order;
- the same word primes (descending from 2²⁶);
- the same mulberry32-style generator for equal-degree splitting, including its floating-point index expression;
- the same Kronecker crossover (four coefficients);
- the same sorting and tie-breaking (stable, as JavaScript's sort).

So the Rust outputs are byte-identical to TypeScript's. Every operation is metered through `execution::Ctx`: work ticks, allocation units, and integer operations charged from `rezanova_bigint::cost` before they run.

| Module | Port of |
| --- | --- |
| `execution` | `execution.ts`: budgets, typed stops, error codes mirroring `EquationErrorCode` |
| `integer`, `rational` | `algebra/integer.ts`, `algebra/rational.ts` (canonical rationals, cross-cancelling products) |
| `poly`, `division` | `algebra/domain.ts`, `algebra/polynomial.ts`, `algebra/polynomial-division.ts` |
| `modular`, `finite_field` | `algebra/modular.ts`, `algebra/finite-field.ts` (distinct-degree and Cantor–Zassenhaus equal-degree splitting) |
| `gcd` | `algebra/polynomial-gcd.ts`, `algebra/subresultant.ts` (Brown's modular gcd with the subresultant PRS fallback) |
| `hensel`, `factor` | `algebra/hensel.ts`, `algebra/square-free.ts`, `algebra/factor.ts` (Yun; Zassenhaus with multifactor Hensel lifting; verified reconstruction) |
| `recursive` | the projection and evaluation half of `cad/recursive.ts` (resultants by the subresultant PRS, substitution, degrees, true level) |
| `real_roots` | the parts of `algebraic/real-roots.ts` and `algebraic/root-of.ts` used here (VCA isolation checked against Sturm; comparison, bisection and refinement with the per-context cache) |
| `sign` | `cad/sign.ts` (interval Horner evaluation at doubling precision; Liouville bound for exact zeros) |
| `groebner` | `systems/groebner.ts` (Buchberger with Gebauer–Möller and the normal strategy; reduced basis) |

**Where the port deliberately differs (outputs are unaffected):**
- **No FACTORED cache.** TypeScript's per-context factorization cache is not ported: a spike run uses a fresh context and never factors the same polynomial twice. The refinement cache *is* ported, because CAD sign evaluation does reuse it within a run.
- **Metering.** The square-free-part prime sampling may count one tick more or less than TypeScript. Budgets are never reached in the spike, so only the meter's total differs.
- **Integer gcd.** `integer::igcd` calls `rezanova-bigint`'s Lehmer gcd. TypeScript's `igcd` loops Euclid with `%` on JavaScript's BigInt. The result is the same: each engine uses its own integer layer's primitive, and the Rust one is much faster on large operands (report §4). The polynomial-level algorithms are unchanged.
- **No cofactor tracking in `groebner`.** The spike calls it with tracking off. W0C adds it with the rest of the systems layer.
- **Representation choices with the same results:**
  - Gröbner exponents are `u64`, with checked addition;
  - the Liouville and precision quantities are big integers or checked;
  - a reduction's tail is a `VecDeque` where TypeScript slices an array.

**Size:** every Rust file stays under 1,000 lines. The largest is `recursive.rs`.

## 4. Cases

The cases are fixed in `benchmarks/spike1/cases.json`, and coefficients are drawn from the seeded generator. Heavy sizes were calibrated on this machine so that TypeScript takes about 1–2.5 s; the final sizes are recorded here.

| Kernel | Small | Medium | Heavy | Stress (not gated) |
| --- | --- | --- | --- | --- |
| Factorization over ℚ | degree 20: 4 random factors of degree 5, 10-bit coefficients | degree 50: 5 × degree 10 | degree 100: 4 × degree 25 | Swinnerton–Dyer S₄ (degree 16), S₅ (degree 32) |
| Resultant + signs (CAD lifting) | 2 variables, degree 4, 8 terms; point of degree 3 | 2 variables, degree 6, 12 terms; point of degree 7 | 3 variables, degree 3, 10 terms, plus a discriminant-type second projection; points of degree 11 | — |
| … with an exact zero | 2 variables, degree 4; degree 3 | 2 variables, degree 4; degree 5 | 3 variables, degree 2; degree 11 | — |
| Buchberger, grevlex over ℚ | Katsura-3 (4 variables) | 4 dense quadrics in 4 variables, 3-bit coefficients | 4 dense quadrics in 4 variables, 10-bit coefficients | — |

**What a CAD case does:**
1. Projects `f`, `g` by their resultant in the last variable. For three variables, it then takes the resultant of that with its derivative in x₂.
2. Isolates the real roots of the univariate result.
3. Takes the sign of `h` at each root, combined with the first real roots of the coordinate polynomials.

In the "zero" cases, `h = q₂(x₂)·(x₁ + 2)` vanishes at every point, so every sign takes the Liouville path.

**Calibration notes:**
- Even point degrees can have no real root, so point degrees are odd.
- The roadmap's "degree 8 bivariate" CAD size took more than 100 s in TypeScript, so CAD sizes were scaled down to stay comparable with the other kernels.
- Factorization of degree 100 stays under 1 s in TypeScript whatever the factor structure. It keeps the roadmap's definition (4 × 25, 10-bit coefficients).

## 5. Measurement

**Expected outputs:** TypeScript's canonical JSON text:
- the unit and the sorted factor list;
- the resultant chain as coefficient trees, the roots with their isolating intervals, and the signs;
- the reduced basis with exact rational coefficients.

The native binary, the Node and Chromium runners, and the page compare every engine's output with it before and after timing. A mismatch fails the case, so no timing ever comes from a wrong answer.

**Timing protocol** (`tools/spike1/page/protocol.mjs`; the native binary mirrors its tiers):
- **Fresh state per case:**
  - Node: each case runs in a fresh process.
  - Chromium and the page: each case runs in a fresh page with a fresh module worker. Production runs the engine in a worker.
  - Native: each case runs in a fresh process.
- **Checked warm-up:** each engine's first run is checked and counts as warm-up.
- **Rounds by speed:** 5, 2 or 1 more warm-up rounds, then 21, 11 or 5 timed rounds, chosen from the slowest first run (under 100 ms, under 1 s, or longer).
- **Interleaving:** TypeScript, WebAssembly with crossing, and bare WebAssembly run round-robin, and the starting engine rotates every round.
  - **Why:** on this shared virtual machine, the same binary drifts between two speed levels about 20% apart for seconds at a time. Native showed 33 ms and 41 ms streaks within one process, and huge pages are off.
  - Back-to-back measurement would turn that drift into fake speed-ups; interleaving exposes every engine to the same conditions.
- **Statistics:** each engine reports the median (the middle run) and the nearest-rank 95th percentile. Each run builds a fresh metered context, as TypeScript does.
- **"With crossing":**
  1. In JavaScript: `JSON.stringify` the case and encode it as UTF-8.
  2. Copy it into linear memory.
  3. In Rust: parse and prepare it (big-integer decimal parsing, polynomial construction), then run the kernel.
  4. Decode the output text back into a JavaScript string.

  TypeScript's timed run starts from already-parsed values, so this comparison is conservative for WebAssembly.
- **"Bare":** the case is already loaded; only the kernel run, including writing its output text inside WebAssembly, is timed.
- **Memory:**

  | Engine | What is reported |
  | --- | --- |
  | Rust | exact peak heap bytes of one kernel run, from a counting global allocator (above what was live before the run) |
  | WebAssembly | the linear memory size |
  | Native | peak RSS |
  | TypeScript on Node | peak RSS above an idle baseline, from a separate fresh process doing one checked run after a forced GC |
  | Chromium workers | no RSS figure (none is available) |

**Checkpoint arithmetic** (`tools/spike1/page/checkpoint.mjs`):
- Per kernel, take the geometric mean of the medium and heavy cases' speed-ups, with crossing. For CAD that is four cases, counting the zero variants.
- The gate is 1.5×, checked separately for Node and for Chromium. The bare figure is shown beside it for diagnosis.

## 6. Running it

```sh
node tools/spike1/build.mjs                      # bundle, WebAssembly, native binary, page (benchmarks/spike1/build/)
PATH=/opt/node24/bin:$PATH node tools/spike1/run-node.mjs   # Node 24 + native → results-node.json, results-native.json
SPIKE_CHROMIUM=/path/to/chrome node tools/spike1/run-chromium.mjs   # → results-chromium.json
node tools/spike1/report.mjs                     # tables and verdict (Markdown)
```

- **Regenerating the inputs:** `node tools/spike1/cases.mjs` rewrites the cases, and `node tools/spike1/expected.mjs` (after a build) rewrites the expected outputs. Both are deterministic.
- **Where timing runs:** timing never runs in CI.
- **What `npm run test:rust-core` checks:**
  - clippy and formatting for the new crates;
  - `rezanova-equation`'s ported unit tests;
  - the harness tests;
  - parity with TypeScript on the small and medium cases, with 64-bit and with 32-bit digits;
  - the WebAssembly release build's parity on the same cases (`tools/spike1/wasm-parity.mjs`).
- **Heavy and stress parity:** run `SPIKE_PARITY_ALL=1 cargo test -p rezanova-spike --release` or `spike-native --check-only`.
