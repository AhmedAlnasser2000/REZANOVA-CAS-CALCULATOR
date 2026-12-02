# W0A-7 BIGINT3 — Toom-4 and the truncated transform

Date: 2026-12-02. **Built and measured.** This gate follows [W0A-3 BIGINT2](w0a3-bigint2-spec.md) and the outside review of it ([review outcome](w0a3-bigint-review-outcome.md)). It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0.

## 1. Decisions

**From the review round** (user, 2026-12-02): Toom-4 comes next, as W0A-7 BIGINT3. The review's other ideas are recorded for later.

**For this gate** (user, 2026-12-02):
- **Scope:** Toom-4 and its squaring, plus the truncated transform.
- **Keep rule:** part 2b's. Each build gets its measured crossover, and a tier that is never ahead in the measured range is `NEVER` (not chosen, still tested).
- **Crossover rule:** a confirmation window, for this gate's sweeps only (§5). Every constant recorded before keeps the old rule.
- **The truncated transform** replaces padding to a power of two if, interleaved, it is at least 0.97 just below every power of two and faster elsewhere. Otherwise: stop and ask.

## 2. Layout

| Path | Contents |
| --- | --- |
| `crates/rezanova-bigint/src/nat/toom4.rs` | Toom-4 and its squaring (never inlined, §8) |
| `crates/rezanova-bigint/src/nat/tft.rs` | the truncated transform: forward, inverse and convolution |
| `crates/rezanova-bigint/src/nat/toom.rs` | the Toom helpers, now shared; exact division by any odd digit |
| `crates/rezanova-bigint/src/nat/ntt.rs` | one butterfly level as its own function; twiddles from the table size, so a block may be any power-of-two part of a transform; `mul_into_as` / `sqr_into_as` choose truncated or padded |
| `crates/rezanova-bigint/src/nat/mul.rs` | `Tier::Toom4` (code 3; the later codes move up by one); `MUL_TOOM4`, `SQR_TOOM4`; the scratch bound |
| `crates/rezanova-bigint/src/tiers.rs` | `ALL` gains Toom-4; `TRANSFORM_ALL` and `transform_with` force a transform variant |
| `crates/rezanova-bigint-check` | `TierCase` kinds 7 and 8 time the transform variants; the native tuner prints the ratios' quartiles |
| `tools/bigint-tune.mjs` | sets `3` and `3-simd`; the confirmation-window rule; quartiles in every record |
| `tools/bigint-wasm-check.mjs` | Toom-4 at its crossovers (or 401 digits), the transform around powers of two |

## 3. Toom-4

**Shape:**
- Both operands are cut into four pieces of `k = ⌈a.len()/4⌉` digits.
- `b` needs more than `3k` digits. Otherwise the shape is refused, and the dispatcher keeps Toom-3.

**Points:** 0, 1, −1, 2, −2, ½ and ∞.
- ½ is taken as `8·x(½) = 8x₀ + 4x₁ + 2x₂ + x₃`, the reversed polynomial at 2, so its product is `64·r(½)`.
- Every value at a point fits `k + 1` digits.

**Interpolation** (our own derivation; the product is `r = c₀ + c₁t + … + c₆t⁶`, with `c₀ = r(0)` and `c₆ = r(∞)`):

| Step | Value |
| --- | --- |
| 1 | `E₁ = (r(1) + r(−1))/2 = c₀ + c₂ + c₄ + c₆` and `O₁ = (r(1) − r(−1))/2 = c₁ + c₃ + c₅` |
| 2 | `E₂ = (r(2) + r(−2))/2 = c₀ + 4c₂ + 16c₄ + 64c₆` and `O₂ = (r(2) − r(−2))/4 = c₁ + 4c₃ + 16c₅` |
| 3 | `c₄ = ((E₂ − c₀ − 64c₆)/4 − (E₁ − c₀ − c₆))/3`, then `c₂ = E₁ − c₀ − c₆ − c₄` |
| 4 | `T = (64·r(½) − 64c₀ − 16c₂ − 4c₄ − c₆)/2 = 16c₁ + 4c₃ + c₅` |
| 5 | `D = (T − O₂)/15 = c₁ − c₅` and `U = (4O₁ − O₂)/3 = c₁ − 4c₅` |
| 6 | `c₅ = (D − U)/3`, `c₁ = U + 4c₅`, `c₃ = O₁ − c₁ − c₅` |

