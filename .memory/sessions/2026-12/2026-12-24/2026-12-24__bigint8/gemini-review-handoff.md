# Design review: small fixed-size integers for our big-integer crate, or something better

Date: 2026-12-24. This asks for a critical review of measurements, decisions and a draft plan. The design is not built. Please do not write the final code. Review, correct and strengthen.

## 1. What we ask of you

1. **Check every claim** in sections 3 to 7. Mark any that is wrong, outdated or overstated, with the reason and a reference.
2. **Answer the questions in section 9** one by one: agree or disagree, why, and a source where one exists.
3. **Tell us if we are solving the wrong problem.** Section 5 suggests we might be.
4. **Say plainly where you are unsure.** Separate what you measured, what a source says and what you expect. A confident wrong answer costs us more than "unknown".

The decisions in section 8.1 are settled. Those in 8.2 are open, and your view on them is welcome.

## 2. Context

- **The product** is a computer-algebra calculator. Its math engines are our own Rust crates, compiled to WebAssembly (wasm32, plain and SIMD builds). The web app and the desktop app both run the WebAssembly build.
- **`rezanova-bigint`,** our big-integer crate, has 32-bit digits in WebAssembly and 64-bit digits natively. It has schoolbook, Karatsuba, Toom-3/4 and NTT products, Knuth, Burnikel–Ziegler and Newton division, and Lehmer and half-GCD. A value that fits `i64` is stored inline; a larger one uses one heap block. It is published on crates.io.
- **`rezanova-numerics`,** planned, by another session: floats of any precision, balls (midpoint and radius) with proved error bounds, and elementary functions, on top of `rezanova-bigint`. Everything in it is to be machine-checked.
- **Its first user, Graphing's "X2",** proves every real root of an integer polynomial. Its largest benchmark case has degree 870. The slowest part of its fast route is a Graeffe iteration on balls, P₁(x²) = P(x)·P(−x), with midpoints of 64 to 512 bits. In a native prototype it took 7.1 of 10.2 s.
- **Constraints:**
  - stable Rust, minimum version 1.88 for the published crate; `no_std`; no outside crates;
  - `#![forbid(unsafe_code)]`;
  - no CPU-specific code; WebAssembly SIMD is allowed where the SIMD build is compiled;
  - identical results, and identical work counts, on every build.

## 3. What happened since your last review (the small-block allocator)

1. **The allocator is built and live.** We raced your two alternatives against our prototype: all three were equally fast. We took your 20 size classes and growing chunks with simple free lists. Slabs were not needed: the heaviest problem that finishes uses 41 MiB of 1,024. On 630 real problems, all answers identical:

| Group | Faster by |
|---|---|
| Equation, typed problems | 1.39× |
| Equation, heavy | 1.22× |
| Integration, typed and heavy | 1.22× and 1.21× |

2. **Your warm-up idea** (solve one small problem in the background after loading) made the first solve 2.1× faster in Equation and 3.1× in Integration. Compiling from the response, so that the browser keeps the code, took a later visit's first solve from about 60 to about 20 ms.
3. **Medians instead of the fastest run:** tested, not adopted. The gains came out the same, and medians gave more false alarms on identical code.
4. **A measuring trap we found:** two byte-identical modules in one page share the browser's compiled code, so a module compared with itself warms up twice as fast. We now mark one side with an empty custom section.

## 4. Two results to check

### 4.1 A planned gate closed without building it

"BIGINT5" was to bring a faster GCD, faster add and subtract loops and a half-GCD that reuses its own results. Micro-benchmarks had shown 1.2–1.9×. On the 630 real problems, all three together gave:

| | Equation typed | Equation heavy | Integration typed | Integration heavy | Graphing |
|---|---|---|---|---|---|
| Gain | 1.02× | 1.06× | 1.01× | 1.02× | 1.05× |

Two problems became 3% and 7% slower. An unchanged copy reads 1.00–1.01× in the same test. So it is closed. The loops are to be measured again later, on large numbers.

### 4.2 A GCD that was always 1

Integration's fractions are kept reduced. `add`, `mul` and `inverse` cancelled common factors and then reduced the result once more, with a full GCD that is always 1. We removed that GCD. The work counter is still charged for it, so budgets stop at the same points. Heavy Integration problems became 1.20× faster on average, 1.40× in total time.

