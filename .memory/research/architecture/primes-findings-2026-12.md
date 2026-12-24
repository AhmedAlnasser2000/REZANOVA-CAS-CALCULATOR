# Number theory (`rezanova-primes`): findings from the study (December 2026)

These are the condensed findings behind the shared number-theory crate (working name `rezanova-primes`).
- The owner's decisions are in `AGENTS.md` (**Sharing**) and `.memory/decisions.md` (2026-12-24, the number-theory exception).
- This note holds the evidence and the open design points, for the primes session, the outside review and every agent that uses the crate.

**Provenance.** This is our own study.
- **What we did:** built and ran PARI/GP 2.19.1, YAFU 3.1.9, FLINT (development head `63e7638`, 2026-12-23), GMP-ECM 7.0.5, primecount 9.1 and primesieve 13.0; read their source and documentation; read the papers in §10.
- **Our own words only.** It contains no code from these tools, and none may be taken. Their licences: PARI GPL; YAFU public domain except its small quadratic sieve `kmpqs` (GPL); FLINT LGPL; GMP-ECM LGPL/GPL; primecount and primesieve BSD-2; msieve public domain. We are Apache-2.0.
- **Who checked what:** five agents read the sources. The lead session checked every claim this note relies on, live or at the source (§8).
- **Measurements are our own:**
  - one 4-core Intel Xeon cloud machine at 2.3 GHz, with AVX-512 IFMA (so YAFU's and FLINT's fastest paths ran), Ubuntu 24.04, gcc;
  - one thread per run, one input per size from a fixed seed;
  - a 2-minute cap per case for the later parts, and in those parts two single-threaded runs at a time;
  - treat times as ±20 %.

## 1. Live measurements (our targets)

**Proving and testing primality** (one random prime per size; times per call):

| digits | FLINT BPSW | PARI BPSW | FLINT proof | PARI `isprime` |
|---|---|---|---|---|
| 100 | 0.20 ms | < 0.3 ms | 7.6 ms | 1 ms (uses the N−1 shortcut, §8) |
| 200 | 0.39 ms | 0.3 ms | 0.13 s | 0.48 s |
| 300 | 1.0 ms | 1.3 ms | 0.40 s | 1.8 s |
| 500 | 6.0 ms | 5.3 ms | 2.4 s | 5.5 s |
| 700 | 9.1 ms | 14 ms | 9.9 s | 18.5 s |
| 1,000 | 23 ms | 35 ms | 46 s | 85 s |
| 1,500 | 102 ms | 104 ms | 191 s | 420 s |
| 2,000 | 131 ms | 248 ms | over 600 s | not run (FLINT already failed) |
| 3,000 | 366 ms | 663 ms | — | — |

- FLINT proves by n±1 tests when they apply, otherwise ECPP from 82 bits. PARI uses APR-CL below 768 bits and ECPP above.
- **PARI ECPP certificates (`primecert`):**
  - 300 digits: 2.1 s to prove, 42 steps, 31 KB of text, checked in 0.17 s;
  - 1,000 digits: 97 s to prove, 133 steps, 278 KB, checked in 6.8 s.

**Machine words** (10,000 inputs each; time per input):

| input | FLINT | PARI | YAFU (its own docs, other CPU) |
|---|---|---|---|
| factor a 64-bit semiprime (two 32-bit primes) | 400 µs | 275 µs | 32 µs (Edwards micro-ECM, i7-1165G7) |
| factor a random odd 64-bit number | 18 µs | 63 µs | — |
| test a random odd 64-bit number | 0.10 µs | 0.40 µs | — |

**Factoring balanced semiprimes N = p·q** (one N per size; seconds, one thread; 2-minute cap):

| digits | PARI `factorint` | FLINT `fmpz_factor` | YAFU (MPQS / SIQS, AVX-512) |
|---|---|---|---|
| 20 | 0.001 | 0.002 | — |
| 30 | 0.004 | 0.005 | — |
| 40 | 0.026 | 0.031 | 0.09 (whole program) |
| 50 | 0.25 | 0.11 | 0.10 |
| 55 | 0.92 | 0.56 | 0.31 |
| 60 | 3.5 | 2.3 | 1.1 |
| 65 | 11.8 | 5.0 | 3.0 |
| 70 | 32 | 20 | 7.8 |
| 75 | 108 | 59 | 15 |
| 80 | over 120 | 103 | 46 |
| 85 | — | over 120 | over 120 |

