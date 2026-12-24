# Primes Roadmap (`rezanova-primes`)

Date: 2026-12-24. Status: **decided by the owner on 2026-12-24; P0 and P1 built (PRIMES1, 2026-12-24; strengthened BPSW, Pratt certificates and the v1 checker moved into P1 from P2); P2 next.** The primes session builds and owns the crate. It is the shared number-theory crate allowed by the owner's exception of 2026-12-24 (`AGENTS.md`, **Sharing**).

Companion documents:
- [Findings from the study](../../../.memory/research/architecture/primes-findings-2026-12.md): the live measurements of PARI/GP, YAFU, FLINT, GMP-ECM, primecount and primesieve; the strongest known methods by size; what we must do differently; the outside review, checked point by point; references.
- Session dossiers: the study, the review sent to Gemini and its check in `.memory/sessions/2026-12/2026-12-24/2026-12-24__primes-study/`; the exception and the bigint agent's handoff in `.memory/sessions/2026-12/2026-12-24/2026-12-24__shared-primes-exception/`.

## 1. Decisions

All by the owner, 2026-12-24.

| Decision | Detail |
| --- | --- |
| **The crate** | One shared crate beside `rezanova-bigint`, named `rezanova-primes`. It holds the full machinery, built in stages, including parts no workspace uses yet ("i only accept advanced superior machinery"). No Number Theory workspace is made for now. |
| **Owner** | The primes session. The bigint agent does no number theory. Integer building blocks are asked from bigint in writing, gate by gate (§5). |
| **No GRH** | Answers are unconditional only. GRH methods may only find answers that are then proved without GRH. |
| **Proofs** | Every proved answer carries a certificate. The search code (ECM, sieves, the ECPP prover) is untrusted. The small certificate checker is machine-checked before the first release. |
| **Probable answers** | Allowed, always labelled. Every answer carries its status: proved (certificate attached), probable (the test named) or undecided. Workspaces never show "probable" as "proved". |
| **Tests** | Outside tools (PARI, FLINT, YAFU, GMP-ECM, primecount) enter tests only as frozen data, generated once; they never run in automation. |
| **Dependencies** | `rezanova-primes` depends on `rezanova-bigint` only. The numerics crate may use it. Functions that need rigorous floats (Rademacher partitions, analytic π(x), class polynomials computed with balls) live in the numerics crate or a small layer above both. |
| **Workspaces** | No new private number theory: workspaces ask the primes session. Their existing private code (Equation's trial-division factoring, Integration's Pratt certificates and Pollard–Brent, Graphing's word primes) moves over when their own session chooses. |
| **Proof tool** | Chosen in its own study step: Rocq with CoqPrime against Lean 4 with Aeneas, on a small prototype checker (gate P2). |
| **Tables** | About 150 KiB in the WebAssembly download, none inside the checker: a 64-bit test table of about 64 KiB, rebuilt by us from the public Feitsma–Galway data; pre-sieve tables of about 64 KiB; compressed class polynomials of about 40 KiB. |
| **Interface reviewers** | Equation, Integration, Graphing and the numerics session review every interface before its gate lands. |
| **Standing rules** | No CPU-specific code; no per-machine tuning; switch points are fixed constants stated in bits; safe Rust; no outside crates; identical results everywhere. |

## 2. The contract every function keeps

- **Status.** Every answer is proved (with its certificate), probable (naming the test, for example "strengthened BPSW, 2021") or undecided. A factorization is proved when the product equals n and every factor carries a primality certificate. A composite left unsplit is reported with an effort ledger (method, B1, B2, curves, seed), stated as effort, not proof.
- **Identical everywhere.** For a given input, every result, every certificate and every work count is the same natively and in WebAssembly, with 32- or 64-bit internal digits, and whatever the call order. Concretely:
  - every choice is a function of the input and of declared constants stated in bits;
  - randomness comes from ChaCha streams derived from (input, stage, attempt);
  - outputs are canonical: sorted factors, smallest roots;
  - in a batch, the lowest successful index wins once all lower ones are done;
  - no timer, thread count, cache size or libm call affects what is computed.
- **Work and memory.** Work is counted in declared units at deterministic points (a curve, a polynomial, a sieve block), charged by bit-length class on 64-bit word ceilings, as `rezanova-bigint`'s `cost.rs` does. Equation's budgets stop on these counts. A memory cap is declared beside every work budget.
- **Resumable.** Long jobs (factorizations, ECPP proofs, prime counts) run in chunks with explicit state. They can be cancelled, resumed, and split into independent jobs, each a pure function of (input, job index), which the app may spread over browser workers.

## 3. Gates

Each gate follows the same steps: a plan, the owner's approval, the build, the proof (both WebAssembly builds, both digit sizes, golden work counts, frozen reference data), the interface review, a report, then a commit on the owner's word.
- **Targets** are native, single-threaded and on our own code. They are set against the references measured in the study (findings §1). WebAssembly is measured beside them, and is expected at 3–5× native until wide arithmetic ships.

| Gate | Contents | Exit targets |
| --- | --- | --- |
| **P0** foundations | The crate's skeleton and checks; the ChaCha generator and stream derivation; the work meter and golden work-count files; the frozen-data generator (outside the repository); the corpus layout | CI runs the crate on both digit sizes and both WebAssembly builds; golden counts are compared bit for bit |
| **P1** machine words | 64-bit and 128-bit modular arithmetic; deterministic 64-bit primality (base 2 plus a hashed base, from our own table); 13 fixed bases to 3.3·10^24 (Sorenson–Webster); small-prime sieve; factoring to 128 bits (trial division, scalar micro-ECM and rho/SQUFOF/Hart, chosen by measuring native and wasm32; tiny ECM to 128 bits); the factored-integer type | A 64-bit prime test under 1 µs. A 64-bit semiprime factored in about 40 µs (YAFU's scalar micro-ECM: 32 µs; FLINT 400 µs, PARI 275 µs). Boundary suite at 2^32, 2^63, 2^64 − k and 2^128 − k |
| **P2** probable primes, N±1 proofs, the checker | Jacobi and Kronecker symbols; Lucas sequences; strengthened BPSW (2021); Pratt, Pocklington, Morrison and BLS (N−1, N+1, combined) provers, with a witness for every prime; certificate format v1; the checker (leaves by trial division below 2^16, no tables); forged-certificate corpus (PARI's two forgeries, crafted BLS and Pocklington composites); export to PARI `primecert` and Primo. **The proof-tool study runs alongside.** | Every forgery rejected. Certificates round-trip through PARI's and Primo's formats (checked on frozen data). The proof tool chosen and recorded |
| **P3** ECM and the cascade | Edwards and Montgomery curves; batch stage 1; P−1 and P+1; the polynomial stage 2 with transposed multipoint evaluation; the Bayesian pretest on a declared cost model; the partial-factorization state machine; the effort ledger; resumable, splittable jobs. **This fixes Equation's 22-second radical.** | A curve at B1 = 10^6 on a 100-digit number within 1.5× of GMP-ECM (0.98 s); a 25-digit factor of a 100-digit number in seconds; Equation's 22-digit case in milliseconds |
| **P4** quadratic sieves | MPQS with tables per 4-bit band to about 148 bits; SIQS with Gray-code polynomials, a Knuth–Schroeppel multiplier, a fixed small-prime bound, resieving, direct or bucket sieving by a fixed size rule, double large primes with union-find, filtering, block Lanczos on 64-bit blocks with canonical relation order, and batch smoothness for cofactors | Within 2.5× of YAFU's AVX-512 times (70 digits: 7.8 s, 80 digits: 46 s); filtered matrices bit-identical across digit sizes |
| **P5** ECPP | Discriminant search; class polynomials (stored for small class numbers, the CRT method above); Cornacchia; a downrun with batch smoothness and backtracking; resumable certificates. Checker ECPP steps with every check from the review (P on E, gcd of the discriminant with N, 1 < q < N, the exact Hasse condition, gcd(Z_Q, N) = 1, and [q]Q with Z ≡ 0 and gcd(Y, N) = 1); an adversarial composite corpus | 300 digits in about 5 s and 1,000 digits within 3–5 min (FLINT 46 s, PARI 85 s); every adversarial certificate rejected |
| **P6** machine-checked checker | The checker's soundness proved in the chosen tool (trial-division leaves, N±1 and BLS steps, ECPP steps) | **First release** (owner: machine-checked before the first release) |
| **P7** modular structure | Square roots and k-th roots modulo n (Tonelli–Shanks or Cipolla, Adleman–Manders–Miller, Hensel lifting, CRT, every solution); discrete logarithms (Pohlig–Hellman, baby-step giant-step, rho); orders, primitive roots, φ, λ, μ, σ, divisors; canonical outputs | Canonical-root tests (p ≡ 1 mod 8, gcd(k, p−1) > 1, a ≡ 0) |
| **P8** sieving and counting | primesieve-style segmented sieve (mod-30 bytes, sieving primes grouped by residue class, an overflow area, buckets, pre-sieve tables); next, previous and n-th prime; π(x) by Lagarias–Miller–Odlyzko, then Deléglise–Rivat and Gourdon with counter arrays; a cross-check bundle (a second α, and the unconditional bracket where it is proved: x ≤ 1.101·10^26); memory caps | π(10^16) in seconds and π(10^18) within 2 min (primecount: 3.0 s and 43 s). Tests at x = p², p³, p⁴ ± 1 |
| **P9** quadratic forms | Reduction, NUCOMP and NUDUPL; unconditional class numbers by baby-step giant-step with a rigorously bounded L(1, χ) (to about 20–25 digits); Cornacchia; sums of two and four squares; Pell equations (continued fractions, compact representation); binary quadratic Diophantine equations | Unconditional only. Large discriminants stay undecided rather than conditional |
| **P10** combinatorial integers | Factorials (odd-part products, prime swing); binomials (Kummer); Fibonacci and Lucas; Bernoulli numbers (Harvey's multimodular method, pure integer); Stirling, Bell and Euler numbers. Exact partition counts by integer methods for moderate n; the Rademacher method lives in the numerics layer | Bernoulli B_10^5 within 2× of FLINT (0.37 s); 10^7! within 2× of FLINT (1.9 s) |
| **Later** | The general number field sieve (from about 100–110 digits); APR-CL as an independent cross-check; a faster ECPP; the EDS stage 2; triple large primes; index-calculus discrete logs; analytic π(x) in the numerics layer | Each its own milestone, planned with the owner |

## 4. What the workspaces gain, by gate

- **P1:** word-size primes and factoring for Graphing's transforms and Integration's prime fields.
- **P2:** certified primality, which replaces Integration's own Pratt certificates when its session chooses.
- **P3:** factoring for Equation's radical simplification and cyclotomic polynomials, and for Integration's group orders.
- **P7–P10:** the calculator's future number-theory functions: modular roots and logs, π(x), class numbers, Bernoulli numbers and binomials.

## 5. What the bigint agent is asked for, by gate (in writing, from each gate's plan)

- **P1:** nothing; the word layer is self-contained.
- **P3:**
  - Montgomery residues that stay in form (multiply, square, add, subtract), ideally allocation-free at fixed widths;
  - product and remainder trees;
  - fast products with transform reuse;
  - a faster small gcd and modular inverse.
- **P4:** the same trees; a fast `isqrt` and perfect powers.
- **P5:** the same.
- **Any gate:** a seeded random integer below a bound, if not built inside the crate.

## 6. Risks

- **WebAssembly speed:** with no 64×64→128 product in Chrome or Safari, the word layer and ECM run 3–5× slower in the browser. Wide arithmetic (phase 4, Firefox 155) would help once shipped. Results never change, only speed.
- **Proof effort:** ECPP soundness needs Hasse's bound in the proof tool. CoqPrime has it; for Lean 4 and Mathlib it is unverified. That is why the proof-tool study comes first.
- **Unconditional class groups** beyond about 25 digits are research-hard without GRH; they stay undecided.
- **Memory:** SIQS relation tables and Gourdon's sieve need explicit caps on wasm32.
