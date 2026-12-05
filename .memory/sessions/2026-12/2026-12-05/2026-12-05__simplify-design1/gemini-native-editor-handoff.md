# REZANOVA Native Math Editor — Architecture & MathLive Quarantine Handoff

**Date:** 2026-12-05

**Status:** Binding pre-design handoff. **Execution starts immediately after Wave 0 (`W0`) completes** as the first major gate of Phase 2.

**Applies to:** `rezanova-input`, the new `rezanova-editor-core` Rust crate, the deterministic TeX-box renderer, the shared `MathEditor` UI adapter, and all workspaces (`Equation`, `Graphing`, `Integration`, `Notebook`).

---

## 1. What to Do With MathLive Right Now (Zero-Waste Quarantine for W0)

Do **not** fork MathLive, and do **not** spend another hour fighting its internals during Wave 0. Treat MathLive as a temporary, quarantined placeholder:

1. **Hard-freeze MathLive today:** Zero new overlay features, zero private-cache/focus-timer hacks, and zero Shadow DOM styling workarounds. Only fix outright crashes or regressions that block `W0` solver testing.
2. **Enforce a strict `MathEditor` adapter boundary:** Every workspace (`Equation`, `Graphing`, `Integration`) must talk to MathLive *only* through one thin React wrapper (`MathEditor`) that accepts clean domain props (`value`, `diagnostics`, `semanticTokens`, `mode`, `readOnly`, `onChange`, `onCommit`). Never leak `MathfieldElement` refs or MathLive events into workspace pages.
3. **Keep a running `editor-pain-log.md`:** Every time MathLive annoys you during `W0` testing (120 ms re-parse flicker, narrow `constant` slot icon collisions, cursor traps in subscripts/fractions, awkward juxtaposition snapping, upright vs. italic mismatches), append one concrete bullet. When `W0` closes, this log becomes the exact acceptance test suite for Gate `E0`.
4. **Delete MathLive completely at Gate `E3`:** Once all workspaces cut over to the native editor, remove `mathlive` from `package.json` permanently.

---

## 2. The Extreme Architecture: How to Make Our Editor Advanced, Powerful, Versatile, Efficient, and Fast

To beat every existing web math editor (and avoid the traps that make custom editors brittle), build a **strictly layered, Rust-first, AST-native Math IDE** rather than a DOM `contenteditable` widget:

```text
+-------------------------------------------------------------------------+
| Layer 4: Workspace Shell & Theme Contract (React + CSS Tokens)          |
|  - Thin <RezanovaMathEditor /> wrapper                                  |
|  - Consumes semantic CSS tokens (Ink, Paper, Instrument, Phase-2 Aero)  |
|  - Native inline chips, hover cards, lightbulb quick-fixes              |
+-------------------------------------------------------------------------+
| Layer 3: Cross-Engine Input & Accessibility Bridge (TypeScript)         |
|  - Hidden <textarea> (works identically on WebKitGTK, Chromium, FF)     |
|  - Native OS keyboard, dead keys, international IME (Arabic/CJK),       |
|    clipboard (LaTeX / plain text / MathJSON), screen-reader ARIA/MathML |
+-------------------------------------------------------------------------+
| Layer 2: Deterministic TeX-Box Renderer (Rust Layout -> Thin DOM/SVG)   |
|  - OpenType MATH table metrics (STIX Two Math / Latin Modern Math)      |
|  - Exact TeX math-box geometry (fractions, radicals, scripts, matrices) |
|  - Emits flat, keyed HTML/SVG spans with data-node-id hit-testing       |
|  - Shared 1:1 between live INPUT fields and READ-ONLY verified ANSWERS  |
+-------------------------------------------------------------------------+
| Layer 1: Headless Rust Editor Core (rezanova-editor-core)               |
|  - Single source of truth: directly wraps rezanova-input lossless tree  |
|  - Structural cursor path, range selection, multi-row navigation        |
|  - Coalesced undo/redo transactions, smart Backspace/wrap commands      |
|  - Incremental row-level re-binding (0 ms debounce, zero flicker)       |
+-------------------------------------------------------------------------+
```

