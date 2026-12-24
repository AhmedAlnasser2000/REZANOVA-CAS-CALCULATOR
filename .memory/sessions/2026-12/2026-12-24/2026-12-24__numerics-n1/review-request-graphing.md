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
