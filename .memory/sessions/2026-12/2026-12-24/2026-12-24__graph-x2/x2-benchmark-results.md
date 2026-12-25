# X2 benchmark: results (2026-12-16 to 2026-12-24)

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

The X2 benchmark measured the candidate methods for X2 on 18 test polynomials. It ran natively, in Chrome 159 and in Firefox 159, before the owner chose X2's methods (`.memory/decisions.md`, 2026-12-16 and 2026-12-24). The prototypes are local and outside git: `.task_tmp/graph-x2/x2-bench/` (crate `x2bench`, linked to X1's crates), until an X2 gate is launched.

Methods measured:
- Dsc: Descartes with bisection.
- NewDsc: exact, with Newton steps.
- ANewDsc: approximate arithmetic. Three variants: full, probe, and probe with node bases.
- The root-radius filter ("annuli"): adaptive, δ = 1/d², and δ = 1/d² with bases, each feeding ANewDsc.
- Refinement: EQIR, AQIR and Newton bracketing.
- The sign of a polynomial at a root: the cascade against Sturm–Habicht.

Engines: Chrome 159.0.8154.112 (SIMD build, deciding), Firefox 159.0 (SIMD), native (release). Every isolation result passed its check (browser: sign change + disjointness; native: PmV count or gap certificate). Peak browser memory 78 MB.

## Isolation, Chrome (deciding)

| Polynomial | Dsc | ANewDsc + bases | Annuli adaptive | Annuli δ + bases | Fastest |
|---|---|---|---|---|---|
| r10-16 | 15 ms | 236 ms | 81 ms | 109 ms | Dsc |
| r15-2048 | — | — | 885 ms | 485 ms | Annuli δ + bases |
| r20-256 | 3.8 s | — | 8.3 s | 2.9 s | Annuli δ + bases |
| r30-16 | 5.2 s | — | 72.2 s | 26.8 s | Dsc |
| r30-256 | 18.6 s | — | 67.4 s | 17.2 s | Annuli δ + bases |
| r30-2048 | — | — | — | 19.1 s | Annuli δ + bases |
| n256-16384 | 1.2 s | 1.7 s | 1.6 s | 663 ms | Annuli δ + bases |
| n512-8192 | 2.1 s | 14.0 s | 8.8 s | 4.3 s | Dsc |
| n512-65536 | — | 4.0 s | 1.7 s | 5.9 s | Annuli adaptive |
| w128 | 137 ms | — | — | 270 ms | Dsc |
| cheb128 | 244 ms | 3.9 s | 4.1 s | 1.3 s | Dsc |
| m64-256 | 255 ms | 3.6 s | — | 5.7 s | Dsc |
| m128-512odd | — | 129.1 s | — | 139.0 s | ANewDsc + bases |
| mpos64-128 | — | 501 ms | 419 ms | 229 ms | Annuli δ + bases |
| clus-sqrt2-8-400 | 4 ms | 29 ms | 62 ms | 43 ms | Dsc |
| multiscale-24-600 | 286 ms | — | 7 ms | 7 ms | Annuli δ + bases |
| cusp-256 | 1 ms | 15 ms | 10 ms | 7 ms | Dsc |
| cusp-2048 | 2 ms | 107 ms | 17 ms | 16 ms | Dsc |

— = not run in the browser (the list is kept locally in `.task_tmp/graph-x2/x2-bench/results/browser-dropped.txt`: ≥ 4× the best natively and ≥ 1 s, or cannot finish).

## Isolation, native (all 8 methods; methods 4 and 7 after the close-pair fix)

