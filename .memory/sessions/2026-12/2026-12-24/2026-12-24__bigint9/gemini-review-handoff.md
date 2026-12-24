# Handoff for an outside review: short cuts for trivial numbers, and the standard integer functions (BIGINT9)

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

Date: 2026-12-24. For: Gemini. You cannot see our repository, so everything needed is in this text.

## 1. What I ask of you

We plan the next step of our own big-integer crate. Nothing of it is built. Please:

1. **Check the measurements and the reasoning** in §4. Tell us what is wrong or does not follow.
2. **Answer the questions** in §7. For each: your choice, the reason, and what would change your mind.
3. **Name what we missed:** a trivial case, a function people expect, a trap in the meanings.
4. **Say which sources you really opened.** We check every claim against our code and with measurements, and we list the wrong ones too. A claim without a source is fine if you mark it as your own reasoning.

Please write no library code from GMP, FLINT, `num-bigint` or others into your answer. We read them, but copy and translate nothing.

## 2. The project in short

- A computer algebra system. Its engines for equations, integrals and exact graphing are Rust, compiled to **32-bit WebAssembly** (one plain and one SIMD build), run in browser workers.
- `rezanova-bigint` is our own integer crate, published on crates.io. A value that fits an `i64` is stored inline; a longer one is a `Vec` of digits (32 bits in WebAssembly, 64 bits natively) and a sign.
- **Constraints:** stable Rust, minimum 1.88; `no_std` with `alloc`; no outside crates; no `unsafe`; no CPU-specific code; the same results and work counts on every build.
- Four crates stand on it, and two more are being built: certified numerics (its parts are machine-checked with Lean 4 and Aeneas) and primes.

## 3. What became of your last review (BIGINT8)

It is built and merged. Thank you: these ideas of yours are in it.

| Your point | Outcome |
|---|---|
| Shift and add in one pass; one level of Karatsuba on the stack | Adopted. Sums of a·b·2ᵏ are 17–22× faster than with `BigInt` at 1 word, 2.2× at 8 |
| 32-bit digits in every build, one proof | Adopted |
| Reopen the closed add and subtract loops for packed polynomials | Right: products 1.2–1.3× faster below the transform's length |
| Comba; 28-bit digits with late carries | Measured, not faster |
| P(x)·P(−x) = E² − x·O² | Right: 1.4–3.4× faster; passed to the numerics session |

**A lesson about measuring.** Our benchmark's limit is 2% on single problems. On the cloud machine, a build compared with itself failed it once in three runs. So we now also count executed WebAssembly instructions (Wasmtime's fuel). The count does not vary. It cleared a change that timing had failed, and it caught a real 1–2% loss in another.

## 4. What we measured now

### 4.1 Most numbers are trivial

All 616 equation and integration problems of our benchmark. "Long" means longer than an `i64`.

| | Equation, typed | Equation, heavy | Integration, typed | Integration, heavy |
|---|---|---|---|---|
| Gcds | 4.4 M | 4.3 M | 4.7 M | 4.9 M |
| … one number is 0 or 1 | **82%** | **64%** | **95%** | **69%** |
| Divisions with remainder | 25.9 M | 9.7 M | 9.5 M | 10.0 M |
| … a short number by 1 | 13% | 35% | **95%** | **72%** |
| Products | 31.5 M | 25.4 M | 4.8 M | 5.3 M |
| … a long number by ±1 | 21% | 6% | 0% | 7% |
| Sums and differences | 35.6 M | 23.3 M | 1.1 M | 1.0 M |
| … a long number and 0 | 20% | 4% | 0% | 2% |

The reason: most fractions are whole numbers with denominator 1.

### 4.2 What the crate does with them today

Executed instructions for one call, with about 50 for the test loop:

| | Today | With a short cut |
|---|---|---|
| gcd(20 bits, 1) | 638 | 72 |
| gcd(20 bits, 18 bits) | 762 | 752 |
| product of two numbers below 2³¹ | 159 | 92 |

- The gcd of two words is binary: strip zeros, subtract, repeat. With 1 it subtracts 1 until nothing is left.
- The product uses `i64::checked_mul`. The module contains the helper `__multi3` for 128-bit products, which this check goes through.
- Quotient and remainder of two words are two division instructions.

### 4.3 The short cuts, prototyped

