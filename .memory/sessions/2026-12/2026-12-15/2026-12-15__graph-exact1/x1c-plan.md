# X1c plan — two variables over Z (approved by the owner, 2026-12-15)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Context

X1c is the last gate of X1. It gives X2, X4 and X5 what they need from curves F(x, y), G(x, y) ∈ Z[x, y]:
- **Resultants:** R(x) = Res_y(F, F_y) and Res_y(F, G).
- **The chain:** BPR's principal subresultant coefficients sRes_j(x), which X2 uses for the degree of the gcd over each root; sResP_j(x, y) on request.
- **Common components:** gcd(F, G) over Z[x, y].
- **Square-free split:** the split of F, for curves with repeated components.

It builds on X1a (prime fields, the coset grid, the truncated transform, the 64-point tiles) and X1b (polynomials over Z, trees and Garner's step, bounds, check prime, proofs, two candidates per round). Nothing visible changes and nothing calls it before X2.

**Already decided** (X1 specification §1, research notes, X1 plan):
- Primes go outside (31-bit Fourier, the 62-bit family after them), evaluation points inside, on the coset grid α·⟨ω⟩ searched from t = 1.
- Goldstein–Graham's bound (valid in two variables: |u_ij| ≤ ‖u_ij‖₁ on the torus), plus one check prime.
- For resultants, FLINT's specialisation lemma corrects points where a degree drops. For chains the coset rule guards both leading coefficients.
- The gcd is Brown's dense modular algorithm, closed by the degree sum in y (free) and X1b's norm proof over Z.
- The square-free split is Gerhard plus Yun per image, with the one-prime/one-point certificate (the g_i primitive in y, the y-content certified separately).
- Measured here:
  - the unified square-free certificate against the route through the content in y;
  - the SIMD lanes' speed against the benchmark.

**Today (owner):**
- `rezanova-bigint` gets its fixed-divisor extension **inside X1c**.
- The Equation session reviews its interface **by handoff**. The bigint part is built after its answer; the rest of X1c goes ahead meanwhile.

**Route:** CRITICAL, as for X1a and X1b: this plan's approval is the go. Root only, no subagents. Same branch and worktree; one commit for X1c after its report and the owner's word.

## What gets built

In `crates/rezanova-graph/src/exact/` (the crate's rules unchanged: no_std + alloc, no unsafe, no floats, files ≤ 1,300 code lines, recursion only with logarithmic depth):

- **`zbipoly.rs`: polynomials in two variables over Z.**
  - Coefficients of y^j as `ZPoly` in x; degrees in x and y; the Z-content and the y-content in Z[x] (via `zgcd`); primitive parts.
  - Derivatives in x and y, norms, and products for exact checks (Kronecker in two variables on `zpoly::mul`).
- **`bigrid.rs`: images of a bivariate polynomial.**
  - Reduce every coefficient modulo a batch of primes (X1b's `Moduli`).
  - Evaluate each y-coefficient on the coset grid (`ntt::Grid::evaluate`), giving per point a polynomial in y.
  - F_y's values come from F's by scaling, so no second evaluation.
  - Interpolation in x by the grid's inverse and the truncated transform (`tft`) at D + 1 points.
- **`zbichain.rs`: the resultant and the chain over Z[x].**
  - Res_y(F, G) ∈ Z[x]; sRes_j(x) for every j; sResP_j on request.
  - At each prime: one grid. For the resultant the specialisation lemma corrects degree drops, φ(Res) = φ(a_m)^{n−k}·Res(φA, φB). For the chain the coset search avoids them.
  - The values at the points come from X1a's tiles, with the scalar chain where a tile declines.
  - Interpolation in x, recombination over Z, and the check prime. A bound that runs out is `Fault`, never an answer.
  - The x-degree bound is deg_y G·deg_x F + deg_y F·deg_x G, tightened by the Newton polygon where that is proved.
- **`zbigcd.rs`: the certified gcd over Z[x, y].**
  - Z-contents and y-contents apart (X1b's `zgcd` on Z[x]); γ = gcd(lc_y F, lc_y G) ∈ Z[x].
  - Per prime and point, the gcd with cofactors of the univariate images (`route::gcd_cofactors`).
  - The lowest degree in y is kept; unlucky points and primes are dropped.
  - Interpolation in x, then over Z each round tries the scaled and the reconstructed candidate (X1b).
  - Closed by the degree sum in y and the norm proof over Z.
- **`zbisqfree.rs`: the certified square-free split over Z[x, y].** Both routes are built and measured; the faster is kept.
  - **(A) Through the content in y:** cont_y(F) is split by X1b's `zsqfree`. pp_y(F) is split by Yun per (prime, point) image, keeping the maximal degree pattern (Gerhard RWCA 2000, Lemma 4.8). Then interpolation in x, recombination of b·h_i over Z, and the exact product as the close, with the one-prime/one-point certificate.
  - **(B) The unified line certificate:** the square-free part certified on one line x = t, y = a·t + b at one prime, covering x- and y-content at once (proof checked in the notes).
- **`rezanova-bigint`: a fixed divisor** (after Equation's review; name and shape from it).
  - Roughly `Divisor::new(&m)`, then `rem` and `div_rem`, built on the crate's private Newton reciprocal and Barrett quotient (`nat/newton.rs`; today `DIV_NEWTON = NEVER`, because one division cannot pay for the reciprocal).
  - Additive only: no existing function, threshold or `cost.rs` figure changes.
  - X1b's `crt::Moduli` then keeps one divisor per tree node.
  - No version bump or publication (the owner publishes).
- **WebAssembly:** `rg_x1c_digest` in `crates/rezanova-graph-wasm/src/{lib.rs,replay.rs}`, pinned in `tests/x1c-digest.txt` and added to `tools/graph-kernel-parity.mjs`. The bigint function is also added to `rezanova-bigint-check`, against JavaScript's BigInt in both builds.
- **Records:** X1c "as built" in `docs/architecture/graphing/x1-exact-spec.md`; the roadmap.

## Reading first

Read in full, notes in `literature-notes.md`, open copies from the authors' or publishers' sites. Anything I cannot reach goes to the owner as an exact citation.

Found by today's live search:

1. Hyun, Neiger, Schost, ISSAC 2019 (arXiv 1905.04356): the practical crossover of polynomial-matrix resultants against evaluation and interpolation. Before `zbichain`.
2. Pernet, Signargout, Villard, J. Complexity 2024 (HAL hal-03740320): resultants of generic bivariate polynomials. Before `zbichain`.
3. Villard 2024, bivariate reduction and elimination ideal over finite fields (HAL hal-04542799). Before `zbichain`.
4. Monagan and Pearce (SFU), an output-sensitive Collins algorithm for bivariate resultants. Before `zbichain`.
5. Asadi's PhD thesis (Western Ontario, etd 8205), on modular and parallel subresultant chains in Z[x, y]. Before `zbichain`.
6. Monagan and Paluck 2025, a black-box gcd by Hensel lifting (square-free parts of bivariate images). Before `zbigcd` and `zbisqfree`.
7. arXiv 2609.08074 (September 2026), sparse gcd asymptotically linear: to confirm it offers nothing for dense inputs, as Huang–Monagan 2026 (read) states for theirs. Before `zbigcd`.

The generic-position resultant algorithms (Villard's line, van der Hoeven–Lecerf) are randomized. They are adopted only with a deterministic certificate and a measured win, and otherwise recorded as read.

## Measurements

Chrome 158 SIMD decides; native and Firefox are reported. Where an engine or a size points the other way, the choice comes back to the owner.

1. The square-free split over Z[x, y]: route A against route B.
2. The bivariate resultant: tiles against per-point scalar chains; the SIMD lanes against the benchmark's figures.
3. The fixed divisor: the remainder tree with and without it, and X1b's largest split end to end (today 14.1 s in Chrome, 5.9 s of it in the reductions).
4. Only if the reading finds a deterministic polynomial-matrix resultant: against evaluation and interpolation at our degrees.

## Order of work

1. **Records:** the dossier's `x1c-plan.md`; `decisions.md` (bigint inside X1c, handoff review); the journal.
2. **The interface note for the Equation session** (`.task_tmp/graph-research/` and `~/Downloads/`, no personal data), which the owner hands over.
3. **Reading 1–5, then:** `zbipoly`, `bigrid` and `zbichain` with the referee.
4. **Reading 6–7, then:** `zbigcd` and `zbisqfree` (both routes).
5. **After Equation's answer:** the fixed divisor with its checks, then wired into `crt::Moduli`.
6. **Measurements 1–4;** adopt.
7. **The replay** and its pin.
8. **Planted faults** (`.task_tmp/graph-x1/mutations/x1c-mutations.py`), on the final code.
9. **One full run** (`--print-scope` first; with `rezanova-bigint` changed it widens to its dependents, as AGENTS.md requires for shared modules), then the static checks.
10. **Report;** the commit on the owner's word.

## Verification

Every check compares against an independent reference.

- **Bivariate arithmetic:** against schoolbook definitions.
- **Resultant and chain:** against a referee that specialises at integer points x₀ keeping both degrees, takes X1b's univariate J·Hbez referee there, and interpolates exactly over Q. That referee is itself checked against bivariate Sylvester determinants (Bareiss over Z[x]) on small cases. Inputs include:
  - degree drops at grid points (lc_y vanishing on the grid: x − 1, x² + 1);
  - common components (Res = 0);
  - defective chains (y^d + c(x));
  - the benchmark's adversarial families: cancelling, Lissajous, logistic, product curves.
- **gcd:** by its definition (divides both; cofactors coprime by the referee's resultant), with planted unlucky primes and unlucky points.
- **Square-free split:** by its definition; both routes agree; planted bad points and primes.
- **The fixed divisor:**
  - against `checked_div_rem_euclid` on random and edge values, natively for both digit sizes;
  - against JavaScript's BigInt in both WebAssembly builds (`rezanova-bigint-check`);
  - existing bigint tests unchanged.
- **Same bits:** the X1c digest pinned for both digit sizes and matching in both WebAssembly builds; X1a's, X1b's and K1's digests unchanged.
- **Before the commit (once, on the final code):**
  - planted faults, survivors examined;
  - `npm run test:rust-core` with its widened scope;
  - license headers, file sizes, memory protocol, `git diff --check`.

## Out of scope

- X2's root isolation, and anything visible.
- Factorisation into irreducible components.
- Sparse gcd algorithms.
- Publishing `rezanova-bigint`.
- Any other bigint change: each one is asked first.

## Risks

- **Size:** a degree-30 curve gives deg_x R ≤ 870 and about 4,000 primes. The tiles, SIMD and the fixed divisor carry the time; measured.
- **Degree drops:** the specialisation lemma and the coset rule, each tested on planted grids.
- **Equation's answer** may reshape the divisor's interface. The bigint part waits for it and the rest of X1c goes ahead.

## Changes approved during the gate

- **2026-12-15, before the code (owner, dialog: "Drop it from X1c"):** the `rezanova-bigint` fixed divisor does not pay (prototype measured, `x1c-measurements.md` §1); X1c makes no bigint change, needs no handoff to Equation, and its checks stay on Graphing's two crates.
- **2026-12-15, during the reading (owner: "we need a handoff for gemeni at the end before we start the building so we get suggestions"):** after the reading and before any X1c code, a handoff for Gemini goes to `~/Downloads/` (no personal data); its suggestions come back through the owner and are checked one by one against the literature and X1a/X1b's code before the build starts (leads only).
- **2026-12-15, after the outside review's round 4 (owner, dialog: "Add all three"):** X1c also gives Res_x (by swapping the variables), the contents in both variables, and the chains of the y-truncations F_ℓ from one shared grid evaluation, because Bisolve, GeoTop and Diatta et al. need them (checked in the research notes). No shears.

## Progress

- **2026-12-15, reading closed** (notes X1-bv … X1-cb in the research notes; eight sources read in full, none brought by the owner — every one was on the authors' or arXiv's own pages):
  - Hyun–Neiger–Schost 2019 (8/8), Villard JSC 2025 (21/21), Asadi's thesis (157/157), Monagan–Paluck 2025 (9/9), Huang–Gao arXiv 2609.08074 (88/88), Pernet–Signargout–Villard J. Complexity 2023 (31/31, the author's copy), and the newest, Villard arXiv 2611.07786 (11/11, division-free determinants over a ring).
  - Item 4 of the reading list ("Monagan–Pearce, output-sensitive Collins") is Monagan's 2005 paper, read in the X1 reading; there is no separate paper.
  - **Adopted:** Asadi's Thm 8 (= von zur Gathen–Gerhard Thm 6.51), deg_x sRes_k ≤ (m + n − 2k)·d with d = max deg_x, so each index of the chain gets its own number of points and its own bound.
  - **Confirmed:** dense evaluation and interpolation (Collins, Brown) at our sizes (the polynomial-matrix crossover is near partial degree 400; ours are 30–60); square-free route A (the y-primitive part split per image, the y-content apart); rational reconstruction of the monic gcd as a candidate; exact final checks.
  - **Refused:** every randomized or generic-only route (Villard 2018/2025, Pernet–Signargout–Villard, sparse gcds), stabilization stops, probabilistic verification.
  - Measurement 4 of the plan does not run: no deterministic polynomial-matrix resultant was found.
- **2026-12-15, per-index degree bound found while writing the handoff:** a row and column weighting of the j-th subresultant matrix gives deg_x sRes_j ≤ (p − j)(q − j) − (p − m)(q − n) (p, q total degrees, m, n y-degrees). Checked by exact computation on 544 nonzero sRes_j (`.task_tmp/graph-research/x1-checks/sres_total_degree.py`): it always holds, is attained in 432 and is below Thm 8's in 534. It is to be used with the minimum of both bounds once its citation is checked (asked in the handoff).
- **2026-12-15, the Gemini handoff is out:** `~/Downloads/graphing-x1c-plan-review-round-4.md` (copy in `.task_tmp/graph-research/gemini/`; no personal data). Eight questions: per-index bounds, the chain at degree drops, gcd normalisation, the bivariate gcd proof, the two square-free routes, fewer (prime, point) pairs, consumers, errors. The build waits for the reply the user brings; each lead is checked before use.
- **2026-12-15, round 4 checked** (research notes, "X1c — outside review round 4"; three new exact checks in `.task_tmp/graph-research/x1-checks/`):
  - **Taken without a trade-off:** assignment bounds per index (max-weight matching of the entries' x-degrees, U_j; min-weight matching of their x-valuations, L_j; U_j − L_j + 1 points, values divided by x₀^{L_j}), together with the closed form and Thm 8; the gcd proof written exactly (points not roots of both lc_y, the proof closed on the γ-scaled candidate before pp_y, the x-degree sums checked against the number of points); route B's deterministic line search (a ∈ 0..D, then b ∈ 0..D(D − 1)) and its candidate named (per-image square-free parts with the contents); route A's bad-point bound D² per prime.
  - **Verified facts kept for the record, design unchanged:** at a point where both lc_y vanish every sResP_j (j < min(m, n)) is 0; where only Q's degree drops, BPR p. 317 (no sign); where only P's drops, a sign derived and checked here. The coset rule stays for chains (already built and verified; the formulas would add code paths for no measured gain).
  - **Refused:** 62-bit primes to halve the prime count (measured 7–8× costlier per bit); shears; the reply's signs for degree drops (wrong for BPR's convention); its citations that do not resolve (listed in the notes).
- **Next:** the build: `zbipoly`, `bigrid`, `zbichain` with the referee, then `zbigcd`, `zbisqfree` (routes A and B), then the consumer entry points.
