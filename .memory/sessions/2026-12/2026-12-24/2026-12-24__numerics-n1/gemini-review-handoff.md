# Design review: exact numbers m·2^e for a certified numerics crate in Rust

Date: 2026-12-24. This asks for a critical review of one design, gate **N1** of a plan you may have seen before. Nothing of N1 is built yet. Please don't write the code. Review, correct and strengthen the design. You need no access to our repository: everything you need is here.

## 1. What we ask of you

1. **Check every claim** in sections 3 to 7. Mark any that is wrong, outdated or overstated, with the reason and a source.
2. **Answer the questions in section 8** one by one: agree or disagree, why, and a source.
3. **Attack the design.** Which rule will hurt us in later gates? What is missing? What isn't worth building?
4. **Show us better machinery** for exact numbers of this kind, the newest work included.
5. **Say plainly where you are unsure.** A confident wrong answer costs us more than "unknown". Keep apart what is published and reviewed, what is a preprint, and what you expect.

The decisions in section 3 are settled by the owner. You may point out a cost they carry.

## 2. Context

- **The product** is a computer-algebra calculator. Its math engines are our own Rust crates, compiled to WebAssembly (wasm32), for the web and the desktop app.
- **The crate,** `rezanova-numerics`, will hold balls (a midpoint and a radius) with proved error bounds, polynomial steps on them, and elementary functions. **N1 is its first real part: exact numbers m·2^e, never rounded.** Rounding and balls come in N2.
- **It stands on our own big-integer crate** (`BigInt`): sign and magnitude, values that fit an `i64` stored inline, 64-bit digits natively and 32-bit digits in WebAssembly. Another session owns that crate.
- **Constraints:** stable Rust, no `unsafe`, `no_std`, no outside crates. **The same bits and the same work counts everywhere:** natively and in WebAssembly, with either digit size, in any call order.
- **Everything is machine-checked before a gate closes.** The Rust is translated to Lean 4 by Charon and Aeneas, and we prove theorems about the translation, with Mathlib.
- **The first user** is our real-root finder for polynomials (degree up to about 900). It uses these numbers for the ends of intervals, the exact sign of a polynomial at a point, Newton candidates and refinement. Mantissas reach about 120,000 bits.

## 3. Settled decisions

| Decision | Reason |
|---|---|
| **Always the shortest form:** m is odd, and zero is 0·2^0 | One form for each number, so equality is comparing the stored fields; no growth by accident; shorter proofs |
| **The work cost is built into each operation:** it charges a meter first and may be refused | Nobody can forget to charge, and the proof covers it |
| **Every operation has a fixed, versioned work cost,** computed from sizes and never from time | Two root-finding methods take equal turns, counted in work, and must stop at the same points in every browser |
| **The proof tool is Lean 4 with Aeneas** | Chosen after trials of two tools |

## 4. The design

```rust
pub struct Dyadic { mant: BigInt, exp: i64 }          // private fields

pub enum Stop { Work, Memory, Range }                 // Range is new
pub trait Meter { fn charge(&mut self, amount: Cost) -> Result<(), Stop>; }

// make
Dyadic::ZERO, Dyadic::ONE
Dyadic::new(mant: BigInt, exp: i64, meter)            -> Result<Dyadic, Stop>
Dyadic::from_ratio(num: &BigInt, den: &BigInt, meter) -> Result<Option<Dyadic>, Stop>   // None: den is no ±2^k

// read, free of charge
mantissa(), exponent(), signum(), is_zero(), floor_log2() -> Option<i64>, ==

// compute, charged; each has a twin that only gives its cost: add_cost, mul_cost, …
add, sub, mul(&self, other: &Dyadic, meter)           -> Result<Dyadic, Stop>
mul_int(&self, k: i64, meter), mul_pow2(&self, k: i64, meter)
compare(&self, other: &Dyadic, meter)                 -> Result<Ordering, Stop>
to_ratio(&self, meter)                                -> Result<(BigInt, BigInt), Stop>
```

**Order inside every charged operation:** (1) the range is checked from the sizes alone; (2) the cost is charged; (3) the work is done. A refusal in step 1 or 2 has computed nothing.

**Range.** |exp| < 2^62, and a mantissa has at most 2^32 bits, on every build. An operation is refused with `Range` when the size known before it runs could exceed that:
- product: bits(a) + bits(b) > 2^32;
- sum: with the larger exponent on "hi" and gap = exp(hi) − exp(lo), max(bits(hi) + gap, bits(lo)) + 1 > 2^32.
- One case is found only after the work: cancellation can push the exponent of a sum past 2^62 when the operands lie at the very edge.

**Shortening.** What each operation has to do to keep m odd:
- product: nothing, because odd × odd is odd;
- sum with different exponents: nothing, because odd·2^k + odd is odd for k ≥ 1;
- sum with equal exponents: odd ± odd is even, so trailing zeros are counted and shifted out.

**Comparison:** first the signs, then the top bits (exp + bits), and only if those agree a shift and a digit comparison. The shift is then at most the difference of the two lengths.

**Cost, version 0** (provisional; the final figures are measured in Chrome in gate N4). `w` is the size in 64-bit words, at least 1:

| Operation | Work | Memory in words |
|---|---|---|
| sum, difference | 16 + 2·w(aligned span) | 2·w(aligned span) |
| product | 16 + w(a)·w(b) | w(a) + w(b) |
| comparison | 16, or 16 + 2·w(longer) if a shift is needed | 0, or w(longer) |
| the others | 16 + w(result) | w(result) |

