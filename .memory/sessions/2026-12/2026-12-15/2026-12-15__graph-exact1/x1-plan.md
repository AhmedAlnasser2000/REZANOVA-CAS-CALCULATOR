# GRAPH-EXACT1 X1 — plan of gate X1a (approved by the user on 2026-12-15)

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

Gate label: backend. Route: CRITICAL (as K1); root only, no subagents. The plan below is the text the user approved.

This replaces the G8 plan that was in this file.

## Context

X1 is the base of Graphing's exact tier ([Graphing roadmap](docs/architecture/graphing/graphing-roadmap.md) row X1): exact gcd, square-free splitting, resultants and subresultant chains over Z[x] and Z[x, y], computed modulo word-size primes and recombined. The reading program and the measure-first benchmark are finished (`.task_tmp/graph-research/literature-notes.md`, `.task_tmp/graph-research/x1-bench/RESULTS.md`). Nothing uses X1 until X2/K6, so X1 adds no product exports and changes no visible behaviour.

**Owner's decisions (2026-12-12 … 2026-12-15):**
- **Delivery:** one pull request, three gates X1a, X1b and X1c, with one commit per gate after each gate's report and your OK (AGENTS.md's letter-suffix rule waived by you).
- **Primes:** 31-bit primes; the 62-bit Fourier family for long grids, built in X1a.
- **Resultant bound:** Goldstein–Graham on the Sylvester matrix, plus one extra check prime per run.
- **Referee:** J·Hbez with one Bareiss pass over Z[x].
- **Sign convention:** BPR's signed sResP.
- **Square-free:** Gerhard plus Yun per prime, with the one-prime certificate.
- **No outside crates. No extension of `rezanova-bigint`.**

**Route:** CRITICAL, as for K1: new mathematics in a proof kernel, so this plan's approval is the go. Root only, no subagents.

**Branch:** `claude/graph-x1a` (named after the first gate; never renamed) in the worktree `~/.cache/rezanova-worktrees/graph-x1`, made from local `main` 4c1549953 with no pull.

## Where the code goes

The `exact` module of `rezanova-graph` is reserved for this. Its current doc says "Empty until X1", and the module check already allows `exact → base`. The crate's rules apply unchanged:
- `#![no_std]` with `alloc`, and no `std::` path;
- `#![forbid(unsafe_code)]`, so the SIMD code uses only the safe `core::arch::wasm32` intrinsics (lanes built from slices, never raw-pointer loads);
- no floats;
- ordered maps only, loops rather than recursion;
- every file under 1,300 code lines.

New files in `crates/rezanova-graph/src/exact/`:
- **`primes.rs`**
  - A deterministic Miller–Rabin test on u64 with the first twelve prime bases, exact below 3.3·10^24.
  - Fourier prime lists: the largest primes below 2^31 (or 2^62) with 2^k | p − 1, largest first.
  - The least primitive root, and roots of unity.
  - A `PrimeTable` that the caller owns and fills on demand. Nothing global.
