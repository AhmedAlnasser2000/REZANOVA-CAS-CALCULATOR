# BIGINT11: modular products that stay in their form, and division (plan, approved)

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

**Status: approved by the owner on 2026-12-25; part A is built first.** Requests: `requests.md`. Sources: `sources.md`. Draft 1 was reviewed by Fable 5.2 (`fable-review.md`) and, for part A, by the primes session; draft 2 by Gemini (`gemini-review-check.md`); the Equation, Graphing, Integration, numerics and primes sessions have answered (`requests.md`).

## 1. What and why

- **Part A, for the primes session, now.** Its prime tests are long chains of products modulo one odd number. Today every `MontgomeryCtx::mod_mul` brings both numbers into Montgomery form, multiplies, and brings the result back, and asks for memory at each step.
- **Part B, for the numerics session, before its gate N4.** It divides in its current gate and wants to prove that code. It throws the remainder away after asking whether it is 0.
- **Equation and Integration gain little.** Integration uses `mod_pow` in four places, nobody uses `mod_mul`; an earlier division with half the allocations gave the engines 0.98 to 1.007×.

## 2. Decisions

| Decision | By |
|---|---|
| Both parts, two pull requests, A first | owner, 2026-12-25 |
| **The simple version first:** numbers stay in the form, with the product code that the crate has. Digits of 29 or 30 bits, a reduction apart from the product, and a square of its own are not in this gate. After it, the time that the browser spends here is measured; a gate of its own follows only if that is worth it | owner, 2026-12-25 |
| **A mix-up of two moduli is always refused,** in every build. If the primes session notices the cost, back to the owner | owner, 2026-12-25 |
| The plan with its limits in §6 | owner, 2026-12-25 |
| Preparing a context may be slower by itself below 3,300 bits (1.6× at 128 bits), because every use is faster | owner, 2026-12-25, after the measurement |
| The version number at the end | open: the owner |

## 3. Part A: the interface

Two new types: `Residue`, a number modulo the modulus of its context, always fully reduced; and `MontScratch`, the working memory, from `ctx.scratch()`. Everything else is a method of the existing `MontgomeryCtx`.

| Function | Notes |
|---|---|
| `enter(&BigInt) -> Residue`, `enter_into`; `leave(&Residue) -> BigInt` | any integer goes in, also a negative one or one above the modulus; 0 to m − 1 comes out |
| `zero()`, `one()`, `minus_one()`; `is_zero`, `is_one`, `is_minus_one`; `==` | without leaving the form |
| `mul_into(out, a, b, scratch)`, `square_into(out, a, scratch)` | |
| `add_into`, `sub_into`, `neg_into`, `double_into`, `halve_into` | halving is x/2 modulo m |
| `mul_small_into(out, a, k: i64, scratch)` | |
| `mul_assign`, `square_assign`, `add_assign`, `sub_assign`, `neg_assign`, `double_assign`, `halve_assign`, `mul_small_assign` | the same in place, because Rust does not allow `mul_into(x, x, b)` |
| `pow_into(out, base, e: &BigInt, scratch) -> Option<()>`, `pow_u64_into` | base and result in the form; `None` for a negative exponent, and `out` stays as it was; any base to the power 0 is 1 |
| `pow2(e: &BigInt) -> Option<Residue>` | 2^e by squaring and doubling, starting with the largest power below the modulus |
| `invert(a) -> Result<Residue, BigInt>` | the error is gcd(a, m): m itself for a = 0 |
| `Residue::clone_from` | reuses memory |

- **`MontScratch`** belongs to no modulus: one may be used with several contexts, it grows when needed, and what it held before never matters.
- **No memory in a chain:** the `_into` and `_assign` functions ask for none once their buffers have been used. `enter`, `leave`, `pow2`, `invert` and the table of a power may.
- **No panic on valid input.** A residue of another modulus is not valid input: every operation compares a mark and panics when it differs. The mark has 128 bits and is calculated from the whole modulus, once per context, the same with both digit sizes, so every build refuses the same (`gemini-review-check.md`, "The mark"). It is not a proof that two moduli are equal; the documentation says so. The context stays usable from several threads.
- **The form stays hidden:** no `Hash`, no bytes, and `Debug` prints no digits.
- **`mod_mul` and `mod_pow` keep their results** and share the new code inside.
- **Cost figures,** from bit lengths only: to and from the form, product, square, addition (also subtract, negate, double, halve), `mul_small`, power, base-2 power, inverse. They are additions, so `MODEL_VERSION` stays 1; it rises if one changes later.
- With this pull request go the two sentences that primes asked for in the documentation of `random_bits` and `random_below`.

## 4. Part B: division, agreed with the numerics session

