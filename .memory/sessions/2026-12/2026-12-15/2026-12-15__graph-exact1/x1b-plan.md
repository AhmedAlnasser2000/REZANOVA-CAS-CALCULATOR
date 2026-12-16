# GRAPH-EXACT1 X1 — plan of gate X1b (approved by the user on 2026-12-15)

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

Gate label: backend. Route: CRITICAL (as K1 and X1a); root only, no subagents. The user's decision in planning (2026-12-15, dialog): the half-gcd is built in X1b ("Build it in X1b (Recommended)"). The plan below is the text the user approved.

This replaces the X1a plan that was in this file (X1a is committed: `a9af95d8f` on `claude/graph-x1a`).

## Context

X1b turns X1a's prime-field arithmetic into exact answers over the integers for polynomials in one variable: the resultant and the subresultant chain over Z[x], the certified gcd, and the square-free split with its certificate. X2 needs exactly these on a curve's resultant R(x) (degree 870 for a degree-30 curve, ~121,000-bit coefficients in the benchmark's largest case). Nothing visible changes and nothing calls X1b before X2.

**Already decided (yours, `decisions.md` and the X1 specification §1):**
- 31-bit primes; 62-bit Fourier primes for what the 31-bit list cannot cover.
- The resultant's prime count from Goldstein–Graham's bound (for integer matrices it is Hadamard's), plus one check prime per run whose residue must match. A mismatch is an internal fault, never an answer.
- The gcd and the square-free split stop early, but only on a deterministic proof (no probability, no trial division).
- Square-free splitting: Gerhard's modular algorithm with Yun per prime and Lecerf's one-prime certificate.
- The referee: J·Hbez with one Bareiss pass over Z, checked itself by Sylvester-submatrix determinants on small cases.
- BPR's signed subresultants. No outside crates. No extension of `rezanova-bigint` (checked: it has every operation X1b needs).
- **Today:** the half-gcd is built in X1b, measured against classical Euclid, and used above the measured crossover degree.

**Route:** CRITICAL, as for X1a; this plan's approval is the go. Root only, no subagents. Same branch and worktree; one commit for X1b after its report and your word.

## What gets built (`crates/rezanova-graph/src/exact/`, the crate's rules unchanged)

- **`zpoly.rs`: polynomials over Z** (`rezanova_bigint::BigInt` coefficients, lowest first, trimmed).
  - Content, primitive part, the sign rule, the derivative, norms (exact integers, no floats).
  - Products by Kronecker substitution on `rezanova-bigint`'s fast multiplication, for the exact checks.
- **`crt.rs`: many primes at once.**
  - The product tree of the primes; the remainder tree that reduces every coefficient modulo all of them (8–11× faster than one prime at a time in the benchmark); the CRT by the tree into the symmetric range (25–40× faster than Garner).
  - Incremental batches, so the early stops add primes without starting over.
  - Van der Hoeven's faster Chinese remaindering replaces the plain trees only if the reading shows it applies to our primes and the measurement confirms it (see Measurements).
- **`bounds.rs`:** integer-only bounds.
  - Goldstein–Graham/Hadamard on the Sylvester matrix and on each subresultant's submatrix.
  - The proven worst-case count of unlucky primes for the gcd and the square-free split: they divide a resultant, which Hadamard bounds. Passing it is an internal fault, never an endless loop (Kaltofen and Monagan's warning).
- **`zchain.rs`: the resultant and the chain over Z.**
  - Res(A, B), BPR's signed principal coefficients sRes_j, and any sResP_j on request.
  - Primes dividing lc(A)·lc(B) are skipped, deterministically.
  - The bound's prime count plus one check prime; returns the value or an internal fault.
- **`zgcd.rs`: the certified gcd over Z[x]** (Brown, Monagan–Wittkopf, Kaltofen–Monagan; notes X1-az, X1-ba, X1-ao).
  - Contents apart; γ = gcd of the leading coefficients.
  - A degree tracker that drops unlucky images; one image certifies gcd = 1.
  - The gcd and both cofactors from the CRT. The stop is proved by the norm check without forming products: ‖g‖₁·‖ā‖∞ < m/2 and ‖g‖₁·‖b̄‖∞ < m/2 give g·ā = γ·a exactly.
- **`zsqfree.rs`: the certified square-free split over Z[x]** (Gerhard's Algorithm 8 with Remark 12's adaptive loop; Lecerf 2008, Lemma 6 and Prop. 6).
  - Yun per prime (p > deg, p ∤ lc); the maximal-degree filter drops bad images.
  - The CRT of lc·h_{p,i}, then primitive parts.
  - The close is the fastest of the measured proofs (see Measurements). A square-free input is certified by one prime.
- **`halfgcd.rs`: the half-gcd over GF(p)** (van der Hoeven 2022's optimized algorithm; reading below for anything newer).
  - Fast products by X1a's transforms and truncated transforms.
  - It gives the gcd and the resultant modulo p from one quotient sequence, the same values as X1a's classical code.
  - `poly::gcd` and the resultant switch to it above the measured crossover degree.
- **`fault.rs`:** the internal faults: the check prime disagreed; the proven prime count ran out.
- **WebAssembly:** a replay `rg_x1b_digest(count)` in `crates/rezanova-graph-wasm/src/{lib.rs,replay.rs}`, pinned in `tests/x1b-digest.txt` and added to `tools/graph-kernel-parity.mjs`.
  - It exercises big integers, so the 32-bit-digit build must give the same bits.
  - `tools/run-rust-core.mjs` is not touched (it widens the run to every crate).
- **Specification:** X1b "as built" in `docs/architecture/graphing/x1-exact-spec.md`; roadmap header.

## Defaults I picked (change any at approval)

- **Prime supply:** one 31-bit Fourier table per call, its 2-adicity the smallest the half-gcd's transforms need (k = 12 at degree 870: tens of thousands of primes). The 62-bit Fourier family takes over only if that list runs out. Univariate work needs no grid, so the 2-adicity serves only the half-gcd.
- **The referee lives in the tests** (`tests/support/bezout.rs`), independent of the code it checks.
- **Measurement code stays outside git** (`.task_tmp/graph-x1/x1b-measure/`, linking the worktree's crate), as for the benchmark.
- **No new limits:** memory stays the only limit.

## Reading first (in full, notes in `literature-notes.md`; open copies on the authors' sites)

Found by today's live search:
1. Van der Hoeven, "Faster Chinese remaindering" (2016 report) and "Fast Chinese remaindering in practice" (MACIS 2017). Before `crt.rs`.
2. Bernstein, "Scaled remainder trees" (2004). Before `crt.rs`, as the baseline the above improves on.
3. arXiv 2609.21051 (Sept 2026), "Refined complexity bounds for rational reconstruction and XGCD through Padé approximants and Cauchy interpolants", newer constants after van der Hoeven 2022. Before `halfgcd.rs`.

A paper behind a bot check comes to you as a citation; nothing waits on it.

## Measurements (before adopting; Chrome 158 SIMD decides, native and Firefox reported)

1. **Half-gcd vs classical Euclid**, per prime, gcd and resultant, degrees 100 to 4,000. Gives the crossover degree.
2. **The gcd candidate:** γ-scaled CRT against rational reconstruction of the monic gcd. Both are closed by the same proof; the faster is kept.
3. **The square-free close:** the exact product over Z, Gerhard's norm check (Thm 9), and enough further primes to cover the bound (which is the same proof). The fastest proof is kept.
4. **Chinese remaindering:** van der Hoeven's method against the plain trees, only if the reading says it fits our primes.

I report each result. Where an engine or a size points the other way, the choice comes back to you.

## Order of work

1. Records: the dossier `x1b-plan.md` with this plan; `decisions.md` (half-gcd in X1b); the journal.
2. Reading 1–2, then `zpoly`, `crt`, `bounds` with their tests.
3. `zchain` with the referee; `zgcd`; `zsqfree`.
4. Reading 3, then `halfgcd` with its tests.
5. Measurements 1–4; adopt.
6. The WebAssembly replay and its pin.
7. Planted faults (`.task_tmp/graph-x1/mutations/x1b-mutations.py`), on the final code.
8. One full run (`--print-scope` first: Graphing's crates only), static checks.
9. Report to you; the commit on your word.

## Verification

Every check compares against an independent reference.
- **Z[x] and the trees:** products against schoolbook bigint products; residues against `BigInt` remainders; CRT round trips on random integers (one prime, odd and power-of-two prime counts, the symmetric range).
- **Bounds:** never below the true value, on generated inputs and the benchmark's adversarial ones (cyclotomic, logistic, cancelling, Lissajous); computed with integers only.
- **Resultant and chain over Z:** against the J·Hbez + Bareiss referee, itself checked by Sylvester-submatrix determinants. Degrees to 40 with coefficients to thousands of bits; common factors (Res = 0); leading coefficients divisible by the first primes of the list; the check-prime fault path driven by a deliberately short bound.
- **gcd:** gcd(A·G, B·G) is G up to its content and sign whenever Res(A, B) ≠ 0. Planted unlucky primes: A, B whose resultant is divisible by the first primes of our deterministic list, so the degree tracker must drop them. The prime-count fault path is checked too.
- **Square-free:** checked by the properties that define the split (product, primitive, square-free and pairwise coprime by referee resultants); planted bad primes the same way; R of degree 870 from the benchmark certified with one prime when square-free.
- **Half-gcd:** the same gcd and resultant as classical Euclid at every degree to 3,000 over several primes; fast products against schoolbook.
- **Same bits:** the X1b digest is pinned natively for both digit sizes and must match in the plain and SIMD WebAssembly builds. X1a's and K1's digests are unchanged.
- **Before the commit (once, on the final code):** planted faults (at least one per rule, survivors examined); `npm run test:rust-core` scoped to `rezanova-graph` and `rezanova-graph-wasm` (23 steps); license headers, file sizes (with the main folder's `node_modules`), memory protocol, `git diff --check`.

## Out of scope

- X1c: two variables, evaluation on the coset grid, the bivariate gcd and square-free split, FLINT's specialisation lemma.
- Anything visible; any change to other sessions' files or to `rezanova-bigint`.

## Risks

- **New proofs in a kernel:** every stop is a proof with an independent check, and every loop has a proven bound that ends it with an internal fault.
- **The half-gcd's size:** the abnormal (defective) case is where half-gcd implementations break. Tested against classical Euclid on planted defective sequences, at every degree to 3,000.
- **The 32-bit-digit build:** the bigint paths differ inside; the replay digest must not.

## Changes approved during the gate

- **2026-12-15, after the reading (owner, dialog: "Both, measured"):** the gcd and Yun's steps at each prime use the interpolant-basis algorithm of Neiger, Safey El Din and Tran (arXiv 2609.21051, 2026; Eval-IntBasis2 at the Fourier primes' FFT points, the syzygy row giving the gcd and both cofactors), and resultants use van der Hoeven's 2022 half-gcd; each against classical Euclid, above its measured crossover.
- **Measurement 4 (from the reading, within the plan):** van der Hoeven's Chinese remaindering is not adopted (gentle moduli conflict with Fourier primes; FFT trading needs a rezanova-bigint extension, the owner's call); the candidates are the plain trees, Bernstein's scaled remainder tree, and Doliskani–Giorgi–Lebreton–Schost's linear-algebra conversion.
- **2026-12-15, first measurement (owner, dialog: "Keep optimizing Eval first"):** Eval-IntBasis2 optimized further before anything is wired.
- **2026-12-15 (owner, dialog: "Rewrite the TFT now"):** X1a's truncated Fourier transform rewritten after van der Hoeven 2004 with four-lane rows (bits unchanged).
- **2026-12-15 (owner, dialog: "Restructure Eval now"):** Eval's evaluated recursion rebuilt (Lemma 18's two-piece evaluation, allocation-free base steps), then re-measured.
- **2026-12-15 (owner, dialog: "PM-IntBasis2 from 1,900", "Remove from the crate"):** the gcd with cofactors and Yun's steps use PM-IntBasis2 from degree 1,900, resultants the half-gcd from 2,500, classical Euclid below (smaller degree; classical when a prime's transforms cannot hold the points). Eval-IntBasis2 and the half-gcd's unwired gcd leave the crate (Eval's copy in `.task_tmp/graph-x1/eval-intbasis2/`). Within the wiring: PM's `g = a/(a/g)` by a fast exact quotient (Newton, top coefficients only), and X1a's Yun loop made generic over its gcd step (`poly::square_free_by`; X1a's values unchanged).
- **Measurements 2 and 3 (within the plan, 2026-12-15):** the square-free close is the exact product (twice as fast as the norm condition in Chrome; the norms close left the crate); the gcd tries its γ-scaled candidate and then rational reconstruction of the monic gcd each round, both closed by the same proof (trying both was the fastest on every input measured), and the square-free split does the same with its `b`-scaled candidate. Found on the way: `crt::combine` recomputed `m⁻¹ mod n` per coefficient; `crt::Combine` (Garner's step with its constants once per batch) replaces it.
