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
