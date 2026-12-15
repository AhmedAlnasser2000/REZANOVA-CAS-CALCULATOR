# X1a results — prime fields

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

Nothing visible: X1a is the arithmetic that X1b and X1c build on, in `crates/rezanova-graph/src/exact/`.

| Piece | What it does | Example |
| --- | --- | --- |
| `primes` | a deterministic primality test for any 64-bit number; Fourier primes, largest first; the least primitive root; a prime table the caller owns | the 40 primes below 2^31 with 2^22 dividing p − 1, in order |
| `field` | GF(p) for p < 2^31: Montgomery products (R = 2^32), branch-free sums, a·b ± c·d with one reduction, Shoup's products by a fixed value, inverses and batch inverses | 64 inverses for the price of one and 189 products |
| `field62` | GF(p) for p < 2^62: Montgomery by high parts; the 128-bit product from four 32-bit ones in WebAssembly | the grids longer than 31-bit primes allow |
| `simd` | four-lane twins of the 31-bit products, the transform and the generic tile (SIMD build of WebAssembly only) | the same bits as the portable code, fixed by the replay |
| `ntt` | the transform and its inverse; the coset grid g^t·⟨ω⟩, searched from t = 1, on which no named leading coefficient vanishes | a curve's leading coefficient x − 1 never vanishes on the grid |
| `tft` | van der Hoeven's truncated transform both ways (Harvey and Roche's formulation) | a degree-300 result at 301 points, not 512 |
| `poly` | arithmetic, division, the derivative, the monic gcd, Yun's square-free split | x³(x + 1)² splits into 1, x + 1, x |
| `chain` | the resultant; every principal subresultant coefficient; every subresultant polynomial; BPR's signs | Res(F, F_y) and its chain at one value of x |
| `tile` | 64 points through their remainder sequences together, one batch inversion per step | the benchmark's 4× per point at degree 30 |

## Results

- **Every function agrees with an independent reference** (`tests/support/modular.rs`, plain `u128` remainders): 28 tests in three files (`x1a_field`, `x1a_ntt`, `x1a_chain`), 5 of them large sets that run optimized. Unoptimized they take under a second; optimized, with the large sets, about four seconds.
  - Fields: exhaustive for p = 3, 5, 7, 17, 257; every inverse modulo 65537; edge and generated values for 31-bit and 62-bit primes (in the large set 150,000 per 31-bit prime and 37,500 per 62-bit prime); REDC and Shoup's product alone; the split product.
  - Primes: trial division below 100,000; 12 known composites that fool weaker tests (Carmichael numbers, strong pseudoprimes to the first bases up to 3.8·10^18, a square of a prime near 2^32, 2^64 − 1); the Fourier prime counts below 2^31 (202, 40, 10 and 1 for 2^20, 2^22, 2^24 and 2^27) against trial division; Lucas certificates for every listed 62-bit prime and a Fermat witness for every skipped candidate; the least primitive root of every prime below 100,000 by Lucas certificates.
  - Transforms: every length 2^0 to 2^12 against the direct DFT, both ways; coset grids against direct evaluation, inputs longer than the grid included; the truncated transform for every length 1 to 301 (1,101 in the large set) against the full transform and direct evaluation, both ways; the coset search on planted guards.
  - Chains: the resultant, every principal coefficient and every subresultant polynomial, signed and unsigned, against BPR's determinant definitions (Gaussian elimination), degrees to 40, over GF(3) to 62-bit primes, on random pairs and planted remainder sequences with gaps and common factors.
  - Tiles: 1, 3, 4, 5, 8 and 64 lanes against the one-point chain; declining on a diverging lane, a lane with a common factor, a vanishing lc(A) or lc(B).
  - gcd and Yun: gcd(A·G, B·G) is G made monic whenever Res(A, B) ≠ 0; Yun's split by the properties that define it.
