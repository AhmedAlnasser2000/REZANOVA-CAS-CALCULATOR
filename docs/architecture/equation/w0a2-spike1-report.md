# W0A-2 SPIKE1 — report

Date: 2026-12-02. Status: **measured. The checkpoint paused before W0C** (the CAD kernel is below 1.5× on Chromium). **The user chose option 2** (§6).

**Update (W0A-3 BIGINT2 part 2a, 2026-12-02):** re-measured with fast multiplication, CAD is 1.65× on Chromium and 2.47× on Node, and every kernel is at least 1.5×. The tables below are the W0A-2 baseline. The re-measure is in the [BIGINT2 specification](w0a3-bigint2-spec.md) §6. **Part 2b** (division, GCD, conversion): CAD 1.76× on Chromium and 2.65× on Node, Gröbner 6.85× and 10.35× (§10). **Part 2c** (the WebAssembly SIMD build, the final re-measure before W0C): CAD 1.91× on Chromium and 2.61× on Node, Gröbner 6.46× and 9.72× (§17). **W0A-7 BIGINT3** (Toom-4, the truncated transform): CAD 1.79× on Chromium and 2.48× on Node, every case at parity with part 2c in one process ([BIGINT3 specification](w0a7-bigint3-spec.md) §8).

The spike's design, cases and protocol are in the [spec](w0a2-spike1-spec.md). JavaScriptCore figures will come from the user's own computer, as the [local-run handoff](w0a2-spike1-local-run.md) describes.

## 1. Verdict

Speed-up = TypeScript median ÷ WebAssembly-with-crossing median, as a geometric mean over each kernel's medium and heavy cases. The gate is 1.5×.

| Kernel | Chromium 158.0.8127.36 | Node v24.22.3 (V8 13.6.233.17-node.63) |
|---|---|---|
| factor | 2.22× pass (bare 2.25×) | 2.49× pass (bare 2.21×) |
| cad | 1.18× **below gate** (bare 1.19×) | 1.67× pass (bare 1.73×) |
| groebner | 3.36× pass (bare 3.42×) | 5.39× pass (bare 5.28×) |

Overall: Chromium 158.0.8127.36: pause before W0C; Node v24.22.3 (V8 13.6.233.17-node.63): pass.

- **Factorization over ℚ** passes on both engines: about 2.2–2.5×.
- **Gröbner bases** pass on both: 3.4× on Chromium and 5.4× on Node.
- **CAD** passes on Node with 1.67× but fails on Chromium with 1.18×. The kernel's two shapes behave in opposite ways:
  - **Ordinary signs** are where WebAssembly wins: 3.6–4.5× on both engines.
  - **Exact-zero signs** (the Liouville path) are where WebAssembly *loses*: 0.57–0.84× on Node and 0.32–0.43× on Chromium. Chromium's newer V8 runs TypeScript's zero cases about 2× faster than Node does.
- **The cause is not a porting inefficiency** (§4). It is large-integer multiplication, which W0A-3 BIGINT2 was already planned to speed up before W0C. **The user decided** (§6): BIGINT2 next, with the CAD checkpoint added to its acceptance, plus a separately planned faster sign refinement.

## 2. Environment and correctness

**Environment:**
- **Machine:** a cloud virtual machine (KVM) with 4 vCPUs on an Intel Xeon at 2.10 GHz, Linux 6.18, and transparent huge pages on `madvise` (unused).
- **Software:**
  - Node v24.22.3 (V8 13.6);
  - headless Chromium 158.0.8127.36, using the full browser rather than the headless shell;
  - Rust 1.100.1 (release with LTO and `codegen-units = 1`).
- **WebAssembly:** `wasm32-unknown-unknown` with 32-bit digits, against native with 64-bit digits.
- **Noise:** the same binary drifts between two speed levels about 20% apart for seconds at a time. Native factor-medium showed 33 ms and 41 ms streaks within one process. Engines are therefore interleaved round-robin per case (spec §5), so the drift can't pose as a speed-up. Even so, single-case ratios carry roughly ±20%.

**Correctness:** every one of the 14 cases produced output byte-identical to TypeScript's, on every engine and every run:
- TypeScript, WebAssembly with and without crossing, in Node and in Chromium;
- native;
- the small and medium cases also in CI, with 64-bit and 32-bit digits;
- the WebAssembly release build.