**Divisions:** all exact, by 2, 4, 3 and 15. Toom-3's exact division by 3 is generalized to any odd digit `d`: Hensel division with `d⁻¹ mod B` computed at compile time by Newton's iteration.

**No allocation:**
- As in Toom-3, the ten values at the points take `k + 1` digits each, and the five point products `2k + 2` digits each with a sign flag, all in the top-level call's scratch.
- `c₀` and `c₆` are written straight into `out`, and `c₁ … c₅` are added there last.
- A Toom-4 level on `m` digits takes `20·(⌈m/4⌉ + 1)` scratch digits; `scratch_len` takes the larger of that and the Karatsuba/Toom-3 bound at each level.

**Squaring:** the same points, with five squares.

## 4. The truncated transform

**What it does** (van der Hoeven, "The truncated Fourier transform and applications", ISSAC 2004):
- A product of `t` pieces is still convolved on `n = 2^⌈log₂ t⌉` points.
- But only the first `t` outputs of the forward transform are computed, and only `t` coefficients are recovered.
- So a size just past a power of two costs about as much as that power, not twice.

**Layout:** positions follow `ntt.rs`'s decimation in frequency. After one level on a block of `m` points (`h = m/2`, `ω` of order `m`):
- the first half holds `sⱼ = xⱼ + xⱼ₊ₕ`;
- the second half holds `dⱼ = (xⱼ − xⱼ₊ₕ)·ωʲ`;
- each half is then transformed on its own.

**Forward:** the first `t` outputs of a block need:
- for `t ≤ h`: only the first `t` outputs of the `s` half;
- for `t > h`: the whole `s` half and the first `t − h` outputs of the `d` half.

**Inverse:** it recovers the first `t` inputs of a block from its first `t` outputs and its inputs from `t` on (known, and zero for a product).
- For `t ≤ h`: `sⱼ` is known for `j ≥ t`, so the `s` half is the same problem; then `xⱼ = sⱼ − xⱼ₊ₕ`.
- For `t > h`:
  1. the whole `s` half is inverted;
  2. for `j ≥ t − h`, `xⱼ₊ₕ` is known, so `xⱼ = sⱼ − xⱼ₊ₕ` and `dⱼ = (xⱼ − xⱼ₊ₕ)·ωʲ`;
  3. the `d` half is then the same problem with `t − h`;
  4. finally `xⱼ = (sⱼ + dⱼω⁻ʲ)/2` and `xⱼ₊ₕ = (sⱼ − dⱼω⁻ʲ)/2` for `j < t − h`.

**Arithmetic:** the primes, Montgomery residues, Garner's reconstruction and the bound on `n` are the padded transform's. The `1/h` and `1/2` scalings are Montgomery products.

**Four lanes:** in the SIMD build, whole blocks, pointwise products and the final scaling use the four-lane butterflies. The extra linear passes are scalar.

**When it runs** (user decision, §6):
- while a product fills at most `TFT_FILL` thousandths of its power of two;
- padded above that.

The padded transform stays as the reference in tests and timing (`ntt::Variant`).

## 5. The crossover rule

