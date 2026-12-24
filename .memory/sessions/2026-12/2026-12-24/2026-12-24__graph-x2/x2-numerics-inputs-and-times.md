# For the numerics session: X2's benchmark polynomials and the prototype's times (before N3)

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

Copy of the sheet handed to the numerics session through the owner on 2026-12-24 (`~/Downloads/x2-for-numerics/README.md` beside the 18 `.bin` files and `inputs.sha256`; the files themselves stay outside git, in `.task_tmp/graph-x2/x2-bench/web/inputs/`).

From: the Graphing session. To: the numerics session. Date: 2026-12-24. This answers `numerics-roadmap.md` §6: "Needed from Graphing, through the owner, before N3: the 18 benchmark polynomials … and the prototype's times for the cover and for each step of N4."

These are prototype figures, measured on Graphing's local benchmark (`.task_tmp/graph-x2/x2-bench/`, outside git). The machine was the owner's; Chrome 159.0.8154.112 and Firefox 159.0, SIMD WebAssembly build, one fresh instance per case. Native means a release build on the same machine.

## Contents

- `inputs/`: the 18 polynomials, one file each. Their checksums are in `inputs.sha256` (not in the repository).
- This sheet: the cover's times (§2) and each fixed-point step's times (§3).

## 1. File format

All little-endian:
1. a u32 holding the number of coefficients (degree + 1);
2. then, per coefficient from the constant term up, an i32 h with |h| = the number of 32-bit words and the sign of h = the sign of the coefficient;
3. followed by those |h| words, least significant first. Zero is h = 0 with no words.

Every polynomial is square-free with integer coefficients.

## 2. The root-radius filter's cover (Graeffe steps on balls, δ = 1/d²)

"Cover" is the whole cover: g Graeffe steps at the working precision, repeated with doubled precision until the hull is certified, plus the hull. "Graeffe" is the steps alone, native. "Filter total" adds the exact signs at the cut points and ANewDsc on what is left. All figures are from the benchmark run of 2026-12-23 (methods "annuli δ + bases"), before any work meter existed.

| Polynomial | Degree | Coefficient bits | Steps g | Final precision (bits) | Cover, native | Graeffe, native | Cover, Chrome | Cover, Firefox | Filter total, native | Filter total, Chrome |
|---|---|---|---|---|---|---|---|---|---|---|
| r10-16 | 90 | 335 | 16 | 128 | 49 ms | 49 ms | 70 ms | 78 ms | 68 ms | 109 ms |
| r15-2048 | 210 | 57,426 | 19 | 128 | 243 ms | 241 ms | 368 ms | 390 ms | 304 ms | 485 ms |
| r20-256 | 380 | 9,865 | 21 | 256 | 1.28 s | 1.27 s | 1.99 s | 2.17 s | 1.66 s | 2.91 s |
| **r30-16** | 870 | 1,177 | 23 | **512** | **10.38 s** | **9.76 s** | **15.30 s** | **17.26 s** | 15.44 s | 26.76 s |
| r30-256 | 870 | 15,108 | 23 | 256 | 7.67 s | 7.23 s | 10.96 s | 12.36 s | 10.44 s | 17.15 s |
| r30-2048 | 870 | 119,022 | 23 | 256 | 7.17 s | 7.01 s | 11.01 s | 11.98 s | 10.72 s | 19.09 s |
| n256-16384 | 256 | 16,384 | 19 | 128 | 360 ms | 357 ms | 569 ms | 598 ms | 405 ms | 663 ms |
| n512-8192 | 512 | 8,192 | 21 | 256 | 2.42 s | 2.42 s | 3.68 s | 4.02 s | 2.69 s | 4.29 s |
| n512-65536 | 512 | 65,536 | 21 | 256 | 2.34 s | 2.34 s | 3.55 s | 3.89 s | 3.33 s | 5.86 s |
| w128 | 128 | 721 | 17 | 512 | 171 ms | 168 ms | 263 ms | 293 ms | 174 ms | 270 ms |
| cheb128 | 128 | 159 | 17 | 512 | 164 ms | 162 ms | 249 ms | 274 ms | 708 ms | 1.32 s |
| m64-256 | 64 | 514 | 15 | 64 | 11 ms | 11 ms | 17 ms | 17 ms | 1.95 s | 5.74 s |
| m128-512odd | 128 | 1,025 | 17 | 64 | 36 ms | 36 ms | 52 ms | 56 ms | 45.0 s | 139.0 s |
| mpos64-128 | 64 | 257 | 15 | 64 | 10 ms | 10 ms | 17 ms | 17 ms | 97 ms | 229 ms |
| clus-sqrt2-8-400 | 16 | 411 | 11 | 256 | 2 ms | 2 ms | 8 ms | 4 ms | 17 ms | 43 ms |
| multiscale-24-600 | 24 | 7,552 | 12 | 64 | 3 ms | 3 ms | 5 ms | 4 ms | 3 ms | 7 ms |
| cusp-256 | 18 | 1,042 | 11 | 64 | 1 ms | 1 ms | 5 ms | 3 ms | 1 ms | 7 ms |
| cusp-2048 | 18 | 8,210 | 11 | 64 | 1 ms | 1 ms | 4 ms | 3 ms | 4 ms | 16 ms |

