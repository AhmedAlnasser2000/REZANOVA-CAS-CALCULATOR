# W2e step 1: the verifier in the rational form

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


Date: 2026-12-12. Spec §8.6, decisions 76–78. Gate: backend.

## What changed

`systems/verify_zero_dim.rs` (`zero_dim.rs`: `disk_inverse` made public):
- **The RUR stays xᵥ = gᵥ/g₁.** g₁ is never inverted modulo f (Dahan–Schost 2004). gcd(g₁, f) = 1 is checked.
- **The separating check and the substitution are multiplied through by powers of g₁** (Parisse 2021, Theorem 2):
  - Σ cᵥ·gᵥ ≡ t·g₁ (mod f);
  - g₁^δ·e(g/g₁) ≡ 0 (mod f) for every equation e of total degree δ.
- **Matching claimed points (decision 78):**
  - every coordinate of a solution is a root of its eliminant χᵥ (Stickelberger);
  - certified disks single out one root of χᵥ for gᵥ(τ)/g₁(τ), and one for the claimed value;
  - the claimed value's polynomial must equal that root's irreducible factor;
  - one key per point (the roots its coordinates single out) replaces the pairwise `same_root` search.
- **Unchanged in step 1:** the cofactor-tracked basis, and the Hermite form's rank and signature.

## Measured (the page's limits, 2·10¹⁰ units; `tests/systems_measure.rs`, `GATE0_ONLY`)

Work units. "Node limit" means the answer was verified and then refused by the answer document's 10,000-node limit (open question; already met by Chandra-5 in Gate 0). Raw: `raw/step1.jsonl` (kept version) and `raw/step1-resultants.jsonl` (the first version, minimal polynomials from resultants).

| Case | Gate 0 | Resultants (first version) | Eliminant factors (kept) |
| --- | --- | --- | --- |
| Katsura-4 | solved, 1.17·10⁸ | solved, 4.88·10⁷ | solved, 5.04·10⁷ |
| Katsura-4 over ℂ | solved, 1.54·10⁸ | solved, 6.11·10⁷ | solved, 6.49·10⁷ |
| Katsura-5 | **stopped** | node limit, 4.25·10⁹ | node limit, 2.67·10⁹ |
| Noon-3 | solved, 6.79·10⁸ | solved, 2.46·10⁷ | solved, 2.74·10⁷ |
| Noon-3 over ℂ | solved, 1.96·10⁹ | solved, 4.98·10⁷ | solved, 7.41·10⁷ |
| Noon-4 | **stopped** | solved, 1.07·10¹⁰ | **solved, 1.25·10¹⁰** |
| Reimer-4 | **stopped** | solved, 4.46·10⁹ | **solved, 1.38·10⁹** |
| Chandra-5 | node limit, 2.31·10⁹ | node limit, 1.39·10⁹ | node limit, 1.83·10⁸ |
| Chandra-6 | **stopped** | stopped (one resultant: 1.36·10¹⁰) | node limit, 9.45·10⁹ |
| Eco-7 | solved, 2.16·10⁹ | solved, 5.33·10⁸ | solved, 5.95·10⁸ |
| Cyclic-5 | solved, 3.58·10⁹ | solved, 2.08·10⁹ | solved, 2.75·10⁹ |
| Cyclic-5 over ℂ | **stopped** | solved, 5.42·10⁹ | **solved, 9.23·10⁹** |

- **All six verifier stops of Gate 0 end:**
  - Noon-4, Reimer-4 and Cyclic-5 over ℂ are solved;
  - Katsura-5 and Chandra-6 verify, then meet the node limit.
- **The runs that already finished** use 1.3–40 times less work.
- **What is left on these cases:**
  - Noon-4: the RUR's characteristic polynomials and matrix powers, in the solver and in the verifier (30% each); step 2's target.
  - Cyclic-5 over ℂ: the disk isolation of the points among the eliminants' roots, in the solver (`zd_match`) and in the verifier (`v_match`), 3.24·10⁹ each (35%). Step 2 replaces the solver's matching; the verifier's follows.

## Checks

- `cargo test -p rezanova-equation --lib systems`: 36 passed. Two tests are new:
  - a tampered representation is refuted by the substitution;
  - a near-miss coordinate and a point claimed twice are refuted.
- `cargo fmt --check`, and `cargo clippy --all-targets` with and without `profile`: clean.
- **Vectors lane, 64-bit digits** (`--lib --test vectors --test benchmark -- --ignored --skip slow_`): 12 passed. The response outputs pin is byte-identical (`91051391916 1517375646 fnv1a64:26fb492cf8d3b8e8`), so no recorded vector reaches this verifier path and nothing is re-pinned. The responses match the referee (5,693 exact, 2 by meaning, as before), and `benchmark_grades_hold` passes.
- **Vectors lane, 32-bit digits** (same command with `--features limb32`): 12 passed (4 + 1 + 7), so the pins hold under both digit sizes.
- **The WebAssembly benchmark check** (`npm run test:equation-benchmark`): both builds rebuilt (plain 5,696,799 bytes, SIMD 5,590,777 bytes); 278 cases each, 0 differ from the pinned grades.
- **Mutations (seven, all caught):**
  1. no factor-equality check;
  2. no g₁ powers in the substitution;
  3. separating check without g₁;
  4. no substitution check;
  5. keys from the first coordinate only;
  6. no check that a solution is used once;
  7. (first version) no minimal-polynomial divisibility.

  Mutations 1, 4 and 6 survived until the two new tests were added.
- **Playwright on the Equation page for the newly solved cases:** not run in step 1. It is due before the pull request, as in W2d; until then nothing here is claimed as visually verified.
