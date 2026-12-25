# N1: exact numbers m·2^e (`rezanova-numerics`)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24** (revised plan, after an outside review and a study of the literature). Plan: [numerics-roadmap.md](numerics-roadmap.md). Kind: `backend`. Evidence: `.memory/sessions/2026-12/2026-12-24/2026-12-24__numerics-n1/` (`gemini-review-check.md`, `literature/`).

## 1. What N1 delivers

One type, `Dyadic`: an exact number m·2^e that is never rounded. Graphing's X2 needs it for the ends of intervals, the exact sign of a polynomial at a point, and refinement.

Not in N1: rounding, balls (N2), decimal text, conversion to and from floating-point numbers. More operations, such as a midpoint, come if Graphing asks for them in its review.

**Owner's decisions:** always the shortest form; the work cost built into each operation; at most 2^28 bits; no outside library in our code, nor its design copied; bigint's small functions reworded by its session and proved here.

## 2. The number

- **One form:** m is odd, or the number is zero and stored as 0·2^0. So two numbers are equal exactly when their fields are.
- **Range:** |e| < 2^62, and m has at most `MAX_BITS` = 2^28 bits, on every build. The reason is memory in the browser. 2^32 would still be safe for the digit counts.
- `bits(x)` is the bit length of m. `top(x)` = e + bits(x).

## 3. The operations

Every charged operation has the same three steps: **(1)** the range is checked from sizes alone; **(2)** the cost is charged, once; **(3)** the work is done, and it cannot be refused any more. After a refusal in step 1 the meter is untouched.

The refusals are our own type `Refusal`: `Work` and `Memory` come from the meter, `Range` from step 1. A meter only sees costs, so `Range` is not one of its answers.

**Zero comes first,** in the range check, in the cost and in the work.

| Operation | Refused with `Range` when | Answer |
|---|---|---|
| `new(m, e)` | m ≠ 0, and: bits(m) > `MAX_BITS`, or e ≤ −2^62, or m is odd and e ≥ 2^62, or m is even and e + bits(m) − 1 ≥ 2^62 | m·2^e. Zero for m = 0 and every e |
| `from_ratio(n, d)` | bits(n) or bits(d) > `MAX_BITS` | `None` when d = 0 or n/d is not a dyadic number; otherwise n/d. The fraction need not be in lowest terms |
| `add`, `sub` | both nonzero, and: exponents differ and max(bits(hi) + gap, bits(lo)) + 1 > `MAX_BITS`; or exponents are equal and e + max(bits) ≥ 2^62 | a ± b |
| `midpoint` | as for `add`; or e_a or e_b is the lowest exponent, 1 − 2^62 | (a + b) / 2 |
| `mul` | both nonzero, and: bits(a) + bits(b) > `MAX_BITS`, or \|e_a + e_b\| ≥ 2^62 | a · b |
| `mul_int(a, k)` | a, k ≠ 0, and: bits(a) + 64 > `MAX_BITS`, or e + 63 ≥ 2^62 | a · k, for every k of 64 bits |
| `mul_pow2(a, k)` | a ≠ 0 and \|e + k\| ≥ 2^62 | a · 2^k |
| `compare(a, b)` | never | less, equal or greater |
| `to_ratio(a)` | e ≥ 0 and bits(a) + e > `MAX_BITS`; or e < 0 and 1 − e > `MAX_BITS` | (n, d) in lowest terms, d > 0 |

- `hi` is the operand with the larger exponent, and gap the difference of the exponents.
- The checks for sums are a little stricter than necessary, so that sizes decide alone: a sum of exactly the limit may be refused, and equal exponents within 2^28 of 2^62. The check for `mul_int` does not look at k's digits for the same reason.
- **Free:** `mantissa`, `exponent`, `signum`, `is_zero`, `floor_log2_abs` (⌊log₂|x|⌋, `None` for zero), `==` and `clone`. `==` and `clone` read all digits, so a loop that must be charged uses `compare` or charges the copy itself.
- Each charged operation has a twin, such as `add_cost`, that gives its cost or `Range` and does nothing else. The operation calls its twin, so there is one source.

**What keeps m odd:** odd · odd is odd; for different exponents odd · 2^gap ± odd is odd; for equal exponents the sum is even, and its trailing zeros are shifted out.

**Comparison** looks at the signs, then at `top`, and shifts only if both agree. The shift is then the difference of the two lengths.

## 4. The cost, version 0

W(b) = max(1, ⌈b / 64⌉). Provisional until gate N4 sets version 1 in Chrome.