- **gcd:** 1 at once if either number is 1.
- **product:** if both numbers equal themselves cut to `i32`, a plain `i64` product; if one is ±1, a copy with the sign.
- **sum, difference:** if one is 0, a copy of the other.
- **division:** by 1, a copy and remainder 0; else one division, and the remainder is x − q·y.

| Group | Instructions, mean (best problem) | Time in Chromium 159 |
|---|---|---|
| Integration, typed | 1.135× (1.18×) | 1.146× |
| Integration, heavy | 1.127× (1.18×) | 1.127× |
| Equation, typed | 1.067× (1.16×) | 1.037× |
| Equation, heavy | 1.049× (1.22×) | 1.023× |

The times are from a first version without the cases for long numbers; they passed the benchmark in all four groups. No problem needs more instructions.

### 4.4 Adding in place

`a += b` and `a += b·2ᵏ` in the memory of `a`, against a new number:

| Bits | Add | Add shifted | One product, for scale |
|---|---|---|---|
| 128 | 29 → 14 ns (2.0×) | 45 → 12 ns (3.7×) | 51 ns |
| 512 | 47 → 16 ns (3.0×) | 72 → 25 ns (2.8×) | 244 ns |
| 2,048 | 119 → 52 ns (2.3×) | 203 → 98 ns (2.1×) | 2.6 µs |
| 66,048 | 3.2 → 1.7 µs (1.9×) | 5.3 → 2.7 µs (2.0×) | 702 µs |
| 120,000 | 5.9 → 3.0 µs (2.0×) | 9.9 → 4.8 µs (2.0×) | 1,178 µs |

**In the engines it gives at most 0.5%,** even with owned operands reusing their memory. It is wanted by the numerics crate, for ball sums and polynomial steps.

### 4.5 Reading decimal text

At most 0.2% of the engines' work (99,000 short numbers in 295 typed equation problems). In an earlier native test of ours, GMP read long text 2.5–3.2 times faster than we do, but nobody waits for it.

## 5. What the owner has decided

1. **The short cuts are part A of this step,** in one pull request with the rest.
2. **All standard functions are added except faster decimal reading.** Unused functions do not reach the app, and the crate is meant for others too.
3. **The inside of public functions may change** as a standing rule, when signatures, meaning and every result stay identical. Until now it needed a permission each time.

Earlier decisions that bind us: no GPU, no CPU-specific code, no outside crates, number theory belongs to the primes crate.

## 6. The design so far

| Group | Functions | Meaning |
|---|---|---|
| Arithmetic | `lcm`; `+= -= *= /= %=`; `add_shl`, `sub_shl`; `Sum`, `Product` | `lcm` is never negative, and 0 when either is 0. An owned operand gives its memory to the result |
| Conversions | `From` for the missing integer types and `bool`; `TryFrom` back to all integer types | An error type says that the value does not fit |
| Bits | `& \| ^ !`, `<< >>`, `bit(k)`, `low_bits(k)`, `count_ones`, `is_power_of_two` | As on endless two's complement, like JavaScript's BigInt, which is our referee. `low_bits(k)` is the value modulo 2ᵏ, never negative. `count_ones` of a negative number: `None` |
| Bases | text in bases 2–36, both ways; `{:x} {:X} {:o} {:b}` | Sign and magnitude: `-ff` |
| Hash | `Hash` | Sign, then 64-bit words, so the digit size does not show |
| Random | `random_bits(bits, next)`, `random_below(bound, next)` | `next: FnMut() -> u64` is the caller's source. Fixed for good: which words are taken, and the result |

**Random, as I lean:** for a bound b, let n be the bits of b − 1. Take ⌈n/64⌉ words, lowest first, cut the top one to n bits, and start again if the number is not below b. More than half of the tries succeed, and all of them when b is a power of two. For b = 1 no word is taken.

**Memory, as I lean:** a number that grows in place may keep the room `Vec` gives it. A result that fits an `i64` goes back inline and frees its memory. Nothing is shrunk otherwise.

**Tests:** the old functions stay as referees for part A. Part B is checked against plain references on both digit sizes and against JavaScript's BigInt in both WebAssembly builds. Hashes and random sequences are pinned by recorded values. Each part must catch deliberate mistakes.

## 7. Questions

