# Units, Dimensions and Uncertainty — Specification

Date: 2026-12-01, revised 2026-12-02. Status: **decided by the user. Units and measurement uncertainty (§16) were each revised after one outside review (Gemini, 2026-12-02)** ([units handoff](units-dimensions-handoff.md), [uncertainty handoff](uncertainty-handoff.md)). Not built.

Mockups (images, not in the repository): scenes 27–36. Scenes 27, 28, 29, 30, 32, 33 and 34 were corrected after the review; scene 35 shows uncertainty, and scene 36 shows adding two temperature points; 32, 34, 35 and 36 were corrected again after the uncertainty review.

Units extend the [math input language](math-input-language-spec.md) and follow its rules:
- no silent guessing;
- no hidden modes;
- no AI;
- meanings stored inside each token;
- exact answers, each verified.

## 1. Words

- **Dimension:** what kind of thing a value is. SI has seven base dimensions: length L, mass M, time T, electric current I, temperature Θ, amount of substance N and luminous intensity J. Every dimension is a vector of rational exponents over them (speed is L·T⁻¹).
- **Unit:** a scale for a dimension (m, cm and inch for length). Units of one dimension convert by a factor.
- **Coherent SI:** the SI base units and the units derived from them with factor 1 (m, kg, s, N = kg·m·s⁻², J = N·m …).
- **Kind:** quantities can share a dimension and still be different kinds (energy and torque; frequency and angular speed).
- **Point and difference:** for scales with an offset (°C, °F) and for logarithmic levels (dBm), a *point* or *level* is a position on the scale, and a *difference* or *gain* is a distance between positions.

## 2. Decisions (user, 2026-12-01 and 2026-12-02)

1. **Activation by presence.** A problem with no unit tokens is unchanged. With at least one, a units pass runs before solving.
2. **Where it lives.**
   - The unit registry, the kind table and the dimension check are shared language infrastructure (data and bookkeeping that never evaluates).
   - Each workspace converts values with its own exact arithmetic (the no-shared-math-logic rule).
3. **Pipeline:**
   1. check and deduce dimensions (§4);
   2. convert every value exactly to coherent SI;
   3. solve with Equation's unchanged engine;
   4. attach units to the answer, keeping them inside the formula (§4);
   5. convert to the requested unit (§6).
4. **Typing units.**
   - **Explicit upright tokens,** entered from the keypad's units page, from completion after a number, from the meaning menu on a letter (m → metre), or by pasting.
   - **An italic letter typed by hand is always a name** (5m = 5·m).
   - **Completion after a number (revised after review):**
     - right after a number, the unit list appears from the **first** letter, because many units are one letter (m, s, g, K); elsewhere completion keeps the two-letter rule;
     - **Tab** inserts the highlighted unit;
     - **Enter** inserts only after the highlight was moved with ↑/↓; otherwise Enter solves. Nothing is preselected.
   - **A hint** fires when hand-typed letters right after a number spell a unit, only in problems that already contain unit tokens.
   - **Lexer rule:** `^\circ` directly followed by upright C or F is the unit °C or °F. An explicit product (30°·C) stays an angle times C.
   - **min (the minute) versus `\min`:** `\min` with brackets or a subscript is the operator. The minute is a unit token anyway.
   - **Prefixes bind before powers** (cm² = (cm)²), and at most one solidus may appear without brackets.
5. **Unit systems:**
   - **SI:** the 7 base units (mass prefixes through the gram), the 22 derived units with special names, and the 24 prefixes;
   - **non-SI units accepted for use with SI:** min, h, d, au, °, ′, ″, ha, L (with l accepted on input), t, Da, eV, Np, B, dB;
   - **US customary and imperial,** with exact factors;
   - **CGS mechanical units;**
   - **data units:** bit and byte, with SI decimal prefixes (kB = 1000 B) and IEC binary prefixes (KiB = 2¹⁰ B up to RiB = 2⁹⁰ B and QiB = 2¹⁰⁰ B, from IEC 80000-13:2025). KB is never read as 1024 B.
   - **Gaussian electromagnetic units are refused,** with an explanation (different equations; no exact conversion).

## 3. Declarations (revised after review)

