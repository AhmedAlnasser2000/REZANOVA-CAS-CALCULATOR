# Measurement Uncertainty — Handoff for Review

Date: 2026-12-02. Status: **decided by the user; one outside review requested before building.** Not built.

**Outcome of the review (Gemini, 2026-12-02):** recorded in the [specification](units-dimensions-spec.md), §16. The decisions and our corrections to the review are in the [round-2 handoff](uncertainty-review-outcome-handoff.md). In short:
- whole-system implicit propagation;
- the exact k-σ ellipsoid range, included in the Phase 2 wave;
- second-order terms as an expandable note only;
- the worst-case box labelled as such;
- parentheses before the unit;
- °C and dBm uncertainties are differences or gains;
- CODATA examples fixed (G is uncorrelated with the other constants).

This handoff is written for an outside reviewer who has not seen the repository. The authoritative record is the [units, dimensions and uncertainty specification](units-dimensions-spec.md), §16. Mockup 35 accompanies it (with units mockups 27–34 and 36 for context).

We ask for suggestions, risks and better alternatives (§5), with real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench. **Equation**, its universal solver, gives exact answers, each verified independently, or a typed refusal, and never a partial answer.

**The rules that shape this design:**
- **Exact and verified;** no partial answers.
- **No caps:** runs end only at typed work, memory or Stop limits.
- **No heuristics without the user's approval.**
- **No hidden modes;** nothing guessed silently.
- **No AI in the editor.**
- **No outside math libraries,** at runtime or in tests.
- **No shared math logic between workspaces.**

**What is already decided:**
- **Units** (the specification §1–§15): explicit upright unit tokens; dimensions deduced by exact linear algebra; values converted exactly to coherent SI; answers keep their units inside the formula.
- **Physical constants:** exact ones follow the 2019 SI definitions; measured ones follow CODATA 2022, including its published correlations.
- **Equation's answer** has an Exact / Decimal / Both toggle and a separate "Substitute values" control.

## 2. The problem

"12.3 ± 0.1 m" can mean three different things:
- a standard uncertainty (1σ);
- an expanded uncertainty (k·u, often k = 2);
- guaranteed bounds, or a tolerance.

In a math row, x = 2 ± 1 already means two values (1 or 3), and 12.3(1) reads as a product.

## 3. Decisions (user, 2026-12-02)

1. **Explicit uncertainty token.**
   - A plain ± keeps its maths meaning.
   - Uncertainty is a dedicated token that looks different, stored inside the token's LaTeX. It is entered from the keypad, from completion, from the meaning menu on ±, or by pasting (siunitx `\qty{12.3(1)}{m}`).
2. **Four kinds of input:**
   - standard uncertainty u;
   - expanded uncertainty U with k stated (stored as u = U/k, with k kept);
   - bounds;
   - relative uncertainty (an input form of any of them).
3. **Propagation:**
   - **Bounds:** the exact range of the answer while the inputs range over their bounds, computed by our own engine (CAD and quantifier elimination). It is guaranteed; hard cases end in a typed work stop.
   - **Standard and expanded:** the GUM law of propagation (JCGM 100:2008, §5), with exact derivatives (implicit solutions through the implicit function theorem), evaluated exactly.
     - It is always labelled "GUM first-order estimate".
     - An action "show the exact range over ±k·u" gives a guaranteed comparison.
     - Where a needed derivative does not exist (a double root, a pole), a typed refusal suggests using bounds.
   - **No Monte Carlo** (JCGM 101): it is not deterministic.
4. **Correlations:** inputs are independent by default, shown on a chip, and a correlation can be declared. CODATA constants use CODATA's correlation coefficients.
5. **Mixed kinds** are a blocking error with fixes: either treat the bound as rectangular, u = a/√3 (GUM 4.3.7), or treat u as bounds ±k·u.
6. **Display:**
   - **Decimal:** value ± u in GUM §7 style (u to two significant digits, the value rounded to match), plus a concise option, 60.0(24). The kind is stated, and k when expanded.
   - **Exact:** the exact value and the exact uncertainty expression.
   - **Bounds:** the exact interval.
   - **No significant-figures rules.**
7. **Placement:** the token is reserved in Wave 0 (with units), and uncertainty is built right after units in Phase 2. It belongs to Equation only.

## 4. Worked examples (expected)

| Input | Expected |
| --- | --- |
| d = 150 km, u = 1 km; t = 2.5 h, u = 0.1 h; v = d/t | v = 60 km/h; u(v) = √(0.4² + 2.4²) = √5.92 ≈ 2.43 km/h; displayed 60.0 ± 2.4 km/h, labelled "GUM first-order estimate, inputs independent" |
| The same inputs as bounds | v ∈ [149/2.6, 151/2.4] km/h exactly (about 57.31 to 62.92) |
| x = 2 ± 1 (plain ±) | x = 1 or x = 3 |
| A bound and a standard uncertainty in one problem | the mixed-kinds error with two fixes |
| x² = c with c = 0 ± 0.1 (standard) | a typed refusal: the derivative does not exist at the double root; use bounds |
| E = h·f with f measured (standard u) | u(E) = h·u(f), exact, since h is exact |
| An answer combining G and mₑ | the GUM estimate using the CODATA 2022 correlation coefficient |

## 5. Questions for the reviewer

1. **Semantics.**
   - Is the four-kind model complete? Consider asymmetric uncertainties (+0.2 / −0.1), one-sided limits, and digits-only precision such as "12.30".
   - How should they be represented and displayed?
2. **GUM first-order.**
   - What is the safest way to present an approximation inside an exact system?
   - Are there deterministic, exact checks (not thresholds) that tell the user when first-order may mislead? For example, comparing it with the exact range over ±k·u, or with second-order terms.
3. **Exact range for bounds.**
   - What are the pitfalls of computing the exact image of a box under an implicitly defined solution, such as several solution branches or a branch switching inside the box?
   - How should an answer with several branches present its uncertainty?
4. **Correlations.**
   - How should users declare correlations (a coefficient, a covariance, a shared source of error)?
   - How do other systems keep correlations through intermediate results? For example, x − x should have zero uncertainty, which first-order GUM gives only if correlations are tracked.
5. **Expanded uncertainty.**
   - Is storing u = U/k sound when the source distribution isn't normal?
   - Should the effective degrees of freedom (Welch–Satterthwaite, GUM Annex G) be supported, or left out?
6. **Display.** The GUM §7 rounding and concise notation; uncertainty with units and with Exact mode; how History replay stays exact.
7. **Prior art** to learn from without using as a library: for example, mpmath's interval arithmetic, the Python `uncertainties` package (correlation tracking), Mathematica's `Around`, and GUM workbench tools.
8. **Risks.** Conflicts with the units decisions, or anything that would fail at scale.

## 6. Please do not propose

- Monte Carlo or any non-deterministic method;
- hidden defaults, silent conversions between kinds, or significant-figures rules;
- outside math or uncertainty libraries at runtime or in tests (cite them as prior art only);
- time caps.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
