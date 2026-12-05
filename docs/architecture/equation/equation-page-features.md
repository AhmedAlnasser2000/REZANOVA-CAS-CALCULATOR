# Equation Page Features — Plan

Date: 2026-12-01. Status: **chosen by the user; not built.**

These are features around the math input language ([specification](../input/math-input-language-spec.md)) and the lightbulb. Mockups exist outside the repository (scenes 9–15) and are illustrations only.

Every feature keeps the ground rules:
- answers stay exact and verified;
- nothing is guessed;
- nothing partial is shown;
- no math logic is shared between workspaces.

## 1. The problem checker (a linter) and the Problems panel

It is a static check of the rows *before* solving, like a code editor's linter. It reports diagnostics at three levels:

| Level | Mark | Effect |
| --- | --- | --- |
| Error | red underline and the red error badge | Solve waits until it is fixed |
| Warning | amber underline | Solve still runs; probably not what was meant |
| Hint | faint dotted underline | information only |

### Rule catalogue (user decision, 2026-12-01)

Every check is a fixed, deterministic rule. Each rule has:
- a name;
- a level;
- a fixed message;
- an Explain text and a Guide article (§8);
- a one-click fix where one exists.

**Who checks what:**
- Groups 1–5 and 7 look only at syntax and declarations, with no mathematics, so the **shared binder** checks them as part of the input language.
- Group 6 needs mathematics, so it comes from **Equation's own engine**.
- Mode mismatches are **Equation's capability check**.

Readings that have a visible default are not diagnostics; they appear on the amber bulb and the Names chips (specification §7–§8). Examples are sin⁻¹ as arcsin, y′ as a derivative, and dy/dx.

