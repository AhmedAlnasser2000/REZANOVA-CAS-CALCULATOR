# Editor pain log

Started 2026-12-05 under the MathLive freeze (AGENTS.md; user decision). Each time the editor gets in the way, add one line, until the native editor replaces MathLive. The log becomes part of the native editor's acceptance cases in E0 (Equation Phase 2 roadmap, row E), which comes after W5 and SLOWRUNS1 (user, 2026-12-10).

**Record the cause honestly.** Some pains come from MathLive, others from our own code around it. Only the first kind is a reason for the new editor; the second kind must be fixed where it lives, or it follows us into the new editor.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Log

| Date | Pain | Cause | Where | What the native editor must do |
|---|---|---|---|---|
| 2026-12-05 | The first keys after a click or Shift+Enter landed in the row above | **MathLive:** focus moves into its keyboard sink only after a `setTimeout` (about 70 ms) | worked around in `src/lib/mathlive-ext/adapter.ts` (`focusKeyboardSinkNow`), used by `MathEditor` | Take the keyboard synchronously on press; no timer |
| 2026-12-05 | Marks and tooltips need each symbol's box; boxes come from MathLive's rendered page after every edit, caret move, resize and font load, and a private cache must be cleared first | **MathLive:** no layout model we can read; positions only through `getElementInfo` | `adapter.ts` (`forgetCachedBounds`), the overlay prototype, the page's symbol tooltip | Own the layout: every box known in Rust, no read-back |
| 2026-12-05 | Two trees: the binder's lossless tree and MathLive's atoms, joined only by offsets in the LaTeX text; `MathEditor` reported a normalised copy, so the page stores the raw text | **MathLive:** its own document model | `rawValue` on the Equation page | One tree: the editor edits `rezanova-input`'s tree |
| 2026-12-05 | Meanings inside tokens and names snapped to one token need keys caught before MathLive sees them, and the field rewritten after shortcuts | **MathLive:** no hook for atom kinds | `src/lib/mathlive-ext/meanings.ts`, `snap.ts` | Atom kinds native to the tree |
| 2026-12-05 | The keyboard and menu icons sit over a narrow constant-name field | **MathLive:** its toggles belong to every field | the constant row's name field (live testing); hidden in PAGE-FIX with MathLive's documented `::part` selectors | A symbol-only field profile with no toolbar |
| 2026-12-05 | No room inside a formula for an inline hint ("k: Boltzmann") or a unit chip | **MathLive:** layout is closed | — | Inline hints and chips as boxes in the layout |
| 2026-12-05 | Colour inside the maths only through `applyStyle`, which writes styles into the content | **MathLive** | — | Colour from the binder's roles, never stored in the content |
| 2026-09-29 | A placeholder is parsed as LaTeX, so plain words lose their spaces | **MathLive** | AGENTS.md (placeholder rule) | Placeholders as text |
| 2026-12-05 | Rows jump on every edit | **Ours:** a 120 ms debounce, and an invisible "Reading…" line that still takes space in every row | `useBoundProblem.ts`, `NewEquationPage.tsx`, `new-equation.css` | **Fixed in PAGE-FIX** (no indicator, notes kept); the editor's incremental binding removes the debounce |
| 2026-12-18 | On a phone, tapping a field opened MathLive's on-screen keyboard over most of the screen | **MathLive:** policy `auto` shows its keyboard on focus | OFFLINE1: policy `manual` on phones (`src/lib/device/phone.ts`, `MathEditor`) | The editor's own keys open only when asked |
| 2026-12-18 | The phone keyboard cannot be used to type maths | **MathLive:** its typing element hard-codes `inputmode=none` (`mathlive.mjs` line 39432) | — (OFFLINE1 decision 9: MathLive's keyboard on demand) | Typing from the phone's own keyboard where it helps (digits, names) |
| 2026-12-18 | MathLive's on-screen keyboard layout is too limited (user, on a phone) | **MathLive:** its layouts | — | A phone layout of our own: E0 acceptance |
| 2026-12-19 | On a phone MathLive's keyboard used half the width with 35 px keys, and an equation needed several page switches (the first page had no `x` and no `=`) | **MathLive:** its key width is a tenth of the keyboard's width whatever the row's length; our pages were built for a desktop | OFFLINE1 decisions 21–25: our own `123`, `f(x)` and `abc` pages through the documented `layouts` setting, and the public `--keycap-*` variables (`src/lib/virtual-keyboard/phone-layout.ts`, `src/styles/app/phone.css`) | A phone keyboard of our own, with its pages chosen by what the field reads |
| 2026-12-19 | The on-screen keyboard's Enter did nothing | **Ours, through MathLive:** `MathEditor` submits on the Enter key's `keydown`; MathLive's on-screen Enter raises a `beforeinput` of type `insertLineBreak` | OFFLINE1: handled on phones in `MathEditor` (the desktop is unchanged) | One submit path for every Enter |
| 2026-12-19 | A layer with a `container` class made the whole keyboard's background transparent | **MathLive:** `backdrop-is-transparent` for any layer with a container or backdrop | OFFLINE1: layers are found by id in CSS | — |
| 2026-12-19 | Keys for names a workspace cannot read would only produce an error (± and ∈ in Equation, gcd in Graphing) | **Ours:** the keyboard is not told what a workspace reads | OFFLINE1: a tested list per workspace (`PhoneExtra`) | Keys offered from the grammar the field's reader accepts |
| 2026-12-18 | The keyboard and menu icons took 120 of a 157 px field on a phone, and a long input could not be scrolled | **MathLive:** 60 px toggles under `pointer: coarse`; the content part `overflow: hidden`, the container `touch-action: none` | OFFLINE1: documented `::part`s on phones (`src/styles/app/phone.css`) | A field that scrolls and pans under a finger, with no fixed toolbar |
| 2026-12-05 | A subscripted name (Iₛ) prints upright in answers and italic in input | **Ours:** the answer printer's name rule | `src/lib/display/printer/` | One renderer for fields and answers |
| 2026-12-05 | The constant picker shows `\pi` and `\hbar` as raw text | **Ours** | `src/app/new-equation/MeaningSlot.tsx` | **Fixed in PAGE-FIX** (`MathStatic`) |
| 2026-12-05 | An error on a constant's name puts the red border on its meaning box | **Ours:** the row's error flag is passed to the meaning slot | `src/app/new-equation/EquationRow.tsx` | **Fixed in PAGE-FIX** (by field); by range in the native editor |
| 2026-12-06 | Warnings and hints show only in the Problems panel, not on the symbols they name | **MathLive:** marks need positions read back from its rendered page (the overlay's adapter), frozen | W0B-1 1b (user decision: panel only) | Marks drawn from the binder's ranges in the editor's own layout |
| 2026-12-06 | "Row n" in the Problems panel can only put the caret at the end of the field, not at the problem's range; fixes and reading switches are listed, not applied | **MathLive:** setting a range needs its offset mapping and undo stack, frozen | W0B-1 1b | Caret and selection set from the tree's range; fixes as tree edits in the editor's undo |
| 2026-12-06 | At phone width the keyboard and menu icons take about a third of a declaration row's field, so `I_s, T > 0` is cut off | **MathLive:** its toggles belong to every field, and hiding them for all rows would remove the keyboard on phones | W0B-1 1c (the key drops its arrow to give the field room) | Toolbar actions outside the field, shown on focus |
| 2026-12-06 | The space a user types is stored as `\quad`, so the binder saw a formatting command the user never wrote | **Ours, through MathLive:** `MathEditor` inserts `\quad` for Space to keep a visible gap | W0B-1 1c: the binder stops reporting spacing | A space that is layout, not content |
| 2026-12-19 | On an iPhone, touching a field never gave it the browser's focus, so its keyboard icon never answered | **MathLive:** it focuses a touched field from a 60 ms timer, and iOS ignores a focus that is not made inside a touch event | PHONE-KEYBOARD-FIX: the tap itself focuses the field (`src/lib/virtual-keyboard/phone-keyboard-open.ts`) | Take the focus inside the touch event; no timer |
| 2026-12-19 | The first tap on a field's keyboard icon did nothing | **MathLive:** on a touch screen an unfocused field ignores touches on everything inside it (`pointer-events: none`) | PHONE-KEYBOARD-FIX: a tap on the field, icon included, opens the keyboard | Controls that answer the first touch |
| 2026-12-19 | The on-screen keyboard could stay open with keys that typed nowhere | **MathLive:** its keys reach only the field it counts as focused, and with policy `manual` the keyboard stays when that field loses focus | PHONE-KEYBOARD-FIX: the field touched last gets the focus back | Keys bound to a field by the editor, not by browser focus |
| 2026-12-19 | A field low on the screen was hidden behind the opened keyboard | **MathLive:** it scrolls only the whole document, and only when its own icon opens the keyboard; **ours:** some page areas scroll on their own | PHONE-KEYBOARD-FIX: the field's own scroll area is scrolled, with room below while the keyboard is open | The editor knows its keys' height and keeps the caret in view |
| 2026-12-19 | The keyboard was rebuilt on every focus | **Ours, through MathLive:** assigning `layouts` always rebuilds, and `MathEditor` assigned them on each focus | PHONE-KEYBOARD-FIX: assigned only when they change | Pages chosen per field without a rebuild |
| 2026-12-19 | Graphing's and Notebook's fields could not open the keyboard on a phone at all | **Ours:** their keyboard icons are hidden, and the keyboard opened only from the icon | PHONE-KEYBOARD-FIX: touching the field opens it | One way to open the keys for every field |

