<!-- Written by a reader (subagent of the numerics session, claude / claude-opus-5-6 / opus-5.6), 2026-12-24. What the session checked itself: ../gemini-review-check.md. -->
# Storing m·2^e in one unique form: check of the review reply against the literature

Date: 2026-12-24. Scope: the reply's Q1 to Q5, Q8, Q9, the "simplest_in_open_interval" item of Q11, items 3 and 4 of "Better Machinery", and the parts of its "three most important points" that rest on them.

**How to read the evidence marks**

- **[paper]**: I opened the paper and quote it. Page numbers are those of the PDF file, except for *Modern Computer Arithmetic*, where they are the printed ones (PDF page minus 16).
- **[proof]**: my own derivation, given here in full.
- **[test]**: my own brute-force check, script named.
- **[timing]**: my own small kernels, one cloud machine, Node 22 for WebAssembly without SIMD. Rough. They are not your crate and not Chromium.
- **[crate]**: read in `crates/rezanova-bigint`.
- **[opinion]**: my judgement.

No library source code was read. Scripts are in `<trials>/lit/form/scripts/`, papers in `<trials>/lit/form/pdf/`.

---

## 1. Verdict on each claim

### Q1 and Machinery 4: the shortest form and ball midpoints

| # | Claim of the reply | Verdict | Evidence |
|---|---|---|---|
| 1 | Odd m is the right unique form for exact `Dyadic` | **Right as a choice; no paper I opened says it is best** | It is unique [proof, §2.1]. The papers I opened use other forms: top-aligned (Arb, MPFR) or none (Krebbers and Spitters). |
| 2 | It "matches `Mathlib.Data.Dyadic`" | **Not verified** | A file `Mathlib/Data/Dyadic.lean` exists in the local Mathlib. I did not read it. |
| 3 | A rounded midpoint is even with probability 50% | **Right for random mantissas** | The last kept bit is as good as random. |
| 4 | …"forcing a `trailing_zeros` + bit-shift copy on every rounded ball operation" | **Wrong** | (a) 50% is not "every". (b) Rounding m·2^e with an integer m already needs one shift, and the zeros can go in that same shift [proof, test, §2.2]. |
| 5 | Odd midpoints "WOULD hurt badly" | **Overstated** | Measured in wasm, against an integer that is not stripped: 2 to 3 ns more per rounding at p ≤ 128, 10 ns at 256, 16 ns at 512. With a careless second shift it is 17 to 31 ns more [timing, §2.2]. Alignment in later additions was not measured. |
| 6 | Arb's midpoint is top-aligned, 1/2 ≤ \|m\| < 1 | **Right** | Arb paper §3.1 and §3.1.1, p. 5 [paper] |
| 7 | Arb "strips only trailing zero limbs" | **Right** | "The mantissa is always normalized so that its least significant limb is nonzero" (§3.1.1, p. 5) [paper] |
| 8 | …"zero bit-shifts inside a limb" and "avoids equal-exponent bit-shifting" | **Wrong** | Top alignment is itself a bit shift. With equal exponents a top-aligned sum **always** carries out (shift by 1), and a difference **always** loses its top bit [proof, test, §2.1]. The paper says the opposite of the reply: "This normalization makes addition slower than the unnormalized representation" (§3.1.1, p. 5) [paper]. |
| 9 | That form is "still unique for limb-aligned representations" | **Right only for one fixed digit size** | With 32-bit and 64-bit digits the stored arrays differ, and for an integer pair (m, e) the numbers themselves differ [proof, test, §2.3]. The reply does not mention this, and it breaks your "same bits" rule. |
| 10 | N2 should use "raw/limb-stripped `(BigInt, i64)`" | **Wrong as stated** | "Raw" is not unique. "Limb-stripped" is not the same on both builds unless the block is fixed at 64 bits. In `BigInt` a top-aligned 64-bit mantissa never fits the inline `i64`, so even 1.0 would go to the heap [crate, §2.3]. |
| 11 | Scaled polynomials: integers plus one shared exponent, never a vector of dyadics | **Supported** | van der Hoeven, Ball arithmetic, p. 19: "this overhead can be greatly reduced by putting the entries under a common exponent" (said of matrices). He warns it "becomes numerically unstable when the exponents differ wildly" [paper, preprint]. |
| 12 | Citation: Johansson, IEEE Trans. Computers 66(8), 2017 | **Volume and year right; issue number not verified** | A later paper by the same author lists "66:1281–1292, 2017". The link the reply gives is to talk slides, not the paper. |

