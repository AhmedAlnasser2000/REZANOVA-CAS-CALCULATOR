# BIGINT9 part B: the standard functions, checked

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

## The pass conditions

| Condition | Result |
|---|---|
| Adding in place at least 1.5× faster from 128 bits up | **1.8 to 3.5×,** 2.5× at 128 bits; a shifted sum 2.9 to 5.9× |
| Base 3 and base 36 grow like base 10 | yes, up to 262,144 bits (table below) |
| No counted problem above 0.5% more instructions | **yes:** the worst needs 0.01% more; on average typed Equation needs 2.5% fewer, heavy Equation 1.1%, typed Integration 1.5%, heavy Integration 3.9% (their sums of owned numbers now reuse memory). All answers identical |
| Modules grow by at most 1 KB, both parts together | **Equation misses it:** +1,477 bytes (of 6.8 MB); Integration −1,158 bytes. Together +319 bytes. **The owner accepted it** (2026-12-25) |

## Speed in Chromium

Nanoseconds, best of 9, SIMD build. "Shifted" adds b·2⁷.

| Bits | Add: new / in place | Shifted: new / in place |
|---|---|---|
| 64 | 31 / 10 (3.3×) | 51 / 9 (5.9×) |
| 128 | 33 / 13 (2.5×) | 56 / 10 (5.6×) |
| 512 | 52 / 15 (3.5×) | 84 / 19 (4.4×) |
| 2,048 | 122 / 51 (2.4×) | 194 / 58 (3.3×) |
| 8,192 | 389 / 207 (1.9×) | 706 / 224 (3.2×) |
| 66,048 | 2,988 / 1,648 (1.8×) | 5,195 / 1,716 (3.0×) |
| 120,000 | 5,547 / 3,008 (1.8×) | 9,316 / 3,193 (2.9×) |

The first version moved the number out of its place and back, and reached only 1.36× at 128 bits. It was rewritten.

**`top_bits` with `bit_len`** takes 3 to 6 ns. The way the numerics session uses today, `shr_floor(bit_len − 30)`, takes 22 to 26 ns for a long number, because it makes a new one.

**Text,** microseconds, bases 3 / 10 / 36, best of 12 after a warm-up:

| Bits | Out | In |
|---|---|---|
| 16,384 | 278 / 210 / 191 | 142 / 112 / 101 |
| 32,768 | 754 / 604 / 545 | 463 / 314 / 288 |
| 49,152 | 1,418 / 1,158 / 1,089 | 966 / 611 / 551 |
| 65,536 | 2,150 / 1,775 / 1,645 | 3,255 / 1,670 / 1,520 |
| 131,072 | 6,075 / 5,045 / 4,730 | 8,875 / 7,225 / 6,885 |
| 262,144 | 17,255 / 14,300 / 13,295 | 24,690 / 20,115 / 19,195 |

- From 16,384 to 262,144 bits (16 times the length) base 3, 10 and 36 all take 62 to 70 times as long to write and 174 to 190 times to read; a method that grows with the square would take 256 times.
- **Reading has a step** just above 2,048 blocks of digits (here between 49,152 and 65,536 bits), in base 10 of today too: the text is split at a power of two, so a large power is calculated for a short upper part. The owner left faster reading out of this gate.
- Bases 16 and 2 grow with the length only.

## The size of the modules

SIMD build, bytes, against `main` before BIGINT9:

| | Equation | Integration |
|---|---|---|
| Part A | −548 | −3,015 |
| Part B, first version | +1,500 | −304 |
| Helpers out of line, `settle` written directly (kept) | +1,282 | −1,353 |
| One helper for two owned numbers (not kept: larger) | +1,391 | −1,041 |
| Final: a sum takes exactly the memory that it needs (the independent review) | **+1,477** | **−1,158** |

What is left is the code of the sums in place itself, about 1,500 bytes, and about 350 for a base other than 10 in the text conversion.

## Compatible with the published 0.1.0

The 133 tests of the published version pass on the new code, and no public name is gone. The new number is 0.1.1.

## The proofs

The translation half of `tools/proofs-check.mjs` was run on part B: every translation equals the stored one, so the proofs hold as they are. Lean itself runs in GitHub's `proofs` check.

## Deliberate mistakes

| Round | Planted | Noticed |
|---|---|---|
| First version | 59 | 58, one of them by running for ever; the last one changes no result (two equal numbers give 0 on either way) |
| Sums rewritten | 28 | 28 |
| After the independent review | 21, one of them in WebAssembly | 21, after one more test case |

## Against JavaScript

311,947 checks in the plain WebAssembly build and 312,252 in the SIMD build, 87,500 of them new.

## The core benchmark

Against `main` with part A (`e12b941d`), in Chromium, `benchmarks/core/results-bigint9b-2026-12.json`: **passed, all 630 problems, every answer identical.**

| Group | Faster by |
|---|---|
| Equation, typed / heavy | 1.000× / 1.009× |
| Integration, typed / heavy | 1.016× / 1.034× |
| Graphing | 1.008× |
