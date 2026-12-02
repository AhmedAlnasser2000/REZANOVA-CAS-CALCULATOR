# Big Integers in the Rust Core — handoff for review

Date: 2026-12-02. Status: **built and measured, shared for review.** This handoff is written for an outside reviewer who has not seen the repository.

It summarizes REZANOVA's big-integer library, `rezanova-bigint`, after its two gates: W0A-1 BIGINT1 (step 1, the exact basics) and W0A-3 BIGINT2 (the fast tiers, in parts 2a, 2b and 2c). It then answers one question plainly: **did WebAssembly SIMD pay off?**

The authoritative records are the [BIGINT1 specification](w0a1-bigint1-spec.md), the [BIGINT2 specification](w0a3-bigint2-spec.md) and the [SPIKE1 report](w0a2-spike1-report.md). We ask for suggestions, risks and better alternatives (§7). Please give real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence). It runs React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. Its exact engine is being ported from TypeScript to Rust (Wave 0 of Phase 2).
- **The Rust core** is compiled to WebAssembly first, running in a Web Worker on web and desktop. Native desktop builds come later.
- **Big integers are the one piece shared between workspaces.** They replace JavaScript's built-in `BigInt`, so they must beat V8's where the engine spends its time.

**The library's ground rules:**
1. **Exact only.** Every operation returns the exact result. Which algorithm runs changes speed, never a result.
2. **No caps.** No size limits or time limits. Thresholds between algorithms are measured crossovers, not limits.
3. **Our own code only.** No outside crates, not even in tests.
4. **`no_std` with `alloc`, and `#![forbid(unsafe_code)]`.** The toolchain is pinned to Rust 1.100.1.
5. **Digits are 32-bit in WebAssembly and 64-bit natively.** WebAssembly has no 64×64→128 multiply, so 32-bit digits use `i64.mul`.
6. **Parity with TypeScript is the referee.** The ported kernels must give byte-identical output on the benchmark cases.

## 2. The library

**Representation:** `Small(i64)` for every value that fits, otherwise `Large { neg, mag }`. The form is canonical: structural equality is numeric equality, and there is no negative zero.

**Step 1 (BIGINT1)** covers:
- schoolbook arithmetic with Möller–Granlund reciprocals and Knuth's Algorithm D;
- binary and Lehmer GCD, extended GCD and modular inverse;
- integer roots and perfect-power tests, and Montgomery exponentiation;
- chunked decimal conversion, and exact conversion to and from `f64`;
- a cost model.

**The fast tiers (BIGINT2).** Each sits above a measured crossover. Every tier is exact.