### Q2: sums with equal exponents

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 13 | The 2.1 to 2.3× penalty comes from a second allocation and a second read | **Plausible** | My two-step version costs 1.8 to 2.1× in wasm [timing] |
| 14 | Shifting in place cuts it to 1.3 to 1.5× | **No source given. Holds in my wasm timing (1.15 to 1.5×), not natively for long numbers (2.1 to 2.2× from 8,000 bits)** | [timing, §3.4] |
| 15 | A two-phase loop can add and strip in one pass | **Right in principle** | [proof, test, §3] |
| 16 | …allocating "one vector of size `len - zero_limbs`" | **Wrong** | One digit short when the sum carries out and the remaining shift is 0. Counterexample with 64-bit digits, B = 2^64: (B²−1) + (B+1) = B·(B+1). Both are odd, len = 2, one zero digit, and the result needs 2 digits, not 1 [test]. |
| 17 | Phase 1 walks "until the first nonzero result limb" | **Incomplete** | For a + b = B^len every digit is zero and only the carry is left, for example (B−1) + 1. The loop needs that exit. |
| 18 | "Funnel-shifting right by `bit_shift`" | **Incomplete** | `bit_shift` can be 0 when a whole digit was dropped. Then `x << (W − 0)` overflows in Rust. |
| 19 | Correct for opposite signs if magnitudes are compared first | **Right** | [test]. If they are equal, the result is zero and must be 0·2^0. |
| 20 | Provable with "two clean loop invariants" | **Plausible, but the stated Phase 1 invariant lacks the carry** | Full invariants in §3.2. Not tried in Lean. |

### Q3: the parity argument

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 21 | odd × odd is odd; for different exponents the sum is odd and never zero; for equal exponents it is even and may be zero | **Right, both signs** | [test: `check_forms.py`] |
| 22 | Zeros must be handled first | **Right, and more important than stated** | Real failure: 0·2^0 + 9·2^1 gives 18·2^0, an even mantissa [test]. The reply's own example 0 + 1·2^0 is harmless, because the strip step then removes nothing. Also missed: the **range and cost formulas** see a false gap. 0 + 1·2^(2^40) would be refused with `Range`. |

### Q4 and Point 1: limits

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 23 | 2^32 bits "overflows `usize` on wasm32" | **Wrong for your design** | Bits are held in `u64` (`bit_len() -> u64`) [crate]. 2^32 bits are 2^27 digits of 32 bits, far below 2^32. It would be true only if a bit count were put in a `usize`. |
| 24 | …"breaking both wasm32 code and Aeneas `usize` proofs" | **Wrong** | `usize` holds digit counts only: at most 2^28 + 1 for two sizes plus one. |
| 25 | A 2^32-bit mantissa is 512 MiB, half of Equation's 1 GiB | **Right** | 2^29 bytes; the 1 GiB is in `docs/architecture/equation/w0c1-port-spec.md` line 139 |
| 26 | Cap at 2^28 bits | **Good advice for another reason** | Memory, not overflow. See §4. |
| 27 | bits(a) + bits(b) + 1 < 2^29 | **Off by a little** | At the limit it is 2^29 + 1. Harmless. |
| 28 | \|exp\| < 2^62 keeps exponent differences in `i64` | **Right** | The largest is 2^63 − 2. The same holds for sums of two exponents. |
| 29 | More than 4·10^6 times headroom over 10^12 | **Right** | 2^62 / 10^12 = 4.6·10^6 |
| 30 | Unlimited exponents mean "heap overhead on every op" | **Wrong** | Arb §3.1.2, p. 5: "the only overhead … comes from an extra integer comparison (followed by a predictable branch)", because small exponents sit inline [paper]. Your `BigInt` does the same. Staying with `i64` is still reasonable, see §4. |
| 31 | The exponent check for `mul`, and checks for `mul_pow2`, `mul_int`, `to_ratio`, are missing from the design | **Right** | The design lists only the size check for products. 1·2^(−2^61) needs a denominator of 2^61 + 1 bits. The reply's `to_ratio` formula is right. |

