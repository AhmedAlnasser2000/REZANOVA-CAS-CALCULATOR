# Design review: a certified number-theory crate in Rust

Date: 2026-12-24. This asks for a critical review of a design that has not been built yet. Please do not write code. Review, correct and strengthen the design.

## 1. What we ask of you

1. **Check every claim** in sections 3–9. Mark any that is wrong, outdated or overstated, and give the reason and a reference.
2. **Answer the questions in section 10** one by one:
   - agree or disagree;
   - the reasons;
   - published references (authors, title, venue, year).
3. **Point to stronger machinery** we missed, newest work included (2023–2026). Separate peer-reviewed results from preprints, talks and folklore.
4. **Find the gaps** in the correctness plan (section 8): the bug classes it would not catch.
5. Say plainly where you are unsure. A confident wrong answer costs us more than "unknown".

The decisions in section 4 are settled; please do not argue them again. You may still point out a cost they carry.

## 2. Context

- **The product** is a computer-algebra calculator. Its math kernels are Rust crates in one Cargo workspace. They run natively (desktop) and in WebAssembly (browser, wasm32) from the same source.
- **The constraints:**
  - stable Rust, pinned to one version;
  - `#![forbid(unsafe_code)]`;
  - no outside math library at run time or in automated tests (no GMP, PARI, FLINT, GMP-ECM);
  - Apache-2.0 licence;
  - no CPU-specific code (no intrinsics, assembly or CPU detection);
  - no per-machine tuning;
  - no threads inside the crate.
- **Same bits and same work on every platform.**
  - For a given input, every result, every certificate and every work count must be identical natively and in WebAssembly, with 32- or 64-bit internal digits, and whatever the call order.
  - The app may run independent jobs in parallel browser workers, so a job must be a pure function of (input, job index).
  - Work budgets in the calculator's Equation workspace stop on these counts, so they must stop at the same point everywhere.
- **The big-integer layer** (`rezanova-bigint`, our own, shared by all workspaces):
  - schoolbook, Karatsuba, Toom-3/4 and NTT products;
  - Knuth, Burnikel–Ziegler and Newton division;
  - Lehmer and half-GCD, extended GCD with early stopping;
  - Montgomery modular powers;
  - integer roots and perfect powers;
  - 64-bit digits natively, 32-bit on wasm32.
  - A separate agent is extending it (speed, standard interface). Building blocks we need are asked for in writing.
- **wasm32:** no 64×64→128 multiply in shipping Chrome or Safari yet. The wide-arithmetic proposal is at phase 4 and ships only in Firefox 155.

## 3. Who uses the crate, and how

| User | Needs | Sizes |
|---|---|---|
| Equation | Factoring inside radical simplification (√N, k-th roots of rationals), cyclotomic polynomials, prime divisors. Today it uses trial division, so x² = N takes 22 s for a 22-digit two-prime N | mostly up to 30 digits, occasionally more |
| Integration | Certified primes (it has its own Pratt certificates), factoring of group orders (trial division today), Pollard–Brent | up to about 40 digits |
| Graphing | Word-size primes for transforms (has its own) | 64-bit |
| Future | A calculator "factor", "isprime", "nextprime", π(x), modular roots and logs, class numbers, Bernoulli numbers, partitions | any |

## 4. Settled decisions (please do not argue these again)

1. **One shared crate** beside the big-integer crate and built on it, by the owner's exception to "no shared math between workspaces". Its scope is the full machinery, built in stages, including parts no workspace uses yet.
2. **Our own code.** PARI, YAFU, FLINT, GMP-ECM, primesieve and primecount were studied and run live for notes only. Nothing is copied, translated or linked.
3. **No GRH.** Answers are unconditional only. GRH methods may only find answers that are then proved without GRH.
4. **Certificates.** Every proved answer carries a certificate. The search code (ECM, sieves, the ECPP prover) is untrusted. A small certificate checker is machine-checked before the first release.
5. **Probable answers are allowed, always labelled.** Every answer carries its status: proved (with certificate), probable (naming the test) or undecided. Workspaces never show "probable" as "proved".
6. **Outside tools enter tests only as frozen data** generated once.
7. **No CPU-specific code and no per-machine tuned switch points.** Switch points are fixed constants stated in bits.

## 5. What we measured