| Polynomial | Dsc | NewDsc | ANewDsc | ANewDsc probe | ANewDsc + bases | Annuli adaptive | Annuli δ | Annuli δ + bases |
|---|---|---|---|---|---|---|---|---|
| r10-16 | 6 ms | 19 ms | 177 ms | 122 ms | 129 ms | 38 ms | 58 ms | 68 ms |
| r15-2048 | 5.8 s | 16.6 s | 1.4 s | 1.3 s | 1.3 s | 482 ms | 296 ms | 304 ms |
| r20-256 | 4.0 s | 10.5 s | 10.4 s | 7.2 s | 7.1 s | 4.0 s | 1.6 s | 1.7 s |
| r30-16 | 5.3 s | 16.5 s | 74.0 s | 67.5 s | 67.0 s | 32.9 s | 15.1 s | 15.4 s |
| r30-256 | 28.0 s | 85.2 s | 70.9 s | 67.0 s | 66.2 s | 31.5 s | 10.5 s | 10.4 s |
| r30-2048 | 371.5 s | 937.0 s | 70.7 s | 66.4 s | 69.0 s | 45.0 s | 10.2 s | 10.7 s |
| n256-16384 | 967 ms | 2.3 s | 943 ms | 903 ms | 860 ms | 866 ms | 402 ms | 405 ms |
| n512-8192 | 1.8 s | 4.9 s | 6.4 s | 6.0 s | 6.3 s | 3.9 s | 2.6 s | 2.7 s |
| n512-65536 | 9.8 s | 26.9 s | 1.9 s | 1.9 s | 1.9 s | 876 ms | 3.3 s | 3.3 s |
| w128 | 61 ms | 183 ms | 5.7 s | 3.3 s | 3.3 s | 2.6 s | 170 ms | 174 ms |
| cheb128 | 113 ms | 404 ms | 10.1 s | 2.4 s | 2.0 s | 2.4 s | 744 ms | 708 ms |
| m64-256 | 130 ms | 1.8 s | 5.9 s | 4.6 s | 1.2 s | 9.7 s | 9.7 s | 2.0 s |
| m128-512odd | stopped | stopped | stopped | stopped | 44.9 s | stopped | stopped | 45.0 s |
| mpos64-128 | 34.6 s | 1.5 s | 328 ms | 286 ms | 178 ms | 148 ms | 159 ms | 96 ms |
| clus-sqrt2-8-400 | 1 ms | 1 ms | 27 ms | 27 ms | 16 ms | 31 ms | 32 ms | 17 ms |
| multiscale-24-600 | 138 ms | 66 ms | 4.0 s | 3.6 s | 3.6 s | 2 ms | 2 ms | 3 ms |
| cusp-256 | 0 ms | 0 ms | 7 ms | 6 ms | 4 ms | 2 ms | 1 ms | 1 ms |
| cusp-2048 | 0 ms | 2 ms | 111 ms | 65 ms | 53 ms | 5 ms | 4 ms | 4 ms |

m128-512odd: Dsc stopped at ~90 s (needs ~33,000 halvings), NewDsc at 208 s (0.97 GB, growing), the methods without bases not run (same slow step, > 10 min). r30-2048 Dsc 372 s and NewDsc 937 s are native only.

## Firefox against Chrome

Median Firefox/Chrome time 1.17 (range 0.51–2.41); one leader change (multiscale-24-600: 7.4 vs 5.5 ms, the two annuli variants tie). Largest case r30-2048: Chrome 19.1 s, Firefox 26.6 s.

## Refinement (Chrome / Firefox, ms; native checked every interval: width, inside, sign change — 0 bad)

| Polynomial | 64 bits EQIR | 64 bits Newton | 512 bits EQIR | 512 bits Newton | 4,096 bits Newton | 32,768 bits Newton |
|---|---|---|---|---|---|---|
| r10-16 | 2 / 2 | 1 / 2 | 8 / 9 | 4 / 4 | 36 / 37 | 837 / 850 |
| cheb128 | 104 / 121 | 617 / 723 | 377 / 433 | 719 / 864 | 2244 / 2417 | 41987 / 42262 |
| w128 | 119 / 156 | 104 / 140 | 561 / 638 | 228 / 290 | 2752 / 2996 | 39666 / 43631 |
| r15-2048 | 137 / 202 | 10 / 13 | 285 / 378 | 24 / 29 | 212 / 231 | 4743 / 4743 |
| m64-256 | 7 / 7 | 1 / 1 | 10 / 11 | 2 / 2 | 25 / 26 | 976 / 1003 |

