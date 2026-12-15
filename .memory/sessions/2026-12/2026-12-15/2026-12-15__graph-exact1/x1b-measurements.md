# X1b measurements (working record; outside-git crate `.task_tmp/graph-x1/x1b-measure/`)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. Fast gcd and resultant per prime (31-bit Fourier prime; gcd of a and a′, resultant of two random polynomials)

Milliseconds per call, best of 5. Every method gives the same values (0 mismatches in every run).

Native (this machine), after the classical base below k = 128, transform-domain 2 × 2 products, pointwise base up to 32:

| degree | gcd: classical / half-gcd / interpolant | resultant: classical / half-gcd |
| --- | --- | --- |
| 870 | 0.480 / 1.178 / 1.164 | 0.379 / 1.177 |
| 1560 | 1.356 / 2.354 / 2.457 | 1.096 / 2.328 |
| 3000 | 4.532 / 5.416 / 5.046 | 3.763 / 5.357 |

Chrome 158 SIMD (the deciding engine):

| degree | gcd: classical / half-gcd / interpolant | resultant: classical / half-gcd |
| --- | --- | --- |
| 870 | 0.474 / 1.047 / 1.233 | 0.459 / 1.088 |
| 1560 | 1.367 / 2.032 / 2.528 | 1.358 / 2.066 |
| 3000 | 4.669 / 4.496 / 4.554 | 4.755 / 4.508 |
| 6000 | 18.065 / 10.089 / 10.007 | 18.504 / 10.151 |

Steps so far: naive half-gcd 2.95 ms at 870 → classical base and unpadded truncation 1.88 → transform-domain 2 × 2 products 1.28 (native). Still to apply: middle products in the half-gcd's residual step (van der Hoeven 2022), the evaluated-representation interpolant bases (Eval-IntBasis2, Neiger–Safey El Din–Tran 2026 §5.3), then the crossovers are set from Chrome's figures.

## 2. After the owner's "keep optimizing Eval first" and "rewrite the TFT now" (2026-12-15)

- The middle product in the half-gcd (van der Hoeven 2022): half-gcd at 870 native 1.18 → 0.93 ms; Chrome 3,000: 4.50 → 4.16.
- Eval-IntBasis2 built (Neiger–Safey El Din–Tran §5.3, mirrored for aligned blocks), then: cached truncated-transform contexts
  (native 3,000: 20.3 → 6.2 ms); aligned-block evaluation and the §5.4 determinant and relation shortcuts (no gain until the TFT
  was rewritten); the TFT rewritten after van der Hoeven 2004 (inverse of 2,049 values 38.7 → 26.2 µs, now below a full 4,096
  transform at 31.6) with four-lane rows in the SIMD build (bits unchanged: the X1a replay digest is the same in every build);
  the kept column reused past the basis's range; the determinant constant per aligned block (native 3,000: 5.88 → 5.37 ms).
- Work counted at degree 3,000 (temporary counters, removed): Eval does about a third of PM's transform work (NTT 1.14 M + TFT
  0.68 M units against PM's 5.1 M), yet runs slower — the time is outside the transforms (rescaling and refolding on unaligned
  evaluation blocks, small allocations in the pointwise base steps).

## 3. After the owner's "restructure Eval now" (2026-12-15)

- Eval-IntBasis2 restructured: Lemma 18's evaluation in two pieces (the reversal identity on inverse-root twiddles for the
  unaligned head, an aligned transform for the rest) and an allocation-free pointwise base, shared with PM-IntBasis2.
- The pointwise base size, Chrome 158 SIMD, gcd ms at 3,000 / 6,000 (classical in the same run for scale, noise 2–4 %):

| base up to | PM-IntBasis2 | Eval-IntBasis2 | classical |
| --- | --- | --- | --- |
| 8 | 3.544 / 7.869 | 6.060 / 12.618 | 4.672 / 18.081 |
| 16 | 3.406 / 7.689 | 4.954 / 10.739 | 4.686 / 18.069 |
| 32 | 3.565 / 7.925 | 4.680 / 9.955 | 4.675 / 18.057 |
| 64 | 4.079 / 8.990 | 4.949 / 10.425 | — |
| 128 | 5.312 / 11.396 | 6.051 / 12.748 | — |

  Kept: 16 for PM-IntBasis2 (`POINTWISE_UP_TO`), 32 for Eval-IntBasis2 (`EVAL_POINTWISE_UP_TO`).

