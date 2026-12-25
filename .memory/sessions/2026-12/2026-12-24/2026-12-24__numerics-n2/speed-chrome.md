# Speed of balls and rounded numbers in Chrome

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

2026-12-25, Chromium 159, the session's container (4 cores, nothing else running), the release settings and allocator of the app, bigint of `main` at `e12b941d`. Each ratio is the median of paired rounds (bare `BigInt`, ours, bare `BigInt`), 20 to 41 rounds whose two bare times agree. The middle half of the rounds spans 0.1 to 0.3 at 1,000 bits and more, up to 2 below. Error bounds and the meter are included.

## One product of two balls, against the bare `BigInt` product

| Bits | Target | SIMD | Plain | |
|---|---|---|---|---|
| 32,000 | at most 1.5 | 1.04 | | met |
| 8,000 | at most 1.5 | 1.07 | 1.11 | met |
| 2,000 | at most 1.5 | 1.30 | 1.28 | met |
| 1,500 | at most 1.5 | 1.49 | 1.41 | met |
| 1,200 | at most 1.5 | 1.50 | 1.56 | at the limit |
| **1,000** | at most 1.5 | 1.56, 1.58, 1.59, 1.59 | 1.55, 1.56, 1.61 | **missed by 3 to 7%** |
| 512 | no target | 2.60 | | |
| 256 | no target | 3.80 | | |
| 128 | no target | 5.60 | | |
| 64 | no target | 6.87 | | |

**The remedy is tried:** reading a number's top bits with bigint's new `top_bits` (BIGINT9 part B, #175) instead of three shifts and copies. In a private copy with that branch, SIMD, all tests of the crate passing:

| Bits | Now | With `top_bits` |
|---|---|---|
| 1,000 | 1.56 to 1.59 | **1.46, 1.47** |
| 512 | 2.60 | 2.07 |
| 256 | 3.80 | 2.97 |
| 128 | 5.60 | 4.00 |
| 64 | 6.87 | 4.75 |

## Others (SIMD, no target)

| | Bits | Ratio |
|---|---|---|
| Rounded product | 64 / 256 / 1,000 | 4.09 / 2.76 / 1.38 |
| Quotient of two balls | 64 / 1,000 / 8,000 | 6.50 / 1.66 / 1.06 |
| Sum of two balls | 1,000 | 3.19 |

Short single products stay several times as slow as bare ones. The long sums of part 2 are made for them: there one rounding serves the whole sum.

## Again with `top_bits`, 2026-12-25: the target is met

`size` reads the top bits with bigint's `top_bits` (`main` at `a2a8d1b8`, our branch `claude/numerics-n2-division`). Same machine, same method. One product of two balls against the bare product:

| Bits | Target | SIMD | Plain | |
|---|---|---|---|---|
| 32,000 | at most 1.5 | 1.03 | | met |
| 8,000 | at most 1.5 | 1.07 | 1.08 | met |
| 2,000 | at most 1.5 | 1.23 | 1.23 | met |
| 1,500 | at most 1.5 | 1.30 | 1.30 | met |
| 1,200 | at most 1.5 | 1.37, 1.45 | 1.36 | met |
| **1,000** | at most 1.5 | 1.40, 1.42, 1.45, 1.45, 1.46, 1.47 | 1.45 (seven times), 1.46, and once 2.00 | **met** |
| 512 | no target | 1.98 | | |
| 256 | no target | 3.04 | | |
| 128 | no target | 3.90 | | |
| 64 | no target | 4.32 | | |

- **The single 2.00** was the first cell of its run, with rounds between 1.33 and 2.00 and a bare time of 781 ns instead of about 950. Six repetitions, each first in a fresh browser, gave 1.45 every time. A disturbance during the calibration is likely, not proved.
- An earlier form of the same change gave 1.48 twice while the machine was less quiet.
- **Others (SIMD):** quotient of two balls 4.13 at 64 bits, 1.38 at 1,000, 1.06 at 8,000 (before: 6.50, 1.66, 1.06). Rounded product 1.38 at 1,000. Sum of two balls 2.74 at 1,000 (before: 3.19).

## Long sums (part 2), first measurements of 2026-12-25

One product in a sum of 64 products with equal exponents, against the bare `BigInt` product and its addition; SIMD, error bounds and meter included. Several runs while the code took its final form, partly with other work on the machine; the final numbers come before the second pull request.

| Bits | Target | Balls | Rounded numbers | All partial sums (no target) |
|---|---|---|---|---|
| 64 | at most 1.0 | 0.94 to 1.04 | 0.62 to 0.71 | 2.1 to 2.2 |
| 128 | at most 1.0 | 0.97 to 1.11 | 0.67 to 0.83 | 1.9 to 2.0 |
| 256 | at most 1.5 | 0.99 to 1.07 | 0.80 to 0.86 | 1.7 |
| 512 | at most 1.5 | 1.02 to 1.23 | 0.91 to 1.08 | 1.8 |
| 1,000 | no target | 1.19 | 1.15 | |

**Balls at 64 and 128 bits lie on the limit.** Half of the factors are negative, and each of those is negated first, because `Fixed::from_bigint` refuses it. With a function that reads the size of any number (`from_abs`, tried in a private copy) balls take 0.76 at 64 bits, 0.73 and 0.74 at 128, 0.81 and 0.84 at 256, 1.04 and 1.12 at 512. Requested from the bigint session on 2026-12-25.

**With `Fixed::from_abs` (#177, on `main` since 2026-12-25)** in our code: balls 0.79 and 0.82 at 64 bits, 0.72 and 0.76 at 128, 0.83 at 256, 1.00 at 512; rounded numbers 0.43 and 0.47, 0.52 and 0.53, 0.64, 0.91. **Every target is met.** The machine was busy during this run; the final numbers come before the pull request.

## Final measurement of part 2 (2026-12-25, SIMD, the code as it is proved)

Nothing else was running. Since the last measurement the overflow corrections and the split of single operations into cost and work came in.

| Against the bare product and sum | 64 | 128 | 256 | 512 | Target |
|---|---|---|---|---|---|
| one product in a long sum of balls | 0.80 | 0.78 | 0.90 to 0.91 | 1.04 to 1.06 | 1.0, 1.0, 1.5, 1.5: **met** |
| the same with rounded numbers | 0.43 | 0.50 | 0.74 | 0.91 | the same: **met** |

One product of two balls against the bare product: **1.44 to 1.45 at 1,000 bits (target 1.5, met),** 1.28 at 1,500, 1.20 at 2,000.

## Division with bigint's `checked_div_trunc_cmp` (2026-12-25, SIMD)

New against old, measured in turns in one page of Chromium 159. bigint is the same in both (part B of BIGINT11); only our crate changed. The middle half of each result spans 1 to 6%.

| Bits | 64 | 128 | 256 | 512 | 1,000 | 2,000 |
|---|---|---|---|---|---|---|
| quotient of two balls | 0.96 | 0.98 | 0.96 | 0.96 | 0.98 | 0.99 |
| quotient of rounded numbers | 0.94 | 0.95 | 0.97 | 0.97 | 0.99 | 0.98 |

**Division is 1 to 6% faster, and slower nowhere.** The control, a product of two balls at 256 bits, which did not change, gives 1.00. There is no target for division.