- YAFU's plain C build is about 2.2× slower than its AVX-512 build (its own measurement at 77 digits: 45.2 s against 20.2 s).
- YAFU's own docs give about 100 s for 90 digits with 4 threads (i5-11600K), and put NFS ahead from about 95–100 digits.

**ECM on a 100-digit number** (seconds per curve, one thread, default B2):

| B1 | GMP-ECM (Montgomery, batch stage 1) | YAFU (Edwards, AVX-512, 8 curves at once) |
|---|---|---|
| 50,000 | 0.08 | — |
| 250,000 | 0.44 | — |
| 1,000,000 | 0.98 | 0.25 |
| 3,000,000 | 3.7 | — |

- GMP-ECM's expected curve counts at B1 = 10^6: 1,071 for a 35-digit factor and 10,283 for a 40-digit one.
- YAFU's automatic `factor()` on a 100-digit N hiding a 20-, 25- or 30-digit prime took 0.39 s, 2.8 s and 14 s. The 35-digit case passed the 2-minute cap.

**Counting primes** (one thread):

| x | primecount π(x) (Gourdon) | primesieve (count by sieving) | PARI `primepi` |
|---|---|---|---|
| 10^9 | — | 0.06 s | 0.024 s |
| 10^10 | 0.008 s | 0.93 s | 0.17 s |
| 10^11 | — | 11 s | 6.0 s |
| 10^12 | 0.015 s | over 120 s | over 120 s |
| 10^14 | 0.13 s | — | — |
| 10^16 | 3.0 s | — | — |
| 10^18 | 43 s | — | — |
| 10^19 | over 120 s | — | — |

**Other functions** (one thread):

| task | PARI | FLINT |
|---|---|---|
| partitions p(10^6), p(10^8), p(10^10) | 3 ms, 83 ms, 26.6 s (no error bound) | 1 ms, 9 ms, 76 ms (rigorous bound) |
| partitions p(10^12), p(10^14) | over 120 s | 1.3 s, 17.8 s (p(10^14) has 11.1 million digits) |
| Bernoulli B_n, n = 10^4, 3·10^4, 10^5 | 18 ms, 107 ms, 1.38 s (ζ method) | 8 ms, 78 ms, 0.37 s (multimodular above n ≈ 18,000); 2.3 s at 3·10^5 |
| factorial 10^6!, 10^7! | 0.18 s, 4.4 s | 0.15 s, 1.9 s |
| class group of Q(√D), −D prime of 20, 30, 40, 50, 60 digits | 5 ms, 0.64 s, 1.7 s, 7.7 s, over 120 s (`quadclassunit`, **assumes GRH**) | — |
| discrete log modulo a safe prime p = 2q + 1 of 20, 30, 40, 60 digits | 0.12 s, 2.7 s, 68 s, over 120 s (`znlog`) | — |

Two test-script errors were found and fixed during the run: a wrong 64-bit input file and a looping discriminant search. The values above come from the corrected runs.

## 2. Strongest known methods, by task and size

**Deciding primality**
- **Up to 2^64:**
  - a base-2 strong test plus one second base chosen from a hashed table, built from the Feitsma–Galway list of base-2 pseudoprimes (FLINT: at most two Miller–Rabin rounds);
  - or a fixed base set (7 bases suffice).
  - This is a proof, with no certificate needed.
- **Up to 3.3·10^24 (about 2^81.5):** the first 13 primes as bases (Sorenson–Webster 2017). This is also a proof.
- **Above that:** BPSW is the probable-prime test. Baillie–Fiori–Wagstaff (2021) strengthen it at almost no cost.
  - PARI uses base 2 plus an "almost extra strong" Lucas test.
  - FLINT uses base 2 plus a plain Lucas test, although its docs say "strong".