- **Setup:** one 4-core Intel Xeon cloud machine (2.3 GHz, AVX-512 IFMA), Ubuntu 24.04, gcc. One thread per run and one input per size, from a fixed seed. The later parts ran two single-threaded jobs at a time with a 2-minute cap per case. Treat times as ±20 %.
- **Versions:** PARI/GP 2.19.1, YAFU 3.1.9, FLINT development head `63e7638` (2026-12-23), GMP-ECM 7.0.5, primecount 9.1, primesieve 13.0.

**Headline findings**
- **Fastest in each area:**
  - FLINT for proofs, about 2× PARI;
  - YAFU for factoring from 50 to 85 digits, 2–7× PARI, using AVX-512 (its plain C build is about 2.2× slower);
  - primecount for π(x): 10^18 in 43 s, where sieving is O(x);
  - FLINT for partitions and Bernoulli numbers;
  - YAFU's Edwards micro-ECM for 64-bit semiprimes: about 10× FLINT and PARI, from its own figures on another CPU.
- **Answers that are not what they claim** (each confirmed by us, live or at the source):
  - PARI 2.19.1's certificate checker accepts forged certificates of both kinds: the N−1 certificate `[15,[2,7]]`, and a one-step ECPP certificate for N = 3109 · 2344655012267948337230843.
  - PARI's default `isprime` trusts BPSW for a cofactor of N−1.
  - FLINT's "proved" test is GRH-conditional on CPUs with AVX-512 IFMA.
  - PARI's class groups assume GRH, and its partitions have no error bound.
- **Determinism:** none of the six tools gives bit-identical results and work across platforms. They choose by thread count, hash or discovery order, word size, libm, random seeds and the wall clock.
  - PARI's cube roots mod p change with the random seed (confirmed live).
  - YAFU's design notes show that identical work across instruction sets is achievable.


**Proving and testing primality** (one random prime per size; times per call):

| digits | FLINT BPSW | PARI BPSW | FLINT proof | PARI `isprime` |
|---|---|---|---|---|
| 100 | 0.20 ms | < 0.3 ms | 7.6 ms | 1 ms (the N−1 shortcut above: not a full proof) |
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

## 6. What we take from the references (ideas, in our own words)

- **Word-size primality by verified tables:** a base-2 test plus one hashed second base below 2^64 (FLINT); 13 fixed bases to 3.3·10^24 (Sorenson–Webster). Our table would be regenerated from the public Feitsma–Galway data.
- **Proof routing:** cheap N±1 feasibility checks (FLINT), then Pocklington or BLS, else ECPP; APR-CL only as a cross-check, because it gives no certificate.
- **ECPP (fastECPP design):**
  - a depth-first downrun with backtracking;
  - discriminants sorted by cost;
  - shared √p* mod N;
  - Weber invariants;
  - class polynomials either from CRT (Sutherland) or from class-field towers.
  - The checker never trusts the class polynomial. PARI's certificates can be resumed.
- **Factoring cascade by size (YAFU):**
  - Edwards micro-ECM up to 64 bits;
  - tiny ECM to 128 bits;
  - a per-4-bit-band MPQS to about 148 bits;
  - SIQS, with double large primes from 70 digits;
  - NFS from about 95–100 digits.
- **ECM:**
  - batch stage 1, with work depending on B1 alone (GMP-ECM);
  - twisted Edwards curves with extra torsion, built with no inversion (YAFU: 9–14 % more factors per curve);
  - the polynomial stage 2 with transposed multipoint evaluation;
  - a Bayesian pretest rule over expected finds per factor size (YAFU: 17–25 % less time at 80–90 digits).
- **SIQS:**
  - Gray-code polynomial switching and a Knuth–Schroeppel multiplier;
  - a fixed small-prime bound, resieving, and direct interval sieving for large primes (no buckets);
  - double large primes with union-find;
  - block Lanczos on 64-bit blocks, relations sorted canonically;
  - Bernstein's batch smoothness test for cofactors.
- **Prime counting:** Gourdon with a linear counter array and batch counting (primecount), every result checked against Li(x) with Schoenfeld's bound.
- **Sieving:** primesieve's mod-30 layout, sieving primes grouped by residue class, an overflow area, a bucket sieve and pre-sieving tables. None of it needs SIMD.
- **Modular roots and logs:**
  - square roots dispatched on p mod 8;
  - Adleman–Manders–Miller for k-th roots;
  - Pohlig–Hellman with baby-step giant-step or rho;
  - always a canonical root.
