# Handoff for an outside review: modular products that stay in Montgomery form, and division (BIGINT11)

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

Date: 2026-12-25. For: Gemini. You cannot see our repository, so everything needed is in this text.

## 1. What I ask of you

We plan the next step of our own big-integer crate. Nothing of it is built. Please:

1. **Check the design** in §4 and §5: what is wrong, missing, or easy to misuse?
2. **Check the pass conditions and the tests** in §6: what would let a wrong or slow result pass?
3. **Answer the questions** in §8. For each: your choice, the reason, and what would change your mind.
4. **Say which sources you really opened.** We check every claim against our code and with measurements. A claim without a source is fine if you mark it as your own reasoning.

Please write no library code from GMP, FLINT, OpenSSL or others into your answer. We read about them, but copy and translate nothing.

## 2. The project in short

- A computer algebra system. Its engines for equations, integrals and exact graphing are Rust, compiled to **32-bit WebAssembly** (one plain and one SIMD build).
- `rezanova-bigint` is our own integer crate, published on crates.io. A value that fits an `i64` is stored inline; a longer one is a `Vec` of digits (32 bits in WebAssembly, 64 bits natively) and a sign.
- **Constraints:** stable Rust, minimum 1.88; `no_std` with `alloc`; no outside crates; no `unsafe`; no CPU-specific code; the same results and work counts on every build. Existing public functions keep their signatures, meaning and results.
- Two crates are being built on it: **primes** (prime tests, certificates, later factoring) and **certified numerics** (balls, machine-checked with Lean 4 and Aeneas).

## 3. What has been done since BIGINT5

A gate is one planned step. The numbers are names, not an order; the order was chosen by what measured problems need.

### 3.1 The gates, in the order in which they were done

| Gate | What it is | Result |
|---|---|---|
| **CORE-BENCH1** | One speed benchmark: 630 real problems of the equation, integral and graph engines, in Chromium. Every answer is compared, single problems may not get slower | in use. Beside it we count executed WebAssembly instructions, which do not vary |
| **CORE-ALLOC1** | An allocator for small blocks (a list of freed blocks per size, up to 512 bytes), because 15 to 20% of the time went into memory | typed equations 1.39× faster, integrals 1.21 to 1.22× |
| **BIGINT5** | Faster gcd, add and subtract loops, half-gcd, a division with half the allocations | **closed without being built.** Measured on top of the allocator: at most 1.06×, and two problems slower. The division alone gave 0.98 to 1.007×. Real problems have small numbers |
| **BIGINT6** | — | the name is not used; it was folded into BIGINT5 |
| **BIGINT8** | `Fixed`: numbers of 1 to 25 words of 64 bits without memory allocation, with 32-bit digits on every build; `Meter`, a shared work meter; BIGINT5's add and subtract loops, two digits at a time, for long numbers | merged. Sums of a·b·2ᵏ 2.2 to 22× faster than with `BigInt`. Integrals 1.06× (typed) and 1.19× (heavy), mostly from fewer gcds in their fractions |
| **BIGINT9, part A** | Short cuts for 0, ±1 and numbers of one word; a short path for whole numbers in the engines' fractions; a gcd of two words without branches | merged. Integrals **2.83×** (typed) and **1.77×** (heavy), equations 1.13× and 1.06× |
| **BIGINT9, part B** | The standard functions, listed below | merged as version 0.1.1. Adding in place 1.8 to 3.5× faster than making a new number |

**Still open besides BIGINT11:** BIGINT7 (fast roots), BIGINT10 (a faster transform in the browser, reused transforms), BIGINT12 (product and remainder trees), and high, low and middle products.

### 3.2 What became of your three reviews

- **Allocator:** adopted: your 20 block sizes, and small chunks that grow, with their leftovers reused. Your 4 KiB slabs with reclaiming were built and raced: the same speed, more memory on average, twice the `unsafe` code, so we kept simple lists. Slabs are the known next step if a problem ever comes near the memory limit.
- **BIGINT8:** adopted: shift and add in one pass, one level of Karatsuba on the stack, 32-bit digits on every build, and reopening the add and subtract loops for packed polynomials (products 1.2 to 1.3× faster). Measured and not adopted: Comba, and digits of 28 bits with late carries.
- **BIGINT9:** your best point was the short path for whole numbers in the fractions. Most of part A's gain comes from it. Thank you.

