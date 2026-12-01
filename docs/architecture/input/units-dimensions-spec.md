# Units and Dimensions — Specification

Date: 2026-12-01. Status: **decided by the user (four rounds of questions); under one outside review** ([handoff](units-dimensions-handoff.md)). Not built.

Mockups (images, not in the repository): scenes 27–34.

Units extend the [math input language](math-input-language-spec.md) and follow its rules:
- no silent guessing;
- no hidden modes;
- no AI;
- meanings stored inside each token;
- exact answers, each verified.

## 1. Words

- **Dimension:** what kind of thing a value is. SI has seven base dimensions: length L, mass M, time T, electric current I, temperature Θ, amount of substance N and luminous intensity J. Every dimension is a vector of rational exponents over them: speed is L·T⁻¹, and a noise density can carry T^{1/2}.
- **Unit:** a scale for a dimension (m, cm and inch for length). Units of one dimension convert by a factor.
- **Coherent SI:** the SI base units and the units derived from them with factor 1 (m, kg, s, N = kg·m·s⁻², J = N·m …). Multiplying coherent units never introduces a numeric factor.
- **Kind:** quantities can share a dimension and still be different kinds (energy and torque; frequency and angular speed; absorbed dose and equivalent dose).

## 2. Decisions (user, 2026-12-01)

1. **Activation by presence.**
   - A problem with no unit tokens is unchanged: it is read and solved exactly as today.
   - With at least one unit token, a units pass runs before solving.
2. **Where it lives.**
   - The unit registry and the dimension check are shared language infrastructure, like the built-in function registry. They are data and bookkeeping and never evaluate. The registry holds, for each unit: symbol, name, dimension vector and factor to coherent SI.
   - Each workspace converts values with its own exact arithmetic (the no-shared-math-logic rule).
3. **Pipeline:**
   1. check and deduce dimensions (§4);
   2. convert every value exactly to coherent SI;
   3. solve the plain-number problem with Equation's unchanged engine (verified as always);
   4. attach units to the answer and convert it to the requested unit (§6).
4. **Typing units.**
   - Units are explicit **upright** tokens. They are entered from:
     - a units page on the keypad;
     - completion after a number (typing k after 5 offers km, kg, kPa, kW·h, K …; a prefix lookup in the registry, never AI);
     - the meaning menu on a letter (m → metre);
     - pasted LaTeX (`\mathrm{m}`, siunitx `\qty{5}{\metre}`, `\unit{…}`, `\SI{…}{…}`).
   - **An italic letter typed by hand is always a name:** 5m = 5·m. Upright is reserved for constants, operators, labels and units ([specification §15](math-input-language-spec.md)), so upright m is the metre while italic *m* stays free for a mass.
   - **A hint** fires when letters typed by hand right after a number exactly spell a unit (t = 2.5h), and only in problems that already contain unit tokens. It offers "make it the unit h" and never changes the meaning by itself.
   - **° directly followed by C or F** is the temperature unit (25 °C), never "25 degrees × C".
   - **A prefix binds to its unit before a power:** cm² = (cm)² = 10⁻⁴ m², following the SI Brochure.
   - **The SI rule for the solidus:** at most one / without brackets (km/h; m/s²). An expression such as km/h·s gets the problem checker's error with fixes.