- **Combinatorial integers:**
  - Harvey's multimodular Bernoulli numbers;
  - Rademacher partitions with a rigorous error bound (Johansson);
  - Kummer binomials;
  - factorials by odd-part products or the prime swing.
- **What we must not copy:**
  - PARI 2.19.1's certificate checker accepts forged N−1 and ECPP certificates (we confirmed both live);
  - PARI's default `isprime` trusts BPSW for a cofactor of N−1;
  - FLINT's "proved" test is GRH-conditional with AVX-512 IFMA;
  - results that depend on thread count, hash order, word size, libm or random seeds;
  - wall-clock feedback inside algorithms.

## 7. Proposed design (draft, for your review)

### 7.1 Contract
- **Every answer carries a status:** proved (with a certificate), probable (naming the test) or undecided.
- **Every choice is a pure function** of the input and declared constants stated in bits.
- **Work is counted in declared units** (modular multiplications by size class, curves, polynomials, sieve reports). The same input gives the same count everywhere.
- **Bounded work per call,** with an honest "undecided" past a budget. Resumable state for long jobs.

### 7.2 Certificates and the checker
- **Primality:** a recursive tree of Pratt, Pocklington or BLS (N−1, N+1, combined) and ECPP steps. The leaves are below 2^64 and are decided inside the checker by the table-driven deterministic test.
- **Checker rules:**
  - curve arithmetic with every case handled (equal x: the points are negatives or equal, otherwise reject);
  - a witness for every prime in an N±1 proof;
  - gcd(N, 6) = 1 and a non-singular curve;
  - exact integer bounds.
- **Factorization:** the product equals n, and every prime carries its certificate. For a composite left unsplit, an effort ledger (method, B1, B2, curves, seed) that the checker can recompute, stated as effort, not proof.
- **Export** to PARI `primecert` and Primo formats, for cross-checking.

### 7.3 Determinism
- A counter-based generator on 64-bit words.
- One stream per (input, stage, attempt).
- In a batch, the lowest successful index wins once all lower ones are done.
- Canonical outputs: sorted factors, smallest roots.

### 7.4 Build order
1. The word layer: arithmetic, primality, factoring.
2. BPSW, N±1 proofs and the checker.
3. ECM and the factoring cascade.
4. MPQS and SIQS.
5. ECPP.
6. Modular roots, logs and orders.
7. Prime counting and sieving.
8. Quadratic forms.
9. Combinatorial integers.
10. Later: NFS, APR-CL as a cross-check, and analytic π(x) on the numerics crate.

## 8. Correctness plan (ranked)