### Q5, Q8, Q9

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 32 | Only `add`/`sub` with equal exponents > 2^62 − MAX_BITS can give `Range` after the work | **Right for sums; but `new` is a second case** | Bound: an admitted sum has at most MAX − 1 trailing zeros [test]. `new(m, e)` with even m also learns its exponent only after counting zeros. The reply asks for that check and in the same answer forbids `Range` after work "everywhere else". |
| 33 | A check strict enough to exclude it would refuse valid sums | **Right, but the cost is nil** [opinion] | It refuses only sums with exponents within MAX_BITS of 2^62. See §4.3. |
| 34 | Free `==` is a "minor hole only if called inside unbounded loops" | **Right in substance** | Equality of two equal numbers reads every digit, and nothing bounds how often it is called. |
| 35 | `==` rejects in O(1) on exponent, sign and length | **Not automatic** | A derived `PartialEq` on `{ mant, exp }` compares `mant` first. Write it by hand, or put `exp` first. |
| 36 | num/den is dyadic exactly when the odd part of den divides num; one division, no GCD | **Right** | [proof, test, §6] |
| 37 | `6/3 = 2`, `15/12 = 5/4` come out cleanly | **Right only with a step it leaves out** | The quotient 6/3 = 2 is even and must still be stripped to 1·2^1. Strip num before dividing and the problem disappears (§6). |

### Q11 and Machinery 3: the simplest number in an interval

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 38 | There is a unique dyadic in (a, b) with the largest exponent | **Right if 0 is not inside; wrong if it is** | [proof, test, §5]. In (−3, 3) both −2 and 2 have the largest exponent. The reply never mentions 0. |
| 39 | It also has the smallest \|m\| | **Right, but \|m\| alone does not decide** | In (3, 9) both 4 and 8 have \|m\| = 1 [test] |
| 40 | It is "Conway's Simplicity Rule" | **Wrong** | Conway's rule takes the smallest denominator, then the smallest \|integer\|. Between 10 and 20 it gives 11; the largest exponent gives 16. "{10\|20} is 11 (rather than 15 as one might expect)" (arXiv 1107.5092, PDF p. 78) [paper]. The two agree only when the best exponent is ≤ 0. |
| 41 | Computed "from the highest differing bit of a and b" | **Wrong as stated** | It must be a and the last grid point **before** b. Taken literally, (0, 1/8) returns the end 1/8, and (2, 4) returns 4 [test]. |
| 42 | It cuts endpoint growth "dramatically in deep root-isolation trees" | **Unsupported, and wrong for plain bisection** | For a bisection interval (c·2^k, (c+1)·2^k) the simplest number **is** the midpoint, so nothing is gained [proof, test]. No source is given. |
| 43 | It keeps the endpoints of ANewDsc short | **Conflicts with how that method picks points** | It splits at "admissible points", chosen because \|P\| is large there (arXiv 1605.00410, p. 5) [paper]. The simplest point may lie next to a root. |

---

## 2. Normal forms and rounded midpoints (questions 1 and 2)

### 2.1 What the papers say

**Brent and Zimmermann, *Modern Computer Arithmetic*** (arXiv 1004.4710, version 0.5.1; book: Cambridge University Press).
- §3.1, p. 86, on significands with a fixed number of digits and a nonzero top digit: "there is only one possible representation of a non-zero floating-point number: we have a canonical representation."
- §3.1, p. 86, without a fixed top digit: "This non-canonical representation has the drawback that the most significant non-zero digit of the significand is not known in advance."
- §3.3, p. 103 mentions the odd form only in passing: "In the case of an even significand, one might write it m = ℓ2^e with ℓ odd." It states no cost for it.
- §1.6, p. 33, on the binary GCD: "if a and b are both odd, then a − b is even, and we can remove a factor of two". This is exactly your equal-exponent difference.

**Johansson, Arb** (arXiv 1611.02831; IEEE Trans. Computers 66, 1281–1292, 2017).
- §3.1: a midpoint is a·2^b with 1/2 ≤ |a| < 1, plus special values, with an exponent of any size.
- §3.1.1, p. 5, costs and gains of top alignment: "slower than the unnormalized representation used by GMP's mpf_t, but it is more economical at low precision and allows slightly faster multiplication. For error bound calculations, it is also extremely convenient that the exponent gives upper and lower power-of-two estimates."
- Zero digits at the bottom are dropped so that short values stay short ("convenient for working with exact dyadic numbers", §3.1). Up to two digits are stored without the heap.
- MPFR always stores full precision, which the paper calls "slightly faster for generic full-precision floating-point values" (§3.1.1).

**Johansson, *Faster arbitrary-precision dot product and matrix multiplication*** (arXiv 1901.04289, preprint copy). §III.A, p. 2 gives the exact formula, m = ±2^e·Σ b_k·2^(β(k−n)), with β ∈ {32, 64} the word size, the top bit of b_(n−1) set, and b_0 ≠ 0. "Thus n is always the minimal number of limbs needed to represent x." So the **exponent** does not depend on the digit size, but the **digit array** does.

