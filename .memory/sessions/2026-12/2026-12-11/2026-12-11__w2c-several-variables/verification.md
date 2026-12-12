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
- **`npm run test:rust-core` again on 18/n** (`b246907e`; 16/n–18/n changed tests, one visibility and the benchmark files): passed, every step (format; clippy on 64- and 32-bit digits and both WebAssembly targets; the tests on both digit sizes; the optimised vectors (7 of 7) and benchmark on both digit sizes; both WebAssembly builds with the spike's and the Equation module's parity, product exports and harness).
- **The vectors lane** after re-recording: 7 of 7 tests pass; base, polynomial and route vectors and their pins unchanged; responses tally unchanged (5,693 exact).
- **The benchmark lane:** grades unchanged.
- **Library tests:** 359 pass after the bad-prime test (both feature sets clean under clippy; format clean).

## The Equation checks (backend and ui)

- **`npm run test:equation-benchmark`:** 355 cases valid; the stored requests read as stored; both WebAssembly builds (plain and SIMD) grade the 278 per-PR cases with 0 differences from the pinned grades, the six new W2c cases included.
- **`npm run test:equation-engine`:** both builds give the same digest (`fnv1a64:776ea027e922e1d0`), the 5,695 responses by meaning with the schema-7 validator's approval and 3,472 previews; the browser check through fresh workers in Chromium (build choice, previews, memory stop, crash, Stop) passed (1.9 min).
- **The affected TypeScript tests:** `npm run test:affected --list` selects five unit files and no UI file. One is Integration's (`src/lib/calculus/new-integration/runtime.test.ts`), which this session never runs (user); the other four were run directly, with `src/lib/new-equation/bridge/page-reading.test.ts` (seam 1): 5 files, 16 tests passed. No TypeScript changed; the requests the page reads are unchanged.

## The benchmark cases (proposed for approval with the pull request)

| Case | Rows | Hand answer | The page's text | Grade |
| --- | --- | --- | --- | --- |
| w2-mvfact-001 | x² − a² = 0 | x = ±a | x = a, x = −a | pass |
| w2-mvfact-002 | x(x + a) + b(x + a) = 0 | x = −a, −b | x = −b, x = −a | pass |
| w2-mvfact-003 | x⁵ − ax³ = 0 | 0; ±√a for a > 0 | If a ≤ 0: x = 0; Otherwise: x = 0, √a, −√a | pass |
| w2-mvfact-004 | (x² + a)² − 5(x² + a) + 4 = 0 | ±√(1 − a) for a ≤ 1, ±√(4 − a) for a ≤ 4 | the same cases with √(−4(a − 1))/2 and √(−4(a − 4))/2 | weaker form |
| w2-mvfact-005 | x² + (a + b)x + ab = 0 | x = −a, −b | x = −b, x = −a | pass |
| w2-cad-003 | x² − y² > 0, x > 0 | 0 < x, −x < y < x | x > 0 and −x < y < x | pass |

Every other grade and page text in `report.md` is unchanged; the weekly cases keep their recorded text.

## Visual evidence (ui; Playwright, AGENTS.md's visual-output rule)

The six cases on the real Equation page: production build (`npm run build`), `vite preview`, Chromium at 1280 × 900, each row set through the page's math field, "Solve for" as the page chose it (x; x and y for the region), solved with the page's limits. A scratch spec was used, not committed. The screenshots are in `screenshots/` here (PNG, as W2b's).

| Case | Solve for | What the page shows | Browser time |
| --- | --- | --- | --- |
| w2-mvfact-001 | x | x = a, x = −a, "Verified exactly" | 0.2 s (54 ms, 65,336 work units) |
| w2-mvfact-002 | x | x = −b, x = −a, "Verified exactly" | 0.2 s (67 ms, 224,878) |
| w2-mvfact-003 | x | If a ≤ 0: x = 0; Otherwise: x = 0, x = √a, x = −√a; "Verified exactly" | 0.2 s (82 ms, 136,300) |
| w2-mvfact-004 | x | three cases (a ≤ 1, 1 < a ≤ 4, a > 4), the roots √(−4(a − 1))/2 and √(−4(a − 4))/2 as stacked fractions; "Verified exactly" | 0.2 s (133 ms, 503,025) |
| w2-mvfact-005 | x | x = −b, x = −a, "Verified exactly" | 0.2 s (68 ms, 209,069) |
| w2-cad-003 | x, y | x > 0 and −x < y < x, "Verified exactly" | 0.1 s (46 ms, 31,003) |

Nothing overlaps or is clipped; the conditions, Copy LaTeX and Copy text are shown as on every answer.

**The detail cards**, opened in a second run whose full-page screenshots are the ones kept (times above are the first run's):
- **"Verified exactly":**
  - the two answers with cases (003, 004) say "Each case was checked exactly at parameter values covering every case, and the cases cover every parameter value. Each solution was substituted back into the original rows exactly, and the engine proved there are no others.";
  - the three answers without cases (001, 002, 005) say the last sentence only;
  - the region says "Every cell was checked exactly at a sample point, and a second decomposition in another variable order agrees.".
- **"Conditions used":** "No restrictions: every expression is defined everywhere." on all six.

The preview server stopped with each run.

## Mutations (backend)

Each applied alone, the named tests run, the source restored (`git status` clean after every run). Thirteen of fourteen caught:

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
| 13 | A lifting prime accepted when the image is not square-free modulo it (EEZ, the hybrid, the subsets) | caught | `a_first_prime_dividing_every_images_discriminant_is_passed_by` (`factor_zx` returns an error) |
| 14 | Lecerf 2010: a prime dividing the fibre's discriminant accepted | caught | the same test (an error) |

The first run caught seven; mutations 2, 4, 6 and 8 were caught after the four targeted tests above were added (and, for 2 and 8, after the runner's test filters named them). Mutations 13 and 14 (spec §6.4's "a prime dividing the resultant accepted") survived at first: the word primes lie just below 2²⁶, so no test met a bad prime. The test added builds (x − y)(x − y − p₀)(x + y² + 1), every image of which has a double root modulo the first word prime p₀, in two variables and, with z, in three; every method must pass p₀ by.

Every setting of `Factoring.mv2` and `Factoring.mvn` gives the same factorization on every unit-test case and on every measured case (the measurement asserts it): the methods forced to each other change no answer.
