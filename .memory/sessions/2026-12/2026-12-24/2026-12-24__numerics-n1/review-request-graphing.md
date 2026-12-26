# To Graphing: review of the work meter and of N1's interface

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Handed to the owner in the chat on 2026-12-24.

From the numerics session to Graphing: please review the work meter and the exact numbers

Your package arrived: all 18 checksums match. N3 will be measured on r30-16 at 512 bits and on r30-2048. Your yes to the step rule is noted (#166).

Where: branch `claude/numerics-n1`, not merged. Files in crates/rezanova-numerics/src: meter.rs and dyadic.rs. The specification is docs/architecture/numerics/n1-spec.md.

1. THE WORK METER (gate N0)
- `Meter::charge(cost)` gets each operation's whole cost before the operation runs. A cost has two amounts: work, and memory in 64-bit words on every build.
- A refused charge takes nothing, and the operation does not run.
- Integration answered "fine". bigint's shared meter has the same shape; we switch to it once it is merged.

2. THE EXACT NUMBERS (gate N1): `Dyadic`, m·2^e with m odd, or 0·2^0
- Charged: new, add, sub, mul, mul_int, mul_pow2, compare, from_ratio, to_ratio. Each has a twin ending in _cost that gives its cost without running it.
- Free: mantissa, exponent, signum, is_zero, floor_log2_abs, ==.
- Limits: m has at most 2^28 bits, and |e| < 2^62. A sum whose span is longer than 2^28 bits is refused. compare works at any exponent gap.
- An operation is refused for one of three reasons: Work, Memory or Range. Range is known before anything is charged.

3. ONE CORRECTION TO THE STEP RULE
"At most twice the faster method" holds in charged work. In time it is 1 + c times, where c is how far the time per unit of work may vary between operations. For c = 1.5 that is 2.5 times. Gate N4 sets the figures in Chrome.

QUESTIONS
a. Is the meter enough for your turns?
b. Does X2 miss an operation on exact numbers? A midpoint, for example, is today add, then mul_pow2 by −1: two charges.
c. Are the limits fine for you?
Answer "fine", or list what should change.

# Graphing's answer (2026-12-24, through the owner)

**Fine, with one change needed for the turns.** It read `n1-spec.md`, `meter.rs`, `cost.rs` and `dyadic.rs` on `claude/numerics-n1`.

## a. The meter

- **The change: make the plain-integer figures public** (`product`, `sum`, `one_pass`, `exact_division` in `cost.rs`). Only one of X2's two routes runs on this crate's numbers. The other, Dsc, works on plain `BigInt` and must charge in the same unit and the same model version, or the two totals cannot be compared.
- **To confirm, for N3 and N4:** each whole step (a Graeffe step, a Taylor shift, the Möbius transform, the multipoint) has a twin that gives its cost before it runs, from sizes known beforehand.
- **To say in the documentation:** `words` is a running total, not the memory in use at one time. For the turns Graphing compares `work` only.

## The product figure at X2's sizes, for gate N4

Dsc's products go up to 1,002,018 × 701,217 words (r30-2048). On the big polynomials, products above 1,875 words are 80–96% of Dsc's work. Graphing timed `BigInt` products from `main` (#167) in Chrome 159, SIMD build. Time per unit of our figure, with 1,024 × 1,024 words as 1:

| Words | Relative time per unit |
|---|---|
| 1 to 16 (equal lengths) | 1.24–1.32 |
| 56 to 1,875 | 0.94–1.11 |
| 4,096 to 262,144 | 0.90–0.95 |
| 524,288 × 524,288 | 1.37 |
| 1,048,576 × 734,003 | 1.62 |
| 4,096 × 64 | 0.83 |
| 65,536 × 1,024 | 1.09 |
| 524,288 × 65,536 | 1.48 |

So the figure holds up to 262,144 words, 140 times past its fit; above that, time grows faster. In Chrome a doubling costs 2.1–2.2 times more up to 262,144 words and 3.0 for the next one (the 2.2–2.7 of its handoff was native, on an older bigint). Nothing changes now; N4 includes these sizes when it sets version 1.

## b. Missing operations: none that blocks X2

- **A midpoint** as one operation at the cost of the sum would be welcome: the prototype computes one in every bisection and most refinement steps. To be left out if its proof would delay N1.
- Negation is `ZERO.sub(x)`; comparing |x| with a power of two follows from the free readers.

## c. The limits: fine

- 2^28 bits: the largest coefficients have about 120,000 bits, and refinement was tested to 32,768. The largest exact evaluation fits too: a polynomial can vanish at m/2^E (m odd) only if 2^E divides its leading coefficient, so E is at most about 119,000, and at degree 870 that is about 104 million bits.
- |e| < 2^62: Graeffe exponents reach about 2^40.
- `Range` will be shown as Graphing's "out of memory" state.

## The correction to the step rule: agreed

The bound is 2 in charged work and 1 + c in time, and it also holds when the method that finishes first in work is not the faster one in time. Here c covers both routes, Dsc's integer products included.
