# X2's needs from the shared certified-numerics crate (2026-12-24)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

By the owner's decision of 2026-12-24 ("All three from crate, we can pause if needed"), X2 takes all of its non-integer arithmetic from the shared certified-numerics crate (`AGENTS.md`, Sharing). This is X2's request to the numerics session, to be folded into the crate's plan. Sizes and timings come from the X2 benchmark (`x2-benchmark-results.md`); the prototype that used each part is named, kept locally in `.task_tmp/graph-x2/x2-bench/src/`.

## 1. Exact dyadic numbers m·2^e (never rounded)

Prototype: `dyadic.rs`. Used for interval ends, exact signs of a polynomial at a point, Newton candidates and refinement.
- Addition, subtraction and multiplication, exact; multiplication by a machine integer; shifts by powers of two.
- Comparison and sign; floor of log₂ |x|; the (mantissa, exponent) pair and normalisation.
- Conversion to and from exact rationals (X1's `Q`).
- Sizes: mantissas up to about 120,000 bits at the top, and about 66,000 fractional bits deep in a tight cluster (m128-512odd).

## 2. Fixed-point polynomial steps with proved error bounds

Prototype: `anewdsc.rs`. ANewDsc after Sagraloff and Mehlhorn (JSC 2016), Lemma 17 and Algorithm Admissible Point. Each step returns big integers at a stated number of fractional bits, with a stated error in units of the last place.
- From exact integer coefficients: P at f fractional bits.
- Taylor shift by a dyadic a, plain and by 1. In the classical form, the shift by a short δ costs short multiplications only.
- Scaling by w^i, and the Möbius transform P_I = (x + 1)^n·P((ax + b)/(x + 1)), to absolute precision 2^−L. The working width is L + n·(log w⁻¹ + log M(a)) + O(log n).
- Absolute approximations of P(x) and P′(x) at a dyadic x (Horner on truncated coefficients).
- A node base: P(a + x) kept at f bits, moved to a child by a short shift, with the error bound 2^{amp(δ) + max(err, 2⌈log₂(n + 1)⌉) + 1} units. P_I and evaluations come from it.
- The whole multipoint at once from the base: Q(u) = P(m + 2^{e+s}·u), with values at u = i/2^s by Horner with small multipliers.
- Sizes: degree up to 900; working widths up to about 66,000 bits (m128-512odd) and about 120,000 at the top of the biggest curve polynomial.
- Where the time goes: on the big curve polynomials, P_I at the wide top nodes; near clusters, the evaluations of the multipoint.

## 3. Balls (midpoint and radius)

Prototype: `annuli.rs`, and the cascade's first filter in `signs.rs`.
- **The root-radius filter's Graeffe cover** (Imbach and Pan, arXiv 2102.10821v2):
  - midpoints with a precision of 64 to 512 bits, doubled until the cover is certified;
  - radii as 32-bit mantissas rounded up;
  - Graeffe steps P₁(x²) = P(x)·P(−x) on balls, up to 23 steps at degree 870;
  - exponent gaps of about 10^12 bits between coefficients, so every sum works in a window bounded by the precision, never by the gap;
  - inputs rounded to the working precision first;
  - certified lower and upper bounds of log₂ |x| to q bits, which the upper convex hull and the cut points need.
- **The sign cascade's first filter:** a ball value of Q on a root's isolating interval, with a three-valued sign (certainly positive, certainly negative, undecided).
- **Cost that matters:** on the biggest curve polynomial (degree 870), the cover is 7.1 s of the 10.2 s total natively. Ball speed sets X2's speed on big inputs directly.

## 4. A fixed work cost for every operation (added 2026-12-24, after the hand-over study)

Dsc's hand-over is by turns between Dsc and the root-radius filter (`decisions.md`, 2026-12-24; `x2-handover-results.md`). Turns are counted in work, never time, so that every engine and browser stops at the same points and gives the same answer. The filter and ANewDsc run on the crate's numbers, so X2 needs from the crate what `rezanova-bigint` gives in its cost model (`cost.rs`):
- for each operation of sections 1 to 3 (dyadic arithmetic, each polynomial step, ball arithmetic), a work figure that depends only on operand sizes and precision, identical on 32-bit WebAssembly and 64-bit native builds;
- figures that track real time on the deciding engine (Chrome, SIMD build) within a small factor, the same for small operations (64-bit balls, where the fixed cost per operation dominates) and very large ones (products of millions of words, which grow faster than n·log n). In the prototype, a meter that undercharged one method by 1.3–1.8 times in a browser moved the turns from twice the faster method to 2.5–2.9 times;
- a figure charged before an operation runs, as in `cost.rs`, and unchanged by later speed-ups of the crate's internal algorithms (a versioned model, like `cost.rs`'s `MODEL_VERSION`).

The prototype's own meter (`.task_tmp/graph-x2/x2-bench/src/meter.rs`, calibrated natively) is evidence only. This section went to the numerics session as a handoff through the owner on 2026-12-24, before its plan; the plan (#163) holds it as its §3, with cost version 1 fixed in N4, in Chrome.

## 5. Not needed by X2

Complex balls are needed by X3a, not X2. Elementary functions belong to X3b, which is still to be reconciled (`open-questions.md`, 2026-12-24).
