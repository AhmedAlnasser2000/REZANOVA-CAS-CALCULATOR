# W2e step 2: the linear algebra modulo primes (as built)

[agent: claude | model: claude-opus-5-5 | agent_family: opus-5.5 | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: claude | recorded_by_agent_model: claude-opus-5-5 | recorded_by_agent_family: opus-5.5 | attribution_basis: live]

Spec §8.6 step 2 and §8.8; decisions 79–83. Raw data: `raw/step2.jsonl`, all 37 stress cases under the three-minute ceiling (decision 81), with the page's work limit of 2·10¹⁰ units.

## What changed

1. **The representation and the eliminants from primes** (`systems/modular_rur.rs`).
   - **Per prime:** the multiplication matrices as sparse columns, the trace vector τ (τⱼ = Tr(M_bⱼ), one row chain per basis monomial), and the power sums Tr(tⁱ) and Tr(xᵥ·tⁱ) by Krylov products.
   - **From the power sums:** f by Newton's identities, gᵥ by Rouillier's formula, g₁ = f′, and each eliminant's square-free part by Berlekamp–Massey.
   - **Separating form:** the first a of cᵥ = aᵛ whose χ_t is square-free at the first prime, else at the second; twelve tried at each.
   - **Rebuilt over ℚ:** by the Chinese remainder theorem and Monagan's maximal-quotient reconstruction with a running common denominator. A rebuilt polynomial is kept once one more prime agrees.
2. **The exact checks** (`systems/rur_check.rs`), run by the solver and again by the verifier:
   - deg f = D and gcd(f, g₁) = 1;
   - the separating identity;
   - every input substituted, in integers, with one exact division per equation: each equation evaluated by a multivariate Horner scheme, every monomial computed once;
   - each eliminant proven by membership, χ(xᵥ) reducing to 0 modulo the basis.
3. **The claim (decision 79):** the solver's proven representation travels with the outcome (`ProofLog::rur`, in memory only), and the verifier proves it against its own basis.
4. **Systems outside shape position** keep the route over ℚ (decision 80).
5. **Matching:**
   - each eliminant root is refined once per width (`Disks`);
   - gᵥ(τ)/g₁(τ) is evaluated by certified fixed-point Horner at twice the width's bits (`disk_poly_fixed`, as W2d's `disk_value`).
6. **Measurement:** a three-minute wall-clock cut for measurements and tests only, never in the app (decision 81; `profile::set_deadline`, `GATE0_SECONDS`).

## Measured: the whole stress suite

Under the three-minute ceiling: 22 of 37 cases solved, all within it, against 13 at Gate 0. A further 4 find and verify all their solutions within it, but exceed the answer document's 10,000-node limit (decision 83).