| Operation | Work | Words |
|---|---|---|
| `new`, `mul_pow2` | 16 + W(bits) | W(bits) |
| `add`, `sub` with a zero | 16 + W(bits of the other) | the same W |
| `add`, `sub` | 16 + 2w, with w = W(max(top) − min(e) + 1) | 2w |
| `midpoint` | as `add` | as `add` |
| `mul` | 16 + P(W(a), W(b)) | W(a) + W(b) |
| `mul_int` | 16 + W(a) | W(a) + 1 |
| `compare` | 16; with a digit comparison 16 + w, with a shift too 16 + 2w, w = W(longer) | 0; w with a shift |
| `to_ratio` | 16 + w, w the words of both results | w |
| `from_ratio` | 16 + W(n) + W(d) + 2·P(W(n), W(d)) | 2·(W(n) + W(d)) |

**Products,** for words a ≥ b: P = a·b for b ≤ 56, otherwise the smaller of ⌊15·a·⌊√(256·b)⌋ / 32⌋ and ⌊33·(a + b)·bitlen(a + b) / 4⌋. The two parts are textbook bounds for Karatsuba-like and transform products (Brent and Zimmermann), fitted together by us. On our Chrome table (53 to 120,000 bits) the time per unit stays within 1.17 times; the first draft's a·b drifted by 10 times. Graphing measured the figure in Chrome at X2's sizes (2026-12-24): it holds up to 2^18 words, and above that time grows faster, by up to 1.62 times at 2^20 words (`review-request-graphing.md` in the N1 dossier). Published timings of large products jump too (Gaudry, Kruppa, Zimmermann 2007).

**For plain integers** (Graphing's review, 2026-12-24): `one_pass`, `sum`, `product` and `exact_division` in `cost.rs` are public. One of X2's two routes works on `BigInt`, and both must charge in the same unit and the same version. These functions answer for every size: above 2^28 bits the work of a product or a division is `u64::MAX`, which no budget covers.

**The words are a running total** of the memory asked for, not the memory in use at one time.

## 5. What is proved

**Theorems are tested before they are proved** (after IronSpec, OSDI 2024: a proof is only as strong as its statement).

1. **Reference functions:** one for each operation, a few lines: when it refuses, what it charges, what it answers. Every input and every part of the answer appears in it.
2. **Tests of the references,** proved in Lean: examples to accept and to reject, and wrong programs that must be rejected.
3. **Program = reference,** for every valid input and every meter that answers.
4. **Charged first:** the refusal is proved for arbitrary big-integer operations, panics included. Work done too early would break that proof.
5. **One form,** and the free readers. **The same** results, refusals and charges with 32-bit and with 64-bit digits.
6. **Bigint, step B1:** constants, copies, zero, odd, sign, bit length, trailing zeros, comparison, both shifts, from `BigInt` down to the digits; basic squaring on digits. **Proved on 2026-12-24** with 64-bit and with 32-bit digits, about bigint's code as it is on `main`.

**Assumptions about bigint** have a size limit, because "addition is exact for all inputs" and "the 64-bit bit length is exact for all inputs" contradict each other (proved: `literature/lean/Contradiction.lean`). A model that satisfies all assumptions together is part of the proofs. Still assumed after N1: `BigInt` addition and subtraction (N2), multiplication and division (their steps B2 to B5).

## 6. What is tested

- Golden files with answers and work counts from a separate Python program: 64-bit and 32-bit digits, WebAssembly plain and SIMD.
- Small numbers exhaustively against machine integers; sizes to 120,000 bits; zeros, signs, full cancellation, huge gaps; each range limit from both sides; budgets one unit too small.
- Planted mistakes, each of which must fail a test.

## 7. Done when

- §5 and §6 hold, and `node tools/proofs-check.mjs` passes in CI with its planted mistakes caught.
- Chrome, 53 to 120,000 bits: products at most 10% slower than `BigInt` from 1,000 bits; sums at most 25% slower with different exponents and at most 2.5 times with equal ones, against the same `BigInt` sum with its shift.
  - **Measured on 2026-12-24** (`speed-chrome.md` in the N1 dossier): products meet it, and sums from about 256 bits. **Short sums miss it:**
    - equal exponents (target 2.5): 4.3 to 4.5 times at 53 bits; at 128 bits 2.74 times in the plain build and 2.35 in the SIMD build;
    - different exponents (target 1.25): up to 1.34 times at 53 and 128 bits.
  - **Accepted for now by the owner on 2026-12-24; the target stays.** The main cause is bigint's right shift, which has no direct path for a number that fits in one machine word. That path comes with BIGINT9 part A and gave 1.8 times at 53 bits in a trial (`bigint-request-short-shifts.md`). **Then the speed is measured again.**
  - **Measured again on 2026-12-25 with BIGINT9 part A** (`e12b941d`): at 53 bits 2.0 to 2.5 times with equal exponents, so the target is met; at 128 bits 2.2 in the SIMD build and **2.49 to 2.51 in the plain build, at the limit**; with different exponents 1.04 to 1.21, met.
- The reworded bigint functions are on `main`; Graphing has reviewed the interface; N0 is merged. Then the owner's word on the pull request.