**van der Hoeven, *Ball arithmetic*** (HAL hal-00432152, preprint, 2009, revised 2011).
- §2.1 defines the dyadic numbers as m·2^e with no normal form at all.
- §3.3, p. 10: one exponent for both parts of a complex number "reduces the time spent on exponent computations and mantissa normalizations."

**Krebbers and Spitters, *Type classes for efficient exact real arithmetic in Coq*** (LMCS 9(1:01), 2013, arXiv 1106.3448; peer-reviewed). §5.2, p. 18: a verified dyadic type `{ mant; expo }` with **no normal form**. Products multiply and add, sums shift to the smaller exponent. Equality is a relation on values, not on fields. That is the price your odd form avoids.

**Not opened:** Fousse et al. on MPFR. What I say about MPFR above comes from Johansson's papers.

**Two facts to keep apart** [proof, test]. "Equal exponents" means different things in the two forms.
- *Odd form:* the lowest set bits are level, so the sum is even and must be stripped at the bottom.
- *Top-aligned form:* the highest bits are level. With equal signs a + b ≥ 2·2^(n−1) = 2^n, so it always grows by one bit and must be shifted. With opposite signs |a − b| < 2^(n−1), so it always shrinks and must be shifted.

### 2.2 Does an odd mantissa hurt rounded midpoints?

**Rounding and stripping fit in one shift** [proof, test: `check_forms.py`, all M < 2^13, all p, three rounding modes, plus 20,000 long cases].

Let M have more than p bits, s = bits(M) − p, and q = ⌊M / 2^s⌋. Decide first whether to round up, from the dropped bits.
- Rounding down: let t be the number of trailing **zeros** of q.
- Rounding up: let t be the number of trailing **ones** of q.
- In both cases the odd result is **(⌊M / 2^(s+t)⌋ | 1) · 2^(s+t)**.

Proof. Rounding down: q/2^t is odd, so the `| 1` changes nothing. Rounding up: q = u·2^(t+1) + 2^t − 1, so q + 1 = (2u + 1)·2^t. Since ⌊q / 2^t⌋ = 2u, setting its lowest bit gives 2u + 1. If q is all ones, then t = p and the result is 1.

So rounding up needs **no carry pass** and can never grow to p + 1 bits. I found this in no paper; treat it as my derivation.

**Timing** (rounding a 2p-bit product to p bits, ns, wasm32 with 32-bit digits, first run) [timing]:

| p | integer, not stripped | round, then strip | odd in one shift | top-aligned |
|---|---|---|---|---|
| 64 | 28.6 | 47.1 | 30.5 | 27.3 |
| 128 | 29.1 | 46.1 | 32.1 | 27.4 |
| 256 | 26.9 | 49.6 | 37.2 | 26.0 |
| 512 | 26.9 | 57.9 | 42.5 | 25.5 |

Natively (64-bit digits) the one-shift version was no better than round-then-strip (19 to 25 ns against 18 to 24), and the top-aligned one took about 17. My loop is not tuned. For scale, your 512-bit product takes 189 ns.

**Not measured:** the cost in later additions. Two midpoints with the same last place, stored as plain integers, need no alignment. In odd form their exponents differ in about 2 of 3 cases (the chance of equal trailing-zero counts is 1/3), so they need a small shift.

### 2.3 A form without bit stripping that is the same on both digit sizes

**"Strip zero digits" of the build's own size fails** [test]. For 2^32, a 32-bit build stores (1, 32) and a 64-bit build stores (2^32, 0). The numbers m and e differ, so sizes and work counts differ.

**With a block fixed at W = 64 bits on every build it works.** Two unique versions:
- **C, top-aligned:** bits(m) is a multiple of 64 and the lowest 64-bit block of m is not zero.
- **G, grid-aligned:** e is a multiple of 64 and the lowest 64-bit block of m is not zero.

Proof for both. Let m·2^e = m'·2^e' with e ≥ e'. For C, bits(m) + e = bits(m') + e' and both bit lengths are multiples of 64, so e − e' is a multiple of 64. For G this is immediate. Then m' = m·2^(64j) with j ≥ 0, and since the lowest block of m' is not zero, j = 0. ∎ Checked for all m < 2^13 with a small block [test].

A 32-bit build must test and drop digits **in pairs**, and count sizes in 64-bit blocks.

- **C** needs a 0 or 1 bit shift after a product (when p is a multiple of 64), and bit shifts in most sums.
- **G** needs no bit shift in sums at all, only whole blocks. But a p-bit number usually takes one block more, which hurts at p = 64 and 128. This is the trade Arb's paper describes against mpf_t.