Every timing comes from a checked answer.

## 3. Results

### Node v24.22.3 (V8 13.6.233.17-node.63)

| Case | TS median / p95 ms | WASM+crossing median / p95 ms | WASM median / p95 ms | Speed-up (crossing) | Speed-up (bare) | n (TS/WASM) | Memory |
|---|---|---|---|---|---|---|---|
| factor-small | 15.4 / 20.7 | 6.13 / 8.26 | 6.00 / 7.99 | 2.51× | 2.57× | 21/21 | TS 9.7 MiB RSS; WASM heap 28 KiB, linear 1.1 MiB |
| factor-medium | 116 / 151 | 49.1 / 61.7 | 60.3 / 64.7 | 2.37× | 1.93× | 11/11 | TS 11.6 MiB RSS; WASM heap 218 KiB, linear 1.3 MiB |
| factor-heavy | 788 / 852 | 300 / 321 | 310 / 378 | 2.63× | 2.54× | 11/11 | TS 14.8 MiB RSS; WASM heap 790 KiB, linear 1.9 MiB |
| factor-stress-s4 | 7.93 / 15.0 | 2.82 / 3.29 | 2.74 / 4.17 | 2.81× | 2.89× | 21/21 | TS 10.5 MiB RSS; WASM heap 13 KiB, linear 1.1 MiB |
| factor-stress-s5 | 2205 / 2247 | 1370 / 1402 | 1335 / 1443 | 1.61× | 1.65× | 5/5 | TS 15.6 MiB RSS; WASM heap 61 KiB, linear 1.2 MiB |
| cad-small | 19.3 / 22.7 | 7.48 / 9.67 | 7.23 / 9.51 | 2.59× | 2.67× | 21/21 | TS 10.2 MiB RSS; WASM heap 21 KiB, linear 1.1 MiB |
| cad-small-zero | 115 / 166 | 76.1 / 89.5 | 72.8 / 81.0 | 1.51× | 1.58× | 11/11 | TS 9.9 MiB RSS; WASM heap 18 KiB, linear 1.1 MiB |
| cad-medium | 155 / 187 | 39.6 / 50.1 | 38.6 / 48.7 | 3.92× | 4.02× | 11/11 | TS 13.2 MiB RSS; WASM heap 125 KiB, linear 1.3 MiB |
| cad-medium-zero | 1146 / 1282 | 1368 / 1398 | 1372 / 1420 | 0.84× | 0.84× | 5/5 | TS 13.7 MiB RSS; WASM heap 40 KiB, linear 1.1 MiB |
| cad-heavy | 1755 / 1884 | 428 / 457 | 390 / 435 | 4.10× | 4.50× | 5/5 | TS 20.6 MiB RSS; WASM heap 407 KiB, linear 1.6 MiB |
| cad-heavy-zero | 2524 / 2578 | 4404 / 4489 | 4304 / 4414 | 0.57× | 0.59× | 5/5 | TS 19.0 MiB RSS; WASM heap 58 KiB, linear 1.2 MiB |
| groebner-small | 2.83 / 4.41 | 1.28 / 1.54 | 1.19 / 1.47 | 2.21× | 2.38× | 21/21 | TS 9.3 MiB RSS; WASM heap 16 KiB, linear 1.1 MiB |
| groebner-medium | 340 / 380 | 71.8 / 83.7 | 62.7 / 77.1 | 4.73× | 5.42× | 11/11 | TS 11.8 MiB RSS; WASM heap 73 KiB, linear 1.3 MiB |
| groebner-heavy | 2246 / 2485 | 366 / 454 | 436 / 493 | 6.13× | 5.15× | 5/5 | TS 26.2 MiB RSS; WASM heap 182 KiB, linear 1.6 MiB |

### Chromium 158.0.8127.36

