# For BIGINT8: what our proof tool accepts, and how long the blocks are

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Date: 2026-12-24. Answers to the bigint session's questions of the same day (its branch `claude/zen-keller-ydb5is`, `0d46d471`, dossier `2026-12-24__bigint8`). Also the writing rules for our own crate from N1 on.

## 1. Rust forms the tool accepts

Tested one function at a time with Aeneas `nightly-2026.12.24` and Lean 4.36.0. "Yes" means it is translated and Lean reads the result with no function left without a model. **It does not mean that anything is proved.**

| Form | Accepted |
|---|---|
| Const generics: `[u32; D]` by index, with `while` or `for i in 0..D` | yes |
| The prototype's `mul_add` (variant A), `u32` digits with `u64` products | yes |
| Arrays of arrays `[[u32; 2]; W]`, read and written by two indexes; a slice of arrays | yes |
| A generic array passed to a function on slices | yes |
| `const { assert!(N + M == K) }` | yes; it becomes a condition in the theorem |
| `overflowing_add`, `split_at_mut`, `array::from_fn`, `break` inside `for` | yes |
| `iter()`, `iter().enumerate()`, `iter().zip()`, `iter().rev()`, `iter_mut()`, `chunks_exact()` | yes |
| **`as_flattened`, `as_flattened_mut`** | **no model:** translated, but as an unknown function that we would have to describe and trust |
| **`iter_mut().zip()`, `iter_mut().enumerate()`** | **no:** Lean refuses the translation |

In the `iter().zip()` test, `^` on two references had no model; on values it has one.

## 2. How long the blocks are, step by step

**Not Graphing's polynomials,** which are on the owner's computer. These are of the same kinds: the discriminant of a random curve of degree 30 (degree 870, 715 bits), moved to two centres, and others. Script: `trials/graeffe-blocks.py.txt`, run outside the repository with python-flint, for notes only. Its construction was checked against FLINT on a small curve.

A block is a run of coefficients within 3p + 512 bits of each other after one common scaling. A product is "needed" if it reaches the window of p + log₂ n bits of its sum.

| Curve of degree 870, 23 Graeffe steps | Needed products, of 4.37 million | In blocks of 64 or more | In blocks of 128 or more |
|---|---|---|---|
| Centre 0, 128 bits | 0.96 million | 86% | 85% |
| Centre 0, 512 bits | 1.33 million | 86% | 85% |
| Centre 1, 128 bits | 0.36 million | 55% | 47% |
| Centre 1, 512 bits | 0.73 million | 67% | 58% |

By step, at centre 0 and 512 bits:

| Steps | Needed products | In blocks of 128 or more |
|---|---|---|
| 1 to 4 | 748,000 | 100% |
| 5 to 8 | 416,000 | 87% |
| 9 to 12 | 118,000 | 21% |
| 13 to 23 | 47,000 | 0% |

- **The size differences double at every step,** so the blocks shrink, and the needed products shrink with them.
- **Both methods are needed:** one big product in the early steps, small sums in the late ones.
- **Few products are needed at all** if a sum skips the terms below its window: 8 to 30% of them on this curve, 43 to 51% on a dense random polynomial of the same degree.
- The Mignotte polynomial has short blocks from the start: 2% in blocks of 64 or more.
- With a tighter limit (2p) the shares fall, at centre 1 to 14% (128 bits) and 42% (512 bits) in blocks of 64 or more.

**What the small type still gains** once blocks of 64 or more use one big product. An estimate: our counts times the bigint session's speeds for sums, without packing, exponents or radii. One pass of 23 steps:

| | Products left | With today's `BigInt` | With the small type |
|---|---|---|---|
| 128 bits, centre 0 / centre 1 | 136,000 / 164,000 | 12.2 / 14.7 ms | 1.6 / 1.9 ms |
| 512 bits, centre 0 / centre 1 | 186,000 / 243,000 | 59.6 / 77.7 ms | 30.4 / 39.7 ms |

At 128 bits and centre 1, the small type alone would do everything in about 4.3 ms, so there the big product hardly matters.

**Correction, same day: this gain is too high.** Both speeds are for sums without exponents, and every real term needs a shift. The bigint session then measured the small type with a shift for each term (its `measurements.md` §2b): 27.2 ns at 2 words instead of 11.7, and 243.8 at 8 words instead of 163.4. The last column becomes 3.7 / 4.5 ms at 128 bits and 45.3 / 59.2 ms at 512 bits. Today's `BigInt` needs the shift too. The bigint session measured that as well: 138 ns at 2 words and 393 at 8.

| With a shift for each term | Today's `BigInt` | The small type | Gain |
|---|---|---|---|
| 128 bits, centre 0 / centre 1 | 18.8 / 22.6 ms | 3.7 / 4.5 ms | 5.1 times |
| 512 bits, centre 0 / centre 1 | 73.1 / 95.5 ms | 45.3 / 59.2 ms | 1.6 times |

This table replaces the one above. It is still an estimate: speeds measured, counts from polynomials we made, no radii.

**Not known:** the same counts on Graphing's 18 polynomials (up to 119,000 bits, and the centres its cover really uses). They must be taken at every Graeffe step, not on the starting polynomials, which look far more even.

## 3. Shift for each term, or whole words

Our first choice is **whole-word offsets:** bring each coefficient once to an exponent that is a multiple of 64, then add every product at a word offset and shift once at the end. A step then needs one shift per coefficient (871) instead of one per product (up to 190,000).

The price: a coefficient of p bits can take up to 63 bits more, so often one more word. At 1 and 2 words that may cost more than it saves. **Not measured.** N3 decides it.

What we need either way: `add_mul` and `sub_mul` with a word offset given at run time.

**Settled the same day by the bigint session's measurement** (its §2b): a bit shift for each term is as fast as whole words or up to 9% faster at 1 to 8 words, and needs no longer operands. So the shift is given in bits, at run time, and our first choice above is dropped.

## 4. Sizes by name

Two indexes (`a[i / 2][i % 2]`) are 1.4 to 1.5 times slower from 4 words (its §2c), so the type is likely to be generic in the number of digits, with one name for each size in words. **Our crate can live with that.** Tried with the tool and accepted: our own function generic in the digit count, called with a named size, with `const { assert!(A == 2 * D + PER_WORD) }` and a constant `WORDS`.

What we need from it:
- a name for each size from 1 to 8 words, and for each accumulator width;
- a constant with the size **in 64-bit words,** because our work costs may not depend on the digit size;
- every shift, offset and length in bits, so that our code never names a digit.
