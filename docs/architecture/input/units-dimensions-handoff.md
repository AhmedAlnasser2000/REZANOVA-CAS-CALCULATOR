# Units and Dimensions — Handoff for Review

Date: 2026-12-01. Status: **decided by the user; one outside review requested before building.** Not built.

**Outcome of the review (Gemini, 2026-12-02):** recorded in the [specification](units-dimensions-spec.md). The main changes:
- **Answers keep units inside the formula** (b = 6 m²/a).
- **Δ°C and Δ°F tokens:** °C is always a point, so T₁ + 20 °C is an error with the fix "20 Δ°C".
- **Declarations:** `[dim: …]` and `[kind: …]` prefixes.
- **Completion:** Tab inserts; Enter only after ↑/↓.
- **Zero has any dimension,** and undetermined points or levels ask.
- **Logarithmic levels versus gains,** with power and field dB kept apart.
- **A kinds table** with parents, including W, VA and var.
- **Display rules;** the prefix policy; IEC binary prefixes.
- **Exact/Decimal and "Substitute values"** are independent controls.

**Not adopted:**
- an eighth "information" dimension (information is a kind of dimension 1);
- the "certified interval" label for combined measured constants (replaced by the uncertainty design).

**Corrections to the review:**
- eV was already exact;
- the bracket collision only applies to dimension symbols, which we never used;
- WG21 P3045's latest revision found is R9;
- the u alias clashes with the atomic mass unit u.

This handoff is written for an outside reviewer who has not seen the repository. The authoritative record is the [units and dimensions specification](units-dimensions-spec.md). Mockups (images) accompany it: scenes 27–34.

We ask for suggestions, risks and better alternatives (§5), with real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench (browser and Tauri desktop). **Equation** is its universal solver: exact answers, each verified independently, or a typed refusal, and never a partial answer. Its engine is being ported to Rust (WebAssembly first).

Problems are typed in MathLive as rows. A shared **math input language** binds every symbol with a visible origin, under these rules:
- no silent guessing, no hidden modes, no AI;
- meanings are stored inside each token's LaTeX;
- upright type is reserved for constants, operators, labels and units; italic is for quantities.

**Ground rules:**
- **Exact and verified;** no partial answers.
- **No caps:** runs end only at typed work, memory or Stop limits.
- **No heuristics without approval.**
- **No shared or copied math logic between workspaces.** The approved exceptions are the input language, big integers, and Integration used read-only.
- **No outside math libraries,** at runtime or in tests.

## 2. Decisions (summary)

1. **Activation by presence.** No unit tokens means nothing changes; at least one runs a units pass before solving.
2. **Sharing.** The unit registry (symbol, name, dimension vector, factor to coherent SI) and the dimension check are shared language infrastructure. Each workspace converts values with its own exact arithmetic.
3. **Pipeline:** deduce and check dimensions → convert exactly to coherent SI → solve the plain-number problem with the unchanged engine → attach units → convert to the requested unit.
4. **Typing.**
   - Units are explicit upright tokens: from a keypad page, by completion after a number (prefix lookup), from a meaning menu on a letter, or pasted (`\mathrm{m}`, siunitx `\qty`, `\unit`, `\SI`).
   - Italic letters are always names (5m = 5·m).
   - A hint fires when hand-typed letters after a number spell a unit, only when the problem already has units.
   - °C and °F are units; cm² = (cm)²; the SI solidus rule applies.
5. **Systems:** SI (base units, the 22 special names, all 24 prefixes); non-SI units accepted with SI; US customary and imperial (exact factors; US and imperial gallons distinct); CGS mechanical units. **Gaussian electromagnetic units are refused** (different equations; no exact conversion).
6. **Declarations:** `var v [km/h]` (a unit, which also sets the answer unit), `[length/time]` (a dimension), `[torque]` (a kind), and `let g = 9.80665 m/s²`. They are never required.
7. **Deduction:** exact rational linear algebra on dimension vectors, with three outcomes:
   - **one answer:** shown on a chip;
   - **several possible:** solved anyway, with a note and a one-click "state the unit". This works because in coherent SI the numbers don't depend on the choice;
   - **contradiction:** an error naming the rows.

   A quantity with units raised to a non-constant power is an error.
8. **Answer unit:** the declared unit, else coherent SI. The Solve-for chip lists compatible units. Dimensions with several SI names (J and N·m, Hz and Bq, Gy and Sv) show the base form with a chip.
9. **Kinds** are declared only, never guessed; a mismatch warns.
10. **Angles:** rad = 1, as in SI; ° = π/180.
11. **Temperature:** points versus differences (point ± difference, point − point); arithmetic on a °C or °F point is an error, with fixes.
12. **Logarithmic units** (dB, dBm, Np, B, pH) are included and built after the ordinary units, each stating its reference.
13. **Measured factors** (Da, Bohr radius, hartree): answers stay in that unit; conversion shows the CODATA 2022 value with its uncertainty, labelled not exact.
14. **Constants** carry units.
    - Exact mode keeps symbols, with a "substitute values" action for exactly defined constants.
    - Decimal mode uses values (measured ones with CODATA 2022 ± uncertainty).
    - Both shows each.
