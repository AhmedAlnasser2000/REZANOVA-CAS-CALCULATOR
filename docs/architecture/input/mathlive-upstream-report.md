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

- **Keys typed within about 100 ms of a click are lost.** The focus reaches MathLive's keyboard sink about 100 ms after the click, although `hasFocus()` already reports `true`. People rarely type that fast after a click; the checks wait for the sink's focus.
- **A `\htmlData` group has two caret positions inside it.** A letter typed at the inner position after its glyph goes into the group, and Backspace there leaves an empty `\htmlData{…}{}`. That is consistent for a group. Our package keeps the caret outside meaning tokens instead (`src/lib/mathlive-ext/meanings.ts`).
- **Backspace right after an inline shortcut** removes the inserted symbol's content (α from `alpha` goes whole; `\mathit{mass}` becomes `\mathit{mas}`). It does not give the typed letters back. That is consistent for MathLive's own shortcuts and ours.
