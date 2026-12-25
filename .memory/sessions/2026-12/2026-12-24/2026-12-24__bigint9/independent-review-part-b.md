# BIGINT9 part B: the independent review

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

An agent that knew nothing of the work read the new code, wrote its own tests against Python's integers (1.2 million results, on 64-bit digits, 32-bit digits and real WebAssembly), and planted 79 mistakes.

**Its verdict: no wrong result, no value stored in a second form, no overflow and no endless loop.** The notes:

| Finding | What was done |
|---|---|
| "Panics" is an abort on 64-bit machines when memory cannot hold the result | said in every place |
| The README and the module text called all compound assignments "in place"; only `+=`, `-=`, `add_shl`, `sub_shl`, `set_bit` and the sign are | text corrected |
| One carry doubled the memory of an owned sum, and no cost figure showed it | a sum now takes exactly what it needs; `add_shl` may still double, which its figure says |
| `low_bits` had no word on its cost for a negative number | the figure to take is named |
| `random_below` never returns when the source is stuck on one word | said |
| The capacity for a text of over 859 million digits in base 32 could overflow in WebAssembly | calculated the other way round |
| The bit operations copied both numbers first | rewritten digit by digit, with one new number |
| Base 10 text exists twice, in `radix` and as a case of `radix_any` | kept: decimal is on the engines' path, and its digits are divided by a constant |
| With `use core::ops::Shl`, `x.shl(k)` on an owned `x` now means the operator, which takes `x` | kept: a compile error at worst, and the trait is what Rust programs expect |

**Gaps in the tests, all closed and checked by planting the mistake again:** shifts too long for memory in the new functions, in WebAssembly (without the check, `5 + 2^(2^37)` would have been a wrong number; 80 checks fail now); `>>` by a negative count; that sums really stay in place and take no more memory than needed; that a product stops at 0 and is taken in a balanced tree; the limits of two cost figures.