| Form | Meaning |
| --- | --- |
| `var v [km/h]` | a unit; fixes the dimension and the answer unit |
| `param m [kg] > 0` | a unit with a guard |
| `var s [dim: length/time]` | a dimension only; the answer is in coherent SI |
| `var τ [kind: torque]` | a quantity kind; turns on kind checks (§7) |
| `var ΔT [kind: temperature difference]` or `[Δ°C]` | a temperature difference |
| `let g = 9.80665 m/s²` | a known value with its unit |

- **Bare brackets hold only units.** Dimensions and kinds need the `dim:` or `kind:` prefix, so names never collide with unit symbols.
- **Units are allowed in guards and `where` clauses** (`param T [K] where T > 273.15 K`). They are checked in the same pass as the math rows.
- **The editor** has a `[+ unit]` slot. Declarations are never required.

## 4. Deducing dimensions

**Each row gives linear equations over the dimension vectors.** The variable stays an ordinary variable; only what kind of quantity it is gets deduced.
- **Equality and sums:** both sides, and every term of a sum, have equal dimensions. Implicit equations work the same way: x²/a² + y²/b² = 1 gives dim x = dim a and dim y = dim b.
- **Products:** multiplying adds dimensions; dividing subtracts them.
- **Powers:** a constant rational power multiplies the dimension. A non-constant power on a quantity with units is an error.
- **Calculus:** dim(y⁽ⁿ⁾(t)) = dim y − n·dim t; dim(∫ y dt) = dim y + dim t.
- **Functions:** elementary functions need a pure-number argument and give a pure number.
- **Piecewise definitions:** every branch has the same dimension, and branch conditions join the same system.
- **Σ and ∏:**
  - indices and bounds are pure numbers;
  - a Σ summand must not change dimension with the index;
  - a ∏ up to a symbolic n needs a pure-number factor, while a ∏ with constant bounds adds the factors' dimensions.
- **Zero has any dimension** (Kennedy, 2009). x > 0 adds no constraint, and x + 0 = 5 m gives a length. Other bare numbers are pure numbers, so x + 1 = 5 m is a contradiction.

**The system is solved by exact rational linear algebra** before solving the problem, with no search and no heuristic. Three outcomes:

| Outcome | Example | Result |
| --- | --- | --- |
| One answer | 150 km = v · 2.5 h | v = 50/3 m/s, shown on v's chip as "deduced from row 1" |
| Several possible | a · b = 6 m² | **b = 6 m²/a** (a ≠ 0). The unit stays inside the formula, so substitution verifies exactly: a · 6 m²/a = 6 m². A note says "the rows don't fix the unit of a" and offers a one-click way to state it |
| Contradiction | x = 3 m and x = 2 s | an error naming both rows |

**Revised after review:** an answer never drops units into a caveat. Fractional powers keep them too: a²·b³ = 8 m² gives b = (8 m²/a²)^{1/3}.

**Undetermined points and levels ask.** If the rows leave open which term is a point (°C) or a level (dBm), as in a + b = 25 °C, Solve waits and asks. The numbers depend on that choice, so solving anyway is only for ordinary (linear) units.

**Declaration rows are never written automatically.**

## 5. Registry, conversions and exactness

**Registry record, one per unit.** This is shared data. The rational type is our own, not a crate.

| Field | Contents |
| --- | --- |
| id and symbol | the canonical display symbol |
| input aliases | for example l for L, and u for the μ prefix in completion (u alone is the atomic mass unit, which is harmless because units are inserted, never read from letters) |
| dimension | rational exponents over the 7 base dimensions |
| factor to coherent SI | exact rational, exact with π, or measured (CODATA) |
| scale kind | linear; affine point (with its offset); or logarithmic level (with its reference and its power or field type) |
| prefix policy | all 24 SI prefixes; none; or binary IEC prefixes |
| system | SI, accepted, US customary, imperial, CGS mechanical, or data |

**Prefix policy:**
- **None for:** min, h, d, °, ′, ″, customary and imperial units, and °C and °F (to avoid confusing a scaled point with a scaled difference; mK and µK cover small temperatures).
- **Never stacked:** mkg is refused; mass prefixes go through the gram.

