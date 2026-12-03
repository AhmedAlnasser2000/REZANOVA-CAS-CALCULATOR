# W0A-5 MATHLIVE1 — Our MathLive Extension Package

Date: 2026-12-03. **Parts 5a and 5b built.**

This gate builds our MathLive extension package. The [math input language specification](math-input-language-spec.md) §10 and §15 define it; the [page features plan](../equation/equation-page-features.md) §1 defines the marks it draws. It is part of the [Phase 2 roadmap](../equation/equation-phase2-roadmap.md)'s Wave 0, before W0B-1 WIRING1 puts it on the Equation page.

## 1. Decisions (user, 2026-12-03)

- **MathLive moves first** to the latest release, 0.111.4, pinned exactly, in its own pull request (MATHLIVE-UPGRADE1, merged as `484e0f1b`).
- **Two parts, one pull request each:**
  - **5a**, the editor mechanics (§3);
  - **5b**, the overlay prototype (§4).
- **The prototype** is a dev-only page in the repository that binds rows through the input language's WebAssembly module, tested with Playwright. A private claude.ai page built from it lets the user try it from any device.
- **The Names chips** (Solve for, parameters, the dashed default readings) **and the Problems list go in a side panel** to the right of the rows, moving under them below about 1000 px. The prototype shows this layout; W0B-1 builds it.
- **Notebook is left out of checks** until it is reconstructed.

## 2. Layout

