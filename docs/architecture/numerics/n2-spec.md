# N2: rounding, radii and balls (`rezanova-numerics`)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24** with N2's plan, after an outside review (`gemini-review-check.md` in the N2 dossier). Graphing and Integration reviewed it the same day: fine, with two additions from Graphing (`reviews.md`). Plan: [numerics-roadmap.md](numerics-roadmap.md). Kind: `backend`. Evidence: `.memory/sessions/2026-12/2026-12-24/2026-12-24__numerics-n2/` (`trials.md`).

## 1. What N2 delivers

- **`Ball`:** a middle and a radius. The exact value always lies inside.
- **`Rounded`:** a rounded number without an error bound, a type of its own. Integration's L² step uses it.
- **Long sums of products,** rounded once, for Graphing's X2 and Integration's lattice stages.
- **Bounds of log₂|x|** to q bits, for Graphing's hull.

**Owner's decisions (2026-12-24):** `Rounded` is offered as a separate type; dividing by a ball that contains 0 is an error; square roots move to N6; the middle of a ball always has the shortest form; two pull requests, first the single operations (§2 to §4 without log₂, and §6 without sums), then long sums and log₂.

**Not in N2:** square roots, elementary functions, a "no information" ball (nothing in N2 would produce one), polynomials (N3), a path without memory allocation for single operations (N3), decimal text.

## 2. Rounding

`rnd(x, p)` is the multiple of 2^(top(x) − p) nearest to x. In a tie the even multiple is taken. `up` and `down` round the size of x up or down instead. A number of at most p bits stays as it is. p runs from 2 to `MAX_PRECISION` = 2^27. top(x) is defined by 2^(top(x) − 1) ≤ |x| < 2^top(x).

- **The error is known from sizes:** err(x, p) = 0 if x has at most p bits, otherwise 2^(top(x) − p − 1).
- **Every single operation is the exact result rounded once,** quotients included.
- **Far-apart numbers.** Let a be odd·2^e and K = min(e, top(a) − p − 2). If top(b) ≤ K, then a + b rounds like a ± 2^(K − 1) with b's sign, in all three directions. So a gap of 10^12 bits costs nothing.
- **Quotients:** the numerator is shifted until the quotient has at least p + 2 bits. A remainder that is not 0 sets one more bit below them; then `rnd` decides rightly.

## 3. The radius

`Radius` is 0, or k·2^f with 2^29 ≤ k < 2^30 and |f| < 2^62. `up30(x)` is the smallest radius not below x, `dn30(x)` the largest one not above it. Every radius below is written with `up30` and `dn30` of exact values, so each has exactly one right answer.

## 4. Balls

x = (a, r) and y = (b, s) are middle and radius. e is the exact result of the middles; the new middle is always rnd(e, p).

| Operation | New radius |
|---|---|
| x ± y | up30( up30(r + s) + err ) |
| x · y | up30( up30( up30(A·s) + up30(up30(B + s)·r) ) + err ), with A = up30(\|a\|), B = up30(\|b\|) |
| x ÷ y | **error `ZeroDivisor` if \|b\| ≤ s.** Otherwise up30( up30( up30(r + up30(Q·s)) ÷ dn30(\|b\| − s) ) + err ), with Q = up30(up30(\|a\|) ÷ dn30(\|b\|)) |
| n ÷ d for integers | err; the error `ZeroDivisor` for d = 0 |
| rounding x to p bits | up30(r + err) |
| −x, x·2^k | the same radius, scaled |

Exact balls (radius 0) stay exact whenever the result fits in p bits.

- **Sign:** + or − if |a| > r, 0 if a = r = 0, otherwise undecided.
- **Comparison:** decided if |b − a| > up30(r + s), or if both are the same exact number; otherwise undecided.
- **log₂:** `log2_low(x, q)` and `log2_high(x, q)` are multiples of 2^−(q+1), below log₂(|a| − r) and above log₂(|a| + r) by at most 2^−q. They come from q + 1 squarings of a number of q + 6 bits, rounded down or up. The lower one is `None` if the ball contains 0. **The upper one is `None` only for the exact 0** (Graphing). q runs from 1 to 1,024; Graphing needs up to about 71.