**1. Structure (the row's shape)**

| Rule | Example | Level | Fix |
| --- | --- | --- | --- |
| Bracket not closed | pasted `(x + 1 = 3` | error: "The bracket opened here is never closed" | close it at the end of the row |
| Invisible closing bracket | `\left( … \right.` in a row's LaTeX | warning: "This bracket is closed by an invisible fence; probably not intended" | remove the invisible fence |
| Ambiguous absolute-value bars | \|a\|b\|c\| | error | choose \|a\|·b·\|c\| or \|a·\|b\|·c\| |
| Empty placeholder | a template slot left empty | error | jump to the slot |
| Dangling operator | x + = 3 | error | jump to the gap |
| Relation chain pointing both ways | 1 < x > 2 | warning | split it into two rows |
| Comma between digits outside an argument list, subscript, set or interval | x = 1,5 | error: two readings | 1.5, or two items |
| ° on a power (in LaTeX, ° is itself a superscript) | x²° | error: two readings | (x²)°, or x^{2°} |
| ° covering only part of a sum inside a trigonometric argument | sin(x + 5°) | hint: "° applies only to 5 here, so x is in radians" | make it (x + 5)° |
| A slash fraction before ° (° applies to the item just before it) | 1/2° | hint: "° applies only to 2 here" | (1/2)°, or keep 1/(2°) |
| ° on an inverse-trigonometric result | (arcsin x)° | hint: "arcsin already gives radians; ° multiplies by π/180 again" | remove the ° |

The **"invisible closing bracket"** warning is how MathLive's phantom-bracket bug shows in a row ([roadmap](equation-reconstruction-roadmap.md), MathLive ledger row, Wave 0b). The workaround in our MathLive extension package prevents the bug; this rule reports it if it ever slips through. "Bracket not closed" is the same check for brackets that are really unbalanced, typically from pasted text.

**2. Notation that reads two ways** (no safe default, so an error with one fix per reading, never a guess)

| Rule | Example | Fixes |
| --- | --- | --- |
| A function without brackets whose argument spans several letters | sin x y | sin(x)·y, or sin(xy) |
| A slash fraction followed by a letter (typed or pasted; MathLive's built fractions are unambiguous) | 1/2x | (1/2)·x, or 1/(2x) |
| A power tower without braces in pasted LaTeX (TeX itself rejects it as a double superscript) | `2^3^2` | 2^{3^2}, or (2^3)^2 |
| A power on a declared function (specification §8) | f²(x) | (f(x))², or f(f(x)) |

**3. Names**

| Rule | Level | Fix |
| --- | --- | --- |
| A declaration never used (the row is dimmed with an "Unused" badge, never deleted silently). When a run of letters in a row is one letter from the unused name (`mas` beside `param mass`), the warning names that row: the typo catch (user decision, 2026-12-03, after mock-ups; it replaced a separate "name used once" rule, which warned on ordinary problems such as x in 2x + y = 5 with y = 1) | warning | make it `mass` (that row); remove the row |
| Redeclaration, naming both rows | error | jump to either row |
| A multi-letter name that splits into other declared names (mass with m, a and s) | error | rename, or remove a declaration |
| Shadowing a constant or built-in (e, π, i, sin) | warning | rename |
| Names that differ only in case (x and X, T and t) | warning | rename, or hide the rule |
| Names that differ only by a look-alike glyph (φ and ϕ, the letter v and the Greek ν, ε and ϵ, θ and ϑ) | warning | merge them into one name, or rename |
| i used as a Σ or ∏ index while i is also the imaginary unit | hint: "Inside this sum, i is the index, not the imaginary unit" | rename the index |
| One letter with two meanings in the problem (Euler's e and the elementary charge e; two k's), chosen from the meaning menu ([specification](../input/math-input-language-spec.md) §15) | hint: "e has two meanings in this problem (row 2)" | for a constant, write it with its own symbol (k_B) |
| A `constant` row's meaning is unknown (W0A-8) | error on the meaning slot | the closest constants |
| A `constant` row's meaning is not a constant: infinity, a number set, a plain name | error | for a plain name: `var` or `param` |
| One constant under two names: two `constant` rows, a row and a token, `constant j: imaginary-i` beside a plain i | warning | write the declared name; make the other a plain name |
| A plain e declared as something else, raised to a power whose exponent holds a letter: e^{eV/(kT)} under `constant e: elementary-charge` (never e²) | warning: "e here means the elementary charge (row 1), not Euler's number" | make this e Euler's number; rename the constant to q |
| The same `constant` row twice | warning | remove the duplicate |
| A `constant` row giving e, i or π another meaning | hint | — |
| A `constant` row whose name is not one of the constant's conventional symbols (`constant x: pi`) | hint | — |

The two look-alike rules are separate, so a user who writes T and t on purpose can hide only the first one.

**4. Declarations and sequences**

| Rule | Example | Level | Fix |
| --- | --- | --- | --- |
| Wrong arity | `function f(x)` applied as f(x, y) | error | jump to the declaration |
| A function used without arguments, or a number applied like a function | f + 1 with `function f(x)` | error | add the argument |
| Two indices without a comma on a declared matrix | A_{ij} | error | A_{i,j} |
| Recursive `let` | let f(x) = f(x − 1) + 1 | error | declare `sequence` or `function` and write an equation row |
| Relations between names in a declaration header | param a, b < c | error | use `where` |
| An initial value outside the index domain | F₋₁ = 1 with `sequence F(n), n in N0` | error | change the domain to ℤ, or remove the row |
| A sequence with no initial values | — | hint: "the answer will contain free constants" | add an initial value |

**5. The problem as a whole**

| Rule | Level | Fix |
| --- | --- | --- |
| Duplicate rows (identical surface trees) | warning | remove the copy |
| A row that only repeats a declaration's guard (`param a > 0` and a row a > 0) | hint | remove the row |
| An unknown in "Solve for" that appears in no row | error (as today) | remove it from "Solve for" |
| A name used both as a bound variable (Σ, ∫, ∀) and as a free name | warning | rename the bound variable |
| Mode mismatch: an inequality in Complex mode | error | Switch to Real |
| Mode mismatch: a Phase 3 kind in Phase 2 Equation | error naming the phase | — |
| "Answer in degrees" chosen for an unknown that already counts degrees (x in (x + 5)°) | hint: "x already counts degrees in (x + 5)°; showing it in degrees multiplies by 180/π" | turn off "answer in degrees" |

**6. Mathematics, without solving** (Equation's own engine)

| Rule | Level |
| --- | --- |
| Inconsistent guards (`param a > 0` with `a < −1`): "the assumptions leave no values" | warning |
| A row that is false for every value: "the answer will be no solution" | warning |
| A row that is true for every value: "this row adds no condition" | hint |
| Two different initial values for one term (F₀ = 0 and F₀ = 1). The binder never compares constants, because fractions belong to each workspace | warning |
| A constant expression that is undefined: 1/0 anywhere; log(−2) and √(−3) in Real mode | warning |
| A condition a row adds (a denominator, logarithm or even root): "row 2 divides by x − 1, so x − 1 ≠ 0 is required." It states the condition and never solves it | hint |

**7. Pasted LaTeX**

| Rule | Level | Fix |
| --- | --- | --- |
| An unknown or unsupported command, named in the message | error | remove it, or use the palette's form |
| Text outside a subscript in a math row (`\text{if }`). Text in subscripts, such as T_{\text{room}}, is a label and is fine | error | remove it, or rewrite it with symbols |
| A formatting-only command (`\displaystyle`, sizes on `\left`/`\right`, spacing) | hint: harmless | remove it |

**8. Units** (only in problems that contain unit tokens; [units and dimensions specification](../input/units-dimensions-spec.md) §12)

| Rule | Example | Level | Fix |
| --- | --- | --- | --- |
| Unlike dimensions in a sum, or across = or < | 3 m + 2 s | error | jump to the terms |
| A dimension contradiction between rows | x = 3 m and x = 2 s | error naming both rows | jump to the other row |
| A function of a quantity with units | sin(3 m) | error | — |
| A quantity with units raised to a non-constant power | (2 m)ⁿ | error | fix the exponent |
| Arithmetic on a °C or °F point, including adding two points | pV = nRT with T = 25 °C; T₁ + 20 °C | error | convert to K, or make it a difference (20 Δ°C) |
| Level + level in logarithmic units | 30 dBm + 30 dBm | error | add the linear powers (mW) |
| An undetermined point or level | a + b = 25 °C | error: asks which term is the point | choose the point |
| A bare dB converted to a ratio | 3 dB → ratio | hint | choose power or field |
| Mixed kinds of uncertainty | a bound and a standard uncertainty together | error | rectangular distribution (u = half-width/√3), or bounds ±k·u |
| The GUM method where a derivative does not exist | an uncertain input at a double root | typed refusal | use bounds |
| A second solidus without brackets | km/h·s | error: two readings | (km/h)·s, or km/(h·s) |
| A kind mismatch (declared kinds only) | a torque answered in kW·h | warning | answer in N·m |
| Hand-typed letters after a number that spell a unit | t = 2.5h | hint | make it the unit h |
| **Until U1** (`units-not-yet`, W0B-1 WIRING1): any unit annotation, unit token or uncertainty token, so nothing is solved with a unit dropped | var v [km/h]; 3 kg; 150 ±ᵤ 1 | error | remove it (a token's fix only when the row still reads without it) |
| Dimensions the rows don't fix | a · b = 6 m² | hint (on the answer) | state the unit |

### Severity and control

- **Errors cannot be switched off,** because they mean the problem cannot be read correctly.
- **Warnings and hints can be hidden per rule** in Settings. Hidden diagnostics stay listed in the Problems panel under a "hidden" filter; they are never deleted.
- **Every rule has tests:** at least one case where it must fire and one where it must not.
- **Equation never stops early or drops anything because of a warning.** A diagnostic never changes an answer; it only reports.

**Display:**
- underlines on the exact symbol, the gutter icon, and the lightbulb menu with its fixes;
- a **Problems panel** with counts per level, one line per diagnostic, the row it belongs to (click to jump), and its fix. It opens with Ctrl+Shift+M or the palette.

## 2. The command palette (Ctrl+K)

One search box for every action on the page, as in VS Code (Ctrl+Shift+P).
- **Typing narrows the list** (for example "co" finds "Switch to Complex numbers", "Copy answer as LaTeX", "Collapse all cases").
- **Each command shows its shortcut,** so the palette also teaches the shortcuts.
- **Recently used commands come first.**
- **Commands include:**
  - number domain and output style;
  - add a declaration of each kind;
  - open the readings of the current row;
  - show Problems;
  - copy as LaTeX, text or MathJSON;
  - fold or unfold all cases;
  - try values;
  - plot in Graphing;
  - raise or reset the limits;
  - open the Guide article for the current message.
- **Matching** is plain text matching on command names, never AI.

## 3. Answer parts linked to rows

- **Hovering a part of the answer** (a case, a solution, a condition) highlights the rows it comes from, with a short tag ("gives a > 0 in this case").
- **Hovering or clicking a row** highlights the answer parts that depend on it.
- **"Why this case"** shows, in plain words, which rows produced the case's condition.
- **The links come from data the engine already has:**
  - each case's conditions;
  - each row's role (equation, condition, assumption, declaration);
  - each symbol's binding origin.

  This needs a small contract extension so the links travel with the answer and work in History and replay.

## 4. Folding long answers

- **Each case of a case tree,** and each long list of solutions, can be folded and unfolded.
- **A summary line** at the top (for example "3 cases · 1 with no solution · Collapse all").
- **Folded cases show their condition** and a short note ("no solution", "2 solutions").
- **Folding only changes the display;** copying and exporting still include everything.

## 5. Try values

- **A "Try values" box** on answers with parameters: the user types a = 1/2 (exact numbers only).
- **The page shows** which case applies and that case's answer with the value substituted exactly (x = −2 ± √2). Other cases are dimmed.
- **Substitution only:** it is exact substitution into the *verified* answer, using Equation's own exact arithmetic, never a new solve and never a decimal approximation.
- **Boundaries are respected:** a value on a case boundary picks the case whose condition holds exactly.
- **The problem itself is never changed.**

## 6. Progress during long solves

- **Stages with their status and time:** reading, preparing, deciding (naming the method, such as "cylindrical decomposition, 3 unknowns"), verifying, presenting.
- **Bars for the work and memory used,** against the current limits.
- **"Nothing is shown until the answer is complete and verified."** Stop ends the run cleanly.
- **The engine reports progress** through the same channel as its typed stops. Progress is information only; it never decides anything.

## 7. Plot in Graphing — and what Graphing must support

**On the Equation side:**
- **"Plot in Graphing"** on a verified answer opens a dialog that says what will be sent.
- **It opens a new Graphing tab** carrying the answer's result document (schema 7) and view hints (variables, suggested window).
- **Nothing is sent as text to be parsed again.**

**Graphing's side, for its owner** (it is built separately, under the no-shared-logic rule):
- **Read, don't recompute.** Graphing reads the result document with its own code. It never imports Equation's engine, never recomputes the answer, and never claims verification. Pictures are approximate; exact values stay as labels from the document.
- **Unsupported kinds get a message.** Every answer kind Graphing cannot draw yet shows a typed "cannot plot this kind yet" message, never a wrong picture.
- **Per answer kind:**

  | Answer kind | Graphing must |
  | --- | --- |
  | Finite points (one unknown) | mark them on the number line, labelled with their exact values |
  | Finite points (two unknowns) | plot them in the plane; three unknowns later |
  | Complex points | plot them in the complex plane (real and imaginary axes) |
  | Intervals, "all except" sets | shade them on the number line with open and closed ends |
  | Periodic families (π/6 + 2πk) and interval families | draw every member inside the visible window and keep the general form as the label; recompute members when the view changes |
  | Families in integer parameters with conditions (k ≥ 1) | draw only the members that satisfy the conditions |
  | `RootOf` and certified decimals | use the certified decimal from the document for drawing, and label it with the exact definition |
  | Regions (`cylindrical`, two unknowns) | shade the region cell by cell. Cell boundaries are closed forms in x, or "the j-th root in y of a polynomial" at each x, which Graphing evaluates with its own root finder. Three unknowns later |
  | Case trees and parametric families | let the user pick a case, or set parameter values with a slider, and draw that case; the slider never changes the verified answer |
  | Curves from equations in two unknowns (reduced forms) | draw the curve implicitly |
  | True or false statements | no plot; say so |
  | Future kinds: certified pavings, constructible sets, complements of families, holonomic objects | pavings as boxes in three styles (inside, outside, undecided); the others when their contract extensions exist |
- **Phasing:** points, intervals, families and two-variable regions first. Parameter sliders next. Complex points, pavings and three dimensions later.

## 8. Errors that teach

- **Every typed refusal, stop and diagnostic** has a short plain explanation (*why*), a one-click action when one exists (Switch to Real, Raise the limit and retry, Add a range), and a "Learn more" link to a Guide article.
- **Work stops say clearly** that they are not proofs of no answer.
- **Each message type is written once,** with its Guide article, and covered by a test so no refusal is left unexplained.

## 9. Accessibility (user decision, 2026-12-01)

**Full keyboard use:** everything on the page works without a mouse.
- Tab and Shift+Tab move through rows, chips, buttons and answer parts in reading order, with a clearly visible focus outline.
- Arrow keys move inside menus, the palette and the Problems panel; Enter applies, and Escape closes and returns focus to where it was.
- Shortcuts cover the main actions:
  - Enter to solve and Shift+Enter for a new row;
  - Ctrl+. or Alt+Enter for a row's readings;
  - Ctrl+K for the palette and Ctrl+Shift+M for Problems.
- Every shortcut is listed in the palette, and none depends on a mouse gesture.

**Screen readers: place to be decided (user decision, 2026-12-01).** Spoken mathematics for rows and answers (MathLive can produce a spoken form) and announced chips, diagnostics and progress are not part of this plan for now.

**Seeing better:**
- a high-contrast theme;
- zoom for math rows and answers without breaking the layout;
- state never shown by colour alone (the error badge, underline styles and icons each have their own shape).

**Checks:** a written checklist. Automated accessibility checks run in the browser tests, and each main task (enter a problem, declare names, fix a problem, solve, read and copy the answer) is tested once with the keyboard only.

**Not now:** mixing right-to-left Arabic text with the math (user decision, 2026-12-01).

## Placement

- **The binder-level checks** come with the input language (Wave 0a–0b).
- **The page features** (palette, links, folding, try values, progress, errors that teach) come with Phase 2's presentation and page work.
- **Plot in Graphing** needs Graphing's support first.
- **Accessibility (§9)** is built with each feature, not added at the end.