| Operation | Tiers, smallest first |
| --- | --- |
| Multiplication | schoolbook → Karatsuba (subtractive, one scratch buffer) → Toom-3 (Bodrato's interpolation) → a three-prime NTT with Garner reconstruction (primes 2,013,265,921, 1,811,939,329 and 469,762,049; Montgomery residues). Lopsided shapes use Toom-32, Toom-42 and block splitting. Squaring has its own paths. |
| Division | Knuth's Algorithm D → Burnikel–Ziegler. A Newton reciprocal with Barrett quotients exists but never won in the measured range. |
| GCD | a digit-level Lehmer (its cosequence in the double-width word, steps that must shrink the pair) → Möller's half-GCD for the extended GCD. `ext_gcd` normalizes to Euclid's Bézout pair, so its results are unchanged from step 1. |
| Decimal text | chunked loops → divide and conquer, both ways |

**Details that mattered:**
- **Zero digits at the bottom are set aside** before a tier is chosen, in multiplication and division. CAD's exact-sign path multiplies by powers of two all the time. Schoolbook got these nearly free; the fast tiers did not, until this was added.
- **The Toom tiers are allocation-free:** all temporaries live in one scratch buffer per top-level call.
- **A tier that never wins in the measured range** gets the threshold `NEVER`. It is not chosen, but stays tested.

**Crossovers** (in digits of each build; from Chromium for WebAssembly, checked against Node):

| Crossover | WebAssembly, plain | WebAssembly, SIMD | Native (64-bit) |
| --- | --- | --- | --- |
| Karatsuba (products / squares) | 31 / 95 | 31 / 95 | 31 / 49 |
| Toom-3 (products / squares) | 380 / 304 | 380 / 304 | 380 / 155 |
| Transform (products and squares) | 7,384 | **1,922** | never in range |
| Burnikel–Ziegler | 95 | 95 | 95 |
| Half-GCD for `ext_gcd` | 364 | 364 | 711 |
| Divide-and-conquer output / input | 25 / 31 | 25 / 31 | 25 / 31 |

## 3. How it is tested and tuned

- **Step 1's oracles:** every fast tier is compared with the schoolbook and Euclid paths, in five operand styles: random, all ones, zero runs, a single top bit, and a zero top half.
- **Against JavaScript's BigInt, in WebAssembly:** 146,958 checks of the plain build and 147,132 of the SIMD build. Every tier is forced at the top, at each crossover ±1 digit.
- **Parity:** the 14 benchmark cases (factorization, CAD, Gröbner) are byte-identical to the TypeScript engine in both WebAssembly builds and natively, for both digit sizes.
- **Mutation checks:** 14 deliberate bugs in the fast tiers (3 in part 2a, 7 in 2b, 4 in 2c), each caught by the unit tests.
- **Tuning:**
  - Each pair of neighbouring tiers is timed at the top of the same operation over a size grid.
  - The two tiers are interleaved in seven rounds, and the result is the median of the per-round ratios. The cloud machine drifts by about 20% for seconds at a time.
  - Each sweep runs in two passes; the second has the first pass's constants compiled in.
  - Timing never runs in CI. Node runs only on Node 24, so results stay comparable.

## 4. Results

**The gate:** the SPIKE1 checkpoint measures how much faster the WebAssembly ports are than the TypeScript engine (geometric mean over medium and heavy cases). Each kernel must be at least 1.5× on Node and on Chromium before the port (W0C) starts.

| Kernel | Chromium: baseline → 2a → 2b → 2c | Node: baseline → 2a → 2b → 2c |
| --- | --- | --- |
| CAD | 1.18× → 1.65× → 1.76× → **1.91×** | 1.67× → 2.47× → 2.65× → **2.61×** |
| Factorization | 2.22× → 2.18× → 2.42× → 2.24× | 2.49× → 2.43× → 2.59× → 2.36× |
| Gröbner | 3.36× → 3.49× → 6.85× → 6.46× | 5.39× → 4.81× → 10.35× → 9.72× |

- **The baseline was step 1 alone.** CAD failed the gate on Chromium. The cause was 8K–64K-bit multiplication on its exact-sign path, where V8's BigInt beat schoolbook.
- **Gröbner doubled in 2b** with the faster `gcd`.
- **Single runs drift by about ±20%.** Interleaved A/B runs in one process are the sharper comparison: against part 2b's build, 2c's runs every case at 0.97–1.02×.

**Single operations against V8's BigInt** (WebAssembly, 32-bit digits; part 2b's op bench):

| Operation | WebAssembly vs V8 |
| --- | --- |
| GCD | 6–84× faster (V8 runs Euclid with `%`) |
| Extended GCD | 1.4–27× faster |
| Multiplication | 0.13× at 64 bits (call overhead), 0.7–0.8× from 256 to 16,384 bits, 1.08× at 65,536 |
| Division | 0.71–1.10× |
| Decimal output / input | 0.29–1.22× / 0.17–0.57× |

**Native against WebAssembly** (the same cases): 1.0–3.8× faster. The most is on CAD's exact-zero cases, which are mostly long-by-short products where 64-bit digits do a quarter of the work. The least is on Gröbner, which is GCD-bound.

## 5. Did SIMD pay off?

**Short answer: only for very large numbers, which today's workloads do not reach.** We kept it, because results are identical and the cost is small. Whether it is worth a second build is the question we most want your view on.

**What was built** (part 2c):
- A second WebAssembly build with `simd128`, picked at load time by `WebAssembly.validate`, with the plain build as fallback.
- It needed no `unsafe`. The `core::arch::wasm32` lane constructors, widening multiplies and lane extracts are safe functions; only raw-pointer loads and stores are `unsafe`, and the kernels do not use them.
- Three kernels: the schoolbook multiply, the schoolbook square, and the transform's butterflies.
- **The keep rule:** each kernel is timed against the scalar one at the sizes where it would run. It stays only if it is at least 15% faster in Chromium and in Node.

| Kernel | Node 24 | Chromium 158 | Verdict |
| --- | --- | --- | --- |
| Schoolbook multiply (below 31 digits) | 0.61× | 0.61× | dropped |
| Schoolbook multiply, 8:1 shapes | 0.52× | 0.57× | dropped |
| Schoolbook square (below 95 digits) | 0.66× | 0.64× | dropped |
| Transform butterflies, four lanes | 1.55× | 1.90× | **kept** |

