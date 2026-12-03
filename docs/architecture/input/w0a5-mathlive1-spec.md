# W0A-5 MATHLIVE1 — Our MathLive Extension Package

Date: 2026-12-03. **Part 5a built; part 5b planned.**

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
| `prototypes/mathlive/` | the prototype pages (own Vite config, never in the app's build) and their Playwright checks |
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

## 4. Part 5b (outline)

The overlay prototype on `prototypes/mathlive/`, as planned with the user:
- **marks:** underlines under the exact symbol (an error is red and wavy, with the red badge; a warning is amber; a hint is dotted; a symbol with two meanings gets its own shape);
- **the gutter:** a fixed-width slot for the amber bulb and the error badge;
- **menus:** the lightbulb menu (reading, switch, fix, explain; Ctrl+., Alt+Enter, a click), the meaning menu with its three scopes, and completion;
- **the page:** the side panel with the Names chips and Problems, with real readings from the WebAssembly module;
- **the link:** a private claude.ai page built from it.

Its core is mapping the binder's UTF-16 ranges to screen boxes through `getValue` and `getElementInfo`.
