# Equation live testing, 2026-12-05: root causes (record only, nothing fixed)

The user tested the Equation page (W0B-1 part 1a) and reported the bugs below in a handoff with screenshots. At the user's request each was traced to its root cause and recorded, not fixed. The fixes are the PAGE-FIX gate in the Phase 2 roadmap; the design questions are in `.memory/open-questions.md` (2026-12-05).

**Fixed in PAGE-FIX (2026-12-05, `docs/architecture/equation/page-fix-spec.md`):**
- Bug 1 (an empty Solve-for list);
- Bug 3 (the false missing unknown);
- the jumping rows;
- Fix 4 (gate IDs and roadmap wording);
- Fix 5 (the `sequence` and `function` messages; the `a_n` syntax itself stays an open question);
- the picker's raw LaTeX, the red-border target and the name field's icons.

Bug 2 (Complex mode) is left as it is, by the user's decision: a capability gate for later.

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


Date: 2026-12-05. Checked on the TIDY1 branch (PR #78, head `76f7e9a1`). Each case was run through the binder, the bridge (`lowerProblem`), `automaticTargets`, `checkRows` and, where the page would allow it, the solver. Nothing was changed, committed or pushed. The temporary probe tests are deleted.

## Summary

| Item | Reproduced? | Root cause in one line |
|---|---|---|
| Bug 1: "does not appear in the other rows" | Yes, but only when "Solve for" is an empty list | Removing the last chip stores `[]`, not "Automatic"; with no unknowns, `checkRows` reads every row as an assumption |
| Bug 2A/2B: "Inequalities need real numbers." | Yes | `checkRows` refuses any order relation over ℂ, including declared guards and the injected constant signs |
| Bug 3: "x does not appear in an equation row." | Yes | A failed `let` lowers to no rows, and the missing-unknown check still runs |
| New screenshot: `var … accident` and `let accident = …` | Yes, as designed | The binder's `redeclared` rule; Solve is off because the bound problem is blocked |
| Fix 4.1: gate ID in a refusal | Yes | `real-restriction.ts` writes the gate ID into `reason`, and the layout prints `Not supported: ${reason}` |
| Fix 4.2: "Phase 2's last wave" | Yes | Literal text in `bridge/lower.ts` and `bridge/convert.ts` |
| Fix 5.1: sequence `a_n` | Yes | The binder's sequence signature asks for arguments, and its message names `f(x)` |
| Fix 5.2: `function f(x+1)=2` | Yes | The name check's generic message |
| UI 1: icons over the constant name | Not checked in a browser | MathLive's toolbar icons in a narrow field |
| UI 2: raw `\pi`, `\hbar` in the picker | Yes (code) | The sublabel joins LaTeX strings as text |
| UI 3: red border on the meaning box | Likely (code) | The row's error flag goes to `MeaningSlot`, not to the field the diagnostic names |
| §5.1: "Assuming −a − b < 0" | Fixed by PR #78 | TIDY1's step 1c flips an all-negative relation; it now reads "Assuming a + b > 0" |
| §5.2: diode | Fixed by PR #78, except two items | `kT ≠ 0` in "Conditions used" and the upright Iₛ remain |
| §5.3: factor before the quadratic formula | Not re-run | Simplifier or solver |
| §5.4: common factor 2 | Yes, still on #78 | `(−2 − √(4 − 4a))/(2a)`: no content cancellation in the quadratic route |

The testing was most likely done on `main`, without #78.

## Bug 1 (blocker): bogus "do not appear in the other rows"

**What I found:**
- **The binder and the bridge are correct.** `kx` reads as `k·x`. Automatic targets are `["x"]`. `checkRows` says ready.
- **The error appears only with an empty explicit list.** With targets `[]`, `checkRows` returns exactly the screenshot's two messages: "k does not appear in the other rows." (row 1) and "k, x do not appear in the other rows." (row 3).

**The path:**
1. `NewEquationPage.tsx:133`: the chip's × sets `targets.filter(x => x !== t)`. Removing the last chip stores `[]`, an explicit empty list, not `null` ("Automatic").
2. `useNewEquationRuntime.ts`, `resolvedTargets`: `draft.targets ?? automaticTargets(...)` keeps `[]`.
3. `rows.ts`, `checkRows`: a row is an assumption when none of its symbols is a target. With no targets, every relation row is an "assumption", the set of used symbols is empty, and every row errors.

**Why row 2 shows nothing:** a constant adds its sign row (`k₁ > 0`) only when the constant is used. `k₁` is not used, so there is no row to flag.

**Two faults:**
- an empty "Solve for" is a state the page can reach but has no meaning;
- `checkRows` calls a Math row an assumption.

## Bug 2 (blocker): Complex mode and order relations

**What I found:** `rows.ts`, `checkRows`: `domain === 'complex' && r.signs.includes('order')` gives "Inequalities need real numbers." It fires for:
- the declared guard `R, L, ω > 0`;
- the sign row `e > 0` that the bridge adds for a used constant (`bridge/lower.ts`, `constantRows`).

**The rule is a contract rule, not only a page check.** Order assumptions over ℂ are refused by design (EQUATION-ADOPTION1). The canonical Equation schema's validation also rejects them.

Allowing "a real parameter in a complex solve" means a parameter domain (ℝ, ℝ>0) separate from the solution domain. That touches:
- the solver's parameter handling over ℂ (case splitting and sampling assume complex parameters today);
- the verifier;
- the schema's validation.

**This is a design decision, not a bug fix.**

**Also seen in 2A:** the binder hint "i hides the imaginary unit i in every row." fires when the user declares `var i` and binds `j` to the imaginary unit. Telling the user that `i` no longer means the imaginary unit is correct. The open question is whether that warrants a hint at all when another symbol carries the meaning.

## Bug 3 (medium): false missing-unknown after a circular let

**What I found:** with `u = v + 1` and `v = u − 1`, the bridge lowers to no rows and one refusal ("A let cannot use itself."). The binder reports `recursive-let` on both rows.

With "Solve for: x" chosen explicitly, `checkRows` still runs on the empty row list and reports `x` missing.

**Fault:** the downstream target check runs when binding has failed. `ux` itself is read correctly when the lets are valid.

## New screenshot: `var speed, velocity, bump, accident > 0` with `let accident = bump·speed`

**What I found:**
- Multi-letter names are read as single names (`speed`, `velocity`, `bump`, `accident`).
- `3accident` reads as `3·accident`.
- The binder reports `redeclared`: "accident is declared in rows 1 and 2." The bound problem is blocked, so Solve is disabled.
- The let row is dropped. The guards `speed > 0` and `bump > 0` are dropped too, because no remaining row uses those names.
- If the user removed the error, the problem would still not solve. With "Automatic", the targets are all four declared vars, and two of them (`speed`, `bump`) are in no equation row.

**Behaviour as designed:**
- a name has one declaration;
- `var` and `let` are both declarations.

**Questions this raises (left for our discussion):**
- Should `let` on a declared unknown be allowed? It would become an equation row, as the `recursive-let` fix already suggests for a self-referencing let.
- Only row 2 is marked, though the message names rows 1 and 2.
- The fix offered is only "go to the first declaration".

## Fix 4: internal wording in user-facing text

- **Gate ID:**
  - `core/real-restriction.ts:21–22` builds `reason: "EQUATION-RECONSTRUCTION-CLOSEOUT1: i in Real mode: …"`;
  - `presentation/layout.ts:652` prints `Not supported: ${o.reason}`.
  - The same `${owner}: ${detail}` pattern exists for incomplete outcomes: `result-read.ts:161`, `generators/solve.ts:47`, `periodic/complex.ts:356`, `parameters/solve.ts:58`, `systems/eliminate.ts:144`. The page shows those only under "Technical reason" (`NewEquationAnswer.tsx:90`). The `unsupported` path prints the reason in the answer itself.
- **The imaginary unit's name:** the refusal's text says "i" and does not know which symbol the user bound to the imaginary unit.
- **"Phase 2's last wave":** `bridge/lower.ts:38–40` (`function`, `sequence`, `index`) and `bridge/convert.ts:48–49`.

## Fix 5: binder messages

**Sequence:** `sequence a_n` gives "Malformed signature: a sequence is written with its arguments, f(x)." It has two faults:
- the signature grammar wants a call form;
- the message names `f(x)`.

Supporting `a_n` as a sequence signature is a language change in `rezanova-input`, not only new copy.

**Function:** `function f(x+1)=2` gives "A declared name is a letter with optional primes and subscript; found f(x+1)=2." This is the generic name-check message (`crates/rezanova-input/src/error.rs:145`). Its consequence is worse than the message: the declaration fails, so `f(1)` in the next row reads as `f·1`.

## UI polish

1. **Icons over the constant name:** the constant row's name field is a full `MathEditor` with the keyboard and menu toggles (`EquationRow.tsx:102`). Not checked in a browser.
2. **Raw LaTeX in the picker:** `MeaningSlot.tsx:84` prints `m.symbols.join(', ')`, and the symbols are LaTeX strings (`\pi`, `\hbar`).
3. **The highlight target:** `EquationRow.tsx:106–107` passes the row's `error` flag to `MeaningSlot` as `invalid`. The diagnostic's position names the name field (`at.field: 'main'`), and the row does not route the mark by field. Not checked in a browser.

## Simplifier bookmarks

- **§5.1:** fixed on #78. `where a + b > 0` now echoes "Assuming a + b > 0".
- **§5.2:** the conditions and the logarithm are fixed on #78. Two items are open:
  - `kT ≠ 0` listed although `k > 0` and `T > 0` imply it;
  - Iₛ upright beside an italic I. TIDY1's record notes this as not that gate's work.
- **§5.3:** not re-run. Factoring before the quadratic formula belongs to the simplifier or solver design.
- **§5.4:** still present on #78: `x = (−2 − √(4 − 4a))/(2a)`.

## Proposed regression tests (report §6), with today's state

1. **`param k > 0`, `constant k₁`, `kx = 1`:** passes automatically. Fails only with the empty-list state, so the test should remove the last chip.
2. **The phasor case in ℂ:** fails by design today.
3. **`constant e`, `e^x = 3` in ℂ:** fails by design today.
4. **The circular let:** fails (false missing-unknown).
5. **The assumption echo:** passes on #78.

## Added after the second round (record only)

### The rows jump on every edit

Measured frame by frame on the built app (Chromium, Playwright):
- every edit to any row (adding a row, adding a declaration, changing a row's kind) marks **every** row as "reading" for 130–170 ms: a 120 ms debounce (`PROBLEM_READ_DEBOUNCE_MS`, `useBoundProblem.ts:8`) plus the binder's time;
- while reading, every row renders `<p class="ne-row-reading">Reading…</p>` (`NewEquationPage.tsx:110`). It is invisible (opacity 0, fading in after 0.6 s, `new-equation.css:20`) but takes about 26 px, so a Math row goes from 56 to 82 px and every row below moves down;
- while reading, errors are hidden (`EquationRow.tsx:93`), so a row with an error loses its note and gets it back;
- then everything snaps back. With three rows the last one moves 52 px down and back within about 150 ms.
- A new empty declaration row also shows "The row is empty." as soon as it is read.

The "Reading…" line dates from EQUATION-ADOPTION1 (October). It is not MathLive.

### What the roadmap said for each item (before this record)

Since recorded: the roadmap's PAGE-FIX row takes the page defects; the native editor (row E, after Wave 0) takes the marks, bulbs, menus, completion and colour inside fields, replacing 1b's overlay; and SIMPLIFY-DESIGN1's specification takes the common factor 2 (content before cancellation), the perfect-square discriminant (the ± rule) and `kT ≠ 0` (pruning implied conditions).

| Item | Roadmap |
|---|---|
| Bug 1, Bug 3, the jump, the gate ID, "Phase 2's last wave", the function-row message, the raw `\pi` | **Not on the roadmap.** Defects in today's page, solver text or binder copy; no gate names them. |
| Bug 2 (real parameters and constants in a Complex solve) | **Not on the roadmap.** W4's C4 is parameters *over ℂ* (complex parameters), not real parameters inside a complex solve. Needs a decision and a gate. |
| `sequence a_n` | **Not on the roadmap.** The language spec's grammar is `sequence a(n)`; `a_n` is read as a(n) only in math rows. Accepting it in the declaration is a language change. Recurrences themselves are W6. |
| `var` + `let` of one name | A language rule (`redeclared`), as designed. Changing it is a language-spec decision. |
| Red border on the meaning box | W0B-1 part 1b ("marks on every field, from diagnostics") would mark the symbol itself. |
| Icons over the constant name | Not stated; 1b and 1c rebuild the rows and slots. |
| Bulbs, underlines, menus, completion, Names and Problems panels | **W0B-1 part 1b**, next after TIDY1. Today they exist only in the dev prototype (`prototypes/mathlive/`), never in the app's build. |
| One colour per kind of name | **W0B-1 part 1c**, on keyword keys, row bands and chips only. The look decision of 2026-12-04 says "the maths itself is never coloured": symbols inside fields stay in plain ink even after 1c. |
| Factor before the quadratic formula, common factor 2, `kT ≠ 0` | SIMPLIFY-DESIGN1, then W5 (the full simplifier). |
| Upright Iₛ | Not stated. |
| ODEs, recurrences, sums | W6, the last wave. |

### The highlighting, honestly

- **What the page has today (W0B-1 part 1a):** the Rust binder reads the rows; its messages print as plain text under each row. From the MathLive package the page uses only the focus helper and the constant search.
- **What 1b would add:** an overlay drawn above each MathLive field. It reads every atom's box back from MathLive's rendered page after each edit, caret move, resize and font load, clearing a private MathLive cache to do so (`adapter.ts`, `forgetCachedBounds`). Underlines, the gutter badge and bulb, the menus and completion are drawn in that layer.
- **Ceilings of that design:**
  - two trees joined by text offsets: the binder's tree and MathLive's own atoms;
  - private MathLive internals: the bounds cache and the focus timer (`takeFocusAtOnce`);
  - nothing inline that needs layout space, such as an inline hint or a unit chip.
- **Colour inside the maths is possible even on MathLive:** `applyStyle` on a range, with `getValue('latex-unstyled')` for a clean value. It is absent by the look decision, not by a limit.

## The editor direction (user, 2026-12-05; `.memory/decisions.md` and the Phase 2 roadmap's E row)

- **Our own native editor:** a Rust core on `rezanova-input`'s lossless tree, Rust TeX-box layout, a hidden-textarea input, one renderer for fields and answers. It is built in E0–E3, only after Wave 0 is complete and before W1.
- **No fork of MathLive.** Discussed earlier the same day; dropped because it would keep MathLive's own tree.
- **Until then MathLive is frozen** (AGENTS.md). The pains go in `docs/architecture/input/editor-pain-log.md`, which this record seeded.
- **W0B-1:** 1b keeps the Problems panel, the Names panel and per-rule hiding; its overlay and paste review move to E2. 1c is page-only.

## Testing W0B-1 1b (user, 2026-12-06)

The user tested 1b after it merged (#81), with screenshots of the Equation page, Settings and History. Root causes:

| What the user saw | Root cause | Decision (user, 2026-12-06) |
| --- | --- | --- |
| A hint, "Formatting only, ignored when reading: “quad”", on a row typed with spaces | `src/components/MathEditor.tsx` (lines 222–226, since PTX-REAL-POI1) inserts `\quad` on a plain Space. The binder's formatting rule (`bind/checks.rs` `check_formatting`, through `lex::formatting`) reported every spacing and display command, and named `\quad` by its command name | Stop reporting spacing commands; still report display commands, which only arrive by paste, named in words. Fixed in 1c |
| Settings is a narrow card while History fills the window | The shared `.app-page` card (`src/styles/app/shell.css`) is capped at 1668 × 900 px; History, Graphing and Notebook override the cap, Settings and Guide do not | Settings and Guide fill the window. Fixed in 1c |
| History's Result preview shows `\mathrm{Nothing}` for two Calculate entries with an empty Input | History's own notation setting defaults to LaTeX (`src/lib/app-state/schemas.ts`, `historyPageNotationMode`), so every answer shows as code; those old Calculate entries stored `Nothing` as their answer; plain-text mode also turns `\mathrm{…}` into "mathrm…", because the converter does not know `\mathrm` | A History gate after Wave 0 ("History needs a big gate fix because we need to store how answers are shown and accessed"). Also there: Equation's answers read "can't be shown in History yet", and an entry keeps one input string, so an Equation problem cannot be reopened exactly. The Phase 2 roadmap's H row |
| "Not solved yet: inequalities inside a system are coming in a later update" for `var speed, velocity, bump, accident where speed ≠ velocity·bump/accident` | A known limit of today's solver, not a 1b defect | None needed |

## Workarounds to discuss when we reach them (record only)

| Where | What it works around |
|---|---|
| `src/lib/mathlive-ext/adapter.ts`, `forgetCachedBounds` | Clears MathLive's private `_mathfield.atomBoundsCache`, so the atom boxes the overlay reads are current |
| `adapter.ts`, `focusKeyboardSinkNow`, used by `takeFocusAtOnce` in `MathEditor.tsx` | Focuses MathLive's keyboard sink (`[part="keyboard-sink"]`) inside its shadow DOM at once, because MathLive moves focus only after a `setTimeout` (about 70 ms). Without it, the first keys land in the wrong field. Breaks if MathLive renames the sink. |
| `src/lib/mathlive-ext/meanings.ts` | Meanings inside tokens: typing beside a meaning token, and Backspace on it, are caught by a capture-phase `keydown` listener before MathLive sees them |
| `src/lib/mathlive-ext/snap.ts` | Declared names snapped to one token by rewriting the field after shortcuts and edits |
| `src/lib/mathlive-ext/overlay/layer.ts`, `positions.ts` (prototype only) | Underlines and bulbs drawn in a layer above the field from `getElementInfo` boxes read back after every edit, caret move, resize and font load |
| `src/app/new-equation/NewEquationPage.tsx`, symbol tooltip | Finds the symbol under the pointer by reading `getElementInfo` boxes on every pointer move |
| The Equation page, `rawValue` | Stores the field's own LaTeX, because `MathEditor` reported a normalised copy whose positions differ from the binder's |
| `useBoundProblem.ts` (120 ms debounce) and the "Reading…" line | Re-reading the whole problem after every edit; the cause of the jumping rows |
| The phantom bracket | No longer a workaround: MathLive 0.111.4 fixed it; a regression test per fence spelling remains |
