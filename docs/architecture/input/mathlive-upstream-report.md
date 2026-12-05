# MathLive upstream report (W0A-5 MATHLIVE1)

Date: 2026-12-03. MathLive 0.111.4 (pinned exactly since MATHLIVE-UPGRADE1), Chromium.

**Status: one issue drafted for the user to file on [arnog/mathlive](https://github.com/arnog/mathlive/issues) (§2); nothing has been filed.** The agent cannot file issues outside this repository.

## 1. The phantom fence: fixed in 0.111.4, nothing to file

The reconstruction roadmap's MathLive ledger recorded a phantom open fence after a programmatic `setValue`.

**Reproduction** (`prototypes/mathlive/tests/editor.spec.ts`, "the phantom fence stays fixed for every fence spelling"):
1. Create a bare `<math-field>`.
2. `setValue('x=\left(')`: an open fence with nothing after it.
3. `setValue('')`, then `setValue('y=2')`.

| Fence | 0.108.3 after `setValue('')` | 0.108.3 after `setValue('y=2')` | 0.111.4 |
| --- | --- | --- | --- |
| `(` `[` `\{` `\|` `\langle` `\lfloor` `\lceil` `\lbrace` `\vert` `\lVert` | `\left(\right.` (that fence) | `y=2\left(\right.` | `''`, then `y=2` |

- **0.108.3** keeps the phantom for every fence spelling tried, on a bare field and in the Equation row.
- **0.111.4** keeps none. The fix is probably 0.110.0's `setValue()` fix for incomplete LaTeX (#2964), although no changelog entry names this bug.
- **What stays:** the regression test above, one fresh field per fence. No workaround is kept.

## 2. To file: SSML tags in the textbox's accessible name

**Draft issue:**

> **Title:** The textbox's `aria-label` contains SSML tags (`<mark/>`, `<break/>`) when `textToSpeechMarkup` is `''`
>
> **Version:** 0.111.4 (0.108.3 left the label empty). Chromium.
>
> **Steps:**
> ```html
> <math-field id="f">x+1=2</math-field>
> ```
> Focus the field, then read `f.shadowRoot.querySelector('[role=textbox]').getAttribute('aria-label')`. `MathfieldElement.textToSpeechMarkup` is `''` (the default).
>
> **Expected:** plain text, such as `math input field: x plus 1 equals 2`.
>
> **Actual:**
> ```text
> math input field: <mark name="xv1x2g"/><mark name="zu1wx0"/> 'X'<mark name="zu5le"/><break time="150ms"/> plus <break time="150ms"/><mark name="zu1sw"/>1<mark name="zu152c"/> equals <mark name="zu75c"/>2
> ```
>
> **Where:** the "line" announcement sets the label to `${hostAccessibleName(host)}: ${speakableText(model.root)}`, and the speakable text keeps its speech markup.

**Why it matters here:** a screen reader reads the label, tags included. Screen-reader support in the app is still a place to be decided (page features plan §9), so this blocks nothing now.

## 3. Seen, not filed

- **Keys typed within about 100 ms of a click are lost.** Moved to §4 (W0B-1 WIRING1, 2026-12-05): it also sends keys into the field before, so it is drafted for filing.
- **A `\htmlData` group has two caret positions inside it.** A letter typed at the inner position after its glyph goes into the group, and Backspace there leaves an empty `\htmlData{…}{}`. That is consistent for a group. Our package keeps the caret outside meaning tokens instead (`src/lib/mathlive-ext/meanings.ts`).
- **Backspace right after an inline shortcut** removes the inserted symbol's content (α from `alpha` goes whole; `\mathit{mass}` becomes `\mathit{mas}`). It does not give the typed letters back. That is consistent for MathLive's own shortcuts and ours.

## 4. To file: the focus reaches the keyboard sink only after a timer

Found on the Equation page (W0B-1 WIRING1, 2026-12-05). The app works around it (`takeFocusAtOnce` in `src/lib/mathlive-ext/adapter.ts`).

> **Title:** Keystrokes right after a click or `focus()` are lost or go to the previously focused element
>
> **Version:** 0.111.4. Chromium and WebKitGTK 2.52.
>
> **Steps:**
> ```html
> <math-field id="a"></math-field>
> <math-field id="b"></math-field>
> ```
> 1. Click `a` and type `x+y=4` straight away.
> 2. With `a` focused, run `b.focus()` and type at once.
>
> **Expected:** every key goes into the field that was clicked or focused.
>
> **Actual:**
> - In 1, the first keys are lost: they reach `document.body`.
> - In 2, the first keys go into `a`.
>
> The DOM focus reaches `b`'s keyboard sink about 65–70 ms later, although `b.hasFocus()` already reports `true`.
>
> **Where:**
> - `onPointerDown` prevents the default and calls `onFocus()`.
> - `onFocus()` renders, then moves the DOM focus into the keyboard sink only inside a `setTimeout`.
> - `focus()` takes the same path.
>
> **Suggestion:** focus the keyboard sink synchronously in `onFocus()`, before rendering, and keep the timer only for its checks.

**Why it matters here:** one key can silently change a row the user has already finished. This happened after Shift+Enter, which adds a row below and moves into it.

