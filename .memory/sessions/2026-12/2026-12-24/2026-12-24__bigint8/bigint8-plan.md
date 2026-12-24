# BIGINT8 draft plan: numbers of 1 to 8 words without memory allocation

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

Status: **approved by the owner, 2026-12-24** ("Approve, start building"; part B: "Yes, under a condition"), after the outside review (`gemini-review-check.md`). Kind: `backend`, additive public interface of `rezanova-bigint`. Asked for by the numerics session (`bigint-request.md` in its dossier, items 1 and 2).

**Goal:** give the numerics crate, and through it Graphing's X2, integers of 64 to 512 bits that live without the heap, and one shared work meter.

**Who gains:** numerics and Graphing's X2. Not today's pages: the ceiling there is about 4% (`measurements.md` §3).

## 1. What the measurements say

- **Sums of products with exponents** run 17× faster at 1 word, 8× at 2, 5× at 3, 3.8× at 4, 2.3× at 6 and 1.9× at 8 than with today's `BigInt`. The limit asked for is 1.5×.
- **Long polynomials are another matter:** one big packed product beats the small type from blocks of about 32 to 128 coefficients upward. Numerics needs both. The small type serves its short blocks, short polynomials, single ball operations and later its elementary functions.

## 2. Design

- **`Fixed<const D: usize>`,** an unsigned magnitude of D digits of 32 bits, **on every build,** flat and opaque. A constant gives its size in 64-bit words, and each size from 1 to 8 words and each accumulator width has a name. Users never name a digit: shifts, offsets and lengths are in bits.
- **Accumulators** are wider values of the same type, read as signed in two's complement, with a guard word.
- **Operations of the first version:** zero, from and to `u64` and `BigInt`; add and subtract with the carry; compare; bit length; trailing zeros; shifts left and right, with "was any lost bit set?"; `mul_into`; `add_mul` and `sub_mul` of a·b·2ᵏ, k in bits at run time; sign and absolute value of an accumulator. Sizes are checked at compile time inside each function.
- **Kernel:** rows for 1 and 2 words, one level of Karatsuba above; the shift is part of the adding pass.
- **Left for later:** quotient, square root, a squaring of its own.
- **The shared meter:** `Meter` and `Stop` in `rezanova_bigint::cost`, with the shape numerics and primes already use. No cost figure changes.
- No `unsafe`, no `u128` in WebAssembly, loops by index so that the proof tool can read them.

## 3. Decisions

| # | Decision | Proposal |
|---|---|---|
| D1 | Build the type now? | Yes. The real polynomials are looked at before numerics fixes its block lengths |
| D2 | First version | Section 2 |
| D3 | `add_mul` for `BigInt` itself | No |
| D4 | Storage | 32-bit digits on every build (settled by the review) |
| D5 | The meter | First commit of this pull request |
| D6 | Karatsuba's two helper loops by index, for the proof tool | Yes, no speed cost |
| **D7** | **Take BIGINT5's add and subtract loops into this gate?** They make packed products of medium length up to 1.3× faster, which is numerics' other method. They must come before that session proves today's loops (before its N2 and N3), or the proofs are done twice | **Yes, as part B, under a condition:** no problem of the core benchmark may get more than 2% slower. If that cannot be reached, part B is left out |

## 4. Tasks

**Part A: the small type**
1. The meter, with tests that a refused charge takes nothing.
2. Tests first: every operation at every size from 1 to 8 words against `BigInt`, with random, all-ones, single-bit and zero operands; every shift from 0 to the width; carries and borrows through every digit; accumulators that change sign.
3. The type and its kernel. The switch to Karatsuba is measured in both browser builds.
4. The same cases against JavaScript's BigInt, plain and SIMD.
5. Deliberate mistakes, each of which must fail a test.
6. Karatsuba's two loops by index.

**Part B: the loops** (if D7 is yes)
7. One shared loop with 64-bit steps for add, subtract and their in-place forms, by index, used only from the length where it pays. Tests against a plain digit-by-digit reference.
8. The core benchmark on all 630 problems, and the packed products of `gemini-review-check.md` §6.

**Both**
9. Speed recorded in `benchmarks/bigint8/`. An operation of the small type below 1.5× is left out.
10. The numerics, Equation and Graphing sessions review the interface. Then the pull request, on the owner's word, with Integration's fraction fix in it.

## 5. It passes when

- sums of a·b·2ᵏ are at least 1.5× faster than `BigInt` at every size from 1 to 8 words, in both browser builds;
- every core benchmark answer is identical and no problem is more than 2% slower;
- the app's modules do not grow by more than 1 KB in part A;
- all checks are green.

If one is missed, I stop and bring the numbers.

## 6. Risks

- **The crate is published.** A public type cannot be taken back lightly. The type is marked as new and may change until numerics has used it in its N2.
- **Three functions are proved now** (`mul_basecase_into`, `mul_limb_add_in_place`, `mul_add2`, branch `claude/numerics-n0`). This gate does not change them.
- **Part B may not pay for small numbers again.** Then it is left out, and numerics proves today's loops.
