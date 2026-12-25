# Radius size: 30 or 32 bits, measured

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

Date: 2026-12-24. A throwaway program in the session's scratch folder, not in git and not crate code. It answers one question: does Graphing lose anything with 30-bit radii (the findings, §4) instead of the 32-bit ones its prototype used?

## Tightness (native)

Graeffe steps P₁(x²) = P(x)·P(−x) on balls: random 64-bit midpoints with exponents spread over 200 bits, each with a starting error of half a unit in the last place, 23 steps, sums in a window. The same midpoints carried three sets of radii: 30, 32 and 62 bits (the reference).

| Degree (test) | Largest excess over the reference after 23 steps: 30 bits | 32 bits | Balls proved nonzero: 30 / 32 / 62 bits |
|---|---|---|---|
| 870 (first) | 1.0002268 | 1.0000569 | 123 / 123 / 123 of 871 |
| 870 (second) | 1.0002254 | 1.0000572 | 94 / 94 / 94 of 871 |
| 512 | 1.0001180 | 1.0000294 | 118 / 118 / 118 of 513 |
| 128 | 1.0000238 | 1.0000063 | 90 / 90 / 90 of 129 |

The counts also agreed at steps 1, 5, 10 and 15. Most balls contain zero after 23 steps because 64 bits are too few there. The filter then doubles its precision, whatever the radius size.

The first run showed a false excess for both sizes (2.5–2.9 at the first step): the reference cut a shift short. It was fixed before these figures were taken.

## Speed (Chrome for Testing 159.0.8154.112, SIMD build, four runs, medians of 41)

| | 30 bits | 32 bits | 32 against 30 |
|---|---|---|---|
| Radius of one ball product | 13.4–13.9 ns | 13.3–13.5 ns | 0.97–0.99 |
| Radius addition | 8.0–8.3 ns | 8.0–8.2 ns | 0.99–1.01 |
| Radius of a long sum, per term, degree 870 | 9.7–10.0 ns | 10.7–11.1 ns | 1.09–1.11 |

## Limits

Random inputs, not Graphing's polynomials. One noisy cloud machine. One way of writing the loop, so the 9–11% may shrink with another. The tightness result does not depend on the machine.