**Inside your `BigInt`, form C loses the inline storage.** A mantissa with bit 63 set does not fit an `i64`, so every midpoint, even 1.0, would be on the heap [crate]. Odd midpoints of up to 63 bits stay inline.

**Recommendation** [opinion]:
1. Keep odd m for `Dyadic`. Nothing I read speaks against it.
2. Do not decide the ball's storage from the reply's argument. If N2 stores midpoints in `BigInt`, odd with the one-shift rounding is the simplest: one form, one invariant, inline small values, the same proofs.
3. If N2 gets its own fixed-width digit storage, form C with W = 64 is the candidate. Measure products **and** sums before choosing.

---

## 3. Sums with equal exponents (question 3)

### 3.1 Published work

I found no paper on software that adds two long numbers and strips trailing zeros in one pass. Neighbours:
- The binary GCD does exactly this step, written as two steps: (a, b) ← (|a − b|, min(a, b)), then a ← a / 2^ν(a) (MCA, Algorithm 1.18, p. 34) [paper].
- Hardware "leading zero anticipation" is the mirror image. MCA §3.8 points to Schmookler and Nowka (ARITH 2001). Not opened.
- A search result describes a patent, US 5,754,458 "Trailing bit anticipator", which finds the last set bit from the operands while the adder is still running. I saw only the search summary.
- Cortadella and Llabería (IEEE Trans. Computers 1992) test A + B = K without carries. Not opened.

### 3.2 The loop, with its invariants

Digits in base B = 2^W; a ≥ b > 0, len = number of digits of a. For opposite signs, a ≠ b (if equal, return 0·2^0).

**Phase 1**, i = 0, 1, …: compute digit s_i and the new carry or borrow c.
- Invariant for a sum: (a mod B^i) + (b mod B^i) = c·B^i.
- Invariant for a difference: (a mod B^i) − (b mod B^i) = −c·B^i. Since all lower result digits are zero, c is in fact always 0.
- Stop at the first s_z ≠ 0. If i reaches len, it is a sum, c = 1, and the result is 1 with exponent + W·len.

**Phase 2**, with r = trailing zeros of s_z: keep the previous digit.
- Output digit j is (s_(z+j) >> r) | (s_(z+j+1) << (W − r)) for r > 0, and s_(z+j) for r = 0.
- Invariant: the digits written so far are the low digits of ⌊(result / B^z) / 2^r⌋.
- Reserve len − z + 1 digits, then drop zero digits at the top.
- Writing `(x << 1) << (W − 1 − r)` instead of `x << (W − r)` avoids the special case r = 0.

Tested for digit sizes 2, 3 and 4 with all odd pairs below 2^10, and for 32 and 64 bits with 20,000 pairs each, built to cause long zero runs, both signs [test: `check_sum.py`].

### 3.3 A simpler way: read the trailing zeros off first, without adding

For **odd** a and b with equal exponents [proof, test]:
- **a − b:** the number of trailing zeros is that of **a xor b**. (a ≡ b mod 2^t exactly when the low t bits agree.)
- **a + b:** it is the smallest k ≥ 1 at which bit k of a **equals** bit k of b. Proof: bit 0 gives 1 + 1 = 0 carry 1. With carry 1, bit k of the sum is 0 exactly when the two bits differ, and then the carry stays 1. At the first equal pair the sum bit is 1.

For random numbers this reads one digit. Then allocation size, shift and exponent are all known before any adding, and Phase 1 disappears. The carry into digit z is 1 for a sum with z > 0, otherwise 0. The proof becomes one lemma about bits plus one loop.

### 3.4 Timing

Equal exponents, ratio to the plain sum [timing]:

| Bits | wasm: two steps / in place / one pass | native: two steps / in place / one pass |
|---|---|---|
| 53 | 2.1 / 1.15 / 1.3 | 1.9 / 1.1 / 2.4 |
| 512 | 2.1 / 1.2 / 1.4 | 2.3 / 1.7 / 1.5 |
| 1,000 | 2.0 / 1.5 / 1.5 | 2.0 / 1.8 / 1.7 |
| 8,000 | 1.9 / 1.4 / 1.6 | 2.3 / 2.2 / 1.7 |
| 120,000 | 1.9 / 1.4 / 1.4 | 2.1 / 2.1 / 1.5 |

**Surprise:** in wasm the simple in-place shift is as good as the one-pass loop or better. **Recommendation** [opinion]: do the in-place shift now, with the trailing zeros found as in §3.3 if the exponent is wanted early. The one-pass loop is not worth its proof unless your own Chromium measurement disagrees.