**Kinds of factor:**
- **Exact rational:** inch 0.0254 m, pound 0.45359237 kg, the thermochemical calorie 4.184 J, atm 101 325 Pa, eV 1.602176634 × 10⁻¹⁹ J (exact since 2019).
- **Exact with π:** the degree, the revolution, rpm.
- **Measured:** the dalton, the Bohr radius, the hartree. Exact answers stay in that unit; a conversion uses §16.

**Conversion examples:**

| Example | Result |
| --- | --- |
| 2 cm² + 1 mm² | 201 mm² |
| 3 kW·h | 10 800 000 J |
| 60 mph | 96.56064 km/h |
| 100 °F | 340/9 °C |
| 1 KiB | 1024 B; 1 kB = 1000 B |
| mm² → cm³ | refused |

## 6. Answer units and display

**Which unit an answer uses:**
- the declared unit; otherwise coherent SI (m/s, even when the rows used km and h);
- the Solve-for chip's "answer in" slot lists compatible units, with a prefix picker;
- an answer is **never re-prefixed by itself** (0.003 m stays 0.003 m until a unit is chosen);
- dimensions with one SI name use it, and shared ones show the base form with a chip, unless a unit or kind is declared.

**How it is typeset** (SI Brochure §5):
- a space between a number and its unit, including °C (25 °C), but none before °, ′ and ″ (30°);
- a half-high dot between units (N·m, kW·h), so m·s never reads as ms;
- one solidus only for a single denominator (m/s, J/K). Otherwise brackets or negative exponents: kg/(m·s²), or kg·m⁻¹·s⁻².

## 7. Kinds (revised after review)

Kinds are only declared and never guessed. They are a small table covering the dimensions where SI names collide. Each kind stores a parent, so the table can grow later without rewriting the checker.

| Dimension | Kinds | Units |
| --- | --- | --- |
| L²MT⁻² | energy (children: work, heat); torque | J; N·m |
| L²MT⁻³ | active power; apparent power; reactive power | W; VA; var |
| T⁻¹ | frequency; angular velocity; activity | Hz; rad/s; Bq |
| L²T⁻² | absorbed dose; dose equivalent; specific energy | Gy; Sv; J/kg |
| 1 | plane angle; solid angle; information; pure number | rad; sr; bit, B; 1 |

**Rules:**
- the same kind keeps its kind;
- siblings join to the parent (work + heat = energy, in J);
- different kinds with one dimension warn (energy + torque; P + Q);
- multiplying or dividing drops the kind unless the target declares one.
- **Deduction never gives a kind, and never changes what a letter is.** In E = h·f, E stays an ordinary variable; only its dimension (kg·m²/s²) is deduced. Because J and N·m share that dimension, the answer shows the base form with a chip offering J or N·m, unless E declares a unit or a kind.

**Information is a kind of dimension 1, not an eighth dimension** (user decision). That is the same choice as rad = 1, so that entropy formulas such as H = −Σ p·log₂ p stay valid. A declared kind still separates MB/s from Hz.

## 8. Angles

The radian is a pure number (rad = 1), as in SI. ° = π/180.

## 9. Temperature (revised after review)

- **°C and °F always mean points; Δ°C and Δ°F always mean differences.** K and °R have their zero at absolute zero, so they can be multiplied (pV = nRT in K works).
- **Exact relations:** T_K = T_°C + 5463/20 K; T_°R = T_°F + 45967/100 °R; 1 °R = 5/9 K; 1 Δ°F = 5/9 K.
- **Allowed operations:** point + difference = point; point − difference = point; point − point = difference; difference ± difference = difference.
- **Errors, each blocking with one-click fixes** ("convert to K", "make it a difference: 20 Δ°C"):
  - adding two points, even when one of them is a literal (T₁ + 20 °C);
  - multiplying, dividing or raising a point to a power;
  - averages of points (no special rule).

## 10. Logarithmic units (revised after review)

- **Levels** are points with a reference:
  - power levels are 10·log₁₀(P/P₀) (dBm with P₀ = 1 mW; dBW);
  - field levels are 20·log₁₀(F/F₀) (dBV; dBµV; dB SPL with p₀ = 20 µPa);
  - pH = −log₁₀ a(H⁺).
