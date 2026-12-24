# Certified numerics: findings from the study (December 2026)

These are the condensed findings behind the shared certified-numerics crate: balls with proved error bounds, π, e, log 2 and the elementary functions. The owner's decisions are in `AGENTS.md` (**Sharing**) and `.memory/decisions.md` (2026-12-23 and 2026-12-24). This note holds the evidence and the open design points, for the numerics session and every agent that uses the crate.

**Provenance.** This is our own study.
- We built FLINT and ran it, read its published documentation and source, and read the papers listed in §10.
- Everything here is in our own words, with sources cited. It contains no code from Arb, FLINT, MPFR or any other library, and none may be taken from them (they are LGPL; we are Apache-2.0).
- Measurements are our own.

## 1. Live measurements (our targets)

- **Setup:** FLINT 3.7.0-dev (development head, commit `63e7638`, 2026-12-23), which now contains Arb. Built against the system GMP 6.3.0 and MPFR 4.2.1. Intel Core Ultra 7 265K, one thread, gcc -O2. Inputs have exact midpoints; constants are cached.

| bits | exp µs | log µs | sin µs | atan µs | accuracy (bits) |
|---|---|---|---|---|---|
| 64 | 0.04 | 0.03 | 0.04 | 0.04 | 63 |
| 1,024 | 0.37 | 0.56 | 0.95 | 0.58 | 1,023 |
| 4,096 | 4.6 | 5.3 | 9.2 | 6.2 | 4,095 |
| 16,384 | 45 | 53 | 93 | 59 | 16,383 |
| 65,536 | 1,085 | 1,228 | 1,084 | 1,303 | 65,535 |
| 262,144 | 7,351 | 8,225 | 7,290 | 8,641 | 262,143 |