## 5. What we measured

Chromium 159, SIMD build, one quiet cloud machine, nanoseconds per operation, random odd mantissas. "Free" means the same operation without shortening:

| Bits | Product: free / shortest | Sum, exponents 0–60 apart: free / shortest | Sum, equal exponents: free / shortest |
|---|---|---|---|
| 53 | 45 / 46 | 46 / 53 | 11 / 42 |
| 128 | 49 / 49 | 50 / 57 | 31 / 65 |
| 512 | 189 / 189 | 77 / 85 | 40 / 92 |
| 1,000 | 720 / 714 | 107 / 114 | 66 / 136 |
| 8,000 | 24,609 / 24,609 | 604 / 610 | 348 / 745 |
| 66,000 | 565,625 / 564,062 | 4,248 / 4,346 | 2,539 / 5,518 |
| 120,000 | 928,125 / 923,437 | 7,813 / 8,105 | 4,736 / 10,156 |

The prototype counted trailing zeros after every sum. With the parity argument of section 4, sums with different exponents need no such step, so their overhead should shrink. **Not measured yet.**

**Targets:** products at most 10% slower than `BigInt` from 1,000 bits; sums at most 25% slower with different exponents, and at most 2.5 times slower with equal ones.

## 6. What we prove

With value(x) = m·2^e as a rational number, and Valid(x) = "m is odd, or m = 0 and e = 0; and both are in range":

1. **Exact.** For valid a and b and **any** meter: if the range check passes and the meter accepts exactly `add_cost(a, b)`, then `add` returns a valid r with value(r) = value(a) + value(b), or `Range` in the edge case above. The same for every operation.
2. **Charged first.** The meter sees exactly one charge, equal to the published cost. If it refuses, the operation returns that refusal, and the meter is in the state its own `charge` left.
3. **One form.** For valid a and b: value(a) = value(b) exactly when their stored fields are equal.
4. **No panic and no endless loop** for any valid input.

**What stays assumed,** in a written list, each point tested on all four builds:
- Charon, Aeneas and its library translate and describe Rust faithfully; Lean's checker is right; the compiler is right;
- `BigInt` addition and subtraction are exact (proved in N2), and multiplication is exact. The inner loop for products up to 960 bits is proved already. The choice of method above it, Karatsuba, Toom-3/4 and the transform are not; they have deadlines in later gates.

**Proved in N1, from `BigInt` down to its digits, for both digit sizes:** sign, bit length, trailing zeros, comparison, both shifts. This needs about 50 lines of the big-integer crate reworded, because the tool cannot read a few forms (`last()`, `pop()`, closures, a borrow inside a borrow).

**Found on the way:** in WebAssembly, that crate's left shift cut the digit count to 32 bits, so 1·2^(2^37) silently became 1. Our range limit stays far below that.

## 7. What we test

- Golden files with inputs, results and work counts, compared exactly on four builds (64-bit digits, 32-bit digits, WebAssembly plain and SIMD). Expected results come from Python's integers, not from our code.
- Sizes from 1 to 120,000 bits; zeros; both signs; full cancellation; equal exponents; huge gaps; every limit of the range from both sides; refusals at exactly one unit too little.
- Deliberate mistakes planted in the code. Each must be caught by the tests, and by the proofs where they cover it.

## 8. Questions

1. **The shortest form:** does "m is always odd" hurt in later gates? We think of balls, whose midpoints are rounded to p bits, and of polynomials scaled to one common exponent. Is there a better form that is still unique?
2. **Sums with equal exponents** cost 2.1 to 2.3 times more. Is there a way to add and drop the trailing zeros in one pass that is simple enough to prove?
3. **The parity argument:** is section 4 right in all cases, zeros and opposite signs included?
4. **The range:** are |exp| < 2^62 and 2^32 bits good limits? Do they break anything in root isolation, for example after 23 Graeffe steps, which reach exponents of about 10^12? Would an unlimited exponent be better?
5. **`Range` found after the work was paid:** is that acceptable, or should the check before the work be made strict enough to exclude it?
6. **The cost of a sum depends on the exponent gap.** Can two builds, or two orders of the same calls, ever charge different amounts?
7. **Is one work formula per operation good enough** at version 0, when large products really cost far less than w(a)·w(b)?
8. **Equality is free of charge** although it reads every digit. Is that a hole in the work count?
9. **`from_ratio` answers `None` for 6/3,** because it expects a fraction in lowest terms and looks only at the denominator. Is that a trap? What would you do?
10. **The theorems in section 6:** do they say everything a user relies on? Can a wrong program satisfy them?
11. **Missing operations:** what do real-root isolation and refinement need from exact dyadic numbers that isn't here? Think of midpoints, the simplest dyadic number in an interval, a·b + c in one step, and exact Horner evaluation.
12. **The exact sign of a polynomial at a dyadic point** (degree 900, 120,000 bits): is Horner on these numbers sensible, or is there a clearly better exact method when the cheap filter is undecided?
13. **Tests:** which kind of mistake would sections 6 and 7 still miss?
14. **The proofs:** what do you expect to be hard in Lean here, and what should we avoid in our Rust because of it?

## 9. How to answer

- Start with your three most important points.
- Then the numbered answers (section 8), then better machinery.
- Give a source for each fact: authors, title, venue, year, and a link where you can.
- Mark each suggestion "do now", "measure first", "later" or "not worth it".

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