- **The same bits everywhere:** the X1a replay (`rg_x1a_digest`, 2,000 rounds, three fields) gives `c427ef72ad269ae2` natively (64-bit and 32-bit digits, unoptimized and optimized) and in both WebAssembly builds. K1's digests are unchanged.
- **Planted faults:** 72 of 72 caught on the final code (`.task_tmp/graph-x1/mutations/x1a-mutations.py`, logs beside it): 63 in the portable code, each by at least one X1a test (none by a time limit); 9 in the four-lane code, which exists only in the SIMD build, each by that build's X1a replay (8 by a wrong digest, 1 by a trap at a stated impossibility). The first run is under "What was found on the way".
- **The one full run:** `npm run test:rust-core`, scoped by the runner to `rezanova-graph` and `rezanova-graph-wasm`: all 23 steps pass (532 test results, both digit sizes, optimized large sets, both WebAssembly builds with all four replays). License headers, file sizes, the memory protocol and `git diff --check` pass. Details and the two attempts that did not count: `verification-summary.md`.

## What was found on the way

- **The coset search could search for ever.** When every coset other than ⟨ω⟩ meets a root of the guard (n = p − 1, or a guard of total degree at least (p − 1)/n − 1), the planned search never ended. It now returns nothing after the (p − 1)/n − 1 cosets, and the caller takes another prime. Found while writing the search's tests.
- **The four-lane tile could answer differently from the portable tile.** It stops at the first point outside the generic pattern; as first written that answer ("no") went straight to the caller, while the portable tile accepts a shared defective pattern. Now a declined four-lane tile is handed whole to the portable tile, so a tile's answer and values are the same in every build.
- **A tile now declines a point where lc(A) vanishes;** before, that point would have been computed as if its degree were m.
- **Subresultant polynomials on request** come from the classical subresultant sequence, not from the cached quotients run backwards: a defective S_{d−1} is fixed only through Lazard's relation, which would need a (δ − 1)-th root backwards (specification, X1a "As built").
- **Yun's loop is bounded by the degree.** It runs once per multiplicity, so at most deg a times, and now says so: a broken field ends it with a failed assertion instead of a loop that never ends. Found by the planted faults, whose first runs hung in it under a broken Montgomery inverse; no answer changes.
- **The first run of the planted faults caught 65 of 71; the six survivors were looked at one by one.** One was a gap in the tests: factoring p − 1 that stops before a final square (3,631, with p − 1 = 2·3·5·11², is the first prime where the least primitive root then comes out wrong); the least primitive root of every prime below 100,000 is now checked with a Lucas certificate. Four were checks that could never fire: Yun's removal of trailing ones (the last factor is never 1), and in both tiles a divergence check after each step (the next step's check on the leading coefficients declines the same points) and the quiet "no" of the batch inversion after that check (now a stated impossibility). They are gone. One fault changed nothing (the transform's last stage multiplies by ω^0 = 1 whichever twiddle it reads) and was replaced by two that change something.
- **`fourier_primes` asked for capacity for its count up front;** a caller asking for "all" (`usize::MAX`) would have failed to allocate. It now grows as it finds primes.
- Every test passed at its first run after compiling, unoptimized and optimized; apart from what the planted faults showed, the findings above came from reading the code while writing the tests.

## Reading (in full; notes in `.task_tmp/graph-research/literature-notes.md`)

For the truncated transform, read before its code: van der Hoeven 2004 (ISSAC, 7 pp.), Harvey and Roche 2010 (arXiv 1001.5272, 5 pp.), Arnold 2013 (arXiv 1210.4960, 8 pp.; not taken: its points change with the length). The reading program and the benchmark before the plan are recorded in the notes (X1-a to X1-bp) and in `.task_tmp/graph-research/x1-bench/RESULTS.md`.

## Not done here

- Big integers, Chinese remaindering, the bound, the referee and everything over Z: X1b. Two variables: X1c.
- Speed: not measured in X1a. The four-lane code builds its lanes from slices through safe intrinsics only; whether that costs speed against the benchmark's figures is measured at X1c.
