# Gemini's BIGINT9 review, checked claim by claim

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

The review answers `gemini-review-handoff.md` (it is dated 2026-12-25). Checked on 2026-12-24 (UTC) against our code, the sources we could open, and new prototypes. Machine: the 4-core cloud machine (Intel Xeon, 2.10 GHz); Chromium 159, SIMD build.

## Adopted

1. **A short path for whole numbers in the engines' fractions** (his question 9, "high priority"). He expected another 1.15–1.35× on typed Integration. **It is far more:**

| Group | Instructions: his short cuts in the crate | … with the fractions too | Time in Chromium: short cuts / with fractions |
|---|---|---|---|
| Integration, typed | 1.13× | **3.01×** | 1.12× / **2.66×** |
| Integration, heavy | 1.13× | **1.88×** | 1.13× / **1.77×** |
| Equation, typed | 1.07× | **1.19×** | 1.04× / **1.15×** |
| Equation, heavy | 1.05× | **1.07×** | 1.03× / **1.04×** |

   - All 617 answers are the same byte for byte.
   - **Work counts stay the same.** For whole numbers of one word the charges of all steps add up to a fixed sum. If both budgets cover the sum, it is taken at once; if not, the old steps run and stop where they always did. Integration's referee test for every possible limit passes.
2. **A better guard for short products.** The product of a and b fits when the leading zeros of |a| and |b| add up to 65 or more. That is 2.2 ns where our 32-bit test needed 4.9 to 5.1, for uneven pairs such as 50 by 10 bits. They are 12% (typed) and 17% (heavy) of Equation's short products.
3. **The gcd loop without swaps:** 15 to 22% faster than today's.
4. **One division first when the sizes differ,** as GMP does. We take a gap of **8 bits,** not his 12: at 20 by 10 bits it needs 14.4 ns against 21.8. Any limit from 3 to 8 performs alike here. The larger one is safer where division is slow. 20 to 24% of the remaining gcds differ by 12 bits or more, another 6 to 10% by 8 to 11.

| Bits | Today | No swaps | … division first from 8 | … from 12 | Euclid |
|---|---|---|---|---|---|
| 8, 8 | 10.5 | 8.9 | 9.3 | 9.4 | 16.9 |
| 30, 30 | 50.3 | 42.2 | 43.2 | 47.1 | 62.0 |
| 63, 63 | 123.6 | 98.9 | 101.8 | 103.6 | 126.7 |
| 20, 10 | 25.1 | 20.6 | 14.4 | 21.8 | 22.4 |
| 50, 10 | 68.8 | 56.7 | 14.7 | 14.3 | 21.3 |
| 60, 30 | 97.4 | 75.7 | 47.6 | 48.6 | 61.8 |

   Nanoseconds for one gcd, 512 random pairs.
5. **An owned sum reuses the operand with more room,** not always the left one.
6. **Never shrink by itself; `shrink_to_fit` for the caller.**
7. **Random numbers:** rejection as planned; `None` for a bound below 1; the mask's edge at 64 bits tested.
8. **`TryFrom` fails with a plain marker,** for owned and borrowed numbers alike. Both error types get Rust's `Error` trait, which `no_std` has had since 1.81.
9. **Every base from 3 to 36 reads and writes by divide and conquer,** and powers of two digit by digit. Today's method knows base 10 only, so this is real work.
10. **`Product` multiplies in a balanced tree** instead of one after another.
11. **His test cases** for negative numbers in bit operations, shifts, `low_bits` and `is_power_of_two`, and Rust's own padding for `{:#x}`.
12. **The complete prototype was timed again,** in the table above. He was right that our table mixed two versions. No problem was slower in any of the eight runs.
13. **Our wording was wrong:** gcd(a, 1) halves its way down, it does not count down by 1.
14. **More functions** (owner: "The useful ones"): `&= \|= ^= <<= >>=`, `set_bit`, `is_multiple_of`, `div_ceil`, `abs_diff`, big-endian and signed bytes, `shrink_to_fit`.

## Already so

- **The trap at `i64::MIN / −1`:** the prototype uses `checked_div`, which gives `None` there, and goes the long way.
- **Short cuts for shifts by 0 and for powers of 0, 1 and −1** exist.
- **Shifting a negative number right rounds down** already.
- **Exact division by an odd word** exists inside Toom's method.

## Measured, and not adopted

- **A test for equal numbers in the gcd:** 25 to 33% of Integration's remaining gcds have equal numbers, but the new loop ends in its first step then.
- **A test for division by −1:** at most 0.04% of Equation's divisions, none in Integration.

## Wrong or overstated

- **"`From<bool>` is unidiomatic for Rust math crates":** Rust's own integers have had it since 1.28, and `num-bigint` has it too. It stays.
- **"The guard covers all pairs that do not overflow":** almost. 0.2 to 0.4% of the short products in Equation and heavy Integration fit but fail the test, and go the old way.
- **"Even with a 72-instruction short cut":** 72 includes about 50 for the test loop.
- **A crate `rezanova-nt`** does not exist; he means `rezanova-primes`.

## For later

- **Exact division by an odd word as a public path,** "3–5× faster": belongs to BIGINT11, to be measured there.
- **Giving back very large buffers by itself:** no user has the problem yet.

## Not checked

He opened his sources as search snippets, and says so. We could not open these: Lemire's blog, the LLVM pull request 77747, GMP's `tune/README`, and Jaffer's page. He confirms the three counts we had from a search summary, and adds that Jaffer counted results, not operands, gcds or denominators.