5. **Unit systems:**
   - **SI:** the 7 base units, the 22 derived units with special names, and all 24 prefixes, including ronna, quetta, ronto and quecto (2022);
   - **non-SI units accepted for use with SI** (SI Brochure Table 8): min, h, d, au, °, ′, ″, ha, L, t, Da, eV, plus Np, B and dB (logarithmic, §10);
   - **US customary and imperial**, with exact factors: inch 0.0254 m, foot 0.3048 m, mile 1609.344 m, pound 0.45359237 kg, the US gallon (231 in³) and the imperial gallon (4.54609 L) kept distinct, and °F;
   - **CGS mechanical units:** dyn, erg, poise, stokes and gal.
   - **Gaussian electromagnetic units are refused** with an explanation. They belong to different equations (a statcoulomb's dimension is M^{1/2}·L^{3/2}·T⁻¹), so no exact conversion to SI exists, only a correspondence.

## 3. Declarations

- **Square brackets after the name**, following ISO 80000-1, where [Q] means "the unit of Q":
  - `var v [km/h]`: a unit, which also sets the answer unit;
  - `param m [kg] > 0`: a unit with a guard;
  - `var s [length/time]`: a dimension only, answered in coherent SI;
  - `param τ [torque]`: a kind, which turns on kind checks (§7).
- `let g = 9.80665 m/s²`: a known value with its unit.
- In the editor, a declaration row has a `[+ unit]` slot, like `[+ where]`, with completion from the registry.
- **Declarations are never required.** They only fix what the user already knows.

## 4. Deducing dimensions

**v stays an ordinary variable;** only *what kind of quantity it is* is deduced. Each row gives linear equations over the dimension vectors:
- **= and +:** both sides, and every term of a sum, have equal dimensions;
- **×:** multiplying adds dimensions; dividing subtracts them;
- **Constant powers:** a constant rational power multiplies the dimension (√ halves it);
- **Calculus:** derivatives and integrals: dim(y′) = dim(y) − dim(t) and dim(∫ y dt) = dim(y) + dim(t); Σ and ∏ follow sums and products;
- **Functions:** sin, cos, exp, log and the other elementary functions need a dimensionless argument and give a dimensionless result;
- **Relations:** inequalities and guards compare equal dimensions.

**The deduction.**
- Equation solves these equations exactly by rational linear algebra, before solving the problem itself.
- There is no search and no heuristic, however hard the problem is to solve.
- Its result is shown on the variable's chip, with origin "deduced from row n".

**Its three outcomes:**

| Outcome | Example | Result |
| --- | --- | --- |
| One answer | 150 km = v · 2.5 h | v is a speed: **v = 60 km/h** (in SI, 50/3 m/s) |
| Several possible | a · b = 6 m² | Solve runs anyway: **b = 6/a** (a ≠ 0), with the note "the rows don't fix the units of a and b" and a one-click "state the unit of a" |
| Contradiction | x = 3 m and x = 2 s | an error: "x is a length in row 1 but a time in row 2" |

- **Why "several possible" is safe.** In coherent SI, multiplying units never brings a factor, so the numbers in the solution are the same for every consistent choice of dimensions. Nothing is assumed: only the unit label is left off.
- **A quantity with units raised to a non-constant power is an error.** For example, (2 m)ⁿ = 4 m²: its dimension would depend on n, so the step stays linear.
- **Declaration rows are never written automatically.** One is written only when the user clicks a fix.

## 5. Conversions and exactness

**Kinds of factor:**
- **Exact rational:** inch, pound, km/h, kW·h, the thermochemical calorie (4.184 J), atm (101 325 Pa).
- **Exact with π:** the degree (π/180), a revolution (2π rad), rpm.
- **Measured:** the dalton, the Bohr radius, the hartree. Handled like measured constants:
  - exact answers stay in that unit (3 Da);
  - a conversion to SI shows the CODATA 2022 value with its uncertainty, labelled not exact.

**Conversion examples:**

| Example | Result |
| --- | --- |
| 2 cm² + 1 mm² | 201 mm² = 2.01 cm² |
| 3 kW·h | 10 800 000 J |
| 60 mph | 96.56064 km/h |
| 100 °F | 340/9 °C ≈ 37.78 °C |
| mm² → cm³ | refused: different dimensions |

## 6. Answer units

- **The unit an answer is shown in** is the declared unit if there is one; otherwise it is the coherent SI unit of the deduced dimension.
- **The Solve-for chip's "answer in" slot** lists every compatible unit (m/s, km/h, mph, knot …). It is the same slot that chooses radians or degrees, and it never changes the verified value.
- **Dimensions with one SI name use it** (N, Pa, W, V, Ω …).
- **Dimensions shared by several names** (J and N·m; Hz, Bq and s⁻¹; Gy and Sv) show the base form (kg·m²·s⁻²) with a chip offering the names, unless a unit or kind is declared.

## 7. Kinds

- **Kinds are only declared** (`param τ [torque]`), never guessed from a formula.
- **A mismatch warns:** converting a declared torque to kW·h, or adding it to an energy.
- **Without declared kinds,** only dimensions are checked, as in plain SI.

## 8. Angles

- **The radian is a pure number** (rad = 1), as in SI. ° = π/180 ([specification §15](math-input-language-spec.md)).
- **rad/s and Hz share a dimension;** a declared kind tells them apart.

## 9. Temperature

**A °C or °F value is a *point* on a scale with an offset; a *difference* converts by scale only.** For example, a 20 °C difference is 20 K.

**The arithmetic of points:**
- point + difference = point; point − point = difference;
- adding two points is an error;
- multiplying or dividing a °C or °F point is an error. For example, pV = nRT with T = 25 °C gets the fixes "convert to 298.15 K" and "it is a difference".

**Where the reading of a value comes from:**
- A sum's terms decide it by these rules: in T₂ = T₁ + 20 °C, with T₁ a point, 20 °C can only be a difference. The reading is shown on a chip.
- A declaration (`[temperature difference]`) states it explicitly.
- Kelvin values never have an offset.

## 10. Logarithmic units

dB, dBm, Np, B and pH are included as part of the complete infrastructure. They are built after the ordinary units, and each level states its reference (dBm = 10·log₁₀(P / 1 mW)). Until then they get a typed refusal naming them.

## 11. Physical constants

- **Constants carry units** (c = 299 792 458 m/s).
- **Exact mode** keeps symbols. A "substitute values" action plugs in the exactly defined constants (2019 SI: c, h, e, k_B, N_A, and derived ones such as ħ, R and F) after the dimension check.
- **Decimal mode** uses the values automatically. Measured constants (G, m_e) show their CODATA 2022 value and uncertainty (Mohr, Newell, Taylor and Tiesinga, *Rev. Mod. Phys.* 97, 025002, 2025), and the edition is stamped in the result.
- **Both** shows each.
- **Until units are built,** constants stay symbols.

Example: E = h·f with f = 5 × 10¹⁴ Hz gives E = 5 × 10¹⁴ Hz · h in Exact mode and E = 3.313035075 × 10⁻¹⁹ J in Decimal mode, which is exact because h is exact.

## 12. Problem-checker rules

These are added to the [page features plan](../equation/equation-page-features.md) §1:
- **Errors:**
  - unlike dimensions in a sum or across = or <;
  - a dimension contradiction between rows;
  - a function of a quantity with units (sin(3 m));
  - a quantity with units raised to a non-constant power;
  - arithmetic on a °C or °F point;
  - a second solidus without brackets.
- **Warnings:** a kind mismatch (declared kinds only).
- **Hints:** a unit spelled by hand-typed letters after a number (only when units are present); an undetermined dimension (on the answer).

## 13. Placement and scope

- **Wave 0** (with the input language) reserves unit tokens in the parser and surface tree, and fixes the registry format, so nothing is redesigned later.
- **A Phase 2 wave** builds the units pass, conversions, the answer-unit chip and the checker rules. Logarithmic units follow.
- **Equation first.** Other workspaces adopt the shared registry later, with their own conversion code.
- **Measurement uncertainty** (12.3 ± 0.1 m) is a separate later topic.

## 14. Acceptance cases

1. x² − 5x + 6 = 0, with no units: unchanged (activation by presence).
2. 150 km = v · 2.5 h: v = 60 km/h; in SI, 50/3 m/s.
3. `var v [km/h]` with ½ · 2 kg · v² = 400 J: v = 72 km/h or v = −72 km/h.
4. a · b = 6 m²: b = 6/a with the undetermined-dimension note.
5. x = 3 m and x = 2 s: the contradiction error naming both rows.
6. pV = nRT with T = 25 °C: the point-arithmetic error with two fixes; with T = 298.15 K it solves.
7. T₂ = T₁ + 20 °C with T₁ = 15 °C: T₂ = 35 °C, with 20 °C read as a difference on a chip.
8. Conversions: 2 cm² + 1 mm² = 201 mm²; 3 kW·h = 10 800 000 J; 60 mph = 96.56064 km/h; 100 °F = 340/9 °C.
9. mm² to cm³: refused; sin(3 m): error; (2 m)ⁿ = 4 m²: error.
10. t = 2.5h typed by hand in a problem with units: the hint; without any units: no hint.
11. E = h·f with f = 5 × 10¹⁴ Hz: Exact, Decimal and Both as in §11.
12. 3 Da converted to kg: the CODATA 2022 value with uncertainty, labelled not exact.
13. 1 statC: refused, with the Gaussian explanation.
14. `param τ [torque]` with τ answered in kW·h: the kind warning.

## Sources

- **SI Brochure,** 9th edition (BIPM, 2019; revisions 3.01, 2024, and 3.02, 2025): defining constants, Table 8, the prefixes, the solidus and prefix rules.
- **ISO 80000-1:** [Q] for the unit of Q; quantities, kinds and dimensions.
- **CODATA 2022:** Mohr, Newell, Taylor and Tiesinga, *Rev. Mod. Phys.* 97, 025002 (2025).
- **NIST SP 811** (the guide to using SI) and NIST Handbook 44 (US customary definitions).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