1. **A small checker, machine-checked before release,** and tested with forged certificates (PARI's two first) and planted faults: a dropped witness, a swapped point, a wrong order, a bound off by one.
2. **Frozen independent data:**
   - factorizations, certificates and π(x) values from PARI, FLINT, YAFU and primecount;
   - the Feitsma–Galway base-2 pseudoprime list;
   - published π(x), Bernoulli and partition values.
3. **Determinism tests:** fixed seeds, results and work counts compared across 32- and 64-bit digits, native and wasm32, and job orders. Golden work counts per input.
4. **Property tests:** random semiprimes and primes per size band; products of the returned factors; certificate round trips; agreement across methods (ECM against SIQS, N−1 against ECPP).

## 9. What the integer layer would need

- Montgomery residues that stay in form, ideally allocation-free at fixed widths.
- Product and remainder trees.
- Fast products with transform reuse.
- A faster small gcd and modular inverse.
- Fast `isqrt` and perfect powers.
- A seeded random integer below a bound.

## 10. Questions for you

1. **Certificate design:** is the tree of Pratt/Pocklington/BLS/ECPP steps, with leaves below 2^64 decided inside the checker, the smallest sound design? Should we adopt Primo's format as primary rather than export it? What is the smallest trusted base you would machine-check?
2. **ECPP without floating point:** for a deterministic WebAssembly prover, which is best: class polynomials by CRT (Sutherland, Enge–Sutherland), class-field towers evaluated with our own interval arithmetic, or stored tables of Weber polynomials? What certificate sizes and proving times should we expect at 300, 1,000 and 3,000 digits in a single thread?
3. **N+1 and combined BLS:** worth building before ECPP, for special forms and for speed?
4. **Small inputs (≤ 128 bits) in portable code:** Edwards micro-ECM (YAFU) against rho, SQUFOF and Hart (FLINT). Which is best without SIMD? What curve families and (B1, curve cap) tables are published?
5. **40–100 digits:** MPQS with per-band tables, then SIQS with direct interval sieving and double large primes. Is block Lanczos or block Wiedemann better under WebAssembly's memory limits? Any 2023–2026 advance in the quadratic sieve?
6. **ECM:** Montgomery or Edwards for one curve at a time over our own big integers? Batch stage 1 as the default? Which stage 2 (polynomial or EDS) under a memory cap of a few hundred MB? Is a Bayesian pretest rule over a declared cost model sound?
7. **NFS:** is a pure-Rust general number field sieve realistic (polynomial selection, lattice sieving, filtering, linear algebra, square root)? What is the smallest useful version, and from which size does it beat SIQS without SIMD?
8. **Prime counting:** Gourdon in safe Rust and WebAssembly. Memory needs at 10^20–10^24? Can a π(x) result carry a useful certificate (term decomposition plus an analytic bracket), or is recomputation by a second α the best check?
9. **Work meter:** which units make work counts identical across 32- and 64-bit digits without penalising either? Pitfalls?
10. **Deterministic randomness:** which counter-based generator (SplitMix64, Philox, ChaCha) and stream derivation? Any statistical trap for ECM or the quadratic sieve?
11. **Machine-checked checker:** which tool fits a no-unsafe Rust checker (Aeneas with Lean 4, Creusot with Why3, Verus)? Can CoqPrime's or Lean `PrimeCert`'s proofs be reused?
12. **Probable results:** which tests should "probable" name (strengthened BPSW, 2021)? How should the label read?
13. **Anything in section 6 that is wrong,** or that the references do differently from how we describe it.

## 11. Decisions the owner will make after this review (your view is welcome)

- **Table budget** (a 64-bit hash table of about 64 KiB, pre-sieve tables of about 123 KiB, optional class polynomials).
- **The crate's name.**
- **Workspace policy:** whether workspaces stop writing new number theory of their own.
- **Dependency direction** between this crate and the shared numerics crate (partitions and ζ-based Bernoulli numbers need rigorous floats).
- **Who reviews the crate's interface.**
- **The proof tool for the checker.**

## 12. Key references

- R. Baillie, A. Fiori, S. S. Wagstaff Jr., "Strengthening the Baillie-PSW primality test", Math. Comp. 90 (2021).
- J. Sorenson, J. Webster, "Strong pseudoprimes to twelve prime bases", Math. Comp. 86 (2017).
- J. Brillhart, D. H. Lehmer, J. L. Selfridge, Math. Comp. 29 (1975). V. Pratt, SIAM J. Comput. 4 (1975).
- A. O. L. Atkin, F. Morain, Math. Comp. 61 (1993). F. Morain, Math. Comp. 76 (2007). A. Enge, arXiv 2404.05506 (2024).
- A. V. Sutherland, Math. Comp. 80 (2011). A. Enge, A. V. Sutherland, ANTS-IX (2010).
- H. Cohen, H. W. Lenstra Jr., Math. Comp. 42 (1984).
- H. W. Lenstra Jr., Annals 126 (1987). P. L. Montgomery, Math. Comp. 48 (1987). Montgomery, Silverman, Math. Comp. 54 (1990). Montgomery, Kruppa, ANTS VIII (2008).
- Bernstein, Birkner, Lange, Peters, "ECM using Edwards curves", Math. Comp. 82 (2013).
- S. Contini, SIQS thesis (1997). P. L. Montgomery, block Lanczos, EUROCRYPT 1995. Leyland, Lenstra, Dodson, Grosshans, triple large primes, ANTS 2002.
- D. J. Bernstein, "How to find smooth parts of integers" (2004); "Factoring into coprimes in essentially linear time", J. Algorithms 54 (2005).
- J. Lagarias, V. Miller, A. Odlyzko, Math. Comp. 44 (1985). M. Deléglise, J. Rivat, Math. Comp. 65 (1996). X. Gourdon (2001). D. Platt, Math. Comp. 84 (2015).
- D. Harvey, Math. Comp. 79 (2010) (Bernoulli). F. Johansson, LMS J. Comput. Math. 15 (2012) (partitions).
- J. Gower, S. Wagstaff, Math. Comp. 77 (2008) (SQUFOF). W. Hart, J. Aust. Math. Soc. 92 (2012).
- CoqPrime (Théry et al.); Lean 4 `PrimeCert` (Mehta); Grégoire, Théry, Werner, FLOPS 2006; Théry, Hanrot, TPHOLs 2007.
