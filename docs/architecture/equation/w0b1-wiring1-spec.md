# W0B-1 WIRING1: the real Equation page

Date: 2026-12-05. Status: **part 1a under way; 1b and 1c planned.** It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0. It puts on the live Equation page what Wave 0a built:
- the Rust input binder ([W0A-4 INPUT1](../input/w0a4-input1-spec.md), with [W0A-8 CONSTANT1](../input/w0a8-constant1-spec.md)'s `constant` row);
- the MathLive package ([W0A-5 MATHLIVE1](../input/w0a5-mathlive1-spec.md));
- the Instrument look on theme tokens ([the page's look](equation-page-look.md), the [theme token contract](../app-shell/theme-token-contract.md)).

## 1. Decisions (user, 2026-12-05)

| Topic | Decision |
| --- | --- |
| Parts | Three pull requests: **1a** the reader, **1b** the overlay, the side panel and paste, **1c** the look. |
| WebAssembly build | **Cloudflare installs Rust.** `tools/cloudflare-build.sh` installs the pinned toolchain and the wasm32 target, then runs `npm run build`, which builds the binder module. The user sets Cloudflare's build command to `bash tools/cloudflare-build.sh`. Local builds need Rust too. |
| Declarations sent to the solver | **Map what today's solver has** (§3). |
| The solver's own tests | **Compute Engine stays as their LaTeX reader,** through one test-only helper; product code never imports it for Equation input, and a check enforces it. Seam 1 is re-run through the new bridge as a pinned test. |
| `[+ unit]` slot and siunitx paste | **Built now** (1a and 1b). Until U1 every unit stops Solve with a typed error (`units-not-yet`, §4). |
| Per-rule hiding of warnings and hints | **In 1b:** a switch per rule in Settings (errors never), and a "hidden" filter in the Problems panel. |
| The paste review banner | **In 1b.** |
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

## 5. Part 1b: overlay, panel and paste

- **Marks** on every field, from diagnostics and refusals.
- **The gutter:** the red error badge on any row with an error, and the amber bulb on the edited row when it has a switch or a fix, in a fixed slot.
- **Menus:**
  - the lightbulb menu: reading, switch, fix and explain, with titles as math;
  - Ctrl+. (Cmd+. on macOS), Alt+Enter, a gutter click or a click on an underlined symbol opens it;
  - switches and fixes show their reach and offer Undo;
  - the meaning menu has its three scopes.
- **Completion,** as W0A-5 specified.
- **The side panel:**
  - Names: Solve for, Parameters, Constants, and Readings as dashed chips;
  - Problems: counts, a line per diagnostic, its fixes, the "hidden" filter, and Ctrl+Shift+M to reach it.
  It sits beside the rows from 1000 px wide and under them below that.
- **Settings → Equation:** a switch per warning and hint rule. The rule list comes from a new `ri_rules()` export, matched exactly by a test.
- **Paste:**
  - siunitx (`\qty`, `\num`, `\unit`, `\si`, `\SI`) is converted to unit and uncertainty tokens;
  - multi-line LaTeX splits into rows;
  - one banner lists every default or inferred reading and every diagnostic in what was pasted, each with its switch or fix. Nothing is applied for the user.

## 6. Part 1c: the look

- **Instrument on tokens,** per [the page's look](equation-page-look.md):
  - pale LCD fields, one colour per kind of name, recessed keys;
  - Solve as the one bright control, a recessed Real/Complex switch;
  - the phone layout, high contrast.
- **`new-equation.css`** reaches zero raw colours.
- **Focus:** `--focus-ring` becomes #6ea8ff app-wide.
- **Review:**
  - new Equation scenes, captured in Chromium and WebKitGTK, on a private review page;
  - other pages stay at ΔE 0 except where a focus ring shows;
  - the user tunes the role colours before it merges.

## 7. Evidence (each part)

- **Static checks:** `tsc -b`, lint, the colour ratchet, file sizes and the CI registries.
- **Rust:** the binder's Rust tests and the WebAssembly checks for any Rust change.
- **Tests:** unit tests (without Integration's slow lanes and Notebook) and UI tests.
- **Playwright on the real app,** keyboard-only included, as the roadmap row requires.
- **The build** from a clean generated directory, with the bundle report.
- **A WebKitGTK smoke test** of the built app: bind a row and solve.
- **Mutation checks** for the riskiest code of each part.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