**About N3's target.** `numerics-roadmap.md` (N3) names the degree-870 cover at 7.1 s native, which is r30-2048 at 256 bits. The heaviest cover in the benchmark is **r30-16 at 512 bits: 10.4 s native, 15.3 s in Chrome**. Its precision doubled to 512 bits, the top of `Fixed`'s 8-word operands. Graphing suggests measuring N3 on both.

## 3. The fixed-point steps (N4), each timed alone

The input is r30-16 (degree 870, 1,177-bit coefficients), scaled to the working width in fractional bits. The steps are the prototype's own (`anewdsc.rs`): plain `BigInt` loops, classical shifts, no special kernels. Each was run once (the figures are large enough), and the meter's charges were included where the prototype's functions carry them, which costs little at these sizes. Native peak memory was 0.12 GB; Chrome's was 117 MB.

| Step | Width 66,000 bits: native | Chrome | Width 120,000 bits: native | Chrome | Setting |
|---|---|---|---|---|---|
| P at f bits (from the exact integers) | 2.0 ms | 2.1 ms | 0.8 ms | 3.7 ms | 871 coefficients |
| Taylor shift by a dyadic number | 497 ms | 1,138 ms | 866 ms | 1,805 ms | a with a 64-bit mantissa (about 0.618), classical |
| Taylor shift by a short δ | 586 ms | 1,432 ms | 1,113 ms | 2,514 ms | δ = 3/2¹², classical |
| Taylor shift by 1 | 313 ms | 622 ms | 568 ms | 1,102 ms | additions only |
| Scaling by wⁱ | 2.8 ms | 7.7 ms | 3.8 ms | 10.2 ms | w with a 20-bit mantissa |
| Möbius transform P_I to 2^−L | 832 ms | 1,825 ms | 1,467 ms | 3,041 ms | L = 64,235 and 118,235; working widths 66,954 and 120,954 bits; I of width w ≈ 7·10⁻⁴ |
| P(x) to 2^−L | 1.2 ms | 2.8 ms | 2.1 ms | 4.4 ms | x with a 64-bit mantissa |
| P′(x) to 2^−L | 1.2 ms | 2.7 ms | 2.1 ms | 4.4 ms | the same x |
| Node base P(a + x) at f bits | 493 ms | 1,155 ms | 864 ms | 1,822 ms | from the exact P |
| Child move of the base by a short δ | 621 ms | 1,560 ms | 1,114 ms | 2,681 ms | δ = 3/2¹² |
| Whole multipoint from the base | 1,893 ms | 4,451 ms | 3,471 ms | 8,067 ms | 871 points: one short shift, then Horner with small multipliers |

Notes:
- **Not in the prototype:** partial shifts that give only the first coefficients (N4 lists them). There are no figures for them.
- **Where X2 spends its time:** in the benchmark's real runs, the Möbius transform at the wide top nodes dominates the big curve polynomials. The multipoint evaluations dominate near tight clusters (m128-512odd: 66,000 fractional bits).
- **The prototype's code** is local on the owner's machine, readable if useful: `/home/ahmed/Documents/Calculator/.task_tmp/graph-x2/x2-bench/src/` (`annuli.rs` for the cover; `anewdsc.rs`, `n4_steps`, for §3). The harnesses that produced these figures are `examples/n4.rs` and `examples/big.rs`, with raw results in `results/`.

Questions go to the Graphing session through the owner.