15. **Placement:** unit tokens and the registry format are reserved in Wave 0; a Phase 2 wave builds the rest. Equation adopts units first. Measurement uncertainty is a later topic.

## 3. Worked examples (expected)

| Input | Expected |
| --- | --- |
| x² − 5x + 6 = 0 | unchanged (no units) |
| 150 km = v · 2.5 h | v = 60 km/h (in SI, 50/3 m/s) |
| `var v [km/h]`; ½ · 2 kg · v² = 400 J | v = 72 km/h or v = −72 km/h |
| a · b = 6 m² | b = 6/a (a ≠ 0), with the undetermined-dimension note |
| x = 3 m; x = 2 s | an error: length in row 1, time in row 2 |
| pV = nRT; T = 25 °C | an error, with fixes: convert to 298.15 K, or mark it as a difference |
| T₂ = T₁ + 20 °C; T₁ = 15 °C | T₂ = 35 °C (20 °C read as a difference, on a chip) |
| 2 cm² + 1 mm² | 201 mm² |
| 3 kW·h; 60 mph; 100 °F | 10 800 000 J; 96.56064 km/h; 340/9 °C |
| sin(3 m); (2 m)ⁿ = 4 m² | errors |
| t = 2.5h, typed by hand, in a problem with units | a hint offering the unit h |
| E = h·f; f = 5 × 10¹⁴ Hz | Exact: 5 × 10¹⁴ Hz · h; Decimal: 3.313035075 × 10⁻¹⁹ J (exact, since h is exact) |
| 1 statC | refused (Gaussian) |

## 4. Known open points

- **The registry:** its contents and naming clashes, for example:
  - min (minute) versus the `\min` operator;
  - h (hour) versus Planck's *h*, which the italic/upright rule separates;
  - Pa versus P·a.
- **Display:** m/s or m·s⁻¹; whether to choose a prefix for display (0.003 m or 3 mm) or always keep the chosen unit.
- **Data units:** bit and byte, decimal versus binary prefixes (kB, KiB).
- **Units inside guards and `where` clauses;** declared functions (y(t) with units on y and t); units in matrices (Phase 3).
- **How a temperature difference is declared and displayed** (Δ°C, or K only).
- **How much siunitx to accept when pasting** (`\per`, `\squared`, `\kilo\metre`, options).

## 5. Questions for the reviewer

1. **Registry design.** What is the minimal complete data model (symbol, aliases, dimension, factor kind, accepted prefixes, offset)? Which units must refuse prefixes (°C, min, h)? How should aliases be handled (L and l; µ and u)?
2. **Deduction.** Edge cases of the linear dimension system:
   - piecewise definitions;
   - quantities summed over an index;
   - implicit equations, and derivatives of declared functions;
   - inequalities with a zero side (x > 0, where 0 has any dimension).

   How do existing systems handle "0 has any dimension"?
3. **"Several possible" dimensions.** Is the coherent-SI argument (the numbers are independent of the dimension choice) complete? Check powers, roots and the units with offsets or logarithms, which are not coherent.
4. **Temperature.** Prior art for points versus differences (for example, Pint's `delta_degC`; Boost.Units' absolute types). Pitfalls with °F, rankine, and differences in mixed sums.
5. **Logarithmic units.** A sound model for dB, dBm, Np and pH that stays exact (decibels compose by addition), and how other systems model reference levels.
6. **Kinds.** Prior art for declared quantity kinds (ISO 80000-1's "kind of quantity"; F#'s units of measure; Modelica's quantity attribute). Is a kind lattice needed (energy ⊃ work, heat)?
7. **Display.** Rules for choosing a unit and prefix for an answer without guessing; how the SI Brochure's style rules (spacing, solidus, product sign) map to typeset output.
8. **Measured factors and constants.** Policy for the CODATA edition in History replay, and how uncertainty is displayed in Decimal mode.
9. **Risks.** Anything in these decisions that will fail at scale, or conflicts with the math input language decisions (the meaning menu, upright reservation, ° = π/180).

## 6. Please do not propose

- hidden modes, subject modes, or remembered choices;
- guessing units from plain letters, or kinds from formulas;
- AI suggestions or heuristics;
- outside math or units libraries (Pint, Boost.Units, UnitsNet and similar) at runtime or in tests. They may be cited as prior art only;
- time caps.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
