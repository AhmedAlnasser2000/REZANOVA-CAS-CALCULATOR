# Request to the bigint session (from the numerics session)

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

Date: 2026-12-24. Status: **sent after the owner approved the numerics plan** (`docs/architecture/numerics/numerics-roadmap.md`). Corrected after the outside review: no square root with remainder, squaring added at low priority, and the names of the 2026-12-04 decision used. The numerics session changes nothing in `rezanova-bigint`. Shapes and names below are proposals; the bigint session designs the interface, and we review it.

| # | What | Needed before | Blocks us? | Your gate |
|---|---|---|---|---|
| 1 | One shared work-meter trait | N0's meter is final | No, but cheap now and costly later | any |
| 2 | Numbers of 1 to 8 words without allocation | N3 | **Yes, N3's fast path** | BIGINT8 |
| 3 | Add, subtract and add-shifted in place | N4 is tuned | No, speed only | from BIGINT9 |
| 4 | High, low and middle products, exactly defined | N4 is tuned | No, speed only | new |
| 5 | A faster `isqrt` | N6 | No, speed only | BIGINT7 |
| 6 | Transform reuse; unbalanced products; product trees | N8 | No, speed only | BIGINT10, BIGINT12 |

## 1. One meter trait

`rezanova-primes` has its own `Meter` trait and `Stop` type on its branch (`crates/rezanova-primes/src/meter.rs`), built on your `cost::Cost`. We need the same thing. Two identical traits would make Equation and Integration implement both.
- **Ask:** the trait and the stop type in `rezanova_bigint::cost`, beside `Cost`. `fn charge(&mut self, cost: Cost) -> Result<(), Stop>`, with `Stop::Work` and `Stop::Memory`.
- No existing figure changes. The primes session would switch to it; the owner relays this.

## 2. Numbers of 1 to 8 words

This is the "opaque magnitude type sized in bits" of gate 2 in the 2026-12-04 decision, which was to come if Graphing's measurement asked for it. X2's benchmark now does.

**Why:** Graphing's largest case spends 7.1 of 10.2 s in balls of 64 to 512 bits (`x2-benchmark-results.md`, `x2-numerics-needs.md` §3). One Graeffe step at degree 870 is about 190,000 different products.

**What we need:**
- unsigned magnitudes in **64-bit logical words on every build**, in an opaque type of fixed capacity (the same decision rules out public digit slices); sign and exponent stay with us;
- no allocation in any of these functions;
- add, subtract, compare, bit length, trailing zeros, shifts left and right (with "were any lost bits set?");
- product N × M words into N + M;
- **multiply and add into a wider accumulator, and the subtracting twin,** for long sums of products that are rounded once at the end. This is the function we would call most;
- quotient with remainder, and integer square root (the floor only), up to 16 words by 8;
- to and from `BigInt`;
- low priority: a squaring path of its own. The Graeffe step squares two polynomials, but nearly all its products are of two different coefficients, so few of them are squares of one number.

**Conditions:** the same results on every build; no `u128` in WebAssembly (your measurement: 1.8× slower than four 32-bit products); every size from 1 to 8 tested against `BigInt`.

**Please measure it with CORE-ALLOC1's allocator in place.** It makes small allocations much cheaper, so the gain may be smaller than the earlier figures. If it is under about 1.5× for sums of 1- to 8-word products, tell us before building it.

## 3. In place

A Taylor shift at degree 900 is about 400,000 additions of numbers up to 120,000 bits, and `&a + &b` allocates each result.
- **Ask:** `a += &b`, `a -= &b`, and `a += b·2^k` (also `−=`), reusing `a`'s memory.

## 4. High, low and middle products

Your rule forbids a truncated high half in any result, because it would depend on the digit size (2026-12-04). The same decision foresaw an exact `mul_shr_round`, and the high product below is that function rounding down. We ask for functions whose **results are exact by definition**, so the rule stands:
- high: ⌊a·b / 2^k⌋;
- low: a·b mod 2^k;
- middle: ⌊a·b / 2^j⌋ mod 2^k.

How you compute them is internal. A truncated product may be used when its error cannot change the answer, with the full product as the fallback. If truncation does not pay at some size, use the full product there. Our sizes: 512 to 120,000 bits, operands of similar length, k near half the product's length.

## 5. A faster `isqrt`

`isqrt` is 18–71× slower than GMP by your own check. We use it for every ball square root and inside π.
- **Ask:** the speed of BIGINT7, with today's interface. We form n − s² ourselves. `isqrt_rem` was decided against on 2026-12-04 "because it saves nothing", and we do not reopen that.

## 6. For N8, later

- Products of very unequal lengths; one operand's transform used for several products (Newton steps, binary splitting).
- Product trees. We will write their exact shape in N8's specification, so nothing is needed now.

## 7. Two questions for you

Everything in our crate is machine-checked before each gate closes (owner, 2026-12-24). Our proofs rest on your add, subtract, compare, shift, multiply, square and divide. In WebAssembly, products use Karatsuba from 31 digits (about 1,000 bits), inside our range. N0's proof-tool study tries the tool on your schoolbook product and on Karatsuba and reports the cost. The owner then decides whether they are proved first or named as a stated assumption.
- Do you plan to change those functions soon (BIGINT5's loops, for example), so that we study the lasting version?
- Can BIGINT8 come before our gate N3? It is only proposed in your roadmap today. The owner sets the order.