- **`field.rs`:** GF(p) for p < 2^31, all values kept in [0, p).
  - Montgomery REDC with R = 2^32.
  - Branch-free add and subtract (`min(s, s − p)`).
  - The fused product a·b ± c·d with a single reduction, `pow`, the inverse, and the batch inverse (Montgomery's trick).
  - Shoup constants for multiplying by a fixed value.
  - A `PrimeField` trait, so the scalar chain code serves both families.
  - Under `cfg(target_feature = "simd128")`: the i32x4 twins (Montgomery REDC, the fused step, Shoup). They give the scalar code's bits exactly.
- **`field62.rs`:** GF(p) for p < 2^62.
  - Montgomery reduction by high parts, hi(t) − hi(m·p).
  - The 128-bit product comes from u128 natively and from four 32×32 products in Wasm; both give identical bits (the benchmark measured the split product faster in Wasm).
- **`ntt.rs`**
  - The forward transform: decimation in frequency, output in bit-reversed order, Shoup twiddles; i32x4 butterflies in the SIMD build.
  - The inverse transform.
  - The coset grid α·⟨ω⟩ with α = g^t, searched from t = 1 until none of the caller's leading-coefficient polynomials vanishes on the grid.
  - Evaluation of a family of polynomials on the grid, and interpolation.
  - 62-bit transforms, scalar.
- **`tft.rs`:** van der Hoeven's truncated Fourier transform and its inverse. These evaluate and interpolate at exactly D + 1 grid points instead of the next power of two (chains cost per point, so this saves up to half the chain work). The method follows the two papers read first (see Order of work).
- **`poly.rs`:** dense polynomials over GF(p).
  - Normalisation, the arithmetic, division with remainder, exact division and the derivative.
  - The monic gcd by the classical Euclidean algorithm; half-gcd is out, and is measured at X1b.
  - Yun's square-free split, for p > deg.
- **`chain.rs`:** the per-point subresultant sequence over GF(p).
  - The resultant.
  - Every principal subresultant coefficient: the fundamental theorem as in Asadi–Brandt–Moreno Maza Prop. 1, then turned to BPR's signed sResP.
  - Any S_j on demand, rebuilt backwards from the cached quotients and leading coefficients (their Algorithm 4).
- **`tile.rs`:** lockstep tiles of 64 points, with one batch inversion per step.
  - The generic tile (every step lowers the degree by one): i32x4 in the SIMD build, scalar in the plain build.
  - The common-pattern tile, for a defective degree sequence shared by all lanes.
  - A lane that diverges leaves the tile for the scalar chain. The result is the same either way.

Also:
- **WebAssembly:** a harness replay `rg_x1a_digest(count)` in `crates/rezanova-graph-wasm/src/{lib.rs,replay.rs}`, pinned in `crates/rezanova-graph-wasm/tests/x1a-digest.txt` and added to the replay list of `tools/graph-kernel-parity.mjs`. That makes the SIMD kernels give the plain and native bits in both builds.
- **Specification:** `docs/architecture/graphing/x1-exact-spec.md` (new; decisions, the three gates, evidence, risks), written in X1a and amended at X1b and X1c.
- **Roadmap:** the X1 row's status, and open item 3 settled (X1 needs no rational reconstruction: it works over Z with primitive polynomials and proven bounds).

## Defaults I picked (change any at approval)

- **Prime order:** the largest primes first, from the 2-adicity the grid needs. The 62-bit family is used only once the 31-bit list for that 2-adicity runs out (the switch itself is X1b's and X1c's).
- **Tile width:** 64 lanes (the benchmark's best).
- **The 62-bit product:** split in Wasm, u128 natively (identical bits).
- **No new limits in X1a:** its functions are pure and take any size; memory stays the only limit, as for Graphing.

## Order of work

1. **Records first:**
   - the session dossier `.memory/sessions/2026-12/2026-12-15/2026-12-15__graph-exact1/` with this plan;
   - your decisions in `decisions.md` and the journal;
   - the specification's first version.
2. **Reading, before the TFT code:** van der Hoeven, "The truncated Fourier transform and applications" (ISSAC 2004), and Harvey–Roche, "An in-place truncated Fourier transform…" (ISSAC 2010, arXiv). I fetch the open copies myself and read both in full; if either is closed, I bring you the citation.
3. **Code:** `primes`, `field`, `field62`, `ntt`, `poly`, `chain`, `tile`, `tft`, each with its tests as it lands (short runs).
4. **The Wasm replay**, and its pins.
5. **Planted faults:** `.task_tmp/graph-x1/mutations/x1a-mutations.py`, at least one per rule.
6. **One full run on the final code.**
7. **Report to you;** the commit on your word.

## Verification

Every check compares against a reference that does not share code with the thing tested.
- **Fields:** every sum, difference, product, fused step and inverse against u128 remainders.
  - Exhaustively for small primes (3, 5, 7, 17, 257, 65537).
  - Edge values plus fixed-seed generated values for 31-bit Fourier primes, plain primes and the largest prime below 2^31.
  - The same for 62-bit primes.
  - Batch inversion against one inversion at a time.
- **Primes:** counts against the benchmark's independent script (`x1-checks/twoadic.py`): below 2^31, 202 primes with 2^20 | p − 1, 40 with 2^22 and 10 with 2^24. Every listed number is checked by trial division in the optimized run.
- **Transforms:**
  - NTT, coset and inverse against a direct DFT, at every length up to 2^12.
  - The TFT against direct evaluation at the first D + 1 grid points, for every D up to 300, with the inverse giving back the input.
  - The coset search returns t ≥ 1 and avoids the planted cases lc = x − 1 and x² + 1.
- **Chains:**
  - The resultant, every principal coefficient and every S_j against the determinant definitions of BPR Notation 8.29, computed mod p by Gaussian elimination in the tests.
  - Generated pairs up to degree 40, including common factors, degree gaps of 2 and more, and zero leading minors.
  - Tiles against the scalar chain lane by lane, including planted divergence lanes.
- **gcd and Yun:** gcd(A·G, B·G) is monic G whenever Res(A, B) ≠ 0; Yun's factors multiply back to the monic input, and each is square-free.
- **Identical bits:** the X1a replay digest is pinned natively and must be the same in the plain and SIMD WebAssembly builds. Both digit sizes are run natively.
- **Before the commit (once, on the final code):**
  - `npm run test:rust-core` (scope: `rezanova-graph`, `rezanova-graph-wasm`);
  - the module and kernel-rule checks;
  - clippy on four targets, through the runner;
  - license headers, file sizes, the memory protocol, and `git diff --check`.
  - No other workspace's suites; the PR's CI runs the full sets.

## Out of scope for X1a (later gates)

- **X1b:** big integers and CRT (product tree), the remainder trees, the bound and check prime, the certified gcd over Z[x], square-free with its certificate, the J·Hbez referee, and the resultant and chain over Z[x]. Measured there: half-gcd at degree 870, and the three square-free checks.
- **X1c:** the bivariate gcd, square-free, resultant and chain over Z[x, y]; G = F_y from F's values; FLINT's specialisation lemma at degree drops. Measured there: the unified square-free certificate against the y-content route.
- **Not in X1:** K2 and anything visible.

## Risks

- **New mathematics in a proof kernel.** Every function has an independent determinant, DFT or u128 reference, plus planted faults.
- **SIMD without `unsafe`.** Building lanes from slices could cost speed. The bits are fixed by the replay; speed is re-measured at X1c against the benchmark's figures.
- **The TFT papers.** If either is behind a bot check, I don't get around it: I bring you the citation, and power-of-two grids work in the meantime (the TFT is the last module of X1a).
