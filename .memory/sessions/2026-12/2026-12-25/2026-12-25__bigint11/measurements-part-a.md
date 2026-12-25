# BIGINT11 part A: measurements

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Natively, first build (2026-12-25)

Release build, 64-bit digits, best of 5, against `rezanova-bigint` 0.1.1 from crates.io in the same program. The ladder: per step 2 squares and 1 product; at every second step 2 small products, 2 halvings and 2 additions (the primes session's yardstick). Microseconds per step or per call; three runs, the last two shown for 1,000 and 3,300 bits.

| Bits | Ladder 0.1.1 / new | Faster | `mod_mul` 0.1.1 / new | `mod_pow` 0.1.1 / new |
|---|---|---|---|---|
| 128 | 1.80 / 0.21 | 8.7× | 0.34 / 0.14 | 12.9 / 7.6 |
| 256 | 1.60 / 0.24 | 6.5× | 0.33 / 0.15 | 20.8 / 18.1 |
| 700 | 4.44 / 0.67 | 6.6× | 1.11 / 0.56 | 203 / 166 |
| 1,000 | 9.10 / 1.37 | 6.7× | 2.17 / 0.91 | 587 / 511 |
| 3,300 | 85.2 / 15.2 | 5.6× | 21.6 / 10.4 | 20,092 / 19,223 |

- **The first version made `mod_pow` 5 to 10% slower from 700 bits.** The product loop was unchanged; its working memory came in as a `&mut Vec`, and the loop looked at the vector's length on every step. With plain slices of known length it is faster than 0.1.1 at every length.
- One run in between showed the ladder at 3.7× at 3,300 bits, with the old `mod_mul` 1.7× slower than in the runs before and after: the machine, not the code.
- `mod_mul` is about twice as fast because it no longer brings both numbers into the form: a·b·R⁻¹, then times R²·R⁻¹.

Still to measure: Chromium, the memory of a chain, the small operations against a product, the check against mix-ups at 128 bits, the core benchmark.
