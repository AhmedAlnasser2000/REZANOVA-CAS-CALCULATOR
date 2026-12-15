# GRAPH-EXACT1 X1: the exact tier's base

Date: 2026-12-15. Owner: Claude (Opus 5.5). Status: **gate X1a built, verified and committed on the user's word (2026-12-15)**; X1b and X1c are outlined here and planned at their turn. One pull request, branch `claude/graph-x1a`, one commit per gate.

X1 is the base of Graphing's exact tier ([Graphing roadmap](graphing-roadmap.md), row X1): exact greatest common divisors, square-free splitting, resultants and subresultant chains of polynomials over Z in one and two variables, computed modulo word-size primes and recombined. Nothing visible changes and nothing calls it before X2 and K6. The reading behind it is recorded in the research notes of the Graphing session (`.task_tmp/graph-research/literature-notes.md`, entries X1-a to X1-bm) and its speed in the measure-first benchmark (`.task_tmp/graph-research/x1-bench/RESULTS.md`); both stay out of git, and the decisions they led to are below.

## 1. Decisions (user)

Of 2026-12-12 (four rounds, after the first reading):

- **Order:** read the papers in hand first, then a benchmark outside the repository, then the user picks prime size and bound, then the code.
- **Referee:** the Hybrid Bézout matrix (J·Hbez) with one Bareiss pass over Z[x], for every size; Sylvester-submatrix determinants on small cases check the referee itself.
- **Subresultants** follow BPR's signed sResP (Basu, Pollack, Roy, *Algorithms in Real Algebraic Geometry*, Notation 8.29).
- **Square-free splitting:** Gerhard's modular algorithm with Yun's algorithm per prime; every answer is proved by the one-prime certificate (Lecerf 2008, Lemma 6).
- **No outside crates** and no extension of `rezanova-bigint`.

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
- The 62-bit transforms are scalar, as planned; the truncated transform follows Harvey and Roche's formulation (the even subtree, the odd value, the odd subtree, the butterflies) with an explicit stack of at most log₂ N + 1 frames. Arnold's 2013 variant was read and not taken: its points change with the length.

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

### X1b: one variable over Z (outline)

Big integers and the product-tree Chinese remaindering; remainder trees for reduction modulo many primes; Goldstein–Graham's bound and the check prime; the gcd over Z[x] with its certified stop; square-free splitting with its certificate; the resultant and the chain on request over Z[x]; the J·Hbez referee. Measured here: half-gcd for the degree-870 gcd; the three square-free checks (exact product, the norm check once proved, fresh primes).

### X1c: two variables over Z (outline)

Evaluation in x on the coset grid and interpolation; the bivariate resultant, chain on request, gcd and square-free splitting; F_y's values taken from F's; FLINT's specialisation lemma where degrees drop. Measured here: the unified square-free certificate against the route through the content in y.

## 3. Rules

The crate's rules hold unchanged (K1 specification §5 and G1): `exact` imports `base` and nothing of `kernel`; no standard-library paths, no `unsafe` (the SIMD code uses only safe intrinsics), no floats, no outside crates; ordered maps only; loops, never recursion over user data; files within 1,300 code lines (1,500 for tests).

## 4. Open

1. **Rational reconstruction (roadmap §5, open item 3)** is not needed by X1: it works over Z with primitive polynomials and proven bounds.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