| Case | Gate 0 | Step 1 | Step 2 | What stops it |
| --- | --- | --- | --- | --- |
| katsura-3 | solved, 2.8·10⁶, 0.2 s | — | solved, 1.7·10⁶, 0.1 s | — |
| katsura-4 | solved, 1.2·10⁸, 3.1 s | solved, 5.0·10⁷, 1.9 s | solved, 1.3·10⁷, 0.7 s | — |
| katsura-5 | stopped, 2.0·10¹⁰ | node limit, 2.7·10⁹, 40.3 s | node limit, 2.0·10⁸, 5.2 s | answer size (decision 83) |
| katsura-6 | stopped, 2.0·10¹⁰ | — | node limit, 8.6·10⁹, 132.1 s | answer size (decision 83) |
| katsura-7 | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | basis (step 3): `groebner` 68% |
| katsura-8 | stopped, 2.0·10¹⁰ | — | cut at 3 min, 2.0·10¹⁰ | basis (step 3): `groebner` 100% |
| cyclic-4 | refused | — | refused | positive dimension (step 4) |
| cyclic-5 | solved, 3.6·10⁹, 54.5 s | solved, 2.8·10⁹, 75.5 s | solved, 1.1·10⁸, 0.8 s | — |
| cyclic-6 | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | basis (step 3): `groebner` 39%, `groebner_tracked` 23% |
| cyclic-7 | stopped, 2.0·10¹⁰ | — | cut at 3 min, 7.5·10⁹ | basis (step 3): `groebner` 100% |
| eco-5 | solved, 2.5·10⁶, 0.1 s | — | solved, 1.7·10⁶, 0.1 s | — |
| eco-6 | solved, 2.8·10⁷, 1.2 s | — | solved, 1.0·10⁷, 0.5 s | — |
| eco-7 | solved, 2.2·10⁹, 32.0 s | solved, 6.0·10⁸, 27.1 s | solved, 2.9·10⁸, 13.8 s | — |
| eco-8 | stopped, 2.0·10¹⁰ | — | cut at 3 min, 1.9·10⁹ | basis (step 3): `groebner_tracked` 80% |
| noon-3 | solved, 6.8·10⁸, 4.0 s | solved, 2.7·10⁷, 1.1 s | solved, 2.2·10⁶, 0.1 s | — |
| noon-4 | stopped, 2.0·10¹⁰ | solved, 1.2·10¹⁰, 208.2 s | solved, 9.6·10⁷, 1.0 s | — |
| noon-5 | stopped, 2.0·10¹⁰ | — | solved, 9.7·10⁹, 30.5 s | — |
| reimer-3 | solved, 6.1·10⁶, 0.4 s | — | solved, 2.5·10⁶, 0.1 s | — |
| reimer-4 | stopped, 2.0·10¹⁰ | solved, 1.4·10⁹, 31.0 s | solved, 1.9·10⁸, 6.2 s | — |
| reimer-5 | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | real-root isolation (decision 82): 75% |
| chandra-4 | solved, 2.0·10⁷, 0.9 s | — | solved, 7.1·10⁶, 0.3 s | — |
| chandra-5 | node limit, 2.3·10⁹, 18.6 s | node limit, 1.8·10⁸, 2.9 s | node limit, 2.9·10⁷, 0.4 s | answer size (decision 83) |
| chandra-6 | stopped, 2.0·10¹⁰ | node limit, 9.4·10⁹, 77.4 s | node limit, 1.1·10⁹, 4.4 s | answer size (decision 83) |
| chandra-7 | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | real-root isolation (decision 82): 86% |
| boon | solved, 9.2·10⁷, 6.1 s | — | solved, 8.9·10⁷, 4.0 s | — |
| heart | solved, 8.9·10⁸, 15.0 s | — | solved, 8.9·10⁸, 11.3 s | — |
| ipp | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | basis (step 3): `groebner` 100% |
| d1 | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | basis (step 3): `groebner` 59%, roots 25% |
| bacillus | stopped, 2.0·10¹⁰ | — | stopped, 2.0·10¹⁰ | real-root isolation (decision 82): 80% |
| katsura-4-c | solved, 1.5·10⁸, 4.7 s | solved, 6.5·10⁷, 3.0 s | solved, 1.5·10⁷, 0.8 s | — |
| cyclic-5-c | stopped, 2.0·10¹⁰ | solved, 9.2·10⁹, 95.0 s | solved, 2.4·10⁸, 7.1 s | — |
| eco-6-c | solved, 6.5·10⁷, 2.4 s | — | solved, 1.5·10⁷, 0.8 s | — |
| noon-3-c | solved, 2.0·10⁹, 11.4 s | solved, 7.4·10⁷, 1.7 s | solved, 3.4·10⁶, 0.2 s | — |
| reimer-3-c | solved, 1.4·10⁷, 0.5 s | — | solved, 5.5·10⁶, 0.3 s | — |
| chandra-4-c | solved, 2.0·10⁷, 0.6 s | — | solved, 7.1·10⁶, 0.3 s | — |
| boon-c | solved, 9.2·10⁷, 4.2 s | — | solved, 8.9·10⁷, 4.1 s | — |
| heart-c | solved, 9.0·10⁸, 11.9 s | — | solved, 8.9·10⁸, 10.9 s | — |

**Notes:**
- **Every solved case's point count** equals the earlier runs' and the suite's published count; for example, Noon-5 has 11 real points (PHC Table VII).
- **Under the work meter:** every integer multiplication is charged as schoolbook in its word lengths, so Kronecker products are charged quadratically in their packed size. Noon-5 used its whole budget in 34 s before the Horner scheme.

## Checks

- `cargo test -p rezanova-equation --lib systems`: 43 passed. Seven tests are new:
  - four for the modular helpers (Newton's identities, Berlekamp–Massey, maximal-quotient reconstruction, agreement before a rebuild is kept);
  - a claim and seven tampered claims (f moved, y's numerator given as x's, another separating form, g and g₁ times f, degree 5 for dimension 4, an eliminant missing roots, no eliminants, another system's representation);
  - each coordinate's own eliminant (x² = 2, y = x + 1);
  - a double solution taking the route over ℚ.
- `port4_leaf_modules_match_the_referee`: passes, with the same results and node counts.
- `cargo fmt --check`, and clippy with and without `profile`: clean.
- **Twelve mutations, all caught:**
  1. no substitution check;
  2. no separating check;
  3. no degree check;
  4. eliminant membership always holds;
  5. no count check with a claim;
  6. divisibility always holds;
  7. a separating form over ℚ off by one;
  8. no gcd check;
  9. the claim ignored;
  10. Newton's sign flipped;
  11. eliminants from M_t;
  12. Horner dropping terms.

  Mutations 8 and 11 survived until their tests were added.
- **Vectors lane under 64-bit and 32-bit digits** (`--profile vectors --lib --test vectors --test benchmark -- --ignored --skip slow_`), on the final code (29/n):
  - 64-bit: 4 lib, 1 benchmark and 7 vectors tests passed (vectors 193 s);
  - 32-bit (`--features limb32`): the same 12 passed (vectors 203 s);
  - pins byte-identical, so nothing was re-pinned.
- **`npm run test:equation-benchmark`:** 363 cases valid and read as stored; both WebAssembly builds (plain and SIMD) give 278 cases with 0 differing from the pinned grades.
- **Playwright on the Equation page for the newly solved cases:** not run yet. It is due before the pull request.
