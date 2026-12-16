# X1c measurements (working record; outside-git crate `.task_tmp/graph-x1/x1b-measure/`)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. A fixed divisor for the remainder tree (the planned `rezanova-bigint` extension)

Prototype on the crate's public operations: Barrett's method, `μ = ⌊2^{2k}/m⌋` once per tree node, then `x mod m` by two
products and at most two subtractions; against the crate's division (`checked_div_rem_euclid`) on the tree's levels above
the 512-prime blocks, 871 nonnegative integers per row, milliseconds, identical remainders.

| integers, primes | Chrome 158 SIMD: division / Barrett / Barrett's setup | native: division / Barrett / setup |
| --- | --- | --- |
| 122,880 bits, 2,048 | 1,938.6 / 5,638.7 / 2.3 | 585.1 / 2,652.3 / 2.9 |
| 122,880 bits, 4,096 | — | 1,155.8 / 6,401.0 / 2.3 |
| 65,536 bits, 2,048 | 1,199.6 / 5,042.2 / 2.3 | 333.6 / 2,409.2 / 0.7 |
| 32,768 bits, 1,024 | 255.0 / 203.4 / 0.6 | 68.2 / 65.2 / 0.2 |

One operation natively: a 126,000-bit by 63,000-bit division 0.076 ms, one 63,000 × 63,000-bit product 0.105 ms (Barrett
needs two). The crate's division (Burnikel–Ziegler over its measured multiplication tiers) is already as cheap as a product
at these sizes, so a precomputed reciprocal cannot pay. Dropped by the owner; the speed of multiplication itself in
WebAssembly would be its own milestone.

## §2 The square-free split over Z[x, y]: route A against route B (measurement 1 of the plan)

Route A is the crate's `zbisqfree` (content in y split by X1b; Yun per point of a coset; closed by the exact product).
Route B was built as a prototype outside the crate (`.task_tmp/graph-x1/x1c-measure/src/lib.rs`, `route_b`): candidate
`S`, `Q` from one gcd of `f`, `f_y` per point (with `f_x/ĝ`), closed by `S·Q = f`, `Q·U = f_x`, `Q·V = f_y` and the line
certificate, with the same one-image early proof. Both agree on every input (`B = A` column). Dense curves, `lc_y`
constant; `G₁·G₂²` with total degrees `d − 2⌊d/3⌋` and `⌊d/3⌋`; ms, best of 3.

| degree, bits | A: G₁·G₂² | B: G₁·G₂² | A: square-free | B: square-free | Firefox 159 A / B (G₁·G₂²) |
|---|---|---|---|---|---|
| 9, 8 | 0.9 | 0.9 | 0.1 | 0.1 | 1.0 / 1.1 |
| 12, 8 | 1.0 | 1.2 | 0.1 | 0.2 | 1.4 / 1.6 |
| 15, 8 | 1.4 | 1.8 | 0.1 | 0.2 | 2.3 / 2.2 |
| 18, 8 | 2.1 | 2.8 | 0.2 | 0.2 | 2.6 / 3.4 |
| 24, 8 | 4.5 | 6.2 | 0.3 | 0.4 | 5.3 / 6.9 |
| 12, 64 | 5.0 | 5.9 | 0.1 | 0.1 | 5.6 / 6.6 |
| 12, 256 | 19.8 | 21.6 | 0.2 | 0.2 | 22.4 / 24.0 |
| 18, 64 | 13.1 | 16.2 | 0.2 | 0.3 | 14.5 / 17.6 |
| 18, 256 | 54.7 | 61.6 | 0.3 | 0.3 | 60.6 / 67.4 |
| 24, 64 | 28.3 | 36.7 | 0.4 | 0.5 | 30.8 / 38.8 |

Chrome 158 SIMD: **route A at least as fast everywhere** (B's cheaper points — one gcd and one division instead of Yun's
steps — lose to its four reconstructed polynomials and three products), and only A gives the multiplicities. Firefox 159
agrees (one tie at 15/8). Native single runs were noisy (B ahead once at 18/8); the browser decides. **Kept: route A.**
Route B stays outside the crate.

## §3 Tiles against scalar chains, and end-to-end times (measurement 2 of the plan)

The chain of `(F, F_y)` at one prime on the points the crate uses (dense curve, 16-bit coefficients), ms, best of 3:

| degree | Chrome SIMD tiles | scalar | Chrome plain tiles | scalar |
|---|---|---|---|---|
| 10 | 0.042 | 0.232 | 0.055 | 0.242 |
| 15 | 0.123 | 0.652 | 0.217 | 0.723 |
| 20 | 0.193 | 1.102 | 0.243 | 1.217 |
| 30 | 0.778 | 3.968 | 1.000 | 4.383 |
| 40 | 2.172 | 9.583 | 2.782 | 11.047 |

Tiles 4.4–5.7× faster than scalar chains in the SIMD build (3.3–4.4× plain; the X1 benchmark's 4× at degree 30 holds);
the four-lane kernel gains 22–44% over the plain tile. **Kept: tiles.**

End to end, Chrome 158 SIMD (dense curves, `lc_y` constant), ms (single runs):

| degree, bits | Res_y(F, F_y) | every sRes_j(F, F_y) | gcd(F·G, F·H) |
|---|---|---|---|
| 9, 10 | 1.2 | 1.3 | 1.1 |
| 15, 10 | 4.6 | 5.6 | 2.1 |
| 15, 2048 | 509 | 1,274 | 233 |
| 20, 16 | 10.7 | 14.6 | 6.4 |
| 30, 16 | 57.5 | 81.8 | 20.5 |
| 30, 256 | 699 | 1,541 | 167 |

The whole chain costs about 2.5× the resultant at large coefficients: every index is recombined with the primes of the
`j = 0` bound. Primes per index (Goldstein–Graham per minor size) would cut that work by an estimated 20–30%: a candidate
for after the gate, not built.