Milliseconds per call, best of 5, every method the same values. Columns: gcd classical / half-gcd / PM-IntBasis2 /
Eval-IntBasis2 | resultant classical / half-gcd.

Chrome 158 SIMD (the deciding engine; the graph kernel runs only as WebAssembly):

| degree | gcd | resultant |
| --- | --- | --- |
| 870 | 0.474 / 0.899 / 0.794 / 1.149 | 0.453 / 0.947 |
| 1560 | 1.367 / 1.874 / 1.657 / 2.317 | 1.327 / 1.889 |
| 1700 | 1.642 / 2.064 / 1.795 / 2.478 | 1.613 / 2.102 |
| 1800 | 1.823 / 2.173 / 1.907 / 2.633 | 1.816 / 2.225 |
| 1900 | 2.019 / 2.293 / 1.986 / 2.778 | 2.026 / 2.348 |
| 2000 | 2.174 / 2.369 / 2.043 / 2.833 | 2.143 / 2.439 |
| 2300 | 2.825 / 3.032 / 2.725 / 3.780 | 2.788 / 3.003 |
| 2500 | 3.372 / 3.244 / 2.958 / 4.103 | 3.328 / 3.281 |
| 2800 | 4.182 / 4.017 / 3.276 / 4.482 | 4.154 / 4.011 |
| 3000 | 4.681 / 4.193 / 3.424 / 4.692 | 4.654 / 4.158 |
| 6000 | 18.072 / 9.382 / 7.717 / 9.963 | 18.056 / 9.385 |

Firefox (Playwright's) SIMD:

| degree | gcd | resultant |
| --- | --- | --- |
| 870 | 0.503 / 0.969 / 0.865 / 1.297 | 0.537 / 1.029 |
| 1560 | 1.444 / 2.011 / 1.805 / 2.590 | 1.586 / 2.047 |
| 1900 | 2.080 / 2.436 / 2.137 / 3.052 | 2.314 / 2.512 |
| 2300 | 2.976 / 3.265 / 2.947 / 4.244 | 3.314 / 3.240 |
| 2500 | 3.481 / 3.425 / 3.165 / 4.511 | 3.908 / 3.488 |
| 3000 | 4.913 / 4.499 / 3.710 / 5.237 | 5.553 / 4.494 |
| 4000 | 8.510 / 5.645 / 5.005 / 6.793 | 9.685 / 5.810 |
| 6000 | 18.850 / 10.025 / 8.355 / 11.122 | 21.440 / 10.113 |

Native (this machine, scalar: no four-lane rows; reported, not deciding):

| degree | gcd | resultant |
| --- | --- | --- |
| 870 | 0.491 / 0.943 / 1.032 / 1.161 | 0.386 / 0.942 |
| 1560 | 1.387 / 2.102 / 2.215 / 2.318 | 1.124 / 2.079 |
| 2000 | 2.182 / 2.487 / 2.691 / 2.845 | 1.769 / 2.504 |
| 2500 | 3.292 / 3.891 / 3.944 / 4.083 | 2.699 / 3.774 |
| 3000 | 4.622 / 4.875 / 4.616 / 4.757 | 3.824 / 4.797 |
| 4000 | 7.973 / 5.793 / 6.160 / 6.119 | 6.678 / 5.802 |
| 6000 | 17.583 / 11.436 / 10.413 / 10.136 | 14.926 / 11.269 |

Crossovers: the gcd's fastest route above classical is PM-IntBasis2 in both browsers (Chrome from 1,900, Firefox from
2,300; natively PM only draws level with classical at 3,000, the half-gcd leads at 4,000 and Eval at 6,000). The resultant's half-gcd beats classical from 2,500 in
Chrome, 2,300 in Firefox, between 3,000 and 4,000 natively. Eval-IntBasis2 is slower than PM-IntBasis2 in every browser
at every degree (Chrome 3,000: 4.69 against 3.42).