**Why it is always 1**, for reduced n₁/d₁ and n₂/d₂ with positive denominators:
- **mul:** with g = gcd(n₁, d₂) and h = gcd(n₂, d₁), the result is (n₁/g · n₂/h) / (d₁/h · d₂/g).
- **add:** with g = gcd(d₁, d₂) and n = n₁·d₂/g + n₂·d₁/g, a prime dividing both n and d₁/g does not divide d₂/g, so it divides n₁, which is impossible because n₁/d₁ is reduced. The same holds for d₂/g. So all that n shares with the denominator is h = gcd(n, g), and the result is (n/h) / (d₁/g · d₂/h). When n = 0, the denominators are equal and the result is 0/1.
- **inverse:** a reduced fraction stays reduced when turned over; only the sign moves.

The old method stays in the tests as a referee, for values, work counts and stopping points.

## 5. What we measured for the new gate ("BIGINT8")

The numerics session asked for numbers of 1 to 8 words (64 to 512 bits) that never use the heap. The function it would call most adds a product to a wider accumulator.

### 5.1 A sum of 256 products

Nanoseconds per product in Chromium 159, SIMD build, quiet machine, with the new allocator. In brackets: how much faster than today's `BigInt`.

| Words (64 bits each) | `BigInt`, today | `BigInt`, one reused buffer | A: 32-bit digits | B: 64-bit words | C: late carries | D: late carries, SIMD |
|---|---|---|---|---|---|---|
| 1 | 76.8 | 13.9 (5.5×) | **3.7 (21×)** | 3.8 | 3.5 | 4.5 |
| 2 | 89.8 | 28.0 (3.2×) | **11.7 (7.7×)** | 13.2 | 14.8 | 18.9 |
| 3 | 111.4 | 52.6 (2.1×) | 31.2 (3.6×) | 28.0 | **20.8 (5.4×)** | 41.0 |
| 4 | 140.4 | 71.9 (2.0×) | **45.3 (3.1×)** | 52.7 | 60.8 | 65.3 |
| 6 | 214.8 | 155.3 (1.4×) | **93.4 (2.3×)** | 111.7 | 134.7 | 134.6 |
| 8 | 320.1 | 320.4 (1.0×) | **163.4 (2.0×)** | 278.9 | 162.7 | 230.7 |

- **One reused buffer:** operands on the heap, the sum in one growing buffer, no allocation per product.
- **A:** `[u32; 2W]`, schoolbook row by row; each row's carry runs into the accumulator.
- **B:** `[u64; W]`, each word product built from four 32-bit products.
- **C:** columns of 32-bit weight held in `u64`; the low and high half of each product are added to two columns, and all carries are settled once at the end.
- **D:** C with two products at a time (`u64x2_extmul_low_u32x4`).

Variant A:

```rust
fn mul_add<const D: usize, const W: usize>(acc: &mut [u32; W], a: &[u32; D], b: &[u32; D]) {
    for i in 0..D {
        let x = u64::from(a[i]);
        let mut carry = 0u64;
        for j in 0..D {
            let t = x * u64::from(b[j]) + u64::from(acc[i + j]) + carry;
            acc[i + j] = t as u32;
            carry = t >> 32;
        }
        let mut k = i + D;
        while carry != 0 && k < W {
            let t = u64::from(acc[k]) + carry;
            acc[k] = t as u32;
            carry = t >> 32;
            k += 1;
        }
    }
}
```

### 5.2 The surprise: one big product

A polynomial product can also be done by packing each polynomial into one large integer (Kronecker substitution), multiplying once with today's `BigInt`, and unpacking. For two polynomials with random coefficients of equal size, **one big product** is this many times faster than small products with variant A:

| Coefficients in each block | 1 word | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|---|
| 8 | 0.21× | 0.24× | 0.32× | 0.28× | 0.32× | 0.37× |
| 16 | 0.26× | 0.31× | 0.41× | 0.36× | 0.37× | 0.48× |
| 32 | 0.32× | 0.39× | 0.45× | 0.65× | 0.81× | **1.13×** |
| 64 | 0.41× | 0.96× | **1.30×** | **1.38×** | **1.35×** | **1.78×** |
| 128 | **1.42×** | **1.80×** | **1.82×** | **2.12×** | **2.70×** | **3.59×** |
| 256 | **2.05×** | **2.93×** | **3.68×** | **4.13×** | **5.26×** | **6.59×** |
| 871 | **5.28×** | **10.8×** | **11.2×** | **13.7×** | **15.8×** | **23.0×** |

At 871 coefficients of 512 bits: 269 ms by small products, 11.7 ms by one big product.

