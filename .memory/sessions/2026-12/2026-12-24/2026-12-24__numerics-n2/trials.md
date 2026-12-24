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

With exponents spread over 200 bits, products below the window are skipped: 20 ns at 64 bits in `Fixed`. Both windows gave the same numbers for 8 precisions and 5 spreads. The radii are not in these times.

**Chosen for the draft:** to nearest, because a long sum rounds only once and the error is half as large; one window, in `Fixed` up to 512 bits.

## 4. Papers

- **Read for this:** Johansson, *Arb*, IEEE Trans. Computers 2017 (arXiv 1611.02831), on what a ball result must promise; Johansson, *Faster arbitrary-precision dot product and matrix multiplication*, 2019 (arXiv 1901.04289), on one window for a whole sum; van der Hoeven, *Ball arithmetic*, 2009 (hal-00432152), §3.2, on radii after rounding.
- **Not found on the allowed sites:** Nguyen and Stehlé, *An LLL algorithm with quadratic complexity*, SIAM J. Comput. 39(3), 2009. It says what L² needs from its rounded numbers.
