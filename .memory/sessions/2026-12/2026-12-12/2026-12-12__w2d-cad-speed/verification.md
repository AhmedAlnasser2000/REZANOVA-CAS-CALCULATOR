# W2d verification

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

## Mutations (backend)

Each mutation was applied alone and the named tests were run. The file was then restored from git, and `git status` showed only the intended changes after the batch. Ten of ten are caught. Mutation 9 survived at first: the zero test's unit test had no fibre root below the coordinate. The test now has one (y − 1 at (√2, ±√2)), and the mutation is caught.

| # | Mutation | Verdict | Caught by |
| --- | --- | --- | --- |
| 1 | Known zeros: an atom taken as zero at any basis element's root, not only its divisors' | caught | `cad::leaf_tests` (four, among them `an_equational_constraint`, `exact_zero_signs_give_the_same_decomposition`) |
| 2 | Sectors only for an open formula under ∀ | caught | `bound_levels_by_sectors_give_the_same_answers`, `quantifiers_are_eliminated_into_regions_of_the_free_names` |
| 3 | The gcd over K taken from the PRS element of highest degree | caught | `sector_samples_separate_the_distinct_roots`, `field_sectors_give_the_same_truths` |
| 4 | Isolation over K drops the intervals that hold one root | caught | `cad::field_roots::tests` (three), `field_sectors_give_the_same_truths` |
| 5 | A bound level decided by its first sector | caught | `field_sectors_give_the_same_truths` |
| 6 | The verifier lifts sectors only where the solver would not (decision 51 widened) | caught | `bound_levels_by_sectors_give_the_same_answers`, `quantifiers_are_eliminated_into_regions_of_the_free_names` |
| 7 | Homogeneity: the v < 0 case merged for odd degrees | caught | `the_homogeneity_split_gives_the_same_answers` |
| 8 | The tower norm skips eliminating a coordinate | caught | `the_tower_norm_finds_the_same_roots`, `the_tower_norm_has_the_towers_degree` |
| 9 | Exact zeros: a fibre root at or below the coordinate counts as it | caught (after the added case) | `vanishes_exactly_decides_zeros` |
| 10 | Verifier orders cross quantifier blocks | caught | `bound_variables_move_only_within_their_block` |

## Visual evidence (ui; Playwright, AGENTS.md's visual-output rule)

The five stress cases that now finish, on the real Equation page:
- **The setup:** production build (`npm run build`), `vite preview`, Chromium at 1280 × 900. Each row was set through the page's math field, and Solve for was the benchmark's targets: every parameter the page offered was moved to Solve for, giving x, y and z for the regions and M for case 8.
- **The spec:** a scratch spec (`e2e/scratch-w2d.spec.ts`, not committed), run with traces off.
- **The screenshots:** in `screenshots/` here, each with the "Verified exactly" card open.

A first run left Solve for as the page chose it (x alone, with y and z as parameters). That is a different problem, which the page answered "Not solved yet: inequalities inside a system are coming in a later update". It is not counted here.

| Case | Solve for | What the page shows | Browser time (page's work count) |
| --- | --- | --- | --- |
| w2-cadspeed-008 (IMO 2006 P3) | M | M ∈ [9√2/32, ∞) as a stacked fraction; "Verified exactly: Every endpoint and every interval was checked exactly against the original rows." | 10.6 s (462,838,482, as native) |
| w2-cadspeed-005 | x, y, z | two cells with z = r₄ and four named roots with their equations; "Verified exactly" | 0.8 s |
| w2-cadspeed-006 | x, y, z | a case split over x with radical bounds √(2 − x²), √(x³) and named roots; "Verified exactly" | 1.6 s |
| w2-cadspeed-002 | x, y, z | a long case split (17 named roots) with z = ±√(4x² − y⁴ − x⁴ − 2x²y² − 4y²); "Verified exactly" | 21.3 s (2,064,532,764, as native) |
| w2-cadspeed-007 | x, y, z | y and z as stacked radical fractions in x on −1 < x < 0, 0 ≤ x ≤ 1, 1 < x < r₁, and the point x = r₁; "Verified exactly" | 44.9 s (8,528,151,401, as native) |

**The region cards** read "Every cell was checked exactly at a sample point, and a second decomposition in another variable order agrees." No answer overlaps or is clipped. The long case split of case 2 stays inside its card, checked in crops of the full-page screenshot. "Conditions used", Copy LaTeX and Copy text are shown as on every answer. The preview server stopped with each run.

## Gates (AGENTS.md, workspace-scoped)

Run on the code as at 17/n. The records commits after it change no code.

| Lane | Result |
| --- | --- |
| `cargo test --lib cad` | 42 passed |
| `cargo fmt --check`, clippy with and without `profile` | clean |
| `npm run test:rust-core` (scoped, 23 steps) | passed: 378 tests; recorded vectors with 64- and 32-bit digits; both WebAssembly builds, 5,693 responses exact and 2 by meaning, the digest equal to the pin |
| `npm run test:affected` (unit) | passed: 5 files, 16 tests (`new-equation-blocked`, `feature-probe-registry`, `new-equation/runtime`, `runtime-probes/registry`, `page-reading`); Integration's file not run |
| `npm run build` | passed |
| `npm run test:equation-benchmark` | passed: 363 cases valid; both WebAssembly builds give the pinned grades on 278 cases, 0 differ |
| `npm run test:equation-engine` | passed: both builds 5,695 responses by meaning, with the schema-7 validator's approval; Chromium, 5,695 responses through fresh workers |
| `npm run test:memory-protocol`, `npm run test:file-sizes` | passed |
| Weekly benchmark lane (`REZANOVA_BENCHMARK_WEEKLY=1`, `benchmark_grades_hold`) | first run failed on three grade changes only (008 gap to pass; 006 and 007 gap to review); re-pinned by decision 56 from that run's grades. The re-run on the new pins had not finished when the pull request was opened; its result is recorded at the next gate (user) |

**Not run:** Integration's lanes and files, Notebook, the crusher cases, and the parked slow runs (`--skip slow`, exact test names).

**Cases 6 and 7, checked numerically** against the hand answers in `benchmarks/equation/cases.jsonl` (floating point, away from boundaries):
- **Case 6:** 199,785 (point, root) pairs on the surface within the disc. For each, the page's case split (the root's index among the real roots of z³ − 3xz + 2y in z) agreed with "z > x or yz < 0".
- **Case 7:** 363,906 points on both branches of the curve, plus the isolated point x = r₁, where y = r₂ and z = (3 − √5)/2.
- **Disagreements:** none in either case.