## 4. Wired: PM-IntBasis2 for the gcd and Yun from 1,900, the half-gcd for resultants from 2,500 (owner, 2026-12-15)

- Eval-IntBasis2 removed from the crate (copy in `.task_tmp/graph-x1/eval-intbasis2/`); the half-gcd's unwired gcd removed.
- PM-IntBasis2's `g = a/(a/g)` now by a fast exact quotient (`Fourier::quotient`: the top `deg g + 1` coefficients,
  `rev(q) = rev(a)·rev(a/g)^{−1} mod x^{deg g + 1}`, Newton's inversion with the cyclic wrap-around, MCA Alg. 9.3);
  before, a schoolbook division cost `deg g · deg a`, quadratic for the large gcds inside Yun.
- Columns: gcd classical / half-gcd / PM-IntBasis2 (with cofactors) / classical with cofactors | resultant classical /
  half-gcd | Yun classical (X1a's) / routed, on `u·v²·w³` of degree about `n` (`deg u = n/2`, `deg v = n/8`,
  `deg w = n/12`). Every method the same values (0 mismatches).

Chrome 158 SIMD:

| degree | gcd | resultant | Yun |
| --- | --- | --- | --- |
| 1000 | 0.604 / 1.047 / 0.884 / 0.608 | 0.583 / 1.078 | 1.023 / 0.885 |
| 1900 | 1.974 / 2.232 / 1.943 / 1.983 | 1.967 / 2.290 | 3.426 / 2.714 |
| 2500 | 3.307 / 3.213 / 2.899 / 3.317 | 3.275 / 3.211 | 5.821 / 4.185 |
| 3000 | 4.677 / 4.106 / 3.399 / 4.686 | 4.655 / 4.132 | 8.292 / 7.005 |
| 4000 | 8.136 / 5.208 / 4.584 / 8.143 | 8.200 / 5.326 | 14.495 / 9.968 |
| 6000 | 18.084 / 9.316 / 7.683 / 18.124 | 18.041 / 9.331 | 32.367 / 16.107 |

Firefox SIMD:

| degree | gcd | resultant | Yun |
| --- | --- | --- | --- |
| 1000 | 0.642 / 1.141 / 0.976 / 0.646 | 0.694 / 1.184 | 1.083 / 0.937 |
| 1900 | 2.085 / 2.421 / 2.128 / 2.093 | 2.321 / 2.502 | 3.625 / 2.841 |
| 2500 | 3.474 / 3.454 / 3.154 / 3.484 | 3.892 / 3.489 | 6.118 / 4.487 |
| 3000 | 4.908 / 4.401 / 3.696 / 4.924 | 5.542 / 4.479 | 8.703 / 7.515 |
| 4000 | 8.513 / 5.628 / 4.985 / 8.528 | 9.753 / 5.806 | 15.230 / 10.680 |
| 6000 | 18.860 / 9.952 / 8.332 / 18.890 | 21.590 / 10.078 | 33.820 / 17.220 |

Native (scalar; reported, not deciding): Yun classical / routed 1.029 / 0.996 at 1,000, 3.375 / 2.899 at 1,900, 8.060 /
9.961 at 3,000, 31.196 / 23.039 at 6,000 (natively PM only draws level with classical near 3,000).

Findings: the classical gcd's cofactors cost nothing measurable (the generic gcd is 1), so the crossover found for the gcd
alone holds for the gcd with cofactors. Routed Yun is faster in both browsers at every degree measured — below 1,900 from
the fast quotient alone (Chrome 1,000: 1.02 → 0.89 ms), 2.0× at 6,000.

## 5. Measurement 3, the square-free close (plan: the fastest proof is kept)

Input: `g = A·B·C²` with `deg A = deg B = 210`, `deg C = 225` (degree 870, the shape of `Disc(F₁F₂) = Disc F₁·Disc F₂·
Res(F₁, F₂)²` for two degree-15 curves), random factors of the given size; at 30,000 bits per factor `g` has 120,000-bit
coefficients, the benchmark's largest `R`. Both closes give `G_1 = A·B`, `G_2 = C`; milliseconds per split.