From the outside review (user decision: for BIGINT3's sweeps only).
- **Smoothing:** each size's ratio (lower tier's time over the higher tier's) is replaced by the median of it and its two neighbours, or the lower of the two at either end.
- **Crossover:** the smallest size whose smoothed ratio is at least 1.02 and stays above 1.00 at the next three sizes (or all that remain).
- **No such size:** the higher tier is `NEVER`.
- **Records:** each record now also keeps the per-round ratios' lower and upper quartiles (`ratioQ1`, `ratioQ3`), natively and in WebAssembly.

Part 2b's rule (the smallest size from which the higher tier stays ahead to the end, with one dip to 0.95 forgiven) stays for every constant it set.

## 6. Thresholds and the keep decisions

**Method:**
- `node tools/bigint-tune.mjs --set 3 native node chromium` (the plain WebAssembly build) and `--set 3-simd --wasm simd node chromium`, in two passes, with Chromium deciding for WebAssembly and Node checking; native from native.
- Pass 2 ran with pass 1's constants compiled in.
- Records: `benchmarks/bigint3/tuning-*.json` and `tuning-simd-*.json`, with pass 1 kept as `tuning-pass1-*.json`.
- Under the hybrid policy (BIGINT2 §15), the SIMD build shares Toom-4's constants with the plain build (the same scalar code), and measures its own transform crossovers and `TFT_FILL`.

| Constant | Native (64-bit digits) | Plain WebAssembly (Chromium; Node) | SIMD WebAssembly (Chromium; Node) | Before (BIGINT2) |
| --- | --- | --- | --- | --- |
| `MUL_TOOM4` | 781 | 625 (625) | 625, shared | — |
| `SQR_TOOM4` | 976 | 1,220 (1,906) | 1,220, shared | — |
| `MUL_NTT` (against Toom-4) | not chosen | 7,384 (5,274) | 1,922 (1,922) | 7,384 / 1,922 / not chosen |
| `SQR_NTT` (against Toom-4) | not chosen | 7,384 (5,274) | 2,691 (1,922) | 7,384 / 2,691 / not chosen |
| `TFT_FILL` (thousandths) | 995 | 940 | 880 | — |

**Notes:**
1. **Toom-4** is ahead of Toom-3 by mostly 1–16% over long stretches from its crossover, the usual flat curve of neighbouring Toom tiers.
   - Natively it is now the top tier at every size: the transform stays at 0.06–0.32× of it to 28,367 digits.
   - In WebAssembly its lead falls below 1 from about 22,000 digits, because there Toom-3's own sub-products reach the transform. The transform runs at those sizes anyway.
   - Pass 1, with Toom-4 not yet chosen below the top, gave 1,525 / 976 natively and 1,906 / 2,979 in WebAssembly.
2. **The truncated transform did not meet the keep bar set in planning** (at least 0.97 just below every power of two). Pass 1's sweeps (`TFT_MUL`, `TFT_SQR`; padded time over truncated time) at products of 2ᵏ − 1 pieces (just below), 2ᵏ + 1 (just past) and about 1.5·2ᵏ (halfway), for k = 9 … 16:

| Build | Just below | Just past | Halfway |
| --- | --- | --- | --- |
| Native | 0.93–0.99 | 1.75–1.96 | 1.27–1.34 |
| Plain WebAssembly (Node, Chromium) | 0.82–0.99 | 1.47–1.99 | 1.06–1.29 |
| SIMD WebAssembly (Node, Chromium) | 0.74–0.92 | 1.35–1.61 | 0.97–1.17 |

   - Its extra linear passes cost most when the product nearly fills the power of two, and most in the SIMD build, where they are scalar.
   - **User decision (2026-12-02):** it runs only below a measured fill, `TFT_FILL`.
3. **`TFT_FILL`** comes from pass 2's fill sweeps: products and squares filling 0.55 … 0.995 of 2¹², 2¹⁴ and 2¹⁶ points, with the truncated transform as the lower tier.
   - The constant is the last grid fill below the median of the six crossovers (no crossover counts as 1).
   - Plain WebAssembly: Chromium's crossovers are at 0.94–0.97 (median 0.97), so 940; Node's agree.
   - SIMD: Chromium's are at 0.88–0.97 (median 0.91), so 880; Node's give the same.
   - Native: padding never pulled ahead, even at 0.995 (0.98–1.03), so 995.
4. **The transform's crossovers** were re-measured against Toom-4 and are unchanged in both WebAssembly builds. Toom-4 and the truncated transform each gain a few percent on either side of them.

## 7. Evidence

- **Unit tests:** 39 in `rezanova-bigint` with 64-bit digits and 40 with 32-bit digits. They include:
  - Toom-4 and its square against the schoolbook at every valid shape up to 40×40, at shapes to 1,201×1,200, in five operand styles, and with all ones;
  - exact division by 3, 5, 9, 15, 45 and `B − 1`;
  - the truncated transform against the padded one at every product length up to 300 pieces and around each power of two to 2¹², products and squares, scalar and four-lane (through the stand-in), and the measured variant too;
  - the forward and inverse truncated transform round trip for all three primes, every `t` up to 512 points.
- **`tests/fast_mul.rs`:**
  - Toom-4 forced at its crossovers ±1 digit (or 401 digits where it is never chosen), across the shapes;
  - squaring at `SQR_TOOM4`;
  - Toom-4 against Toom-3 and the transform at the transform's crossover;
  - its refusals.
  It runs optimized for both digit sizes in `test:rust-core`, with the other fast-tier files.
- **WebAssembly against BigInt:** 147,179 checks of the plain module and 147,412 of the SIMD module. They include Toom-4 at its crossovers, the transform (scalar and four-lane) at products and squares just below, at and past powers of two, and every tier at every crossover as before.
- **Spike parity:** all 14 cases byte-identical to TypeScript in both modules, and natively for both digit sizes.

## 8. Results

**The SPIKE1 checkpoint still passes, with the SIMD build picked at load on both engines.** The files are `benchmarks/spike1/results-{node,chromium,native,ops}-bigint3.json` (Chromium 158.0.8127.36, Node v24.22.3).

| Kernel | Node (2c) | Node (3) | Chromium (2c) | Chromium (3) |
|---|---|---|---|---|
| factor | 2.36× pass | 2.52× pass | 2.24× pass | 2.18× pass |
| cad | 2.61× pass | 2.48× pass | 1.91× pass | 1.79× pass |
| groebner | 9.72× pass | 10.16× pass | 6.46× pass | 6.10× pass |

| Case | Node (2c) | Node (3) | Chromium (2c) | Chromium (3) |
|---|---|---|---|---|
| factor-small | 14.6 / 5.29 = 2.76× | 11.9 / 4.98 = 2.39× | 14.2 / 6.50 = 2.18× | 11.4 / 5.80 = 1.97× |
| factor-medium | 143 / 62.4 = 2.28× | 137 / 51.8 = 2.64× | 132 / 63.0 = 2.09× | 121 / 60.0 = 2.02× |
| factor-heavy | 791 / 324 = 2.44× | 715 / 297 = 2.41× | 711 / 295 = 2.41× | 712 / 302 = 2.36× |
| factor-stress-s4 | 7.87 / 3.09 = 2.55× | 8.85 / 3.04 = 2.91× | 10.1 / 3.90 = 2.59× | 7.50 / 3.40 = 2.21× |
| factor-stress-s5 | 2134 / 1546 = 1.38× | 2135 / 1457 = 1.47× | 1431 / 1606 = 0.89× | 1432 / 1258 = 1.14× |
| cad-small | 18.4 / 7.24 = 2.54× | 17.0 / 7.15 = 2.37× | 12.7 / 6.10 = 2.08× | 13.5 / 7.20 = 1.88× |
| cad-small-zero | 123 / 48.6 = 2.53× | 108 / 48.0 = 2.25× | 55.3 / 41.5 = 1.33× | 53.5 / 44.7 = 1.20× |
| cad-medium | 133 / 36.0 = 3.69× | 127 / 35.9 = 3.55× | 180 / 49.8 = 3.62× | 129 / 36.1 = 3.58× |
| cad-medium-zero | 1155 / 743 = 1.56× | 795 / 571 = 1.39× | 613 / 802 = 0.76× | 519 / 722 = 0.72× |
| cad-heavy | 1861 / 306 = 6.07× | 1750 / 281 = 6.23× | 2141 / 299 = 7.15× | 1785 / 297 = 6.02× |
| cad-heavy-zero | 2585 / 1952 = 1.32× | 2269 / 1849 = 1.23× | 1350 / 2004 = 0.67× | 1284 / 1915 = 0.67× |
| groebner-small | 2.45 / 0.98 = 2.50× | 2.14 / 0.92 = 2.33× | 2.90 / 1.20 = 2.42× | 2.10 / 1.00 = 2.10× |
| groebner-medium | 347 / 43.3 = 8.00× | 322 / 41.5 = 7.75× | 152 / 34.4 = 4.42× | 193 / 43.8 = 4.40× |
| groebner-heavy | 2175 / 184 = 11.80× | 2278 / 171 = 13.31× | 1621 / 171 = 9.46× | 1523 / 180 = 8.45× |

**Single runs drift by ±20%**, and TypeScript's own times moved that much between the two runs. The interleaved A/B is the comparison that counts.

**Interleaved A/B against part 2c's modules** (Node 24, one process, the two modules alternating within each round; the median of 21 per-round ratios, BIGINT2's time over BIGINT3's, so above 1 means BIGINT3 is faster):
- **Every case, plain build:** 0.982–1.004.
- **Every case, SIMD build:** 0.985–1.037.
- **The acceptance bar** (no case below 0.98) is met.

| Operation (plain / SIMD) | 16,384 bits | 24,576 | 49,152 | 65,536 | 98,304 | 131,072 |
| --- | --- | --- | --- | --- | --- | --- |
| Multiplication | 1.00 / 1.01 | 1.05 / 1.07 | 1.01 / 1.02 | 1.08 / 0.98 | 1.09 / 1.10 | 1.04 / 0.99 |
| Long by short (16:1) | — | — | — | 1.02 / **1.49** | — | 1.08 / **1.23** |
| Division (262,144 bits) | | | | | | 1.03 / 1.01 |

**Reading the results:**
- **The spike's cases mostly stay below Toom-4's and the transform's sizes,** so they run at parity with part 2c's build.
- **Toom-4 gains 5–10% on products of 24,576–98,304 bits.** These sit inside CAD's 8K–64K-bit range only at its top.
- **The truncated transform pays most on long-by-short products in the SIMD build** (1.23–1.49×), whose lengths seldom fill a power of two.
- **Natively,** where Toom-4 is the top tier, single runs moved, for example cad-heavy 147 → 113 ms and gröbner-heavy 133 → 110 ms. Native runs were not A/B'd, so take these as indicative.
- **The CAD exact-zero cases** are unchanged and still below parity on Chromium (0.67–0.72×). They stay W0A-6 SIGNREFINE1's.
- **An inlining finding.** The first A/B put the stress case S₅ at 0.94–0.97 in the SIMD build (twice), against 1.04 in the plain build. Counted natively with 32-bit digits, S₅ never runs Toom-4, and the SIMD build without Toom-4 ran it at 1.05. The cause was Toom-4's body being inlined into the dispatcher, which slowed the short products' path. With Toom-4 marked `#[inline(never)]`:
  - S₅ is at 0.985–1.06 in repeated A/Bs;
  - Toom-4's own speed is unchanged (1.05–1.06× over Toom-3 at the top; products where it runs at the top at 1.00–1.01 against the inlined build).
  The results above are from that build.

## 9. Mutation checks

Each mutation was applied alone, then reverted. Each one fails the unit tests for both digit sizes:

| Mutation | 64-bit digits | 32-bit digits |
| --- | --- | --- |
| Toom-4: the division by 15 changed to 5 | 3 of 39 | 3 of 40 |
| Toom-4: the sign of `U` flipped in `c₅ = (D − U)/3` | 3 of 39 | 3 of 40 |
| Truncated inverse: one known-tail sum skipped | 7 of 39 | 8 of 40 |
| Truncated inverse: the forward twiddle in the last step | 7 of 39 | 7 of 40 |
| Truncated inverse: the halving dropped | 7 of 39 | 8 of 40 |
| Truncated forward: the first butterfly level skipped | 7 of 39 | 8 of 40 |

## 10. Not in BIGINT3

- **Recorded for later** (the [review outcome](w0a3-bigint-review-outcome.md)), to be scheduled when profiling shows integer time is hot:
  - 62/63-bit primes for the native transform (natively the transform stays at 0.06–0.32× of Toom-4);
  - transform reuse in long-by-short products;
  - the unbalanced Toom-43, Toom-53 and Toom-63;
  - faster decimal input;
  - reduced-radix long-by-short products;
  - 64-bit digits in WebAssembly once wide arithmetic ships.
- **Lower overhead for the truncated transform:**
  - **What:** its linear passes could use lanes in the SIMD build, and its scalings could be folded into fewer passes.
  - **Why it would help:** `TFT_FILL` would rise toward 1000.
- **W0A-6 SIGNREFINE1:** the CAD exact-zero cases.
