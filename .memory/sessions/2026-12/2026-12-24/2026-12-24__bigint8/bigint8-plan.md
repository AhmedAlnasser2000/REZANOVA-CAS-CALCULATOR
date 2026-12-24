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

Status: **draft. It waits for an outside review (Gemini, on the owner's request) and then for the owner's approval.** Kind: `backend`, additive public interface of `rezanova-bigint`. Asked for by the numerics session (`bigint-request.md` in its dossier, items 1 and 2).

**Goal:** give the numerics crate, and through it Graphing's X2, integers of 64 to 512 bits that live without the heap, and one shared work meter.

**Who gains:** numerics and Graphing's X2. Not today's pages: the ceiling there is about 4% (`measurements.md` §3).

## 1. What the measurements say

- **The gain is real, and smallest at the top:** sums of products with exponents run 9.5× faster at 1 word, 5× at 2, 2.8× at 4 and 1.6× at 8. The numerics session asked us to stop below 1.5×, so 8 words are close to the limit. (Without exponents the figures are 21× to 2×.)
- **But a better way exists for long, even polynomials:** one big product beats even the new type from blocks of about 32 to 128 coefficients upward (`measurements.md` §2), and `BigInt` can do it today. For numerics' largest case, degree 870, it is 5 to 23 times faster if the coefficients can stay in one block.
- **So the new type matters** for uneven polynomials that must be cut into short blocks, for single ball operations, and for low degrees. The numerics session counted it on a polynomial of the same kind as Graphing's (`measurements.md` §2a): 55 to 86% of the products lie in blocks of 64 or more, the rest in short ones. So its N3 needs **both** methods, and the new type still saves 18.7 → 3.7 ms (128 bits) and 73 → 45 ms (512 bits) for a pass, as an estimate. Graphing's own 18 polynomials exist only on the owner's computer and should confirm this.

## 2. Design (draft)

- **A public type for unsigned magnitudes:** `Fixed<const W: usize>`, W logical 64-bit words for W from 1 to 17, opaque. Sign and exponent stay with the caller.
- **In memory: open.** The type must be generic, fast, and readable by the proof tool. Stable Rust has no `[u32; 2 * W]` for a generic W, and each way around it has a price:
  - `[[Limb; PER_WORD]; W]` read by two indexes: the tool accepts it, but it is 1.4 to 1.5 times slower from 4 words (`measurements.md` §2c);
  - the same read with `as_flattened`: fast, but the tool has no model of that function;
  - generic in the number of **digits**, `Fixed<const D: usize>`, with one name per size in words (`Fixed4 = Fixed<{ digits(4) }>`): fast and accepted, but the number of digits differs between builds, which a user who is generic in the size must not depend on;
  - one type per size from a macro: fast and accepted, more code to prove.

  The session leans to the third way, and the numerics session has confirmed that its crate and its proof tool can live with it. It needs a name for each size and each accumulator width, a public constant with the size in 64-bit words, and every shift and length in bits, so that no digit is ever named. It is asked in the outside review.
- **Operations,** none of which allocates:
  - add and subtract with the carry returned; compare; bit length; trailing zeros;
  - shifts, with "was any lost bit set?";
  - `mul`: W × M words into W + M, checked at compile time;
  - `add_mul` and `sub_mul`: a product a·b·2ᵏ added to or taken from a wider accumulator, with k in bits, known at run time. The function used most. A shift for each term costs no more than whole-word offsets (`measurements.md` §2b);
  - quotient with remainder, and integer square root, up to 16 words by 8;
  - to and from `BigInt`.
- **Same results on every build.** No public digit slices, no `u128` in WebAssembly, no `unsafe`.
- **First step, the shared meter:** `Meter` and `Stop` in `rezanova_bigint::cost`, with the shape numerics and primes already use. No cost figure changes.

## 3. Open decisions (the owner's)

| # | Decision | The session's proposal |
|---|---|---|
| D1 | Build the type now, or first measure how Graphing's real polynomials fall into blocks? | **Build it.** (First: "measure first".) The numerics session's count shows that both methods are needed. The real files should still confirm it before its N3 |
| D2 | Which operations in the first version? | Everything that sums need: add, subtract, compare, shifts, `mul`, `add_mul`, `sub_mul`, conversions. Division and square root follow when numerics reaches them |
| D3 | Also give `BigInt` an in-place `add_mul`? It gives 5.5× at 1 word but nothing at 8 | **No.** `Fixed` is better at every size here. In-place addition of large numbers stays in BIGINT9 |
| D4 | Must this code be machine-checked, as numerics requires of its own? | Partly answered: the owner chose Lean with Aeneas, and a date for the proof of each part of bigint that numerics uses (`docs/architecture/numerics/numerics-roadmap.md` §5). So `Fixed` is written in the form that tool accepts: loops by index, no `iter_mut().enumerate()` |
| D5 | Do the meter first, in this same pull request? | **Yes.** It is small, and both waiting sessions then stop keeping their own |
| D6 | Write two of Karatsuba's helper loops by index, five lines with the same results, so the proof tool can read them? Asked by the numerics session, needed before its N3 closes (`bigint-request-karatsuba.md` in its N0 dossier) | **Yes, in this pull request.** Measured: 0.99 to 1.04× of today's speed, so it costs nothing |

## 4. Tasks, once approved

1. **The meter,** with tests that a refused charge takes nothing.
2. **The type,** tests first: every operation at every size from 1 to 8 (accumulators to 17) against `BigInt`, with random, all-ones, single-bit and zero operands, on both digit sizes; carries and borrows through every digit; the compile-time size checks.
3. **WebAssembly:** the same cases against JavaScript's BigInt, plain and SIMD.
4. **Deliberate mistakes,** each of which must fail a test.
5. **Speed,** measured in Chromium and recorded. Each operation must be at least 1.5× faster than `BigInt` at 1 to 8 words, or it is left out.
6. **Size:** the app's modules must not grow, because they do not use the type.
7. **Review** of the interface by the numerics, Equation and Graphing sessions, then the pull request on the owner's word. Integration's fraction fix is in the same pull request (owner, 2026-12-24).

## 5. Risks

- **The count of block lengths rests on made-up polynomials.** The real ones may differ.
- **Generic sizes multiply code** in a module that uses many of them. Measured in task 6 and in numerics.
- **At 8 words the gain is only 1.6×.** If the finished code does not reach 1.5× there, the type stops at 6 words or the kernel changes first.
- **Three functions are proved now** (`mul_basecase_into`, `mul_limb_add_in_place`, `mul_add2`; branch `claude/numerics-n0`). Changing one breaks its proof, so the numerics session is told first. This gate does not need to change them.
- **The crate is published.** A public type cannot be taken back lightly, so its first version stays small (D2).