Before the Garner fix (below):

| factor bits | Chrome 158 SIMD: norms / product | native: norms / product |
| --- | --- | --- |
| 64 | 37.3 / 22.4 | 34.6 / 18.7 |
| 1,024 | 892.4 / 420.9 | 620.2 / 331.3 |
| 8,192 | 18,588.5 / 7,657.1 | 7,988.5 / 4,049.5 |
| 30,000 | 56,337.9 / 25,182.3 | 22,113.8 / 12,894.6 |

The time went into `crt::combine`, which found `m·n` and `m⁻¹ mod n` again for every coefficient (8.0 ms each natively at
63,000-bit moduli, 7.0 s per round over 870 coefficients). Now `crt::Combine` finds them once per batch (Garner's step,
MCA §5.4) and ends with one conditional subtraction instead of a division by `m·n`:

| factor bits | Chrome 158 SIMD: norms / product | native: norms / product |
| --- | --- | --- |
| 64 | 29.8 / 17.8 | — |
| 1,024 | 595.6 / 326.8 | 523.9 / 295.6 |
| 8,192 | 8,443.1 / 4,528.5 | 5,243.8 / 3,180.6 |
| 30,000 | 25,393.8 / 15,028.1 | 13,308.9 / 10,261.4 |

Adopted: the product close (`Π G_i^i = f` over Z, formed once it holds modulo `2^31 − 1`). Both closes are bounded by
`b = lc(g)`: `w_i = b·G_i/lc(G_i)` has 120,000 bits (3,871 primes, 4,095 with the doubling batches), while the norm
condition needs about 240,000 (7,800). The norms close left the crate.

Where the product close's time goes at 30,000 bits (native, 4,095 primes): Yun 3.4 s (0.83 ms per prime at degree 870),
the reductions of `g` over the twelve rounds 2.0 s, the final exact product 3.2 s (Kronecker products of ~100-Mbit
integers in `rezanova-bigint`), the rest (reconstructions, Garner steps, the filter) about 1.7 s. Measurement 4 takes the
reductions.

## 6. Measurement 2, the gcd candidate (plan: the faster is kept), and the same choice in the square-free split

