# Design review: rounding, radii and balls for a certified numerics crate in Rust

Date: 2026-12-24. This asks for a critical review of one design, gate **N2** of a plan. You reviewed gate N1 (exact numbers m·2^e) before; it is built and machine-checked now. Nothing of N2 is built yet. Please don't write the code. Review, correct and strengthen the design. You need no access to our repository: everything you need is here.

## 0. One firm rule

**We use no outside math library, and we do not copy the design of one.** Our code comes from published theory and our own work.

- Please don't answer with "do it as library X does" or "use crate Y". Your last review leaned on existing libraries, and we could not use those parts.
- **Give methods from papers and books instead,** with author, title, year and section, so that we can read and check them.
- Naming a library as evidence is fine ("measured in …"), but the method must stand on its own.

## 1. What we ask of you

1. **Look for mistakes in the bounds** of sections 5 and 6. This is the most important part: one ball that misses its exact value ruins everything built on it.
2. **Answer the questions in section 9** one by one: agree or disagree, why, and a source.
3. **Attack the design.** Which rule will hurt in later gates? What is missing? What isn't worth building?
4. **Show us better methods from the literature,** the newest work included.
5. **Say plainly where you are unsure.** A confident wrong answer costs us more than "unknown". Keep apart what is published and reviewed, what is a preprint, and what you expect. We check every claim before we use it.

The decisions in section 3 are settled by the owner. You may point out a cost they carry.

## 2. Context

- **The product** is a computer-algebra calculator. Its math engines are our own Rust crates, compiled to WebAssembly (wasm32), for the web and the desktop app.
- **Already built and proved:** `Dyadic`, an exact number m·2^e that is never rounded. m is always odd (or the number is 0·2^0), |e| < 2^62, and m has at most 2^28 bits. It stands on our own big integers: 64-bit digits natively, 32-bit digits in WebAssembly.
- **Also there:** `Fixed`, unsigned integers of 1 to 25 words of 64 bits in fixed memory, made for long sums: multiply, shift, add and subtract in two's complement.
- **Constraints:** stable Rust, no `unsafe`, `no_std`, no outside crates, no hardware floating point. **The same bits and the same work counts everywhere:** natively and in WebAssembly, with either digit size, in any call order.
- **Everything is machine-checked before a gate closes.** The Rust is translated to Lean 4 by Charon and Aeneas, and we prove theorems about the translation, with Mathlib.
- **Every operation charges a meter first,** by sizes and never by time, and may be refused. Then nothing has been computed.

**Two users:**

| | Graphing: real roots of a polynomial | Integration: lattice reduction |
|---|---|---|
| Main work | Up to 23 Graeffe steps P(x)·P(−x) at degree up to 870, so long sums of products | LDLᵀ factorization of an integer Gram matrix, up to 200 rows; later L² |
| Numbers | Middles of 64 to 512 bits; exponents of coefficients about 10^12 apart | Exact integers of a few hundred to a few thousand bits, one rational; precision 128 to 1,024 bits |
| Count | Seconds of computing in the biggest cases | About 20,000 long sums and 20,000 divisions for each stage |
| Also needs | Bounds of log₂\|x\| to q bits, for a convex hull; the sign | A pivot's sign; ⌊log₂\|x\|⌋; rounding to the nearest integer |

## 3. Settled decisions

| Decision | Reason |
|---|---|
| **Radii have 30 bits** | Measured against 32 bits: the same balls proved, less time in long sums |
| **Rounded numbers without an error bound are offered too,** as a separate type `Rounded` | L² corrects its own rounding errors and is checked exactly at the end |
| **Dividing by a ball that contains 0 is an error** | For Integration it means a bug; a wide answer would hide it |
| **Square roots come later** (gate N6) | Neither user needs them now |

## 4. Rounding

top(x) is defined by 2^(top(x) − 1) ≤ |x| < 2^top(x), with top(0) undefined.

