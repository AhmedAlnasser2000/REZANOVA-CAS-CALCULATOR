# GRAPH-EXACT1 X1: the exact tier's base

Date: 2026-12-15. Owner: Claude (Opus 5.5). Status: **gate X1a built, verified and committed on the user's word (2026-12-15); gate X1b built, verified and committed on the user's word (2026-12-15)**; X1c is outlined here and planned at its turn. One pull request, branch `claude/graph-x1a`, one commit per gate.

X1 is the base of Graphing's exact tier ([Graphing roadmap](graphing-roadmap.md), row X1): exact greatest common divisors, square-free splitting, resultants and subresultant chains of polynomials over Z in one and two variables, computed modulo word-size primes and recombined. Nothing visible changes and nothing calls it before X2 and K6. The reading behind it is recorded in the research notes of the Graphing session (`.task_tmp/graph-research/literature-notes.md`, entries X1-a to X1-bm) and its speed in the measure-first benchmark (`.task_tmp/graph-research/x1-bench/RESULTS.md`); both stay out of git, and the decisions they led to are below.

## 1. Decisions (user)

Of 2026-12-12 (four rounds, after the first reading):

- **Order:** read the papers in hand first, then a benchmark outside the repository, then the user picks prime size and bound, then the code.
- **Referee:** the Hybrid Bézout matrix (J·Hbez) with one Bareiss pass over Z[x], for every size; Sylvester-submatrix determinants on small cases check the referee itself.
- **Subresultants** follow BPR's signed sResP (Basu, Pollack, Roy, *Algorithms in Real Algebraic Geometry*, Notation 8.29).
- **Square-free splitting:** Gerhard's modular algorithm with Yun's algorithm per prime; every answer is proved by the one-prime certificate (Lecerf 2008, Lemma 6).
- **No outside crates** and no extension of `rezanova-bigint` (replaced on 2026-12-15, after X1b: it may be extended where Graphing needs it, each extension asked first).

Of 2026-12-15 (after the benchmark):

- **31-bit primes.** In Chrome 158's SIMD build every kernel costs the same at 30 and 31 bits except the transform (30-bit allows a lazy one, 11% faster); whole resultants are 6% faster with 31-bit primes on the largest input (fewer primes) and 2% slower on small ones. 62-bit primes cost 7–8× more per bit, 4.4× with the wide-arithmetic flag, which Chrome 158 has off by default.
- **The resultant's prime count** comes from Goldstein–Graham's bound on the Sylvester matrix, **plus one extra check prime** in every run whose residue must match; a mismatch is reported as an internal fault, never returned as an answer. The tighter bounds measured (Goldstein–Graham on Hybrid Bézout, the discrete Parseval bound, complex interval LU) never paid for their cost on any input of the benchmark.
- **Long grids** (beyond the 31-bit primes with the 2-adicity they need) use **62-bit Fourier primes**, 3.5–9× cheaper per bit than geometric progressions on any prime; built in X1a.
- **One pull request with three gates,** X1a, X1b and X1c, one commit per gate after its report and the user's approval.

## 2. Gates

All are `backend`. Each is verified and recorded in the dossier (`.memory/sessions/2026-12/2026-12-15/2026-12-15__graph-exact1/`) before the next starts.

### X1a: prime fields (`exact`)

