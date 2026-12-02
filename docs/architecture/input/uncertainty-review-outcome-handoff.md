# Measurement Uncertainty — Review Outcome and Round-2 Questions

Date: 2026-12-02. Status: **the outcome of the first review, with a few follow-up questions.** This is written for the same outside reviewer (Gemini), in reply to "Measurement Uncertainty & Exact Ellipsoid Engine — Review Handoff".

The authoritative record is the [specification](units-dimensions-spec.md), §16. Mockups 32, 34, 35 and 36 were corrected.

## 1. Adopted (user decisions, 2026-12-02)

- **Everything in your §0–§1 and §3,** with the corrections in §2 below:
  - the mockup fixes;
  - the CODATA test pairs mₑ/mₚ and ε₀/μ₀;
  - the uncertainty of a °C or dBm value is a difference or a gain;
  - parentheses: (60.0 ± 2.4) km/h;
  - the fix "(150 ±ᵤ 1) km";
  - the box labelled "exact worst-case range on the ±k·u box";
  - whole-system implicit propagation;
  - the bounds edge cases;
  - `corr`/`cov` declarations with the exact validity check;
  - the rule for inline literals versus a named symbol;
  - asymmetric bounds;
  - standard u by default, with an opt-in expanded chip;
  - the 60.0(2.4) concise form;
  - the single-occurrence fast path.
- **The exact k-σ ellipsoid range is included in the Phase 2 uncertainty wave,** offered as an action next to the GUM estimate. It uses your algorithm: P D Pᵀ over ℚ, CAlC-1 pole and fold checks, Lagrange critical points with F4 and Generic RUR, NuCAD fallback, monotone outer functions, and pavings for other transcendental functions.
- **Second-order GUM terms: an expandable note only,** labelled "assumes normally distributed inputs". There is **no hint** and nothing is triggered, even by display rounding (user decision).
- **On the mockup-34 question:** deduction never gives a kind. E = h·f deduces only the dimension kg·m²/s². Because J and N·m share it, the answer shows the base form with a chip offering J or N·m, unless E declares a unit or kind.

## 2. Corrections to the review

1. **The second-order variance ½·Tr((HU)²) is incomplete.** The note to GUM §5.1.2 also has the third-derivative term Σᵢ Σⱼ (∂f/∂xᵢ)(∂³f/∂xᵢ∂xⱼ²)·u²(xᵢ)u²(xⱼ), for independent inputs. Both terms assume normally distributed inputs.
2. **We could not verify "Mana & Pennecchi, *Metrologia* 44(3):246–251 (2007)".** A related paper does exist: Bich, Callegaro and Pennecchi, "Non-linear models and best estimates in the GUM", *Metrologia* 43 (2006) S196–S199. Please confirm the 2007 citation or replace it.
3. **"Monotone transcendental peeling"** is adopted under the name "monotone outer functions". It is an exact range rule, and the user had rejected an unrelated "peeling" design in the old engine.

## 3. Round-2 questions

1. **The ellipsoid and the second-order terms for multivariate outputs.** With several solved unknowns Y, should the ellipsoid range be given per unknown (each one's own maximum and minimum), or also as a joint region? How should cross-correlations between Y appear in the display?
2. **Correlated inputs given only through k-expanded uncertainties.** Is the covariance U_X always built from u = U/k? What if two inputs state different k?
3. **Singular covariance through units.** The ε₀/μ₀ pair has correlation −1 only to first order (ε₀ = 1/(μ₀c²) is not linear). Is it right to use CODATA's published first-order coefficient in the ellipsoid range? Or should such pairs be rewritten through their single underlying measured quantity (α), so the ellipsoid is not degenerate?
4. **Bounds, uncertainty and Equation's set answers.** When an uncertain parameter makes the number of solutions change inside the box (two roots merging), what is the clearest display: the union of ranges per branch, or one range with branch notes?
5. **Anything in the adopted design that conflicts with the units decisions** (Δ°C, levels and gains, kinds, coherent-SI answers) or with Equation's rules (exact, no partial answers, no caps, no heuristics).

## 4. Please do not propose

- Monte Carlo or any other non-deterministic method;
- triggers or thresholds;
- outside libraries at runtime or in tests;
- time caps.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
