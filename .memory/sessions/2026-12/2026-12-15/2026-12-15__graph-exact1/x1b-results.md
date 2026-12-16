# X1b results — one variable over Z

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

Nothing visible: X1b is what X2 calls on a curve's resultant R(x), in `crates/rezanova-graph/src/exact/`.

| Piece | What it does | Example |
| --- | --- | --- |
| `zpoly` | polynomials over Z: contents, primitive parts, derivative, norms, Kronecker products | pp(−6x² + 4) = 3x² − 2 with unit −2 |
| `crt` | the product tree; reduction and reconstruction down to blocks of primes, digit matrices inside them; Garner's step between batches | 871 coefficients of 2,048 bits into 2,048 residues each: 72 ms in Chrome |
| `bounds` | base-2 logarithms of big integers in fixed point, rounded up or down; Hadamard's bound | how many primes a resultant needs |
| `fault` | the two internal faults: the check prime disagreed; the proven prime count ran out | never an answer, never an endless loop |
| `zchain` | Res(A, B), BPR's sRes_j and sResP_j over Z, with one check prime per run | Res(F, F_y) at a value of y, exactly |
| `zgcd` | the certified gcd: two candidates per round, one proof | gcd(R, R′) with half the primes of the scaled candidate alone |
| `zsqfree` | the certified square-free split: Gerhard with Yun per prime, one-prime certificate, the exact product as the close | R = A·B·C² splits into A·B and C |
| `fastpoly` | per prime: products by transforms, 2 × 2 products and middle products in the transform domain, Newton's series inverse, exact quotients from the top coefficients | g = a/(a/g) in O(M(deg g)) |
| `halfgcd` | the half-gcd's quotients and the resultant from them | Res at degree 6,000 in 9.2 ms per prime instead of 18.3 |
| `intbasis` | the gcd with both cofactors from an interpolant basis (PM-IntBasis2) | gcd at degree 6,000 in 7.6 ms per prime instead of 18.1 |
| `route` | classical below the measured crossovers, the fast algorithms above | Yun at degree 6,000: 15.4 ms per prime instead of 32.3 |

## Results

- **Every function agrees with an independent reference.** Four new test files (`x1b_zbasics`, `x1b_zchain`, `x1b_zgcd`, `x1b_fast`) plus the referee (`tests/support/bezout.rs`); the large sets run optimized.
  - Polynomials over Z: products against schoolbook ones, contents and norms by definition; the trees against word remainders and back for 1, 2, 3, 7, 64, 65, 130, 300 and 600 primes, the small primes 3 to 13, 70 62-bit primes and a mixed set; Garner's step; the logarithms never on the wrong side of the truth.
  - Chains over Z: against J·Hbez with one Bareiss pass, the referee itself against BPR's Sylvester definitions; 150 chains to degree 32 with 1,500-bit coefficients in the large set; zero resultants, gaps, leading coefficients divisible by the first primes; a bound too short caught by the check prime; a degree-2,520 resultant against residues at independent primes.
  - gcd and square-free split: by their defining properties with the referee's resultants; planted unlucky and bad primes; equal leading coefficients (the reconstruction's path); degree-1,900-plus inputs with exactly known answers.
  - Per prime: products, quotients and series inverses against schoolbook ones; the half-gcd against classical Euclid over 31-bit primes, 97, 7681 and a 62-bit prime (to degree 3,000 in the large set); PM-IntBasis2's gcd and cofactors against classical Euclid; the routes on both sides of both crossovers, and with a prime whose transforms are too short.
- **The same bits everywhere:** the X1b replay (`rg_x1b_digest`, 200 rounds) gives `d25c6e38ee8342d8` natively for both digit sizes and in both WebAssembly builds; X1a's `c427ef72ad269ae2` and K1's digests are unchanged.
- **Planted faults:** 57 of 57 caught on the final code (`.task_tmp/graph-x1/mutations/x1b-mutations.py`, logs beside it): 55 in the portable code, each by at least one test (one of them, primes that divide the leading coefficients, by a run that does not end within 3 minutes), and 43 of those also by the replay; 2 in the four-lane rows, by the SIMD build's replay. The first run caught 49 of 57 (below).
- **The one full run:** `npm run test:rust-core`, scoped by the runner to `rezanova-graph` and `rezanova-graph-wasm`: all 23 steps pass (626 test results, both digit sizes, optimized large sets, both WebAssembly builds with all five replays). License headers, file sizes, the memory protocol and `git diff --check` pass.