- **rnd(x, p)** is the multiple of 2^(top(x) − p) nearest to x, ties to the even multiple. `up` and `down` round the size of x up or down instead. p runs from 2 to 2^28.
- **err(x, p)** = 0 if x has at most p bits, otherwise 2^(top(x) − p − 1). So |x − rnd(x, p)| ≤ err(x, p), and err comes from sizes alone.
- **Every single operation (+, −, ×, ÷) is the exact result rounded once.**
- **Far-apart numbers:** let a = odd·2^e and K = min(e, top(a) − p − 2). **Claim:** if top(b) ≤ K, then rnd(a + b, p) = rnd(a + sgn(b)·2^(K − 1), p), and the same for `up` and `down`. So b's digits are never read.
- **Quotients a ÷ b:** a's integer is shifted left until the integer quotient q has at least p + 2 bits. If the remainder is not 0, q is replaced by 2q + 1 at half the unit. **Claim:** this rounds like the exact quotient.
- **Ties** can only happen for a stored number (m odd) when exactly one bit is dropped.

## 5. Balls

A radius is 0, or k·2^f with 2^29 ≤ k < 2^30. up30(x) is the smallest such number not below x, dn30(x) the largest one not above it.

Let x = (a, r) and y = (b, s) be middle and radius. e is the exact result of the middles. The new middle is always rnd(e, p), and err = err(e, p).

| Operation | New radius |
|---|---|
| x ± y | up30( up30(r + s) + err ) |
| x · y | up30( up30( up30(A·s) + up30(up30(B + s)·r) ) + err ), with A = up30(\|a\|), B = up30(\|b\|) |
| x ÷ y, only if \|b\| > s | up30( up30( up30(r + up30(Q·s)) ÷ dn30(\|b\| − s) ) + err ), with Q = up30(\|rnd(e, p)\| + err) |
| rounding x to p bits | up30(r + err) |

The division uses |u/v − a/b| ≤ (r + |a/b|·s) ÷ (|b| − s) for u in x, v in y.

- **Sign:** + or − if |a| > r; 0 if a = r = 0; otherwise undecided.
- **Comparison of x and y:** decided if |b − a| > up30(r + s), or if r = s = 0; otherwise undecided. b − a is not rounded; only its size against the bound matters, so the far-apart rule applies.
- **Bounds of log₂** for |a| > r: start with z = |a| − r rounded down (or |a| + r rounded up) to w = q + 6 bits, and split off 2^(top − 1), so that 1 ≤ z < 2. Then q + 1 times: z ← z², rounded the same way to w bits; if z ≥ 2, the next binary digit is 1 and z ← z/2, otherwise it is 0. The lower bound is the number read; the upper bound is the number read plus 2^−(q+1). **Claim:** each is within 2^−q of the true log₂.

## 6. Long sums of products

For Σ xᵢ·yᵢ with n products, xᵢ = (aᵢ, rᵢ), yᵢ = (bᵢ, sᵢ):

1. **The window.** E = the largest top(aᵢ) + top(bᵢ) over products with aᵢ·bᵢ ≠ 0; g = the bit length of n; L = E − p − g − 2.
2. **The middles.** Each exact product aᵢ·bᵢ is cut toward zero to a multiple of 2^L and added exactly. If top(aᵢ) + top(bᵢ) ≤ L, the product is not computed; it counts as cut. c = the number of products that lost something. S = the sum; |S| ÷ 2^L < 2^(p + 2g + 2).
3. **The radii.** Let 2^F bound every one of the parts Aᵢ·sᵢ, Bᵢ·rᵢ, rᵢ·sᵢ (from their tops), with Aᵢ = up30(|aᵢ|), Bᵢ = up30(|bᵢ|). Each part is rounded up to a multiple of 2^(F − 31) and added as an integer, which fits in 64 bits for n ≤ 2^30. R = the sum.
4. **The end.** Middle rnd(S, p); radius up30( up30( up30(R) + up30(c·2^L) ) + err(S, p) ).

**Claim about the middle:** it differs from the exact Σ aᵢ·bᵢ by at most 2^(E − p − 2) + err(S, p).

- `Rounded` uses the same sum without radii. So its long sum is *not* the exact sum rounded once; the claim above is all it promises.
- A factor longer than p bits is not shortened first; the caller rounds long inputs beforehand.
- Matrix and polynomial products with blocks come in the next gate (N3).

## 7. What we tried

**Against exact fractions** (a Python program): 207,316 checks of sections 5 and 6 at the ends of balls and inside them, precisions 2 to 128 bits, exponents up to 1,400 apart, with cancellation. All right. Five planted mistakes were all caught: radii rounded down, half of err, r·s forgotten, the divisor's size used without its radius, cut products not counted. The far-apart claim: all 138,240 small cases right. The quotient claim: all 748,845 small cases right. The log₂ bounds: right for every starting value up to q = 5 and every third one up to q = 8 (40,584 cases).