| Case | TS median / p95 ms | WASM+crossing median / p95 ms | WASM median / p95 ms | Speed-up (crossing) | Speed-up (bare) | n (TS/WASM) | Memory |
|---|---|---|---|---|---|---|---|
| factor-small | 13.8 / 14.8 | 6.30 / 7.50 | 6.20 / 7.10 | 2.19× | 2.23× | 21/21 | WASM heap 28 KiB, linear 1.1 MiB |
| factor-medium | 130 / 161 | 61.8 / 79.1 | 61.1 / 79.1 | 2.10× | 2.13× | 11/11 | WASM heap 218 KiB, linear 1.3 MiB |
| factor-heavy | 725 / 833 | 310 / 341 | 304 / 359 | 2.34× | 2.39× | 11/11 | WASM heap 790 KiB, linear 1.9 MiB |
| factor-stress-s4 | 5.40 / 6.10 | 2.30 / 2.40 | 2.20 / 2.40 | 2.35× | 2.45× | 21/21 | WASM heap 13 KiB, linear 1.1 MiB |
| factor-stress-s5 | 1410 / 1623 | 1503 / 1553 | 1476 / 1671 | 0.94× | 0.96× | 5/5 | WASM heap 61 KiB, linear 1.2 MiB |
| cad-small | 14.2 / 16.3 | 7.20 / 7.80 | 7.00 / 7.70 | 1.97× | 2.03× | 21/21 | WASM heap 21 KiB, linear 1.1 MiB |
| cad-small-zero | 57.8 / 68.8 | 75.9 / 85.8 | 72.6 / 98.6 | 0.76× | 0.80× | 11/11 | WASM heap 18 KiB, linear 1.1 MiB |
| cad-medium | 179 / 239 | 49.1 / 68.2 | 49.5 / 60.5 | 3.64× | 3.61× | 11/11 | WASM heap 125 KiB, linear 1.3 MiB |
| cad-medium-zero | 559 / 728 | 1391 / 1478 | 1314 / 1380 | 0.40× | 0.43× | 5/5 | WASM heap 40 KiB, linear 1.1 MiB |
| cad-heavy | 1802 / 1882 | 426 / 474 | 427 / 446 | 4.23× | 4.22× | 5/5 | WASM heap 407 KiB, linear 1.6 MiB |
| cad-heavy-zero | 1366 / 1534 | 4311 / 4517 | 4444 / 4573 | 0.32× | 0.31× | 5/5 | WASM heap 58 KiB, linear 1.2 MiB |
| groebner-small | 2.30 / 3.30 | 1.00 / 1.20 | 0.80 / 1.00 | 2.30× | 2.87× | 21/21 | WASM heap 16 KiB, linear 1.1 MiB |
| groebner-medium | 207 / 277 | 76.9 / 110 | 74.3 / 102 | 2.69× | 2.79× | 11/11 | WASM heap 73 KiB, linear 1.3 MiB |
| groebner-heavy | 1626 / 1854 | 387 / 470 | 387 / 439 | 4.20× | 4.20× | 5/5 | WASM heap 182 KiB, linear 1.6 MiB |

Chromium's worker timer is coarsened to 0.1 ms, so the small cases are imprecise there; none of them is gated. Chromium exposes no process memory figure.

### Native (rustc 1.100.1 (20ddd0171 2026-11-25))

| Case | Native median / p95 ms | n | Peak heap | Peak RSS | vs TS on Node | vs WASM on Node |
|---|---|---|---|---|---|---|
| factor-small | 3.18 / 3.41 | 21 | 38 KiB | 3.0 MiB | 4.84× | 1.89× |
| factor-medium | 38.6 / 45.1 | 21 | 246 KiB | 3.3 MiB | 3.01× | 1.56× |
| factor-heavy | 234 / 245 | 11 | 845 KiB | 4.0 MiB | 3.37× | 1.33× |
| factor-stress-s4 | 1.91 / 3.37 | 21 | 22 KiB | 3.0 MiB | 4.14× | 1.43× |
| factor-stress-s5 | 729 / 911 | 11 | 79 KiB | 3.1 MiB | 3.02× | 1.83× |
| cad-small | 4.55 / 5.61 | 21 | 30 KiB | 3.0 MiB | 4.25× | 1.59× |
| cad-small-zero | 18.6 / 32.1 | 21 | 21 KiB | 3.1 MiB | 6.16× | 3.91× |
| cad-medium | 26.3 / 36.2 | 21 | 140 KiB | 3.3 MiB | 5.90× | 1.47× |
| cad-medium-zero | 308 / 431 | 11 | 44 KiB | 3.1 MiB | 3.72× | 4.45× |
| cad-heavy | 145 / 192 | 11 | 429 KiB | 3.7 MiB | 12.07× | 2.68× |
| cad-heavy-zero | 1198 / 1245 | 5 | 64 KiB | 3.2 MiB | 2.11× | 3.59× |
| groebner-small | 0.35 / 0.42 | 21 | 24 KiB | 2.9 MiB | 8.01× | 3.37× |
| groebner-medium | 38.9 / 43.6 | 21 | 106 KiB | 3.2 MiB | 8.74× | 1.61× |
| groebner-heavy | 207 / 284 | 11 | 191 KiB | 3.4 MiB | 10.87× | 2.11× |

