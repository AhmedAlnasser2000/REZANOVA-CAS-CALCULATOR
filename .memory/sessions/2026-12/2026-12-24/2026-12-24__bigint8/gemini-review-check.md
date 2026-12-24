# Gemini's BIGINT8 review, checked claim by claim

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

The review answers the last version of `gemini-review-handoff.md` (it quotes figures that only that version has). Checked on 2026-12-24 against our code, the cited sources and new prototypes. Chromium 159, SIMD build unless said otherwise; every prototype gave exactly the right sums.

## Adopted

1. **Shift and add in one pass** instead of two. Faster at every size.
2. **One level of Karatsuba on the stack** for the larger sizes. Best from 3 words up.

Nanoseconds for one product a·b·2ᵉ in a sum of 256 (second of two runs; the machine was disturbed in places, the ratios agree):

| Words | Today's `BigInt` | First prototype | One pass | Karatsuba, one pass | Comba, one pass | 28-bit digits | 28-bit digits, SIMD |
|---|---|---|---|---|---|---|---|
| 1 | 120.5 | 12.4 | **6.9 (17×)** | 10.3 | 9.0 | 7.8 | 11.5 |
| 2 | 256 | 37.1 | **32.4 (7.9×)** | 39.2 | 35.1 | 81.6 | 74.9 |
| 3 | 167 (run 1) | 42.0 | 34.9 (4.8×) | **32.0 (5.2×)** | 60.1 | 41.8 | 43.4 |
| 4 | 195.6 | 68.5 | 59.8 (3.3×) | **51.0 (3.8×)** | 94.0 | 85.3 | 92.9 |
| 6 | 282.3 | 143.1 | 133.5 (2.1×) | **121.0 (2.3×)** | 230.1 | 143.6 | 161.1 |
| 8 | 397.3 | 244.8 | 224.9 (1.8×) | **207.5 (1.9×)** | 369.3 | 219.1 | 249.0 |

3. **32-bit digits in the small type on every build.** One algorithm, one proof, and the public size means the same everywhere. This removes the weak point of our choice 3, whose digit count differed between builds. The type stays generic: the numerics session tried const generics with Aeneas and they are accepted.
4. **Output parameters** (`mul_into`, `add_mul(&mut acc, …)`) instead of a result type of W + M words.
5. **A signed accumulator in two's complement** with a guard word, instead of two accumulators.
6. **The add and subtract loops of BIGINT5 deserve another look,** for packed polynomials (P(x)·P(−x), coefficients of 1 to 8 words):

| Coefficients | One product | Two half squares |
|---|---|---|
| 64 to 128, 1 to 2 words | 1.20–1.32× | 1.06–1.17× |
| 64 to 128, 4 to 8 words | 1.00–1.29× | 1.10–1.25× |
| 871 | 0.96–1.02× | 1.00–1.16× |

## For the numerics session

7. **P(x)·P(−x) = E² − x·O²** (E and O the even and odd parts): two packed squares of half the length are 1.4 to 3.4 times faster than one packed product at every size measured.
8. **Radii as exact integers,** not `f64`. FLINT does use `double` with a factor 1 + 10⁻⁹ and a height limit (`arb_poly/mullow_block.c`, checked), but Aeneas has no model of floating point.
9. **Pointers:** FLINT now chooses between sums and blocks by a cost model (`arb_poly/mulmid.c`): up to 2 limbs of precision, sums below a length of about 55. Imbach and Moroz, arXiv 2302.06244 (exists; it uses the Newton polygon to find roots of polynomials with uneven coefficients). Bui, arXiv 2610.00387 (known to that session already).

## Measured, and not adopted

- **Comba,** column by column: slower than rows from 3 words up, by 1.6 to 1.8 times.
- **28- or 29-bit digits with late carries:** not faster than the best other form at any size, with or without SIMD. With 29 bits the claimed "normalize once at the end" would not hold: 18 digits put 18 products into a column for each term, so its room for 64 is used up after 3 terms.
- **Only the sizes 1, 2, 4 and 8:** not needed. Code is made only for the sizes a user names, so 3 and 6 cost nothing until used, and they are 1.4 to 1.8 times faster than the next larger one.

## Wrong, overstated or already so

- **"`inverse` lacks a guard for zero":** it has one (`Rational::inverse` fails with `DivisionByZero`). The handoff did not mention it.
- **"15 to 36 ms out of 19,100 ms":** the first figure is for one pass of 23 steps, the second for a whole run with many passes. The direction is right: for long even polynomials the big product matters more than the small type.
- **"Aeneas restricts const-generic functions":** the cited guide is of another tool (leanfran). The numerics session's own trial says they are accepted.
- **"BIGINT5 slowed two problems by code layout":** not known. The loops alone also slowed two Integration problems by 2 to 3%.

## Open, for others

- **The gcd charge that is no longer computed** in Integration's fractions hides a gain from its budget. Changing it moves the points where problems stop, so it is for the Integration session, with a new version of its counts.
- **The 18 real polynomials** should be looked at before the numerics session fixes its block lengths.