**The catch:** the coefficients of the real polynomials can differ in size by up to about 10¹² bits, so they must be cut into blocks of similar size, and each pair of blocks is one product (Johansson 2017). The 18 real benchmark polynomials are on the owner's computer and have not been looked at for this. The numerics session made one of the same kind (the discriminant of a random curve of degree 30: degree 870, 715 bits) and counted, for all 23 Graeffe steps, the products that reach the window of their sum. A block is a run of coefficients within 3p + 512 bits of each other after one common scaling:

| 23 Graeffe steps, a curve discriminant of degree 870 | Products needed | In blocks of 64 or more | In blocks of 128 or more |
|---|---|---|---|
| Centre 0, 128 bits | 0.96 million | 86% | 85% |
| Centre 0, 512 bits | 1.33 million | 86% | 85% |
| Centre 1, 128 bits | 0.36 million | 55% | 47% |
| Centre 1, 512 bits | 0.73 million | 67% | 58% |

The size differences double at every step. In steps 1 to 4 all products lie in blocks of 128 or more, in steps 13 to 23 none. So both methods seem to be needed: one big product early, small sums late. What is left for small sums in one pass, when blocks of 64 or more use one big product. These are its counts times the speeds of section 5.3, without packing and radii:

| | Products left for small sums | Today's `BigInt` | The small type |
|---|---|---|---|
| 128 bits, centre 0 / centre 1 | 136,000 / 164,000 | 18.7 / 22.6 ms | 3.7 / 4.5 ms |
| 512 bits, centre 0 / centre 1 | 186,000 / 243,000 | 73 / 95 ms | 45 / 59 ms |


### 5.3 Sums with exponents

The terms of a real sum are a·b·2ᵉ. Nanoseconds per product, e from 0 to 190 and known only at run time:

| Words | Today's `BigInt` | Fixed, bit shift on the product | Fixed, bit shift on one operand | Fixed, whole-word offset, operands one word longer | Best gain |
|---|---|---|---|---|---|
| 1 | 119 | **12.5** | 13.6 | 13.1 | 9.5× |
| 2 | 138 | 27.8 | **27.2** | 29.9 | 5.1× |
| 3 | 166 | 47.8 | **46.7** | 49.9 | 3.6× |
| 4 | 197 | 74.0 | **69.5** | 75.6 | 2.8× |
| 6 | 281 | **132.6** | 138.5 | 148.6 | 2.1× |
| 8 | 393 | **243.8** | 252 to 274 | 256.7 | **1.6×** |

**These are the figures that count,** because real sums have exponents: 9.5× at 1 word, down to 1.6× at 8. A bit shift for each term is as fast as whole-word alignment or up to 9% faster.

### 5.4 Today's app gains almost nothing

After the allocator, memory work inside the big-integer crate is at most about 4% of the time of Equation and Integration. So we do not plan to store larger values inline in `BigInt` itself, which you suggested as the first step after the allocator. A value of up to 96 bits would fit in today's 16 bytes, as you said.

## 6. The draft design

- **A public type for unsigned magnitudes:** `Fixed<const W: usize>`, W logical 64-bit words, opaque. Sign and exponent stay with the caller.
- **In memory: open.** 32-bit digits in WebAssembly, 64-bit natively; results never depend on that. Stable Rust does not allow `[u32; 2 * W]` for a generic W. The code will be proved with Lean through Aeneas, which reads const generics, arrays of arrays by index and `const { assert!(..) }`, but has no model of `as_flattened` and refuses `iter_mut().enumerate()`. The choices:
  1. `[[u32; 2]; W]` read by two indexes: provable, but 1.4 to 1.5 times slower from 4 words;
  2. the same with `as_flattened`: fast, but the proof must trust that function;
  3. generic in the number of digits, with one name per size in words: fast and provable, but the number of digits differs between builds;
  4. one type per size from a macro: fast and provable, more code.

  We lean to 3. The numerics session has tried it with the tool and can work with it.
- **Operations without allocation:** add and subtract with the carry returned, compare, bit length, trailing zeros, shifts with "was any lost bit set?", `mul` (W × M words into W + M, checked at compile time), `add_mul` and `sub_mul` into a wider accumulator, conversions. Later: quotient with remainder and floor square root, up to 16 words by 8.
- **A shared work meter first:** a trait `charge(&mut self, cost) -> Result<(), Stop>`, called before each operation, so that three crates do not each keep their own.

## 7. The draft plan

