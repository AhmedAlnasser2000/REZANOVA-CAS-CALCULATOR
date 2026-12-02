# W0A-3 BIGINT2 — `rezanova-bigint`, step 2

Date: 2026-12-02. **Parts 2a (fast multiplication), 2b (division, GCD, decimal conversion, allocation-free Toom) and 2c (a WebAssembly SIMD build) are built and measured.** In part 2c, the SIMD transform was kept and the SIMD basecase was dropped. This is a gate of the [Phase 2 roadmap](equation-phase2-roadmap.md) and follows [W0A-1 BIGINT1](w0a1-bigint1-spec.md) and [W0A-2 SPIKE1](w0a2-spike1-report.md).

## 1. Decisions

**From the roadmap** (main roadmap, "Wave 0 details", 2026-12-01):
- **Fast tiers above size thresholds:**
  - Karatsuba;
  - Toom–Cook 3 (Bodrato);
  - an exact three-prime NTT with Garner reconstruction, using the primes 2,013,265,921, 1,811,939,329 and 469,762,049;
  - Burnikel–Ziegler division;
  - Möller's half-GCD;
  - divide-and-conquer decimal conversion.
- **Testing:** each tier is tested against step 1 and against JavaScript's BigInt at its thresholds.
- **Cost model:** unchanged. Its figures are estimates of effort, not digit steps (W0A-1 §4).

**From the SPIKE1 checkpoint** (user, 2026-12-02):
- BIGINT2 comes next.
- Its acceptance includes re-measuring the spike's CAD checkpoint: at least 1.5× on Node and on Chromium, with S₅ reported, before W0C.
- A faster exact-sign refinement is planned separately (W0A-6 SIGNREFINE1).

**For this gate** (user, 2026-12-02):
- **Two parts.**
  - 2a: the multiplication tiers, then a SPIKE1 re-measure.
  - 2b: Burnikel–Ziegler, half-GCD (gcd and extended gcd) and divide-and-conquer conversion, then the final re-measure.
- **Thresholds** are measured per digit size, with a committed tuning tool.
- **Lopsided products** use the unbalanced Toom variants (Toom-32, Toom-42) on top of block splitting.
- **If CAD is still below 1.5× on Chromium** after the fast tiers: stop and report.

**For part 2b** (user, 2026-12-02):
- **Division:** Burnikel–Ziegler, plus a Newton reciprocal with Barrett quotients above a measured threshold.
- **GCD:** Möller's half-GCD for both `gcd` and `ext_gcd` (so `mod_inverse` follows), over a digit-level Lehmer basecase.
- **Extras:** zero digits at the bottom of the divisor set aside; allocation-free Toom; a WebAssembly SIMD basecase.
- **SIMD (part 2c):**
  - two WebAssembly builds, plain and SIMD, chosen at load time;
  - kept only where it is at least 15% faster in Chromium and in Node;
  - first, check that it needs no `unsafe` under `forbid(unsafe_code)`; if it does, stop and ask.
- **Delivery:** two pull requests. 2b (division, GCD, conversion, the extras but SIMD) with a SPIKE1 re-measure; then 2c (SIMD) with the final re-measure before W0C.

**For part 2c** (user, 2026-12-02):
- **SIMD kernels:** the multiplication basecase, the squaring basecase and the transform's butterflies.
- **Keep rule:**
  - Each kernel is timed against the scalar one at the sizes where it would be chosen, interleaved in one page.
  - A kernel is kept only if it is at least 15% faster in Chromium and in Node; a dropped kernel is removed and recorded.
  - The SIMD build stays only if a kernel survives and the SPIKE1 checkpoint does not get worse.
- **Thresholds:** the SIMD build gets its own full set: two passes, Chromium deciding, Node as the check.
  - After the measurements (§15), the user chose a hybrid. The SIMD build ships its own transform crossovers and the plain build's constants for the tiers that run the same scalar code.
- **Loader:** the spike harness and the checks only; the product's loader comes with W0C.

## 2. Layout (part 2a)

