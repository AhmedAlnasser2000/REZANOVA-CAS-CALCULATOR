# W2c: the profile of polynomials in several variables at the wiring points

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

Date: 2026-12-11. W2's rule is to profile before building (plan Step 1). The shapes measured here choose between Lecerf's method and Wang's EEZ (decision 22) and go into the handoff.

## How it was measured

- **The runs:**
  - every recorded vector (base, polynomial, responses), as the vectors lane runs them;
  - every benchmark case that is neither parked nor weekly, as the benchmark test runs them.
- **The tool:** W2a's test-only `profile` feature, extended for W2c. A record is made at each place the factorizer will be wired (decision 23):
  - **cad:** each primitive part of positive degree in Lazard's projection (`cad/projection.rs::project`), before the coprime basis;
  - **cells:** each primitive part in the one-parameter cells (`parameters/cells.rs::projection`);
  - **product:** each side the zero-product split sees (`parameters/product.rs::product_factors`) that is not written as a product, read as a polynomial in the target and the parameters.
- **What each record holds:**
  - the shape: the partial degrees of the variables present (main variable first), the total degree, the terms and the coefficient bits;
  - an upper bound on the number of factors: the factor count over ℚ of a univariate image in the main variable, at the first of eight points that keeps the main degree and gives a square-free image.

  The image is observed on a separate context, so the run's work and answer are untouched. A count of 1 proves the polynomial irreducible: a factorization with both factors of positive degree in the main variable would survive at a point that keeps that degree.
- **The command:** `cargo test --profile vectors -p rezanova-equation --features profile --test profile -- --ignored --exact profile_multivariate_shapes` (122 s).

## Result

**Where the factorizer would be reached:**

| Lane | Runs | Reaching cad | Reaching cells | Reaching product | Work in the projections |
| --- | --- | --- | --- | --- | --- |
| base | 16,791 | 0 | 0 | 0 | 0 |
| polynomial | 532 | 0 | 0 | 0 | 0 |
| responses | 5,695 | 100 | 694 | 76 | 53,745,869 (0.06% of the lane) |
| benchmark | 272 | 16 | 11 | 2 | 184,203 (0.00%) |

**The projections cost almost nothing in the recorded runs.** W2c is about capability (closed forms and splits that are not there today), and about the library for W2d, W2e and W5, more than about recorded speed. The method comparison will rest on the stress set more than on these runs.

**The shapes are small and dense; nothing is sparse with many variables:**

| Site | Met | Distinct | Variables present | Total degree | Largest term count | Largest coefficient | Mean density |
| --- | --- | --- | --- | --- | --- | --- | --- |
| cad | 700 | 136 | 1 (39), 2 (51), 3 (35), 4 (7), 5 (2), 7 (2) | mostly ≤ 6; up to 12, and two of 45 | 18 | 13 bits | 0.39 |
| cells | 1,573 | 113 | 1 (7), 2 (106) | mostly ≤ 6; up to 36 | 37 | 16 bits | 0.44 |
| product | 204 | 16 | 3 (13), 4 (3) | ≤ 12 | 8 | 3 bits | 0.20 |

Density is the term count divided by the dense box ∏(dᵢ + 1).

**Most polynomials are proven irreducible by one univariate image:**

| Site | Image irreducible | Image with 2 or more factors | No qualifying point (not square-free, or the degree drops) |
| --- | --- | --- | --- |
| cad | 108 | 11 | 17 |
| cells | 95 | 9 | 9 |
| product | 7 | 7 | 2 |

**The 27 candidates, factored by hand:**
- **cad (11):**
  - eight are univariate, at the projection's first level: x² − 1, x² − 4, y² − 16, x² − x − 2, x³ − 1, x³ + 1, x⁴ + 4 = (x² + 2x + 2)(x² − 2x + 2), and x⁵ − 1. All factor; W2a's `factor_q` already handles them.
  - two factor in two variables: (x + y)⁵ − 1 and (x + y)³ − 1, each with the linear factor x + y − 1 (L620, L129);
  - x₃² − x₂ − x₁ is irreducible (linear in x₁); its image only splits.
- **cells (9),** all of which factor:
  - x⁷'s quadratic, x¹⁴ + (2p − 5)x⁷ + (p − 1)(p − 4) = (x⁷ + p − 4)(x⁷ + p − 1) (L501), and likewise x⁴ + (2p − 5)x² + (p − 1)(p − 4) (L488);
  - (x + p)⁶ − 5(x + p)³ + 4, with three factors (L899);
  - (x + p)⁴ − 5(x + p)² + 4, with four linear factors (L493);
  - x³ − p³, x² − p², (x + p)² − 1 and (x + p)² − 4 (L779, L777, L495, L494);
  - x⁵ + x + 1 = (x² + x + 1)(x³ − x² + 1) (L861).
- **product (7):**
  - three factor: (x + b)² − a² (L778), x² + (a + b)x + ab (L781), and x² + (a + b + 2c)x + (a + c)(b + c) (L782);
  - four are irreducible, being linear in a parameter: x⁶ − ax³ + b, x¹² − ax⁶ + b, x⁴ + ax² + b, and x² + ax + b (w3-par-004).

**So at most about 60 recorded runs can change output** (16 meeting the cad candidates, 36 the cells', 12 the product's, with overlaps). The benchmark's w2-cad-001, w3-qe-001, w3-qe-010 and w3-qe-011 meet univariate candidates. The two cad polynomials of total degree 45 in 7 variables are projection resultants; they are among the "irreducible" or "no point" rows. A factorizer that first tries an irreducible image costs them one univariate factorization.

## What this means for W2c

- **The irreducible-image step comes first:**
  1. content and square-free part;
  2. one good point, its univariate image factored by W2a's `factor_q`;
  3. stop if the image is irreducible.

  This decides about 80% of the distinct polynomials with one univariate factorization.
- **Both methods are measured on small dense inputs:** 2–4 variables, partial degree ≤ 14, total degree ≤ 36, coefficients ≤ 16 bits. Monagan–Tuncer's sparse case does not occur (decision 22).
- **The candidates above are the first test cases and the first changed outputs to review** (decision 23).