---

## 4. Limits (question 4)

### 4.1 Size, derived for 32-bit digits

- Bits are `u64`. bits(a) + bits(b) + 1 is at most 2^33 + 1. No overflow.
- Digits are `usize` (32 bits). A Rust allocation holds at most 2^31 − 1 bytes, so at most 2^29 − 1 digits.

| Limit per number | Digits | One number + 1 digit | Two numbers + 1 digit |
|---|---|---|---|
| 2^32 bits | 2^27 | fits | **fits** (2^30 + 4 bytes) |
| 2^33 bits | 2^28 | fits | **does not fit** (2^31 + 4 bytes) |
| 2^34 bits | 2^29 | does not fit | does not fit |

The exact maximum for "two sizes plus one digit" is 2^33 − 32 bits. So **your 2^32 is the largest power of two that is safe**, and it is not wrong.

**The practical limit is memory:**
- With 1 GiB, two factors and a product at 2^32 bits already fill it.
- Your transform handles at most 2^26 points of 32 bits, so products above 2^31 bits are split [crate, `nat/ntt.rs` line 24].
- A transform needs several arrays as large as the product. I estimate 8 to 12 of them, so roughly 0.3 to 0.4 GB for a 2^28-bit product and over 1 GB for a 2^30-bit one. **Estimate, not measured.**
- The design's memory cost for a product, w(a) + w(b), does not include these arrays.

**Recommendation** [opinion]: 2^28 bits is a sensible limit, because a product at that size still fits in memory. Record that as the reason, not `usize`.

### 4.2 Exponent range

The papers disagree in emphasis:
- MCA §3.1.2, p. 88: exponents of any size induce "an extra overhead that slows down the implementation in the average case, and it usually requires more memory to store each number."
- Arb §3.1.2, p. 5: with small exponents inline, the overhead is one comparison and a predictable branch. Gains: no overflow to reason about, and "edge cases related to the exponent range have been a frequent source of (usually minor) bugs in MPFR."
- Arb still caps exponents at the ball level, "where the information loss on underflow or overflow gets absorbed by the error bound."

For exact numbers |exp| < 2^62 is fine: 23 Graeffe steps on 120,000 bits reach 1.0·10^12. For balls, plan for a clamp to a wide ball, as Arb does, instead of a refusal.

### 4.3 `Range` after the work

For nonzero a ± b with equal exponents, trailing zeros ≤ max(bits(a), bits(b)). So the test **"equal exponents and e + max(bits(a), bits(b)) ≥ 2^62 → refuse"** uses sizes only, runs before the charge, and removes the special case from theorem 1. It wrongly refuses only sums whose exponent is within MAX_BITS of 2^62, where no computation goes [opinion: worth it].

`new` needs a decision too. If m is odd (one bit to read), check e alone. If m is even, refuse when e + bits(m) − 1 ≥ 2^62.

---

## 5. The simplest dyadic number in an open interval (question 5)

### 5.1 Published treatments

- **Conway's rule**, in Johnson, *Combinatorial Game Theory, Well-Tempered Scoring Games, and a Knot Game* (arXiv 1107.5092, preprint). Definition 4.2.8, PDF p. 77: "x is simpler than y if x has a smaller denominator than y, or if |x| < |y| when x and y are both integers." Theorem 4.2.9 states uniqueness. A **different** rule from ours. Conway's own book: not opened.
- **Simplest fraction**, smallest denominator, by continued fractions or Stern–Brocot: Murakami, ACM Communications in Computer Algebra 43(3/4), 2010. I read only its citation, in arXiv 2607.19557, Appendix A.
- **Short approximations inside an error bound:** O'Connor (arXiv 0805.2438, §4.4, p. 6–7) rounds to a power-of-two denominator to keep numbers small. "Too many calls to compress can harm performance but perhaps not enough to cause worry."
- **Short split points in root isolation:** Kobel, Rouillier and Sagraloff (arXiv 1605.00410, p. 17) credit a continued-fraction solver with "rational subdivision points with low bitsize", and say its price is exact arithmetic.
- I found **no paper** on the largest-exponent rule itself. It is a small exercise, proved here.

### 5.2 Definition

For a < b:
- if a < 0 < b, it is **0**;
- otherwise it is the number m·2^e in (a, b), m odd, with the **largest e**.

**Existence and uniqueness** [proof]. Take 0 ≤ a < b. The dyadic numbers are dense, and any x = m·2^e in the interval has 2^e ≤ x < b, so a largest e exists. Call it E. Suppose two multiples of 2^E lie inside. Then two neighbouring ones do, n·2^E and (n+1)·2^E. One of n, n+1 is even and not zero, so that number is a multiple of 2^(E+1) inside the interval. Contradiction. So there is exactly one, and its m is odd. For b ≤ 0, mirror. ∎