- **Gains (differences):** dB, B (1 B = 10 dB) and Np (1 Np = 20/ln 10 dB, exactly).
- **Rules:**
  - level + gain = level (30 dBm + 3 dB = 33 dBm);
  - level − level = gain;
  - level + level is an error, with the hint to add the linear powers (1000 mW + 1000 mW = 2000 mW ≈ 33.01 dBm).
- **A bare dB never guesses power or field.** Converting it to a ratio requires choosing "dB (power)" or "dB (field)" on its chip. Inside 30 dBm + 3 dB, the power type comes from dBm.
- **Logarithmic units are built after the ordinary units.**

## 11. Physical constants (revised after review)

**Two independent controls** (user decision, 2026-12-02):
- **Exact / Decimal / Both** only changes how numbers are written;
- **Substitute values** alone decides whether named constants become numbers.

So Decimal with substitution off keeps h as a symbol. Exact with substitution on gives E = 3.313035075 × 10⁻¹⁹ kg·m²/s² (a chip offers J or N·m), which is exact because h is exact.

**The data:**
- **Exact constants** follow the 2019 SI definitions.
- **Measured constants** follow CODATA 2022 (Mohr, Newell, Taylor and Tiesinga, *Rev. Mod. Phys.* 97, 025002, 2025), with their uncertainties and correlations handled by §16.
- **The dataset is stamped** in the result (`CODATA-2022`), so replay never changes.

## 12. Problem-checker rules

These are added to the [page features plan](../equation/equation-page-features.md) §1, group 8.
- **Errors:**
  - unlike dimensions in a sum, an equation or an inequality;
  - a contradiction between rows;
  - a function of a quantity with units;
  - a non-constant power on a quantity with units;
  - point arithmetic on °C or °F;
  - level + level;
  - a second solidus;
  - an undetermined point or level;
  - mixed kinds of uncertainty (§16);
  - the GUM method at a point where its derivative does not exist (§16).
- **Warnings:** a kind mismatch (declared kinds only).
- **Hints:**
  - a unit spelled by hand-typed letters;
  - a dimension the rows don't fix (on the answer);
  - a bare dB converted to a ratio (choose power or field).

## 13. Placement and scope

- **Wave 0** reserves the unit token, the uncertainty token, and the registry and kind record formats in the parser, surface tree and contract.
- **Phase 2** builds a units wave (deduction, conversions, chips, checker rules), then logarithmic units, then the uncertainty wave right after units (§16).
- **Phase 3:** matrices whose entries have different units (state-space and Jacobian matrices), with per-entry dimensions.
- **Equation first;** other workspaces adopt the shared registry later, with their own code.

## 14. Acceptance cases

1. x² − 5x + 6 = 0, with no units: unchanged.
2. 150 km = v · 2.5 h: v = 50/3 m/s by default; km/h on request (60 km/h).
3. `var v [km/h]` with ½ · 2 kg · v² = 400 J: v = ±72 km/h.
4. a · b = 6 m²: b = 6 m²/a, which verifies by substitution; a²·b³ = 8 m²: b = (8 m²/a²)^{1/3}.
5. x = 3 m and x = 2 s: a contradiction; x + 1 = 5 m: a contradiction; x + 0 = 5 m: x is a length; x > 0 adds nothing.
6. pV = nRT with T = 25 °C: an error with fixes; T₂ = T₁ + 20 °C with T₁ = 15 °C: an error with the fix "20 Δ°C", after which T₂ = 35 °C.
7. `var v [km/h]`, `[dim: length/time]` and `[kind: torque]` never collide with the unit symbols L, T, J or N.
8. `[kind: active power]` P + `[kind: reactive power]` Q: a warning; `[kind: work]` W + `[kind: heat]` Q: energy, in J.
9. `function x(t)` with 2 kg · x″(t) + 8 N/m · x(t) = 0 and t in s: dimensionally consistent with no unit declared on x.
10. 30 dBm + 3 dB = 33 dBm; 30 dBm + 30 dBm: an error with the linear-power hint; a bare 3 dB to a ratio: asks power or field.
11. 1 eV = 1.602176634 × 10⁻¹⁹ J, exact; 3 Da to kg: CODATA 2022 value and uncertainty (§16).
12. 1 KiB = 1024 B; 1 kB = 1000 B; MB/s + Hz with declared kinds information rate and frequency: a kind warning.
13. E = h·f with f = 5 × 10¹⁴ Hz: Decimal without substitution keeps h; Exact with substitution gives 3.313035075 × 10⁻¹⁹ kg·m²/s², with a chip offering J or N·m; E's chip shows the dimension, never the kind "energy".
14. Conversions: as in §5; mm² → cm³ refused; sin(3 m) and (2 m)ⁿ errors; 1 statC refused.
15. t = 2.5h typed by hand in a problem with units: the hint; without units: none.
16. Completion: typing k after 150 lists km … with nothing highlighted; Enter solves; Tab, or ↑ then Enter, inserts.
17. The uncertainty cases in §16.

