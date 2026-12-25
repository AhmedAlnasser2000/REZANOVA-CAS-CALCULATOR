# BIGINT11: the sources, and what they say for us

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

"Read" means the full text of the relevant sections. The owner brought the files marked with *.

| Source | Read | What counts for us |
|---|---|---|
| Brent, Zimmermann, *Modern Computer Arithmetic* 0.5.1, §2.4.2 | yes | A reduction can also be built from two fast products; it costs about 2 products with Karatsuba, 1.67 with one more stored multiple of the modulus. Only for long moduli. |
| * Bos, Montgomery, "Montgomery Arithmetic from a Software Perspective" (IACR 2017/1057), §2.1, §2.4 | yes | The interleaved method, which the crate has, "performs best in practice"; separating product and reduction is what allows fast products for long numbers. The last subtraction can only be left out if values may be as large as 2N, or R. The primes session wants fully reduced values, so it stays. |
| * Botrel, El Housni, "EdMSM" (IACR 2022/1400), §2 | yes | Fewer additions when the top bit of the modulus is 0 and not all other bits are 1. Measured in Go: 5 to 10%, most at 8 words (10%), 5% at 10. It cannot apply to a modulus that fills its top digit. |
| * Hamburg, "Improvements to Lucas-sequence modular square roots and primality testing" (IACR 2025/2083, version of 2026-09-12), §4.3, §4.4 | yes | For the primes session: a stronger and faster form of the prime test (below). |
| * Sim and others, "Optimizing Montgomery Arithmetic for RSA on Cortex-M0+ and Cortex-M3" (IACR 2026/2340) | abstract, §1, §2 | Small processors with 15-bit digits; the general idea for squares gains 2 to 3%. Not for us. |
| * drouyang.eth, "30-bit Limbs of Multi-Precision Integers" (HackMD, 2023) | yes | How many products fit in 64 bits before a carry: 1 with 32-bit digits, 16 with 30, 64 with 29, 256 with 28. No measurement; it refers to the README of Mitschabaude's `montgomery`. |
| Didier and others (arXiv 2410.18129) | abstract | AVX-512 only. Not for us. |
| * Koh and Derei, "clientside: Optimising Client-Side ZK in WASM" (2026 print) | yes, all | **Measured** (Node, i7-13700HX, C through Emscripten, one fixed prime field, 2^20 products one after the other): 32-bit digits 73 to 76 ms, the same with SIMD 110 ms, floats with relaxed SIMD 20 ms, **29- or 30-bit digits 14 ms**. The reason given: 32-bit digits need a carry after every product. The length of the field is not stated. |
| Koh, "Optimizing Montgomery Multiplication in WebAssembly" (Bain Capital Crypto) | no | not reachable; the text above covers it |
| Mitschabaude, `montgomery`, README, "13 x 30 bit multiplication" | **no** | not reachable; a search result says 30-bit digits took a product from about 140 to 87 ns |
| "Wasmati" (zkSecurity) | **no** | not reachable |

## Hamburg's prime test, in short

- Today's strengthened test needs 2 squares, 1 product and 2 small products per bit for its Lucas part. His form needs 1 square and 1 product, on V alone: (V, W) becomes (V² − 2, V·W − P) or (V·W − P, W² − 2).
- It needs the inverse of a small number T modulo N, and one more strong Fermat test, with base T or 5. When T is a power of 2, no Fermat test with base T is needed.
- In Montgomery form this takes product, square and subtracting a constant. No halving and no product with a small number.
- The choice belongs to the primes session.