**It also has the smallest |m|** [proof]. Let x = m·2^E > 0 be the answer and y = m'·2^k another number inside, k < E. If m' < m, then y < x/2, so some power of two 2^j has y ≤ 2^j ≤ x and lies inside. By the choice of E, j ≤ E. If j < E, then 2^E lies in [2^j, x] too, because x ≥ 2^E. So 2^E is inside, x = 2^E and m = 1, contradiction. ∎ But |m| alone is ambiguous: 4 and 8 in (3, 9).

**Useful properties:**
- Multiplying a and b by 2^k multiplies the answer by 2^k. Conway's rule does not do this. For scaled polynomials this is what you want.
- 2^E ≥ (b − a)/2, so m has at most about log2(|b| / (b − a)) + 2 bits.
- For a bisection cell (c·2^k, (c+1)·2^k) the answer is the midpoint. **So it helps only after steps that leave the grid,** such as Newton steps, or for shortening an endpoint within a tolerance.

### 5.3 Algorithm

1. If a ≥ b: no answer. If a < 0 < b: return 0·2^0. If b ≤ 0: solve for (−b, −a) and negate.
2. Now 0 ≤ a < b. Let 2^k be the largest power of two **below** b (if b = 2^j, then k = j − 1). If 2^k > a, return 1·2^k. No digit is touched, however far apart the exponents are.
3. Otherwise 2^k ≤ a < b ≤ 2^(k+1). Write both on a grid one bit finer than either: A = a/2^g and H = b/2^g − 1, with g = min(exp a, exp b) − 1.
4. Let j be the highest bit where A and H differ. Return (H >> j)·2^(g+j).

Why step 4 is right: above bit j, A and H agree. At bit j, A has 0 and H has 1. So clearing the bits of H below j gives a number > A and ≤ H, odd in units of 2^j. No multiple of 2^(j+1) lies in (A, H], because A and H agree above bit j.

**The "− 1" matters.** With b itself the method returns b whenever b has zeros below bit j, for example 4 for (2, 4), where the answer is 3.

Step 2 is what keeps it safe: a direct shift to a common exponent could ask for 2^62 bits. After step 2 the shift is at most the difference of the lengths, plus 2 bits.

**Tests** [`check_simplest.py`, `check_simplest2.py`]: all 10,440 intervals with ends n/8, |n| ≤ 72, zero and negative ends included, against a full search, and 20,000 long random ones against the plain version. Unique and equal in every case without 0 inside.

**Range:** the exponent can be one lower than the smaller exponent of the ends. Check it before charging.

---

## 6. A fraction not in lowest terms (question 6)

Write den = ±v·2^t with v odd, den ≠ 0.

**Claim:** num/den is dyadic exactly when v divides num. [proof] If num/den = m/2^k, then num·2^k = ±m·v·2^t, so v divides num·2^k, and v is odd, so v divides num. The converse is clear. ∎

**One division is enough:**
1. den = 0: refuse, **before** counting trailing zeros (your `trailing_zeros` gives `None` for 0).
2. num = 0: return 0·2^0, not 0·2^(−t).
3. num = ±u·2^s with u odd. If v = 1, the answer is ±u·2^(s−t).
4. If bits(v) > bits(u), it is not dyadic. No division needed.
5. Divide u by v. If the remainder is 0, the answer is ±(u/v)·2^(s−t).

**Strip num first.** An odd number divided exactly by an odd one is odd, so the quotient needs no second strip, and the division is smaller. The reply strips only den, and then 6/3 = 2 must be stripped again.

Tested for |num| ≤ 300, |den| ≤ 100 against exact fractions [`check_sum.py`].

**den = 0:** `None` would mix "not dyadic" with "not a number". Both can be specified. I would document `None` as "not a dyadic number, or den = 0", or refuse [opinion].

**Possibly faster later:** MCA §1.4.5, p. 23–24: for exact division, work from the low end; "If the quotient is known to be less than β^n, computing a/b mod β^n will reveal it." It credits Jebelean (J. Symbolic Computation 15, 1993; not opened). Here exactness is not known in advance, so the product must still be checked.

---

## 7. Better ideas that neither text names (question 7)