### 3.3 What the crate has today

- **Products:** schoolbook; Karatsuba from 31 digits of 32 bits; Toom-3 from 380; Toom-4 from 625; forms for unequal lengths; a transform with three primes from 1,922 digits (SIMD build) or 7,384 (plain build). Squares have their own schoolbook loop and their own switch points.
- **Division:** Knuth's Algorithm D; Burnikel and Ziegler from 95 digits; Newton exists and never wins. A divisor of one digit uses a stored reciprocal.
- **Gcd:** binary for two words, Lehmer above; half-gcd only for the extended gcd, from 364 digits. An extended gcd that stops at a bound.
- **Modular:** `MontgomeryCtx` with `new`, `modulus`, `mod_mul`, `mod_pow` (fixed window of 1 to 6 bits, interleaved product, no square of its own); `BigInt::mod_pow` for any modulus; `mod_inverse`.
- **Roots:** integer square and k-th roots and perfect powers, by Newton steps at full length (slow; BIGINT7).
- **In place:** `+=`, `-=`, `add_shl`, `sub_shl` (± b·2ᵏ); sums of owned numbers reuse memory and take exactly what they need.
- **The rest of 0.1.1:** `lcm`, `is_multiple_of`, `div_ceil`, `abs_diff`, `top_bits`; bit operations as on endless two's complement; text in bases 2 to 36; conversions to every integer type and to bytes; `Hash`; random numbers from the caller's words; `Sum`, and `Product` in a balanced tree.
- **Cost figures** for every operation, from bit lengths only. Two engines stop on them, so existing ones never change.
- **Proved in Lean 4 with Aeneas** by the numerics session, for the real code: schoolbook product and square, adding and subtracting digits, comparison, shifts, bit length, trailing zeros. Basic division is being proved now, from the bottom up.

### 3.4 What we learned about measuring

- Micro-benchmarks promised much more than real problems gave (BIGINT5), so every gate is measured on the 630 problems.
- 64 to 95% of all gcds in the engines have a 0 or a 1 in them.
- Timing on our machine varies by some percent, so small differences are decided by counting instructions.

## 4. Part A: modular products that stay in their form

**Today.** `MontgomeryCtx` holds an odd modulus. Its `mod_pow` stays in Montgomery form inside. Its `mod_mul(a, b)` brings both numbers in, multiplies, and brings the result out, with new memory at each step. At 1,000 decimal digits one `mod_mul` costs about 3.5 times a product inside `mod_pow`. The product is the interleaved one (CIOS), with a final conditional subtraction.

**Who needs it.** The primes session: numbers of 300 to 3,400 bits now, 128 to 700 bits for elliptic-curve factoring later, up to 2^15 bits at most. Its Lucas ladder does 2 squares and 1 product per bit, and at each odd bit 2 small products, 2 halvings and 2 additions.