- **Primes:** a deterministic Miller–Rabin test on 64-bit words (the first twelve prime bases, exact below 3.3·10^24); the largest primes below 2^31 (and below 2^62) with 2^k dividing p − 1, largest first; the least primitive root and roots of unity. The caller owns the table; nothing is global.
- **GF(p), p < 2^31:** Montgomery multiplication (R = 2^32), branch-free sums and differences, a·b ± c·d with one reduction, powers, inverses and batch inverses; multiplication by a fixed value with Shoup's precomputed quotient. In the SIMD build the four-lane twins of these give the scalar code's bits exactly.
- **GF(p), p < 2^62:** Montgomery multiplication by high parts; the 128-bit product from Rust's `u128` natively and from four 32-bit products in WebAssembly, with identical bits.
- **Transforms:** the number-theoretic transform (decimation in frequency, Shoup twiddles, four-lane butterflies in the SIMD build) and its inverse; the coset grid α·⟨ω⟩ with α = g^t searched from t = 1 until no leading coefficient the caller names vanishes on it; van der Hoeven's truncated Fourier transform and its inverse, so that a degree-D result is evaluated and interpolated at D + 1 points.
- **Polynomials over GF(p):** arithmetic, division, the derivative, the monic gcd (classical Euclid), Yun's square-free split for p > degree.
- **The per-point chain:** the resultant, every principal subresultant coefficient (BPR's signs) and any subresultant polynomial on request; lockstep tiles of 64 points with one batch inversion per step, generic or with a shared defective degree pattern; a lane that leaves its tile is finished by the scalar chain with the same result.

**As built** (`crates/rezanova-graph/src/exact/`: `primes`, `field`, `field62`, `simd`, `ntt`, `tft`, `poly`, `chain`, `tile`). Where the code differs from the plan the user approved:

- **Subresultant polynomials on request come from the classical subresultant sequence** (Ducos 1996; Asadi, Brandt and Moreno Maza 2021, Algorithm 1), with each pseudo-remainder taken from the field remainder, prem(A, −B) = (−lc B)^{δ+1}·(A mod B), not rebuilt backwards from the cached quotients (their Algorithm 4). Over a field the remainders fix every principal coefficient (their Prop. 1, used as planned), but a defective S_{d−1} is fixed only through Lazard's relation S_e = lc(S_{d−1})^{δ−1}·S_{d−1}/s^{δ−1}, which would need a (δ − 1)-th root to run backwards; the forward sequence needs none. Its cost is that of one Euclidean run per request, the same order.
- **The coset search can say no.** The cosets g^t·⟨ω⟩ with 1 ≤ t < (p − 1)/n are all the grids other than ⟨ω⟩; when every one meets a root of the caller's guard (a guard of total degree at least (p − 1)/n − 1, or n = p − 1), the search returns nothing and the caller takes another prime. As planned it would have searched for ever; the tests found it.
- **A tile declines a point where lc(A) vanishes** (its degree is lower there), besides a vanishing lc(B) and a diverging degree sequence. **The four-lane tile takes only the generic pattern**: any other tile it hands, whole, to the portable tile, so a tile's answer and values are the same in every build.
- The 62-bit transforms are scalar, as planned; the truncated transform followed Harvey and Roche's formulation (the even subtree, the odd value, the odd subtree, the butterflies) with an explicit stack of at most log₂ N + 1 frames. Arnold's 2013 variant was read and not taken: its points change with the length. (Rewritten in X1b after van der Hoeven 2004, below.)

**Evidence:**

- **Independent references for every function** (`crates/rezanova-graph/tests/support/modular.rs` uses only `u128` remainders):
  - the fields against 128-bit remainders, exhaustively for p = 3, 5, 7, 17, 257 and for every inverse and a fixed set of products modulo 65537; edge values and generated values for 31-bit Fourier primes of several 2-adicities, the largest primes below 2^31 and plain primes, and for four 62-bit Fourier primes, 2^61 − 1 and the largest prime below 2^62; REDC and Shoup's product on their own; the split product against `u128`;
  - primality against trial division below 100,000 and on Carmichael numbers and strong pseudoprimes to the first bases up to 3.8·10^18; the Fourier primes below 2^31 against trial division (202 primes with 2^20 | p − 1, 40 with 2^22, 10 with 2^24, 1 with 2^27); every listed 62-bit prime with a Lucas certificate and every skipped candidate with a Fermat witness; the least primitive root of every prime below 100,000, by Lucas certificates;
  - the transform at every length 2^0 to 2^12 against the direct DFT, both ways; the coset grids against direct evaluation (also for inputs longer than the grid); the coset search on planted guards, including the cases with no grid; the truncated transform for every length 1 to 301 (to 1,101 in the large set) against the full transform and direct evaluation, both ways;
  - the resultant, every principal coefficient and every subresultant polynomial, signed and unsigned, against BPR's determinant definitions computed by Gaussian elimination, for degrees to 40 over GF(3), GF(5), GF(7), GF(101), GF(65537), 31-bit and 62-bit primes, on random pairs and on pairs with planted remainder sequences (gaps, common factors);
  - tiles of 1, 3, 4, 5, 8 and 64 lanes against the one-point chain (generic, a gap at the first step, a shared defective pattern, a common factor), and declining on a diverging lane, a lane with a common factor, and a vanishing lc(A) or lc(B);
  - polynomial arithmetic against schoolbook references; gcd(A·G, B·G) = G made monic whenever Res(A, B) ≠ 0; Yun's split checked by the properties that define it (product, monic, square-free and pairwise coprime by nonzero resultants, the last factor not constant).
- **The same bits on every target:** the X1a replay (`rg_x1a_digest`, 2,000 rounds in three fields) gives `c427ef72ad269ae2` natively for both digit sizes, optimized and not, and in both WebAssembly builds; `tools/graph-kernel-parity.mjs` checks it.
- **Planted faults:** 72 of 72 caught on the final code (`.task_tmp/graph-x1/mutations/x1a-mutations.py`): 63 in the portable code by the X1a tests, 9 in the four-lane code by the SIMD build's replay (8 by a wrong digest, 1 by a trap at a stated impossibility). The first run caught 65 of 71; its six survivors closed one gap in the tests, removed four checks that could never fire, and replaced one fault that changed nothing.

### X1b: one variable over Z (`exact`)

Planned with the user on 2026-12-15 (dossier `x1b-plan.md`; reading X1-bq to X1-bu):

- **Polynomials over Z** (`zpoly`): contents, primitive parts with the sign in the unit, the derivative, norms, and products by Kronecker substitution on `rezanova-bigint`'s multiplication.
- **Chinese remaindering** (`crt`): the product tree, reduction modulo all primes, reconstruction into the symmetric range, and a step that joins a new batch of primes to the old ones.
- **Integer-only bounds** (`bounds`): base-2 logarithms in fixed point (16 fraction bits, rounded up or down), Hadamard's bound for Goldstein–Graham's.
- **The resultant and the chain over Z** (`zchain`): Res, BPR's signed principal coefficients sRes_j and any sResP_j; primes from a deterministic stream (31-bit Fourier primes of the 2-adicity the degree needs, the 62-bit family after them) skipping those that divide lc(A)·lc(B); the bound's count plus one check prime, whose disagreement is `Fault::CheckPrime`.
- **The certified gcd** (`zgcd`): contents apart; the images of the lowest degree kept; one image of degree 0 proves gcd = 1; the stop is a proof (Brown, Monagan–Wittkopf): `2‖G‖₁‖Ā‖∞ < M` and `2γ‖a‖∞ < M` (and for b) give G·Ā = γ·a over Z without forming it.
- **The certified square-free split** (`zsqfree`): Gerhard's modular algorithm with Remark 12's adaptive loop, Yun at each prime p > deg with p ∤ lc, the maximal-degree filter, Lecerf's one-prime certificate.
- **Per prime:** the half-gcd (MCA Algorithm 11.6 with van der Hoeven's 2022 refinements) for the resultant, measured against classical Euclid.
- Every loop has a proven bound; passing it is `Fault::PrimesExhausted`, never an endless loop.

**As built** (`crates/rezanova-graph/src/exact/`: `zpoly`, `crt`, `bounds`, `fault`, `modular`, `zchain`, `zgcd`, `zsqfree`, `fastpoly`, `halfgcd`, `intbasis`, `route`; `tft` and `poly` changed). Where the code differs from the plan the user approved, by his decisions during the gate and by the plan's measurements (all in the dossier's `x1b-measurements.md`; Chrome 158 SIMD decides):

- **The gcd per prime goes by interpolant bases** (user, "Both, measured", then "PM-IntBasis2 from 1,900"): Neiger, Safey El Din and Tran, arXiv 2609.21051 (2026), PM-IntBasis2 at the truncated transform's points; the syzygy row [−λb/g, λa/g] gives the gcd and both cofactors (their Lemma 4), as Yun's steps need, and g = a/(a/g) by a fast exact quotient. The evaluated variant, Eval-IntBasis2 (§5.3–5.4), was built, optimized three times on the user's word and measured slower in both browsers at every degree; it left the crate ("Remove from the crate"; a copy outside git). The half-gcd computes the resultant only.
- **Routes** (`route`): classical Euclid below the measured crossovers, in the smaller degree: PM-IntBasis2 from 1,900 for the gcd with cofactors and each of Yun's steps, the half-gcd from 2,500 for the resultant; a prime whose transforms cannot hold the points takes the classical route. Chrome 158 at degree 3,000 / 6,000, ms per prime, final configuration: gcd classical 4.68 / 18.07, PM-IntBasis2 3.40 / 7.62; resultant classical 4.69 / 18.28, half-gcd 4.12 / 9.23; Yun 8.30 → 6.63 and 32.33 → 15.41 routed.
- **The truncated transform rewritten** (user, "Rewrite the TFT now") after van der Hoeven 2004: forward by pruned crossings, inverse by the recursive semi-inverse cases (depth log₂ N), four-lane rows in the SIMD build with the same bits; inverting 2,049 values 38.7 → 26.2 µs.
- **Fast exact quotients** (`fastpoly`): the quotient depends only on the top deg q + 1 coefficients (MCA §9.1): rev(q) = rev(a)·rev(b)⁻¹ mod x^{k+1}, the inverse by Newton's iteration with the product taken cyclically at the new precision; short series divided directly.
- **Yun's loop is generic over its gcd step** (`poly::square_free_by`), so X1a's classical split and the routed one share it; X1a's values and digest are unchanged.
- **The square-free close is the exact product** (measurement 3): Π G_i^i = f over Z by Kronecker products, once it holds modulo 2^31 − 1. Gerhard's norm condition needs about twice the primes (Chrome, degree 870 with 120,000-bit coefficients: 15.0 s against 25.4 s); it left the crate.
- **Two candidates each round** (measurement 2): after the γ-scaled (or b-scaled) candidate's proof, the monic gcd (or the monic h_i) by rational reconstruction — the balanced rule, N = D with 2N² < M, unique when it exists — through `rezanova-bigint`'s `ext_gcd_until` as its documentation gives it, closed by the same proof (γ replaced by 1). Trying both was the fastest on every input measured: (R, R′) with 8,192-bit factors 13.0 → 9.0 s, U·V²·W³ splits 32 % faster.
- **Chinese remaindering by blocks** (measurement 4): Bernstein's scaled remainder tree lost at every size; the linear-algebra conversion of Doliskani, Giorgi, Lebreton and Schost (TOMS 2018) won on small integers, so the tree runs down to blocks (512 primes for reduction, 64 for reconstruction) and 16-bit digit matrices summed exactly in 64 bits do the rest (31-bit primes; 62-bit ones keep the tree). Small signed inputs over 2,048 primes: 1,175 → 72 ms.
- **Two inefficiencies found by the measurements:** the batch step recomputed m⁻¹ mod n for every coefficient (now `Combine`, Garner's step with its constants once per batch); a negative input went down the tree at full size (now reduced as |x|).
- **Measured cutoffs:** the pointwise base of the interpolant bases 16 points, schoolbook products below 96 coefficients, the half-gcd's classical base below 64.
- **Test switches, hidden from the documentation:** `zgcd::gcd_proposing` and `zsqfree::square_free_proposing` run one candidate alone, or the split without its screen, so that the tests check each proof by itself; the planted faults showed one candidate hiding a fault in the other, and the screen hiding a fault in the exact product.
- `zpoly` names `rezanova-bigint`'s `BigInt` for callers. The referee (J·Hbez with one Bareiss pass, checked against Sylvester determinants) lives in the tests (`tests/support/bezout.rs`).

**Evidence:**

- **Independent references for every function:**
  - polynomials over Z against schoolbook products and definitions; the trees against word remainders and back, for 1 to 600 primes (whole and partial blocks of both directions, 62-bit and mixed sets), random and edge values; Garner's step; the logarithms bracket the truth;
  - the resultant, the signed principal coefficients and the signed subresultants over Z against the referee, itself checked against BPR's Sylvester definitions; degrees to 32 with coefficients to 1,500 bits (large set), gaps, zero resultants, leading coefficients divisible by the first primes; the check prime catching a bound too short; above the half-gcd's crossover, against residues at independent primes;
  - the gcd and the split by their defining properties (the referee's resultants for coprimality and square-freeness), planted unlucky and bad primes from the start of the deterministic list, equal leading coefficients (the reconstructed candidate's path); above the crossover, inputs whose answers are known exactly (their factors proved coprime or square-free at one prime);
  - per prime: fast products, quotients and series inverses against schoolbook ones; the half-gcd's resultant and quotient matrix against classical Euclid over 31-bit primes, 97, 7681 and a 62-bit prime, to degree 3,000 in the large set; PM-IntBasis2's gcd and cofactors against classical Euclid; the routes on both sides of each crossover, and with a prime too small for the transforms.
- **The same bits on every target:** the X1b replay (`rg_x1b_digest`, 200 rounds) gives `d25c6e38ee8342d8` natively for both digit sizes and in both WebAssembly builds; X1a's digest is unchanged.
- **Planted faults:** 57 of 57 caught on the final code (`.task_tmp/graph-x1/mutations/x1b-mutations.py`): 55 in the portable code by the tests (one of them by a run that does not end, primes that divide the leading coefficients), 2 in the four-lane rows by the SIMD build's replay. The first run caught 49 of 57; its survivors led to the test switches above, two new tests (the condition on ‖a‖∞, the whole-bit count) and a larger ordinary half-gcd set, and one fault that changed nothing was replaced.
- **The one full run:** `npm run test:rust-core`, scoped to `rezanova-graph` and `rezanova-graph-wasm`: all 23 steps pass (626 test results, both digit sizes, the large sets optimized, both WebAssembly builds with all five replays).

### X1c: two variables over Z (outline)

Evaluation in x on the coset grid and interpolation; the bivariate resultant, chain on request, gcd and square-free splitting; F_y's values taken from F's; FLINT's specialisation lemma where degrees drop. Measured here: the unified square-free certificate against the route through the content in y.

## 3. Rules

The crate's rules hold unchanged (K1 specification §5 and G1): `exact` imports `base` and nothing of `kernel`; no standard-library paths, no `unsafe` (the SIMD code uses only safe intrinsics), no floats, no outside crates; ordered maps only; loops, never recursion over user data; files within 1,300 code lines (1,500 for tests). **Recursion** (clarified in X1b): allowed only when its depth is logarithmic in the input's size — the divide-and-conquer algorithms (the truncated transform's inverse, the half-gcd, the interpolant bases, Kronecker packing); never recursion that follows the structure of user data.

## 4. Open

1. **Rational reconstruction (roadmap §5, open item 3)** returned in X1b, as a second candidate only (measurement 2): the balanced rule through `rezanova-bigint`'s `ext_gcd_until`, as that function's documentation gives it. Every answer is proved separately, so the rule decides speed, never correctness; Monagan's largest-quotient rule is not needed.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