## 15. Prior art and sources

- **SI Brochure,** 9th edition (BIPM, 2019; revisions 2024 and 2025): defining constants, Table 8, prefixes, typography.
- **ISO 80000-1:2022:** quantities, kinds and dimensions; [Q] for the unit of Q. **ISO 80000-3** and **NIST SP 811** (Thompson and Taylor, 2008): power and field levels.
- **IEC 80000-13:2025:** information units and binary prefixes up to Ri and Qi.
- **CODATA 2022:** Mohr, Newell, Taylor and Tiesinga, *Rev. Mod. Phys.* 97, 025002 (2025).
- **Dimension inference:** A. Kennedy, "Types for Units-of-Measure: Theory and Practice", CEFP 2009, LNCS 6299; and his thesis (Cambridge, 1996).
- **Affine and kind models:** Boost.Units (Schabel and Watanabe); mp-units and WG21 P3045 (Pusz et al.; latest revision found: R9, 2026); Pint. Cited as prior art only; no outside library is used.
- **The outside review** (Gemini, 2026-12-02). Corrections of ours to it:
  - its "eV correction" was already our rule;
  - its "certified interval" label for combined measured constants is replaced by §16;
  - its eighth dimension for information was rejected (a kind instead);
  - P3045's latest revision is R9, not R10.

## 16. Measurement uncertainty (user decisions, 2026-12-02; revised after one outside review the same day)

**Why it needs care.** "12.3 ± 0.1 m" means different things:
- a standard uncertainty (1σ);
- an expanded uncertainty (k·u);
- guaranteed bounds.

In a math row, x = 2 ± 1 already means two values (1 or 3).

### Decisions

1. **Explicit uncertainty token.**
   - A plain ± keeps its maths meaning.
   - Uncertainty is a dedicated token, which looks different on screen. It comes from the keypad, from completion, from the meaning menu on ±, or from paste (siunitx `\qty{12.3(1)}{m}`).
   - It is stored inside the token, like units.
   - **Units:** both `150 km ±ᵤ 1 km` and `(150 ±ᵤ 1) km` are accepted. A bare `150 ±ᵤ 1 km` is an error with the one-click fix `(150 ±ᵤ 1) km`; km is never spread silently.
2. **Kinds of input:**
   - standard uncertainty u (GUM 1σ);
   - expanded uncertainty U with its coverage factor k stated, stored exactly as u = U/k;
   - bounds, including asymmetric ones ([a, b] or x with +b/−a);
   - relative uncertainty (an input form of the others).

   **Not separate kinds:**
   - one-sided limits stay ordinary inequalities (x ≥ 10 m);
   - asymmetric standard uncertainties are refused;
   - digits alone (12.30) are exact (123/10), and no ± is ever inferred from them.
3. **Points and levels.** The uncertainty of a °C or °F value is a difference, and that of a dBm value is a gain. So 25 °C ±ᵤ 0.5 °C is (298.15 ± 0.5) K, never 273.65 K. 30 dBm ±ᵤ 0.5 dBm is an error with the fix "± 0.5 dB".
4. **Propagation through the whole system at once** (JCGM 102:2011; JCGM GUM-6:2020), never row by row.
   - The solved unknowns Y and the inputs X are linked by all the rows F(Y, X) = 0.
   - J = −(∂F/∂Y)⁻¹ (∂F/∂X), evaluated exactly at the nominal solution, and U_Y = J U_X Jᵀ.
   - So shared sources cancel: a = d + 1, b = d − 1, y = a − b gives u(y) = 0. Cross-correlations between unknowns are exact.