- `reciprocal_word`, `div_2by1`, `reciprocal_3by2`, `div_3by2` and `submul` stay as they are; they are being proved now.
- `knuth` gets a new form on slices: one quotient digit in a function of its own, loops by index, no allocation inside. **Adding the divisor back becomes one step instead of a loop:** the numerics session has proved in Lean, for every digit size, that the estimate is at most one too high and that one addition repairs it (2026-12-25, `claude/numerics-n2-division`). The two test counters stay behind `#[cfg(test)]`.
- **New public function** (agreed with the numerics session, 2026-12-25): `checked_div_trunc_cmp(&self, b: &BigInt) -> Option<(BigInt, core::cmp::Ordering)>`; `None` for a zero divisor; charged by the existing `cost::div_rem`. Its comment says, as numerics' theorem will: "q is a/b rounded toward zero, and the `Ordering` is that of the exact a/b compared with q." (Agreed twice: first with a `bool`, then with the `Ordering` after Gemini's review.)
- The division of long numbers sets aside zero digits at the low end of the divisor first; the answer "something is left" must look at the digits of the dividend below them too.
- **Not built: a faster exact division** (from the low end). Graphing measured that it needs none, Equation does not ask for it, and Integration, which would welcome one, says a later gate could measure first. Measured now in WebAssembly instructions, by doing every such division of long numbers twice (2026-12-25):

  | | Equation, typed / heavy | Integration, typed / heavy |
  |---|---|---|
  | Share of all work | 1.0% / 1.2% | 4.6% / **15.4%** |
  | Largest share in one problem | 5.8% / 5.9% | 18.8% / 24.5% |

  Even a division that cost nothing would make heavy Integration problems 1.05× faster on average. All users demand that a division with a remainder is still refused, and seeing that costs most of what the method saves. So it is a candidate for later, for Integration.
- **Not built either:** fewer allocations in the recursive division, which starts at 95 digits and is not in the range that numerics named.
- The new form goes to the numerics session before the review, so that it can try its proof tool. It connects the loop with its proof then.
- If part B reaches `main` before that session's second pull request, or part A touches `limb.rs`, it is told first, because its translation must be written again.

## 5. How it is tested

**Part A**
- Every operation against the same calculation on `BigInt` with a remainder, natively with both digit sizes, and against JavaScript's BigInt in both WebAssembly builds. `mod_mul` and `mod_pow` also against their old versions.
- **Moduli:** 3, 5; one below, at and one above 2^32 and 2^64 and their multiples; a top digit that is full, and one that is 1; all ones; random ones to 33,000 bits. Values 0, 1, m − 1 with each.
- **Inputs:** negative numbers, numbers above the modulus, its multiples; `mul_small` with 0, negative numbers and `i64::MIN`; exponents 0 and 1; an inverse with a common factor.
- **Long chains** compared at every step, with buffers that held something longer or shorter before.
- **Mix-ups:** every operation refuses a residue of another modulus, in release builds too, on every build alike; also moduli of the same length with the same low words (2^128 + 1 and 2^128 + 2^64 + 1). One `MontScratch` used with several moduli in turn.
- **Memory** counted with a counting allocator. **Cost figures** equal with both digit sizes.

**Part B**
- The new `knuth` against the old one, with the crafted cases that reach the two rare paths.
- The new function against quotient and remainder: one word, one digit, basic and recursive division, all four pairs of signs, a dividend shorter than the divisor, exact divisions of negative numbers, and divisors with zero digits at the low end, where only the lowest digits are left over.

**Both:** deliberate mistakes in every new function, each noticed; an independent review.

## 6. It passes when

Lengths are in bits. "Not slower" means within 3%, the noise of the measurement, and is measured again when it looks worse.

**Part A,** natively and in Chromium:
- the ladder of the primes session's Lucas test (per bit 2 squares and 1 product; at each odd bit 2 small products, 2 halvings and 2 additions) is at least 4× faster than the same ladder on today's `mod_mul`, at 1,000 and 3,300 bits. Its own estimate for the bare products is 4.9 and 5.3×;
- such a ladder asks for no memory after its first step, counted at 3,300 bits;
- add, subtract, negate, double and halve cost at most a tenth of a product each, at 1,000 and 3,300 bits;
- one product in the form costs at most 1.1× what a product costs inside `mod_pow`;
- a single `mod_mul`, the preparation of a context, and `mod_pow` with exponents of 8 bits, 64 bits and full length are not slower than today at 128, 256, 700, 1,000, 3,300 and 33,000 bits;
- the check against mix-ups costs at most 2% of a product at 128 bits.

**Part B**
- the numerics session's tool reads the new form;
- division is not slower than today at any length from 64 to 33,000 bits, and not with short divisors either: 1, 31, 32, 63 and 64 bits below, 64 to 2,048 bits above (Graphing's most common case);
- the new function is not slower than `checked_div_rem_trunc` at any length, and its saved allocation shows at the short ones. Measured with a divisor of p bits and a dividend of 2p + 2, for p = 64, 128, 256, 512, 1,000 and 2,000: that is a rounded quotient in numerics. Speed is a wish of that session, not a target;
- no counted problem of the engines needs more than 0.5% more instructions.

**Both:** the core benchmark passes, the app's modules grow by at most 1 KB, all checks are green. The interface is reviewed by the Equation and Graphing sessions (the rule in `AGENTS.md`), and by primes for part A and numerics for part B. No switch point changes, so the tier sweeps are not run again.

## 7. Risks

- **The gain is mostly fixed by arithmetic,** not by tuning: today's product does the work of several. If 4× is missed, the small operations are the reason, and I come back with numbers.
- **The new division form may be slower** than today's, and heavy Integration problems would feel it most (15% of their work). Then the old one stays and the numerics session decides whether it proves that.
- **The mark is not a proof** that two moduli are equal.

## 8. Steps

1. The owner approves the plan. (Done.)
2. Part A: tests, code, checks, reviews, pull request.
3. Part B: the new form to numerics, tests, code, checks, reviews, pull request.
4. The version number and publishing, with the owner.
5. A measurement of what the browser still spends in modular products, and a recommendation: a square of its own, a reduction apart from the product for long moduli, digits of 30 bits.
