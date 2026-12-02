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

(Filled in from the re-measure: §6.1–6.3.)

## 7. Mutation checks

(Filled in.)

## 8. Not in part 2a

- **Part 2b:** Burnikel–Ziegler division, Möller's half-GCD (gcd and the extended gcd behind the modular inverse), divide-and-conquer decimal conversion, then the final SPIKE1 re-measure.
- **Scratch-based Toom:** a Toom implementation without allocation at each step.
- **WebAssembly SIMD:** not used. Every build is plain integer arithmetic.