1. **The short cuts:** is a case missing that is cheap to test and likely in such work: a shift of 0, powers with exponent 0, 1 or 2, equal operands in a gcd, exact division by ±1, comparison with 0? In which order would you test them so that ordinary numbers pay least?
2. **The gcd of two words:** GMP's manual says that one division first pays when the sizes differ much, and that after it large quotients are too rare to check for. We do not do that yet. From what difference in bits would you do it in WebAssembly, where `i64.rem_u` is one instruction but slow? How would you decide without timing every machine?
3. **Leftover memory:** `num-bigint` shrinks a vector that is much larger than needed, and `dashu` gives an eighth more than needed and allows a quarter. Is our "never shrink" right, with an allocator that serves small blocks from size classes?
4. **Should `a + b` with two owned operands** reuse the longer one, or always the left one?
5. **Random numbers:** rejection as above, or Lemire's method extended to many words? We value a sequence that is easy to state and to check over a few saved words. Is there a trap in taking the lowest word first?
6. **Bit operations on negative numbers:** is `None` for `count_ones` right, or should it count the magnitude? Should `bit(k)` read two's complement, as `&` does?
7. **Text in other bases:** should very long decimal text be limited, as Python does since CVE-2020-10735, or is that the caller's matter? Our decimal methods are already faster than quadratic for long text.
8. **`TryFrom`'s error:** should it give the number back when it was passed by value, as `num-bigint` does, or stay a plain marker?
9. **Fractions:** FLINT's rational addition and multiplication test first whether everything is short, then whether denominators are equal or 1. Our engines' fractions do neither. That code is in their crates, not in ours. Do the short cuts here take most of that gain, or is a second look there worth it?
10. **What would you leave out** of §6, and what is missing that people expect from such a crate?

## 8. Sources

**Read for this step** (only the parts named):
- **GMP's manual,** through a copy on GitHub: "Binary GCD", "Radix to Binary" (which says itself that it describes the time before GMP 4.3), `mpz_urandomm`.
- **FLINT's source:** which special cases `fmpq` addition and multiplication and `fmpz_gcd` test, and in which order. `fmpz_gcd` has none for 1.
- **Brent and Zimmermann, Modern Computer Arithmetic,** arXiv 1004.4710: §1.7, base conversion.
- **ECMAScript specification,** on GitHub: BigInt's bit operations, shifts and `asIntN`. The proposal's `ADVANCED.md` only says that negative numbers are read as infinite two's complement, without a reason.
- **Rust's API guidelines,** on GitHub: common traits, conversions, and hexadecimal, octal and binary formatting for number types.
- **Lemire, Fast Random Integer Generation in an Interval,** arXiv 1805.10941: §3 and §4.
- **`num-bigint`:** the release notes from 0.3 to 0.5.1, and how it handles hexadecimal, `TryFrom`, `Hash` and random numbers. Its notes call the changed random sequence in 0.5.0 a "value-breaking" release.
- **`dashu`:** how owned operands are forwarded, and its rule for spare room.
- **CPython 3.13 documentation:** the limit on converting between text and integers.
- **Rust's core library:** how `Sum` and `Product` are declared for integers.

**Seen only in part:** Lemire, Number Parsing at a Gigabyte per Second, arXiv 2101.11408 (the abstract).

**I could not open these from our machine.** If you can, please tell us what they add:
- **Aubrey Jaffer, a note on the sizes of integers in polynomial arithmetic,** `people.csail.mit.edu/jaffer/CNS/DIMPA`. **The most relevant one for §4.1.** I know it only from a search engine's summary: he profiled the algebra system Jacal; zero was the most frequent result (1,623,699 times), then ±2 and ±3 (1,006,600), then ±1 (375,121); and he concluded that work on small numbers pays more than better methods for large ones. Is that right, and does he say more about gcds, denominators or operands instead of results?
- `gmplib.org`: whether the current manual says more about the gcd of single words;
- `docs.rs`: the published pages of `num-bigint`, `dashu`, `malachite` and `rug`, for functions we forgot;
- the CPython issue 45643 and the report of CVE-2020-10735;
- the discussion in issue 3 of `tc39/proposal-bigint`, for the reasons behind two's complement.

**Searched for and not found:** a broader study of how often a computer algebra system's integer operations meet 0 and 1, and timings of `checked_mul` on `i64` in WebAssembly. If you know one, we would like to see it.
