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
  - A witness is a non-trivial factor, or a base for which a strong-probable-prime test fails. Both are checkable.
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
| `word/prime.rs` | Trial division by primes below 2^10; strengthened BPSW for u64 and u128: a base-2 strong test plus a strong Lucas test with the Selfridge parameters, the Lucas-V check and Euler's criterion on Q |
| `word/pratt.rs` | Pratt certificates for primes below 2^128: p − 1 fully factored by `word/factor.rs`, a witness for every prime factor, recursion down to leaves below 2^16 |
| `word/factor.rs` | The cascade to 128 bits: trial division; perfect powers; Pollard–Brent rho with batched gcds; SQUFOF and Hart's method below 62 bits; scalar micro-ECM on Montgomery curves by Suyama's parametrization (x-only ladder, a fixed (B1, curve cap) per bit band); tiny ECM to 128 bits. Twisted Edwards curves with torsion (9–14 % more factors per curve) are evaluated in P3 (owner, 2026-12-24). Every step is bounded, and the order between micro-ECM and rho/SQUFOF/Hart is set by measuring native and wasm32 (§6) |
| `sieve.rs` | Small primes: a segmented sieve of Eratosthenes with mod-30 bytes, for tables and for ranges below 2^64, with a declared segment size (a function of the range, never of the machine) |
| `factored.rs` | The factored-integer type: canonical (prime, exponent) pairs with statuses; product check; merge; divisor count |
| `cert.rs`, `check.rs` | Certificate data types and the checker. The checker is self-contained: it uses only `rezanova-bigint` operations and its own trial division, and has no tables. v1 checks Pratt trees: the product equals p − 1; every factor is certified or a leaf below 2^16 proved by trial division; each witness has a^(p−1) ≡ 1 and a^((p−1)/q) ≢ 1 for every q |

**Public functions** (the interface the four sessions review):
- `is_prime_u64(n, &mut Meter) -> Primality`
- `is_prime_u128(n, &mut Meter) -> Primality` (both fast: `Probable(Bpsw2021)` or `Composite`)
- `prove_u64` and `prove_u128`, returning `Prime(Certificate)`, `Composite` or `Undecided`
- `factor_u64` and `factor_u128` (`&mut Meter`) returning `Factorization`
- `next_prime_u64` and `prev_prime_u64`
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
  - boundary sets at 2^k ± 200 (k = 16 … 64) and 2^k ± 100 (k = 64 … 128);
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
