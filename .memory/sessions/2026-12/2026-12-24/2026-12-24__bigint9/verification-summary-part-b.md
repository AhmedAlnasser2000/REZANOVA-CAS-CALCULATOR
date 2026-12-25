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
| Adding in place at least 1.5× faster from 128 bits up | **1.8 to 3.6×,** 2.4× at 128 bits; a shifted sum 2.5 to 5× |
| Base 3 and base 36 grow like base 10 | yes, up to 262,144 bits (table below) |
| No counted problem above 0.5% more instructions | PENDING |
| Modules grow by at most 1 KB, both parts together | PENDING |

## Speed in Chromium

Nanoseconds, best of 9, SIMD build. "Shifted" adds b·2⁷.

| Bits | Add: new / in place | Shifted: new / in place |
|---|---|---|
| 64 | 32 / 10 (3.2×) | 53 / 10 (5.2×) |
| 128 | 33 / 14 (2.4×) | 58 / 11 (5.1×) |
| 512 | 54 / 15 (3.6×) | 85 / 22 (3.9×) |
| 2,048 | 121 / 51 (2.4×) | 198 / 62 (3.2×) |
| 8,192 | 403 / 206 (2.0×) | 717 / 222 (3.2×) |
| 66,048 | 2,964 / 1,628 (1.8×) | 5,215 / 1,714 (3.0×) |
| 120,000 | 5,371 / 3,052 (1.8×) | 9,492 / 3,232 (2.9×) |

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
