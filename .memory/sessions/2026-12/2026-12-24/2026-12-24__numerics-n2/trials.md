# NUMERICS N2: trials before the draft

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

2026-12-24. All programs are throwaways outside the repository; the two Python ones are kept here as text.

## 1. The rules against exact fractions (`balls.py.txt`)

207,316 checks, all right: +, −, ×, ÷ at the ends of both balls and inside them, sign, comparison, long sums of 1 to 30 products with cancellation, log₂ bounds; precisions 2 to 128 bits, exponents up to 1,400 apart.

**Five planted mistakes, all caught:** radii rounded down; half the rounding error; r·s forgotten in products; the divisor's size used without its radius; cut products not counted.

**How much wider than necessary the radius gets** (against the same formula without radius rounding):

| | Largest excess |
|---|---|
| +, − | 4·10⁻⁹ |
| × | 9·10⁻⁹ |
| long sums, up to 30 products | 1.4·10⁻⁷ |
| ÷ | 1.2·10⁻⁷ at 24 bits, 9·10⁻⁹ from 53 bits; 26% at 2 bits and 6% at 5 bits |

## 2. Single claims, tried for all small cases (`gap.py.txt`, `more.py.txt`)

- **Far-apart numbers:** the shortcut of the draft's §2 gives the same rounding in all 138,240 cases: every odd a below 64, precisions 2 to 5, three directions, both signs.
- **Quotients:** the rule with the remainder gives the same rounding in all 748,845 cases: a and b below 130, precisions 2 to 6, three directions.
- **Bounds of log₂:** right in all 40,584 cases: every starting value of q + 6 bits up to q = 5, every third one up to q = 8, and exact values between two starting values.

## 3. Speed in Chrome

Chromium 159, medians of 25 rounds, 100 numbers or 100 products of random p-bit numbers, the release settings and allocator of the app. SIMD build; the plain build gives the same picture. Nanoseconds.

**One rounding of a 2p-bit number:**

| p | toward zero | to nearest |
|---|---|---|
| 64 | 96 | 117 |
| 128 | 102 | 135 |
| 256 | 145 | 195 |
| 512 | 129 | 199 |
| 1,024 | 211 | 328 |

**One product in a long sum, all exponents equal:**

| p | bare `BigInt` products and sums, no exponents | rounded after every step | window in `BigInt` | window in bigint's `Fixed` |
|---|---|---|---|---|
| 64 | 104 | 375 | 164 | **47** |
| 128 | 125 | 391 | 187 | **65** |
| 256 | 230 | 695 | 340 | **145** |
| 512 | 406 | 844 | 547 | **422** |
| 1,024 | 1,375 | 1,937 | **1,437** | not offered |

**Again on 2026-12-25 with bigint 0.1.1 (BIGINT9),** SIMD, to see whether `Fixed` is still needed. It is:

| p | bare | bare, `+=` | window in `BigInt` | the same, `+=` | window in `Fixed` |
|---|---|---|---|---|---|
| 64 | 102 | 86 | 172 | 148 | **47** |
| 128 | 113 | 94 | 199 | 180 | **57** |
| 256 | 188 | 152 | 281 | 242 | **125** |
| 512 | 414 | 352 | 523 | 484 | **398** |
| 1,024 | 1,281 | 1,219 | 1,406 | **1,312** | not offered |

**The proof tool reads everything a window needs from `Fixed`** (`from_bigint`, `set_mul` with its Karatsuba step, `shr`, `add_shl`, `sub_shl`, `to_bigint_signed`) without a gap.

With exponents spread over 200 bits, products below the window are skipped: 20 ns at 64 bits in `Fixed`. Both windows gave the same numbers for 8 precisions and 5 spreads. The radii are not in these times.

**Chosen for the draft:** to nearest, because a long sum rounds only once and the error is half as large; one window, in `Fixed` up to 512 bits.

## 4. Papers

- **Read for this:** Johansson, *Arb*, IEEE Trans. Computers 2017 (arXiv 1611.02831), on what a ball result must promise; Johansson, *Faster arbitrary-precision dot product and matrix multiplication*, 2019 (arXiv 1901.04289), on one window for a whole sum; van der Hoeven, *Ball arithmetic*, 2009 (hal-00432152), §3.2, on radii after rounding.
- **Brought by the owner on 2026-12-24:** Nguyen and Stehlé, *An LLL algorithm with quadratic complexity*, SIAM J. Comput. 39(3), 2009, pp. 874–903. Next section.

## 5. What L² needs from `Rounded` (Nguyen and Stehlé 2009; `l2.py.txt`)

| The paper | Our draft |
|---|---|
| p. 877: numbers of ℓ + 1 bits; +, −, ×, ÷ give a closest number, so the error is at most 2^(−ℓ−1) of the exact result. Any tie rule is allowed | **Met by rounding to nearest** with p = ℓ + 1 bits. Cutting off would double the error and leave the paper's model |
| p. 889: a sum of n terms, added step by step, is off by at most n·u ÷ (1 − n·u) times the sum of the terms' sizes, u = 2^(−ℓ−1) (after Higham 1993) | **Met by the long sum for n ≥ 2:** its error is at most (2 + u)·u times that sum. By the bounds of the draft's §5: the cut parts are at most u times the largest term, and the last rounding at most u times the sum. In 58,504 trials the largest was 1.34·u, and none broke the paper's bound. So the proof of its Theorem 3 also holds with our sum |
| p. 885, steps 6 and 7: **every partial sum** sⱼ is needed, not only the last one | **Missing in the draft.** One window can give them all; to be settled with Integration |
| p. 885 f.: a closest integer to a rounded number; any tie | Met |
| p. 895, Theorem 6: the precision follows from the number of rows alone | See below |

**The precision for a proved result** (Theorem 3's condition; Theorem 6 asks for about 10 bits more), with δ = 0.99 and η = 0.51: 105 bits for 50 rows, 139 for 70, 190 for 100, 357 for 200, 440 for 250. **So all sizes Integration plans, up to 250 rows, stay below 512 bits,** where the fast window works. With δ = 0.75 and η = 0.55 it is 513 bits for 200 rows.

**A flaw in the draft, found by the test:** a long sum of a single product is cut first and rounded afterwards, so in 3 cases it missed the correctly rounded product by up to 10% of the allowed error. The draft now sends a single product through ×.
