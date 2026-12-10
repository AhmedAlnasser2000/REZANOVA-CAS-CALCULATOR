# G3 results — exact directed rounding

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

The kernel's rounding layer, `crates/rezanova-graph/src/kernel/round/`: for every basic operation the largest double not above the exact result and the smallest not below it, in round-to-nearest arithmetic only. The two bounds are equal when the result is a double and neighbours otherwise, everywhere: at overflow, at underflow and on subnormals.

| Operation | Example: the two bounds |
| --- | --- |
| Sum, difference | 0.1 + 0.2 lies between 0.3 and 0.30000000000000004 |
| Product, quotient | 1/3 lies between 0x3FD5555555555555 and 0x3FD5555555555556 |
| Square root | √2 lies between 0x3FF6A09E667F3BCC and 0x3FF6A09E667F3BCD |
| Overflow | the largest double times 2 lies between the largest double and +∞ |
| Underflow | half the smallest subnormal lies between 0 and the smallest subnormal |
| Whole powers, any 64-bit exponent | 10^22 is exact; 10^23 lies between the double written 1e23 and the next one; 0^0 = 1; (1 − 2^-53)^(2^62) lies between two neighbours near 4.377·10^-223 |
| Remainder and `mod` | mod(−1, 3) = 2; mod(10^300, 3) is exact; mod(−10^-300, 1) lies between the double below 1 and 1 |
| floor, ceil, trunc, round; the neighbours of a double | round(2.5) = 2; the double after 0 is the smallest subnormal |

## How it decides

- One rule: take the platform's result, a double nearest to the exact one, and learn the exact sign of (exact − that double). The bounds are that double, or it and its neighbour on that side. The rule is Kashiwagi's (2014; see the corrections below).
- Sums: the sign of the error from Fast2Sum after ordering the operands by magnitude.
- Products, quotients, roots: an exact comparison of whole numbers (the 106-bit product of two significands, by four 64-bit multiplications). One path for every input; no Dekker product, no splitting, no fused multiply-add.
- Whole powers: exact where the power is short; otherwise an enclosure by big integers, made again with twice the bits until both bounds are decided. No limit on the work.
- The remainder is the kernel's own, in whole numbers; `%` is not used.
- The code is written once for any binary format. The kernel uses doubles; the tests also use formats of 4, 5 and 6 bits.

## Evidence

- **Every input of three small formats** (4, 5 and 6 significand bits, exponents −14 to 15): every pair for + − × ÷, the remainder and `mod` (246,016, 984,064 and 3,936,256 pairs), every value for √, the whole-number operations, the neighbours and the whole powers (exponents to ±40, and to ±420 for values between a half and two), against bounds found from the definition. All agree.
- **On doubles against the exact rationals:** 1,500 generated pairs in the ordinary run and 1,500,000 optimized, each through seven operations, with a count of the kinds of result reached (in the large run, of the products: 480,331 exact, 328,645 beyond the largest double, 202,324 next to zero, 59,143 subnormal and inexact; of the quotients: 322,355, 77,475, 83,497 and 56,048; of the sums: 475,970 exact and 188,411 beyond the largest double). All agree.
- **Whole powers on doubles:** generated, on both sides of the point where the power is no longer formed exactly, and six huge powers (exponents up to 2^62) against bounds computed apart with 120-digit decimal arithmetic. The same results when the first enclosure keeps one bit.
- **Planted faults:** 48, each caught. Two more candidates were found not to be faults and are documented in the script: dropping the leading-position test of the comparison, and taking the reciprocal's bounds unswapped, change no result.
- **Identical bits:** a replay of every operation on 200,000 rounds gives the digest `6011a73f6869dad0` natively with 64-bit and with 32-bit digits, and in the plain and the SIMD WebAssembly module.
- **The product module** holds nothing of the replay: 344 bytes, no imports, one export.

## What the first planted-fault run found

- A gap in the tests: no case stood at the point where the code changes from the exact power to the enclosure with a power too long for 128 bits. Closed by a test that takes every small odd significand to every power from −150 to 150, and every length of significand right at the point.

## Corrections to what was said before

- **The four whole-number float operations natively.** The specification said all five platform operations were single instructions. In WebAssembly they are. Natively (Linux x86-64, Rust 1.100.1) only the square root is; `floor`, `ceil`, `trunc` and `round_ties_even` are calls of routines that the Rust toolchain links into the binary. Corrected in the specification, the crate's notes and both `clippy.toml` headers.
- **`%` natively.** During planning the agent told the user that `%` on doubles calls the system's C library natively. That was a misreading of the machine code: the call goes to the toolchain's own `fmod`, defined inside the binary, natively and in WebAssembly. The user chose the kernel's own remainder partly on that statement. The choice is still the built one; its remaining reasons are that one code serves every format (so every input of the small formats checks it) and that it does not depend on the toolchain's routine. Reported to the user with the gate; the user confirmed the kernel's own remainder ("choice A", 2026-12-10).
- **Where the rule comes from (found after G3's commit, during G4's reading).** The agent told the user, and wrote in the specification and in G3's first commit message, that the rule was the kernel's own combination (the commit was amended on the user's decision, before any push). It is not: Kashiwagi published it in 2014 ("Emulation of directed rounding using round-to-nearest only", in Japanese; his kv library), and RoundingEmulator.jl is the same method in Julia. G3's reading had not found them; a paper of G4's reading list names the Julia package. The kernel's own part is the whole-number comparison for × ÷ √ (Kashiwagi scales Dekker's products at five thresholds), the one code for any format, and the check on every input of small formats. Corrected in the specification, the roadmap and the code's notes.
- **Rump's two papers** do not give exact directed results in round to nearest, as the roadmap and the specification had said. Corrected in both.

## Cost, measured once on the finished code

20 million pairs (2 million for the last two rows), best of three, nanoseconds per operation with the generation of the operands, operands in the middle of the range; one machine, Node for WebAssembly:

| Operation | Native | WebAssembly |
| --- | --- | --- |
| a · b alone | 2.95 | 3.19 |
| both bounds of a · b | 11.99 | 15.63 |
| a / b alone | 2.94 | 3.20 |
| both bounds of a / b | 14.06 | 18.90 |
| a + b alone | 2.93 | 3.18 |
| both bounds of a + b | 12.74 | 16.50 |
| √a alone | 2.93 | 3.21 |
| both bounds of √a | 13.72 | 17.35 |
| both bounds of mod(a, b) | 21.30 | 23.33 |
| both bounds of a³ (a with 53 bits) | 178.69 | 261.05 |

- A bounded operation costs about four to six plain ones. Nothing was tuned; G7 is the gate for speed, and the pinned digest guards any later change.
- **A slow case, recorded:** a cube or a higher power of a full 53-bit double goes through big integers (about 260 ns in WebAssembly). x³ and x⁴ are common in graphs. For G7, or for K2's double-word arithmetic as the specification planned.

## Gains over TypeScript

Today's engine widens every result outward by one place (or more), without knowing whether the result was exact. G3 returns the exact directed bounds: a result that is a double keeps zero width (1 + 2 is 3, not an interval around 3), and one that is not is one place wide, never two. The app shows nothing of this yet: the kernel is not used before K6.

## For the user

- **The remainder is confirmed** (user, 2026-12-10: "choice A"): the kernel's own, as built.
- **Desmos's 0^0:** asked of the user before the code; the built rule is 0^0 = 1 by the user's decision.
- **Still unread:** the IEEE 1788 text on whole powers and on the sign of a zero bound (paid). G4's reading comes before G4's plan.
