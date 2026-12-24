# Frozen reference data for rezanova-primes (generated 2026-12-24)

Owner's rule (2026-12-24): outside tools enter tests only as frozen data generated once; they never run in automation.
Generated in the primes study's cloud session from PARI/GP 2.19.1, FLINT (development head 63e7638, 2026-12-23) and primecount 9.1. Every set is cross-checked by an independent tool or algorithm.

## The machine-word sets (PRIMES1)

Generator: `words.gp` (PARI/GP 2.19.1, `default(factor_proven, 1)`, so every factor in these files is proved). Cross-check: `xcheck.c` against FLINT's `fmpz_is_prime` and `fmpz_factor`. The generator scripts (`words.gp`, `xcheck.c`, `spsp2.c`) are held by the owner with their provenance, not in git.

| File | Rows | Seed | Content | FLINT cross-check |
|---|---|---|---|---|
| `u64-random.tsv` | 5,000 | 202612241 | odd n in [2^63, 2^64), isprime, factorization | 0 disagreements |
| `u64-semiprimes.tsv` | 5,000 | 202612242 | n = p·q, p ≤ q primes in [2^31, 2^32) | 0 |
| `u64-small-random.tsv` | 5,000 | 202612243 | n in [2, 2^40] | 0 |
| `u64-boundary.tsv` | 3,007 | — | 2^k + j, k ∈ {16, 31, 32, 47, 48, 62, 63, 64}, −200 ≤ j ≤ 200, 2 ≤ n < 2^64 | 0 |
| `u128-random.tsv` | 1,000 | 202612244 | odd n in [2^127, 2^128) | 0 |
| `u128-semiprimes.tsv` | 1,000 | 202612245 | p, q primes in [2^63, 2^64) | 0 |
| `u96-semiprimes.tsv` | 1,000 | 202612246 | p, q primes in [2^47, 2^48) | 0 |
| `u128-boundary.tsv` | 1,206 | — | 2^k + j, k ∈ {64, 80, 81, 82, 96, 127, 128}, −100 ≤ j ≤ 100, 2^64 ≤ n < 2^128 | 0 |
| `spsp2-below-2^32.txt` | 2,314 | — | every base-2 strong pseudoprime below 2^32 (`spsp2.c`: base-2 strong test plus the deterministic bases 7 and 61) | each row confirmed by PARI as a composite base-2 strong pseudoprime; the count equals the 2,314 that FLINT's documentation states |

Row format: `n<TAB>isprime<TAB>p1^e1*p2*…` (factors ascending, exponent shown only when above 1); semiprimes: `n<TAB>p<TAB>q`.