**Excess of the radius** over the same formula without radius rounding: at most 4·10⁻⁹ for +, 9·10⁻⁹ for ×, 1.4·10⁻⁷ for sums of up to 30 products, 1.2·10⁻⁷ for ÷ from 24 bits. At 2 bits, ÷ is up to 26% too wide.

**Speed,** Chromium 159, SIMD build, nanoseconds, random p-bit numbers:

| p | One rounding: toward zero / to nearest | One product in a sum of 100: bare integers, no exponents | rounded after every step | window in big integers | window in `Fixed` |
|---|---|---|---|---|---|
| 64 | 96 / 117 | 104 | 375 | 164 | **47** |
| 128 | 102 / 135 | 125 | 391 | 187 | **65** |
| 256 | 145 / 195 | 230 | 695 | 340 | **145** |
| 512 | 129 / 199 | 406 | 844 | 547 | **422** |
| 1,024 | 211 / 328 | 1,375 | 1,937 | **1,437** | – |

The radii are not in these times.

## 8. What we prove

1. **Inside:** for every real u in x and v in y, u ∘ v lies in the result; the same for long sums, sign, comparison and log₂.
2. **Exactly the reference:** the program gives the middle and the radius of sections 4 to 6, charges its published cost once and first, and refuses only for stated reasons.
3. **Not too wide:** the radius is at most (1 + 2^−20) times the formula without radius rounding, under stated conditions on p and n.
4. **The same answers** with 64-bit and 32-bit digits, and with both kinds of window.

## 9. Questions

1. **The bounds:** is any formula or claim in sections 4 to 6 wrong? Think of p = 2, powers of two (where top jumps), S = 0 after cancellation, one-sided cases such as r = 0 and s > 0, and radii far larger than the middle.
2. **Division:** is there a tighter radius that needs no more work? Is a centred quotient (moving the middle) worth it when s is not small against |b|?
3. **The window:** is L = E − p − g − 2 a good choice? E can overestimate a lot when the largest products cancel. Would a second pass with a lower window be worth it, and when?
4. **Shorter middles for wide balls:** when the radius is large, most digits of the middle say nothing. Should the middle be cut to about 30 bits below the radius, for speed? What does that do to 23 Graeffe steps, and to "the same answer everywhere"?
5. **Cutting the radii in long sums** to multiples of 2^(F − 31): is that tight enough for n up to about 1,000 when the parts have very different sizes?
6. **Rounding to nearest:** for balls, is it worth 20% to 60% more time than cutting off? Does your answer change for `Rounded` in L²?
7. **L² with `Rounded`:** which rounding model do the published proofs of L² assume (relative error per operation, long sums rounded once or in steps)? Does our window sum meet it?
8. **LDLᵀ in balls** with 200 rows: how fast do the radii grow, and is the row-by-row form with one long sum per entry the right one? Is it better to factor in `Rounded` and bound the error afterwards? Please name the theorem.
9. **Bounds of log₂** by repeated squaring: is q + 6 bits enough for every q, and is there something simpler for q up to about 20?
10. **No "no information" ball:** exponents are limited to 2^62 and refuse beyond that. Do you see a case in N2 that still needs an unbounded ball?
11. **Comparison:** we answer "undecided" when up30(r + s) touches |b − a|. Is a user ever hurt by the bit lost to rounding there?
12. **The price of a long sum** needs one look at all sizes, n steps, before anything is charged. Is that acceptable, or should n itself be charged first?
13. **The interface:** what do real-root isolation and lattice reduction need that isn't here? Think of a ball from two end points, "contains", overlap, x² (tighter than x·x), a·b + c, and dividing many numbers by one.
14. **The theorems in section 8:** can a wrong or useless program satisfy them?
15. **The proofs:** what do you expect to be hard in Lean, and how should the Rust be written because of it?
16. **Tests:** which kind of mistake would sections 7 and 8 still miss?

## 10. How to answer

- Start with your three most important points.
- Then the numbered answers, then better methods from the literature.
- Mark each claim: **proved here**, **published** (with the source), or **expected**.
- For each paper: author, title, year, section or theorem. If we may not be able to open it, say so; the owner can fetch it.
