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

**Checks by the shared binder** (syntax and declarations only, no mathematics, so they belong to the shared input language):
- **Unused names:**
  - a declaration never used (warning; the row is dimmed with an "Unused" badge, never deleted silently);
  - a name used in only one place where a pair is expected.
- **Conflicts:**
  - redeclaration (error, naming both rows);
  - a multi-letter name that splits into other declared names, such as mass with m, a and s (error);
  - shadowing a constant or built-in such as e, π, i or sin (warning).
- **Misuse of a declared kind:**
  - wrong arity (a function declared with one argument and applied with two, an error);
  - a function used without arguments, or a number applied like a function (error);
  - two indices without a comma on a declared matrix (error, with the comma fix);
  - recursive `let` (error);
  - relations between names in a declaration header (error, suggesting `where`).
- **Gaps:**
  - a sequence with no initial values (hint: "the answer will contain free constants");
  - an unknown in "Solve for" that appears in no row (error, as today).
- **Mode mismatches:** an inequality in Complex mode (error, with "Switch to Real"); a Phase 3 kind in Phase 2 Equation (error naming the phase).

**Checks by Equation itself** (they need mathematics, so they come from Equation's own engine and are shown as diagnostics):
- **Inconsistent guards** (`param a > 0` with `a < −1`): a warning that the assumptions leave no values.
- **Rows that are always true or always false** for every value.

Equation never stops early or drops anything because of a warning. A diagnostic never changes an answer; it only reports.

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

**Screen readers:** rows and answers are spoken as mathematics, using MathLive's spoken form ("x squared plus 2 x plus 1 equals 0"). The following are also announced properly:
- chips, diagnostics and the lightbulb menu;
- progress stages and the final outcome ("Verified exactly", "Stopped: work limit");
- case folding and try values.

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