**In peer-reviewed work**
- **Put off normalising.** For long sums and dot products, use one fixed-point accumulator and "only convert to a rounded and normalized floating-point number at the end" (Johansson, arXiv 1901.04289, p. 2; I believe it appeared at ARITH 2019, not verified). For exact dyadics: add all terms on one common exponent and strip once. This avoids most equal-exponent strips.
- **A vector sum as its own operation.** Arb has one that "adds a vector of floating-point numbers without intermediate rounding or overflow", needed "for correct implementation of interval predicates" (§3.1.3, p. 6).

**In preprints**
- **One exponent for a whole vector, matrix or complex number** (van der Hoeven, hal-00432152, p. 10 and 19).
- **Room for unfinished carries**, so that they are cleared rarely: van der Hoeven and Lecerf, *Faster FFTs in medium precision* (hal-01081743): "normalizations can often be delayed". Neal, *Fast Exact Summation Using Small and Large Superaccumulators* (arXiv 1505.05571): 64-bit chunks with 32-bit overlap. Neal's covers doubles only.

**My own, not published as far as I know**
- Rounding and stripping in one shift, with no carry (§2.2).
- Trailing zeros of a ± b read off without adding (§3.3). Known in hardware, as far as the patent summary shows.
- The size-only test that removes `Range` after the work (§4.3).
- Block-fixed unique forms C and G (§2.3).

---

## 8. Papers I could not open

These hosts are blocked here: `inria.hal.science`, `core.ac.uk`, `fredrikj.net`, `texmacs.org`. ScienceDirect answered 403.

| # | Paper | What I wanted to check |
|---|---|---|
| 1 | L. Fousse, G. Hanrot, V. Lefèvre, P. Pélissier, P. Zimmermann, *MPFR: A multiple-precision binary floating-point library with correct rounding*, ACM Trans. Math. Software 33(2), article 13, 2007, doi 10.1145/1236463.1236468. Report version: https://inria.hal.science/inria-00070266 | Its stated reasons for a top-aligned significand with full length, the treatment of unused low bits, the exponent range, and any cost figures |
| 2 | G. Melquiond, *Floating-point arithmetic in the Coq system*, Information and Computation 216, 14–23, 2012, doi 10.1016/j.ic.2011.09.005 | Whether its verified m·β^e numbers have a normal form, and what it says about the cost |
| 3 | V. Lefèvre, *The generic multiple-precision floating-point addition with exact rounding (as in the MPFR library)*, RNC 6, Dagstuhl, 2004, pp. 135–145 | One-pass addition with alignment, and its loop invariants |
| 4 | G. E. Collins, W. Krandick, *Multiprecision floating point addition*, ISSAC 2000, pp. 71–77 | The same, and their number format |
| 5 | J. Cortadella, J. M. Llabería, *Evaluation of A+B=K conditions without carry propagation*, IEEE Trans. Computers 41(11), 1484–1488, 1992, doi 10.1109/12.177318. https://upcommons.upc.edu/entities/publication/00a3baef-ae27-4edb-bd9c-33c77ca99843 | A citable proof of the carry-free rule in §3.3 |
| 6 | M. S. Schmookler, K. J. Nowka, *Leading zero anticipation and detection: a comparison of methods*, ARITH-15, 2001, pp. 7–12 | Whether trailing zeros are treated too |
| 7 | F. Johansson, *Arb: a C library for ball arithmetic*, ACM Communications in Computer Algebra 47, 2013/14, doi 10.1145/2576802.2576828. https://www3.risc.jku.at/publications/download/risc_4878/arbissac2013abstract.pdf | **Most useful for Q1.** The first Arb used one number type for midpoint and radius and was then replaced. I recall that it had an odd mantissa, but could not confirm it. If so, its author moved **away** from the odd form, and the reason matters. |
| 8 | J. H. Conway, *On Numbers and Games*, 2nd ed., A K Peters, 2001 | The original simplicity rule |
| 9 | H. Murakami, *A continued fraction type method to find a rational number in a given closed interval whose denominator is minimal*, ACM Communications in Computer Algebra 43(3/4), 88–90, 2010 | Its uniqueness statement |
| 10 | T. Jebelean, *An algorithm for exact division*, J. Symbolic Computation 15, 169–180, 1993 | The cost against ordinary division, for `from_ratio` |

The volume, issue and article numbers of items 1 and 7 are from memory; check them when ordering.

## 9. What I did not verify

- The content of `Mathlib.Data.Dyadic`.
- Anything in Lean or Aeneas, including whether the loops of §3 are easy to prove there.
- Timings in Chromium, with SIMD, or with your crate.
- The cost of midpoint **additions** in odd form against the other forms.
- The memory a real product needs at 2^28 bits.
