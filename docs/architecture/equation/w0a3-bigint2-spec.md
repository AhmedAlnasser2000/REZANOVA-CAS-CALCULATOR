# W0A-3 BIGINT2 — `rezanova-bigint`, step 2

Date: 2026-12-02. **Part 2a (fast multiplication) is built and measured; part 2b (division, half-GCD, conversion) is planned after it.** This is a gate of the [Phase 2 roadmap](equation-phase2-roadmap.md) and follows [W0A-1 BIGINT1](w0a1-bigint1-spec.md) and [W0A-2 SPIKE1](w0a2-spike1-report.md).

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

## 2. Layout (part 2a)

| Path | Contents |
| --- | --- |
| `crates/rezanova-bigint/src/nat/mul.rs` | the schoolbook basecase (step 1) and the dispatcher: `Tier`, `choose`, `choose_sqr`, `valid`, block splitting, and setting aside zero digits at the bottom |
| `crates/rezanova-bigint/src/nat/karatsuba.rs` | Karatsuba multiplication and squaring, subtractive form, with one scratch buffer per top-level call |
| `crates/rezanova-bigint/src/nat/toom.rs` | Toom-3 and its squaring, Toom-32, Toom-42, and `divexact_by3` |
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
- **Tiers that never win:** a tier that never beat the one below it in range gets the transform's threshold, so it is not chosen.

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
2. Toom-3 sits only a few percent ahead of Karatsuba wherever it is chosen. Its interpolation allocates at every step, unlike Karatsuba's scratch buffer, and a scratch-based Toom is left for later.
3. The NTT pays from 7,384 digits (236 kbit) in WebAssembly and 20,262 (1.3 Mbit) natively.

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
- **Mutation checks:** §7.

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

## 7. Mutation checks

Each mutation below was applied alone, then reverted. Each one fails the unit tests:

| Mutation | Unit tests failing |
| --- | --- |
| Bodrato's step `r₃ = (r₂ − r₃)/2 + 2r(∞)` changed to `+ 4r(∞)` | 2 of 19 |
| Garner's constant `p₁⁻¹ mod p₂` off by one | 5 of 19 |
| Karatsuba's middle sign flipped (`sa == sb` changed to `sa != sb`) | 5 of 19 |

## 8. Not in part 2a

- **Part 2b:** Burnikel–Ziegler division, Möller's half-GCD (gcd and the extended gcd behind the modular inverse), divide-and-conquer decimal conversion, then the final SPIKE1 re-measure.
- **Scratch-based Toom:** a Toom implementation without allocation at each step.
- **WebAssembly SIMD:** not used. Every build is plain integer arithmetic.
