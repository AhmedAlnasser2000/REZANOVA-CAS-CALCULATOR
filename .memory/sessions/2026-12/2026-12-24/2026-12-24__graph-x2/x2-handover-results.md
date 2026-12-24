# X2: Dsc's hand-over (2026-12-24)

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

The owner chose Dsc first with a hand-over (`decisions.md`, 2026-12-24, "X2's methods"), the limit to be designed, measured and approved. This file holds the design study and the measurements behind his choice of equal turns (`decisions.md`, 2026-12-24, "Dsc's hand-over by equal turns"). The prototypes stay local and outside git (`.task_tmp/graph-x2/x2-bench/`: `src/meter.rs`, `examples/race.rs`, `examples/c0.rs`, results in `results/`).

## The limit: the filter's least possible work

The root-radius filter always runs its δ = 1/d² Graeffe steps at least once at its starting precision of 64 bits, so that work is a proved lower bound on the filter's total. It depends on the degree only:

| Degree | 16 | 64 | 128 | 210 | 380 | 512 | 870 |
|---|---|---|---|---|---|---|---|
| Least filter work, native | 0.5 ms | 6 ms | 37 ms | 123 ms | 422 ms | 767 ms | 2.3 s |

Every typed input finishes in Dsc before that point, 6 to 20 times inside it (`x2-benchmark-results.md`, typed table; for example the 8-bit sextic's special points: Dsc 296 µs, limit 1.8 ms; the product (x − 1)…(x − 20): 73 µs, limit 698 µs).

## Two designs (owner's dialog)

- **Stop Dsc at the limit**, the filter from scratch. No size-only limit fits both failure kinds: on close pairs the filter's root-radius pass is cheap and ANewDsc carries the cost (m64-256: pass 11 ms of 1.95 s), on high degree the pass is the cost (r30-2048: 7.2 s of 10.7 s). Predicted from the measured runs it was 15 to 20 times slower where Dsc would have finished just after the limit (m64-256 1.96 s against 0.13 s; the cluster test 18 ms against 0.9 ms), with no bound.
- **Equal turns after the limit** (chosen): both keep their progress, the first to finish answers. With both states kept, equal shares are optimal and give at most twice the faster method, deterministic or randomized (Kao, Ma, Sipser, Yin, "Optimal Constructions of Hybrid Algorithms", J. Algorithms 29 (1998) 142–164, arXiv cs/0101028, 18 pp. read in full; the λ = w case, p. 2, citing Azar, Broder, Manasse, SODA 1993). Running Dsc alone up to the limit keeps the bound, because the filter's first units are owed anyway.

## The work meter

Turns are counted in work, never time, so every engine stops at the same points and gives the same answer. The prototype's meter charges every heavy operation of Dsc, the filter and ANewDsc from operand sizes in 64-bit words. Unit: one word of addition (0.733 ns natively). Figures measured on `rezanova-bigint` and adjusted to the isolators' loops:
- 21 units per operation;
- additions 1.15 units per word, shifts 3/4;
- products 0.9 per word pair up to 16 words, then a table of balanced products to 2²¹ words (each doubling above 2¹⁶ words costs 2.2 to 2.7 times more);
- X1's Kronecker product with its result-sized slots and log₂-level packing. The first meter missed both, undercharging Dsc's divide-and-conquer shifts up to 15 times.

After calibration both methods run at 0.4–0.9 ns per unit natively. In WebAssembly big products are relatively slower, so the native-calibrated meter undercharges Dsc about 1.2–1.3 times there. The figures are set again in X2's gate, from the numerics crate's own operations.

## Measurements (each case: the filter in full and Dsc capped at the filter's work, metered; the turns computed exactly from both logs; every answer checked)

Ratio = turns ÷ the faster method alone (metered runs). Native: release build. Chrome 159.0.8154.112 and Firefox 159.0, SIMD build, one fresh instance per case.

| Polynomial | Degree | Finishes first | Native: turns / faster alone | Ratio | Chrome: turns | Ratio | Firefox: turns | Ratio |
|---|---|---|---|---|---|---|---|---|
| r10-16 | 90 | Dsc alone (before the turns) | 7.2 ms / 7.2 ms | 1.00 | 12.9 ms | 1.00 | 16.8 ms | 1.00 |
| cusp-256 | 18 | Dsc alone (before the turns) | 200 µs / 200 µs | 1.00 | 820 µs | 1.00 | 520 µs | 1.00 |
| cusp-2048 | 18 | Dsc alone (before the turns) | 500 µs / 500 µs | 1.00 | 1.7 ms | 1.00 | 1.9 ms | 1.00 |
| clus-sqrt2-8-400 | 16 | Dsc | 2.4 ms / 1.2 ms | 2.00 | 5.7 ms | 2.50 | 5.7 ms | 2.70 |
| multiscale-24-600 | 24 | filter | 4.4 ms / 2.0 ms | 2.20 | 11.9 ms | 2.10 | 14.3 ms | 2.86 |
| w128 | 128 | Dsc | 114.3 ms / 63.3 ms | 1.81 | 221.1 ms | 1.63 | 249.6 ms | 1.48 |
| cheb128 | 128 | Dsc | 213.4 ms / 121.0 ms | 1.76 | 368.0 ms | 1.55 | 442.0 ms | 1.47 |
| m64-256 | 64 | Dsc | 253.3 ms / 125.7 ms | 2.02 | 587.9 ms | 2.33 | 974.2 ms | 1.63 |
| mpos64-128 | 64 | filter | 189.1 ms / 90.9 ms | 2.08 | 420.3 ms | 1.88 | 709.3 ms | 2.76 |
| r15-2048 | 210 | filter | 516.2 ms / 331.0 ms | 1.56 | 653.0 ms | 1.34 | 836.0 ms | 1.41 |
| n256-16384 | 256 | filter | 838.0 ms / 462.0 ms | 1.81 | 1.11 s | 1.71 | 1.40 s | 1.87 |
| r20-256 | 380 | filter | 3.61 s / 1.85 s | 1.94 | 4.58 s | 1.56 | 5.96 s | 1.62 |
| n512-8192 | 512 | Dsc | 3.86 s / 1.82 s | 2.12 | 4.91 s | 2.31 | 5.96 s | 2.04 |
| n512-65536 | 512 | filter | 6.24 s / 3.74 s | 1.67 | 8.41 s | 1.41 | 11.08 s | 1.40 |
| r30-16 | 870 | Dsc | 10.35 s / 5.02 s | 2.06 | 11.90 s | 2.35 | 14.58 s | 2.15 |
| r30-256 | 870 | filter | 21.81 s / 11.55 s | 1.89 | 24.61 s | 1.39 | 33.12 s | 1.39 |
| r30-2048 | 870 | filter | 21.89 s / 11.77 s | 1.86 | 24.16 s | 1.25 | 33.41 s | 1.22 |
| m128-512odd | 128 | filter | 80.77 s / 46.02 s | 1.75 | 182.64 s | 1.32 | 218.19 s | 1.40 |

Every answer passed its check in every engine (natively and in the browsers: sign change and disjointness of the intervals). Largest browser memory 245 MB (r30-2048, Chrome).

## What the user sees

- Typed input: no change from Dsc alone (it finishes before the turns start).
- Stress inputs: about twice the faster method at most, natively (worst 2.2, on a 2 ms case; 2.12 on cases of a second or more). In the browsers the native-calibrated meter fits less well: Chrome worst 2.5 (a 6 ms case), 2.35 on longer cases; Firefox worst 2.86 (a 14 ms case), 2.76 on mpos64-128 (0.7 s), 2.15 on cases of a second or more. The proved factor 2 holds in work units; in time it moves by the meter's fit to each engine. Open for X2's gate: set the meter's figures in Chrome, the deciding engine, from the numerics crate's operations.
- Memory: the two methods' states live together during the turns. In the harness, which runs them one after the other, the largest case peaked at 0.22 GB native and 245 MB in Chrome. With both states live at once, about 0.3 GB at most.