---

## 3. Five Pillars of Excellence

### 3.1 Advanced — True "Math IDE / Language Server" Semantics
Because `rezanova-editor-core` edits `rezanova-input`'s lossless syntax tree directly, there is **only one tree** (zero character-offset synchronization bugs):
* **Native inline semantic rendering:** Color symbols by binder role (`constant`, `param`, `var`, `let`, `function`), render faint inline inlay hints (`k: Boltzmann`), inline unit chips, and diagnostic squiggles directly inside the layout boxes.
* **Structural refactoring commands:**
  * Rename a symbol across all rows in one atomic transaction.
  * Select any subexpression and wrap it in parentheses, a fraction (`/`), a radical, or an exponent (`^`) without breaking syntax.
  * Smart `Backspace` unwrapping: deleting a fraction bar or radical unwraps its numerator/radicand cleanly instead of nuking the whole subtree.
* **Zero-flicker live diagnostics:** Each keystroke mutates the Rust tree directly and re-binds only the dirty row—eliminating the 120 ms debounce wait and visual jumping.

### 3.2 Powerful — Precision Structural Editing & Power-User Workflows
* **Exact structural cursor & range selection:** Cursor positions are typed paths into the syntax tree (e.g., `Row(2) -> Fraction.Numerator -> Offset(3)`), with deterministic left/right/up/down geometry across fractions, scripts, radicals, integrals, sums, and matrices.
* **Smart typing shortcuts & LaTeX command palette:**
  * Instant auto-conversion for `sqrt`, `/`, `^`, `_`, `<=`, `>=`, `!=`, `->`, Greek names (`\alpha`, `\omega`, `\pi`), and slash-row commands (`/param`, `/let`, `/constant`).
  * Optional `\command` inline autocomplete popover with fuzzy search and instant preview.
* **Rich multi-format clipboard:** Copying a selection writes **all three** formats simultaneously: clean LaTeX (`text/plain`), REZANOVA MathJSON (`application/x-rezanova-math`), and readable Unicode math—so pasting back into REZANOVA preserves exact structure and pasting into LaTeX/Word/Markdown just works.

### 3.3 Versatile — One Engine for Every Surface in REZANOVA
Design `rezanova-editor-core` with explicit **field profiles** so one codebase powers the entire workbench:
* **Full Equation / Expression mode:** Multi-row math, fractions, radicals, scripts, sums/integrals, matrices.
* **Symbol-only slot mode:** Used for narrow `constant` name boxes (`q`, `k`, `I_s`)—strictly single identifier + optional subscript/prime, zero overlapping toolbar icons.
* **Constraint / `where` mode:** Optimized for inequalities and boolean combinations (`a + b > 0`, `x != 2`).
* **Read-only Answer Renderer mode:** Renders verified solver answers using the **exact same TeX-box layout engine and font metrics** as input fields. Visual mismatches (like upright `I_s` in answers vs. italic `I_s` in input) disappear permanently, and users can select/copy any subexpression from an answer directly.
* **Theme & Aero ready:** Every box, caret, selection highlight, and inline chip consumes the CSS Theme Token Contract—sitting cleanly inside Phase 2 Aero's recessed porcelain optical wells with zero Shadow DOM friction.

### 3.4 Efficient — Zero Wasted Work, Zero Memory Bloat
* **Incremental dirty-subtree layout:** Typing inside a fraction numerator re-measures only that fraction and its ancestors, never the entire document.
* **Demand-driven idle state:** 0% CPU and 0 DOM mutations when idle (no background polling timers).
* **Compact flat patch protocol (Wasm $\to$ JS):** Rather than serializing huge JSON trees across the Wasm boundary on every keystroke, `rezanova-editor-core` computes exact layout boxes in Rust and emits a minimal diff/patch stream (or compact typed array) to update only changed DOM nodes.
* **Strict Rule 5 workspace isolation:** `rezanova-editor-core` depends *only* on `rezanova-input` (and font metrics). It never depends on `rezanova-equation`, `rezanova-graph-core`, or solver crates.