Native (all three methods, results/native-full-refine.txt): Newton bracketing fastest everywhere except low precision on cheb128 (EQIR 59 ms vs 374 at 64 bits); AQIR never fastest.

## Sign of Q at the roots of P (cascade batch, Chrome / Firefox, ms)

| Degree | τ 32 | τ 256 | τ 1024 |
|---|---|---|---|
| 4 | 2.5 / 0.7 | 4.3 / 2.6 | 10.9 / 8.6 |
| 8 | 2.4 / 1.1 | 4.7 / 2.8 | 11.5 / 9.3 |
| 16 | 2.9 / 1.5 | 4.9 / 3.2 | 10.5 / 14.0 |
| 32 | 3.3 / 2.4 | 5.6 / 5.3 | 12.2 / 13.1 |
| 64 | 7.6 / 7.4 | 9.4 / 9.7 | 18.3 / 21.5 |

Near-miss (Q within 2^−4000 of zero at a root): degree 16 78 ms, degree 32 321 ms (Chrome). Native, per root: cascade 0.05–1.0 ms against Sturm–Habicht 0.3 ms (degree 4, τ 32) to 2,447 ms (degree 64, τ 1024); batch 1.1 ms vs 9,941 ms at the largest size. No disagreement anywhere (kept locally in `.task_tmp/graph-x2/x2-bench/results/`). Sturm–Habicht was not run in the browser: it loses at every size natively.

## Fixes and harness changes during the run

- ANewDsc close-pair fix (default in methods 4 and 7): the base follows the node; base-driven admissible search (the prototype notes, `.task_tmp/graph-x2/x2-bench/NOTES.md`, 2026-12-23). m128-512odd > 560 s → 45 s native, 129 s Chrome; m64-256 3.5 → 1.2 s native.
- Harness waste removed: referee count and gap certificate once per polynomial; Sturm–Habicht per-call cost on two roots.
- Browser run trimmed by the owner's rule (drop what cannot change anything): 230 → 90 tasks + 13 Dsc tasks.


## Typed input (native, every result checked; `examples/typed.rs`)

The 18 benchmark polynomials are stress tests (degree 90 to 870, up to 119,000-bit numbers, pairs 2^−33,000 apart). What people type is far smaller:

| Input | Degree | Bits | Roots | Dsc | Filter δ + bases | ANewDsc + bases |
|---|---|---|---|---|---|---|
| y = x⁵ − 3x + 1 | 5 | 2 | 3 | 1 µs | 53 µs | 64 µs |
| y = (x − 1)(x − 2)…(x − 20) | 20 | 64 | 20 | 75 µs | 879 µs | 9.6 ms |
| y = T₁₀(x) (Chebyshev) | 10 | 11 | 10 | 7 µs | 428 µs | 1.4 ms |
| y = degree 8, 8-bit coefficients | 8 | 8 | 2 | under 1 µs | 114 µs | 154 µs |
| special points of a conic, 4-bit | 2 | 5 | 0 | under 1 µs | 12 µs | 10 µs |
| special points of a cubic, 4-bit | 6 | 17 | 4 | 3 µs | 80 µs | 227 µs |
| special points of a quartic, 4-bit | 12 | 26 | 2 | 10 µs | 393 µs | 1.0 ms |
| special points of a quartic, 8-bit | 12 | 56 | 4 | 30 µs | 541 µs | 1.1 ms |
| special points of a sextic, 4-bit | 30 | 53 | 4 | 200 µs | 2.7 ms | 6.7 ms |
| special points of a sextic, 8-bit | 30 | 92 | 0 | 304 µs | 2.8 ms | 5.8 ms |
| near-cusp curve (slider), 16-bit | 18 | 82 | 2 | 60 µs | 758 µs | 1.9 ms |
| near-cusp curve (slider), 64-bit | 18 | 274 | 2 | 66 µs | 766 µs | 3.0 ms |
| two cubics meet, 4-bit | 9 | 25 | 3 | 4 µs | 214 µs | 504 µs |
| two quartics meet, 8-bit | 16 | 66 | 2 | 45 µs | 607 µs | 1.4 ms |

This is why the owner chose Dsc first with a hand-over (decisions, 2026-12-24).
