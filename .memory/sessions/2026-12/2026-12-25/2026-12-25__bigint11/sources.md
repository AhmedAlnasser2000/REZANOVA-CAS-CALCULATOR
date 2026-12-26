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

## What we had measured ourselves

BIGINT8 tried digits of 28 bits with late carries for plain products of 1 to 8 words, in Chromium: not faster than the product with 32-bit digits (`gemini-review-check.md` of that dossier). The five times of the "clientside" text are for a modular product of one fixed length, compared with another C program. So nothing in this gate counts on it.

## Hamburg's prime test, in short

- His Lucas part needs 1 square and 1 product per bit on V alone, against 2 squares, 1 product and 2 small products for the strengthened test of today (BFW).
- **That is not the whole cost.** To keep BFW's answers, a Fermat test with base T is added whenever T is not a power of 2: 1 square and half a small product per bit. Together that is 2 squares, 1 product and half a small product, so the saving is small products only. A real saving comes when T is a power of 2.
- The primes session read the sections itself and puts the gain at about 7% of its whole test. It keeps the ladder that it has, which halves at every odd step. **This session had first passed the paper on as "about half the work"; that was wrong.**
- The paper says that some of its techniques may be covered by patents (§5.2).
