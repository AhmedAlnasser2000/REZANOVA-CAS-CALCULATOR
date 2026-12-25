# PRIMES1 — `rezanova-primes`: foundations and machine words (gates P0 and P1)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24; being built.** Roadmap: [primes-roadmap.md](primes-roadmap.md). Findings: `.memory/research/architecture/primes-findings-2026-12.md`.

## 1. Decisions

**From the roadmap** (owner, 2026-12-24):
- no GRH;
- every proved answer carries a certificate; the search code is untrusted; the small checker is machine-checked before the first release;
- probable answers always labelled; frozen test data only;
- depends on `rezanova-bigint` only;
- tables of about 150 KiB, none inside the checker;
- interfaces reviewed by Equation, Integration, Graphing and the numerics session;
- no CPU-specific code; switch points fixed in bits; identical results and work counts everywhere.

**For this gate** (owner, 2026-12-24):
- **Scope:** P0 and P1 together as one milestone, PRIMES1. Two commits (P0, then P1) in one pull request.
- **WebAssembly checks:** a test-only, never-shipped boundary crate `rezanova-primes-check` with raw exports, run by a Node script against golden files, as `rezanova-bigint-check` does. It joins the unsafe allow-list in `AGENTS.md` and in `tools/rust-core-policy-core.mjs`.
- **Frozen data:** generated now, in the study's cloud session, from PARI/GP 2.19.1 and FLINT, each set cross-checked by both. PRIMES1 commits only what it uses; the owner holds the rest with its provenance.

**Proposed in this spec** (approved by the owner, 2026-12-24):
- **One probable-prime test at every size:** strengthened BPSW (Baillie–Fiori–Wagstaff 2021). The roadmap's 13-base Sorenson–Webster test is kept as a test-only cross-check, not a product path, because it costs 13 rounds against BPSW's three.
- **Word primes are proved by Pratt certificates** (P1 factors p − 1 fully). The checker's first version, for Pratt trees, lands here; P2 extends it to Pocklington, BLS and big N.
- **The 64-bit hashed table is deferred.** It is a speed upgrade needing the full Feitsma–Galway list (gigabytes), which this session cannot fetch. It is measured and planned later.