1. The meter.
2. The type, tests first: every operation at every size against `BigInt`, with random, all-ones, single-bit and zero operands, at both digit sizes; then against JavaScript's BigInt in both WebAssembly builds.
3. Deliberate mistakes, each of which must fail a test.
4. Speed in Chromium: an operation less than 1.5× faster than `BigInt` is left out.
5. Review of the interface by the sessions that use it.

## 8. Decisions

### 8.1 Settled

1. BIGINT5 is closed.
2. The next bigint gate serves the numerics session, before its gate for ball polynomials.
3. No outside crates, no `unsafe`, no CPU-specific code, no threads.
4. Results and work counts are the same on every build.
5. The numerics crate's own code is machine-checked.

### 8.2 Open: your view is welcome

| # | Decision | Our proposal |
|---|---|---|
| D1 | Build the type now, or first measure how the real polynomials fall into blocks? | Build it; the count above says both methods are needed |
| D2 | How much goes into the first version? | Only what sums of products need; division and square root later |
| D3 | Also an in-place `add_mul` for `BigInt` itself? | No: slower than the fixed type at every size |
| D4 | How is the storage written, so that it is generic, fast and provable? | Choice 3 above |
| D5 | The meter first, in the same pull request? | Yes |

## 9. Questions

1. **The right problem?** Given section 5.2, is a fixed-size type still worth building for Graeffe iterations on polynomials of degree up to 900 with midpoints of 64 to 512 bits? What do Arb and FLINT do today for this case, and from which lengths and precisions?
2. **Uneven coefficients.** How are blocks chosen well when exponents vary a lot (Johansson 2017, or something newer)? For typical polynomials whose roots are being isolated, how long are the blocks usually? Is the count in section 5.2 plausible for discriminants of plane curves, and is "within 3p + 512 bits" a sensible limit for a block? Can a scaling x → 2ᵏ·x, or one per block, make blocks longer, and at what cost in the error bounds?
3. **Squaring.** P(x)·P(−x) = E(x²)² − x²·O(x²)², with E and O the even and odd parts. That needs two squarings of half the degree instead of one product. Does it move the crossover for either method?
4. **The error bounds.** With balls, the radii need a product of their own. Is a rounded-up radius product in floating point (`f64` with an outward margin) sound and standard here, or should it be exact integers too?
5. **The kernel.** Is variant A the best we can do on wasm32 without wide multiplication? Would Comba (column by column with a three-word accumulator), a 29- or 30-bit digit with late carries, or operand scanning with two accumulators beat it at 2, 4 and 8 words? At 8 words we gain only 1.6× with exponents, and we want more. Why was our SIMD version slower, and what would a good one look like?
6. **Variant C at 3 words** is 1.5× faster than A, but slower at 2, 4 and 6. Is that likely real (how the compiler unrolls), or a trap of our measurement?
7. **Code size.** Generic sizes multiply code. Which is better in WebAssembly: one copy per size, a few sizes (2, 4, 8 words), or one loop with a length and storage of fixed capacity?
8. **Subtraction.** Sums contain terms of both signs. Two accumulators (plus and minus) and one subtraction at the end, two's complement, or columns of signed `i64`?
9. **A window.** Terms whose lowest bits lie below the working precision are cut off. Section 5.3 found no gain in whole-word offsets, so the accumulator would take a bit shift for each term (`acc += a·b·2ᵏ`). Do you agree, or is there a better way to handle exponents in such sums?
10. **The interface.** What will we regret in `Fixed<const W>` with `mul` checked at compile time? Look at experience with `crypto-bigint`, `ruint`, `ethnum` or similar crates (we may study them, not use them).
11. **Storage and proofs.** Which of the four choices in section 6 is best, or is there a fifth? Is there a form that LLVM turns into the same code as a flat array in WebAssembly, and that Aeneas reads?
12. **The fraction proof** in section 4.2: is it complete? Is there any case, such as zero, one, negative values or equal denominators, where the result would not be reduced?
13. **BIGINT5.** Do you see a flaw in closing it? The loops gave 1.18–1.30× on products of 64 to 3,700 digits, which polynomials packed into one integer do use.
14. **What did we miss?** In particular: is there a different way to make the Graeffe iteration, or root isolation as a whole, much faster than either method here?

## 10. How to answer

- Start with your three most important points, then the numbered answers.
- Give a source for each fact: the paper (authors, title, venue, year), the documentation page or the source file.
- Mark each suggestion "do now", "measure first" or "not worth it".
