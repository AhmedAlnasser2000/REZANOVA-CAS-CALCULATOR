# BIGINT9: no work for trivial numbers, then the standard functions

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

Status: **approved by the owner, 2026-12-24** ("We did sent a handoff for Gemini for this right? If yes then option 1"; it was sent, and `gemini-review-check.md` is the checked answer). Kind: `backend`. Two pull requests:

- **Part A, speed:** short cuts in `rezanova-bigint`, and a short path for whole numbers in the fractions of Integration and Equation. No interface changes.
- **Part B, functions:** the additive public interface of `rezanova-bigint`.

**Who gains:** Part A: everyone who solves an integral or an equation. Part B: the numerics session before its gate N4 (adding in place), the primes session (random numbers), and users of the published crate.

## 1. What the measurements say

| Group | Short cuts in the crate | With the fractions too |
|---|---|---|
| Integration, typed | 1.12× | **2.66×** |
| Integration, heavy | 1.13× | **1.77×** |
| Equation, typed | 1.04× | **1.15×** |
| Equation, heavy | 1.03× | **1.04×** |

Time in Chromium with the prototypes; every answer identical. The reason: 64 to 95% of the gcds have 0 or 1 as one number, 95% of typed Integration's divisions are by 1, and most fractions are whole numbers. Details: `measurements.md`, `gemini-review-check.md`.

## 2. Part A: speed

**In `rezanova-bigint`:**

| Operation | Change |
|---|---|
| gcd | 1 at once when either number is 1 or −1. Two words: one division first when their sizes differ by 8 bits or more, then a loop without swaps |
| product | two words whose leading zeros add up to 65 or more: one plain product. One number is 1 or −1: a copy, with the sign |
| sum, difference | one number is 0: a copy |
| division with remainder | by 1: a copy and remainder 0. Two words: one division, the remainder from the quotient |

**In the fractions** (`rezanova-integration/src/rational.rs`, `rezanova-equation/src/core/algebra/rational.rs`):
- **Sum and product of two whole numbers that fit one word,** with a result that fits: computed directly.
- **Work counts do not change.** The charges of all skipped steps add up to a fixed sum. If both budgets cover it, it is taken at once. If not, the old steps run and stop where they always did.
- **Tried while building, kept only if it pays:** the same for a difference, a negation, a comparison and a whole number with a fraction.

**What does not change:** results, signatures, cost figures, work counts, and the functions in `nat/` that the numerics session proves.

## 3. Part B: the functions

| Group | Functions |
|---|---|
| Arithmetic | `lcm` (never negative; 0 when either is 0); `+= -= *= /= %=`; `add_shl`, `sub_shl` (± b·2ᵏ in place); an owned sum reuses the operand with more room; `Sum`; `Product`, multiplied in a balanced tree; `is_multiple_of`, `div_ceil`, `abs_diff`; `top_bits`, the 64 highest bits and whether any bit below them is set, without new memory (asked for by the numerics session, 2026-12-24; added by the owner the same day) |
| Conversions | `From` for the missing integer types and `bool`; `TryFrom` back to every integer type; big-endian bytes, and signed bytes in two's complement in both orders |
| Bits | `& \| ^ !` and their `=` forms as on endless two's complement, like JavaScript's BigInt; `<< >> <<= >>=`; `bit(k)`, `set_bit(k, on)`; `low_bits(k)`, the value modulo 2ᵏ; `count_ones` (`None` for a negative number); `is_power_of_two` |
| Bases | Text in every base from 2 to 36, both ways: powers of two digit by digit, the others by divide and conquer, so that no base becomes slow for long numbers. `{:x} {:X} {:o} {:b}` with a minus sign, and Rust's own padding |
| Hashing | `Hash` over the sign and the 64-bit words, the same with either digit size |
| Random | `random_bits(bits, next)`, `random_below(bound, next)`; the caller gives the source of 64-bit words. For a bound b: as many bits as b − 1 has, lowest word first, the top word cut; again if the number is not below b; `None` if b is below 1 |
| Housekeeping | `shrink_to_fit`; both error types implement `Error`; the new one is a plain marker |

- **New functions get cost figures of their own.** Existing figures stay.
- **The engines are not switched to the new functions** in this gate. Their sessions do that when they work on those places.

## 4. Decisions

| # | Decision | Answer |
|---|---|---|
| D1 | Short cuts for trivial numbers | in this gate (owner) |
| D2 | Which functions | all on the list but faster decimal reading (owner), and the useful ones of the review (owner) |
| D3 | The inside of public functions may change, with identical results | yes, a standing rule (owner; `AGENTS.md`) |
| D4 | The fractions, and how it all goes in | **speed first in one pull request, built here; the Integration and Equation sessions review it. The functions follow in a second one** (owner) |
| D5 | Spare memory | never given back by itself; `shrink_to_fit` for the caller |
| D6 | Random numbers | drawn again if too large; fixed for good |
| D7 | Hexadecimal of negative numbers | a minus sign, as in `num-bigint` |

## 5. Tasks

**Part A**
1. **Tests first.** The old functions stay in the tests as referees. For the crate: every pair of edge values (0, ±1, ±2, around 2^31, 2^32, 2^62, 2^63, 2^64, long numbers) and random ones. For the fractions: values, counts and the stopping point at every possible limit, in both engines.
2. The short cuts, then the fractions, each counted and timed.
3. Deliberate mistakes, each of which must fail a test.
4. The core benchmark on all 630 problems, the instruction count, and the recorded answers of both engines on every build.
5. An independent review; the Integration and Equation sessions review their crates. Pull request on the owner's word.

**Part B**
6. Group by group, tests first: against plain references natively on both digit sizes, against JavaScript's BigInt in both WebAssembly builds. Hashes and random numbers against recorded values that never change.
7. An example in the documentation of every function; README and changelog; the published version: the owner updates it on crates.io after part B is merged, and wants to be told when (2026-12-25).
8. An independent review; the numerics, primes, Equation, Graphing and Integration sessions review the interface. Pull request on the owner's word.

## 6. It passes when

**Part A**
- every answer of the core benchmark and every recorded answer is identical, work and memory included;
- typed Integration is at least 2× faster in Chromium, heavy Integration at least 1.5×; no group is slower;
- no counted problem needs more than 0.5% more instructions.

**Part B**
- adding in place is at least 1.5× faster than making a new number from 128 bits up;
- text in base 3 and base 36 grows like base 10 for long numbers, not with the square of the length;
- no counted problem needs more than 0.5% more instructions.

**Both:** the app's modules grow by no more than 1 KB (the prototype of part A makes them 0.4 and 1.9 KB smaller); all checks are green. If one is missed, I stop and bring the numbers.

## 7. Risks

- **A wrong fixed sum would move a stopping point.** That is what the tests at every limit are for. They must also fail if someone changes a cost figure later without changing the sum.
- **Other sessions work in the same crates.** Integration's 9A branch does not touch `rational.rs`; Equation's session is asked before I start.
- **The published crate:** new public functions cannot be taken back lightly. Names and meanings follow Rust's own integers where they exist.
- **More `From` types can make a literal ambiguous** in someone's code. All crates here are compiled as the check.
- **Proofs:** the numerics session knows that `BigInt`'s operators change here and that `nat/` does not.
