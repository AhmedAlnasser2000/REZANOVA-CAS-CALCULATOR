# BIGINT11: Gemini's review, checked point by point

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

The owner brought the reply on 2026-12-25. It rests on search results and abstracts, as it says itself; no full text was opened. "Tested" means that a small program or our code shows it.

## Right, and taken into draft 3

| Its point | Check | In the plan |
|---|---|---|
| **The mark (length and lowest 64 bits) misses real mix-ups** | **Tested:** 2^128 + 1 and 2^128 + 2^64 + 1 have the same mark. Numbers of the form k·2^m + 1, usual in prime proofs, share it | The mark is now 128 bits calculated from the whole modulus, once per context (below) |
| **`(quotient, bool)` loses the side for a quotient of 0** | Right for 1/3 and −1/3. Numerics knows the signs and is not affected; others may be | How the exact value compares with the quotient, as an `Ordering`; numerics agreed and prefers it |
| The 4× target is easy to reach, and a slow addition could hide behind it | Right; Fable said the same about the baseline | A limit for the small operations of their own; no memory in a chain is a pass condition again |
| Mix-ups with equal length and low bits, a dividend shorter than the divisor, exact division of a negative number | Were not named | Added to the tests |
| The working memory: may it be shared between moduli, and may it hold anything? | Was not said | Yes to both, and tested |
| 2^e: start with the largest power below the modulus | Right by arithmetic: about 10 of 1,000 squares saved, for little code | Taken |
| A square of its own costs 1.5 instead of 2 units; fast products with a separate reduction help from about 1,000 bits | The first follows from counting; the second is the known method (*Modern Computer Arithmetic*, §2.4.2). Its factors for long numbers (5 to 15×) are its own estimate | Not in this gate (owner: the simple version first). First candidates for the measurement in step 5 |

## Right, but already so

- Moduli of 1 or less, and even ones, must be refused: `MontgomeryCtx::new` does (tested).
- An entry that reuses its buffer: `enter_into` is in the plan.
- `invert` must be charged by the length of the modulus only: every cost figure is.
- `mul_small` with negative numbers: `i64` is in the plan.
- Tests with all-ones moduli and m − 1, with a common factor, and with Knuth's rare step: in the plan, and the last one in the crate since BIGINT2.
- The error of `invert` is the gcd, and the modulus for 0: agreed.

## Wrong, or not for us

| Its point | Why not |
|---|---|
| **An `Rc` to the modulus in every residue** | **Tested:** a context may be used from several threads today, and an `Rc` would take that away: programs that use 0.1.0 or 0.1.1 would no longer compile. Its alternative `Arc` does not exist on small processors for which the crate compiles today (tested with `thumbv6m-none-eabi`) |
| **The remainder's sign "makes every rounding mode unambiguous"** | **Tested:** 1/(−3) leaves +1 although the exact value is below 0. The comparison of the exact value with the quotient is right for all four pairs of signs |
| `from_i64` and `from_u64`, because a `BigInt` asks for memory | It does not: a number that fits an `i64` is stored in place |
| Addition within 1.15× of adding raw digits | Not reachable: a modular addition also compares and often subtracts. The limit in the plan is a share of a product instead |
| Windows into a slice are a hazard for the proof tool | The numerics session tried exactly that shape with its tool, without a gap |
| `batch_invert` now | The primes session called it optional: it can build it from product and `invert` |
| `sub_rev_assign`, `add_u64`, `sub_u64` | Nobody asked for them; a kept residue of 2 and `neg_assign` with `add_assign` do the same. Can be added later |
| V-only Lucas ladder after Hamburg | The primes session has read the paper and keeps its ladder |

## For the later gate on speed

30-bit digits (14% more products than 32-bit ones, against 31% for 28-bit): with them two products per step still fit in 64 bits. That is its explanation why our own test with plain products showed nothing: a plain product has one product per step and no such problem. It is plausible and consistent with the "clientside" text; only a measurement decides. Also for then: one carry less when the top bit of the modulus is 0, and the "Logjumps" reduction.

## The mark

- 128 bits, calculated once in `MontgomeryCtx::new` from the 64-bit words of the modulus and its length, so it is the same with both digit sizes. Each word is mixed in by a step that can be undone. So two moduli of the same length that differ in one word always have different marks; for all others an equal mark is as unlikely as 1 in 2^128.
- A residue carries it. Each operation compares 16 bytes per operand.
- It is not a proof, and not a protection against someone who builds two moduli on purpose; the documentation says so.