**Proving primality**
- **First, N−1 and N+1 proofs** (Pocklington, Brillhart–Lehmer–Selfridge) when enough of N±1 factors. Check cheaply that it is feasible, as FLINT does (lcm(F₁, F₂)³ > N).
- **Otherwise ECPP:**
  - FLINT from 82 bits, using the fastECPP design with Weber class-field towers;
  - PARI from 768 bits, with APR-CL below.
  - FLINT was about 2× faster than PARI in our runs (§1).
  - Both compute class polynomials themselves; PARI uses an integer CRT method. The checker never trusts the class polynomial, so that step needs no proof.
- **APR-CL** (PARI, FLINT, YAFU) gives no certificate. It can serve only as an independent cross-check.
- **Records:** ECPP proved a 109,297-digit prime in 2025 (Enge, about 25 CPU-years). Machine-checked checkers exist for Pocklington and ECPP certificates in Coq (CoqPrime) and for Pocklington in Lean 4 (`PrimeCert`).

**Factoring, by size** (YAFU's choices, which match the measurements)
- **Up to 64 bits:** trial division to 10^4, then Edwards micro-ECM with fixed (B1, curve cap) per bit band, chosen for a failure rate of about 10^−7. FLINT uses trial division, Hart's one-line method, SQUFOF and rho instead; YAFU measured micro-ECM as faster.
- **64–128 bits:** tiny ECM aimed at bits/3 − 2 bits, then MPQS.
- **Up to about 148 bits (44 digits):** a single-large-prime MPQS with a parameter table per 4-bit band (`kmpqs`). It beats SIQS there, and its plain C build is only 1.5–1.8× slower than its AVX-512 build.
- **45 to about 95–100 digits:** SIQS, with double large primes from 70 digits.
- **Above about 95–100 digits:** the general number field sieve (YAFU's default switch is 95 digits; tuned machines give 96.8–102.4).
  - None of the five tools does all of NFS in-house: YAFU calls external GGNFS sievers and msieve; PARI and FLINT have no NFS.
- **ECM before sieving:** decided by a Bayesian rule over expected finds per factor size (YAFU: 17 % less time at 80 digits, 25 % at 90, against a fixed ratio). Its inputs are a cost model and the work done, so with a declared cost model the decision is identical on every platform.

**ECM**
- **Curves:**
  - Montgomery x-only curves (6 multiplications per add, 5 per doubling);
  - or twisted Edwards a = −1 curves with extra torsion (family iv), built with no inversion: 9–14 % more factors per curve than Suyama's, and 15–30 % fewer multiplications per bit (YAFU).
- **Stage 1 in batch mode:** multiply all prime powers up to B1 into one scalar by a product tree, then run one ladder (GMP-ECM). Its work depends on B1 alone, so a stage-1 record is a single number.
- **Stage 2:**
  - the polynomial continuation for mid-sized B2: a product tree for F, a Newton reciprocal, then transposed (Tellegen) multipoint evaluation;
  - the EDS continuation for very large B2 (YAFU measured it 1.5–2× faster from B2 ≈ 10^9).
- **Default schedule:** GMP-ECM's published B1/B2/curve table, for example 50-digit factors at B1 = 43·10^6.

**The quadratic sieve**
- **Polynomials:** Gray-code switching of the B values, and a Knuth–Schroeppel multiplier.
- **Sieving:**
  - small primes up to a fixed bound of 256 are skipped and corrected for (YAFU's sweep found tuning no better);
  - primes from 2^13 to 2^16 are resieved rather than divided;
  - primes larger than the interval are handled by direct interval sieving (each hits at most once per side, so no bucket sort) at smaller sizes and by a bucket sieve at larger ones. YAFU chooses by its L2 cache; Gemini suggests buckets above about 70 digits. Ours must be a fixed rule by input size, measured on our portable code.
- **Relations:** double large primes, with union-find cycle counting, then filtering (singletons, duplicates, cliques, structured Gaussian elimination) before the linear algebra.
- **Linear algebra:** block Lanczos on 64-bit blocks.
- **Cofactors:** Bernstein's batch smoothness test.
- **PARI's weaknesses to avoid:** no cache blocking, no resieving, single large prime only.

**Counting primes**
- **Gourdon's algorithm** (primecount's default above 10^8):
  - a linear counter array with batch counting instead of a Fenwick tree (disabling batch counting made it more than 20× slower);
  - a φ(x, a) cache;
  - every result checked against Li(x) with Schoenfeld's bound, as a sanity check only. That bound assumes RH, and it holds unconditionally only for 2657 ≤ x ≤ 1.4·10^25 (Büthe, Math. Comp. 2016), extended to 1.101·10^26 (arXiv 2109.02249). At 10^18 the bracket is about 1.6·10^9 wide.
- PARI is O(x) beyond about 2^41.
- **Record:** π(10^29), 2022.

**Sieving**
- primesieve's layout: 30 numbers per byte, sieving primes grouped by residue class so each wheel turn clears 8 bits with one bounds check, an overflow area, a bucket sieve for large primes, and pre-sieving of primes ≤ 163 from 123 KiB of tables (up to 30 % faster).
- None of this needs SIMD.

**Modular structure**
- **Square roots mod p:** dispatch on p mod 8 and the 2-adic valuation of p−1 (Tonelli–Shanks or Cipolla), returning the smaller root.
- **k-th roots:** Adleman–Manders–Miller.
- **Discrete logarithms:** Pohlig–Hellman with baby-step giant-step or rho, and index calculus for a large prime part of the order (PARI).
- **Canonical roots:** PARI's k-th roots mod p change with the random seed (§8), so we must fix a canonical root.

**Combinatorial integers**
- **Bernoulli numbers:** the ζ method below n ≈ 18,000, Harvey's multimodular method above (FLINT). The multimodular method is pure word arithmetic, which suits WebAssembly.
- **Partitions:** the Hardy–Ramanujan–Rademacher series with a rigorous error bound and extraction of the unique integer (FLINT; Johansson 2012). PARI's version has no error bound.
- **Factorials:** dyadic products of odd parts (PARI) or the prime swing.
- **Binomials:** built prime by prime from Kummer's theorem.

**Quadratic forms**
- NUCOMP and NUDUPL with a partial half-gcd.
- Class numbers:
  - by enumeration, O(|D|^1/2), unconditional (FLINT);
  - by the subexponential method, which assumes GRH (PARI's `quadclassunit`);
  - PARI's `qfbclassno` is unconditional only for |D| < 2·10^10.

## 3. What the references do that we must not

- **Answers that are not what they claim:**
  - PARI 2.19.1's certificate checker accepts forged certificates (§8).
  - PARI's default `isprime` accepts a cofactor of N−1 on BPSW alone.
  - PARI returns factors as BPSW probable primes, with no certificate.
  - FLINT's "proved" test is GRH-conditional on CPUs with AVX-512 IFMA.
  - PARI's partitions have no error bound, and its class groups assume GRH.
- **Results or work that change with the platform:**
  - thresholds and tables counted in machine words (PARI, GMP-ECM, FLINT), so they differ between 32- and 64-bit builds;
  - libm `log`/`pow` in sieve thresholds and multiplier scores;
  - cache-size detection and per-machine tuning files (YAFU, GMP-ECM, primesieve), which the owner ruled out for us on 2026-12-24;
  - the proof method chosen by thread count or CPU features (FLINT).
- **Results that change from run to run:**
  - seeds from the operating system, the clock or global state (YAFU, GMP-ECM);
  - relations in hash or thread order (PARI, FLINT, YAFU);
  - random Lanczos start vectors;
  - factor lists in discovery order (FLINT);
  - ECPP candidates chosen by a cache of earlier work (FLINT);
  - stop rules driven by the wall clock (YAFU's online tuner, primecount's load balancers).

Our rule follows from these: every choice is a function of the input and of declared constants stated in bits, and nothing a timer or a thread count observes may change what is computed.

## 4. Design (proposed by the study, with the owner's decisions of §9 and the outside review of §8 folded in)

- **A status on every answer:** proved (certificate attached), probable (the test named) or undecided. GRH-conditional answers never appear (owner, 2026-12-24).
- **Certificates and a small checker:**
  - our own format, with export to PARI's `primecert` and Primo formats for cross-checking;
  - a witness for every prime in an N±1 proof;
  - leaves that go down to small primes by trial division below 2^16 or short Pocklington steps, so no table lies inside the checker; the 64-bit table serves fast queries and the untrusted prover only;
  - ECPP steps that check gcd(N, 6) = 1, gcd(4a³ + 27b², N) = 1, P on E, 1 < q < N, q | m with an explicit cofactor k, the exact Hasse condition (r² ≤ q and (r − 1)^4 > N), gcd(Z, N) = 1 for Q = [k]P, and for [q]Q both Z ≡ 0 and gcd(Y, N) = 1, which rejects a (0:0:0) result modulo a factor;
  - PARI's two forgeries, and adversarial certificates for every edge case modulo one factor of a composite, kept as permanent tests.
- **Factorizations:** the product of the factors equals n, and every factor carries a primality certificate. An unfinished factorization reports the composite part and an effort ledger (curves, B1, B2), stated as effort, not as a proof.
- **Deterministic randomness:**
  - a counter-based generator on 64-bit words;
  - one stream per (input, stage, attempt);
  - canonical choices (the smallest root);
  - in a batch, the lowest index wins once all lower ones are done.
  - Parallel jobs are pure functions of (input, job index), so the app can spread them over browser workers and get the same answer with any number of workers.
- **A work meter in declared units** (curves, polynomials, modular multiplications by size), so Equation's work budgets stop at the same point everywhere. Golden work counts per input are checked in tests (YAFU's idea).
- **Resumable state:** a partial-factorization state machine (PARI's `ifac`) and resumable proofs (PARI's `stopat`), so the browser can work in chunks and cancel cleanly.
- **Tables:**
  - our own 64-bit hash table, regenerated from the public Feitsma–Galway data (FLINT's table is LGPL, so we do not take it): about 64 KiB;
  - pre-sieve tables: about 64 KiB;
  - compressed class polynomials: about 40 KiB.
  - The owner set the budget at about 150 KiB, none of it inside the checker (§9).
- **Randomness:** ChaCha (32-bit add, xor and rotate), so it is identical and fast on wasm32, with Lemire's rejection sampling (outside review).
- **The build order** is in the roadmap (`docs/architecture/primes/primes-roadmap.md`, gates P0–P10).

## 5. What the integer layer would need

Each item is asked from the bigint agent in writing, from the crate's spec.
- Montgomery residues that stay in form (multiply, square, add, subtract), ideally allocation-free for a fixed width. ECM, Miller–Rabin and Lucas chains live on these.
- Product and remainder trees: batch trial division, batch smoothness, stage-2 trees, CRT.
- Fast products with transform reuse, for ECM's stage-2 polynomials.
- A faster small gcd and modular inverse.
- Fast `isqrt` and perfect-power detection.
- A seeded random integer below a bound.
- The small fixed-size path, shared with the numerics crate's request.

## 6. Correctness plan (proposed)

1. **A small trusted checker**, tested with forged certificates (PARI's two first) and planted faults: a dropped witness, a swapped point, a wrong curve order, a bound off by one.
2. **Independent references as frozen data:** factorizations, certificates and π(x) values from PARI, FLINT, YAFU and primecount, generated once; the Feitsma–Galway list; published π(x), Bernoulli and partition values.
3. **Determinism tests:** fixed seeds compared bit for bit and work count for work count across 32- and 64-bit digits, native and WebAssembly, and job orders. SIQS filtered matrices and null-space vectors must be identical across digit sizes.
4. **The machine-checked checker** (owner decision), with the tool chosen in its own study step. CoqPrime and Lean's `PrimeCert` show it is feasible for Pocklington and ECPP certificates.
5. **Edge suites from the outside review:**
   - word boundaries at 2^32, 2^63, 2^64 − k and 2^128 − k;
   - canonical roots (p ≡ 1 mod 8, gcd(k, p−1) > 1, a ≡ 0);
   - Gourdon at x = p², p³, p⁴ ± 1;
   - BLS forgeries;
   - memory caps beside work budgets.

## 7. Findings for the workspaces

- **Equation:** its radical simplification (`presentation/values.rs`) and cyclotomic prime divisors (`core/algebraic/cyclotomic.rs`) factor by trial division. x² = N took 22 s for a 22-digit product of two primes. YAFU, PARI and FLINT split that N in milliseconds (§1).
- **Integration:** it has Pratt certificates and Pollard–Brent (`irreducible.rs`) and trial-division factoring (`reduced_class.rs`, `fq_order.rs`). The crate's certified factorization fits these uses. Integration's frozen records change only if they record factor order or certificates; its session decides.
- **Graphing:** its word-size primes for transforms need nothing from the crate.
- **The numerics session:** partitions and Bernoulli numbers through ζ need rigorous floats. The dependency direction is open.

## 8. Checked during the study (corrections and surprises)

- **PARI 2.19.1 `primecertisvalid` accepts invalid certificates** (confirmed live):
  - N−1 certificates `[15,[2,7]]`, `[4,[3]]` and `[341,[2,5,17]]` are all accepted;
  - a one-step ECPP certificate for N = 3109 · 2344655012267948337230843 is accepted.
  - Reporting these upstream is the owner's call.
- **PARI's default `isprime` accepts a cofactor of N−1 on BPSW** (confirmed live: 0 ms by default, 40 ms with `factor_proven`).
- **FLINT's proved test is GRH-conditional with AVX-512 IFMA** (confirmed in `src/fmpz/is_prime.c` and `src/ulong_extras/ll_is_prime.c`).
- **PARI's cube roots mod p depend on the random seed** (confirmed live).
- **YAFU is not entirely public domain:** `factor/kmpqs/` is GPL (confirmed in its headers).
- **YAFU's claim of identical work on every instruction set** comes from its design notes; I found no CI check of it.

### Outside review (Gemini, 2026-12-24), checked point by point
The full check is in the session dossier (`gemini-review-check.md`).
- **Confirmed and adopted:**
  - the explicit ECPP checks of §4;
  - no table inside the machine-checked checker;
  - Schoenfeld's bound assumes RH (Gemini's citation for the unconditional range is wrong; the right sources are in §10);
  - filtering before block Lanczos;
  - a size rule between direct and bucket sieving;
  - N+1 and combined BLS before ECPP;
  - strengthened BPSW as the one probable-prime test;
  - work charged by bit-length class at deterministic points;
  - ChaCha streams with Lemire sampling;
  - the extra edge suites;
  - a strict DAG between crates;
  - unconditional class groups being hard beyond about 25 digits.
- **Corrected:**
  - YAFU's 32 µs for a 64-bit semiprime is scalar code, not AVX-512 (`docs/micro_tiny_edwards_plan.md` §E3);
  - GMP-ECM defaults to batch stage 1 for any B1 the representation allows, and used it at B1 = 10^6 in our run;
  - EDS stage 2 was faster on CPUs in YAFU's own measurements;
  - Primo's format does include N−1 and N+1 proofs (types 1 and 2);
  - the numerics crate needs only a small fixed list of primes, not the primes crate.
- **Not verified (not used):** the "Slug Factory" Rust GNFS; `leanprover/hex-primality` and Hasse's bound in Mathlib; GPU SIQS record claims; Gemini's memory and time estimates.

## 9. Owner decisions (2026-12-24)

- **GRH:** never. Answers are unconditional only, as with "no Schanuel" for the numerics crate. GRH methods may only find answers that are then proved without GRH.
- **Proof standard:** every proved answer carries a certificate. The search code is untrusted. The small certificate checker is machine-checked before the first release.
- **Probable answers:** allowed, always labelled (proved, probable naming the test, or undecided). Workspaces never show "probable" as "proved".
- **Outside tools in tests:** frozen data only.
- **Name:** `rezanova-primes`.
- **Dependencies:** the primes crate depends on `rezanova-bigint` only, and the numerics crate may use it. Functions that need rigorous floats (Rademacher partitions, analytic π(x), class polynomials computed with balls) live in the numerics crate or a small layer above both.
- **Workspaces:** no new private number theory. Existing private code moves over when its own session chooses.
- **Proof tool:** chosen in its own study step, comparing Rocq with CoqPrime against Lean 4 with Aeneas.
- **Tables:** about 150 KiB, none inside the checker.
- **Interface reviewers:** Equation, Integration, Graphing and the numerics session.

## 10. References

Markers: [R] refereed, [P] preprint or unrefereed, [S] software or web record, [?] not verified beyond secondary sources.

### Records and the state of the art (checked by web search, 2026-12-24)
- **ECPP record:** the repunit R(109297), with 109,297 digits, certified by Enge's FastECPP CM software in May 2025. The second phase took about 25 CPU-years over 4 months [S] (https://enge.math.u-bordeaux.fr/blog/ecpp-109297.html). The Prime Pages ECPP top 20 has Mersenne cofactors of 45,428 digits (September 2025) and 47,376 digits (January 2026) [S] (https://t5k.org/top20/page.php?id=27).
- **The FastECPP software:** A. Enge, arXiv 2404.05506 (2024) [P]. F. Morain, "Implementing the asymptotically fast version of the elliptic curve primality proving algorithm", Math. Comp. 76 (2007) 493–505 [R], with an O((log N)^4) heuristic running time (arXiv math/0502097).
- **π(x) record:** π(10^29), by D. Baugh and K. Walisch with primecount, February 2022 [S] (primecount `doc/Records.md`).
- **Analytic π(x):** D. Platt, "Computing π(x) analytically", Math. Comp. 84 (2015) [R]; J. Büthe, arXiv 1410.7008 [P].
- **General factoring record:** RSA-250 (829 bits), February 2020, with CADO-NFS, about 2,700 core-years [S].
  - [?] RSA-260 (Cognition, September 2026, modified CADO-NFS) and RSA-896 (September 2026, GPUs) are reported only in secondary sources and not verified here.
- **ECM record:** an 83-digit factor (R. Propper, 2013) on Zimmermann's records page [S] (https://members.loria.fr/PZimmermann/records/factor.html). The page may be out of date.

### Primality
- **Strengthened BPSW:** R. Baillie, A. Fiori, S. S. Wagstaff Jr., "Strengthening the Baillie-PSW primality test", Math. Comp. 90 (2021) 1931–1955, arXiv 2006.14425 [R]. It adds a Lucas-V condition at almost no cost; only 5 Lucas-V pseudoprimes lie below 10^15.
- **BPSW below 2^64:** verified to have no counterexample (Feitsma–Galway pseudoprime tables) [S].
- **Miller–Rabin bases:** J. Sorenson, J. Webster, "Strong pseudoprimes to twelve prime bases", Math. Comp. 86 (2017) [R]. The first 12 primes decide every 64-bit number.
  - The 7-base set {2, 325, 9375, 28178, 450775, 9780504, 1795265022} decides all 64-bit numbers (Sinclair) [S].
  - Hashed one- and two-base tests: M. Forišek, J. Jančina (2015) [R?, paper not retrieved; cited by the machine-prime crate].
- **Proofs:**
  - V. Pratt, SIAM J. Comput. 4 (1975) [R];
  - J. Brillhart, D. H. Lehmer, J. L. Selfridge, Math. Comp. 29 (1975) 620–647 (n−1, n+1 and combined) [R];
  - H. Cohen, H. W. Lenstra Jr., "Primality testing and Jacobi sums", Math. Comp. 42 (1984) (APR-CL) [R];
  - A. O. L. Atkin, F. Morain, "Elliptic curves and primality proving", Math. Comp. 61 (1993) [R].
- **Class polynomials without floating point:** A. V. Sutherland, "Computing Hilbert class polynomials with the Chinese remainder theorem", Math. Comp. 80 (2011) 501–538 [R]; A. Enge, A. V. Sutherland, "Class invariants by the CRT method", ANTS-IX (2010) [R].
- **Verified certificate checkers:**
  - CoqPrime (L. Théry et al.): Pocklington and elliptic certificates, Primo output turned into Coq [S]. Its largest elliptic certificate was 20,562 digits, checked in 10 days.
  - Lean 4 `PrimeCert` (B. Mehta): Pocklington plus a cube-root variant, kernel-checked with no `native_decide` [S].
  - `ecpp-verifier` (Python): Primo's AGKM, Pocklington and BLS certificates; not formally verified [S].
  - Earlier: Grégoire, Théry, Werner, "A computational approach to Pocklington certificates in type theory", FLOPS 2006 [R]; Théry, Hanrot, "Primality proving with elliptic curves", TPHOLs 2007 [R].

### Factoring
- **Rho:** R. Brent, "An improved Monte Carlo factorization algorithm", BIT 20 (1980) [R].
- **SQUFOF:** J. Gower, S. Wagstaff, "Square form factorization", Math. Comp. 77 (2008) [R].
- **Lehman, Hart:** R. S. Lehman, Math. Comp. 28 (1974) [R]; W. Hart, "A one line factoring algorithm", J. Aust. Math. Soc. 92 (2012) [R].
- **ECM:**
  - H. W. Lenstra Jr., Annals 126 (1987) [R];
  - P. L. Montgomery, Math. Comp. 48 (1987) (Montgomery curves, PRAC) [R];
  - Montgomery and Silverman, Math. Comp. 54 (1990) (FFT stage 2) [R];
  - Montgomery and Kruppa, ANTS VIII (2008) (improved P±1 stage 2) [R];
  - Bernstein, Birkner, Lange, Peters, "ECM using Edwards curves", Math. Comp. 82 (2013) [R] (fewer multiplications than GMP-ECM; finds more primes);
  - Zimmermann, Dodson, "20 years of ECM", ANTS VII (2006) [R].
- **Quadratic sieve:**
  - S. Contini, "Factoring integers with the self-initializing quadratic sieve", MSc thesis, 1997 [R-thesis];
  - P. Leyland, A. Lenstra, B. Dodson, J. Grosshans: a 135-digit number by the triple-large-prime MPQS (ANTS 2002) [R];
  - P. L. Montgomery, "A block Lanczos algorithm for finding dependencies over GF(2)", EUROCRYPT 1995 [R].
  - [P] arXiv 2610.07126 (GPU SIQS, October 2026, not checked). [P] "Smooth Subsum Search", arXiv 2301.10529 (2023 heuristic).
- **Batch and coprime methods:** D. J. Bernstein, "How to find smooth parts of integers" (2004) [P]; "Factoring into coprimes in essentially linear time", J. Algorithms 54 (2005) [R].

### Counting and sieving
- J. Lagarias, V. Miller, A. Odlyzko, Math. Comp. 44 (1985) [R].
- M. Deléglise, J. Rivat, Math. Comp. 65 (1996) [R].
- X. Gourdon (2001) [P].
- primesieve and primecount (K. Walisch) [S]; T. Oliveira e Silva's segmented and bucket sieve [S].

### Combinatorial integers
- **Bernoulli numbers:** D. Harvey, "A multimodular algorithm for computing Bernoulli numbers", Math. Comp. 79 (2010) (arXiv 0807.1347) [R]: B_k for k = 10^8.
- **Partitions:** F. Johansson, "Efficient implementation of the Hardy–Ramanujan–Rademacher formula", LMS J. Comput. Math. 15 (2012) (arXiv 1205.5991) [R]: p(10^19), and over 500× earlier software.

### Quadratic forms and class groups
- J. Buchmann (1990), J. Hafner and K. McCurley, JAMS 2 (1989) (subexponential class groups) [R].
- M. Jacobson, A. van der Poorten, "Computational aspects of NUCOMP", ANTS V (2002) [R].
- Cornacchia (1908); Adleman, Manders, Miller, FOCS 1977 (k-th roots mod p) [R].

### Added after the outside review
- J. Büthe, "Estimating π(x) and related functions under partial RH assumptions", Math. Comp. 85 (2016) [R]: Schoenfeld's bound unconditional for 2657 ≤ x ≤ 1.4·10^25.
- arXiv 2109.02249 (2021) [P]: the same bound to 1.101·10^26, from Platt–Trudgian zero verification.
- H. Hisil, K. Wong, G. Carter, E. Dawson, "Twisted Edwards curves revisited", ASIACRYPT 2008 [R].
- T. Kleinjung, "On polynomial selection for the general number field sieve", Math. Comp. 75 (2006) [R].
- P. L. Montgomery, "Square roots of products of algebraic numbers", Proc. Symp. Appl. Math. 48 (1994) [R].
- D. Lemire, "Fast random integer generation in an interval", ACM TOMACS 29 (2019) [R].
- D. J. Bernstein, "ChaCha, a variant of Salsa20", SASC 2008 [R].

## 11. Material not in git

- The owner holds the full study as `primes-study.tar.gz`: the five source studies (about 37,000 words, our own words with file and line references), the verification log, the literature notes, Gemini's reply, and the benchmark driver with its raw results.
- The review file sent to Gemini and the point-by-point check of its reply are in the session dossier, `.memory/sessions/2026-12/2026-12-24/2026-12-24__primes-study/`.
- The tool builds lived in the cloud session's scratch space and are not kept.
