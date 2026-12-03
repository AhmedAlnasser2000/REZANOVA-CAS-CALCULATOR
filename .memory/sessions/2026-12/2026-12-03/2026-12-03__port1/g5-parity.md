# PORT1 G5: the boundary, the referee harness and the parity report (results)

Built on 2026-12-03 in `crates/rezanova-integration` and the new `crates/rezanova-integration-wasm`. Reported to the owner before the commit.

## What G5 contains

- **The contract** (`contract`, with its own bounded JSON reader and canonical writer in `contract/json`), in INPUT1's style:
  - **in:** `rezanova-integration/problem` version 1, today's lowering as data (the variable, the flat post-order nodes, the root, the supplied restrictions, optional budgets);
  - **out:** `rezanova-integration/result` version 1: `antiderivative`, `unsupported` (exponentials, PORT2's) or `error` with its code. The `answer` is what schema 7 reads and is compared with TypeScript byte for byte; `readable` (G4), `proof` (format v1, base64) and `usage` are Rust's own.
  - Malformed input is always a typed `invalid-input` result, never a panic.
- **The WebAssembly boundary** (`rezanova-integration-wasm`, the owner's choice "real boundary now"): raw exports `rint_alloc`, `rint_free`, `rint_solve`, `rint_out_ptr`, `rint_out_len` and `rint_version`, as INPUT1's module does. A test-only build (cargo feature `harness`) adds `rint_vectors`, which replays the G1 and G2 vectors inside WebAssembly.
- **One replay for both runs:** the vector replay moved from `tests/` into the kernel's `harness` module. The native tests and the WebAssembly harness run the same code. Nothing in the product module refers to it, so the linker leaves it out; the product check proves this from the module's bytes.
- **The TypeScript side** (`src/lib/calculus/new-integration/rust-records.ts`):
  - `problemRecord`: today's lowering as the problem document;
  - `resultRecord`: the TypeScript kernel's outcome as the compared record;
  - `projectResultRecord`: a record projected into today's schema-7 document with today's tree builders. It never runs the TypeScript kernel.
- **The exporter** (`tools/integration-port/records.ts`) runs the referee under the app's limits and writes `tests/vectors/records.tsv`. It requires every antiderivative record to project back into today's document byte for byte.
- **The checks:**
  - `tests/records.rs` natively;
  - `tools/integration-port/wasm-parity.mjs` in both WebAssembly builds;
  - both joined to `npm run test:rust-core`, with a product-module check (exports and no harness code) for plain and SIMD.

## The corpus (spec §4)

178 cases in `tools/integration-port/corpus.json`; G5 adds 59 to G2's 119:

| Source | Cases |
| --- | --- |
| New Integration's service, result and runtime tests | 15 |
| New Integration's Playwright cases | 2 |
| The rational core tests (decision, candidate, proof performance, replay, evidence, GCD evidence, oracle, limited integration), captured at the decision, Hermite and LRT entry points by a temporary hook that was removed afterwards | 51 |
| INTEGRATION-PERFORMANCE1's rational workloads (all 13 inputs; the saved fixture `rational-decision-v1-3a96622c` is ∫1/(x⁵−x−1), already present) | 10 |
| Families | 11 |
| Seeded functions, including repeated denominator factors | 64 |
| Normalization shapes | 25 |

Three test sources are left out because today's lowering rejects them (`\int ax\,dx` and two definite integrals). Exponential sources stay PORT2's.

## Parity

**The round trip:** all 169 TypeScript antiderivatives project back from their records into today's schema-7 document byte for byte. The record therefore carries everything the app shows.

**Rust against the referee, natively, with 32-bit digits, and in the plain and SIMD WebAssembly builds:**

| Outcome | Cases |
| --- | --- |
| Identical to TypeScript, byte for byte | 175 |
| — antiderivatives | 169 |
| — `unsupported` (exponential atoms) | 2 |
| — normalization errors (`division-by-zero` 2, `invalid-input` 2) | 4 |
| Better than TypeScript (TypeScript stops at its 2,048-bit cap, Rust answers) | 3 |
| Mismatches | 0 |

**The same answer everywhere:** the FNV-1a digest of all 178 full results (answer, readable form, proof bytes and usage) is `486ef021a946d761`. It is the same natively with 64-bit and 32-bit digits and in both WebAssembly builds. Usage is counted in bits, not digits, so the stops fall at the same point everywhere.

**The earlier gates inside WebAssembly:** the 273 G1 vectors and the 178 G2 vectors replay byte for byte in both builds (exit criterion 2).

**Deep trees:** 4,096 nested negations and 1,024 nested additions (128 and 32 times `MAX_DEPTH`, pinned with the digest) solve natively and in both builds.

## Timings

**Method:**
- TypeScript: normalization, the candidate and its check, under the app's limits; lowering excluded; mean of 3 runs on Node 24 via vite-node.
- Rust: `solve_json`, the whole pipeline: parsing, normalization, the candidate, the independent verifier (G3), the readable form (G4), the proof and the result document. One warm-up run, then the mean of 5 runs.
- Native is an optimized build. WebAssembly is the product module, run in Node 24.
- Rust does more work per case than the TypeScript it is measured against.

**On the 169 cases TypeScript answers:**

| Build | Total | Faster than TypeScript, overall | Per case, median | Per case, range |
| --- | ---: | ---: | ---: | ---: |
| TypeScript | 71.1 s | – | – | – |
| Native | 0.98 s | 72× | 72× | 24×–243× |
| WebAssembly, plain | 1.42 s | 50× | 44× | 14×–146× |
| WebAssembly, SIMD | 1.46 s | 49× | 43× | 14×–132× |

**The slowest TypeScript cases:**

| Case | TypeScript | Native | Plain | SIMD |
| --- | ---: | ---: | ---: | ---: |
| `seeded-10` | 8,190 ms | 132 ms | 172 ms | 175 ms |
| `seeded-repeated-26` | 7,154 ms | 78 ms | 99 ms | 100 ms |
| `seeded-repeated-38` | 5,835 ms | 68 ms | 89 ms | 91 ms |
| `seeded-repeated-9` | 4,410 ms | 56 ms | 74 ms | 77 ms |
| `seeded-repeated-1` | 3,646 ms | 47 ms | 64 ms | 65 ms |

**The cases TypeScript cannot answer:**

| Case | TypeScript stops after | Rust answers, plain WebAssembly |
| --- | ---: | ---: |
| ∫1/(x⁷ − x − 1) | 373 ms (`integer-product-bits`) | 168 ms |
| `seeded-9` | 2,382 ms (`integer-product-bits`) | 319 ms |
| `seeded-16` | 1,134 ms (`integer-product-bits`) | 194 ms |

**Read fairly:**
- The SIMD build is no faster here: these integers are below the sizes where its kernels run.
- The smallest gains (14×–16×) are on tiny integrals, where fixed costs dominate both sides.
- The modules are 617 KB (plain) and 600 KB (SIMD).

## Budgets: the same stop time (owner's decision)

**Method:**
1. Take the 58 corpus cases on which TypeScript spends at least 100 ms.
2. Measure TypeScript's units per second over them, as total units over total time.
3. Work out how long TypeScript runs before its default budgets stop it.
4. Measure Rust's units per second in the plain WebAssembly build (the one the app will run) over the same cases.
5. Rust's budget is Rust's rate times TypeScript's time.

| Budget | TypeScript default | TypeScript rate | TypeScript stops after | Rust rate (plain) | Rust default |
| --- | ---: | ---: | ---: | ---: | ---: |
| Work | 2·10¹⁰ | 3.14·10⁷ per s | about 638 s | 6.06·10⁷ per s | 3.86·10¹⁰ |
| Allocation | 10¹² | 3.25·10⁹ per s | about 308 s | 3.78·10⁷ per s | 1.16·10¹⁰ |

**Every corpus case finishes:** the heaviest uses 4.2·10⁷ work and 4.9·10⁶ allocation, about 900 and 2,400 times below the defaults.

**Not carried over:** TypeScript's other two caps (2,048-bit integers, degree 256) have no Rust counterpart. Rust is limited only by work and allocation, so the three cap cases answer.

## Per case

TypeScript ÷ plain is shown where TypeScript answers; `–` marks cases with no TypeScript time (exponential atoms are not run) or no answer.

| Case | Parity | TypeScript ms | Native ms | Plain ms | SIMD ms | TypeScript ÷ plain |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `new-integration:\int \frac{1}{x^2+1}\,dx` | identical (antiderivative) | 32.9 | 0.62 | 1.41 | 1.39 | 23× |
| `new-integration:\int \frac{1}{x^5-x-1}\,dx` | identical (antiderivative) | 1248 | 14.2 | 21.2 | 22.2 | 59× |
| `new-integration:\int \frac{x}{x(x^2+1)}\,dx` | identical (antiderivative) | 32.8 | 0.57 | 1.01 | 1.02 | 32× |
| `new-integration:\int x^2\,dx` | identical (antiderivative) | 1.29 | 0.01 | 0.03 | 0.03 | 45× |
| `new-integration:\int x\,dx` | identical (antiderivative) | 0.85 | 0.01 | 0.02 | 0.02 | 39× |
| `new-integration:\int x/x\,dx` | identical (antiderivative) | 1.82 | 0.02 | 0.04 | 0.04 | 50× |
| `new-integration:\int \frac{0}{x-1}\,dx` | identical (antiderivative) | 2.96 | 0.01 | 0.03 | 0.03 | 92× |
| `new-integration:\int 0.100000000000000005\,dx` | identical (antiderivative) | 0.85 | 0.01 | 0.02 | 0.02 | 38× |
| `new-integration:\int \frac{1}{x^3+1}\,dx` | identical (antiderivative) | 51.2 | 1.08 | 1.88 | 1.94 | 27× |
| `performance:quintic` | identical (antiderivative) | 1242 | 13.2 | 21.3 | 22.0 | 58× |
| `performance:quintic-log` | identical (antiderivative) | 41.2 | 0.75 | 1.20 | 1.26 | 34× |
| `performance:quadratic` | identical (antiderivative) | 30.0 | 0.56 | 0.96 | 0.99 | 31× |
| `performance:quartic` | identical (antiderivative) | 67.8 | 2.77 | 4.74 | 4.85 | 14× |
| `performance:repeated-poles` | identical (antiderivative) | 37.6 | 0.64 | 1.07 | 1.11 | 35× |
| `performance:repeated-residues` | identical (antiderivative) | 13.5 | 0.21 | 0.38 | 0.38 | 35× |
| `performance:degree-loss` | identical (antiderivative) | 81.8 | 1.07 | 1.83 | 1.86 | 45× |
| `performance:seeded-0` | identical (antiderivative) | 30.7 | 0.28 | 0.48 | 0.49 | 64× |
| `performance:seeded-1` | identical (antiderivative) | 32.4 | 0.28 | 0.47 | 0.47 | 70× |
| `performance:seeded-2` | identical (antiderivative) | 10.3 | 0.20 | 0.38 | 0.35 | 27× |
| `family:1/x^{2}-1` | identical (antiderivative) | 30.5 | 0.53 | 0.88 | 0.92 | 35× |
| `family:1/x^{2}-2` | identical (antiderivative) | 30.8 | 0.72 | 1.23 | 1.25 | 25× |
| `family:x/x^{3}+1` | identical (antiderivative) | 54.4 | 1.27 | 2.13 | 2.17 | 26× |
| `family:1/x^{3}` | identical (antiderivative) | 2.92 | 0.06 | 0.10 | 0.09 | 31× |
| `family:2x+1/x^{2}+2x+1` | identical (antiderivative) | 20.1 | 0.23 | 0.37 | 0.39 | 54× |
| `family:x^{2}+3/x^{3}+x` | identical (antiderivative) | 27.1 | 0.44 | 0.70 | 0.71 | 38× |
| `family:1/x^{7}-1` | identical (antiderivative) | 172 | 2.84 | 4.66 | 4.92 | 37× |
| `family:1/x^{7}-x-1` | better (TypeScript stops: integer-product-bits) | 373 | 125 | 168 | 174 | – |
| `family:x^{3}+2/x^{3}-3x^{2}+3x-1` | identical (antiderivative) | 31.8 | 0.33 | 0.56 | 0.55 | 56× |
| `family:1/x^{4}+5x^{2}+4` | identical (antiderivative) | 177 | 2.97 | 4.87 | 5.00 | 36× |
| `family:x^{2}/x^{4}+1` | identical (antiderivative) | 77.0 | 3.13 | 5.11 | 5.33 | 15× |
| `seeded-0` | identical (antiderivative) | 19.5 | 0.20 | 0.34 | 0.35 | 57× |
| `seeded-1` | identical (antiderivative) | 21.4 | 0.20 | 0.35 | 0.35 | 61× |
| `seeded-2` | identical (antiderivative) | 2009 | 26.0 | 39.1 | 40.2 | 51× |
| `seeded-3` | identical (antiderivative) | 3.21 | 0.02 | 0.03 | 0.03 | 113× |
| `seeded-4` | identical (antiderivative) | 67.9 | 1.17 | 1.96 | 2.06 | 35× |
| `seeded-5` | identical (antiderivative) | 197 | 2.45 | 3.86 | 4.10 | 51× |
| `seeded-6` | identical (antiderivative) | 14.1 | 0.18 | 0.30 | 0.32 | 48× |
| `seeded-7` | identical (antiderivative) | 56.3 | 1.12 | 1.85 | 1.90 | 30× |
| `seeded-8` | identical (antiderivative) | 13.6 | 0.17 | 0.38 | 0.37 | 35× |
| `seeded-9` | better (TypeScript stops: integer-product-bits) | 2382 | 253 | 319 | 327 | – |
| `seeded-10` | identical (antiderivative) | 8190 | 132 | 172 | 175 | 48× |
| `seeded-11` | identical (antiderivative) | 21.2 | 0.22 | 0.37 | 0.37 | 57× |
| `seeded-12` | identical (antiderivative) | 236 | 2.95 | 4.83 | 4.83 | 49× |
| `seeded-13` | identical (antiderivative) | 18.9 | 0.17 | 0.31 | 0.30 | 61× |
| `seeded-14` | identical (antiderivative) | 375 | 4.48 | 7.36 | 7.16 | 51× |
| `seeded-15` | identical (antiderivative) | 176 | 2.47 | 4.14 | 4.00 | 43× |
| `seeded-16` | better (TypeScript stops: integer-product-bits) | 1134 | 152 | 194 | 202 | – |
| `seeded-17` | identical (antiderivative) | 20.8 | 0.21 | 0.36 | 0.35 | 58× |
| `seeded-18` | identical (antiderivative) | 217 | 3.20 | 5.20 | 5.29 | 42× |
| `seeded-19` | identical (antiderivative) | 140 | 2.11 | 3.37 | 3.52 | 41× |
| `seeded-20` | identical (antiderivative) | 50.1 | 1.03 | 1.74 | 1.79 | 29× |
| `seeded-21` | identical (antiderivative) | 84.5 | 0.88 | 1.45 | 1.50 | 58× |
| `seeded-22` | identical (antiderivative) | 22.6 | 0.20 | 0.35 | 0.34 | 65× |
| `seeded-23` | identical (antiderivative) | 22.3 | 0.21 | 0.36 | 0.36 | 62× |
| `normalization:\int \frac{x^2-1}{x-1}\,dx` | identical (antiderivative) | 6.91 | 0.03 | 0.05 | 0.05 | 146× |
| `normalization:\int \frac{1}{x}\cdot\frac{x}{x^2+1}\,dx` | identical (antiderivative) | 35.1 | 0.57 | 0.99 | 0.99 | 36× |
| `normalization:\int (x+1)^{-2}\,dx` | identical (antiderivative) | 5.35 | 0.06 | 0.10 | 0.10 | 52× |
| `normalization:\int \frac{1}{(x-1)^{3}}\,dx` | identical (antiderivative) | 8.19 | 0.09 | 0.17 | 0.16 | 49× |
| `normalization:\int (x^2+1)^{0}\,dx` | identical (antiderivative) | 1.78 | 0.01 | 0.03 | 0.03 | 62× |
| `normalization:\int -\frac{3}{x^2-4}\,dx` | identical (antiderivative) | 34.6 | 0.53 | 0.91 | 0.93 | 38× |
| `normalization:\int \frac{\frac{1}{x}}{x+1}\,dx` | identical (antiderivative) | 35.6 | 0.60 | 0.97 | 1.00 | 37× |
| `normalization:\int x-\frac{1}{x}\,dx` | identical (antiderivative) | 7.27 | 0.15 | 0.26 | 0.25 | 28× |
| `normalization:\int \frac{1}{2}x^{3}\,dx` | identical (antiderivative) | 2.63 | 0.02 | 0.04 | 0.04 | 74× |
| `normalization:\int 2.5x\,dx` | identical (antiderivative) | 1.36 | 0.01 | 0.02 | 0.02 | 63× |
| `normalization:\int \frac{1}{x-x}\,dx` | identical (error: division-by-zero) | 0.80 | 0.00 | 0.01 | 0.01 | – |
| `normalization:\int (x-x)^{0}\,dx` | identical (error: invalid-input) | 0.63 | 0.00 | 0.01 | 0.01 | – |
| `normalization:\int (x-x)^{-1}\,dx` | identical (error: division-by-zero) | 0.65 | 0.00 | 0.01 | 0.01 | – |
| `normalization:\int e^{x}\,dx` | identical (unsupported) | – | 0.00 | 0.01 | 0.01 | – |
| `normalization:\int \frac{e^{x}}{e^{x}}\cdot\frac{1}{x}\,dx` | identical (unsupported) | – | 0.00 | 0.06 | 0.01 | – |
| `normalization:\int \frac{x^{3}+1}{(x^{2}+1)^{2}(x-2)}\,dx` | identical (antiderivative) | 204 | 3.04 | 4.89 | 5.12 | 42× |
| `normalization:\int \frac{1}{x^{6}-1}\,dx` | identical (antiderivative) | 139 | 2.64 | 4.42 | 4.58 | 31× |
| `normalization:\int \frac{x^{5}}{x^{4}-1}\,dx` | identical (antiderivative) | 54.4 | 0.73 | 1.20 | 1.23 | 45× |
| `normalization:\int \frac{1}{(x^{2}-2)^{2}}\,dx` | identical (antiderivative) | 38.6 | 0.78 | 1.32 | 1.34 | 29× |
| `normalization:\int \frac{2x}{x^{2}+2x+5}\,dx` | identical (antiderivative) | 61.5 | 0.86 | 1.40 | 1.49 | 44× |
| `normalization:\int \frac{1}{x^{3}-2}\,dx` | identical (antiderivative) | 51.4 | 0.78 | 1.30 | 1.36 | 40× |
| `normalization:\int \frac{x}{x^{4}-4}\,dx` | identical (antiderivative) | 43.6 | 0.72 | 1.15 | 1.23 | 38× |
| `normalization:\int \frac{1}{x^{8}+1}\,dx` | identical (antiderivative) | 218 | 3.43 | 5.59 | 6.02 | 39× |
| `normalization:\int \frac{1}{t^{2}+1}\,dt` | identical (antiderivative) | 32.9 | 0.56 | 0.94 | 0.99 | 35× |
| `normalization:\int \frac{1}{z^{2}-3}\,dz` | identical (antiderivative) | 34.3 | 0.71 | 1.19 | 1.28 | 29× |
| `seeded-repeated-0` | identical (antiderivative) | 2123 | 30.2 | 44.4 | 46.8 | 48× |
| `seeded-repeated-1` | identical (antiderivative) | 3646 | 46.6 | 63.6 | 64.9 | 57× |
| `seeded-repeated-2` | identical (antiderivative) | 650 | 10.1 | 15.9 | 16.9 | 41× |
| `seeded-repeated-3` | identical (antiderivative) | 1315 | 19.2 | 28.4 | 30.1 | 46× |
| `seeded-repeated-4` | identical (antiderivative) | 1515 | 23.9 | 36.4 | 38.1 | 42× |
| `seeded-repeated-5` | identical (antiderivative) | 172 | 2.61 | 4.18 | 4.49 | 41× |
| `seeded-repeated-6` | identical (antiderivative) | 1392 | 22.4 | 34.4 | 36.1 | 41× |
| `seeded-repeated-7` | identical (antiderivative) | 929 | 14.8 | 22.9 | 24.4 | 41× |
| `seeded-repeated-8` | identical (antiderivative) | 313 | 4.73 | 7.80 | 8.35 | 40× |
| `seeded-repeated-9` | identical (antiderivative) | 4410 | 55.5 | 73.8 | 77.4 | 60× |
| `seeded-repeated-10` | identical (antiderivative) | 364 | 5.09 | 8.13 | 8.71 | 45× |
| `seeded-repeated-11` | identical (antiderivative) | 161 | 2.54 | 4.14 | 4.23 | 39× |
| `seeded-repeated-12` | identical (antiderivative) | 1793 | 26.4 | 40.1 | 40.8 | 45× |
| `seeded-repeated-13` | identical (antiderivative) | 546 | 7.35 | 11.8 | 12.2 | 46× |
| `seeded-repeated-14` | identical (antiderivative) | 194 | 2.62 | 4.19 | 4.31 | 46× |
| `seeded-repeated-15` | identical (antiderivative) | 294 | 4.63 | 7.64 | 7.82 | 38× |
| `seeded-repeated-16` | identical (antiderivative) | 119 | 1.85 | 3.04 | 3.15 | 39× |
| `seeded-repeated-17` | identical (antiderivative) | 1800 | 28.7 | 42.0 | 43.0 | 43× |
| `seeded-repeated-18` | identical (antiderivative) | 820 | 11.6 | 18.0 | 18.6 | 45× |
| `seeded-repeated-19` | identical (antiderivative) | 1014 | 14.6 | 23.2 | 24.2 | 44× |
| `seeded-repeated-20` | identical (antiderivative) | 360 | 5.38 | 9.12 | 9.31 | 39× |
| `seeded-repeated-21` | identical (antiderivative) | 2549 | 35.4 | 50.2 | 51.7 | 51× |
| `seeded-repeated-22` | identical (antiderivative) | 943 | 13.5 | 21.1 | 21.3 | 45× |
| `seeded-repeated-23` | identical (antiderivative) | 210 | 3.21 | 5.32 | 5.32 | 40× |
| `seeded-repeated-24` | identical (antiderivative) | 363 | 5.66 | 9.85 | 9.73 | 37× |
| `seeded-repeated-25` | identical (antiderivative) | 841 | 14.0 | 22.2 | 22.1 | 38× |
| `seeded-repeated-26` | identical (antiderivative) | 7154 | 78.1 | 99.4 | 99.9 | 72× |
| `seeded-repeated-27` | identical (antiderivative) | 3099 | 41.0 | 57.4 | 58.1 | 54× |
| `seeded-repeated-28` | identical (antiderivative) | 14.1 | 0.07 | 0.11 | 0.11 | 126× |
| `seeded-repeated-29` | identical (antiderivative) | 974 | 14.0 | 22.1 | 22.5 | 44× |
| `seeded-repeated-30` | identical (antiderivative) | 1062 | 14.1 | 22.4 | 22.9 | 47× |
| `seeded-repeated-31` | identical (antiderivative) | 481 | 5.62 | 8.97 | 9.36 | 54× |
| `seeded-repeated-32` | identical (antiderivative) | 144 | 2.35 | 3.78 | 3.91 | 38× |
| `seeded-repeated-33` | identical (antiderivative) | 2153 | 29.0 | 42.7 | 44.0 | 50× |
| `seeded-repeated-34` | identical (antiderivative) | 787 | 10.8 | 17.1 | 17.7 | 46× |
| `seeded-repeated-35` | identical (antiderivative) | 939 | 14.6 | 22.5 | 23.3 | 42× |
| `seeded-repeated-36` | identical (antiderivative) | 194 | 2.80 | 4.40 | 4.64 | 44× |
| `seeded-repeated-37` | identical (antiderivative) | 381 | 6.25 | 9.93 | 10.3 | 38× |
| `seeded-repeated-38` | identical (antiderivative) | 5835 | 68.3 | 88.8 | 90.7 | 66× |
| `seeded-repeated-39` | identical (antiderivative) | 780 | 10.8 | 17.3 | 17.4 | 45× |
| `new-integration:\int C\,dC` | identical (antiderivative) | 0.76 | 0.01 | 0.02 | 0.02 | 48× |
| `new-integration:\int \frac{t^3+1}{t^2-4}\,dt` | identical (antiderivative) | 50.4 | 0.69 | 1.15 | 1.17 | 44× |
| `new-integration:\int t^2\,dt` | identical (antiderivative) | 1.13 | 0.01 | 0.02 | 0.02 | 54× |
| `new-integration:\int \theta\,d\theta` | identical (antiderivative) | 0.73 | 0.01 | 0.01 | 0.02 | 51× |
| `new-integration:\int x_1\,dx_1` | identical (antiderivative) | 0.74 | 0.01 | 0.02 | 0.02 | 49× |
| `new-integration:\int y^2\,dy` | identical (antiderivative) | 1.15 | 0.01 | 0.02 | 0.02 | 53× |
| `e2e:\int 0^0\,dx` | identical (error: invalid-input) | 0.23 | 0.00 | 0.00 | 0.00 | – |
| `e2e:\int \frac{1}{y^5+\frac{y}{1+y^4}}-\frac{2y}{3}\,dy` | identical (antiderivative) | 188 | 3.20 | 5.07 | 5.20 | 37× |
| `core:x:[]/[1]` | identical (antiderivative) | 0.39 | 0.00 | 0.01 | 0.01 | 41× |
| `core:x:[3]/[1]` | identical (antiderivative) | 0.70 | 0.01 | 0.02 | 0.02 | 46× |
| `core:x:[1 0 1]/[-1 1]` | identical (antiderivative) | 12.6 | 0.18 | 0.31 | 0.30 | 41× |
| `core:x:[2]/[-1 1]` | identical (antiderivative) | 9.12 | 0.15 | 0.26 | 0.26 | 35× |
| `core:x:[1/2]/[1 0 1]` | identical (antiderivative) | 31.5 | 0.56 | 0.93 | 0.95 | 34× |
| `core:x:[2 3]/[-1 3 -5 7 -7 5 -3 1]` | identical (antiderivative) | 236 | 3.27 | 5.21 | 5.42 | 45× |
| `core:x:[-3/8 19/8]/[-1 1 -1 1]` | identical (antiderivative) | 174 | 2.78 | 4.53 | 4.72 | 38× |
| `core:x:[-1]/[0 0 1]` | identical (antiderivative) | 2.52 | 0.04 | 0.07 | 0.07 | 35× |
| `core:x:[2 -7 4]/[0 2 -3 1]` | identical (antiderivative) | 36.6 | 0.57 | 0.97 | 0.99 | 38× |
| `core:x:[1]/[-1 1]` | identical (antiderivative) | 10.3 | 0.16 | 0.27 | 0.30 | 38× |
| `core:x:[2]/[2 1]` | identical (antiderivative) | 10.2 | 0.16 | 0.28 | 0.27 | 37× |
| `core:x:[4]/[0 1]` | identical (antiderivative) | 4.60 | 0.13 | 0.22 | 0.23 | 21× |
| `core:x:[-3 3 1 2 1]/[1 2 1]` | identical (antiderivative) | 27.8 | 0.28 | 0.44 | 0.48 | 63× |
| `core:x:[3]/[1 1]` | identical (antiderivative) | 13.5 | 0.16 | 0.26 | 0.28 | 51× |
| `core:x:[-2 4 1 2 1]/[1 2 1]` | identical (antiderivative) | 29.1 | 0.27 | 0.45 | 0.51 | 64× |
| `core:x:[4]/[1 1]` | identical (antiderivative) | 8.88 | 0.15 | 0.27 | 0.28 | 33× |
| `core:x:[1]/[1]` | identical (antiderivative) | 0.60 | 0.01 | 0.01 | 0.01 | 41× |
| `core:x:[1]/[0 1]` | identical (antiderivative) | 4.07 | 0.13 | 0.22 | 0.23 | 19× |
| `core:x:[-1]/[1]` | identical (antiderivative) | 0.64 | 0.01 | 0.01 | 0.01 | 50× |
| `core:x:[2 3]/[1]` | identical (antiderivative) | 2.80 | 0.01 | 0.02 | 0.03 | 114× |
| `core:x:[2 4 6]/[1]` | identical (antiderivative) | 3.80 | 0.02 | 0.04 | 0.04 | 98× |
| `core:x:[1 1]/[0 0 1]` | identical (antiderivative) | 5.82 | 0.16 | 0.28 | 0.29 | 21× |
| `core:x:[2]/[0 1]` | identical (antiderivative) | 5.40 | 0.13 | 0.21 | 0.23 | 25× |
| `core:x:[2]/[1]` | identical (antiderivative) | 0.73 | 0.01 | 0.01 | 0.01 | 54× |
| `core:x:[0 2]/[1]` | identical (antiderivative) | 1.31 | 0.01 | 0.02 | 0.02 | 66× |
| `core:x:[1]/[1 -1 0 1]` | identical (antiderivative) | 132 | 1.89 | 3.05 | 3.15 | 43× |
| `core:x:[0 -2]/[1 0 2 0 1]` | identical (antiderivative) | 14.3 | 0.08 | 0.15 | 0.14 | 98× |
| `core:x:[-2]/[0 0 0 1]` | identical (antiderivative) | 3.21 | 0.05 | 0.09 | 0.09 | 36× |
| `core:x:[-1 0 2]/[0 0 1]` | identical (antiderivative) | 4.75 | 0.06 | 0.10 | 0.10 | 47× |
| `core:x:[9007199254740993/2]/[0 1]` | identical (antiderivative) | 5.85 | 0.13 | 0.23 | 0.23 | 25× |
| `core:x:[3/2]/[0 1]` | identical (antiderivative) | 6.37 | 0.13 | 0.22 | 0.23 | 29× |
| `core:z:[0 1]/[1]` | identical (antiderivative) | 0.77 | 0.01 | 0.02 | 0.02 | 49× |
| `core:x:[-392 51 -93 -7 -7]/[-49 49 -14 14 -1 1]` | identical (antiderivative) | 69.4 | 0.42 | 0.71 | 0.68 | 97× |
| `core:x:[-45 17 -16 -3 -3]/[-18 9 -12 6 -2 1]` | identical (antiderivative) | 71.9 | 0.42 | 0.68 | 0.69 | 106× |
| `core:x:[1]/[-2 1]` | identical (antiderivative) | 8.68 | 0.16 | 0.26 | 0.27 | 33× |
| `core:x:[2]/[-2 1]` | identical (antiderivative) | 11.5 | 0.15 | 0.26 | 0.27 | 45× |
| `core:x:[-324 54 -60 -6 -6]/[-108 36 -36 12 -3 1]` | identical (antiderivative) | 62.3 | 0.42 | 0.68 | 0.69 | 91× |
| `core:x:[1]/[-3 1]` | identical (antiderivative) | 8.85 | 0.16 | 0.26 | 0.26 | 34× |
| `core:x:[2]/[-3 1]` | identical (antiderivative) | 11.4 | 0.15 | 0.26 | 0.26 | 43× |
| `core:x:[-16 12 -8 -2 -2]/[-8 4 -8 4 -2 1]` | identical (antiderivative) | 60.1 | 0.41 | 0.75 | 0.76 | 80× |
| `core:x:[-12 6 -8 -2 -2]/[-4 4 -4 4 -1 1]` | identical (antiderivative) | 61.0 | 0.41 | 0.66 | 0.67 | 93× |
| `core:x:[-1 3 0 4 -1 3]/[0 -1 1 -2 2 -1 1]` | identical (antiderivative) | 93.9 | 0.95 | 1.57 | 1.57 | 60× |
| `core:x:[9007199254740993]/[1 0 1]` | identical (antiderivative) | 32.3 | 1.02 | 1.97 | 1.96 | 16× |
| `core:x:[1]/[2 0 1]` | identical (antiderivative) | 31.3 | 0.68 | 1.17 | 1.19 | 27× |
| `core:x:[1]/[1 -2 1]` | identical (antiderivative) | 8.46 | 0.06 | 0.11 | 0.11 | 75× |
| `core:x:[900719925474099312345]/[1]` | identical (antiderivative) | 1.50 | 0.01 | 0.02 | 0.02 | 74× |
| `core:x:[0 0 0 1]/[1]` | identical (antiderivative) | 1.28 | 0.01 | 0.02 | 0.03 | 53× |
| `core:t:[1 4]/[-4 0 1]` | identical (antiderivative) | 48.1 | 0.69 | 1.13 | 1.14 | 43× |
| `core:x:[1]/[-1 3 -3 1]` | identical (antiderivative) | 12.0 | 0.11 | 0.17 | 0.18 | 70× |
| `core:a:[1]/[1 0 1]` | identical (antiderivative) | 30.1 | 0.55 | 0.94 | 0.94 | 32× |
| `core:e:[]/[1]` | identical (antiderivative) | 0.41 | 0.00 | 0.01 | 0.01 | 45× |