**From the plan** (owner, 2026-12-24):
- **Micro-ECM uses Montgomery curves** (Suyama's parametrization) in PRIMES1. YAFU's own Montgomery version measured 40.66 µs at 64 bits, which meets the target. The Edwards torsion families move to P3.
- **The build is subagent-driven:** a fresh agent per task, and a fresh reviewer per task before the next starts. The implementation plan is in `.task_tmp/primes1/plan.md`.
- **Status line:** approved by the owner on 2026-12-24.

## 2. The contract (P0)

### 2.1 Answers
- **Primality:** `Prime(Certificate)`, `Composite(Witness)`, `Probable(Test)` or `Undecided(Effort)`.
  - A witness is a non-trivial factor, or a base for which a strong-probable-prime test fails. Both are checkable: a factor by dividing, a base by re-running the strong test to it. (The Lucas witness, for a number that only BPSW's Lucas part rejects, is checked by re-running the Lucas test.)
  - `Probable` names the test, e.g. `Bpsw2021`.
  - `Undecided` reports the effort spent when a budget stops the work.
- **Factorization:** sorted (prime, exponent) pairs, each prime with its status. It is "proved" when the product equals n and every prime carries a certificate. Composite parts left unsplit come with an effort ledger (method, parameters, curves, seed).
- **Canonical outputs:** factors sorted ascending; no output depends on the discovery order.

### 2.2 Work and memory
- **A `Meter` trait** supplied by the caller: `charge(Cost) -> Result<(), Stop>`. It uses `rezanova-bigint`'s `cost::Cost` (work units and words), so Equation's and Integration's contexts implement it directly and budgets keep one currency.
- **Charged before running,** at deterministic points only: per modular exponentiation, per curve, per rho batch, per sieve segment. Never inside digit-level loops.
- **Word-layer operations have declared costs:** one 64-bit modular multiplication is 1 unit, one 128-bit one is 4 units. Larger steps are counted in those units. The table is versioned (`COST_MODEL_VERSION`); a change needs Equation's review, as for `cost.rs`.
- **`Unmetered` and `Counting` meters** for tests: the counting meter writes the golden work-count files.

### 2.3 Randomness
- **A ChaCha12 stream generator** (32-bit add, xor and rotate: identical and fast on wasm32).
- **Keys** come from the input and a stage number by a fixed mixing of 64-bit words, the attempt index goes in the nonce, and the block index in the counter.
- **Ranges** by Lemire's rejection sampling.
- **No global state:** every randomized step takes its stream explicitly.

### 2.4 Rules every module keeps
- **Only bits:** thresholds and tables in bits, never in digits or limbs; no floating point, no timer, no thread count, no cache size.
- **Bounded:** every loop has a declared bound; an exhausted bound gives `Undecided` with its effort, never a panic or an endless loop.
- **No allocation in hot word paths.**

## 3. Machine words (P1)

| Module | Contents |
| --- | --- |
| `word/arith.rs` | Montgomery arithmetic modulo odd n < 2^64 (u128 products) and n < 2^128 (two-word Montgomery); `mulmod`, `powmod`, binary gcd, modular inverse, integer square and k-th roots, perfect-power test |
| `word/prime.rs` | Trial division by primes below 2^10; strengthened BPSW for u64 and u128: a base-2 strong test plus a strong Lucas test with the Selfridge parameters, the Lucas-V check and Euler's criterion on Q. If the Selfridge search finds no D below 2^10 (about 2^−107 such numbers are expected below 2^64 and none has been seen, but proved impossible there only for n ≡ 1 mod 8), strong tests to the prime bases 3 to 41 decide n in place of the Lucas part: with base 2 they are exact below ψ13 ≈ 3.317·10^24 (Sorenson and Webster, 2017), which covers every u64, and the answer keeps its usual form. For a u128 from ψ13 up that case is `Undecided` with no stop |
| `word/pratt.rs` | Pratt certificates for primes below 2^128: p − 1 fully factored by `word/factor/`, a witness for every prime factor, recursion down to leaves below 2^16 |
| `word/factor/` | The cascade to 128 bits: trial division; perfect powers; Pollard–Brent rho with batched gcds; SQUFOF and Hart's method below 62 bits; scalar micro-ECM on Montgomery curves by Suyama's parametrization (x-coordinates only: stage 1 by Lucas chains, stage 2 by baby steps and giant steps; a fixed (B1, B2, curve cap) per bit band); tiny ECM to 128 bits. Twisted Edwards curves with torsion (9–14 % more factors per curve) are evaluated in P3 (owner, 2026-12-24). Every step is bounded, and the order between micro-ECM and rho/SQUFOF/Hart is set by measuring native and wasm32 (§6) |
| `sieve.rs` | Small primes: a segmented sieve of Eratosthenes with mod-30 bytes, for tables and for ranges below 2^64, with a declared segment size (a function of the range, never of the machine) |
| `factored.rs` | The factored-integer type: canonical (prime, exponent) pairs with statuses; product check; merge; divisor count |
| `cert.rs`, `check.rs` | Certificate data types and the checker. The checker is self-contained: it uses only `rezanova-bigint` operations and its own trial division, and has no tables. v1 checks Pratt trees: the product equals p − 1; every factor is certified or a leaf below 2^16 proved by trial division; each witness has a^(p−1) ≡ 1 and a^((p−1)/q) ≢ 1 for every q |

**Public functions** (the interface the four sessions review):
- `is_prime_u64(n, &mut Meter) -> Primality`
- `is_prime_u128(n, &mut Meter) -> Primality` (both fast: `Probable(Bpsw2021)` or `Composite`; `is_prime_u128` alone has one open answer, `Undecided` with no stop, for an n from ψ13 ≈ 3.317·10^24 up whose Selfridge search finds no D, none known)
- `prove_u64` and `prove_u128`, returning `Prime(Certificate)`, `Composite` or `Undecided`
- `factor_u64` and `factor_u128` (`&mut Meter`) returning `Factorization`
- `next_prime_u64(n, &mut Meter)` and `prev_prime_u64(n, &mut Meter)`, returning `Result<Option<u64>, Stop>`: `Ok(Some(p))` for the prime, `Ok(None)` when there is none (`next_prime_u64(n)` for n ≥ 2^64 − 59, the largest prime below 2^64; `prev_prime_u64(n)` for n ≤ 2), and `Err(stop)` when the meter refuses a charge
- `primes_in(range) -> iterator`
- `check(&Certificate) -> bool`
- `certificate::to_text` and `from_text` (a canonical text form for storage and tests)

## 4. The check crate and CI

- **`crates/rezanova-primes-check`** (`cdylib` + `rlib`, `publish = false`, not shipped): raw exports with a length-prefixed wire format, like `rezanova-bigint-check`.
  - One `run(op, input)` covers classify, prove, factor, sieve, the rng stream and the meter counts.
  - A native `primes-bench` binary for measurements; timing never runs in CI.
- **`tools/primes-wasm-check.mjs`** runs both WebAssembly builds over the committed cases and compares every result, certificate and work count with the golden files written natively.
- **`tools/rust-core-steps.mjs`:**
  - `rezanova-primes-check` joins the WebAssembly builds, with two Node check steps (plain and SIMD);
  - `rezanova-primes` joins the 32-bit-digit test list, with a `limb32` feature passed through to bigint.
- **Policy:** `rezanova-primes-check` joins `UNSAFE_ALLOWED` (`tools/rust-core-policy-core.mjs`) and the boundary-crate list in `AGENTS.md`, as a test-only crate like `rezanova-bigint-check`.

## 5. Tests and frozen data

- **Frozen data** (PARI/GP 2.19.1, cross-checked with FLINT; seeds and commands in `tests/data/README.md`):
  - 5,000 random 64-bit odd numbers with factorizations and primality;
  - 5,000 random numbers below 2^40;
  - 5,000 64-bit semiprimes of two 32-bit primes;
  - 1,000 96-bit and 1,000 128-bit semiprimes;
  - 1,000 random 128-bit odd numbers;
  - boundary sets, not at every k: 2^k + j for −200 ≤ j ≤ 200 at 8 chosen k (16, 31, 32, 47, 48, 62, 63, 64), and 2^k + j for −100 ≤ j ≤ 100 at 7 chosen k (64, 80, 81, 82, 96, 127, 128);
  - all 2,314 base-2 strong pseudoprimes below 2^32.
- **Golden work counts:** per case, written by the counting meter natively and compared bit for bit on 32-bit digits and in both WebAssembly builds.
- **Forged certificates must be rejected:**
  - wrong factorization of p − 1;
  - a missing factor;
  - a witness of insufficient order;
  - a composite leaf;
  - leaves at 2^16 ± 1;
  - a certificate for p reused for p + 2.
- **Boundary suite:** 2^32, 2^63, 2^64 − 59 and 2^64 − 1, 2^128 − k, and squares and cubes of primes near the bounds.

## 6. Measurement targets (native, one thread; wasm32 measured beside)

| Function | Target | Reference (study) |
| --- | --- | --- |
| `is_prime_u64` on random odd input | under 1 µs | FLINT 0.10 µs; PARI 0.40 µs |
| `factor_u64` on a 64-bit semiprime | about 40 µs | YAFU scalar micro-ECM 32 µs (another CPU); FLINT 400 µs; PARI 275 µs |
| `factor_u64` on a random 64-bit number | under 20 µs | FLINT 18 µs; PARI 63 µs |
| `prove_u64` on a 64-bit prime | under 30 µs | — |
| `factor_u128` on a 128-bit semiprime | measured and reported; MPQS takes over from 100 bits in P4 | — |

The order between micro-ECM and rho/SQUFOF/Hart for each bit band is fixed by these measurements, natively and in wasm32, and recorded with the evidence.

### 6.1 Measurements (PRIMES1 Task 11, 2026-12-24)

**How.** `crates/rezanova-primes-check/src/bin/primes-bench.rs`, native and release, on the gate's build machine (an Intel Xeon vCPU at 2.10 GHz, 4 cores, Linux; one thread). Each input is timed 7 times in rounds over the whole set, and an input's figure is the smallest of its samples: this machine's throughput drifts by up to 1.7× over minutes, and a slow moment can only add, so the smallest sample is the least inflated estimate (`--stat median` keeps the plan's median-of-samples instead). The table gives the median and the 90th percentile over the set's inputs, the best of several runs, with the run's calibration figure (a fixed dependent-multiply loop, about 1,520 ns per 1,000 multiplications in a quiet window) printed beside them; repeated runs in a quiet window agree to about 1 %, and a loaded one can read 20 % high or more (see the semiprime figures below). The inputs are rows of the frozen files in `crates/rezanova-primes/tests/data/`, spread evenly: 2,500 of the 5,000 64-bit semiprimes and random 64-bit numbers, 2,218 primes, 24 of each wide semiprime set. "Before" is the same binary against the code as it stood before this task. Work is the `Counting` meter's exact count, so it carries no noise at all.

| Set | Before: median / p90 | After: median / p90 | Work before → after | Target |
| --- | --- | --- | --- | --- |
| `is_prime_u64`, random odd 64-bit | 40 ns / 638 ns | **42 ns** / 544 ns | 0 → 0 | under 1 µs ✅ |
| `factor_u64`, 64-bit semiprimes (two 32-bit primes) | 88.2 µs / 187 µs | **39.6 µs** / 103 µs | 38,634 → 21,542 | about 40 µs ✅ |
| `factor_u64`, random odd 64-bit | 48.2 µs / 3.38 ms | **14.3 µs** / 24.5 µs | 23,891 → 7,944 | under 20 µs ✅ |
| `prove_u64`, 64-bit primes | 48.9 µs / 3.41 ms | **15.5 µs** / 24.4 µs | 25,652 → 8,504 | under 30 µs ✅ |
| `prove_u64`, 32-bit primes | 6.2 µs / 11.5 µs | 3.3 µs / 5.1 µs | 3,108 → 1,779 | — |
| `factor_u128`, 96-bit semiprimes | 12.5 ms / 26.7 ms | 11.4 ms / 23.8 ms | 4,969,552 → 3,764,885 | measured |
| `factor_u128`, 128-bit semiprimes | 76.4 ms / 325 ms | 64.8 ms / 282 ms | 32,313,824 → 23,502,833 | measured |

After Task 11's fix round, in which a group's shared stage-2 inversion stopped letting one curve's result hide another's, the median work of `factor_u64` on random input is 7,916 (from 7,944) and of `prove_u64` on 64-bit primes 8,466 (from 8,504); the semiprimes' 21,542 and the 32-bit primes' 1,779 are unchanged, and so are the times, within the machine's noise (alternating runs of the two builds spanned the same 31–40 µs on the semiprimes).

`factor_u64` on a balanced 64-bit semiprime is 2.2× faster than before and meets the 40 µs figure the study took from YAFU on another processor; repeated runs of the final build read 39.5, 39.6, 39.7 and 39.9 µs in a quiet window. **That 39.6 µs is the smallest-sample figure on a quiet machine. The target was accepted as met on 2026-12-24 on this measure, on the condition that the rest is stated here:** this machine's speed drifts by up to 1.7× over minutes; a second set of runs of the same build gave 39.7, 39.4 and 47.9 µs over three runs, the last in a loaded window (21 % above 39.6); and with the plan's median-of-samples statistic (`--stat median`, each input's median of its 7 samples) the same set reads 62.6 µs. So on a loaded machine, or by the median of samples, the figure is above 40 µs; only the smallest sample in a quiet window meets it. Of those 39.6 µs the cascade spends about 28 in micro-ECM (four curves at B1 = 205 for the median row, two in step), 5 in the two certificates and 5 in trial division, BPSW and bookkeeping; the arithmetic runs at about 2.6 cycles per 64-bit Montgomery multiplication against a floor near 2.0 on this processor (two 64×64 multiplies on one port), so what is left is the product count, not the loop.

**Stage 1's Lucas chains.** Each prime power of B1 is multiplied in by a chain built from Montgomery's PRAC splits:
with r ≈ k/φ the descent subtracts e from d again and again, about 1.44·log2(k) additions, 8.7 products a bit against
the binary ladder's 10. Over a band's whole multiplier that is 14.7 % fewer products at B1 = 205 (2,509 against 2,940)
and 13.7 % with the golden ratio alone; an exhaustive search over a smaller move set, as a check on the rules, reached
13.1 %. Tiny ECM's plan searches three splits a prime rather than ten, which costs 0.45 ms once a factorization and
leaves stage 1 8.4 % shorter (10.6 % with all ten, at 1.4 ms).

**Each method alone, by band** (100 semiprimes a row, the smaller prime half or a third of the bits; medians):

| Bits | Shape | Hart | SQUFOF | micro-ECM | rho |
| --- | --- | --- | --- | --- | --- |
| 24 | half | **0.67 µs** | 0.94 µs | 2.3 µs | 1.0 µs |
| 24 | third | 1.8 µs | 1.1 µs | 1.2 µs | **0.38 µs** |
| 28 | half | 1.9 µs | **1.8 µs** | 2.6 µs | 2.0 µs (99 % split) |
| 28 | third | 5.9 µs | 2.2 µs | 1.3 µs | **0.65 µs** |
| 32 | half | 4.4 µs | 3.5 µs | **2.7 µs** | 3.7 µs |
| 32 | third | 17.7 µs | 3.3 µs | 1.4 µs | **0.72 µs** |
| 36 | half | 12.0 µs | 5.8 µs | **2.8 µs** | 6.2 µs |
| 36 | third | 31.2 µs | 6.9 µs | 2.7 µs | **1.2 µs** |
| 40 | half | 29.5 µs | 11.3 µs | **2.8 µs** | 11.1 µs |
| 40 | third | 101 µs | 12.4 µs | 2.7 µs | **2.1 µs** |
| 44 | half | 73.8 µs | 29.4 µs | **4.2 µs** | 21.0 µs |
| 44 | third | 400 µs | 26.2 µs | 4.1 µs | **2.2 µs** |
| 48 | half | 367 µs | 67.1 µs | **5.5 µs** | 27.7 µs |
| 48 | third | 809 µs | 54.3 µs | 5.5 µs | **3.9 µs** |
| 52 | half | 912 µs (96 % split) | 109 µs | **13.2 µs** | 80.3 µs |
| 52 | third | 2.25 ms (73 % split) | 112 µs | 6.5 µs | **6.4 µs** |
| 56 | half | 1.58 ms (76 % split) | 266 µs | **17.8 µs** | 166 µs |
| 56 | third | 3.81 ms (24 % split) | 296 µs | 8.9 µs | **6.5 µs** |
| 60 | half | 3.77 ms (47 % split) | 490 µs | **22.4 µs** | 319 µs |
| 60 | third | 3.83 ms (14 % split) | 592 µs | **11.2 µs** | 12.4 µs |
| 64 | half | — | — | **40.7 µs** | 669 µs |
| 64 | third | — | — | **13.6 µs** | 21.5 µs |

Every row is from one run of `primes-bench --methods` (3 samples an input, the smallest taken), which covers the eleven bands 24, 28, …, 64 in both shapes in about 20 seconds. Three repeats of the whole table with 7 samples gave the same quickest method in every row except at two near ties (28 bits half, where Hart's method and SQUFOF are within 0.2 µs, and 60 bits third, where micro-ECM and rho are within about 3 µs). Between runs a figure moves by up to about 30 % (rho at 52 bits half read 63 to 80 µs), and micro-ECM's by more (40.7 to 60.8 µs at 64 bits half, 11.2 to 16.8 µs at 60 bits third, 1.2 to 2.3 µs at 24 bits half), which changes no other row's order. With the smaller prime a third of the bits, rho alone is quicker than a curve up to 56 bits, by 0.1 to 2.4 µs from 36 bits; with balanced primes it is 2 to 16 times slower than a curve from 36 to 64 bits, and the order below follows the balanced rows. (In the cascade the 36-bit unbalanced shape does not reach these methods: its smaller prime, about 12 bits, is below 2^12, and trial division removes it.)

So the order is: rho first below 2^32, where its handful of iterations beats a curve; micro-ECM first from there to 2^64; SQUFOF and then Hart's method only as fallbacks below 2^62 (Hart's 2^16-step bound fails on most balanced semiprimes above 52 bits, which was the 3.4 ms tail of `factor_u64` on random input); tiny ECM and rho above 2^64. With balanced primes Hart's method is the quickest of the four at 24 bits, by a third of a microsecond; at 28 bits it and SQUFOF are a near tie, from 32 bits it falls behind, and it collapses above 52, so rho keeps the band below 2^32 on its own: one threshold, and the inputs there are a small part of any factorization's time.

**wasm32**, both builds, through the test wire (`node tools/primes-wasm-check.mjs --bench`, Node 26; every figure includes one `run_case` round trip of about 1.5 µs, and `--bench` is never used by CI):

| Set | Before (plain) | After (plain) | After (SIMD) |
| --- | --- | --- | --- |
| `is_prime_u64`, random odd 64-bit | 1.9 µs | 1.4 µs | 1.4 µs |
| `factor_u64`, 64-bit semiprimes | 359 µs | 167 µs | 163 µs |
| `factor_u64`, random odd 64-bit | 202 µs | 48.4 µs | 49.8 µs |
| `prove_u64`, 64-bit primes | 210 µs | 55.9 µs | 57.4 µs |
| `factor_u128`, 96-bit semiprimes | 51.7 ms | 42.2 ms | 41.4 ms |
| `factor_u128`, 128-bit semiprimes | 199 ms | 158 ms | 155 ms |

wasm32 is 3 to 4 times slower than native on the 64-bit paths, as §8 expected: the engine has no 64×64→128 multiply. The two sides of that ratio are not measured alike: a native figure is the smallest of an input's 7 samples and a wasm32 one the median of its 5, the wasm32 sets are smaller (1,000 rows for `is_prime_u64`, 300 for each other 64-bit set and 10 and 6 wide semiprimes, against the native 2,500, 2,218 and 24), and the `prove_u64` set differs slightly (the wasm32 tool takes the random file's primes and one prime of each 128-bit semiprime, the native one both primes of each). So the ratio is an estimate, not a controlled comparison. SIMD128 changes nothing (it has no 64-bit integer multiply either), so the two builds are within the measurement's noise of each other. The method order per band was not measured in wasm32 band by band: it is inferred from the slowdown being about the same on every 64-bit path, which leaves the native order in place in both builds.

**Changes and their measured effect** (native, 64-bit semiprimes unless stated; each figure was taken with this same tool as the change landed, so the ladder shows direction and size, not one controlled run): the subtracting form of Montgomery reduction, 1.55 ns a product against 2.4 (88 → 69 µs); trial division by the primes below 2^12 instead of 2^16, 0.37 µs against 11 µs an input (69 → 56); the bands' curves two in step (56 → 45); rho before the curves below 2^32, the perfect-power test restricted to the exponents a part's floor allows, and a part below the square of the first untried prime taken as prime without a test (45 → 43); Euler's criterion as a filter before a witness candidate's powers (43 → 42.6, and `prove_u64` 21.7 → 16.3 µs); SQUFOF and Hart's method after the curves (the random-input p90 from 3.38 ms to 24.7 µs). Then three changes inside the curves: Lucas chains in place of the stage-1 ladder (14.7 % off stage 1 at B1 = 205, 42.6 → 41.1 µs), stage 2's baby and giant steps normalized by one inversion so that a pair costs one product instead of two (41.1 → 40.6), and that inversion and the curve set-up's shared across the curves that run in step (40.6 → 39.6). Tiny ECM's cap rose from 200 to 384 curves, which splits all 1,000 frozen 128-bit semiprimes (five needed 237 to 353 curves) at the same median and p90.

## 7. Delivery

- **Commit 1 (P0):** the crate's skeleton, answers, meter, ChaCha, the check crate, the CI and policy wiring, the golden-file machinery.
- **Commit 2 (P1):** the word layer, Pratt certificates and the checker, the frozen data, the measurements.
- **Before commit 2,** the owner relays the interface (§3, "Public functions"; §2) to the four reviewing sessions.
- **One pull request.**
- File caps: 1,300 code lines and 1,500 for tests, per file.
- **The bigint agent:** nothing is asked; the word layer is self-contained.

## 8. Risks

- **wasm32's missing 64×64→128 product:** micro-ECM and Montgomery arithmetic may run 3–5× slower in the browser. That is why the method order is measured on both.
- **Pratt certificates for 128-bit primes** need p − 1 factored to 128 bits. A hard p − 1 can exhaust the budget and return `Undecided`; P2's Pocklington and BLS proofs need only part of p − 1.