- **More functions:** a ball from two end points (lo ≤ hi); "contains this number"; −x; the size of a ball from below and above in 30 bits.
- **On request of a user:** x² as an operation of its own (with N3's Graeffe steps), overlap, "contains this ball".

## 5. Long sums of products

`sum_of_products` gives a ball for start + Σ xᵢ·yᵢ. The start counts as one more product, with 1, unless it is exactly 0. n is the number of all products; the exponents may lie 10^12 apart.

**The lists are read in place** (Graphing): each one is an array, a start index and a step, which may be negative (`Strided`). Both may come from the same array. An index outside its array is refused with `Range` before anything is charged.

**n = 0** gives the exact 0. **n = 1** is one operation, rounded once: the start rounded to p, or x·y by §4 or §6. The rules below are for n ≥ 2.

1. **The window.** E is the largest top(aᵢ) + top(bᵢ) over products that are not 0, and g the bit length of n. The window ends at L = E − p − g − 2.
2. **The middles.** Each exact product is cut toward zero to a multiple of 2^L and added, without rounding. A product with top(aᵢ) + top(bᵢ) ≤ L is not multiplied at all. c counts the products that lost something. The sum S has fewer than p + 2g + 3 bits.
3. **The radii.** F is the largest of top(aᵢ) + top(sᵢ), top(bᵢ) + top(rᵢ) and top(rᵢ) + top(sᵢ) over parts that are not 0; so 2^F bounds every part. Each part up30(|aᵢ|)·sᵢ, up30(|bᵢ|)·rᵢ and rᵢ·sᵢ is rounded up to a multiple of one unit, 2^(F − 35). A part that is not 0 counts at least one unit, however small it is. The sum of the units fits in 64 bits for up to 2^26 products; longer sums are refused with `Range`.
4. **The end.** The new middle is rnd(S, p), the new radius up30( up30( up30(radii) + up30(c·2^L) ) + err ).

**What is promised for the middle:** it differs from the exact sum by at most 2^(E − p − 2) + err. After strong cancellation that is much against the sum itself, and the radius says so.

**The memory of the window is our choice, not part of the answer:** bigint's `Fixed` when p and every aᵢ and bᵢ have at most 512 bits, `BigInt` above. Both give the same number. Measured again on 2026-12-25 with bigint 0.1.1: `Fixed` takes 47 ns for one product of 64 bits and 57 of 128, the window in `BigInt` 148 and 180, the bare `BigInt` product with its sum 102 and 113 (`trials.md` §4).

## 6. Rounded numbers

`Rounded` holds one exact number and hides where it came from. It never turns into a ball by itself; the user asks for its exact value.

- +, −, ×, ÷ with p: the exact result rounded once. ÷ by 0: `ZeroDivisor`.
- `sum_of_products`: §5 without radii. **It is not the exact sum rounded once;** the bound of §5 holds. For two or more products the error is at most (2 + 2^−p)·2^−p times the sum of the products' sizes, which is within what the proof of L² allows (Nguyen and Stehlé 2009, p. 889; `trials.md` §5).
- `partial_sums_of_products`: every partial sum of such a sum in one pass, for L²'s Lovász tests (Integration): first the start alone, then one more after each product, so the last one is `sum_of_products`. Each is within the bound of §5, with E and n taken over the whole list.
- To the nearest integer (ties to even), from an integer, comparison, ⌊log₂|x|⌋.

## 7. The cost

As in N1: range from sizes, one charge, then the work. `ZeroDivisor` is known before the charge. Version 0 until N4.

**Range:** exponents are checked first, as in N1's product; so no sum of two of them leaves 64 bits. Near the lowest exponent the rounding function takes a far-away part as a flag and never builds a number for it.

| Operation | Work | Words |
|---|---|---|
| `Rounded` + and − | 16 + 3·W(span) | 3·W(span) |
| × | 16 + P(W(a), W(b)) + W(a + b) | W(a) + W(b) + W(a + b) |
| ÷, and a fraction of integers | 16 + W(n) + W(d) + 2·P(W(n), W(d)) + W(p + 3), n = max(bits(a), bits(d) + p + 2) | 2·(W(n) + W(d)) + W(p + 3) |
| rounding a number | 16 + W | W |
| nearest integer | 16 + 2·W(result, or the number itself) | the same without 16 |
| the same with balls | 16 more | the same |
| "contains", comparison and size of a ball | that of a sum at 30 bits | the same |
| a ball from two ends | two sums (p and 30 bits), 16 less | both |
| −x, x·2^k | as in N1; x·2^k also refuses when the exponent of the radius leaves ±2^62 or its top reaches 2^62 | |

W and P are N1's words and products. `span` is the length of the aligned sum and one bit; for far-apart numbers max(bits(a), p + 2) + 2; with a zero the length of the other number.

**`Range`** for a rounded operation: a precision outside 2 to 2^27; an intermediate number of more than 2^28 bits; or the top or the exponent of any part, radii included, less than 2^30 away from ±2^62.

**A long sum** has one charge. Its price has a part for reading the n sizes; a refused sum has read them, and nothing more. With w = W(p + 2g + 3), for n ≥ 2:

| Long sum | Work | Words |
|---|---|---|
| `Rounded` | 16 + w + for each product 16 + P(W(a), W(b)) + W(a) + W(b) + w | w + for each product W(a) + W(b) + w |
| the same with balls | 16 more for each product | the same |
| all partial sums | 16 + w more for each of them | w more for each of them |

A product that is 0 or below the window costs the same. For n = 1 the price is that of the one operation (the start alone is rounded, a pair is multiplied), for n = 0 it is 16.

**log₂,** with s = W(span at q + 6 bits), w = W(q + 6) and v = W(q + 65): work 32 + 3·s + (q + 1)·(16 + P(w, w) + 3·w + v), words 3·s + (q + 1)·(4·w + 2·v). `Range` for q outside 1 to 1,024, or when the sum of |a| and r is refused at q + 6 bits.

**`Range`** for a long sum: a precision outside 2 to 2^27; more than 2^26 products; an index outside its array; a product of more than 2^28 bits; or E or F less than 2^30 away from ±2^62. Smaller products and radii may lie as low as they like. The sum of two tops, or of two exponents, may need more than 64 bits here: it then stays at the largest or smallest number (found by the proofs on 2026-12-25, `verification-summary.md`).

## 8. What is proved

- For every operation: the program equals its reference, for every valid input and every meter; a refusal comes before the work.
- **Inside:** for all real numbers u in x and v in y, u ∘ v lies in the result; the same for long sums, log₂ and the end points.
- **Decided whenever possible:** sign and comparison answer "undecided" only in the cases of §4, and an operation is refused only for a stated reason.
- **Accurate:** log₂ to 2^−q; `Rounded`'s single operations to half a unit, its long sums to the bound of §5.
- **Not too wide:** the radius is at most (1 + 2^−20) times the bound without radius rounding, for every p and for up to 1,000 products.
- The same answers with 64-bit and 32-bit digits. Both kinds of window are proved equal to one abstract sum, not to each other.
- **Bigint, step B2:** add, subtract and basic division on digits, and `BigInt`'s own operators. Proved so far: everything but the division, which waits for bigint's new form (BIGINT11 part B).

## 9. What is tested

- The references tried first in Python against exact fractions (`trials.md`): done for this draft.
- Golden files from Python on four builds; endpoints of balls; ties; full cancellation; gaps of 10^12; exponents near ±2^62; every limit from both sides; |a| = r; bigint's functions at the lengths where digits or methods change.
- Planted mistakes: a radius rounded down, half the rounding error, a missing r·s, the divisor's size without its radius, the divisor's size rounded up, cut products not counted. **The divisor rounded up escaped 100,000 random checks;** `divup.py.txt` finds the cases that show it, and they go into the golden files.

## 10. Speed

**Targets** (approved with N2's plan; Chrome, SIMD build, error bounds included):
- one product in a long sum: at 64 and 128 bits at most the time of a bare `BigInt` product with its addition, at 256 and 512 bits at most 1.5 times (part 2);
- one product of two balls from 1,000 bits: at most 1.5 times the bare product. Below that the time is only reported.

**Measured on 2026-12-25** (`speed-chrome.md` in the N2 dossier): 1.03 to 1.08 from 8,000 bits, 1.23 at 2,000, 1.30 at 1,500 and **1.40 to 1.47 at 1,000 bits: the target is met.** Below: 2.0 at 512 bits, 4.3 at 64. Part 1's pull request (#176) still missed it at 1,000 bits with 1.55 to 1.61; since then the top 30 bits of a number are read with bigint's `top_bits` (BIGINT9 part B, #175).

**Long sums, the same day:** balls 0.80 at 64 bits, 0.78 at 128, 0.91 at 256 and 1.05 at 512; rounded numbers 0.43, 0.50, 0.74 and 0.91. **Every target is met.**

**Long sums, first measured on 2026-12-25:** one product with balls takes 0.72 to 0.82 times the bare product and sum at 64 and 128 bits, 0.83 at 256 and 1.00 at 512; with rounded numbers 0.43 to 0.53, 0.64 and 0.91. All targets are met; the final measurement comes before part 2's pull request.