5. **Methods (approved by the user):**
   - **Bounds: exact range.**
     - The answer is the exact set of values while the inputs range over their bounds, computed by Equation's own engine (CAD/QE).
     - There is an exact fast path when every input appears once in the formula (interval arithmetic is then exact).
     - Edge cases:
       - a partly infeasible box gives the full real range plus a note naming the infeasible part (y² = c with c ∈ [−0.1, 0.2] gives y ∈ [−√0.2, √0.2], with a note that c < 0 has no real solution);
       - separate branches stay labelled;
       - a pole inside the box gives unbounded rays.
   - **Standard and expanded uncertainty: the GUM law of propagation,** evaluated exactly.
     - It is always labelled **"GUM first-order estimate"**.
     - It is evaluated at every simple root separately.
     - Where a derivative does not exist (a double root, a pole), a typed refusal suggests using bounds.
   - **Two exact comparisons, offered as actions:**
     - **"Exact worst-case range on the ±k·u box"**: guaranteed, but not a σ statement (for z = x + y it gives uₓ + u_y, not the GUM's √(uₓ² + u_y²)). It is never used as a nonlinearity measure.
     - **"Exact range over the k-σ ellipsoid"** {X : (X − X₀)ᵀ U_X⁻¹ (X − X₀) ≤ k²}. For every linear formula it equals k·u_c exactly (Cauchy–Schwarz), so any difference is exactly the effect of nonlinearity.
       - **Algorithm:** an exact rank-revealing U_X = P D Pᵀ factorization over ℚ (no inverse, so singular correlations work); a substitution to an axis-aligned ellipsoid; checks for poles and folds with CAlC-1; interior and boundary Lagrange critical points with F4 and Generic RUR; NuCAD for degenerate cases; for monotone outer functions, the range of the inner expression (exact); certified pavings for other transcendental cases.
       - Results are exact algebraic numbers. Hard cases end in typed work stops.
   - **Second-order GUM terms in an expandable note** (no hint, nothing triggered).
     - The bias ½·Tr(H U_X), and the extra variance from the GUM §5.1.2 note, including its third-derivative term.
     - Labelled "assumes normally distributed inputs".
   - **Monte Carlo is not used** (it is not deterministic).
6. **Correlations.**
   - User inputs are independent by default, shown on a chip.
   - `corr(x, y) = ρ` and `cov(x, y) = c` can be declared. The exact P D Pᵀ factorization rejects impossible matrices before solving (correlations 0.9, 0.9 and −0.9 among three inputs).
   - CODATA constants use CODATA 2022's correlations: for example, mₑ with mₚ, and ε₀ with μ₀ (correlation −1, since ε₀μ₀c² = 1 exactly, so u(ε₀μ₀c²) = 0). G is uncorrelated with the other constants.
   - **Two inline values** (10 ±ᵤ 0.1) − (10 ±ᵤ 0.1) are independent measurements (u = 0.1·√2). **One named symbol,** x − x, gives u = 0.
7. **Mixed kinds** (a bound and a standard uncertainty in one problem) are a blocking error with fixes: treat the bound as rectangular, u = half-width/√3 (GUM 4.3.7); or treat u as bounds ±k·u, with k chosen by the user.
8. **Display (GUM §7, SI Brochure §5.4):**
   - **Decimal:** **(60.0 ± 2.4) km/h**, with parentheses before the unit and u to two significant digits.
     - The standard uncertainty is shown by default, with an opt-in chip "expanded, k = 2 (assumes approximately normal)". The k of the inputs is never applied to the output by itself.
     - Concise form: 60.0(2.4) km/h when u crosses the decimal point (GUM §7.2.2), otherwise 12.3(1) m.
   - **Exact:** the exact value and the exact uncertainty expression.
   - **Bounds:** the exact interval or intervals.
   - **No significant-figures rules.** Intermediate values are never rounded; History keeps the exact uncertainties, kinds, correlations and the `CODATA-2022` stamp.
9. **Measured constants and factors** use the same machinery. Until the uncertainty wave exists, answers combining them keep the symbols.
10. **Out of Equation:** effective degrees of freedom (Welch–Satterthwaite) belong to Statistics. Polar varieties and SOS (sums of squares) hierarchies for high-dimensional exact optimization are a later, separate capability.
11. **Placement:** the token is reserved in Wave 0, and the wave is built right after units in Phase 2, with the ellipsoid engine included.

### Round-2 answers (Gemini, 2026-12-02), adopted

- **Several solved unknowns Y₁ … Y_m:**
  - the ellipsoid action gives each unknown's exact range, its projection of the k-σ ellipsoid (on linear systems, exactly Y_r ± k·u(Y_r));
  - when m ≥ 2, a footnote says the joint region is a correlated subset of the product of those ranges;
  - an expandable "Output correlations" table appears when m ≥ 2 and some r(Y_r, Y_s) ≠ 0;
  - the second-order note is given per unknown.
- **Inputs with different k:** U_X is always built from standard uncertainties: u_i = U_i/k_i and U_ij = r_ij·u_i·u_j (correlations do not depend on k). The ellipsoid and box actions default to k = 1, with a k control; they never pick one input's k.
- **Constants linked by exact relations.**
  - Before the ellipsoid, bounds or second-order computations, a constant that CODATA derives from others is rewritten in terms of an independent set: μ₀ = 2αh/(e²c), ε₀ = e²/(2αhc), a₀ = α/(4πR∞), mₑ = 2R∞h/(cα²).
  - Exact identities such as ε₀μ₀c² = 1 then hold at every order, instead of being linearised with r = −1.
  - **Our correction:** mₑ is itself derived from R∞ and α, so it cannot sit in the independent set beside them, as the review listed. The set is taken from CODATA's adjusted constants, so that no exact relation links its members, and their covariance is then non-degenerate.
- **Branches inside a box of bounds:**
  - separate branches are joined with "or" (y² = c, c ∈ [1, 4]: y ∈ [−2, −1] or y ∈ [1, 2]);
  - merged branches give one interval and a note (c ∈ [0, 4]: y ∈ [−2, 2], "the two real roots merge at c = 0");
  - a partly infeasible box adds a domain note (c ∈ [−1, 4]: y ∈ [−2, 2], "no real solution for c ∈ [−1, 0)").

### Examples

| Input | Expected |
| --- | --- |
| d = 150 km ±ᵤ 1 km, t = 2.5 h ±ᵤ 0.1 h, v = d/t | v = 50/3 m/s by default; in km/h: (60.0 ± 2.4) km/h, with u(v) = (2√37/5) km/h ≈ 2.43, "GUM first-order estimate, inputs independent" |
| The same as bounds | v ∈ [149/2.6, 151/2.4] km/h exactly (60 + 2.92 / − 2.69) |
| z = 3x − 2y, x = 10 ±ᵤ 1, y = 5 ±ᵤ 2, corr(x, y) = 1/2 | u_c = √13; the 1σ ellipsoid half-width is √13; the ±1u box half-width is 7 |
| d = 150 ±ᵤ 1; a = d + 1; b = d − 1; y = a − b | y = 2, u(y) = 0 |
| 25 °C ±ᵤ 0.5 °C in K | (298.15 ± 0.5) K |
| corr 0.9, 0.9, −0.9 among three inputs | refused (not a valid correlation matrix) |
| y² = c, c ∈ [−0.1, 0.2] (bounds) | y ∈ [−√0.2, √0.2], with the infeasibility note |
| x = 2 ± 1, plain ± | two values, 1 and 3 |
| ε₀ and μ₀ together | u(ε₀μ₀c²) = 0, with the singular correlation handled without an inverse |

### Sources

- **JCGM 100:2008** (GUM), §4.3.7, §5.1.2 and §7.
- **JCGM 102:2011** (Supplement 2, multivariate).
- **JCGM GUM-6:2020** (measurement models).
- **CODATA 2022.**
- **Greuet and Safey El Din,** *SIAM J. Optim.* 24 (2014), for later work.
- **The outside review** (Gemini, 2026-12-02). Corrections to it:
  - the second-order variance needs the GUM's third-derivative term;
  - the cited "Mana and Pennecchi, *Metrologia* 44 (2007)" could not be verified (a related paper: Bich, Callegaro and Pennecchi, *Metrologia* 43, 2006);
  - its "monotone peeling" is an exact range rule, not the old engine's peeling.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