| Path | Contents |
| --- | --- |
| `crates/rezanova-bigint/src/nat/mul.rs` | the schoolbook basecase (step 1) and the dispatcher: `Tier`, `choose`, `choose_sqr`, `valid`, block splitting, and setting aside zero digits at the bottom |
| `crates/rezanova-bigint/src/nat/karatsuba.rs` | Karatsuba multiplication and squaring, subtractive form, with one scratch buffer per top-level call |
| `crates/rezanova-bigint/src/nat/toom.rs` | Toom-3 and its squaring, Toom-32, Toom-42, and exact division by 3 (allocation-free since part 2b, §7) |
| `crates/rezanova-bigint/src/nat/ntt.rs` | the three-prime NTT with Montgomery residues and Garner reconstruction |
| `crates/rezanova-bigint/src/nat/thresholds.rs` | the crossovers per digit size, with their evidence |
| `crates/rezanova-bigint/src/tiers.rs` | hidden (`#[doc(hidden)]`), for diagnostics and tests only: runs a chosen tier at the top of a product |
| `crates/rezanova-bigint/tests/fast_mul.rs` | the tiers through the public API |
| `crates/rezanova-bigint-check` | WebAssembly ops 28–30 (a tier's product or square, and the thresholds); raw timing exports `rb_tier_prepare` and `rb_tier_run`; the native `bigint-tune` binary |
| `tools/bigint-tune.mjs` | the tuning sweeps, in native, Node and Chromium, written to `benchmarks/bigint2/tuning-*.json` |
| `tools/bigint-wasm-check.mjs` | adds every tier at this build's crossovers against JavaScript's BigInt |

## 3. The tiers

| Tier | What it does | Shape it takes |
| --- | --- | --- |
| **Karatsuba** | Subtractive: `a·b = z₀ + (z₀ + z₂ − s·\|a₀−a₁\|·\|b₀−b₁\|)·Bʰ + z₂·B²ʰ`, with the sign `s` tracked. Every intermediate is a non-negative magnitude, and temporaries live in one scratch buffer sized by `scratch_len`. Squaring is its own path. | `a.len() ≥ b.len() > ⌈a.len()/2⌉` |
| **Toom-3** | Evaluation at 0, 1, −1, −2, ∞, then Bodrato's interpolation sequence (WAIFI 2007). Signed values are held as (sign, magnitude). Division by 2 is a shift; division by 3 is exact Hensel division by 3⁻¹ mod B. Squaring is its own path. | `b.len() > 2⌈a.len()/3⌉` |
| **Toom-32** | Three pieces by two, evaluated at 0, 1, −1, ∞. | `k = max(⌈a/3⌉, ⌈b/2⌉)` with `a > 2k` and `b > k` |
| **Toom-42** | Four pieces by two, evaluated at 0, 1, −1, 2, ∞. | `k = max(⌈a/4⌉, ⌈b/2⌉)` with `a > 3k` and `b > k` |
| **Block splitting** | The long operand is cut into chunks: twice the short length where Toom-42 serves that shape, otherwise the short length (balanced). Each chunk product is added at its offset. | long by short |
| **NTT** | Described below. | any |

**The NTT in detail:**
- **Pieces:** operands are cut into 32-bit pieces (a 64-bit digit gives two).
- **Arithmetic:** residues are `u32` and products `u64`, with Montgomery reduction, so WebAssembly's 64-bit multiply suffices. The forward transform is decimation in frequency and the inverse is decimation in time, so no reordering pass is needed.
- **Reconstruction:** Garner's method, in `u128`.
- **Bounds:** a transform has at most 2²⁶ points, and every coefficient is below n·(2³²−1)² < 2⁹⁰ < p₁p₂p₃. Longer products are split and multiplied part by part, so no product is refused.
- **Checks:** the three primitive roots (31, 13 and 3) and the Montgomery constants are checked in tests.

**Dispatch** (`choose`):

| Shape | Choice |
| --- | --- |
| shorter operand at or above `MUL_NTT` | NTT |
| balanced, up to 4:3 | schoolbook below `MUL_KARATSUBA`, then Karatsuba, then Toom-3 from `MUL_TOOM3` |
| up to 7:4 | Toom-32 from `MUL_TOOM32` |
| up to 5:2 | Toom-42 from `MUL_TOOM42` |
| anything else | block splitting from `MUL_BLOCK`, otherwise schoolbook |

Squaring has its own crossovers. A tier's sub-products choose their own tiers.

**Zero digits at the bottom** (found while profiling the spike):
- Before choosing a tier, `mul` and `square` set aside zero digits at the bottom of either operand (a factor `B^s`), multiply what is left, and shift the result back.
- Exact sign evaluation in CAD multiplies by powers of two all the time (dyadic interval ends). The step-1 schoolbook got those nearly free by skipping zero multiplier digits. The fast tiers did not, and they made the zero-sign cases slower natively until this was added.

**Results never depend on the tier:**
- every tier computes the exact product;
- the thresholds change only speed;
- the cost model (W0A-1 §4) is unchanged.

## 4. Thresholds and how they were measured

**Method:** `tools/bigint-tune.mjs` sweeps each pair of neighbouring tiers over a geometric grid of sizes, in digits of the build. Each pair is timed with both tiers forced at the top of the same product.
- **Interleaving:** the two tiers run interleaved in seven rounds of equal-length batches, and the result is the median of the per-round ratios. The cloud machine drifts by about 20% for seconds at a time, so back-to-back timings were unusable.
- **Crossover rule:** the smallest size from which the higher tier stays faster, with one later dip to 0.95 allowed for noise.
- **Two passes:**
  - Pass 1 ran with provisional constants. It is kept as `benchmarks/bigint2/tuning-pass1-*.json`.
  - Pass 2 ran with pass 1's constants compiled in, so each tier's sub-products already used near-tuned tiers. The constants come from pass 2.
- **Which runtime decides:**
  - WebAssembly uses Chromium's crossovers (production runs in browsers), checked against Node's.
  - Native uses native runs.
- **Tiers that never win:** a tier that never beat the one below it in range gets the transform's threshold, so it is not chosen (part 2b: `NEVER`, §8).

| Crossover (digits) | WebAssembly, 32-bit digits (Chromium; Node) | Native, 64-bit digits |
| --- | --- | --- |
| `MUL_KARATSUBA` | 31 (49) | 31 |
| `SQR_KARATSUBA` | 95 (76) | 49 |
| `MUL_TOOM3` | 475 (475) | 475 |
| `SQR_TOOM3` | 594 (1,161) | not chosen (never ahead) |
| `MUL_BLOCK` | 39 (20) | 31 |
| `MUL_TOOM32` | 289 (Node's value; see note 1) | 60 |
| `MUL_TOOM42` | 289 (231) | not chosen (never ahead) |
| `MUL_NTT` | 7,384 (3,767) | 20,262 |
| `SQR_NTT` | 7,384 (3,767) | 20,262 |

**Notes:**
1. Chromium's Toom-32 sweep stays at 1.04–1.23× from 75 digits up, except one dip to 0.90 at 361, which its rule counts. WebAssembly takes Node's 289.
2. Toom-3 sits only a few percent ahead of Karatsuba wherever it is chosen. Its interpolation allocated at every step, unlike Karatsuba's scratch buffer. Part 2b made it allocation-free and re-measured the Toom crossovers (§7, §8).
3. The NTT pays from 7,384 digits (236 kbit) in WebAssembly and 20,262 (1.3 Mbit) natively. Part 2b found the native figure to be an artifact of the sweep (§8, note 1).

## 5. Evidence

- **Tier unit tests:** each tier is called directly and compared with the schoolbook basecase across sizes and five operand styles, for 64-bit and 32-bit digits. The styles are random digits, all ones (maximal carries), runs of zeros, a single top bit, and a zero top half.
  - Karatsuba is also tested with equal halves (a zero middle difference).
  - The NTT is also tested at its worst-case coefficients (every piece 2³²−1) at power-of-two lengths, through its split path, against Garner at `p₁p₂p₃ − 1`, and against its primitive roots.
- **`tests/fast_mul.rs`:**
  - every tier forced at the top, and the dispatcher, at each crossover and one digit either side;
  - shape ratios 1, 4/3, 1.5, 1.75, 2, 2.5, 3 and 10;
  - squaring, signs, and shapes a tier refuses.
  - Identities across the transform crossover ((a+b)² = a² + 2ab + b², a(b+c) = ab + ac) are run optimized, both digit sizes, as their own `test:rust-core` step.
- **WebAssembly against BigInt:** 146,670 checks. These include the dispatcher and every tier at this build's crossovers ±1 digit, across the shapes, up to 2²¹ bits.
- **Spike parity:** all 14 SPIKE1 cases stay byte-identical to TypeScript, natively for both digit sizes and in the WebAssembly build.
- **Mutation checks:** §11.

## 6. Part 2a results

**The SPIKE1 CAD checkpoint passes on both engines after part 2a.** On Chromium, CAD went from 1.18× to **1.65×**. Every kernel is now at least 1.5×.

**Setup:**
- The full spike was re-run with the same protocol and machine as W0A-2: Chromium 158.0.8127.36 and Node v24.22.3 (V8 13.6.233.17-node.63), engines interleaved per case.
- The files are `benchmarks/spike1/results-{node,chromium,native}-bigint2a.json`. The W0A-2 files stay as the baseline.
- `node tools/spike1/report.mjs --compare bigint2a` prints these tables.

### 6.1 Checkpoint (speed-up of WebAssembly with crossing over TypeScript; geometric mean over medium and heavy cases)

| Kernel | Node (baseline) | Node (bigint2a) | Chromium (baseline) | Chromium (bigint2a) |
|---|---|---|---|---|
| factor | 2.49× pass | 2.43× pass | 2.22× pass | 2.18× pass |
| cad | 1.67× pass | 2.47× pass | 1.18× **below gate** | 1.65× pass |
| groebner | 5.39× pass | 4.81× pass | 3.36× pass | 3.49× pass |

### 6.2 Per case (TypeScript median / WebAssembly-with-crossing median, ms)

| Case | Node TS/WASM+crossing (baseline) | Node (bigint2a) | Chromium (baseline) | Chromium (bigint2a) |
|---|---|---|---|---|
| factor-small | 15.4 / 6.13 = 2.51× | 16.3 / 6.60 = 2.47× | 13.8 / 6.30 = 2.19× | 13.7 / 6.50 = 2.11× |
| factor-medium | 116 / 49.1 = 2.37× | 153 / 65.7 = 2.33× | 130 / 61.8 = 2.10× | 126 / 61.7 = 2.05× |
| factor-heavy | 788 / 300 = 2.63× | 802 / 316 = 2.54× | 725 / 310 = 2.34× | 742 / 318 = 2.33× |
| factor-stress-s4 | 7.93 / 2.82 = 2.81× | 7.90 / 2.94 = 2.68× | 5.40 / 2.30 = 2.35× | 6.80 / 3.10 = 2.19× |
| factor-stress-s5 | 2205 / 1370 = 1.61× | 2337 / 1548 = 1.51× | 1410 / 1503 = 0.94× | 1543 / 1680 = 0.92× |
| cad-small | 19.3 / 7.48 = 2.59× | 18.7 / 7.52 = 2.48× | 14.2 / 7.20 = 1.97× | 14.8 / 7.40 = 2.00× |
| cad-small-zero | 115 / 76.1 = 1.51× | 112 / 47.8 = 2.35× | 57.8 / 75.9 = 0.76× | 58.6 / 48.7 = 1.20× |
| cad-medium | 155 / 39.6 = 3.92× | 250 / 68.6 = 3.64× | 179 / 49.1 = 3.64× | 192 / 56.6 = 3.39× |
| cad-medium-zero | 1146 / 1368 = 0.84× | 1089 / 650 = 1.68× | 559 / 1391 = 0.40× | 609 / 784 = 0.78× |
| cad-heavy | 1755 / 428 = 4.10× | 1999 / 404 = 4.95× | 1802 / 426 = 4.23× | 1787 / 431 = 4.14× |
| cad-heavy-zero | 2524 / 4404 = 0.57× | 2606 / 2120 = 1.23× | 1366 / 4311 = 0.32× | 1430 / 2103 = 0.68× |
| groebner-small | 2.83 / 1.28 = 2.21× | 2.82 / 1.18 = 2.39× | 2.30 / 1.00 = 2.30× | 2.30 / 1.00 = 2.30× |
| groebner-medium | 340 / 71.8 = 4.73× | 369 / 79.9 = 4.62× | 207 / 76.9 = 2.69× | 199 / 76.3 = 2.60× |
| groebner-heavy | 2246 / 366 = 6.13× | 2299 / 460 = 5.00× | 1626 / 387 = 4.20× | 1543 / 330 = 4.68× |

**Reading the tables:**
- **The CAD exact-zero cases** improved most. cad-medium-zero went from 0.84× to 1.68× on Node and from 0.40× to 0.78× on Chromium. cad-heavy-zero went from 0.57× to 1.23× on Node and from 0.32× to 0.68× on Chromium.
- **On Chromium those two cases are still slower than TypeScript.** Chromium's V8 runs TypeScript's BigInt about twice as fast as Node 24 does on these sizes.
- **The kernel passes because its ordinary cases** are 3.4–5.0× faster in WebAssembly.
- **What would close the rest:**
  - part 2b (division at the same sizes is 0.3–0.9× of V8's);
  - W0A-6 SIGNREFINE1 (fewer, cheaper evaluations).
- **The stress case S₅** (reported, not gated): 1.51× on Node and 0.92× on Chromium.
- **Single cases drift about ±20%** on this machine. Factorization and Gröbner are unchanged within that noise (their products are small).

### 6.3 Native, and the operations by size

| Case | Native median / p95 ms | n | Peak heap | Peak RSS | vs TS on Node | vs WASM on Node |
|---|---|---|---|---|---|---|
| factor-small | 3.54 / 3.71 | 21 | 38 KiB | 3.1 MiB | 4.60× | 1.78× |
| factor-medium | 36.8 / 52.6 | 21 | 246 KiB | 3.4 MiB | 4.15× | 1.70× |
| factor-heavy | 229 / 293 | 11 | 845 KiB | 4.0 MiB | 3.50× | 1.34× |
| factor-stress-s4 | 1.55 / 3.92 | 21 | 22 KiB | 3.0 MiB | 5.11× | 1.73× |
| factor-stress-s5 | 903 / 1227 | 5 | 79 KiB | 3.2 MiB | 2.59× | 1.57× |
| cad-small | 5.23 / 6.59 | 21 | 30 KiB | 3.1 MiB | 3.57× | 1.52× |
| cad-small-zero | 19.5 / 28.2 | 21 | 21 KiB | 3.2 MiB | 5.76× | 2.69× |
| cad-medium | 24.6 / 29.2 | 21 | 140 KiB | 3.3 MiB | 10.17× | 2.76× |
| cad-medium-zero | 296 / 392 | 11 | 44 KiB | 3.2 MiB | 3.67× | 2.72× |
| cad-heavy | 173 / 195 | 11 | 429 KiB | 3.8 MiB | 11.57× | 2.12× |
| cad-heavy-zero | 707 / 939 | 11 | 64 KiB | 3.2 MiB | 3.69× | 2.95× |
| groebner-small | 0.40 / 0.43 | 21 | 24 KiB | 3.0 MiB | 7.01× | 2.77× |
| groebner-medium | 31.7 / 46.6 | 21 | 106 KiB | 3.3 MiB | 11.64× | 2.56× |
| groebner-heavy | 225 / 268 | 11 | 191 KiB | 3.5 MiB | 10.22× | 2.06× |

| Operation | Bits | V8 BigInt | WASM (32-bit digits) | Native (64-bit digits) | WASM vs V8 | Native vs V8 |
|---|---|---|---|---|---|---|
| mul | 64 | 6 | 54 | 49 | 0.11× | 0.12× |
| mul | 256 | 70 | 106 | 56 | 0.67× | 1.26× |
| mul | 1024 | 781 | 841 | 180 | 0.93× | 4.34× |
| mul | 4096 | 5830 | 10026 | 3715 | 0.58× | 1.57× |
| mul | 16384 | 42686 | 129599 | 31306 | 0.33× | 1.36× |
| mul | 65536 | 549827 | 638434 | 242264 | 0.86× | 2.27× |
| div | 64 | 94 | 124 | 43 | 0.76× | 2.21× |
| div | 256 | 321 | 227 | 132 | 1.41× | 2.43× |
| div | 1024 | 1491 | 2164 | 417 | 0.69× | 3.58× |
| div | 4096 | 27818 | 30585 | 4900 | 0.91× | 5.68× |
| div | 16384 | 241419 | 366202 | 68821 | 0.66× | 3.51× |
| div | 65536 | 2197822 | 7303670 | 1351962 | 0.30× | 1.63× |
| gcd | 64 | 1146 | 205 | 174 | 5.59× | 6.59× |
| gcd | 256 | 10280 | 4802 | 2851 | 2.14× | 3.61× |
| gcd | 1024 | 76416 | 29721 | 11801 | 2.57× | 6.48× |
| gcd | 4096 | 911476 | 169053 | 130424 | 5.39× | 6.99× |
| gcd | 16384 | 23561529 | 1554386 | 979994 | 15.16× | 24.04× |
| gcd | 65536 | 471018679 | 19546699 | 11344301 | 24.10× | 41.52× |
| mul16 | 64 | 72 | 106 | 55 | 0.67× | 1.30× |
| mul16 | 256 | 599 | 984 | 332 | 0.61× | 1.80× |
| mul16 | 1024 | 8624 | 13746 | 3467 | 0.63× | 2.49× |
| mul16 | 4096 | 81173 | 188193 | 35558 | 0.43× | 2.28× |
| mul16 | 16384 | 913610 | 1130424 | 503849 | 0.81× | 1.81× |
| mul16 | 65536 | 6107217 | 11042106 | 6181354 | 0.55× | 0.99× |

- **`mul16`** is a 16:1 long-by-short product, the shape of CAD's exact signs.
- **Natively,** our build now beats V8's BigInt at every size from 256 bits up, except the largest 16:1 product, which ties (0.99×).
- **In WebAssembly,** 32-bit digits cost about 4× per digit product compared with V8's native 64-bit digits. So multiplication there is about 0.3–0.9× of V8's at large sizes, and the gains on the spike come from:
  - the tiers;
  - setting zero digits aside;
  - our much faster gcd (Lehmer, against TypeScript's Euclid).

## 7. Part 2b: layout and tiers

| Path | Contents |
| --- | --- |
| `crates/rezanova-bigint/src/nat/div.rs` | the division dispatcher: `DivTier`, `choose_div`, zero digits at the bottom of the divisor set aside, and Knuth's Algorithm D (step 1) as the basecase |
| `crates/rezanova-bigint/src/nat/bz.rs` | Burnikel–Ziegler recursive division |
| `crates/rezanova-bigint/src/nat/newton.rs` | the Newton reciprocal and Barrett quotients |
| `crates/rezanova-bigint/src/nat/lehmer.rs` | digit-level Lehmer: `gcd`, the matrix `Matrix` and `reduce` (Lehmer with the matrix tracked) |
| `crates/rezanova-bigint/src/nat/hgcd.rs` | Möller's half-GCD |
| `crates/rezanova-bigint/src/gcd.rs` | the GCD dispatcher (`GcdTier`), the extended GCD on the same matrices with its normalization, and step 1's Euclid kept as the reference |
| `crates/rezanova-bigint/src/radix_dc.rs` | divide-and-conquer decimal conversion (`ConvTier`) |
| `crates/rezanova-bigint/src/nat/toom.rs` | now allocation-free (below) |
| `crates/rezanova-bigint/src/tiers.rs` | gains `div_with`, `gcd_with`, `ext_gcd_with`, `to_decimal_with` and `from_decimal_with` |
| `crates/rezanova-bigint/tests/fast_div.rs`, `fast_gcd.rs`, `fast_radix.rs` | the new tiers through the public API |
| `crates/rezanova-bigint-check` | ops 31–35 (each new tier forced at the top); `TierCase`, which times any tier natively and in WebAssembly |
| `tools/bigint-tune.mjs` | `--set 2b`: the new sweeps and the Toom pairs again, written to `benchmarks/bigint2/tuning-2b-*.json` |
| `tools/spike1/op-bench.mjs` | gains the extended GCD and decimal conversion both ways |

**Division** (`div_rem` on magnitudes):
- **Zero digits first.** For `b = b'·Bˢ`, the quotient is `⌊⌊a/Bˢ⌋/b'⌋` and the remainder takes `a`'s low `s` digits back. Dyadic divisors, frequent in CAD, cost only their nonzero part.
- **The tier** is chosen by the shorter of the divisor and the quotient (`min(bn, an − bn + 1)`), since both recursive tiers pay only when both are long:

| Size | Tier |
| --- | --- |
| one-digit divisor | the single-digit divisor (step 1) |
| below `DIV_BZ` | Knuth's Algorithm D (step 1) |
| from `DIV_BZ` | **Burnikel–Ziegler** ("Fast Recursive Division", 1998): the divisor is padded to `n = j·2ᵏ` digits with `j < DIV_BZ` and normalized; the dividend is taken in `n`-digit blocks from the top; each block is a `2n/n` division, which is two `3n/2n` divisions, each a half-size `2n/n` division and a multiplication, corrected at most twice |
| from `DIV_NEWTON` | **Newton reciprocal and Barrett:** `μ = ⌊B^(2n)/b⌋` by precision doubling (the reciprocal of `b`'s top half, one Newton step, an exact correction); each block's quotient is Barrett's estimate, at most two below, corrected |

**GCD:**
- **Digit-level Lehmer** (the basecase): the cosequence comes from a window of the top `2·LIMB_BITS − 2` bits, with entries below `2^(LIMB_BITS − 1)`, so one digit of `a·u + b·v` fits one signed double-width accumulator.
  - Each step writes into two reused buffers swapped with `u` and `v`, so only Euclid steps allocate.
  - When no quotient agrees, a result would be negative, or the pair would not strictly shrink, a plain Euclid step runs instead, so the loop always ends (§11).
  - The cosequence runs in the digit size's double-width word: 64 bits for 32-bit digits, so WebAssembly needs no 128-bit arithmetic. It takes quotients below 3 by subtraction (about 58% of them, by the Gauss–Kuzmin law), and checks the second bound from the first remainder instead of dividing again. The caps on the window and the entries keep plain arithmetic from overflowing. A first version used 128-bit arithmetic with checked products and was up to 30% slower than step 1's Lehmer in WebAssembly below 4,096 bits; this one is 2.9–4.4× faster than part 2a's `gcd` there, and 1.6–3.3× natively from 256 bits (interleaved A/B on the op bench's operands).
- **`reduce`:** the same steps with the matrix tracked: `(u, v)ᵀ = M·(u′, v′)ᵀ` with `M` non-negative and of determinant ±1, its entries also updated in reused buffers.
- **Möller's half-GCD** ("On Schönhage's algorithm and subquadratic integer gcd computation", 2008), in GMP's recursive shape: reduce the top halves recursively, apply the matrix to the full numbers, take one Euclid step, then reduce the new top parts recursively. The result has about half the digits.
  - Every matrix is applied only if the full numbers come out non-negative and in order; otherwise it is skipped and a Euclid step makes progress. So the GCD is exact whatever the top parts show.
  - It recurses from `GCDEXT_HGCD` digits; below that it is `reduce`. Both weigh Lehmer with a tracked matrix against a split.
- **`gcd`:** half-GCD steps while the smaller operand has at least `GCD_HGCD` digits, each followed by one Euclid step, then Lehmer.
- **`ext_gcd`:** the total matrix is tracked (Lehmer's `reduce` below `GCDEXT_HGCD`, half-GCD steps above), and a Bézout pair is read from its inverse.
  - **Normalization:** Bézout pairs are `(s + k·b/g, t − k·a/g)`. Euclid's pair (step 1) is the unique one with `|s| < (b/g)/2` once `b/g > 2`, so the pair is reduced to it.
  - When `b/g ≤ 2` or an operand is zero, step 1's Euclid runs.
  - So `ext_gcd`, and `mod_inverse` built on it, return step 1's results bit for bit.

**Decimal conversion** (both directions in chunks of `CHUNK_DIGITS` decimal digits, one machine digit's worth: 19 for 64-bit digits, 9 for 32-bit):
- **Powers:** `Pᵢ = C^(2ⁱ)` with `C = 10^CHUNK_DIGITS`, built per call by squaring.
- **Out (`Display`), from `CONV_DC_OUT` digits:** divide by a power about half the value's length; write the remainder as exactly `2ⁱ` chunks (zero-padded) by splitting again; write the quotient as the leading chunks. Divisions use the fast division, so the powers' zero digits are set aside too.
- **In (`FromStr`), from `CONV_DC_IN` chunks:** split so the lower part has exactly `2ⁱ` chunks; the value is `high·Pᵢ + low` on the fast multiplication.
- **Basecase:** the word-at-a-time loops of step 1.

**Allocation-free Toom:**
- Toom-3 and its squaring, Toom-32 and Toom-42 keep every temporary in the top-level call's scratch buffer:
  - the values at the points in `k + 1`-digit slices;
  - the point products in `2k + 2`-digit slices with a sign flag, interpolated in place;
  - `r(0)` and `r(∞)` written straight into the output, with the middle coefficients added there last.
- The formulas are unchanged.
- `scratch_len(n)` now covers whichever Karatsuba or Toom tier runs below a product: each level on `m` digits takes at most `12·⌈m/2⌉ + 12` digits and passes operands of at most `⌈m/2⌉ + 1` digits down.

## 8. Part 2b thresholds

**Method:** as in part 2a (§4): interleaved paired sweeps, two passes, WebAssembly from Chromium checked against Node, native from native. `node tools/bigint-tune.mjs --set 2b` writes `benchmarks/bigint2/tuning-2b-*.json`, with pass 1 kept as `tuning-2b-pass1-*.json`. What 2b adds:
- **Sweeps:**
  - division `2n/n`, by divisor length;
  - GCD and extended GCD of equal lengths;
  - decimal output by the value's digits, and decimal input by chunks;
  - the Toom pairs and the transform again, after the allocation-free rewrite.
- **Forced splits:** a recursive tier forced at the top splits there even below its crossover (Burnikel–Ziegler pads to an even block; the half-GCD recurses once), with deeper levels following the crossovers. So a sweep compares a split against the basecase, not the basecase with itself.
- **`NEVER`:** a tier never ahead of the tier below it in the measured range gets `NEVER` (`usize::MAX`) and is never chosen. Part 2a gave such tiers the transform's threshold. It stays reachable through `tiers` and is still tested.
- **Re-measures:**
  - After the Lehmer cosequence was sped up (§7), both GCD sweeps were measured again, both passes, on all three targets (`--only`, which merges them into the set's files and records the re-measure under `remeasured`). The Lehmer change does not touch the other sweeps.
  - Pass 2's Node check first ran on Node 22.23.5 (the session's default `node`) and was repeated on Node 24.22.3, part 2a's version, from the same build. Pass 1's Node check stays on Node 22; it only fed provisional constants, and WebAssembly takes Chromium's.
- **The rule's largest size:** the tuner never forgave a dip at the largest size, contrary to its stated rule ("one later dip within 5%"). 2b fixes this. Under the fixed rule, three part-2a sweeps would have read differently (Chromium Toom-32 451, native Toom-3 squaring 929, native Toom-42 231). All three constants are re-measured here, so the 2a records stay as they were.

| Crossover (digits) | WebAssembly, 32-bit digits (Chromium; Node) | Native, 64-bit digits | Part 2a (WebAssembly / native) |
| --- | --- | --- | --- |
| `MUL_TOOM3` | 380 (380) | 380 | 475 / 475 |
| `SQR_TOOM3` | 304 (194) | 155 | 594 / not chosen |
| `MUL_TOOM32` | 30 (30) | 881 | 289 / 60 |
| `MUL_TOOM42` | 94 (118) | not chosen | 289 / not chosen |
| `MUL_NTT` | 7,384 (7,384) | not chosen (note 1) | 7,384 / 20,262 |
| `SQR_NTT` | 7,384 (7,384) | not chosen (note 1) | 7,384 / 20,262 |
| `DIV_BZ` | 95 (95) | 95 | — |
| `DIV_NEWTON` | not chosen (not chosen) | not chosen | — |
| `GCD_HGCD` | not chosen (not chosen) | not chosen | — |
| `GCDEXT_HGCD` | 364 (291) | 711 | — |
| `CONV_DC_OUT` | 25 (31) | 25 | — |
| `CONV_DC_IN` (chunks) | 31 (31) | 31 | — |

`MUL_KARATSUBA`, `SQR_KARATSUBA` and `MUL_BLOCK` keep their part-2a values.

**Notes:**
1. **The native transform.** Toom-3 stays 3.4–20× faster than the transform natively up to 28,367 digits. Part 2a's native crossover (20,262) did not come from the transform winning: at that size Toom-3's own sub-products crossed the pass-1 transform threshold, and Toom-3's time jumped 8.5× in one step (`tuning-native.json`). In WebAssembly the crossover is real and unchanged (7,384).
2. **Newton division** stays at 0.39–0.45× of Burnikel–Ziegler natively over the whole range. In WebAssembly it rises from 0.44× to 0.59× at 28,367 digits in Chromium (0.44× to 0.67× in Node) as the transform takes over its products. It needs transform-sized products throughout to pay, so its crossover lies past the range.
3. **The half-GCD for plain `gcd`** stays below Lehmer: natively 0.50–0.84× (0.84 at 3,391 digits), in Chromium 0.34–0.78×, in Node 0.32–0.71×. Lehmer for `gcd` tracks no matrix, so per step it costs about half of the half-GCD's basecase. For the extended GCD, where Lehmer tracks the matrix too, the half-GCD pays from 364 digits in WebAssembly and 711 natively, reaching 1.58× (Chromium) and 1.35× (native) at 3,391 digits.
4. **The Toom tiers** after the allocation-free rewrite: an interleaved A/B of the old and new builds (natively, 32-bit digits) gave 1.04–1.37× for the Toom tiers; with 64-bit digits the difference was within noise. Toom-3 now starts at 380 digits instead of 475 in both builds, and Toom-42 from 94 in WebAssembly. These tiers sit within a few percent of the tier below over long stretches, so their crossovers move with the noise between passes.
5. **The extended GCD's crossover** is also the half-GCD's recursion threshold. Both weigh Lehmer with a tracked matrix against a split. It fell from 364 to 233 (WebAssembly) and from 1,389 to 711 (native) in the re-measure's first pass, then settled at 364 and 711. The half-GCD's basecase gains from the faster cosequence as much as Lehmer does.
6. **Conversion** pays early: from 95 digits on, divide-and-conquer output is 2.0–5.3× faster than the chunked loop up to 889 digits, and input 1.6–6.4× up to 1,736 chunks, on every target.

## 9. Part 2b evidence

- **Unit tests** (both digit sizes), 33 in `rezanova-bigint`:
  - each division tier, forced and not, against Knuth, for quotients from one digit to five times the divisor;
  - exact reciprocals;
  - zero digits at the bottom of the divisor;
  - digit-level Lehmer against Euclid, including common factors and consecutive Fibonacci numbers;
  - the half-GCD's matrix rebuilding its inputs and halving them, forced and not;
  - every GCD tier against step 1's Euclid, `gcd` and `ext_gcd`, with signs, both orders, common factors, divisors, powers of two, consecutive values and Fibonacci pairs;
  - conversion round trips around every power of ten the splits use, with zero runs;
  - the allocation-free Toom tiers against the basecase at every shape.
- **`tests/fast_div.rs`, `fast_gcd.rs`, `fast_radix.rs`:** the tiers through the public API, at each crossover and one digit either side (or a fixed size where a tier is never chosen), against each other, step 1's oracles and the dispatcher. Their large sizes run optimized for both digit sizes in `test:rust-core`, with `fast_mul.rs`.
- **WebAssembly against BigInt:** 146,949 checks.
  - Every new tier forced at the top, and the dispatcher, at each crossover ±1 digit: division against `/` and `%` (with dyadic divisors), the GCD and extended GCD against reference Euclid functions, conversion against `toString` and `BigInt(text)`.
  - `ext_gcd` must now equal Euclid's pair exactly on every random case, not only satisfy Bézout.
- **Spike parity:** all 14 SPIKE1 cases byte-identical to TypeScript, natively for both digit sizes and in the WebAssembly build.
- **The normalization's premise** (§7): on every pair below 400 with `b/g > 2`, Euclid's `s` has `2|s| < b/g`, so the reduced pair is unique.

## 10. Part 2b results

**The SPIKE1 CAD checkpoint passes on both engines after part 2b:** CAD is **1.76×** on Chromium (1.65× after 2a) and **2.65×** on Node (2.47×). Every kernel is at least 1.5×. Gröbner roughly doubled (6.85× on Chromium, 10.35× on Node) with the faster `gcd`.

**Setup:**
- Same protocol and machine as W0A-2 and part 2a: Chromium 158.0.8127.36 and Node v24.22.3 (V8 13.6.233.17-node.63), engines interleaved per case, then the op bench.
- The files are `benchmarks/spike1/results-{node,chromium,native,ops}-bigint2b.json`. `node tools/spike1/report.mjs --compare bigint2b` prints the baseline against them.
- **Superseded runs:**
  - A first re-measure ran Node 22 (the session's default `node`, not part 2a's Node 24). It and its op bench were discarded.
  - Its Chromium leg predates the faster Lehmer cosequence (§7) and was re-run too.

### 10.1 Checkpoint (speed-up of WebAssembly with crossing over TypeScript; geometric mean over medium and heavy cases)

| Kernel | Node (baseline) | Node (2a) | Node (2b) | Chromium (baseline) | Chromium (2a) | Chromium (2b) |
|---|---|---|---|---|---|---|
| factor | 2.49× pass | 2.43× pass | 2.59× pass | 2.22× pass | 2.18× pass | 2.42× pass |
| cad | 1.67× pass | 2.47× pass | 2.65× pass | 1.18× **below gate** | 1.65× pass | 1.76× pass |
| groebner | 5.39× pass | 4.81× pass | 10.35× pass | 3.36× pass | 3.49× pass | 6.85× pass |

### 10.2 Per case (TypeScript median / WebAssembly-with-crossing median, ms)

| Case | Node (2a) | Node (2b) | Chromium (2a) | Chromium (2b) |
|---|---|---|---|---|
| factor-small | 16.3 / 6.60 = 2.47× | 14.7 / 6.16 = 2.38× | 13.7 / 6.50 = 2.11× | 16.1 / 7.60 = 2.12× |
| factor-medium | 153 / 65.7 = 2.33× | 158 / 62.1 = 2.54× | 126 / 61.7 = 2.05× | 128 / 61.4 = 2.08× |
| factor-heavy | 802 / 316 = 2.54× | 825 / 311 = 2.65× | 742 / 318 = 2.33× | 746 / 265 = 2.81× |
| factor-stress-s4 | 7.90 / 2.94 = 2.68× | 8.06 / 2.99 = 2.70× | 6.80 / 3.10 = 2.19× | 8.80 / 4.20 = 2.10× |
| factor-stress-s5 | 2337 / 1548 = 1.51× | 2608 / 1525 = 1.71× | 1543 / 1680 = 0.92× | 1632 / 1642 = 0.99× |
| cad-small | 18.7 / 7.52 = 2.48× | 18.6 / 7.12 = 2.62× | 14.8 / 7.40 = 2.00× | 14.6 / 7.40 = 1.97× |
| cad-small-zero | 112 / 47.8 = 2.35× | 113 / 48.9 = 2.31× | 58.6 / 48.7 = 1.20× | 54.5 / 46.9 = 1.16× |
| cad-medium | 250 / 68.6 = 3.64× | 205 / 50.5 = 4.06× | 192 / 56.6 = 3.39× | 131 / 42.2 = 3.11× |
| cad-medium-zero | 1089 / 650 = 1.68× | 1297 / 858 = 1.51× | 609 / 784 = 0.78× | 584 / 781 = 0.75× |
| cad-heavy | 1999 / 404 = 4.95× | 2006 / 331 = 6.06× | 1787 / 431 = 4.14× | 1885 / 292 = 6.46× |
| cad-heavy-zero | 2606 / 2120 = 1.23× | 2956 / 2243 = 1.32× | 1430 / 2103 = 0.68× | 1438 / 2252 = 0.64× |
| groebner-small | 2.82 / 1.18 = 2.39× | 3.06 / 1.20 = 2.55× | 2.30 / 1.00 = 2.30× | 2.10 / 1.00 = 2.10× |
| groebner-medium | 369 / 79.9 = 4.62× | 341 / 43.4 = 7.86× | 199 / 76.3 = 2.60× | 197 / 36.2 = 5.44× |
| groebner-heavy | 2299 / 460 = 5.00× | 2588 / 190 = 13.65× | 1543 / 330 = 4.68× | 1655 / 192 = 8.63× |

**Reading the tables:**
- **Gröbner** gains most: its rational coefficients are normalized by `gcd` all the time, and `gcd` is now 2.9–4.4× faster than after part 2a in WebAssembly (interleaved A/B of the two builds: gröbner-medium 1.82×).
- **The ordinary CAD cases** gain too: cad-heavy goes from 4.14× to 6.46× on Chromium.
- **The CAD exact-zero cases are unchanged.** An interleaved A/B of the 2a and 2b builds in one process gives 2b 1.02–1.06× faster on all three. They remain long-by-short multiplication on the exact-sign path, below parity on Chromium (0.64–0.75×), and are W0A-6 SIGNREFINE1's to close.
- **The stress case S₅** (reported, not gated): 1.71× on Node and 0.99× on Chromium (2a: 1.51× and 0.92×).
- **Single cases drift about ±20%** on this machine between runs, and Node's TypeScript times moved by that much between the 2a and 2b runs. The interleaved A/Bs are the sharper comparison.

### 10.3 Native, and the operations by size

| Case | Native median / p95 ms | n | Peak heap | Peak RSS | vs TS on Node | vs WASM on Node |
|---|---|---|---|---|---|---|
| factor-small | 3.82 / 5.10 | 21 | 38 KiB | 3.1 MiB | 3.84× | 1.60× |
| factor-medium | 49.7 / 52.4 | 21 | 246 KiB | 3.4 MiB | 3.17× | 1.25× |
| factor-heavy | 244 / 265 | 11 | 845 KiB | 4.0 MiB | 3.38× | 1.31× |
| factor-stress-s4 | 1.75 / 1.82 | 21 | 22 KiB | 3.0 MiB | 4.61× | 1.66× |
| factor-stress-s5 | 985 / 1236 | 5 | 79 KiB | 3.2 MiB | 2.65× | 1.66× |
| cad-small | 5.43 / 5.82 | 21 | 30 KiB | 3.1 MiB | 3.43× | 1.30× |
| cad-small-zero | 21.5 / 21.7 | 21 | 21 KiB | 3.2 MiB | 5.26× | 2.24× |
| cad-medium | 21.4 / 26.7 | 21 | 140 KiB | 3.4 MiB | 9.57× | 2.41× |
| cad-medium-zero | 255 / 302 | 11 | 44 KiB | 3.2 MiB | 5.09× | 3.25× |
| cad-heavy | 217 / 219 | 11 | 471 KiB | 3.9 MiB | 9.26× | 1.75× |
| cad-heavy-zero | 727 / 851 | 11 | 64 KiB | 3.2 MiB | 4.07× | 2.83× |
| groebner-small | 0.39 / 0.48 | 21 | 24 KiB | 3.0 MiB | 7.91× | 2.82× |
| groebner-medium | 43.1 / 43.5 | 21 | 106 KiB | 3.3 MiB | 7.91× | 1.00× |
| groebner-heavy | 122 / 189 | 11 | 191 KiB | 3.5 MiB | 21.19× | 1.59× |

Native single runs drift as much as the others. Alternating the 2a and 2b native builds on factor-medium, cad-heavy and gröbner-medium showed no slowdown (cad-heavy 147–155 ms against 168–211 ms for 2a).

| Operation | Bits | V8 BigInt | WASM (32-bit digits) | Native (64-bit digits) | WASM vs V8 | Native vs V8 |
|---|---|---|---|---|---|---|
| mul | 64 | 9 | 71 | 42 | 0.13× | 0.22× |
| mul | 256 | 87 | 116 | 48 | 0.76× | 1.82× |
| mul | 1024 | 624 | 888 | 215 | 0.70× | 2.90× |
| mul | 4096 | 6802 | 9653 | 3258 | 0.70× | 2.09× |
| mul | 16384 | 65229 | 82220 | 28423 | 0.79× | 2.29× |
| mul | 65536 | 622347 | 574522 | 232123 | 1.08× | 2.68× |
| div | 64 | 73 | 101 | 48 | 0.72× | 1.50× |
| div | 256 | 248 | 347 | 129 | 0.71× | 1.92× |
| div | 1024 | 1610 | 2045 | 557 | 0.79× | 2.89× |
| div | 4096 | 24424 | 29765 | 5423 | 0.82× | 4.50× |
| div | 16384 | 252584 | 231294 | 90601 | 1.09× | 2.79× |
| div | 65536 | 2023886 | 1834921 | 628281 | 1.10× | 3.22× |
| gcd | 64 | 928 | 154 | 160 | 6.02× | 5.81× |
| gcd | 256 | 12433 | 1211 | 1707 | 10.27× | 7.29× |
| gcd | 1024 | 118846 | 5793 | 7557 | 20.51× | 15.73× |
| gcd | 4096 | 956020 | 33560 | 43023 | 28.49× | 22.22× |
| gcd | 16384 | 22738872 | 462435 | 295832 | 49.17× | 76.86× |
| gcd | 65536 | 524362161 | 6276608 | 2943327 | 83.54× | 178.15× |
| mul16 | 64 | 75 | 146 | 73 | 0.52× | 1.03× |
| mul16 | 256 | 744 | 862 | 350 | 0.86× | 2.13× |
| mul16 | 1024 | 8582 | 18429 | 3425 | 0.47× | 2.51× |
| mul16 | 4096 | 118447 | 133743 | 42328 | 0.89× | 2.80× |
| mul16 | 16384 | 1360133 | 1384535 | 638794 | 0.98× | 2.13× |
| mul16 | 65536 | 7753146 | 11378747 | 3750398 | 0.68× | 2.07× |
| xgcd | 64 | 4375 | 3123 | 2061 | 1.40× | 2.12× |
| xgcd | 256 | 30053 | 4763 | 3692 | 6.31× | 8.14× |
| xgcd | 1024 | 165711 | 19577 | 12242 | 8.46× | 13.54× |
| xgcd | 4096 | 1536200 | 188514 | 68995 | 8.15× | 22.27× |
| xgcd | 16384 | 37387288 | 2421954 | 561522 | 15.44× | 66.58× |
| xgcd | 65536 | 667085385 | 24576343 | 4704415 | 27.14× | 141.80× |
| tostr | 64 | 59 | 205 | 96 | 0.29× | 0.61× |
| tostr | 256 | 394 | 864 | 277 | 0.46× | 1.42× |
| tostr | 1024 | 2822 | 6216 | 1448 | 0.45× | 1.95× |
| tostr | 4096 | 30511 | 25072 | 7451 | 1.22× | 4.10× |
| tostr | 16384 | 225548 | 248568 | 59190 | 0.91× | 3.81× |
| tostr | 65536 | 1984865 | 2371271 | 570480 | 0.84× | 3.48× |
| parse | 64 | 91 | 202 | 70 | 0.45× | 1.30× |
| parse | 256 | 158 | 633 | 229 | 0.25× | 0.69× |
| parse | 1024 | 651 | 2553 | 1051 | 0.26× | 0.62× |
| parse | 4096 | 4099 | 23882 | 8129 | 0.17× | 0.50× |
| parse | 16384 | 41059 | 170485 | 56641 | 0.24× | 0.72× |
| parse | 65536 | 723421 | 1266480 | 438566 | 0.57× | 1.65× |

- **`xgcd`, `tostr` and `parse`** are new in part 2b: the extended GCD (V8 runs extended Euclid with `/` and `*`), decimal text out (`toString`) and in (`BigInt(text)`).
- **Division** in WebAssembly is now 0.71–1.10× of V8's across sizes. At 65,536 bits it was 0.30× after part 2a; Burnikel–Ziegler brings it to 1.10×.
- **GCD** in WebAssembly is 6–84× V8's Euclid, and the extended GCD 1.4–27×.
- **Decimal text in WebAssembly** stays below V8's: output 0.29–1.22×, input 0.17–0.57×. V8's conversions are subquadratic and run on 64-bit digits. Ours are now subquadratic too (2–6× faster than the chunked loops past 100 digits), but 32-bit digits cost about 4× per digit product. Conversion is not on the engine's hot paths.

## 11. Mutation checks

Each mutation below was applied alone, then reverted. Each one fails the unit tests (part 2a's three, then part 2b's seven):

| Mutation | Unit tests failing |
| --- | --- |
| Bodrato's step `r₃ = (r₂ − r₃)/2 + 2r(∞)` changed to `+ 4r(∞)` | 2 of 19 |
| Garner's constant `p₁⁻¹ mod p₂` off by one | 5 of 19 |
| Karatsuba's middle sign flipped (`sa == sb` changed to `sa != sb`) | 5 of 19 |
| Burnikel–Ziegler: a correction step leaves the quotient undecremented | 4 of 33 |
| Half-GCD: the two matrices composed in the wrong order | 3 of 33 |
| Conversion: one padding chunk too many | 2 of 33 |
| Allocation-free Toom-3: `2r(∞)` changed to `4r(∞)` | 4 of 33 |
| Extended GCD normalization: the wrong half of `b/g` | 3 of 33 |
| Lehmer: the carry between digits dropped | 7 of 33 |
| Division: the remainder loses the divisor's zero digits | 8 of 33 |

The Lehmer mutation first made the tests hang: a corrupted step could be accepted without shrinking the pair. A Lehmer step is now kept only if the pair strictly shrinks (Euclid's own steps always do), so the loops end whatever the window shows. The guard costs nothing measurable.

## 12. Not in part 2b

- **Part 2c:** the WebAssembly SIMD build, built and measured in §13–§18.
- **Tiers never chosen in the measured range** (`NEVER`, §8): Newton division, the half-GCD for plain `gcd`, and natively the transform and Toom-42. They are kept, tested, and reachable through `tiers`. Newton needs transform-sized products throughout to pay.
- **W0A-6 SIGNREFINE1:** the CAD exact-zero cases are unchanged by part 2b and stay below parity on Chromium (0.64–0.75×).

## 13. Part 2c: the SIMD build

**The gate check** (decision, §1): with `-C target-feature=+simd128`, the `core::arch::wasm32` lane constructors, widening multiplies (`u64x2_extmul_*`), adds, shifts, shuffles and lane extracts are safe functions, and they compile under `forbid(unsafe_code)` with the pinned 1.100.1. Only raw-pointer loads and stores (`v128_load`, `v128_store`) are `unsafe`. The kernels build lanes from digits and read them back by lane, so the crate stays `unsafe`-free and nothing had to be asked.

**Two builds:**
- **Plain:** as before.
- **SIMD:** the same crates with `RUSTFLAGS="-C target-feature=+simd128"`, built into `crates/target/simd/` so the two builds do not rebuild each other. SIMD code is gated by `cfg(all(target_arch = "wasm32", target_feature = "simd128"))`. `tools/wasm-builds.mjs` holds the build environment and the module paths for every tool.
- **Results are identical** in both builds: the SIMD build only runs the transform's arithmetic four lanes at a time.

| Path | Contents |
| --- | --- |
| `crates/rezanova-bigint/src/nat/lanes.rs` | `U32x4`: the few lane operations the four-lane transform uses, as `wasm32` intrinsics in the SIMD build and as a scalar stand-in with the same lane semantics in native `limb32` unit tests |
| `crates/rezanova-bigint/src/nat/ntt.rs` | `mod vector`: the Montgomery butterflies, pointwise products and scaling four lanes at a time; `mul_into_with` and `sqr_into_with` choose the scalar or the four-lane transform |
| `crates/rezanova-bigint/src/nat/mul.rs` | `Tier::NttSimd` (code 7), refused outside the SIMD build; the SIMD build's transform tier |
| `crates/rezanova-bigint/src/nat/thresholds.rs` | a third set, for the SIMD build (§15) |
| `crates/rezanova-bigint/src/tiers.rs` | `ALL` gains `Tier::NttSimd`; `SIMD_BUILD` |
| `crates/rezanova-bigint-check` | op 36: which build this is, and how many multiplication tiers it names |
| `tools/wasm-builds.mjs` | the two builds' environments and module paths; `--wasm plain\|simd`; the Node guard |
| `tools/spike1/page/wasm-runner.mjs` | `pickBuild()`: `WebAssembly.validate` on a minimal SIMD probe module (`i8x16.popcnt` of a splat) |
| `tools/spike1/*` | `build.mjs` builds `rezanova_spike.wasm` and `rezanova_spike.simd.wasm`; the Node child, the bench worker and the op bench load the build `pickBuild()` chooses (or `--wasm`), and record it as `wasmBuild` |
| `tools/bigint-tune.mjs` | `--wasm simd`; sets `2c-keep` and `2c` |
| `tools/bigint-wasm-check.mjs`, `tools/run-rust-core.mjs` | the BigInt check and spike parity on both modules; clippy for the SIMD build |

**Loading** is chosen once, at load time, by validating the probe module. Only the spike harness and the checks load the builds; the product's loader comes with W0C.

**The Node guard:** `bigint-tune.mjs`, `spike1/run-node.mjs` and `spike1/op-bench.mjs` refuse to time unless Node's major version matches `package.json`'s `engines` (24). Part 2b's first re-measure ran on the session's default Node 22 by mistake.

## 14. Part 2c: the kernels, kept or dropped

Three kernels were built (decision, §1), each tested against the scalar one at every shape:
- **The multiplication basecase,** by product scanning. For each block of four output columns, every row adds a row digit times four consecutive digits of the other operand. Products are split into their 32-bit halves and summed in 64-bit lanes held in locals, and one carry pass turns the column sums into digits. No column sum can overflow.
- **The squaring basecase:** the same over the triangle `i < j`, the sums doubled, the diagonal squares added.
- **The transform's butterflies:** the Montgomery butterflies of all three primes, the pointwise products and the final scaling, four residues at a time. The Montgomery product is two 32-bit lane multiplies (`m = a·b·(−p⁻¹)` modulo 2³²), four widening multiplies, a shuffle of the high words and a lane minimum for the conditional subtraction.

**The keep rule** (decision, §1): each kernel against the scalar one at the sizes where it would be chosen, interleaved in one page, in Chromium and in Node. It stays if its median ratio there is at least 1.15 on both. `node tools/bigint-tune.mjs --set 2c-keep --wasm simd node chromium` wrote `benchmarks/bigint2/tuning-2c-keep-*.json`.

| Kernel | Sizes where it would be chosen (digits) | Node 24 | Chromium | Verdict |
| --- | --- | --- | --- | --- |
| Multiplication basecase, balanced | 4–25 (below `MUL_KARATSUBA` = 31) | 0.61× (0.57–0.72) | 0.61× (0.49–0.73) | dropped |
| Multiplication basecase, 8:1 | 4–25 | 0.52× (0.39–0.80) | 0.57× (0.32–0.75) | dropped |
| Squaring basecase | 4–76 (below `SQR_KARATSUBA` = 95) | 0.66× (0.59–0.81) | 0.64× (0.59–0.83) | dropped |
| Transform, products | 7,384–28,367 (from `MUL_NTT`) | 1.55× (1.43–1.57) | 1.90× (1.77–1.96) | **kept** |
| Transform, squares | 7,384–28,367 (from `SQR_NTT`) | 1.57× (1.52–1.78) | 1.75× (1.70–1.80) | **kept** |

Medians, with the range over those sizes in brackets. The basecase kernels reach parity only from about 150–190 digits (squares barely), where Karatsuba and Toom run instead; at 128 and 256 digits they were also 0.77–0.92× of Karatsuba in Node. The transform kernel is ahead at every measured size from 256 digits (1.31–1.96×). Since the transform runs only from `MUL_NTT`, the SIMD build always runs it four lanes at a time, with no crossover of its own.

**Why the basecase lost.** In WebAssembly with 32-bit digits, the scalar basecase costs about one 64-bit multiply and two adds per digit product. The SIMD kernel makes two products per widening multiply, but it pays to build lanes from digits (raw-pointer loads would need `unsafe`), to split each product into halves, to keep four accumulators, and to extract the column sums. That is more work per product than it saves. Three redesigns gave 0.55–0.81× in Node before the sweeps. The transform gains because each scalar residue product is three multiplies and a correction, and four consecutive residues fill the four lanes directly, with no splitting into halves.

**What the compiler does to lane code** (found while building the kernels; each was confirmed in the emitted WebAssembly):
1. A widening multiply whose multiplicand is a known splat, or loop-invariant, is rewritten as two extends and a 64-bit lane multiply (`i64x2.mul`), which V8 emulates slowly on x64. Passing the multiplicand through `core::hint::black_box` inside the loop keeps the widening multiply. The transform does this for `p` and the scaling constant.
2. A four-lane vector whose halves feed `extmul_low` and `extmul_high` separately is loaded as lane pairs, and the high multiply is again rewritten as `i64x2.mul`. The basecase used two two-lane vectors, each through the low multiply only.
3. Closures taking `&mut` accumulators are outlined, and the accumulators spill to memory. Inline loops keep them in locals.

The dropped kernels' code was removed: `nat/simd.rs`, `Tier::Simd` (which moved the four-lane transform from code 8 to code 7), the constants `MUL_SIMD`, `SQR_SIMD` and `NTT_SIMD`, the lane operations only they used, and their sweeps in the tuner. Their sweeps stay in `tuning-2c-keep-*.json`, recorded under the old tier names.

## 15. Part 2c thresholds

**Method:** as in parts 2a and 2b (§4, §8). `node tools/bigint-tune.mjs --set 2c --wasm simd node chromium` runs every 2a and 2b sweep in the SIMD module, in two passes, with Chromium deciding and Node checking. The transform crossovers are measured against the four-lane transform the SIMD build runs. The results are in `benchmarks/bigint2/tuning-2c-*.json`, with pass 1 kept as `tuning-2c-pass1-*.json`. The plain WebAssembly and native sets stay as part 2b measured them.

**What the SIMD build ships** (user decision, 2026-12-02, after the measurements below):
- **The transform crossovers** come from its own sweeps.
- **Every other constant** is the plain build's, because those tiers run the same scalar code.
- **Why:** with its own constants for those tiers, the CAD exact-zero cases took 8–14% longer in the SIMD build than in the plain build (§17). With the plain constants, every SPIKE1 case is at parity.

| Crossover (digits) | SIMD build ships | Its own sweeps, pass 2 (Chromium; Node) | Plain WebAssembly build |
| --- | --- | --- | --- |
| `MUL_KARATSUBA` | 31 | 61 (39) | 31 |
| `SQR_KARATSUBA` | 95 | 76 (76) | 95 |
| `MUL_TOOM3` | 380 | 380 (743) | 380 |
| `SQR_TOOM3` | 304 | 304 (243) | 304 |
| `MUL_BLOCK` | 39 | 95 (61) | 39 |
| `MUL_TOOM32` | 30 | 705 (38), re-measured (note 2) | 30 |
| `MUL_TOOM42` | 94 | 118 (881) | 94 |
| `MUL_NTT` | **1,922** | 1,922 (3,767) | 7,384 |
| `SQR_NTT` | **1,922** | 1,922 (3,767) | 7,384 |
| `DIV_BZ` | 95 | 95 (95) | 95 |
| `DIV_NEWTON` | not chosen | not chosen (not chosen) | not chosen |
| `GCD_HGCD` | not chosen | not chosen (not chosen) | not chosen |
| `GCDEXT_HGCD` | 364 | 364 (291) | 364 |
| `CONV_DC_OUT` | 25 | 20 (31) | 25 |
| `CONV_DC_IN` (chunks) | 31 | 31 (31) | 31 |

**Notes:**
1. **The transform** pays from 1,922 digits in the SIMD build, a quarter of the plain build's 7,384. Past the crossover its lead over Toom-3 alternates with how well a size fills the transform's power-of-two length. In Chromium it is 1.18× at 1,922, 1.06× at 2,691, 1.54× at 3,767, and 1.2–2.4× from 5,274 to 28,367 digits. Node's rule gives 3,767 (0.88 at 2,691).
2. **Toom-32.** Pass 1's Chromium crossover (1,101) came from one dip: 0.91 at 881, in a sweep otherwise at 0.98–1.24.
   - Compiled into pass 2, it kept Toom-32 out of block splitting's own sub-products below 1,101 digits, so pass 2 measured Toom-32 1.8–3.8× ahead there on both engines.
   - The sweep was re-measured with 38 compiled in (`--only`, recorded under `remeasured`). Toom-32 is 1.01–1.20× ahead from 30 digits (Chromium) and 38 (Node) up to 185. Above that the two tiers are within noise, since block splitting's pieces also go through Toom-32.
   - Chromium's rule gives 705: it forgives only one of two dips within 5% (0.99 at 564, 0.95 at 1,376).
3. **The scalar tiers below the transform.** Their sweeps in the SIMD build sit within a few percent of parity over long stretches, and their crossovers moved with the noise. For example, Karatsuba is 0.89–1.01× of the basecase from 31 to 61 digits in Chromium, and pass 1 gave 39.
   - Compiled in, those constants made the CAD exact-zero cases take 8–14% longer than in the plain build, in an interleaved A/B (§17). `MUL_BLOCK` (95 against 39) accounts for about two-thirds of it, since those cases are mostly long-by-short products.
   - With the plain constants, the SIMD build is at parity on every case. This is the set the user chose.
4. **Newton division** gains from the faster transform: in Chromium it reaches 0.83× of Burnikel–Ziegler at 20,262 and 28,367 digits (0.59× in the plain build). It is still never ahead in range.

## 16. Part 2c evidence

- **Unit tests** (`limb32`, through the lane stand-in): products and squares by the four-lane transform against the scalar transform, from 1×1 to 1,024×513 digits, in five operand styles, plus a 600-digit all-ones square (the largest residues in every lane).
  - The dropped basecase kernels were tested the same way before removal: every shape up to 40×40 and larger ones, five operand styles, all ones (the largest column sums), and squares up to 80 digits and at the crossovers.
- **WebAssembly against BigInt** on both modules: 146,958 checks of the plain module and 147,132 of the SIMD module.
  - The four-lane transform is forced at the top from 1×1 to 9,000×4,000 digits, products and squares, with signs. The plain module refuses it (status 1).
  - The dispatcher runs it in the SIMD module from `MUL_NTT`, and is checked at each crossover ±1 digit as before.
- **Spike parity:** all 14 SPIKE1 cases byte-identical to TypeScript in both modules, and natively for both digit sizes.
- **`test:rust-core`** builds both modules, runs clippy for the SIMD build (`-D warnings`), and runs the BigInt check and spike parity on both.

## 17. Part 2c results

**The SPIKE1 CAD checkpoint passes with the SIMD build on both engines:** CAD is **1.91×** on Chromium (1.76× after 2b) and **2.61×** on Node (2.65×). Every kernel is at least 1.5×, and W0C can start.

**Setup:**
- Same protocol and machine as part 2b: Chromium 158.0.8127.36 and Node v24.22.3.
- Both runners picked the SIMD build at load time (`wasmBuild: "simd"` in the files).
- The files are `benchmarks/spike1/results-{node,chromium,native,ops}-bigint2c.json`.
- **Superseded run:** a first re-measure with the SIMD build's own constants (§15) is kept as `results-*-bigint2c-ownset.json`.

### 17.1 Checkpoint (speed-up of WebAssembly with crossing over TypeScript; geometric mean over medium and heavy cases)

| Kernel | Node (baseline) | Node (2b) | Node (2c) | Chromium (baseline) | Chromium (2b) | Chromium (2c) |
|---|---|---|---|---|---|---|
| factor | 2.49× pass | 2.59× pass | 2.36× pass | 2.22× pass | 2.42× pass | 2.24× pass |
| cad | 1.67× pass | 2.65× pass | 2.61× pass | 1.18× **below gate** | 1.76× pass | 1.91× pass |
| groebner | 5.39× pass | 10.35× pass | 9.72× pass | 3.36× pass | 6.85× pass | 6.46× pass |

### 17.2 Per case (TypeScript median / WebAssembly-with-crossing median, ms)

| Case | Node (2b) | Node (2c) | Chromium (2b) | Chromium (2c) |
|---|---|---|---|---|
| factor-small | 14.7 / 6.16 = 2.38× | 14.6 / 5.29 = 2.76× | 16.1 / 7.60 = 2.12× | 14.2 / 6.50 = 2.18× |
| factor-medium | 158 / 62.1 = 2.54× | 143 / 62.4 = 2.28× | 128 / 61.4 = 2.08× | 132 / 63.0 = 2.09× |
| factor-heavy | 825 / 311 = 2.65× | 791 / 324 = 2.44× | 746 / 265 = 2.81× | 711 / 295 = 2.41× |
| factor-stress-s4 | 8.06 / 2.99 = 2.70× | 7.87 / 3.09 = 2.55× | 8.80 / 4.20 = 2.10× | 10.1 / 3.90 = 2.59× |
| factor-stress-s5 | 2608 / 1525 = 1.71× | 2134 / 1546 = 1.38× | 1632 / 1642 = 0.99× | 1431 / 1606 = 0.89× |
| cad-small | 18.6 / 7.12 = 2.62× | 18.4 / 7.24 = 2.54× | 14.6 / 7.40 = 1.97× | 12.7 / 6.10 = 2.08× |
| cad-small-zero | 113 / 48.9 = 2.31× | 123 / 48.6 = 2.53× | 54.5 / 46.9 = 1.16× | 55.3 / 41.5 = 1.33× |
| cad-medium | 205 / 50.5 = 4.06× | 133 / 36.0 = 3.69× | 131 / 42.2 = 3.11× | 180 / 49.8 = 3.62× |
| cad-medium-zero | 1297 / 858 = 1.51× | 1155 / 743 = 1.56× | 584 / 781 = 0.75× | 613 / 802 = 0.76× |
| cad-heavy | 2006 / 331 = 6.06× | 1861 / 306 = 6.07× | 1885 / 292 = 6.46× | 2141 / 299 = 7.15× |
| cad-heavy-zero | 2956 / 2243 = 1.32× | 2585 / 1952 = 1.32× | 1438 / 2252 = 0.64× | 1350 / 2004 = 0.67× |
| groebner-small | 3.06 / 1.20 = 2.55× | 2.45 / 0.98 = 2.50× | 2.10 / 1.00 = 2.10× | 2.90 / 1.20 = 2.42× |
| groebner-medium | 341 / 43.4 = 7.86× | 347 / 43.3 = 8.00× | 197 / 36.2 = 5.44× | 152 / 34.4 = 4.42× |
| groebner-heavy | 2588 / 190 = 13.65× | 2175 / 184 = 11.80× | 1655 / 192 = 8.63× | 1621 / 171 = 9.46× |

### 17.3 Interleaved A/B (the sharper comparison)

Single runs drift by about ±20% on this machine, so the builds were also compared in one Node 24 process. The two modules alternate within each round, and the result is the median of the per-round ratios over 21 rounds (31 for Gröbner in the first column). The ratio is the other build's time over the SIMD build's, so above 1 means the SIMD build is faster.

| Case | SIMD, own constants, vs plain | SIMD as shipped vs plain | SIMD as shipped vs part 2b |
|---|---|---|---|
| factor-medium | 0.949 | 0.986 | 0.984 |
| factor-heavy | 0.980 | 1.000 | 0.971 |
| cad-medium | 0.975 | 0.994 | 1.000 |
| cad-heavy | 0.977 | 0.989 | 0.993 |
| cad-small-zero | 0.999 | 0.997 | — |
| cad-medium-zero | **0.878** | 1.024 | 0.979 |
| cad-heavy-zero | **0.927** | 1.021 | 1.018 |
| groebner-medium | 0.978 | 0.979 | 0.972 |
| groebner-heavy | 0.992 | 0.981 | 0.991 |
| factor-stress-s5 | 1.021 | 1.022 | 0.973 |

**Reading the tables:**
- **The spike's numbers stay below the transform's sizes,** so the SIMD build cannot speed its cases up. As shipped, it runs them at 0.98–1.02× of the plain build and 0.97–1.02× of part 2b's build.
- **Two cases are consistently 2–3% slower** (groebner-medium, factor-medium, with quartiles below 1). They run the same scalar code compiled with `simd128` available; the cause was not isolated.
- **The SIMD build's own constants** made the CAD exact-zero cases take 8–14% longer; with `MUL_BLOCK` alone set back to 39, about two-thirds of that went away (§15, note 3). This led to the hybrid set.
- **The checkpoint differences from part 2b** (factor 2.59× → 2.36× on Node, for example) are run-to-run drift: against part 2b's build in one process, the cases are at 0.97–1.02×.
- **The CAD exact-zero cases** are still below parity on Chromium (0.67–0.76×). They stay W0A-6 SIGNREFINE1's to close.
- **The stress case S₅** (reported, not gated): 1.38× on Node and 0.89× on Chromium (part 2b: 1.71× and 0.99×). Against part 2b's build in one process it is 0.973.

### 17.4 Large operations

Where the transform runs, the SIMD build is faster. These are the op bench's loops on the plain and shipped SIMD modules, interleaved in one Node 24 process (median of nine rounds; plain time over SIMD time):

| Operation | 4,096 bits | 16,384 | 65,536 | 131,072 | 262,144 |
|---|---|---|---|---|---|
| `mul` | 0.98 | 0.99 | 1.20 | **1.85** | **1.62** |
| `mul16` (long by short, 16:1) | 1.00 | 0.95 | 1.03 | **1.56** | — |
| `div` (2n by n bits) | — | — | 1.01 | — | 1.26 |
| `xgcd`, `parse` | — | — | 1.02, 1.00 | — | — |

The op bench's own run (`results-ops-bigint2c.json`) runs each build once, and at small sizes it drifts by more than these differences between runs, so the A/B is the comparison. Native code is unchanged by part 2c (the SIMD build is WebAssembly only); its re-measure is in `results-native-bigint2c.json`.

## 18. Mutation checks (part 2c)

Each mutation of the four-lane transform below was applied alone, then reverted. Each one fails both checks:
- the `limb32` unit tests: 1 of 34 fails, the four-lane transform's own test;
- the BigInt check of a SIMD module built with the mutation: forced four-lane products fail against BigInt.

| Mutation | Unit tests failing | SIMD module against BigInt |
| --- | --- | --- |
| Montgomery product: the conditional subtraction dropped | 1 of 34 | fails |
| Twiddles: the four lanes in reverse order | 1 of 34 | fails |
| Montgomery product: the high half taken from the wrong lanes | 1 of 34 | fails |
| Inverse butterfly: the sum and the difference swapped | 1 of 34 | fails |

## 19. Not in part 2c

- **The product's loader:** choosing the build at load time in the app's worker comes with W0C. The spike harness and the checks load both builds now.
- **A SIMD basecase:** measured and dropped (§14).
- **W0A-6 SIGNREFINE1:** the CAD exact-zero cases stay below parity on Chromium (0.67–0.76×).
- **JavaScriptCore:** the user's local run (W0A-2's handoff) picks the build at load time too; the bench page takes `?wasm=plain|simd` to force one.

A summary of both big-integer gates for outside review, including whether SIMD paid off, is in the [big-integer handoff](w0a3-bigint-handoff.md). The [review outcome](w0a3-bigint-review-outcome.md) records what was checked and decided: both builds stay, and Toom-4 comes next (W0A-7 BIGINT3).
