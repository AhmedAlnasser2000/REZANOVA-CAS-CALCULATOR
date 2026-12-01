# Symbol Meanings and Angles — Handoff for Review

Date: 2026-12-01. Status: **approved by the user as the design, to be revised once more after this outside review.** Not built.

**Outcome of the review (2026-12-01):** recorded in the [math input language specification](math-input-language-spec.md), §15. Changes from this handoff:
- **Plain log:** natural log by default, not base 10. The keypad's log key becomes log₁₀, and ISO lg and lb are accepted.
- **Undeclared single letters before brackets** (I₀(…), J₀(…), W₀(…) …) read as products with a switch. Special functions bind through the palette, templates or declarations.
- **Two meanings of one italic letter:** "write it as k_B" is the menu's top action, and answers never print look-alikes.
- **Meanings are stored inside the token** (`\mathrm{e}`, `\htmlData{sym=…}{e}`), never as positions.
- **"Every e in this row"** is a one-time action.
- **Display:** Euler's e is always upright, and declared multi-letter names are italic.
- **Constants** stay symbols until the units infrastructure exists. It will be built in full after an in-depth discussion.
- **Degrees:**
  - the answer unit is chosen per unknown, radians by default;
  - D°M′S″ is one number;
  - new hints for 1/2° and (arcsin x)°;
  - an unknown that already counts degrees may be shown in degrees, with a hint.
- **Corrections:**
  - the CODATA 2022 paper's authors are Mohr, Newell, Taylor and Tiesinga;
  - in mockup 23, the first k is a "plain name", not a "spring constant" (the engine cannot know).

This handoff is written for an outside reviewer who has not seen the repository. It covers one question: **what a letter means when the same letter means different things in different subjects**, and how angles in degrees and radians are read. The [math input language specification](math-input-language-spec.md) will be updated after the review.

Mockups (images, not in the repository) accompany it: scene 16 (quiet defaults) and scenes 21–26 (meanings per occurrence, degrees).

We ask for suggestions, risks and better alternatives (§7), with real, checked citations.

## 1. Context

REZANOVA is an open-source mathematics workbench (React and TypeScript in the browser and in a Tauri desktop shell). **Equation** is its universal solver: exact answers, each verified independently, or a typed refusal. It never gives a partial answer.

Problems are typed in MathLive as rows of typeset math. A shared **math input language**, already adopted, gives every row one reading:
- **Declaration rows:** `let`, `var`, `param`, `function`, `sequence`, `index`, with guards and `where` clauses.
- **A binding order:**
  1. explicit declarations;
  2. strong built-ins (log_b, Γ, ζ …);
  3. visible inference rules;
  4. weak built-ins (Bessel J, Y, I, K, Hermite H, Legendre P, Laguerre L, Lambert W), bound only when undeclared and written with their call shape, such as J₀(x);
  5. visible defaults.
- **Display:** every reading is shown on "Names" chips. A lightbulb menu on the edited row offers switches and fixes. A problem checker (a linter) reports errors, warnings and hints.

**Ground rules that shape this design:**
- **No silent guessing.** Every default is visible and switchable, and no heuristics are used.
- **No hidden modes.** The same rows must give the same answer for everyone, in History and in replay.
- **No AI in the editor.** All actions are fixed, deterministic menu items.

## 2. The problem

The same letter means different things across subjects, and sometimes inside one formula:

| Letter | Meanings |
| --- | --- |
| e | Euler's number; the elementary charge (the electron's charge) |
| i | the imaginary unit; electric current (electrical engineers write j for √−1) |
| k, K | an index; Boltzmann's constant; a spring constant; a rate constant; the equilibrium constant; the kelvin |
| log | natural logarithm (Mathematica, Maple, SymPy); base 10 (chemistry, school calculators); base 2 (computing) |
| sin 30 | radians or degrees |

**One expression can hold both meanings.** The diode equation is often written I = I₀(e^{eV/(kT)} − 1): the first e is Euler's number and the second is the elementary charge.

## 3. Decisions (user, 2026-12-01)

1. **No subject mode.** There is no Mathematics/Physics/Chemistry switch: meanings live inside each problem. A global mode would make the same rows mean different things depending on a setting nobody sees, and subjects overlap anyway (physical chemistry uses R, k_B, N_A and h; physicists use Bessel and Hermite functions).
2. **Chemistry notation is not part of Equation.** Formulas such as H₂O (where Co and CO differ) and reactions are a different language.
3. **Fixed defaults:**
   - e is Euler's number, i is the imaginary unit, and π is pi;
   - a plain `log` is base 10;
   - trigonometric arguments are in radians;
   - every other letter is a plain name (an unknown or a parameter);
   - weak built-ins bind only by their call shape, so J, K or H standing alone stay plain names.