## Speed (Chrome 158 SIMD; native and Firefox in `x1b-measurements.md`)

Final configuration (cutoffs 96 and 64):

| Per prime, ms | degree 2,300 | 2,500 | 3,000 | 6,000 |
| --- | --- | --- | --- | --- |
| gcd: classical / PM-IntBasis2 | 2.830 / 2.702 | 3.312 / 2.885 | 4.683 / 3.397 | 18.069 / 7.615 |
| resultant: classical / half-gcd | 2.809 / 2.999 (classical used) | 3.270 / 3.157 | 4.687 / 4.117 | 18.279 / 9.231 |
| Yun: X1a's classical / routed | 4.947 / 3.647 | 5.825 / 4.073 | 8.299 / 6.629 | 32.330 / 15.411 |

Over Z, degree 870: the square-free split of A·B·C² with 30,000-bit factors (120,000-bit coefficients, the benchmark's largest R) went from 25.2 s to 14.1 s in Chrome across the gate's measurements; the gcd of (R, R′) with 8,192-bit factors from 13.0 s to 9.0 s.

## What was found on the way

- **The batch step recomputed m⁻¹ mod n for every coefficient** (8 ms each at 63,000-bit moduli, 7 s per round over 870 coefficients); `Combine` finds it once per batch and ends with one subtraction instead of a division.
- **A negative coefficient went down the remainder tree at full size** (M − |x| after the root's reduction); reduced as |x|, small signed inputs over 2,048 primes went from 1,175 ms to 344 ms before the blocks and 72 ms with them.
- **PM-IntBasis2's g = a/(a/g) was a schoolbook division,** quadratic for the large gcds inside Yun; it is now a quotient from the top coefficients by Newton's iteration.
- **The scaled candidate costs as many bits as γ** (or as b in the split); rational reconstruction of the monic factors does not, so each round tries both, under the same proof.
- **Eval-IntBasis2 lost to PM-IntBasis2** in both browsers at every degree, though it does a third of the transform work: its time is outside the transforms. Kept outside git (`.task_tmp/graph-x1/eval-intbasis2/`).
- **Bernstein's scaled remainder tree lost at every size:** `rezanova-bigint`'s division is already fast, and the tree's gains need transform reuse inside the multiplication.
- **The first run of the planted faults caught 49 of 57;** the eight were looked at one by one. Four were hidden by the design's redundancy: a fault in one candidate let the other prove the right answer (three cases), and the screen modulo 2^31 − 1 turned wrong products away before the exact product (one case). The tests now run each candidate alone and the split without its screen, through two switches hidden from the documentation. Two were gaps: `bits` was never tested directly (a floor hid inside the guards' slack), and the proof's condition 2γ‖a‖∞ < M was never the one that turned a candidate away (the planted unlucky case had its large coefficients in b only; its mirror is now tested). One fault changed nothing (a write one position past the forward transform's bound is never read) and was replaced by one that does. One was caught only by the replay (a middle product one coefficient short, which needs span + 1 a power of two past the schoolbook cutoff); the ordinary half-gcd set now reaches degree 500.
- **What remains at the largest size** is `rezanova-bigint`'s division in WebAssembly (the reductions of the split's input over its rounds: 5.9 of 14.1 s in Chrome, about 3× native); going further there is a big-integer question for the user.

## Reading (in full; notes in `.task_tmp/graph-research/literature-notes.md`)

Bernstein 2004 (8/8 pp.), van der Hoeven 2016 (24/24) and 2017 (13/13), Doliskani, Giorgi, Lebreton and Schost 2018 (21/21), Neiger, Safey El Din and Tran 2026 (64/64), with the earlier X1 reading (Brown 1971, Kaltofen and Monagan 1999, Monagan and Wittkopf 2000, Gerhard 2001, Lecerf 2008, von zur Gathen and Gerhard's MCA, van der Hoeven 2004 and 2022).

## Not done here

- Two variables (evaluation on the coset grid, the bivariate resultant, gcd and split): X1c.
- `rezanova-bigint`'s speed in WebAssembly: not this session's crate; a question for the user if X2 needs more.