**Observations:**
- **Native Rust is 2–12× faster than TypeScript on every case,** zero cases included. The gap is a WebAssembly one.
- **Crossing costs little.** Encoding the case as text, parsing and preparing it in Rust, and decoding the result moves the median by no more than the noise. The kernels are compute-bound at these sizes.
- **Memory:**
  - a kernel's exact peak heap in Rust is 13–790 KiB;
  - WebAssembly linear memory stays at 1.1–1.9 MiB;
  - TypeScript's peak RSS above its idle baseline is 9–26 MiB.
- **The Swinnerton–Dyer stress cases (not gated):**
  - S₄ is 2.4–2.8× faster in WebAssembly;
  - S₅ is 1.6× on Node and 0.94× on Chromium. S₅'s Hensel lifting runs on large moduli, so it is the same multiplication story as the CAD zero cases.

## 4. Diagnosis of the CAD zero cases

**Where native time goes.** A callgrind profile of the native `cad-small-zero` run, counting instructions by function:

| Share | Function |
| --- | --- |
| 71.0% | `rezanova_bigint::BigInt::mul_ref` (schoolbook multiplication) |
| 6.6% | `rezanova_bigint::nat::add::sub` |
| ≈ 10% | `malloc`, `free`, `calloc` and `memset` (one allocation per big-integer result) |
| 1.6% | `rezanova_equation::integer::imul` (metering and dispatch) |
| 0.7% | `rezanova_equation::real_roots::sign_scaled` |
| < 1% each | everything else |

The ported equation code costs under 3%. Nothing in it does more work than TypeScript does, so there is no porting inefficiency to fix.

**Which sizes.** A temporary operand-size census of `cad-medium-zero`, weighted by the cost model's work:
- 91% of all integer work is multiplication with operands of **8,193–65,536 bits** (about 117,000 products);
- 18% is at 8K–16K bits, 45% at 16K–32K bits and 28% at 32K–64K bits.

**The source.** These products come from the exact-zero sign path:
1. The sign evaluation doubles its precision W until it passes the Liouville threshold, which is several thousand bits here.
2. At each W it refines every algebraic coordinate to width 2^−W by bisection: one bit per step, and every step is a Horner evaluation of the minimal polynomial on numbers of about deg·W bits.

The ordinary cases stop at small W, and their work sits at 1K–8K bits, where gcd is a large share and we are fast.

**Why WebAssembly loses there.** The same operations at fixed sizes, in V8's BigInt (gcd as TypeScript does it: Euclid with `%`), in our WebAssembly build and natively, in nanoseconds per operation. The V8 column is Node 24's V8 13.6; Chromium's newer V8 is faster still on large operands, as its 2× faster TypeScript zero cases show.

| Operation | Bits | V8 BigInt | WASM (32-bit digits) | Native (64-bit digits) | WASM vs V8 | Native vs V8 |
|---|---|---|---|---|---|---|
| mul | 64 | 6 | 52 | 37 | 0.11× | 0.16× |
| mul | 256 | 105 | 77 | 60 | 1.38× | 1.77× |
| mul | 1024 | 1141 | 861 | 341 | 1.32× | 3.35× |
| mul | 4096 | 6912 | 15936 | 4023 | 0.43× | 1.72× |
| mul | 16384 | 64393 | 271548 | 58488 | 0.24× | 1.10× |
| div | 64 | 78 | 124 | 46 | 0.63× | 1.70× |
| div | 256 | 307 | 271 | 118 | 1.13× | 2.59× |
| div | 1024 | 1544 | 2151 | 406 | 0.72× | 3.80× |
| div | 4096 | 19804 | 28692 | 5669 | 0.69× | 3.49× |
| div | 16384 | 245283 | 458981 | 84747 | 0.53× | 2.89× |
| gcd | 64 | 961 | 174 | 157 | 5.54× | 6.11× |
| gcd | 256 | 13937 | 5082 | 2539 | 2.74× | 5.49× |
| gcd | 1024 | 116848 | 29838 | 13424 | 3.92× | 8.70× |
| gcd | 4096 | 721954 | 174251 | 96906 | 4.14× | 7.45× |
| gcd | 16384 | 25389837 | 1513683 | 814687 | 16.77× | 31.17× |

