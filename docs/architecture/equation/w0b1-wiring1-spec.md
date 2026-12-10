# W0B-1 WIRING1: the real Equation page

Date: 2026-12-05. Status: **merged: part 1a (#77, §8); 1b, reduced (#81, §5, §9; user 2026-12-06); 1c (#82, 2026-12-07, §6, §10).** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It puts on the live Equation page what Wave 0a built:
- the Rust input binder ([W0A-4 INPUT1](../input/w0a4-input1-spec.md), with [W0A-8 CONSTANT1](../input/w0a8-constant1-spec.md)'s `constant` row);
- the MathLive package ([W0A-5 MATHLIVE1](../input/w0a5-mathlive1-spec.md));
- the Instrument look on theme tokens ([the page's look](equation-page-look.md), the [theme token contract](../app-shell/theme-token-contract.md)).

## 1. Decisions (user, 2026-12-05)

| Topic | Decision |
| --- | --- |
| Parts | Three pull requests: **1a** the reader, **1b** the overlay, the side panel and paste, **1c** the look. *Changed 2026-12-05 (user): 1b keeps only the panels and per-rule hiding (§5); 1c is the page's look only.* |
| WebAssembly build | **Cloudflare installs Rust.** `tools/cloudflare-build.sh` installs the pinned toolchain and the wasm32 target, then runs `npm run build`, which builds the binder module. The user sets Cloudflare's build command to `bash tools/cloudflare-build.sh`. Local builds need Rust too. |
| Declarations sent to the solver | **Map what today's solver has** (§3). |
| The solver's own tests | **Compute Engine stays as their LaTeX reader,** through one test-only helper; product code never imports it for Equation input, and a check enforces it. Seam 1 is re-run through the new bridge as a pinned test. |
| `[+ unit]` slot and siunitx paste | **Built now** (1a and 1b). Until U1 every unit stops Solve with a typed error (`units-not-yet`, §4). *The slot is built (1a); siunitx paste moves to E2 (user, 2026-12-06).* |
| Per-rule hiding of warnings and hints | **In 1b:** a switch per rule in Settings (errors never), and a "hidden" filter in the Problems panel. |
| The paste review banner | **In 1b.** *Moved to E2 (user, 2026-12-05).* |
| Role colours | **Tuned in 1c's screenshot review,** on the real page. |
| Focus colour | **Blue for the whole app, #6ea8ff.** Not sky blue, which is already the hint colour (`--diag-hint`), and which nearly vanishes where it meets the pale row fields (1.0–1.4:1 against 1.4–1.9:1). The tab strip's clipped focus ring is fixed in 1c. |

**Earlier decisions this gate carries out:**
- the red error badge and the amber bulb, in a fixed gutter slot (language spec §10, lightbulb refinements);
- the binder's reading and fix titles rendered as math (W0A-5 §4);
- a plain log is the natural logarithm, shown as a reading with a switch; the keypad's log key becomes log₁₀ (language spec §10, §15);
- Re, Im and conj become typed refusals until the solver has them;
- History's bound problem stays W0B-2 CONTRACT1.

## 2. Findings that shaped the plan

- **The app had no WebAssembly.** The binder module (`rezanova-input-wasm`, the plain build) is 652,606 bytes, 231,842 gzipped. It loads in a worker, only when an Equation tab reads its rows.
- **The solver read LaTeX.** Each row was parsed by Compute Engine twice: once in the row-reader worker for the page, and again inside the solver worker (`service/input.ts`). Its core reader (`core/representation/mathjson.ts`) is plain JSON, so the bridge hands the solver the MathJSON shape the old reader produced, and the solver core does not change.
- **`MathEditor` reported a normalised copy of the field's LaTeX.** The binder's positions refer to the field's own text, so the Equation page stores the raw text (`rawValue`).
- **Only CI's `rust-core` job had the wasm32 target,** and Cloudflare's git build has no Rust.
- **The binder kept a declaration's unit annotation uninterpreted** (`var v [km/h]` bound as if the unit were absent). A unit must never be dropped, so 1a adds the `units-not-yet` rule.

## 3. Part 1a: the reader

**The build:**
- `npm run build:input-wasm` (`tools/build-input-wasm.mjs`):
  - builds the plain module in `crates/`;
  - copies it to `src/lib/input-language/generated/rezanova-input.wasm`, which is gitignored;
  - adds the wasm32 target to the pinned toolchain when rustup lacks it.
- **`build`, `dev`, `test:unit` and `test:mathlive-ext` run it first.** Cargo does nothing when the module is up to date.
- **CI:** `ci-linux`, `e2e-linux` and `release-linux` install the `crates/` toolchain, which brings the target.
- **Cloudflare:** `tools/cloudflare-build.sh` (§1).

**Reading in a worker:**
- **`src/lib/input-language/`** holds the shared pieces:
  - the contract-v2 decoder, moved from `tools/input-parity/`;
  - `createBinder`, the alloc, copy, bind and free loop over the module's exports;
  - a Node helper for tests.
- **`problem.worker.ts`:**
  - loads the module with `instantiateStreaming`, falling back to bytes when a server sends the wrong MIME type;
  - binds a tab's rows;
  - answers with the bound problem and the bridge's solver input.
- **`problem-reader.ts`:**
  - one worker for every tab;
  - the latest request per tab wins;
  - a 64-entry cache keyed by the rows;
  - the page asks 120 ms after typing stops.
- **If the module cannot start,** the page says so, offers Retry and does not solve.

**The bridge** (`src/lib/new-equation/bridge/`) turns the bound problem into solver rows. Names follow the old reader's spelling, so answers print as before.

| Bound problem | Solver input |
| --- | --- |
| a math row | a relation or logic-formula row, with its names and signs |
| `var x` | an automatic Solve-for target |
| `param a, b > 0 where a < b` | parameters, plus one assumption row per guard and per `where` condition. `∈ ℝ` adds nothing; another set is a typed refusal. |
| `constant q: elementary-charge` | the name `q`, kept in the answer, plus the assumption `q > 0`. π, e, i and φ become the solver's own constants. |
| `let y = …`, `let f(x) = …` | expanded into every use before solving; the binder has already refused circular ones |
| `function`, `sequence`, `index` | a typed refusal naming the wave that brings them |
| Re, Im, conj, and anything else the solver lacks | a typed refusal at the symbol |

- **Every refusal carries its place** (row, field, UTF-16 range), so 1b can underline it.
- **Automatic Solve for:**
  - the declared targets;
  - without any, the old rule (one name per equation row, in x, y, z, t order) over the binder's free names;
  - the Solve-for chips still override.

**The solver's input:**
- **`EquationRequest.rows`** holds the bridge's rows instead of LaTeX.
- **`lowerEquation`** reads them directly, metering work by their size.
- **The old Compute Engine reader** becomes `src/lib/new-equation/testing/latex-rows.ts`. It is used only by the solver's tests (through `equationRows`), the seam-1 tool and test harnesses.
- **A unit test walks the static imports** of both workers and the page runtime, and fails if Compute Engine or `testing/` is reachable.

**The page's rows:**
- **Drafts** hold `RowInput`s, the contract's own row shape, under `rezanova.new-equation.drafts.v2`. Version 1 drafts are read once, each string becoming a math row; the old key is left as it is.
- **Each row has a kind:** math, `var`, `param`, `constant`, `let`, `function`, `sequence` or `index`. It is set by:
  - a key before the field, or "+ Declaration";
  - `/param`-style commands, or a keyword and a space at the start of an empty row.
  Backspace at the start of an empty declaration returns it to a math row.
- **Slots:**
  - `var` and `param` rows have `[+ where]`, a field of its own, and `[+ unit]`, which writes the reserved annotation after the names;
  - `constant` rows have the meaning slot from W0A-8.
- **Errors and bridge refusals** show as a note under their row, and Solve waits. Warnings and hints come with 1b's overlay.
- **The keypad:** Equation's keyboard has log₁₀ (`\log_{10}`) in place of log. The shared key catalogue is unchanged, so other pages keep theirs.

## 4. The `units-not-yet` rule

- **An error** on:
  - a declaration's unit annotation (`var v [km/h]`);
  - a unit token (`\htmlData{unit=…}`);
  - an uncertainty token.
- **Message:** units are read from U1 on.
- **Fix:** remove it.
- **Scope:** the binder is shared, so the rule holds for every workspace until U1 replaces it with the units checker.

## 5. Part 1b: the Names and Problems panels, and hiding rules one by one

**Reduced under the MathLive freeze (user, 2026-12-05).** 1b keeps the Names panel, the Problems panel and per-rule hiding. Everything inside the maths fields moves to the native editor's E2:
- the marks;
- the gutter's badge and bulb;
- the lightbulb and meaning menus;
- completion.

All paste handling moves to E2 too: the paste review, siunitx conversion and multi-line splitting.

**Decisions (user, 2026-12-06):**

| Topic | Decision |
| --- | --- |
| Solve for | **Moves into the Names panel.** A choosable name's chip moves it up; × moves it back. The empty list and Automatic stay. Real/Complex moves beside Solve. |
| Readings chips | **Shown only, until E2.** No switches. |
| Warnings and hints | **In the Problems panel only.** Errors stay under their rows. |
| Hiding | **"Hide this rule" on each warning or hint line, with Undo,** besides the switch per rule in Settings → Equation and the "hidden" filter. Errors can never be hidden. |
| Fixes | **Listed only, until E2.** Nothing rewrites a row. |
| Below 1000 px | **The panel follows the answer.** Nothing above it moves as problems come and go. |

**The parts:**
- **The binder's texts mark their maths.** Messages, reading texts and fix titles wrap their maths as `\(…\)`, the delimiters LaTeX uses for maths in text. The panels and the row notes render them through one component, so no raw LaTeX reaches the page (W0A-5 §4: "W0B-1 renders them as math"). A check in every binding test keeps raw LaTeX out of the prose.
- **The rules document.**
  - `ri_rules()` lists every rule with its level and a plain-words title.
  - The app keeps the warnings and hints as a TypeScript list, so Settings needs no WebAssembly.
  - A test requires the list to match the module exactly.
- **The setting.** `equationHiddenRules`, kept on the web and on the desktop, holds hideable rule ids only.
- **Settings → Equation.** A switch per warning and hint rule, and "Show all".
- **The side panel.**
  - **Names:** Solve for, Parameters (each choosable name with "Solve for"), Constants (name · meaning), and Readings as dashed chips.
  - **Problems:**
    - counts, and a line per problem with its row and its fixes as text;
    - "Hide this rule" with Undo;
    - the "hidden" filter;
    - Ctrl+Shift+M to reach it.
  - It sits beside the rows from 1000 px wide, and after the answer below that.

## 6. Part 1c: the look, with the fixes from testing 1b

**Already decided (user, 2026-12-05):**
- the focus colour is #6ea8ff for the whole app;
- 1c fixes the tab strip's clipped focus ring;
- the user tunes the role colours in a screenshot review before 1c merges.

**Decisions after testing 1b (user, 2026-12-06):**

| Topic | Decision |
| --- | --- |
| The "Formatting only… “quad”" hint | **Stop flagging spaces.** The page's editor turns a plain Space into `\quad`, and the binder then reported it. The binder no longer reports spacing commands, which reading ignores and which never change the meaning. It still reports display commands, which only arrive by paste (`\displaystyle`, `\big`, `\limits`), named in words ("display style"). Space keeps inserting `\quad`, so typing keeps its visual gap. |
| When | **In 1c,** with the Settings width. |
| Settings and Guide | **Both fill the window, like History.** The shared page card was capped at 1668 × 900 px, and only History, Graphing and Notebook overrode the cap. Guide keeps a readable line length inside. |
| History | **Its own gate, after Wave 0,** with the roadmap's "global History" item (the user: History "needs a big gate fix because we need to store how answers are shown and accessed"). 1c leaves History alone. |

**The parts:**
- **The binder reports display commands only.** The rule keeps its id (`formatting-only`), so hidden-rule settings stay valid. Its title becomes "Display commands".
- **Every page fills the window.** The shared `.app-page` card fills it, as History's did.
- **Focus.** `--focus-ring` and the field focus tokens become #6ea8ff app-wide. A workspace tab draws its ring inside its button, so the tab's clipping and the strip's scroll box no longer cut it.
- **Instrument on tokens,** per [the page's look](equation-page-look.md):
  - pale LCD fields, with a band of the kind's colour on declaration rows;
  - recessed keyword keys, one colour per kind of name;
  - Solve as the one bright control, a recessed Real/Complex switch;
  - the answer on a larger LCD;
  - the phone layout (below 600 px a declaration's field stays beside its key);
  - high contrast, which did not reach the Equation page before.
- **`new-equation.css`** reaches zero raw colours. Its fields get the MathLive package's `mle-field` class, whose colour rules reached no field before.
- **Review:**
  - the Equation scenes, captured in Chromium and WebKitGTK, on a private review page;
  - Settings and Guide change because they fill the window; other pages stay at ΔE 0;
  - the user tunes the role colours before it merges.

## 7. Evidence (each part)

- **Static checks:** `tsc -b`, lint, the colour ratchet, file sizes and the CI registries.
- **Rust:** the binder's Rust tests and the WebAssembly checks for any Rust change.
- **Tests:** unit tests (without Integration's slow lanes and Notebook) and UI tests.
- **Playwright on the real app,** keyboard-only included, as the roadmap row requires.
- **The build** from a clean generated directory, with the bundle report.
- **A WebKitGTK smoke test** of the built app: bind a row and solve.
- **Mutation checks** for the riskiest code of each part.

## 8. Part 1a results (2026-12-05)

**What was built:** §3 and §4, in seven commits after the specification. Two findings changed the plan:
- **Typed square brackets did not read.** MathLive writes a typed `[` as `\left\lbrack … \right\rbrack`, and the reader refused `\lbrack` as "not a delimiter", so no bracket typed on the real page could be read. `\lbrack` and `\rbrack` now read as square brackets, sized or not (a reader fix in `atoms.rs` and `decl.rs`, with test cases).
- **Nested quantifiers are written with colons.** The language reads `\forall x:\exists y: …`; the comma form (`\forall x,\exists y: …`) is a reading error with a clear message. The page's Statement example uses the colon form.

**Keys typed at once went astray (fixed in 1a, owner decision).** It was on `main` too.
- **The cause:** MathLive 0.111.4 moves the focus into its keyboard sink only in a timer after a press or `focus()`: about 70 ms in Chromium and 65 ms in WebKitGTK.
- **What it did:** until the timer ran, keys went to whatever still had the focus.
  - After a click, the first keys were dropped.
  - After Shift+Enter, the first key went into the row above: `x+y=4` became `x+y=4x`, even at 120 ms a key.
  - After `where `, the condition went into the main field.
- **The fix:** `takeFocusAtOnce` (`src/lib/mathlive-ext/adapter.ts`, the package's one place for MathLive internals) focuses the sink at once, for every MathEditor.
  - It runs on a mouse or pen press, and after MathLive's own `focus()`, so the scroll into view still happens.
  - MathLive itself is unchanged.
- **Checks:**
  - a Playwright test that types with no pause: a click, Shift+Enter, a declaration with `where `, and a click inside text;
  - it fails without the fix.
- **Upstream:** a report is drafted (`docs/architecture/input/mathlive-upstream-report.md` §4).

**Size** (the bundle report, against `main` at `8c8be52c`):

| | `main` | 1a |
| --- | --- | --- |
| Eager JavaScript | 2,386.94 kB (659.56 kB gzip) | 1,359.40 kB (384.54 kB gzip) |
| Equation solver worker | 1,723.9 kB | 667.5 kB |
| Row reading | `row-reader.worker` 1,055.8 kB | `problem.worker` 18.9 kB + the module 655.2 kB |

The page no longer loads Compute Engine at start (it is still loaded on demand, for the shared math display), and neither worker contains it.

**Evidence:**
- **Rust:** every `rezanova-input` test with 64-bit and 32-bit digits; `cargo fmt`; clippy `-D warnings` for the workspace and wasm32; the input module's corpus check in both WebAssembly builds (1,540 rows bind as native); the policy.
- **Seam 1** through the bridge: 1,397 same, 110 unread, 9 explained, 11 new-only, 13 today-only, 0 unexplained. Only the refusals' wording changed in the pinned report.
- **Unit tests:** 272 files, 2,355 tests, all passing, without Integration's slow lanes. Among them:
  - the bridge (16): each row of the mapping table, `let` written out with its parameters in order, nested `let`s, constants assumed positive, every registry constant classified, refusals with their places;
  - the problem reader (6), the binder (4), the import check (5), seam 1 pinned (1), the row kinds (5), the drafts' migration.
- **UI tests:** 46 files, 269 tests. The Equation page's include declaration rows by keyword and space, slash command and kind list, Backspace, `where` by button and by typing, the unit slot, the meaning slot, refusals and units blocking Solve, the + Declaration menu, and log₁₀.
- **Playwright** (Chromium, on the built app):
  - the Equation spec's 5 tests, three of them new: declaration rows, the diode solved with its constants, a unit blocking Solve, typed brackets solving, log₁₀; a version 1 draft loading as math rows; keys typed at once landing in the right field;
  - the canaries (2); persistence, History and Guide (8); the MathLive prototype (31).
- **WebKitGTK 2.52.6** (the desktop engine, through G2's runner): the built app binds a row, solves x² = 4 (verified), then solves the diode example.
- **WebKitGTK focus timing:** after a press and after `focus()`, the focus reaches the field at once with the fix (0 ms), against 65 ms without it.
- **Mutation checks**, each caught:
  1. a `where` condition dropped;
  2. a constant not assumed positive;
  3. a `let`'s parameters in the wrong order;
  4. declared unknowns ignored;
  5. the runtime importing the test-only reader.
- **Static checks:** `tsc -b`, ESLint (no errors; one existing warning in Graphing), stylelint, the colour ratchet, file sizes, CI alignment, the seam selector, the clipboard contract, placeholders, feature probes, canary registry and boundaries.

**For the owner before 1a merges:** set Cloudflare's build command to `bash tools/cloudflare-build.sh`. The script was run here both with Rust present and from an empty home directory, where it installed rustup and the pinned 1.100.1 toolchain with its wasm32 target.

## 9. Part 1b results (2026-12-06)

- **Built** as §5 says, in five commits.
- **The binder's texts mark their maths.**
  - `crates/rezanova-input/src/text.rs` holds the form and its helpers (`math`, `delimiter`, `command`, `mention`, `well_formed`).
  - About 160 message, reading and title sites now mark their maths. Parse errors name tokens in words ("an opening brace", "“frac”") or as maths.
  - The check in `tests/common::check_bound` covers every binding test, the 1,540 corpus rows and the sweeps: no text holds raw LaTeX outside `\(…\)`.
  - The test dumps, the pinned corpus contract hash and the seam-1 report change in their texts only. Seam 1 stays at 0 unexplained.
  - The bridge marks the displays in its own refusals, including the name in "cannot be solved for yet (the name …)".
- **The rules document.**
  - `Rule::title` gives all 78 rules a plain-words title. `Rule::is_reading` marks the 16 rules that give readings, and every binding test checks it.
  - `ri_rules()` writes `rezanova-input/rules`.
  - `src/lib/input-language/rules.ts` holds the 21 hideable rules (11 warnings, 10 hints). A test requires it to equal the module's warnings and hints exactly.
- **The setting.**
  - `equationHiddenRules` keeps hideable ids only on the web.
  - The desktop store keeps well-formed ids, each once, at most 200.
  - It has its feature probe. Settings → Equation has a switch per rule and "Show all".
- **The panel.**
  - The Names panel: Solve for (moved from the bar under the rows), the choosable names with "Solve for", the parameters, the constants, and the readings by text.
  - The Problems panel: the counts, the lines with their fixes as text, "Row n", "Hide this rule" with Undo, the hidden filter, and Ctrl+Shift+M.
  - Real/Complex sits beside Solve.
- **One addition to the plan.** An empty declaration row stays out of the Problems panel as well as off its row (PAGE-FIX's rule). The line beside Solve names it.
- **Measured on the built app (Playwright, Chromium):**
  - at 1280 px the panel sits to the right of the rows; at 800 px it follows the answer;
  - using a declared name clears its "unused" warning, and declaring a new unused name brings one back: no row moves either time ([0, 0, 0] both times);
  - hiding a rule, Undo, the hidden filter, Ctrl+Shift+M, Tab into the panel, and the Settings switch all work.
- **WebKitGTK 2.52.6** (the built app):
  - a case-only warning appears in the panel, with no raw LaTeX;
  - the panel sits beside the rows;
  - hiding works, and Ctrl+Shift+M focuses the panel's heading;
  - Solve answers.
- **Mutation checks, each caught:**
  - a message with an unmarked LaTeX display (the texts check);
  - the hidden filter ignored;
  - an error rule made hideable;
  - a rule missing from the TypeScript list;
  - the panel under the rows at 800 px;
  - warnings under rows;
  - the desktop store's sanitizing removed.
- **Not this gate's:**
  - the desktop app's `Settings` has no `notebook` or `historyPageNotationMode` fields, so those preferences fall back to their defaults after a save on the desktop (open questions);
  - the MathLive prototype's suite (not in CI) passes 30 of 31; its marks-follow-a-moved-field test fails in the full run and passes alone (3 of 3).

## 10. Part 1c results (2026-12-06)

- **Built** as §6 says, in five commits.
- **The binder reports display commands only.**
  - The lexer's blank list splits into spacing and display commands; reading still skips both.
  - The hint lists display commands in words ("display style", "text style", "a bracket size", "limits placement"), each once.
  - The rule's title is "Display commands"; its id stays `formatting-only`.
  - The corpus has no display commands, so the hint leaves 32 rows and 13 more rows come out clean (1,239 of 1,486 read). The pinned corpus contract hash changes in texts only.
  - **Seam 1 needed a real fix.** It had explained its two `\quad+\quad` rows through the hint's "remove them" fix. The comparison now blanks spacing itself and names it "reading skips spacing (INPUT1 spec §4)", and stays at 0 unexplained.
- **Every page fills the window.**
  - The shared `.app-page` card fills the window as History's did. History's own copy of that rule is gone.
  - Guide's reading column is at most 1,240 px, centred.
  - Settings, Guide and History measure the same box at 1280 and 1920 px.
  - In WebKitGTK the old card's `100vw` counted the scrollbar, so pages ran wider than the window and showed a horizontal scrollbar; that is gone too.
- **Focus.**
  - `--focus-ring` is #6ea8ff; the field focus tokens follow it.
  - The two shell rules that drew focus in accent colours (Guide's route buttons, Settings' switches) now read it.
  - The tab strip's buttons draw their ring inside, so the tab's clipping no longer cuts it.
  - Graphing's and Notebook's own focus styles are theirs and unchanged.
- **The Instrument look,** with `new-equation.css` at 0 raw colours and 0 shadows (from 25 and 1):
  - LCD fields, a 5% tint and 6 px band per declaration kind;
  - recessed keys in the kind's colours;
  - Solve the one bright control; Real/Complex and the answer style recessed;
  - the answer on the larger LCD.
  - The new theme tokens are listed in the theme token contract (§3).
- **Phone width.** Below 600 px a declaration's field stays beside its key, and a constant's meaning takes its own line. The key drops its arrow there, so "CONSTANT" fits; it stays a select for the keyboard and screen readers.
- **High contrast reaches the Equation page,** through its own block in the theme, because the page is not an `.app-page`.
- **`mle-field`.** The page's fields carry the MathLive package's class, and the page imports the package's `theme.css`. Its colour rules had reached no field before. Caret, selection and placeholder now follow the theme.
- **Screenshots** (`tools/theme-screenshots`, 9 new scenes, before = `main` at `10a6c588`):

  | Scenes | Chromium | WebKitGTK |
  | --- | --- | --- |
  | The ten Equation scenes, the tab menu and the tab focus | changed (the look) | changed (the look) |
  | Settings (10) and Guide (3) | changed (they fill the window) | changed (they fill the window; no horizontal scrollbar) |
  | History (2), Graph, Notebook, New Integration | ΔE 0 | ΔE 0 |

- **Measured on the built app (Playwright, Chromium):**
  - typing `x␣+␣1=3` puts `\quad` in the row and leaves the Problems panel at "no errors, no warnings, no hints";
  - the row field's background is the LCD gradient, and its caret colour is the LCD ink (`#15251b`);
  - a keyboard-focused tab's ring is `rgb(110, 168, 255)` at −3 px;
  - Settings and Guide measure History's box at 1280 and 1920 px;
  - high contrast turns the Equation page's ink white;
  - at 390 px a `param` row's key ends before its field starts, on the same line.
- **WebKitGTK** (the built app): typed spacing gives no hint; the row fields and the answer are LCDs; Solve gives a verified x = ±2. A scripted focus is not keyboard focus in WebKit, so the ring is measured in Chromium only.
- **Mutation checks, each caught:**
  - spacing reported again (the checker test);
  - a raw colour in `new-equation.css` (the colour ratchet);
  - the card capped again;
  - the focus ring left cream;
  - the tab's ring outside the tab;
  - high contrast not reaching the page;
  - `mle-field` removed.
- **Waiting on the user:** the role colours' review, before 1c merges (§6).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