**The plan:**
- A type `Residue`, always fully reduced, and a type for working memory, `MontScratch`. All operations are methods of the context: in and out of the form; product, square, add, subtract, negate, double, halve, times a small signed word, each as `_into` and as `_assign`; 0, 1, −1 and the tests for them; equality; powers with a big or a `u64` exponent; 2^e; an inverse whose error is the gcd.
- No memory is asked for in a chain once the buffers have been used.
- **The product code stays as it is.** Keeping the numbers in the form should give about 4.9 times (primes' estimate). Digits of 29 or 30 bits, a reduction apart from the product, and a square of its own are left out for now.
- **A mix-up of two moduli is refused in every build:** each operation compares the length and the lowest 64 bits of the modulus, and panics if they differ.
- The form stays hidden: no `Hash`, no bytes, no digits in `Debug`.
- New cost figures, from bit lengths only.

## 5. Part B: division

**Today:** Knuth's Algorithm D with the 3-by-2 estimate of Möller and Granlund, Burnikel and Ziegler's recursion from 95 digits, quotient and remainder always both.

**The plan:**
- The basic division gets a new shape on slices, with one quotient digit as a function of its own, so that the numerics session can prove it in Lean. The five small functions below it stay, because they are being proved now.
- A new public function gives the quotient and one bit: is anything left over? The numerics session needs only that for rounding. Agreed with it: rounded toward zero; the bit is true exactly when the division is not exact, also when the quotient is 0; `None` for a zero divisor.
- Not planned: exact division from the low end (Hensel), because nobody has asked for it.

## 6. Pass conditions and tests

- **A:** the Lucas ladder at least 4 times faster than with today's `mod_mul`, at 1,000 and 3,300 bits, natively and in Chromium; one product in the form at most 1.1 times a product inside `mod_pow`; a single `mod_mul`, preparing a context, and `mod_pow` not slower than today at 128 to 33,000 bits; the check against mix-ups at most 2% of a product at 128 bits.
- **B:** the proof tool reads the new shape; division not slower at any length; no counted problem of our engines above 0.5% more instructions.
- **Both:** all 630 problems of our benchmark with identical answers; at most 1 KB more in the app's modules.
- **Tests:** against the plain definition with a remainder, natively with 32-bit and 64-bit digits; against JavaScript's BigInt in both WebAssembly builds; moduli 3 and 5, around 2^32 and 2^64, with full and with nearly empty top digits, to 33,000 bits; values 0, 1, m − 1; long chains with buffers used before; mix-ups; memory with a counting allocator; deliberate mistakes that the tests must notice.

## 7. Decided by the owner

| Decision | Date |
|---|---|
| Both parts, two pull requests, A first | 2026-12-25 |
| The simple version first; smaller digits only after a measurement, as a gate of their own | 2026-12-25 |
| A mix-up of moduli is always refused | 2026-12-25 |
| No CPU-specific code, no per-machine tuning; nothing in the crate does number theory | 2026-12-24 |

## 8. Questions

1. **Is the interface complete** for prime tests, N − 1 and N + 1 proofs and elliptic-curve factoring? Which operation will be missed first?
2. **The mark of the modulus:** are its length and lowest 64 bits a good choice? Two different moduli can share both. Is there a cheap way that misses nothing, without a global counter (results must not depend on the order of calls)?
3. **`invert`:** the gcd as the error, and the modulus itself for 0. Would you expect something else?
4. **2^e:** squaring and doubling, or a window with shifts by several bits, kept fully reduced? From which length does the difference count?
5. **The quotient with one bit,** rounded toward zero: is there a trap for people who round afterwards, with signed numbers above all?
6. **Smaller digits later:** in a published measurement (Koh, "clientside", Node, one fixed field) 29-bit digits are 5 times faster than 32-bit CIOS. In our own test (BIGINT8, Chromium), plain products with 28-bit digits were not faster: 7.8 ns against 6.9 at one word of 64 bits, 85 against 60 at four, 219 against 225 at eight. What explains the difference, and what should we measure to decide it for lengths known only at run time?
7. **What did we not ask?**

## 9. Sources

**Read:** Brent and Zimmermann, *Modern Computer Arithmetic* 0.5.1, §2.4.2. Bos and Montgomery, "Montgomery Arithmetic from a Software Perspective" (IACR 2017/1057), §2.1 and §2.4. Botrel and El Housni, "EdMSM" (IACR 2022/1400), §2. Hamburg, "Improvements to Lucas-sequence modular square roots and primality testing" (IACR 2025/2083), §4.3 to §5.2. Koh and Derei, "clientside: Optimising Client-Side ZK in WASM". drouyang.eth, "30-bit Limbs of Multi-Precision Integers".

**Only the abstract or parts:** Sim and others, RSA on Cortex-M (IACR 2026/2340). Didier and others, truncated products with AVX-512 (arXiv 2410.18129).

**Not reachable for us; tell us if you can open them and they change something:**
- Koh, "Optimizing Montgomery Multiplication in WebAssembly" (Bain Capital Crypto)
- Mitschabaude, the README of `montgomery` on GitHub, "13 x 30 bit multiplication"
- "Wasmati" (zkSecurity blog)
- IACR 2026/588 and 2026/1869