**Why the schoolbook SIMD lost:**
- With 32-bit digits, the scalar schoolbook costs about one 64-bit multiply and two adds per digit product. V8 compiles that well.
- The SIMD kernel gets two products per widening multiply, but pays more than it saves:
  - building lanes from digits (no raw loads without `unsafe`);
  - splitting each product into 32-bit halves;
  - keeping four accumulators;
  - extracting the column sums.
- Three redesigns all stayed at 0.55–0.81×.
- **Compiler pitfalls found:** a widening multiply by a known or loop-invariant splat, or on the two halves of one vector, is rewritten as a 64-bit lane multiply (`i64x2.mul`), which V8 emulates slowly on x64. Passing the multiplicand through `black_box` prevents it. Closures that take accumulators spill them to memory.

**Why the transform won:**
- A scalar Montgomery product of residues is three multiplies and a correction.
- Four consecutive residues fill the four lanes directly, with no splitting.
- The faster transform moved its crossover from 7,384 digits to **1,922 digits** (about 61,000 bits).

**What it buys** (interleaved, plain build time over SIMD build time):

| Operation | 4,096 bits | 16,384 | 65,536 | 131,072 | 262,144 |
| --- | --- | --- | --- | --- | --- |
| Multiplication | 0.98 | 0.99 | 1.20 | **1.85** | **1.62** |
| Long by short (16:1) | 1.00 | 0.95 | 1.03 | **1.56** | — |
| Division | — | — | 1.01 | — | 1.26 |

**What it costs:**
- **No benchmark case got faster.** Their numbers stay below the transform's sizes. Against the plain build they run at 0.98–1.02×.
- **Two cases are 2–3% slower, consistently:** gröbner-medium and factor-medium. They run the same scalar code compiled with `simd128` available; the cause was not isolated.
- **A second build** to compile, test and ship, a second threshold set, and the choice in the loader.

**The threshold lesson:**
- At first the SIMD build got its own full threshold set, measured the same way.
- The tiers below the transform run the same scalar code in both builds, and their sweeps sit within a few percent of parity. Their crossovers moved with the noise; for example, block splitting went from 39 to 95 digits.
- Compiled in, those constants made the CAD exact-zero cases take 8–14% longer.
- So the SIMD build now ships the plain build's constants everywhere except its own transform crossover. Every benchmark case is then at parity.

## 6. Still open

- **W0A-6 SIGNREFINE1:** CAD's exact-zero cases are still below parity on Chromium (0.67–0.76×). Their time goes to long-by-short products on the exact-sign path, driven by a bisection that gains one bit per full-precision evaluation. A faster refinement is planned separately, as an engine change rather than an integer one.
- **Decimal input** is 0.17–0.57× of V8's `BigInt(text)`, although it is subquadratic now. It is not on the engine's hot paths.
- **The product's loader** (choosing the build in the app's worker) comes with W0C. Today only the benchmark harness and the checks load both builds.
- **JavaScriptCore (Safari)** figures will come from a local run on the user's machine; they are not in these records yet.

## 7. Questions for the reviewer

1. **Is a second WebAssembly build worth 1.2–1.85× on numbers past about 60,000 bits,** given no gain on the current workloads and a 2–3% cost on two cases? Would you keep it, drop it, or keep the transform kernel in another form?
2. **Is there a faster WebAssembly schoolbook** within `forbid(unsafe_code)`? For example, a different lane layout, or a known technique that beats scalar `i64.mul` on 32-bit digits.
3. **Should we have tried 64-bit digits in WebAssembly,** computing the high half of a 64×64 product from four 32×32 products? Is there evidence either way?
4. **Is the hybrid threshold policy sound:** measure only the crossovers of kernels that differ between builds, and share the rest?
5. **Did we miss a tier,** such as a different transform (a single larger prime, Schönhage–Strassen, a truncated or "middle product" NTT), or a better long-by-short strategy?
6. **Decimal input:** what is the fastest known subquadratic method in practice, and does any engine beat ours by design rather than by digit size?
7. **The tuning method:** is a 5% noise band with one forgiven dip a reasonable crossover rule, or is there a better established practice?

Please cite real sources (papers, GMP, FLINT or V8 code and documentation) and check them.

## 8. Please do not propose

- outside crates or code copied from other libraries;
- `unsafe` code;
- caps, time limits or size limits;
- anything that changes results or gives up exactness, including heuristics that guess;
- dropping the parity referee (byte-identical output against the TypeScript engine).
