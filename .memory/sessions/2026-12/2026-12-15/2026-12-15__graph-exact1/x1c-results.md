# X1c results — two variables over Z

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

## What exists now

Nothing visible: X1c is what X2 (one curve's topology), X4 (two curves' intersections) and X5 call on curves `F(x, y)`, in `crates/rezanova-graph/src/exact/`.

| Piece | What it does | Example |
| --- | --- | --- |
| `zbipoly` | polynomials in two variables over Z: contents in Z, Z[x] and Z[y], primitive parts, derivatives, truncations, exchange of the variables, products | `cont_y((x − 1)(y² − x)) = x − 1`: the vertical line |
| `bigrid` | the values of a polynomial on the first `l` points of a coset, and back, by the truncated transform | 871 points, not 1,024 |
| `degrees` | a proven degree and low degree in `x` for every wanted value, by the assignment of its matrix's entries | `y⁵ + x³ − 2x`: the zero `sRes_j` are known before any prime |
| `zbichain` | `Res_y`, `Res_x`, BPR's `sRes_j` and `sResP_j` over Z[x], the chains of the truncations `F_ℓ` | `Res_y(F, F_y)` of a degree-15 curve with 2,048-bit coefficients in 0.51 s (Chrome) |
| `zbigcd` | the certified gcd in two variables | the common component of two curves |
| `zbisqfree` | the certified square-free split in two variables, and the square-free part | `(y² − x)²(y − 1)` splits into `y − 1` and `y² − x` |

## Results

- **Every function agrees with an independent reference.** Four new test files (`x1c_zbasics`, `x1c_zbichain`, `x1c_zbigcd`, `x1c_zbisqfree`) and a bivariate referee (`tests/support/bivariate.rs`: values at integer points from X1b's J·Hbez referee, interpolated exactly over Q; itself checked against the Sylvester matrix over Z[x] by Bareiss with exact division). Details in the specification's X1c evidence.
- **Drops and guards planted where they bite:** a leading coefficient vanishing at the first grid point of the first prime each computation takes (the resultant, the chains, the discriminant chain, a truncation, the gcd); unlucky points and primes for the gcd; bad points and primes for the split.
- **The same bits everywhere:** the X1c replay (`rg_x1c_digest`, 200 rounds) gives `1f0a9128e5fa92c7` natively for both digit sizes and in both WebAssembly builds; X1a's and X1b's digests unchanged.
- **Planted faults:** 61 of 61 caught on the final code (58 by the tests, 1 by the replay only, 2 by runs that do not end).
- **The one full run:** `npm run test:rust-core`, 23 of 23 steps, 716 test results pass, none fail.
- **Static checks:** license headers (2,687 files), file sizes (2,387), memory protocol, `git diff --check`.

## Decided by measurement (Chrome 158 SIMD; `x1c-measurements.md`)

- **Route A kept** for the square-free split: at least as fast as route B everywhere (degree 24, 64-bit coefficients: 28.3 against 36.7 ms; Firefox 159 agrees), and only A gives multiplicities. Route B stays outside the crate.
- **Tiles kept:** 4.4–5.7× faster per prime than scalar chains at degrees 10 to 40.

| End to end, Chrome SIMD, dense curves | Res_y(F, F_y) | every sRes_j(F, F_y) | gcd(F·G, F·H) |
| --- | --- | --- | --- |
| degree 15, 10-bit | 4.6 ms | 5.6 ms | 2.1 ms |
| degree 15, 2,048-bit (GeoTop's Table D.7 size) | 509 ms | 1,274 ms | 233 ms |
| degree 30, 16-bit | 57.5 ms | 81.8 ms | 20.5 ms |
| degree 30, 256-bit | 699 ms | 1,541 ms | 167 ms |

## What was found on the way

- **A missing proof condition in X1b's rational reconstruction** (planted faults): a fraction stands for its residue only when its denominator is a unit modulo M; `zgcd::numerators` now refuses the others. The reconstructed gcd candidates' norm proofs (X1b's and X1c's) needed it. No input had shown it; digests unchanged.
- **A per-index degree bound for subresultants over total degrees**, `(p − j)(q − j) − (p − m)(q − n)`, derived and checked on 544 cases; the assignment bound (round 4, checked) is never above it and is what the code uses up to 160 rows.
- **The chain at degree drops** (checked by computation): both leading coefficients vanishing gives zero; only `Q` dropping is BPR p. 317's formula without a sign (the outside reply's sign is wrong); only `P` dropping has a sign derived here. Kept for the record; the coset rule stays.
- **The whole chain costs about 2.5× the resultant** at large coefficients: every index is recombined with the primes of the largest minor. Primes per index would save an estimated 20–30%: a candidate for later, not built.
- **The fault harness itself:** an interrupted run had left a fault whose text contains the original, which the pattern check could not see; the next run tested a broken baseline. The harness now checks the clean code before planting anything.

## Not done here

- Primes per index for the whole chain (above).
- X2 (one curve's topology), X4 (two curves), X5: their own gates.
