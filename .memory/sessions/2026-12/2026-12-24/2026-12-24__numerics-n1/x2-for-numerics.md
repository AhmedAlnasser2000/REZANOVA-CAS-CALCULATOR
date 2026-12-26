<!-- From the Graphing session, brought by the owner on 2026-12-24, unchanged. The 18 polynomials (22 MB) are not in the repository: they are on the owner's computer. Checksums at the end. -->
# For the numerics session: X2's benchmark polynomials and the prototype's times (before N3)

From: the Graphing session. To: the numerics session. Date: 2026-12-24. This answers `numerics-roadmap.md` §6: "Needed from Graphing, through the owner, before N3: the 18 benchmark polynomials … and the prototype's times for the cover and for each step of N4."

These are prototype figures, measured on Graphing's local benchmark (`.task_tmp/graph-x2/x2-bench/`, outside git). The machine was the owner's; Chrome 159.0.8154.112 and Firefox 159.0, SIMD WebAssembly build, one fresh instance per case. Native means a release build on the same machine.

## Contents

- `inputs/`: the 18 polynomials, one file each. Their checksums are in `inputs.sha256`.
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

## Checksums (`inputs.sha256`)

```
114b2acd6934757f46ec321e9826f1f78bbaf26eefc8ebc3bdb4e0636e922c32  cheb128.bin
590b626f6b979e2bb782b3534c2f30d40bb5768bfe2a53606cdee72294f44b9c  clus-sqrt2-8-400.bin
8f0b76fbe60627b980314b3e76dda27e8784cbdfa6c0d35d1d1b235e98fd4fae  cusp-2048.bin
b5df2ac9579ea3d8b0ec40cb9b1b089f39118ee16ec93a333fd878685e45ca7e  cusp-256.bin
06859748f5798d8e6013db69403b542a08cbc6b53fc61be4b5ad4d0c98259bc9  m128-512odd.bin
7519bfe4980a650e80f5795085f4d4044d91df469601897a5d8f1ba936bb1438  m64-256.bin
24f645e828156ade532a8ef9dc051a75f2fe91f0c822d2175eb402ca86a9964e  mpos64-128.bin
6d701898ba996dcc3e9148edd90d5d5c7bdfd97b2ff38e64c5828c687cf82200  multiscale-24-600.bin
a03ff608d478d14041849ec7377a04084bd7222ceefaa78f444186d3f63cf686  n256-16384.bin
50ee48956b934e2d3a17fd3764f88c4f9df1e93427b3423af182004267d62a2e  n512-65536.bin
2c8b8f4c8ae63acbf08055df011e541c48be3c4191a10c08cf0fb80aca73d057  n512-8192.bin
d53d09591a620a96568ee2809f1bb98bff6f7b6cab101565ef1f030620e799b6  r10-16.bin
2535e5d325595d3bb1118a36be66710eb38e47dbbf32d200a167cca2b5948768  r15-2048.bin
c049d76f43de78ed2f2ab66a384664aeaea2fa86982a6856ec5c9ba26074d736  r20-256.bin
d15e9644ea099e8f08ebf5816885e76fd91b4d4e686a0242387da7483f0d71bd  r30-16.bin
aca0b6198ce2bc0b14372fbc5678b7ad66127393bbdf4a0c7690608b2ca6b36f  r30-2048.bin
4670c11f648ac21931c28fd9ca35664eef2ed005c2a8073f27038243ab1a5ca7  r30-256.bin
755164392c859f505e1d2fdf1d658566a8eac9158ad67681d4f5c63b15ee0b0e  w128.bin
```