- **Multiplication:**
  - From 4,096 bits, V8's subquadratic multiplication beats our schoolbook in WebAssembly by 2.3–4.2×.
  - Our native build with 64-bit digits roughly matches V8 at 16K bits.
  - Our WebAssembly build is about 4× slower than native at every large size. That is exactly the digit-product count for 32-bit against 64-bit digits; per digit product, WebAssembly runs at native speed.
- **Division** is 0.5–0.7× of V8 from 1,024 bits up.
- **gcd** is 3–17× faster than TypeScript's Euclid, which is why the ordinary CAD cases win. The Rust port's integer gcd is `rezanova-bigint`'s Lehmer gcd, while TypeScript's `igcd` loops Euclid with `%`. The results are the same; each engine uses its own integer layer's gcd (spec §3).
- **Tiny 64-bit products** are where V8's inlined BigInt fast path wins (6 ns against 52 ns). This rarely matters, because the kernels' work is in larger operands.

## 5. What this means

- **The finding is about multiplication, not WebAssembly as such.**
  - WebAssembly beats TypeScript wherever the work is algorithmic: polynomial arithmetic, modular factoring, Gröbner reduction, and gcd-heavy resultants.
  - It loses where the work is a few very large integer products.
- **The planned order of work already targets it.**
  - W0A-3 BIGINT2 (Karatsuba, Toom-3, the three-prime NTT, Burnikel–Ziegler division, half-GCD) was already a prerequisite of W0C-1.
  - The census puts the zero path squarely in the sizes those tiers serve.
  - Native at 64-bit digits already roughly matches V8 at 16K bits *with schoolbook*, so subquadratic tiers should more than close the gap in WebAssembly. This is an expectation, not a measurement.
- **The bisection is also costly in TypeScript** (1.1–2.5 s on Node for the zero cases). A refinement that gains more than one bit per evaluation would cut the work in both engines. An example is quadratic interval refinement, or Newton steps with interval checks. That is an algorithm change in the engine, a later decision.
- **JavaScriptCore** is still to be measured on the user's computer. It may land on either side.

## 6. Decision (checkpoint pause)

Per the plan, the checkpoint paused here for the user's decision before W0C. **The user chose option 2 (2026-12-02).** In the roadmap:
- W0A-3 BIGINT2's acceptance includes the re-measured CAD checkpoint;
- the refinement is the planned gate W0A-6 SIGNREFINE1.

The options as offered:

1. **BIGINT2 next, with this spike as its acceptance test.** W0A-3 starts next, as already planned. Its "done when" gains a condition: the CAD checkpoint (and S₅) must pass on Node and Chromium with the fast tiers before W0C starts.
2. **Option 1, plus a faster sign refinement.** Add a gate (in W0C or Phase 2) that replaces the bisection in exact sign evaluation with a refinement that gains more than one bit per step. It is an algorithm change in the engine, so it is planned and approved separately.
3. **Accept the result as it stands.** CAD passes on Node and fails on Chromium. Proceed without re-measuring. This is not recommended: production runs in browsers.

## 7. Reproducing

See spec §6. The raw results are in the `benchmarks/spike1/` files below:

| File | Contents |
| --- | --- |
| `results-node.json`, `results-chromium.json`, `results-native.json` | every run's time, the medians and 95th percentiles, and memory |
| `results-ops.json` | the size breakdown (`node tools/spike1/op-bench.mjs`) |

The census and the callgrind profile were one-off diagnostics. The census used a temporary counter, which is not committed. The profile came from `valgrind --tool=callgrind` on `spike-native --check-only --case cad-small-zero`.
