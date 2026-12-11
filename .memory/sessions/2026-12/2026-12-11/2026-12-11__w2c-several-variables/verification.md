# W2c verification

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

## Gates (backend)

- **`npm run test:rust-core`** (scoped: rezanova-equation, rezanova-equation-wasm, rezanova-spike; 23 steps) on commit 15/n's code: passed. Format, clippy on four targets (64- and 32-bit digits, WebAssembly plain and SIMD), the tests on both digit sizes, the optimised vectors and benchmark on both digit sizes, both WebAssembly builds with the spike's and the Equation module's parity.
- **The vectors lane** after re-recording: 7 of 7 tests pass; base, polynomial and route vectors and their pins unchanged; responses tally unchanged (5,693 exact).
- **The benchmark lane:** grades unchanged.
- **Library tests:** 358 pass (both feature sets clean under clippy).

## Mutations (backend)

Each applied alone, the named tests run, the source restored (`git status` clean after every run). Eleven of twelve caught:

| # | Mutation | Verdict | Caught by |
| --- | --- | --- | --- |
| 1 | Lecerf 2010: the kernel's dimension not checked (t = 2 taken as irreducible) | caught | `two_variables` |
| 2 | Lecerf 2010: a partition accepted without the exact product | caught | `lecerf::tests::a_wrong_partition_is_refused_by_the_exact_product` |
| 3 | EEZ without its leading coefficients | caught | `methods_stay_within_twice_their_measured_work` (the subset fallback answers, past the budget) |
| 4 | The proof accepts a candidate without exact division | caught | `the_proof_refuses_a_candidate_that_does_not_divide` |
| 5 | The hybrid without Lee's stage-wise degree conditions | survived, by design | The lifting's bounds are F's full partial degrees, so a degree dropped at a stage is still lifted correctly; the condition is Lee's precondition for his sparse lifting, kept as a cheap guard |
| 6 | The hybrid without Kaltofen's leading coefficients | caught | `kaltofen_finds_each_factors_leading_coefficient` |
| 7 | CAD: the factors not made coprime | caught | `cad::suite_tests` (two) |
| 8 | The product split takes a factor free of the target | caught | `the_product_split_refuses_a_factor_free_of_the_target` |
| 9 | Deflation without the second factoring step | caught | `shortcuts_contents_and_squares`, `cad_projection_keeps_irreducible_factors` |
| 10 | The square-free certificate always says square-free | caught | `shortcuts_contents_and_squares`, `each_method_alone`, the budget test |
| 11 | Lecerf 2007: the kernel's dimension not checked | caught | `lecerf2007_shears_when_the_main_degree_is_below_the_total` |
| 12 | The cap keeps its stop | caught | `the_cap_returns_none_and_clears_its_stop`, `cad_projection_keeps_irreducible_factors` |

The first run caught seven; mutations 2, 4, 6 and 8 were caught after the four targeted tests above were added (and, for 2 and 8, after the runner's test filters named them).

Every setting of `Factoring.mv2` and `Factoring.mvn` gives the same factorization on every unit-test case and on every measured case (the measurement asserts it): the methods forced to each other change no answer.