### 3.5 Fast — Sub-2 ms Keystroke-to-Paint
* **Target latency budget:** $< 2\text{ ms}$ total from `keydown` to painted frame on integrated GPUs and Linux WebKitGTK (Tauri):
  * Rust structural edit + incremental `rezanova-input` re-bind: $< 0.3\text{ ms}$.
  * Rust TeX-box layout pass (using pre-parsed static OpenType `MATH` tables): $< 0.5\text{ ms}$.
  * Minimal DOM span patch + compositor-only caret blink: $< 1.0\text{ ms}$.
* **No layout thrashing:** Because Rust owns the font metrics (glyph advance widths, ascents, descents, italic corrections, radical rule thickness, fraction shift constants from the OpenType `MATH` table), the renderer **never** calls `getBoundingClientRect()` in a write/read loop during typing. Hit-testing on pointer click uses exact Rust box coordinates.

---

## 4. Hard Engineering Guardrails (What to Explicitly Forbid)

1. **Do NOT use `EditContext` as the primary input API:** Even in late 2026, `EditContext` is Chromium-only and unsupported in WebKit/Firefox—which would break Linux Tauri (`WebKitGTK`). Use a battle-tested **hidden `<textarea>`** bridge for universal OS keyboard, dead-key, international IME, and clipboard support.
2. **Do NOT use native browser MathML for the editor layout:** Caret placement, stretchy delimiters, and click hit-testing still diverge between WebKitGTK, Chromium, and Firefox. Use deterministic TeX-box HTML/CSS/SVG layout for editing, and expose MathML/ARIA strictly as a hidden accessibility tree for screen readers.
3. **Do NOT build a Canvas-only text renderer:** Pure Canvas sacrifices native browser text crispness, HiDPI subpixel antialiasing, accessibility, and effortless CSS Token / Aero integration.
4. **Do NOT let AI agents guess "typing feel" without automated tests:** Pair the Rust core with a deterministic fuzz/property test suite (500+ edit/undo/cursor invariants) AND a Playwright end-to-end keyboard/mouse/IME test suite running against both Chromium and WebKit.

---

## 5. Post-W0 Milestone Ladder (Gates E0 – E3)

| Gate | Scope | Exit Bar / Verification |
| :--- | :--- | :--- |
| **E0 — Spec & Metrics** | Freeze tree-edit algebra, cursor/selection model, keybindings, OpenType `MATH` font metric loader, and import all items from `editor-pain-log.md`. | Reviewed spec before any editor code is written. |
| **E1 — Headless Rust Core (`rezanova-editor-core`)** | Zero-DOM Rust crate: structural tree edits, cursor paths, range selection, smart `Backspace`, auto-fraction/script wrapping, coalesced undo/redo, lossless `rezanova-input` sync. | 100% deterministic Rust unit + fuzz test suite (all edit-then-undo roundtrips exact; zero panics on random keystreams). |
| **E2 — TeX-Box Renderer + Equation Cutover** | Rust TeX-box layout engine, thin DOM/SVG patcher, hidden `<textarea>` input bridge, native binder overlays (hints, squiggles, bulbs), read-only answer renderer, and Equation workspace cutover. | $< 2\text{ ms}$ keystroke budget verified on Linux WebKitGTK; Playwright keyboard/pointer/IME suite green; zero flicker; all `editor-pain-log.md` items resolved. |
| **E3 — Full MathLive Retirement** | On-screen math keypad, touch/stylus polish, multi-format clipboard polish, Graphing & Integration cutover. | `mathlive` deleted from `package.json`; all workspaces run 100% on REZANOVA's native editor. |