The gcd's candidate from γ-scaled CRT (Brown) or from rational reconstruction of the monic gcd (Kaltofen–Monagan 1999
§4, `rezanova-bigint`'s Lehmer `ext_gcd_until`), both closed by the same norm proof (with `γ = 1` for the second), and a
third way: both each round, the first proof wins. Measured on a copy of zgcd's loop (`.task_tmp/graph-x1/x1b-measure/
src/gcdcand.rs`), degree about 870, milliseconds (native also the primes spent):

| factor bits, input | native: scaled / rational / both | Chrome 158 SIMD: scaled / rational / both |
| --- | --- | --- |
| 1,024, (R, R′) with R = A·B·C² | 495 (511 p) / 275 (255 p) / 277 | 736 / 466 / 464 |
| 1,024, A·G, B·G | 114 (127 p) / 125 (127 p) / 112 | 144 / 169 / 143 |
| 1,024, A·G, B·G with lc A = lc B | 218 (255 p) / 119 (127 p) / 119 | 287 / 172 / 172 |
| 8,192, (R, R′) | 5,934 (4,095 p) / 3,767 (2,047 p) / 3,766 | 13,000 / 8,962 / 8,963 |
| 8,192, A·G, B·G | 1,171 (1,023 p) / 1,371 (1,023 p) / 1,175 | 2,264 / 2,878 / 2,266 |
| 8,192, A·G, B·G with lc A = lc B | 2,384 (2,047 p) / 1,402 (1,023 p) / 1,403 | 4,635 / 2,974 / 2,975 |

Adopted: both (zgcd tries the scaled proof, then the reconstruction, each round). Rational reconstruction halves the
primes whenever `γ` is large against `lc(g)` — `(R, R′)`, where `γ = lc R`, is X2's case.

The square-free split has the same choice (Gerhard's `b`-scaled `w_i` need about `Σ i·log‖G_i‖` bits, the monic `h_i`
by reconstruction about `2·max log‖G_i‖`), so zsqfree tries both too, each closed by the exact product. Chrome 158 SIMD,
milliseconds, `b`-scaled only → both:

| factor bits | A·B·C² | U·V²·W³ (degrees 150, 120, 160) |
| --- | --- | --- |
| 1,024 | 340.3 → 349.5 | 339.4 → 220.5 |
| 8,192 | 4,529.2 → 4,689.3 | 4,796.3 → 3,239.7 |

Native 8,192: 3,184.5 → 3,126.0 and 3,822.8 → 2,711.7. The +3.5 % on A·B·C² (where both need the same primes) is the
failed attempts' cost, one inverse of `b` and one reconstruction per round; with multiplicities to 3 the split is 32 %
faster, and more with higher ones.

## 7. Measurement 4, Chinese remaindering (plan: the fastest is adopted)

871 integers per row (a degree-870 polynomial), milliseconds. Candidates: the plain product and remainder trees, Bernstein's
scaled remainder tree (2004, Thm 2.1, the form open without a `rezanova-bigint` extension), and the linear-algebra
conversions of Doliskani, Giorgi, Lebreton and Schost (TOMS 2018: 16-bit digits times `2^{16j} mod p_i`, u64 sums).
Nonnegative inputs, every method the same residues and values.

| integer bits, primes | Chrome 158 SIMD to residues: plain / scaled / linear | from residues: plain / linear | native to residues: plain / scaled / linear |
| --- | --- | --- | --- |
| 4,096, 128 | 36.3 / 63.3 / 8.7 | 13.7 / 9.3 | 13.2 / 44.1 / 4.2 |
| 32,768, 1,024 | 717.6 / 1,060.6 / 516.7 | 282.3 / 520.9 | 214.2 / 452.7 / 226.5 |
| 122,880, 2,048 | 2,803.2 / 3,596.3 / 6,936.4 | 802.4 / 2,869.1 | 870.7 / 1,390.2 / 3,295.5 |
| 32,768, 64 | 65.2 / 83.4 / 35.1 | 5.3 / 2.7 | 14.7 / 26.0 / 15.4 |
| 122,880, 256 | 591.0 / 677.0 / 493.1 | 35.5 / 34.3 | 166.4 / 213.1 / 246.2 |
| 2,048, 2,048 | 281.7 / 1,016.1 / 64.7 | 798.8 / 2,907.4 | 148.4 / 536.9 / 30.2 |
| 4,096, 1,024 | 203.6 / 556.7 / 64.4 | 281.3 / 520.1 | 87.9 / 290.9 / 26.9 |

The scaled tree loses everywhere (`rezanova-bigint`'s division is already fast; its gains need transform reuse inside the
multiplication). The linear algebra wins on small integers and loses on large ones — the paper's §6 hybrid follows:
the tree down to blocks of `k` primes, the matrix products inside each block (reduction: only the remainder's own digits;
reconstruction: `Σ_{i∈B} v_i·(B/p_i)` per block, then the tree's combination from the blocks up, no new inverses).

Found on the way: a negative input became `M − |x|` at the root, so a small signed coefficient went down the tree at full
size; `Moduli::reduce` now reduces `|x|` and negates the residues (Chrome, signed 2,048-bit inputs over 2,048 primes:
1,175 → 344 ms with the plain tree), and skips divisions where the remainder is already below the node.

The block size, Chrome 158 SIMD, signed inputs, to residues / from residues (block 1 ≈ the plain tree):

| integer bits, primes | block 1 | 64 | 128 | 256 | 512 | 1,024 |
| --- | --- | --- | --- | --- | --- | --- |
| 4,096, 128 | 36.5 / 16.6 | 19.4 / 10.2 | 15.1 / 11.0 | 14.3 / 11.0 | 14.2 / 11.2 | 11.1 / 11.5 |
| 32,768, 1,024 | 753.9 / 311.7 | 630.6 / 261.3 | 593.6 / 265.4 | 548.4 / 296.4 | 506.9 / 367.0 | 541.4 / 544.7 |
| 122,880, 2,048 | 2,921.1 / 868.9 | 2,683.0 / 766.1 | 2,593.7 / 776.1 | 2,494.6 / 845.9 | 2,407.1 / 979.0 | 2,546.7 / 1,390.2 |
| 122,880, 256 | 611.4 / 42.4 | 582.2 / 29.8 | 554.7 / 31.3 | 547.5 / 37.4 | 545.3 / 37.5 | 555.4 / 38.3 |
| 2,048, 2,048 | 343.6 / 869.1 | 82.5 / 765.1 | 70.4 / 776.3 | 71.8 / 846.5 | 73.2 / 976.1 | 75.2 / 1,401.7 |
| 4,096, 1,024 | 234.5 / 312.8 | 106.0 / 262.1 | 72.0 / 266.3 | 66.3 / 297.1 | 65.9 / 368.0 | 67.5 / 544.6 |

Adopted: reduction blocks of 512 primes, reconstruction blocks of 64 (31-bit primes; 62-bit ones keep the tree). With
both: 14.0 / 10.1, 505.9 / 256.1, 2,406.1 / 750.3, 546.9 / 29.1, 72.3 / 750.4, 65.5 / 256.5.

End to end in Chrome (square-free split, both candidates): A·B·C² 1,024 bits 349.5 → 307.9 ms, 8,192 bits 4,689.3 →
4,071.2; U·V²·W³ 220.5 → 203.2 and 3,239.7 → 2,998.5; the benchmark's size (30,000-bit factors) 15,028 → 14,071.
Where that last one goes now, Chrome: Yun over 4,095 primes 3.4 s, the reductions of `g` over the twelve rounds 5.9 s,
the final product 1.1 s (natively 3.3 / 1.8 / 3.2 s). The reductions are bounded by `rezanova-bigint`'s division in
WebAssembly (about 3× slower than native); going further there is a big-integer question for the owner.

## 8. The two remaining cutoffs (Chrome 158 SIMD)

Ratios to classical Euclid in the same run (runs drift by about 2 %), at degree 3,000 / 6,000.

`fastpoly::SCHOOLBOOK_BELOW` (products below it are schoolbook; it also sets where Newton's inversion turns fast):

| cutoff | PM-IntBasis2 gcd | half-gcd gcd | half-gcd resultant | routed Yun |
| --- | --- | --- | --- | --- |
| 24 | 0.762 / 0.440 | 0.883 / 0.519 | 0.888 / 0.520 | 0.905 / 0.530 |
| 32 | 0.760 / 0.439 | 0.882 / 0.517 | 0.894 / 0.520 | 0.906 / 0.529 |
| 48 | 0.727 / 0.426 | 0.884 / 0.519 | 0.900 / 0.510 | 0.846 / 0.499 |
| 64 | 0.728 / 0.426 | 0.884 / 0.519 | 0.899 / 0.519 | 0.845 / 0.499 |
| 96 | 0.726 / 0.422 | 0.893 / 0.515 | 0.905 / 0.523 | 0.797 / 0.478 |
| 128 | 0.725 / 0.422 | 0.891 / 0.515 | 0.903 / 0.526 | 0.797 / 0.477 |

Adopted 96 (was 48): routed Yun 6 % faster, the gcd and resultant within noise.

`halfgcd::CLASSICAL_BELOW` (the recursion's classical base), with the cutoff at 96, resultant by the half-gcd in ms at
2,500 / 3,000 / 6,000: 32: 3.301 / 4.255 / 9.376; 48: 3.160 / 4.116 / 9.238; 64: 3.157 / 4.117 / 9.231 (another run:
3.163 / 4.126 / 9.240); 96: 3.238 / 4.190 / 9.466; 128: 3.237 / 4.193 / 9.459; 192: 3.629 / 4.685 / 10.586; 256: 3.719 /
4.798 / 10.826. Adopted 64 (was 128): 2 % faster. The crossovers do not move: at 2,300 the resultant is still classical's
(2.809 against 2.999 ms), at 2,500 the half-gcd's (3.157 against 3.270); PM-IntBasis2 still wins at 1,900 (1.946 against
1.979).