- **Constants:** π, e and log 2 cost about 0.1 µs up to 2,048 bits, because they are stored, not computed. At 262,144 bits the first call takes 3.5 ms for π, 1.4 ms for e and 6.1 ms for log 2.
- **Cross-check with MPFR:** 80,000 random inputs at 2–4,096 bits. Every FLINT ball overlaps MPFR's independently rounded [down, up] bracket of the true value.
- **exp of huge arguments:** full accuracy up to x ≈ 2^228; an unbounded (still valid) ball at x = 2^260. Our crate needs its own stated cut-off.
- **Proved binary64 results** (FLINT's `arb_fpwrap`): 47–64 ns per call, against 2–4 ns for the unproved system library. No failures in 200,000 inputs per function. Correct rounding costs 2–8 % more than faithful rounding.
- **History:** cached constants gave identical midpoints and radii, cold and warm, in 24 exact comparisons. A difference is possible only when a constant lies within 2^-(p+32) of a rounding point.
- **FLINT's own tests** for its ball modules pass: 380 programs.

## 2. Strongest known methods, by precision

Source: Johansson, "Arbitrary-precision elementary functions in FLINT 3.7" (2026), and the papers in §10. The ranges are FLINT's, for 64-bit words on x86-64; ours must be measured on our integer crate and on WebAssembly.

- **Up to about 3 words:** small tables and short polynomials, with all arithmetic in machine registers.
- **About 4–32 words:** multi-level tables whose steps multiply by exact one-word numbers, followed by a short series summed at decreasing precision. An exp then costs a handful of multiplications.
- **About 33–600 words:** bit-by-bit argument reduction with signed digits. Trigonometric functions work on the half angle and need no square root.
- **About 600–65,536 words:** argument reduction by sums of logarithms of small primes (Johansson 2022). Inverse functions use one high-order Newton step on the forward function.
- **Beyond that:** repeated halving and the bit-burst method. The AGM pays only for log near 10^7 bits.
- **Constants:**
  - π by the Chudnovsky series with binary splitting and removal of common factors;
  - e as Σ1/k!;
  - logarithms of small primes by Machin-like arctanh sets. Zuniga's 2025–2026 series are faster but unrefereed preprints.
  - Stored values are floors, which nest, so one deep table serves every shallower precision.
- **Graphing's repeated evaluations:** static per-tile bounds (van der Hoeven–Lecerf–Minondo 2025) and transient balls are layers on top of balls, not part of the core.
- **The paper's reported speed:** FLINT 3.7 is 1.2–6.3× faster than FLINT 3.6 and 2–56× faster than MPFR.

## 3. What we must do differently from FLINT

FLINT promises valid enclosures on every platform, not identical ones. We require identical bits everywhere: native and WebAssembly, 32- or 64-bit integer digits, any call order. Where FLINT's results can vary, and our rule:
- **Word-granular steps** (dot-product accumulators, working precisions, error counts in units of the last word) vary with the word size. Ours: every truncation, guard and threshold is stated in bits, on a fixed 64-bit logical word.
- **Hardware `double`** appears in some radius bounds and in matrix and polynomial radius products. Ours: integer-only radius arithmetic.
- **Static tables whose length depends on the word size.** Ours: tables defined in bits.
- **Switch points:** ours are one fixed set in bits for every platform (owner's decision).

## 4. Design points proposed (not yet decided by the owner)

- **Representation:**
  - midpoint: a float with a variable-length mantissa (exact values stay short);
  - radius: a 30-bit mantissa, always rounded up, with lower-bound operations from the start;
  - exponents: i64 with checked saturation.
- **Rounding:** one rounding function for the whole crate, keeping a guard and a sticky bit.
  - + − × ÷ √ are exact, then rounded once.
  - Elementary-function midpoints are specified bit by bit, with no retry loop for correct rounding. Such a loop has no practical bound at arbitrary precision, and determinism doesn't need it.
  - Correct rounding by retries is used only in the binary64 layer, where published worst cases bound it.
  - Round to nearest versus toward zero is decided by measurement.
- **Comparisons:** three-valued (certain less, certain greater, undecided). The crate never answers "exactly zero" for a transcendental quantity. Exact zero comes from algebra or theorems in the calling workspace.
- **Wide balls:** evaluation at the endpoints only where the function is monotone on the ball. Critical points (sin, cos) and singularities (log at 0, tan poles) are checked first.
- **Complex balls:** rectangles, with disk helpers for root certification.
- **Build order:**
  1. a simple, proved reference tier for all precisions, which stays as the test oracle;
  2. the small fixed-size path;
  3. the speed tiers;
  4. complex balls;
  5. the binary64 layer for Graphing (dropped 2026-12-24: Graphing's K2 stays its own, `decisions.md`). The gates are in `docs/architecture/numerics/numerics-roadmap.md`.

## 5. What the integer layer would need

Each item is its own extension of `rezanova-bigint`, asked in writing from the crate's plan.
- **An allocation-free fixed-size path for 1–8 words.** Without it, allocation alone costs several times FLINT's 35 ns exp at 64 bits.
- **High, low and middle products** with proved one-sided error bounds, and certified rounding with an exact fallback. A truncated product is deterministic only on fixed 64-bit logical words, or with the exact fallback whenever its error band straddles a rounding point.
- **Unbalanced products and transform reuse,** for binary splitting and Newton steps.
- **Binary-splitting support:** product trees and small-prime factor tracking.
- **64-bit products on WebAssembly:** the wide-arithmetic proposal (`i64.mul_wide_u`) is at Phase 4. Firefox 155 ships it; Chrome and Safari have implemented it without shipping it (December 2026). Until then each 64×64 product costs four 32×32 products.

Already present: squaring, single-word division by a precomputed inverse, shifts with rounding, integer roots, and divide-and-conquer decimal conversion.

## 6. Correctness plan

The owner's standard: written proofs for everything, and everything machine-checked before the first release. The tool is to be chosen in its own study; leads are Verus, Creusot with Why3, Aeneas with Lean 4, hax, and Kani for small bounded kernels.

1. **A tiny trusted core,** proved first: the rounding function, radius arithmetic, ball + − × ÷ √ inclusion, binary64 conversion, and the integer primitives they rely on. Large integer operations also carry cheap runtime certificate checks (q·d + r = n; s² ≤ n < (s+1)²).
2. **Error lemmas for every function and constant:** the method error (series tails), the argument-reduction error including the stored constant's own ball, and the rounding error.
3. **Property tests on every change:**
   - containment at random points of random balls, against a different evaluation path at 2p + 64 bits;
   - identities;
   - overlap across precisions at word-boundary sizes;
   - a tightness ceiling;
   - exact cases giving radius 0;
   - every rounding mode;
   - a time budget per call.
4. **Bug classes our first plan would have missed,** from the outside review and checked by us:
   - inputs placed within a few ulps of rounding points;
   - balls touching or crossing branch cuts;
   - wide balls centred on extrema and poles;
   - convergence near zeros and singularities;
   - exponent extremes;
   - one shared core bug hiding behind a reference tier that uses the same core (hence golden data from independent generators);
   - work-budget limits deciding differently on two platforms.
5. **Determinism tests:** seeded streams compared bit for bit across digit sizes, native against WebAssembly, and cold against warm call orders.
6. **Frozen data only:** digits of π, e and log 2 and binary64 hard cases, generated once by MPFR and FLINT on the owner's machine. Neither library ever runs in automation.
7. **Planted faults** must be caught: a dropped +1 in a radius, a wrong rounding direction, a missing ulp, swapped bounds.

## 7. Findings for Integration (decision 5(a) and G1 of stage 9A)

- **FLINT's older Calcium zero test:**
  1. evaluate in balls at rising precision (64 to 4,096 bits); a ball excluding 0 proves nonzero;
  2. then exact algebra and normal forms;
  3. otherwise "unknown".

  Its search for relations is one LLL pass that proves each relation it finds, but not that no others exist. A complete method needs Ge's thesis (1993); Lenstra–Silverberg (2018) reduce the general case to it.
- **Rational arguments need no search:** logarithms of rationals reduce exactly to logarithms of primes, and every e^{p/q} to powers of one e^{1/L}.
- **Not used for 9A:** FLINT's newer tower code relies on the unreviewed December 2026 claim that Schanuel's conjecture is proved.

## 8. Outside review: checked corrections

The review was checked point by point against the FLINT source, live tests and a fresh search.
- **Confirmed:** no retry loop for elementary-function midpoints; fixed 64-bit logical words; endpoint evaluation only on monotone pieces; the seven bug classes in §6.
- **Corrected:**
  - the wide-arithmetic stage (Phase 4, not Phase 3);
  - our own earlier claim that FLINT's constants depend on call history (§1);
  - an impossible formula example (four logarithms cannot come from three arctanh terms).
- **Not used:** effort estimates and a few unverified references.

## 9. Open questions (for the numerics session's plan)

- What our cost ratios are on WebAssembly, since every switch point depends on them.
- How fast the 64-bit logical word is on wasm32 without the wide multiply.
- Round to nearest versus toward zero.
- The exact cut-offs for huge arguments.
- Which proof tool, and how its proofs live beside the code.
- Which tables go into the 240 KiB.
- The crate's name.

## 10. References

- F. Johansson, "Arb: efficient arbitrary-precision midpoint-radius interval arithmetic", IEEE Trans. Computers 66(8), 2017 (arXiv 1611.02831).
- F. Johansson, "Efficient implementation of elementary functions in the medium-precision range", ARITH 22, 2015.
- F. Johansson, "Computing elementary functions using multi-prime argument reduction", arXiv 2207.02501, 2022.
- F. Johansson, "Faster arbitrary-precision dot product and matrix multiplication", ARITH 26, 2019.
- J. van der Hoeven, F. Johansson, "Fast multiple precision exp(x) with precomputations", ARITH 2024.
- A. Ahlbäck, F. Johansson, "Fast basecases for arbitrary-size multiplication", ARITH 32, 2025.
- F. Johansson, "Arbitrary-precision elementary functions in FLINT 3.7", arXiv 2612.26963, 2026.
- J. van der Hoeven, "Ball arithmetic", 2009/2010; J. van der Hoeven, G. Lecerf, A. Minondo, "Static bounds for straight-line programs", 2025.
- R. Brent, P. Zimmermann, *Modern Computer Arithmetic*, Cambridge University Press, 2010 (arXiv 1004.4710).
- J. Zuniga, "Fast Ramanujan-type series for logarithms", Parts I–II, arXiv 2506.08245 and 2506.10321, 2025 (preprints).
- H.-J. Boehm, "Towards an API for the real numbers", PLDI 2020; "Small-data computing: correct calculator arithmetic", CACM 2017.
- G. Melquiond, R. Rieu-Helft, "WhyMP, a formally verified arbitrary-precision integer library", J. Symbolic Comput. 115, 2023; CoqInterval (J. Automated Reasoning, 2016); N. Müller, iRRAM (CCA 2000).
- A. Sibidanov, P. Zimmermann, S. Glondu, "The CORE-MATH project", ARITH 2022; N. Brisebarre, G. Hanrot, J.-M. Muller, P. Zimmermann, survey of correctly rounded evaluation, 2025.
- F. Johansson, "Calcium: computing in exact real and complex fields", ISSAC 2021 (arXiv 2011.01728).
- H. W. Lenstra Jr., A. Silverberg, "Algorithms for commutative algebras over the rational numbers", Found. Comput. Math. 18, 2018; G. Ge, *Algorithms related to multiplicative representations of algebraic numbers*, PhD thesis, U.C. Berkeley, 1993.

## 11. Local material (not in git)

On the owner's machine:
- the full notes (about 82,000 words), the downloaded papers, the handoff for the numerics session and the review check: in `.task_tmp/certified-numerics/`;
- the FLINT build, probe programs and build scripts: in `~/.cache/rezanova-refs/`, outside the repository.
