# W2a: the profile of L430 over ℂ

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-11. The slow-runs plan (user, 2026-12-09) has each wave profile the runs it claims at its start; W2 claims L430 over ℂ (sin 4x + sin 6x = 1).

## How it was measured

- **The run:** the stored request (`crates/rezanova-equation/tests/vectors/responses-slow.tsv`, `L430/complex`) through the service in product mode, with the page's limits. Natively, in the `vectors` profile, 64-bit digits.
- **The tool:** a test-only feature `profile` (`crates/rezanova-equation/src/core/profile.rs`, `tests/profile.rs`).
  - Every unit charged to the context is tallied by the source file that called the charge.
  - Each factorization over ℤ records its degree, its modular factors at the chosen prime, the subsets tried and its work.
  - It also observes, on a separate context so the run's own work is untouched:
    - whether the polynomial is a polynomial in xᵏ;
    - its modular factor counts at the first ten suitable primes;
    - the number of degrees Musser's degree-set intersection still allows (2 means irreducibility is proved).
- **The command:** `cargo test --profile vectors -p rezanova-equation --features profile --test profile -- --ignored --nocapture`.
- **Time:** the times include the profile's own bookkeeping. The recorded native time is 21 s (2026-12-08, in the referee's mode).

## Result

- **The run stops on the work budget** (2·10¹⁰ units), after 46–52 s natively with the profile's bookkeeping.
- **Factorizations over ℤ take 88% of the work:** 51 of them.
- **Big-integer arithmetic is 97.7% of the work by caller.** The meter attributes it to the arithmetic, not to the algorithm that calls it.

| Degree | Modular factors | Subsets tried | Work | Finished | x^k | Counts at 10 primes | Possible degrees |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 400 | 70 | 11563 | 16171486432 | false | 1 | 208 200 70 200 40 200 80 68 100 100 | 21 |
| 90 | 19 | 30523 | 461625175 | true | 2 | 45 46 19 46 9 46 18 19 23 24 | 10 |
| 90 | 19 | 30523 | 461625175 | true | 2 | 45 46 19 46 9 46 18 19 23 24 | 10 |
| 90 | 19 | 30523 | 461625175 | true | 2 | 45 46 19 46 9 46 18 19 23 24 | 10 |
| 40 | 10 | 438 | 5129339 | true | 2 | 24 20 10 20 4 20 8 8 10 10 | 3 |
| 40 | 10 | 438 | 5129339 | true | 2 | 24 20 10 20 4 20 8 8 10 10 | 3 |
| 40 | 10 | 438 | 5129339 | true | 2 | 24 20 10 20 4 20 8 8 10 10 | 3 |
| 45 | 11 | 267 | 4205788 | true | 1 | 25 25 11 25 5 25 9 11 13 13 | 10 |
| 45 | 11 | 267 | 4205788 | true | 1 | 25 25 11 25 5 25 9 11 13 13 | 10 |
| 45 | 11 | 267 | 4205788 | true | 1 | 25 25 11 25 5 25 9 11 13 13 | 10 |
| 20 | 5 | 15 | 1068509 | true | 1 | 12 10 5 10 2 10 4 4 5 5 | 2 |
| 25 | 7 | 25 | 950577 | true | 1 | 13 13 7 13 5 13 5 11 7 7 | 4 |
| 20 | 5 | 15 | 793370 | true | 1 | 12 10 5 10 2 10 4 4 5 5 | 2 |
| 24 | 8 | 42 | 682000 | true | 1 | 8 15 8 17 5 17 11 5 6 12 | 13 |
| 20 | 5 | 15 | 637606 | true | 1 | 10 10 5 10 4 10 4 8 5 5 | 2 |
| 20 | 6 | 24 | 532503 | true | 2 | 10 12 6 12 2 12 4 6 6 8 | 3 |
| 10 | 4 | 6 | 101190 | true | 2 | 6 6 4 6 2 6 2 6 4 4 | 3 |
| 10 | 4 | 6 | 101190 | true | 2 | 6 6 4 6 2 6 2 6 4 4 | 3 |
| 10 | 4 | 6 | 101190 | true | 2 | 6 6 4 6 2 6 2 6 4 4 | 3 |
| 10 | 4 | 6 | 101190 | true | 2 | 6 6 4 6 2 6 2 6 4 4 | 3 |


**Reading it:**
- **Today's prime choice** samples three suitable primes. For the degree-400 polynomial it found r = 70, and Zassenhaus stopped after 11,563 of about 2⁶⁹ subsets.
- **Ten primes** would find r = 40 at the fifth prime: still far beyond any subset search, so it is van Hoeij's case.
- **The degree-90 polynomial** has r = 19 at today's prime and r = 9 at the fifth, which is a few hundred subsets instead of 30,523.
- **The degree sets** prove the first degree-20 polynomial irreducible at once.
- **Repeats:** the same polynomials are factored three times (degree 90, 45 and 40) and four times (degree 10).
- **Deflation:** the polynomials of degree 90, 40, 20 and 10 are polynomials in x²; the degree-400 one is not.

## The time side (callgrind)

- **The run:** valgrind's callgrind on the same test, with the work budget lowered to 2·10⁹ (`REZANOVA_PROFILE_WORK`) so it finishes in minutes. It counted 2.93·10¹¹ instructions.
- **Inclusive shares:**

  | Function | Share of instructions |
  | --- | --- |
  | `factor_q` (factoring over ℚ) | 92.4% |
  | `factor_square_free_z` | 91.9% |
  | `recombine` (Zassenhaus's subset search) | 90.2% |
  | big-integer division (`knuth`), inside the trial divisions | 27% |
  | big-integer multiplication | 13% |
  | allocation and freeing | about 25% |

  The time follows the work meter: the subset search dominates.
- **Where the factorizations come from:**
  - The call path is `complex_zeros` → `complex_roots` → `exact_expression` and `rectangular::rect`, then `evaluate::imaginary_part` and `add_values`, then `algebraic::arithmetic::combine` → `candidates_of` → `factor_q`.
  - The polynomials are minimal-polynomial candidates for sums of algebraic numbers. A sum of two numbers of degree 20 gives degree 400.
  - Composed sums (W4) will build them faster; factoring them stays W2a's.
- **The profile's own cost:** its tally (`BTreeMap::entry`, `memcmp`) is about 38% of the profiled time. That is why the profiled runs take 46–52 s while the recorded native time is 21 s. Without the feature none of it is compiled.
