# G4 results — intervals and decorations

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

`crates/rezanova-graph/src/kernel/interval/`: closed intervals (unbounded and empty ones included) on G3's exact rounding, and decorated intervals: IEEE 1788's five decorations plus one flag of ours, "differentiable". Every operation gives the tightest interval of doubles that contains its range, and says what is proved about the function on the box.

| Operation | Example: result, decoration, differentiable |
| --- | --- |
| Sum, product | [1, 2] + [3, 4] = [4, 6], com, yes; [−1, 2] · [−3, 0.5] = [−6, 3], com, yes |
| Overflow | [1, largest] + [1, largest] = [2, +∞], dac, yes |
| Quotient | [1, 2] / [4, 8] = [0.125, 0.5], com; [1, 2] / [0, 4] = [0.25, +∞], trv; [1, 2] / [0, 0] is empty |
| Square root | √[1, 4] = [1, 2], com, yes; √[0, 4] = [0, 2], com, no; √[−1, 4] = [0, 2], trv |
| Whole powers | [−5, 10]^0 = [1, 1]; [−3, 2]^2 = [0, 9]; [−5, 3]^−2 = [just below 0.04, +∞], trv |
| Absolute value, min, max | abs [−1, 2] = [0, 2], com, not differentiable (the kink is inside) |
| floor, ceil, trunc, round, sign | floor [1.5, 1.75] = [1, 1], com; floor [1, 1.75] = [1, 1], dac; floor [1.5, 2] = [1, 2], def |
| mod | mod([5, 5.5], 2) = [1, 1.5], com, yes; mod([3.5, 4.5], 2) = [0, 2], def; mod([7, 7.5], [2, 2.25]) = [0.25, 1.5], com |

## Decided with the user (2026-12-10, two rounds after the reading)

- The standard's five decorations plus one own flag, "differentiable". "Continuous wherever defined" is dropped: nothing in today's engine reads it apart from where it equals `dac`.
- The working group's test cases for K1's operators are copied into the repository (Apache License 2.0, header, licence text and a note of what was removed), so CI runs them.
- The standard's text is not bought.

## Chosen by the agent, reported with the gate

- "Differentiable" is meant as the standard means `dac`: of the restriction to the box. So `abs` on `[0, 2]` is differentiable (it is x there); today's engine says no at a bound of zero. A claim that is true and that today's engine does not make.
- `mod` with an interval of divisors gets x − q·y where one whole quotient covers the box (today: all of [0, y)); `mod` with zero in the divisor's interval lies between the divisor's bounds (today: the whole line); `mod` of a value that is not negative is not above that value.
- Division across zero stays one interval. Two pieces are recorded as a lead in the kernel's roadmap.

## Evidence

- **Every pair of intervals of a format with 47 values:** 1,224 intervals, 1,498,176 pairs, seven operations each, against a referee written from the definitions in exact rationals. Every result is the tightest interval, with the decoration and the flag the definitions give. Every interval of a 4-bit format (about 493,000) through the one-input operations and nine powers. 28 s optimized.
- **On doubles:** 50,000 rounds of generated boxes against the same referee (6.5 s optimized); 500 in the ordinary run.
- **The working group's 985 cases for K1's operators all hold,** 120 of them with decorations, on the first run. The count per operation is pinned and was counted apart from the reader.
- **Planted faults:** 63, each caught. Three more candidates change no result and were not planted (a zero lower bound sent to another case of the product; a guard that no input reaches in the step functions and in `is_bounded`).
- **Identical bits:** the interval replay of 60,000 rounds gives `eb28b4ed2db3de90` natively with 64-bit and 32-bit digits and in both WebAssembly builds; G3's digest `6011a73f6869dad0` is unchanged.

## What the exhaustive test found

- **A real slip in `mod`:** the whole part of a quotient was read from a quotient that had overflowed (between the largest value and +∞ there are whole numbers). On doubles no input reaches it, but the code is written for any format and the statement was wrong. Fixed; the condition under which nothing is lost (a largest value of at least 2^P, true of every real format) is written in the code and the tests use formats that meet it.

## Cost, measured once (not tuned)

10 million boxes, best of three, nanoseconds per operation with the making of the boxes (6.5 natively, 8.2 in WebAssembly); positive boxes [a, 1.5a] in the middle of the range, "mixed" with zero inside; one machine, Node:

| Operation | Native | WebAssembly |
| --- | --- | --- |
| making the boxes alone | 6.47 | 8.15 |
| sum | 22.02 | 26.30 |
| product | 29.60 | 35.20 |
| product, both mixed | 49.43 | 63.72 |
| quotient | 30.82 | 35.80 |
| square root | 28.74 | 34.24 |
| square, mixed | 23.53 | 24.05 |
| cube (two big-integer powers) | 375.32 | 552.72 |
| remainder | 46.76 | 53.99 |
| floor | 12.41 | 13.68 |

The cube is G3's recorded slow case, twice. G7 is the gate for speed; both digests guard any later change.

## Gains over TypeScript

- Every bound is the tightest double (today: one place wider or more at each bound, also for exact results).
- The standard's meaning for each claim, checked by the working group's own cases; `com` is new (nothing overflowed on the way).
- `mod` is tighter in three situations (above); `abs` keeps "differentiable" at a bound of zero.
- The app shows none of this before K6.

## Open

- A tight `mod` for an interval of divisors needs an exactly rounded a − q·b in G3.
- Interval sets (two pieces): a roadmap lead.
