# NUMERICS N2: what is known before the plan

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

Gate N2: rounding, radii, real balls (`docs/architecture/numerics/numerics-roadmap.md` §5). Nothing is planned or built yet; this note only collects.

## Who needs what

| From | Needs | Source |
|---|---|---|
| Graphing (X2) | Midpoints of 64 to 512 bits, 30-bit radii rounded up, sums in a window set by the precision although exponents lie up to about 10^12 apart, lower and upper bounds of log₂\|x\| to q bits, a three-valued sign | `x2-numerics-needs.md` §3, X2 dossier |
| Integration (G2b) | Long sums of products rounded once (about 20,000 for each stage at 200 rows), as many divisions, no square root; 128 to 1,024 bits; direct entry of a rational | `integration-g2b.md`, N1 dossier |
| Integration (L²) | Rounded numbers without a radius, rounding to the nearest integer, comparison, ⌊log₂\|x\|⌋ | the same |
| Graphing's review of N1 | The cost of a whole step, known before it runs | the roadmap §3 |

## To settle in the specification

1. **Division by a ball that contains 0:** Integration wants an error; the roadmap lists a "no information" ball.
2. **Public rounded numbers without a radius:** the owner decides.
3. **Rounding to the nearest integer** goes with item 2.
4. **Direct entry of a rational.**

## What N2 waits for

- **Step B2** (bigint's add, subtract, basic division) must be proved before N2 closes. The functions in `nat/` can be proved now. The theorems about `BigInt`'s own operators wait until BIGINT9 is on `main` (the bigint session, 2026-12-24).
- **A handoff to Gemini** before the plan is approved (owner, 2026-12-24).

## A first look at N1's missed speed target

BIGINT9 part A as it was on its branch at `1278b98a`, with `magnitude` in the place of `unsigned_abs`; Chromium 159, 107 to 150 rounds, **on a busy machine, so only roughly.** The official measurement follows when it is on `main`.

| Sums against the plain `BigInt` sum | Target | N1 as merged | With part A |
|---|---|---|---|
| 53 bits, equal exponents | 2.5 | 4.50 plain, 4.34 SIMD | 2.27 plain, 1.92 SIMD |
| 128 bits, equal exponents | 2.5 | 2.74 plain, 2.35 SIMD | 2.54 plain, 2.15 SIMD |
| 53 bits, 1 to 40 apart | 1.25 | 1.16 plain, 1.22 SIMD | 1.25 plain, 1.20 SIMD |
| 128 bits, 1 to 40 apart | 1.25 | 1.30 plain, 1.25 SIMD | 1.20 plain, 1.16 SIMD |
| 128 bits, 1 to 128 apart | 1.25 | 1.24 plain, 1.17 SIMD | 1.21 plain, 1.21 SIMD |

The proofs of step B1 fit that branch with `bigint9-proofs-with-shl.patch.txt` (N1 dossier), and all of N1's tests pass on it.