4. **Defaults are quiet.** They never raise the amber lightbulb. Each default that occurs in the problem is listed as a **dashed** Names chip ("e · Euler's number · default"). Clicking any letter, or Ctrl+. on it, opens its meaning menu.
5. **Meanings belong to occurrences, not to letters.** The menu offers a meaning and a scope:
   - **this occurrence only**;
   - **every occurrence in this row**;
   - **every occurrence in the problem**, which writes a declaration row.

   The narrowest scope wins: occurrence over row, row over problem, problem over default. We never limit what a user may write. A user can have Euler's e and the elementary charge e in the same row.
6. **Telling meanings apart on screen:**
   - **Upright for constants, italic for quantities.** ISO 80000-2 prints mathematical constants such as e, i and π upright, and quantity symbols are italic. When an e is given another meaning, Euler's e is shown upright (e) and the other stays italic (*e*), as in printed physics books. Copy as LaTeX keeps it: `\mathrm{e}` versus `e`.
   - **When both meanings are italic** (k for a spring constant and k for Boltzmann's constant), each meaning gets its own underline shape (dotted, double, …). A hover label names the meaning, and there is a separate solid Names chip per meaning with its rows. Colour is never the only difference.
   - **A hint**, which only reports and never blocks: "e has two meanings in this problem (row 2)".
7. **A meaning chosen from the menu is deliberate,** so the "shadowing e" warning becomes a quiet note on the declaration row ("e is not Euler's number in this problem; write exp(…) for the exponential").
8. **No saved choices.** An earlier idea of remembering a choice for new problems was dropped, because it tied a letter to one meaning everywhere.
9. **Named constants:**
   - Constants with exact values by the 2019 SI definitions (c, h, the elementary charge, Boltzmann's constant, N_A, and exact derived ones such as ħ, R and F) can be substituted exactly when the user asks.
   - Measured constants (G, the electron mass, ε₀ and μ₀ since 2019) stay symbols in exact answers. A decimal is shown only with its CODATA edition and its uncertainty.
   - By default, constants stay symbols in answers.
10. **Angles:**
    - **° means "multiply by π/180"** (1° = π/180 rad by definition; SI Brochure, 9th edition, Table 8). It applies to whatever it is attached to: a number (30°), a letter (x°) or a bracket ((x + 5)°). Degrees and radians mix freely in one problem and in one row.
    - **A trigonometric argument with no ° is in radians.** Clicking a bare number inside sin offers "make it 30°", which changes that number only.
    - **The answer's unit is chosen per unknown,** in "Solve for" ("θ · answer in degrees"). The values are converted exactly.
    - **Arcminutes and arcseconds:** ′ and ″ after a number are arcminutes and arcseconds; ′ after a letter is a derivative.
    - **The app's global degrees/radians/grads setting never affects Equation.**
11. **Two new linter rules:**
    - **° covers only part of a sum inside a trigonometric argument** (sin(x + 5°)). This is a hint, with the fix "make it (x + 5)°". The row is valid as written.
    - **° on a power** (x²° could be (x²)° or x^{2°}; in LaTeX, ° is itself a superscript, `^\circ`). This is an error, with one fix per reading.

## 4. Expected behaviour (acceptance cases)

| Input | Expected |
| --- | --- |
| F·r² = k·e² | e is Euler's number (dashed chip); its menu offers the elementary charge and a plain name |
| `param I_0, k, T > 0`; I = I₀(e^{eV/(kT)} − 1), the 2nd e set to "the elementary charge, this occurrence" | upright e for the exponential, italic *e* for the charge; the two-meanings hint; V = (kT/e)·ln(I/I₀ + 1) when I > −I₀, no solution when I ≤ −I₀ |
| The same row without `param I_0` | I₀(…) matches Bessel I₀'s call shape, so it binds as the weak built-in with a chip (see question 9) |
| ½·k·x² = ½·k·T, the 2nd k set to Boltzmann's constant | two underline shapes, two chips, the two-meanings hint |
| E = m·c², solve for m | c is a plain parameter; m = E/c² when c ≠ 0, with the c = 0 cases |
| sin 30° + cos(π/3) | exactly 1 |
| sin((x + 5)°) = ½ | x = 25 + 360k or x = 145 + 360k, k ∈ ℤ |
| (2x + 10)° + (3x − 20)° = 180° | x = 38 |
| sin(x + 5°) = ½ | the hint; as written, x = 5π/36 + 2πk or x = 29π/36 + 2πk |
| sin θ = ½ and 0° ≤ θ < 360°, θ "answer in degrees" | θ = 30° or θ = 150° (from π/6 and 5π/6) |
| sin θ = 1/3 and 0° ≤ θ ≤ 90°, answer in degrees | θ = (180/π)·arcsin(1/3) degrees, shown with ≈ 19.47° |
| x²° | an error with two fixes: (x²)° or x^{2°} |
| 30°15′ | 121π/720 |
| log x = 2 | x = 100; switching that log to ln gives x = e² |

## 5. How it fits the existing design

- **Symbols are already internal ids** with a separate display form and an origin (explicit, inline, built-in, inferred or default). Two symbols can share the letter e without any change to the solver.
- **The surface tree is lossless** and keeps each atom's glyph style (italic, upright, text, Greek), so upright e and italic e are already distinct.
- **One rule changes:** "no redeclaration" applies within a scope, not to the letter.
- **The result contract** gains each occurrence's meaning and scope, so replay is exact. This is a contract extension, approved when built.

## 6. Known open points

- **The default unit of an answer:** always radians, or degrees when the problem itself writes degrees (as a dashed, switchable chip)?
- **The meaning-menu item for a plain `log`** (base 10 ⇄ ln ⇄ base 2), and whether it uses the same three scopes.
- **Units and dimensions** are a later feature and not decided. SI already separates them typographically (italic *m* is mass, upright m is the metre).

## 7. Questions for the reviewer

1. **Representing occurrence meanings.**
   - How should a meaning attached to one occurrence or one row be stored in a lossless tree and in canonical text, so it survives editing, copy and paste, and a LaTeX round trip?
   - What is the prior art? For example: Content MathML and parallel markup (`semantics` and `annotation-xml`), OpenMath symbols and content dictionaries, Mathematica's `TraditionalForm` and Notation package, and Maple's atomic identifiers. Real citations, please.
2. **Occurrence identity in the editor.**
   - When a user edits a row, which occurrence keeps which meaning? Consider retyping a letter, moving it, copying a row, and undo.
   - What risks come with doing this on top of MathLive, through its public API where possible?
3. **Display.**
   - Is upright versus italic enough for e and i in real fonts (and for upright π)?
   - What are better alternatives to underline shapes for two italic meanings, and how many shapes stay distinguishable?
   - Accessibility concerns.
4. **Answers that contain two meanings of one letter.** How should they be shown, and how copied as LaTeX: renamed (k₁, k₂), annotated, or refused?
5. **Scope precedence** (occurrence over row over problem over default): any pitfalls or known designs to learn from?
6. **Named constants.**
   - The initial list, symbols and names.
   - A CODATA edition policy, and how to show uncertainty.
   - Until units exist, should exact substitution of a constant with units (C, J/K) be offered at all?
7. **Degrees.**
   - Edge cases of ° as a postfix operation: inside fractions, on function results (arcsin x = 30°), mixed with arcminutes, grads.
   - Whether "answer in degrees" should be hidden or explained for an unknown that already counts degrees (x in (x + 5)°), where converting again would be wrong.
8. **Plain `log` as base 10.** What are the risks, against ISO 80000-2 (which provides lg, ln and lb) and against CAS conventions (natural)? Please check the standard's exact wording.
9. **Weak built-ins and physics notation.**
   - I₀(…) in the diode equation matches Bessel I₀'s call shape and binds as Bessel unless declared.
   - Review the weak built-in list (I, J, K, H, P, L, E, Y) against common physics and engineering notation, and say whether call-shape binding with a chip is still the right default.
10. **Units and dimensions later.** A design that fits this model, for example upright unit symbols, a dimension on declarations, and a dimension check in the linter. Suggestions only; nothing is decided.

## 8. Please do not propose

- a global subject mode, hidden preferences or remembered choices;
- AI suggestions, heuristics or silent guessing;
- outside math libraries or CAS, at runtime or in tests;
- shared or copied math logic between workspaces (the input language is the shared exception);
- time caps.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