| Path | Contents |
| --- | --- |
| `src/lib/mathlive-ext/` | the package: product code W0B-1 wires in, on MathLive's public API only |
| `src/lib/mathlive-ext/meanings.ts` | meaning tokens: reading them, and keeping the caret outside them |
| `src/lib/mathlive-ext/snap.ts` | declared names snapping to one token |
| `src/lib/mathlive-ext/overlay/` | the overlay (5b): positions, the mark layer, the menu, completion, their CSS |
| `prototypes/mathlive/` | the prototype pages (own Vite config, never in the app's build) and their Playwright checks |
| `prototypes/mathlive/index.html`, `page.ts`, `model.ts`, `binder.ts` | the overlay prototype: the Equation rows with the side panel, binding through the WebAssembly module |
| `docs/architecture/input/mathlive-upstream-report.md` | what MathLive should fix, drafted for the user to file |

- Product code never imports `prototypes/` (ESLint), and `tsc -b` checks the prototypes.
- `npm run test:mathlive-ext` builds the plain WebAssembly module and runs the Playwright checks.
- `AGENTS.md`: the check runs on every change to the package and on every MathLive upgrade.

## 3. Part 5a: the editor mechanics

**The phantom fence is fixed by the upgrade.**
- **Trigger:** a programmatic `setValue` of an open fence with nothing after it (`x=\left(`).
- **On 0.108.3:** the field then keeps `\left(\right.` in every later value.
- **On 0.111.4:** this happens for none of the ten fence spellings tried, so no workaround is kept.
- **The check:** one fresh field per fence (upstream report §1).

**Meanings in tokens:**
- **The form:** a meaning is stored as `\htmlData{sym=<meaning id>}{<glyph>}`, which the binder reads. A token is written by applying the binder's switch edits to the row; no separate insertion API is needed.
- **The problem:** MathLive gives such a group two caret positions inside it. A letter typed at the inner position after the glyph goes into the token, and Backspace there leaves `\htmlData{…}{}`.
- **The guard:** `keepCaretOutsideTokens(field)` never leaves the caret inside a token:
  - an arrow to the right into one lands past it;
  - an arrow to the left lands before it;
  - a click, or a move made in code, goes to the nearer edge.
- **With the guard:** typing beside a token stays outside, and Backspace removes the whole token.
- **Copy and paste** keep the token, and **`meaningAt(field, offset)`** reads it.
- **The direction comes from the last arrow key,** not from a remembered position: `setValue` moves the caret without a selection event, so a remembered position goes stale.

**Declared names snapping:**
- **The hook:** `declaredNameShortcut(names)` is a MathLive `onInlineShortcut` hook. When the letters just typed equal a declared name of two or more letters, they become `\mathit{name}`, one italic token the binder reads as that name.
- **What never snaps:**
  - undeclared and partial words, because smart mode stays off;
  - a name that begins another declared name (`ma` beside `mass`), which would fire before the longer name could be typed.
- **Inside a longer run,** `kmassive` snaps its `massive`, as the binder's split reads it.

**Taken while building 5a** (for the user to confirm):
- **The phantom fence:** no workaround, only a regression test, because 0.111.4 does not reproduce it.
- **No `markMeaning` API:** tokens come from the binder's switch edits.
- **Backspace right after a snap** removes the token's last letter (`\mathit{mas}`), as after MathLive's own shortcuts. The shortened word is no longer the declared name. Giving the letters back would need internals.
- **Not a CI job:** `npm run test:mathlive-ext` runs locally on package changes and MathLive upgrades, like the seam-1 check. CI's browser job runs only the canaries and two specs today.
- **Upstream:** the phantom fence needs no report. A new defect in 0.111.4, SSML tags in the textbox's accessible name, is drafted for the user to file (upstream report §2).

**Evidence:**
- **Unit** (`src/lib/mathlive-ext/mathlive-ext.test.ts`, 5 tests):
  - the token form and refused ids;
  - token spans from element info as MathLive 0.111.4 reports it, two adjacent tokens included;
  - the caret rule;
  - which names snap.
- **Playwright** (`prototypes/mathlive/tests/editor.spec.ts`, Chromium, 9 checks):
  - the phantom fence per spelling;
  - a token's round trip and meaning;
  - what MathLive does without the guard;
  - arrow keys across two tokens never resting inside;
  - real mouse clicks on a marked letter;
  - typing beside and Backspace after a token;
  - copy and paste;
  - the binder reading the stored meaning (with the two-meanings hint);
  - snapping, including the binder reading `\mathit{massive}` as the declared name.
- **Mutation checks**, each caught:

| Mutation | Caught by |
| --- | --- |
| the guard never listens | 3 Playwright checks |
| arrow directions swapped | 1 unit test, 2 Playwright checks |
| a name that begins another snaps | 1 unit test, 1 Playwright check |
| a token's start off by one | 1 unit test, 2 Playwright checks |

**Gates:**
- `tsc -b` (now with the prototypes) and ESLint;
- the package's unit tests and `npm run test:mathlive-ext`;
- `test:file-sizes`, `test:ci-gate-alignment`, the memory validator and `test:app-identity` (Node 24).

## 4. Part 5b: the overlay prototype

**From the binder's ranges to the screen** (`overlay/positions.ts`):
- **The problem:** the binder reports UTF-16 ranges of the row's LaTeX, while MathLive's public API reports atoms by caret offset (`getElementInfo`: the atom's LaTeX, depth and screen box).
- **The map** matches each leaf atom (`x`, `2`, `\sin`, `\mathit{m}`) to the next symbol token of the row's LaTeX. It skips structure (`\frac`, braces, `^`, `\left(`) and the arguments that are not mathematics (`\htmlData`'s attributes). A structure such as a fraction or a bracket group covers its children's range, so a mark over a whole fraction includes its bar.
- **No guessing:** when a leaf matches no token, the map gives up for that row. The layer is marked `data-state="unplaced"` and draws nothing, while the problem still shows in the Problems list.
- **Boxes come after rendering:** they exist only once MathLive has drawn, so the layer redraws on the next animation frame after each edit, caret move, resize and font load.

**The mark layer** (`overlay/layer.ts`, `overlay.css`):
- **It sits over the field** and takes no pointer events. MathLive's rendering is never changed.
- **Each kind has its own shape,** so colour is never the only difference:

| Kind | Mark |
| --- | --- |
| error | red, wavy |
| warning | amber, solid |
| hint | dotted |
| a letter given another meaning, when one letter has two in the problem | double (a dashed shape is kept for a third meaning; no sample needs it) |

- **A default reading draws nothing on the row;** it shows only as a dashed chip in the side panel.

**The gutter:** a fixed-width slot before each field.
- **The red error badge** shows on any row with an error, until it is fixed.
- **The amber bulb** shows only on the row being edited, and only when that row has a switch or a fix.
- **Nothing moves** when either appears, checked by comparing every row's box before and after.

**The lightbulb menu** (`overlay/menu.ts`):
- **Four kinds of line:** reading ✓, switch ⇄, fix ✎ and explain ?, the last changing nothing.
- **Opening it:**
  - Ctrl+. (Cmd+. on macOS) or Alt+Enter on the symbol at the caret;
  - a click on the gutter icon;
  - a click on an underlined symbol.
- **It is a real menu** (`role=menu`): arrows, Home, End and Enter work; Escape, Tab or a click outside closes it; the focus goes back to the field.
- **A switch or fix** applies the binder's own edits at UTF-16 positions, then its removed rows, then its added rows, placed first (`model.ts`). It states its reach ("adds `var xy`; changes row 1"), and a toast offers Undo.

**The meaning menu** is the same menu on a letter with a default meaning (`e`, `log`). It shows the meaning and each alternative, in up to three scopes:
- **this occurrence:** the binder's switch, which writes a token (5a);
- **every occurrence in this row**, offered when the row has more than one;
- **every occurrence in the problem**, offered when other rows have one.

The last two are one-time actions that write a token into each occurrence present at that moment.

**Completion** (`overlay/completion.ts`):
- **What it looks up:** a prefix lookup in the problem's declared names, the keywords and the built-in functions.
- **When it appears:** after two letters at the caret's depth, or one right after a number (`2.5h`).
- **The order:** declared names first, then shortest first.
- **Keys:** Tab inserts, the arrows choose, Escape closes, and the focus stays in the field.

**The page** (`prototypes/mathlive/index.html`):
- **The rows:** each has a keyword picker (math, `param`, `var`, `function`, `sequence`, `let`, `index`), the gutter and a remove button.
- **Binding:** rows are bound through the plain `rezanova-input-wasm` build and the contract decoder, 120 ms after typing pauses.
- **The side panel** (the user's layout) sits to the right of the rows:
  - Names: Solve for, Parameters, and the Readings as dashed chips;
  - Problems: counts per level, one line per diagnostic that jumps to its symbol, and a button for each fix.
- **Narrower screens:** the panel moves under the rows below 1000 px, and stacks for phones below 600 px with no sideways scroll.
- **Themes:** it follows light and dark.
- **The samples** come from §12 and the corpus:
  - the mixed sample;
  - Coulomb's law;
  - the diode's two e's;
  - a plain log;
  - degrees (sin 30°, x²°);
  - a typo of a declared name (`mas`);
  - `x<-2\cup x>2`;
  - `\sin x y`.

**The link:** the page is built with its own Vite config into static files (the module, the WebAssembly file and MathLive's fonts) and published as a private claude.ai page. In claude.ai's viewer it loads and binds: all five rows are drawn, and the three problems and seventeen chips are shown.

**Taken while building 5b** (answered by the user, 2026-12-03):
- **The problem scope:** it writes a declaration row after all. The new `constant` row is built in [W0A-8 CONSTANT1](w0a8-constant1-spec.md), and the prototype's menu now takes the problem scope from the binder.
- **Clicks:** a click opens a menu only on an underlined symbol, kept.
- **Titles with LaTeX:** W0B-1 renders them as math.
- **The positions map:** the boxes it reads are now live. W0A-8 found that MathLive's cached boxes went stale when a field moved, and `src/lib/mathlive-ext/adapter.ts` clears that cache.

The choices as first written:
- **The problem scope writes tokens, not a declaration row:**
  - §15 says the problem scope "writes a declaration row", but the language has no declaration for a letter's meaning (its keywords are `param`, `var`, `function`, `sequence`, `let`, `index`), and `param e` would make e an unknown rather than the elementary charge;
  - the prototype therefore marks every occurrence present at that moment, like the row scope;
  - a declaration form for meanings is a language decision for W0B-1 or a spec amendment.
- **A click opens a menu only on an underlined symbol:**
  - §15 says a click on a letter opens its meaning menu, but a click also places the caret, and a menu on every click would get in the way of editing;
  - on a plain letter, Ctrl+. or Alt+Enter opens it, and so does the gutter icon.
- **Titles with LaTeX in them:** the binder's reading and fix titles hold raw LaTeX (`\sin(x)·…`, `I_{0}·(…)`), and the prototype shows them as text. W0B-1 either renders them or asks the binder for plain-text titles.
- **The positions map** is checked on every sample, and its unit tests cover fractions, scripts, brackets, styled letters, meaning tokens and operator names. A row it cannot map shows no underline, and never a misplaced one.

**Evidence:**
- **Unit tests** (12 in the package):
  - `overlay/positions.test.ts` (5):
    - tokens and their UTF-16 ranges;
    - `\htmlData`'s attributes skipped;
    - leaves and structures placed, with a range's boxes;
    - styled letters, meaning tokens and operator names;
    - a row that does not match refused;
  - `overlay/completion.test.ts` (2): the ranking and the two-letter rule; the word before the caret at its depth;
  - 5a's 5 still pass.
- **Playwright** (Chromium, 22 checks):
  - `tests/overlay.spec.ts` (10):
    - each mark's box against the boxes of its atoms (`\sin x y` covered and `= 1` not; `mass`'s four letters);
    - every sample placed;
    - the badge and bulb with no layout shift;
    - the menu by keyboard (switching log to `\log_{10}`, then Undo);
    - Escape returning the focus;
    - a click on an underlined symbol (both fixes);
    - a fix from the Problems list;
    - the meaning menu setting one occurrence;
    - completion inserting `\mathit{mass}` with Tab;
    - the panel beside, then under, the rows;
  - `tests/model.spec.ts` (3): edits at UTF-16 positions from the end of each field; removed and added rows and the reach; the binder's own fixes clearing their problems;
  - 5a's `tests/editor.spec.ts` (9) still passes.
- **Screenshots** were checked wide, narrow, on a 400 px phone, and in dark.
- **Mutation checks**, each caught:

| Mutation | Caught by |
| --- | --- |
| a mark drawn one atom off | 1 unit test, 1 Playwright check |
| a fix applied at UTF-8 byte positions | 1 Playwright check (model) |
| completion without declared names first | 1 unit test, 1 Playwright check |
| the bulb on rows not being edited | 1 Playwright check |

**Gates:** as in 5a, with `npm run test:mathlive-ext` running all three spec files.

## 5. Next

W0B-1 WIRING1 puts the package on the Equation page:
- the overlay on each row's field;
- the side panel in the page's layout;
- binding through the module behind the page's own adapter.

The choices above are confirmed or changed first.
