# BIGINT9 part B: the new functions of `rezanova-bigint`, for review by the sessions that use the crate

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

Branch `claude/zen-keller-ydb5is`. Nothing in your engine is switched over, apart from ten lines that Clippy asks for (below). The question to each session: **are these the names, meanings and refusals you would want?** Some of them can never change once the pull request is merged; they are marked "fixed for good".

## In place (`src/in_place.rs`)

| Function | What it does |
|---|---|
| `+= -= *= /= %=` | with a borrowed or an owned number |
| `a + b`, `a - b` with an owned operand | uses its memory; with two owned ones, that of the one with more room |
| `x.add_shl(&y, k)`, `x.sub_shl(&y, k)` | `x ± y·2ᵏ` without making the shifted number. Panics when the result cannot fit in memory |
| `iter.sum()`, `iter.product()` | borrowed or owned numbers; the product is taken in a balanced tree and stops at the first 0 |

A number that was calculated in place may hold more memory than its value needs. `shrink_to_fit` gives it back.

## Small arithmetic and the top bits (`src/arith.rs`)

| Function | What it does |
|---|---|
| `a.lcm(&b)` | never negative; 0 when either is 0 |
| `a.is_multiple_of(&b)` | like Rust's own: only 0 is a multiple of 0, no panic |
| `a.div_ceil(&b)` | rounds up; panics for `b = 0`, like the other divisions |
| `a.abs_diff(&b)` | a `BigInt`, never negative |
| `a.top_bits() -> (u64, bool)` | the 64 highest bits of the size, the highest set bit on top; whether anything below is set; `(0, false)` for 0 |

## Conversions (`src/convert.rs`)

| Function | What it does |
|---|---|
| `From` | every integer type and `bool` |
| `TryFrom<&BigInt>`, `TryFrom<BigInt>` | every integer type; the error is the plain marker `TryFromBigIntError` |
| `from_be_bytes`, `to_be_bytes` | as the existing `le` ones: a sign, and the size without zero bytes on top |
| `from_signed_le_bytes`, `to_signed_le_bytes`, and `be` | two's complement, as short as possible; 0 is one zero byte, and no bytes read as 0 |

Both error types implement `core::error::Error`. The text of `ParseBigIntError::InvalidDigit` says "invalid digit" instead of "invalid decimal digit".

## Bits (`src/bits.rs`)

Everything reads a number as endless two's complement, as JavaScript's BigInt does.

| Function | What it does |
|---|---|
| `& \| ^ !`, `&= \|= ^=` | |
| `<< >> <<= >>=` | by `i32`, `u32`, `u64`, `usize`; `>>` rounds down; a negative count panics |
| `x.bit(k)`, `x.set_bit(k, on)` | |
| `x.low_bits(k)` | `x` modulo 2ᵏ, never negative |
| `x.count_ones()` | `None` for a negative number |
| `x.is_power_of_two()` | false for a negative number |

## Text (`src/radix_any.rs`)

`to_string_radix(r)` and `from_str_radix(text, r)` for bases 2 to 36 (another base panics): lowercase out, both cases in, no prefixes or underscores. `{:x} {:X} {:o} {:b}` with a minus sign and Rust's own flags.

## Hash and random numbers: fixed for good

- **`Hash`:** the sign as one byte, the number of 64-bit words as a `u64`, then the words, lowest first. The same with 32-bit and 64-bit digits.
- **`BigInt::random_bits(bits, next)`:** takes ⌈bits / 64⌉ words from `next`, the lowest first, and drops the highest bits of the last one.
- **`BigInt::random_below(&bound, next)`:** draws as many bits as `bound − 1` has, and draws again while the number is not below `bound`. `None` when `bound` is below 1; a bound of 1 takes no word.

## Cost figures (`src/cost.rs`)

New: `lcm`, `bitwise`, `add_shl`, `to_radix`, `from_radix`, `random` (one draw). All existing figures and `MODEL_VERSION` are unchanged.

## Ten lines changed in your crates

Clippy now asks for `x *= y` where a crate writes `x = x * y`, because `BigInt` has these operators. The results are the same.

| Crate | Lines |
|---|---|
| `rezanova-display` | 3 in `printer/equation.rs` |
| `rezanova-equation` | 4 in `presentation/values.rs` |
| `rezanova-graph` | 2 in `exact/zpoly.rs` |
| `rezanova-integration` | 1 in `alg_route_c.rs` |

**A branch of yours that writes `x = x + y` with a `BigInt` will fail Clippy once it has this version.** The change is the same one.

## Answers

| Session | Answer |
|---|---|
| Numerics | **Fine, no objections,** also not to what is fixed for good (at `e918d9d5`). One request, done: the digit part of `top_bits` is a private function `slice_top`, which its proof tool can read. The in-place sums may need a rewrite for the proofs later; it will bring one that it has tried. |
| Primes | **Fine, no objections,** also not to what is fixed for good. Two sentences for the documentation, to come with the next change of the crate: `random_bits(0, …)` takes no word; `random_below` takes ⌈bits(bound − 1) / 64⌉ words per attempt. |
| Equation | **Fine** (2026-12-25, from the owner's screenshot): its branch does not touch the changed files. |
| Graphing | **Fine** (2026-12-25, from the owner's screenshot): the two lines in `zpoly.rs` arrive with `main`. |
| Integration | **Fine** (2026-12-25, from the owner's screenshot): `Hash` of 0, spare memory that never shows in `==` or `Hash`, and `random_bits(0)` are as it wants them. |
