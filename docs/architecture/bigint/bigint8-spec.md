# BIGINT8: numbers of a fixed size, and one work meter

Status: approved by the owner, 2026-12-24. Plan, measurements and the checked outside review: `.memory/sessions/2026-12/2026-12-24/2026-12-24__bigint8/`. Code: `crates/rezanova-bigint/src/fixed.rs` and `cost.rs`.

## 1. What it is for

The numerics crate, and through it Graphing's X2, adds up long sums of products of numbers of 64 to 512 bits. With `BigInt` every product and every partial sum takes memory. `Fixed` keeps them in place. Typed Equation and Integration problems gain almost nothing from it, so those crates are not changed.

## 2. The type

| Point | Rule | Why |
|---|---|---|
| Value | `Fixed<D>`: unsigned, D digits of 32 bits, least significant first | Sign and exponent belong to the caller's number format |
| Digits | 32 bits in **every** build | One algorithm and one proof; a size means the same everywhere |
| Size | D is even; names count 64-bit words, `Words1` to `Words25` | A size is stated in words, never in digits |
| Operands | at most 8 words in a product, checked when compiling | The kernel's buffers are this long |
| Accumulator | a wider `Fixed`, taken modulo 2^`BITS`, read as signed in two's complement | Sums may pass below zero on the way |
| Terms | `add_mul`, `sub_mul` for a·b·2ᵏ; `add_shl`, `sub_shl` for a·2ᵏ | Ball sums also have terms without a partner |
| Lost bits | `shl` and `shr` say whether a set bit was lost | The caller rounds and must know |
| Too long | `from_bigint` and `resize` return `None` | Nothing is cut off silently |

## 3. How it multiplies

- Up to 2 words: row by row. From 3 words, with operands of equal size: one step of Karatsuba on the stack. Unequal operands: row by row. Measured in Chromium, nanoseconds for one shifted product in a sum, rows against Karatsuba: 32.4 and 39.2 at 2 words, 34.9 and 32.0 at 3, 59.8 and 51.0 at 4, 133.5 and 121.0 at 6, 224.9 and 207.5 at 8.
- The shift is part of the pass that adds the product, so there is no second pass.
- Column-by-column products and 28-bit digits with late carries were measured and are not faster.

## 4. The work meter

`rezanova_bigint::cost` has the trait `Meter`, the refusal `Stop` and three meters: `Unmetered`, `Counting` and `Budget`. A step is charged before it runs, and a refused charge takes nothing. The numerics and primes crates had the same trait each for themselves. No cost figure changed.

## 5. Changes to the numbers of any size

- **Faster loops in place (part B).** From 8 digits, adding to and subtracting from a number in place takes two 32-bit digits in one step. Karatsuba, Toom and long division use these loops; the add and subtract that make a new number do not. Products of packed polynomials below the transform's length become 1.2 to 1.3 times faster (64 to 256 coefficients of 1 word, 64 to 128 of 2 words, 64 of 4 words); their squares 1.1 to 1.2 times, also at 128 of 4 words and 64 to 128 of 8. Longer ones stay the same.
- **Very long shifts.** In WebAssembly the number of whole digits in a shift was cut to 32 bits, so shifts by 2³⁷ bits or more answered wrongly. It is compared in 64 bits now. A left shift whose result cannot fit in memory stops, like any other allocation that is too large.
- **Words the proof tool can read.** `trim`, `cmp`, `bit_len`, `trailing_zeros`, the borrowed magnitude and Karatsuba's helpers. Same results.
- **Switch points unchanged.** Measured again (`benchmarks/bigint8/`): all are close to the best, except that Toom-3 seems to pay earlier than its 380 digits. Two passes in each build put the point between 124 and 243 digits, with gains of 1 to 9% up to 380, close to the noise.

## 6. Rules for changes

- Loops go by index, because the numerics session proves them with Lean and Aeneas.
- No `unsafe`, no 128-bit arithmetic, no code for one platform only.
- Every operation is tested against `BigInt` (`tests/fixed.rs`) and, in both WebAssembly builds, against JavaScript's BigInt (`tools/bigint-wasm-check.mjs`): the ones on a single size at each of the 25 named sizes, products at 1 to 8 words and at unequal pairs.
