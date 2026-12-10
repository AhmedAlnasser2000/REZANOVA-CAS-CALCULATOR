# `rezanova-native-editor-handoff.md` — `E0` Master Architecture & Behavior Specification (Hardened Revision)

**Target Component:** `rezanova-math-editor` (Standalone MIT Open-Source 2D Structured Math & Document Editor)  
**Primary Host:** REZANOVA CAS (`rezanova-input`, `rezanova-equation`, `rezanova-integration`, Notebook)  
**Architecture:** Backend-Agnostic `$100\%$` Pure Rust Core + Thin Imperative JS/TS DOM/SVG Shell (v1)  
**License & Philosophy:** MIT, local-first, offline-capable, zero telemetry, zero AI/NLP runtime dependencies  
**Legacy Policy:** Hard feature freeze on MathLive in Wave 0 (`W0`); full replacement at `E2` (Equation) and `E3` (Notebook)

---

## 1. Mission & Non-Negotiable Global Invariants

`rezanova-math-editor` replaces MathLive across REZANOVA to eliminate LaTeX string-bridge parsing desync, fragile deep-nesting geometry, and rigid input ergonomics. It owns a single canonical, lossless, schema-versioned structured tree (`DocTree`) directly in Rust and lowers cleanly into `rezanova-input`.

### Hard Invariants (Never Violate)
1. **Single Source of Truth:** `DocTree` is canonical. Switching view modes (`Standard` vs. `Advanced`), semantic coloring policies, matrix guide toggles, or writing directions (`Ltr` vs. `Rtl`) is a pure read-only projection and **must never mutate `DocTree`**.
2. **100% Deterministic (Zero AI / Zero NLP):** Autocomplete, formatting, paste ingestion, and lowering are strictly deterministic, offline, and sub-millisecond. No speculative inline ghost text or language-model heuristics.
3. **Division Permanence:** `/` is permanently reserved for division/fraction creation in `Math` mode (and literal `/` in Notebook `Prose` mode). Command prefixes belong exclusively to `\`. Legacy `/param` declaration triggers are retired at `E2` cutover in favor of `\param`, keyword + space (`param `), and Standard Mode's `+ Declaration` button.
4. **Western Arabic Digits Exclusively:** All mathematical and technical numeric glyphs render strictly as Western Arabic digits (`0`–`9`), always running LTR even inside RTL layouts.
5. **Backend Agnosticism:** Core Rust crates contain zero DOM, WebView, React, or browser imports, communicating solely through abstract `TextMeasurer` and `RenderBackend` traits. This guarantees clean headless SVG/PDF archival export and a zero-rewrite path to a future pure-Rust GPU frontend (`harfrust` + `parley` + `vello`).
6. **Legacy Perpetuality (`DocumentSchemaVersion`):** Every persisted `DocTree` payload carries an explicit monotonic `schema_version: u32` and strict forward-compatible metadata envelopes so v1 notebooks survive Phase 3+ mathematical expansions cleanly.

---

## 2. The 5 Structural Firewalls (Anti-Rewrite Modularity)

Every experimental UX aid and layout heuristic is isolated behind Cargo crate boundaries so future versions can enhance, swap, or delete any feature without cascading rewrites—and so automated coding agents cannot leak state across layers.

### Firewall 1 — The 4-Plane State Model (Strict One-Way Data Flow)

| Plane | Owning Crate | Responsibility & Contents | Hard Prohibitions |
| :--- | :--- | :--- | :--- |
| **1. `DocTree`** | `rezanova-editor-model` | Persisted logical CST (`Fraction`, `Radical`, `Power`, `Subscript`, `BigOp`, `Integral`, `Limit`, `Fence`, `Grid`, `UnitExpr`, `Uncertainty`, `DeclRow`, `ProseRun`, `VisualSpacer`, `CommentTrivia`) + schema-versioned `PresentationMeta` (e.g., per-matrix helper guide flags) | Zero caret state, zero hover state, zero ghost-shrink buffers, zero screen coordinates, zero Standard/Advanced flags |
| **2. `ViewConfig`** | `rezanova-editor-layout` / `core` | `EditorMode` (`Standard \| Advanced`), `EditorProfile` (`Solver \| Notebook`), `WritingDirection` (`Ltr \| Rtl`), `ColoringMode` (`FullSemantic \| KeywordsOnly \| Monochrome`), `Arc<MathFontMetrics>`, policy handles | Changing any field re-runs projection only; must never mutate `DocTree` |
| **3. `SessionState`** | `rezanova-editor-core` | Logical `Cursor` & normalized `Selection`, `InputMode` (`Prose \| Math`), Linux IME `ComposingSpan`, `PendingGridTrim` (ghost-shrink state), `PendingDeleteNode`, `HoveredSeam`, active autocomplete menu state, active confirmation bar | Never persisted to disk and never exposed to `rezanova-input` |
| **4. `SemanticOverlay`** | `SemanticHost` trait | Diagnostics, symbol role table (`var`, `param`, `constant`), type-driven soft targets (`$2 \times 4$` expected `$2 \times 3$`), 3-bucket `CodeAction`s, deterministic sheet-symbol completions | Strictly optional; editor compiles and runs standalone with no CAS attached |

### Firewall 2 — The 3-Stage Rendering Pipeline

1. **Stage A — Core Box Layout (`rezanova-editor-layout`):**
   * Computes immutable `LayoutBox` geometry along logical axes (`inline_start`, `inline_end`, `block_start`, `block_end`), projecting to physical `(x, y)` only at final emission.
   * All layout heuristics are encapsulated behind 4 swappable policy traits:
     * `ScalePolicy`: `$70\%$` size floor + logical staircase step-indent for stacked scripts and nested bounds.
     * `RadicalPolicy`: OpenType `MATH` cramped radicand metrics, depth `$\ge 3$` roof gap tapering, discrete-glyph to constant-stroke SVG stem threshold (`$1.8\times$` base height).
     * `OperatorPolicy`: Fixed Display size at Global Ground `0`, side-tucked compact limits when nested, dynamic wide-bound horizontal clearance cushions.
     * `LineBreakPolicy`: Shared-baseline mixed inline-flow line breaking (`ProseRun` + `MathInlineRun`) for Notebook paragraphs and wrapped solver output.
2. **Stage B — Read-Only Overlay Plugins (`rezanova-editor-overlays`):**
   * Receives `(&DocTree, &LayoutTree, &SessionState, &SemanticOverlay)` as immutable references and emits purely visual `OverlayOp`s.
   * **Zero-Shift Invariant:** Overlay plugins are mechanically forbidden from altering any Stage A `LayoutBox` width, ascent, or descent.
   * Modular v1 overlay plugins:
     * `FocusLineageOverlay`: Active slot span + ground-isolated two-color script birth lineage + active fraction bar stroke.
     * `RadicalRoofOverlay`: Active hook/bar accent, closing `$\urcorner$` end-hook, and `$\sqrt{\phantom{x}}\; k / N$` depth badge.
     * `OperatorScopeOverlay`: Summation/product/limit closing vertical hairline, and integral paired twin focus (`$\int \leftrightarrow d[\text{var}]$`).
     * `MatrixGuidesOverlay`: Faint `Row lines` / `Col lines` hairlines, active-cell tint, and ghost-shrink faded preview.
     * `DiagnosticSquiggleOverlay`: Sub-descender wavy diagnostic underlines routed strictly below subscript/fraction baselines so they never slash through ink.
     * `RefactorHoverOverlay`: Live AST node scope outline when hovering 3-bucket refactoring actions.
3. **Stage C — Dumb Keyed DOM/SVG Patcher & Portal Layer (`@rezanova/math-editor`):**
   * Write-only imperative patch loop reading a packed binary op-stream directly from Wasm linear memory.
   * Emits DOM `<span>` nodes for lexical tokens and **one shared keyed `<svg>` layer per row** for all fraction bars, stretchy delimiters, radical paths, semantic partition bars, and Stage B overlays.
   * **Top-Level Portal Mandate (Critical for Phase 2 Aero & WebKitGTK):** All floating overlays (Autocomplete popover, Ghost-Shrink confirmation bar, Matrix floating micro-bar, Comment formatting mini-toolbar) **must mount in a top-level DOM portal outside `contain: layout style paint` row containers**, anchored via Rust-provided viewport coordinates. Mounting popovers inside contained math rows clips overflow and breaks compositor blur in WebKitGTK.

### Firewall 3 — Single Mutation Gate & Single Trivia Boundary
* **Single `Command -> EditBatch` Gate:** Keyboard shortcuts, outer matrix rail clicks, Standard Mode `+ Declaration` controls, 3-bucket refactorings, Math Keypad buttons, and external paste all dispatch into one `EditorCommand` enum returning an atomic, reversible `EditBatch` on the undo stack.
* **Single `LowerToInput` Adapter:** `VisualSpacer` and `"..."` `CommentTrivia` are stripped as **token-separating trivia** in exactly one adapter function at the `rezanova-editor-core -> rezanova-input` boundary. No parser, binder, solver, or refactoring provider ever inspects comment or spacer nodes.

### Firewall 4 — Cargo Workspace Enforcement & Feature Flags
```text
crates/
├── rezanova-editor-model/      # DocTree (SlotMap), Cursor, LCA Selection, EditBatch, Command (ZERO layout/DOM/CAS deps)
├── rezanova-editor-layout/     # OpenType MATH (read-fonts), Stage A TeX-box engine, hit_test(), 4 Policy traits (depends: model)
├── rezanova-editor-overlays/   # Stage B read-only overlay plugins (depends: model, layout)
├── rezanova-editor-core/       # SessionState, Command router, Profiles, Trie completion, PasteImporter, SemanticHost, op emitter
└── rezanova-editor-wasm/       # Thin wasm-bindgen entrypoint exporting linear-memory op-buffer
packages/
└── rezanova-math-editor/       # Thin imperative TS/JS shell: DataView patcher, Portal host, <textarea> IME bridge, Host Measurement Cache
```
* Every non-core UX aid sits behind a runtime `EditorFeatures` configuration struct for clean A/B testing and standalone MIT adoption.

### Firewall 5 — Anti-Panic & Layer-Isolated Testing
* Enforce `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` across `model`, `layout`, and `overlays`.
* **Golden Zero-Shift Test:** Mechanically asserts that toggling every Stage B overlay produces bit-identical Stage A `LayoutBox` coordinates.
* **Property Fuzzing (`proptest` / `cargo-fuzz`):** Random edit storms, LCA selection escalations, matrix ghost-shrinks, `Prose | Math` flips, Unicode/RTL grapheme edits, hostile external pastes, and undo-all round-trips asserting valid cursor invariants and bit-exact restoration of the initial `DocTree`.

---

## 3. Selection Algebra, Structural Deletion, Hit-Testing & Clipboard Contracts

*These four mechanics separate production CAS editors from brittle demos and are mandatory in `E1`.*

### A. LCA Selection Normalization Law (Zero Broken Trees)
* Every valid `Selection` represents a contiguous range `[start_idx .. end_idx]` within **one single `SlotId`** (plus whole-row/whole-column `GridSelection` inside a `GridNode`).
* If a mouse drag or `Shift + Arrow` gesture crosses out of a slot boundary (e.g., starting inside a fraction numerator and dragging outside the fraction), the selection deterministically **escalates to the Lowest Common Ancestor (LCA) slot** to encompass the entire enclosing container node. A selection can never split a `Fraction`, `Radical`, `Integral`, or `Grid` in half.

### B. Two-Stage Structural `Backspace` / `Delete` Law
* Pressing `Backspace` immediately after a **populated** structured container (e.g., `$\frac{a+b}{c}|$` or `$\sqrt{x^2+1}|$`) never vaporizes the container on one accidental keypress.
  * For traversable containers (`Fraction`, `Radical`, `Power`, `Fence`): steps the caret cleanly into the container's trailing slot.
  * For multi-slot atomic structures (`Grid`, `BigOp`, `Integral`): first `Backspace` highlights the entire container (`PendingDeleteNode` in `SessionState`); second `Backspace` deletes it as one atomic `EditBatch`.
* Pressing `Backspace` inside an **empty** container unwraps or deletes it cleanly in one step (e.g., empty `$1 \times 1$` matrix unwraps to scalar; empty fraction unwraps numerator/deletes cleanly).

### C. Rust-Owned Hit-Testing (`hit_test(x, y) -> Cursor`)
* Never rely on browser `document.caretRangeFromPoint`, which diverges across Chromium and WebKitGTK and breaks over SVG + `<span>` geometry.
* Stage A exposes deterministic `hit_test(x, y)` directly over cached `LayoutBox` coordinates:
  * **Token mid-split:** Clicking the `inline_start` half of a glyph places the caret before it; clicking the `inline_end` half places it after it (automatically RTL-aware).
  * **Fraction bar affinity:** Clicking above the vinculum midpoint routes into the nearest slot position in the numerator; clicking below routes into the denominator.
  * **Staircase script & radical click zones:** Generous vertical capture envelopes ensure deep `$70\%$` exponents and slanted radical indices remain effortless to click.

### D. Multi-Flavor Clipboard & Iterative Paste Ingestion
* **Copy Output (Simultaneous Flavors):**
  1. `application/x-rezanova-ast+json`: Lossless schema-versioned `DocTree` slice preserving `PresentationMeta`, exact `VisualSpacer`s, and rich `"..."` comments.
  2. `text/plain`: Clean readable Math-DSL where consecutive `VisualSpacer`s collapse to a single ASCII space `' '` for clean pasting into external chats, terminals, or emails. Explicit UI command `"Copy LaTeX (preserve spacing)"` exports exact spacing losslessly.
  3. `application/mathml+xml`: Standards-compliant MathML for external scientific tools.
* **Paste Ingestion:** Native MIME pastes losslessly; external LaTeX/Unicode text routes through a single panic-free, iterative (explicit heap stack, bounded nesting depth) `ExternalPasteImporter` into valid `DocTree` nodes as one atomic `EditBatch`.

---

## 4. Technology Stack, Font Fallback & Accessibility Contracts

* **OpenType `MATH` Font Parsing (`read-fonts`):** Use **`read-fonts`** (Google Fonts `fontations` workspace, MIT/Apache-2.0, `TableProvider::math()`) to extract OpenType `MATH` constants, glyph bounding boxes, and `hmtx` directly in Rust. **Do not use `ttf-parser`** (marked unmaintained under `RUSTSEC-2026-0192`).
* **Fonts & Missing-Glyph Fallback:** Default **STIX Two Math**; RTL verification reference **XITS Math** (`aliftype/xits`). Non-default font packs load lazily. Any Unicode codepoint absent from the active OpenType `MATH` font (e.g., rare symbols, emoji inside comments, or host-shaped prose) falls back deterministically to `HostMeasurementCache` with non-zero safe fallback metrics—never panicking or returning `0` width.
* **IME & Keyboard Bridge:** Caret-anchored hidden `<textarea>` positioned via Rust's exact caret `(x, y)` coordinates. Mandatory for Linux WebKitGTK and WKWebView (which lack W3C `EditContext` support), guaranteeing reliable IBus/Fcitx5 dead keys and future Arabic IME composition.
* **Host Measurement Cache:** Synchronous `(font_key, text) -> Metrics` cache strictly for opaque host-shaped runs (Notebook prose words, `"..."` comments, UI pills, cursive Arabic operators). Standard math glyphs measure `$100\%$` inside Rust with zero DOM calls.
* **Off-Hot-Path Accessibility Projection:** Maintain a lazily updated semantic MathML / ARIA speech summary node synchronized on idle/caret-settle (never on the `$< 2\text{ ms}$` typing hot path) so screen readers announce structured math cleanly.
* **CSS Theme Token Contract:** All ink roles, focus highlights, guide hairlines, and popover surfaces map exclusively to CSS custom properties (`--math-ink`, `--math-kw`, `--math-logic`, `--math-var`, `--math-param`, `--math-const`, `--math-unit`, `--editor-focus-active`, `--editor-focus-lineage`, `--editor-grid-guide`, `--editor-partition-bar`, `--editor-ghost-tint`).

---

## 5. Phase 3 Structural AST Readiness (Preventing Future Tree Rewrites)

Reserve these first-class logical nodes in `rezanova-editor-model` from `E0` (even if Phase 3 solvers consume them later):
1. **Asymmetric / Half-Open `FenceNode`:** Independent `open_delim` and `close_delim` fields (`(`, `[`, `\{`, `|`, `\|`, `\lfloor`, `\lceil`, `None`) so CAS interval solutions like `$[0, 1)$`, `$]a, b[$`, and piecewise single-sided `$\{$` braces are native trees—never broken paired-bracket hacks.
2. **First-Class `UnitExpr` & `Uncertainty` Nodes:** Reserve explicit AST slots for attached physical units (e.g., `$\text{k}\Omega$`, `$\text{m}/\text{s}^2$`) and tolerance/uncertainty (`$x \pm \Delta x$`) so Phase 3's semantic binder never misreads them as implicit products or comments.
3. **Semantic `GridPartitionMeta`:** Store mathematical augmented/block matrix partition bars (`$[A \mid b]$`, block horizontal/vertical splits) directly on `GridNode` as semantic AST data, strictly separate from `PresentationMeta` helper `Row lines` / `Col lines`.

---

## 6. Dual-Mode Authoring, Semantic Coloring & 3-Bucket Refactoring

### Standard Mode vs. Advanced Mode (`EditorProfile::Solver`)
* **Standard Mode (Option 1):** Bottom `+ Declaration` dropdown bar, inline role pills acting as clickable dropdowns, gutter `+` row actions, and click-to-declare on unbound symbols.
* **Advanced Mode:** Lightweight inline declaration syntax (`var`, `param`, `let`, `constant`, `where`, `and`, `or`, `not`, `in`, `unit`, `use`, `function`, `sequence`, `index`, `:=`, `$\equiv$`) backed by role-based semantic coloring.
* **Semantic Coloring Policy (`ViewConfig.coloring`):** Supports `FullSemantic` (default in Advanced Mode), `KeywordsOnly`, and `Monochrome`:
  * **Keywords & Logic** (`param`, `var`, `let`, `constant`, `unit`, `use`, `where`, `and`, `or`, `not`, `in`): Bold upright high-contrast burnt-amber / deep magenta-plum on light surfaces (warm amber-orange / soft rose-pink on dark surfaces).
  * **Symbol Roles (Synced With `Names` Panel):** Deep navy ink (`var` solve-for), deep forest-teal ink (`param` given), upright warm bronze ink (`constant` such as `$e$`, `$\pi$`, `$q$`, `$k$`).
  * **Strict Neutral Ink:** Digits (`0`–`9`), math operators (`$+$`, `$-$`, `$=$`, `$\sum$`, `$\int$`, `$\sqrt{\cdot}$`), set symbols (`$\in$`, `$\mathbb{R}$`, `$\infty$`), and delimiters (`(`, `[`) remain strictly neutral primary ink so Stage B focus overlays remain dominant.
  * **Units & Comments:** Muted slate-gray ink for units; theme-safe semantic color swatches for `"..."` comment boxes.

### 3-Bucket Mixed Multi-Selection Refactoring Pipeline
All `SemanticHost` refactoring actions route into three deterministic buckets, previewed live on hover via `RefactorHoverOverlay` and applied as a single atomic `EditBatch`:
1. **Group Actions:** Operate on the entire normalized selection span as one expression (wrap in fence/radical/fraction, factor, negate).
2. **Batch Actions:** Apply uniformly across each selected item or row (convert multiple names to `param`, fill empty matrix cells with `0`).
3. **Focused-Node Actions:** Target only the caret's innermost node (delete active matrix row/column, unwrap enclosing radical/fraction).

---

## 7. 2D Math Layout, Deep Nesting & Focus Rules

### A. Stacked Exponentials, Subscripts & Ground Isolation
* **Size Floor & Staircase Indent:** All script levels (`Level +1`, `+2`, `+3`, ...) lock at a `$70\%$` minimum scale floor and step forward along `inline_end` in a clean staircase so deep powers remain readable and clickable.
* **Active Slot Highlight (Color 1 — soft steel-blue):**
  * No focus box at Global Ground `0`.
  * Inside any nested slot (exponent, subscript, numerator, denominator, radicand, limit bound, matrix cell), Color 1 wraps the full laid-out span `[slot.inline_start .. slot.inline_end]`, dynamically stretching to include all `VisualSpacer`s—including trailing spaces right up to the caret.
  * Inside a fraction numerator or denominator, that specific fraction's horizontal bar receives an active accent stroke.
* **Birth Lineage Highlight (Color 2 — soft sand-amber):**
  * Applies **strictly** inside script chains (`Power` / `Subscript`).
  * Walks exact AST base ownership downward as tight per-ancestor boxes until terminating at the nearest **Ground Boundary**: Global Ground `0`, fraction bar Local Ground `$0'$`, matrix cell Local Ground `$0'$`, or radical radicand.
  * Never highlights levels above the caret, sibling terms (in `$b^{q w^y}$` with caret in `$y$`, Color 2 highlights only `$w$` and `$b$`, leaving `$q$` dark), or the opposite half of a fraction.
  * When a fenced fraction is itself the AST base at Global Ground `0`, as in `$\left(\frac{a}{b}\right)^{p^q}$`, Color 2 highlights `$p$` and the full `$\left(\frac{a}{b}\right)$` base.
* **Depth Pill:** Quiet non-shifting corner badge (`Lvl +2`, `Lvl +3`) shown automatically at script depth `$\ge 2$`.

### B. Radicals & `$n$`-th Roots
* **No Radicand Shrinking + `$70\%$` Index Floor:** Radicands stay at `$100\%$` base size using OpenType `MATH` cramped metrics; root indices (`$n$` in `$\sqrt[n]{\cdot}$`) lock at the `$70\%$` floor.
* **Two-Regime Stretching:** Discrete OpenType glyphs up to `$1.8\times$` base height; seamless SVG path (fixed bottom check-hook + constant-stroke vertical/angled stem + continuous vinculum) for tall fractions and matrices.
* **Tamed Deep Nesting:** Textbook OpenType `radicalVerticalGap` at depths `1`–`2`; smoothly tapered tight gap step at depth `$\ge 3$` to prevent towering barcode ceilings.
* **Active Roof & End-Hook:** Color 1 tints the active radicand and accents only that radical's SVG hook, vinculum bar, and a short downward closing tick (`$\urcorner$`) at `inline_end`, plus a muted `$\sqrt{\phantom{x}}\; k / N$` badge at depth `$\ge 3$`.

### C. Big Operators (`$\sum$`, `$\prod$`, `$\int$`, `$\iint$`, `$\iiint$`, `$\oint$`, `$\lim$`)
* **Fixed Display Cap:** At Global Ground `0`, big operators hold a fixed OpenType Display height centered on the math axis—never stretching infinitely to match tall matrices or stacked fractions.
* **Adaptive Limits:** Centered above/below (`$\sum$`, `$\prod$`, `$\lim$`) at Global Ground `0`; automatically side-tucked at `inline_end` locked at the `$70\%$` floor whenever nested inside a fraction, exponent, radical, or another operator's bound.
* **Explicit Scoped Body:** `$\sum$`, `$\prod$`, and `$\lim$` own explicit `body` slots; focusing inside paints a Color 1 scope box terminating in a crisp vertical closing hairline at `inline_end`.
* **Integrals:** Dynamic wide-bound horizontal clearance cushion between adjacent `$\int$` operators; **paired twin highlighting** simultaneously lighting an integral's `$\int$` + bounds and its matched `$d[\text{var}]$`; explicit `$d[\ ]$` differential slot (**no** `$d$` + letter auto-snapping); first-class multi-integrals (`$\iint$`, `$\iiint$`, `$\oint$`) with shared domain and differential slots.

---

## 8. Matrix Ergonomics & Visual Clarity

### Collision-Free Keymap & Controls (Zero Browser Zoom / GNOME / IBus Conflicts)

| Scope | Action | Keyboard | Mouse / Touch |
| :--- | :--- | :--- | :--- |
| **Outer borders** | Expand / shrink trailing row or col | `Alt + Shift + Arrow` *(RTL-mapped)* | — |
| **Internal row** | Insert row below / above caret | `Ctrl + Enter` / `Ctrl + Shift + Enter` | Hover `+` on `inline_start` row rail seam (`R1..Rn`) |
| **Internal column** | Insert col after / before caret | `Alt + Enter` / `Alt + Shift + Enter` | Hover `+` on top column rail seam (`C1..Cn`) |
| **Internal delete** | Delete populated or empty row/col | Select full row/col (`Shift + Arrow` escalation) + `Backspace`, or `Ctrl + .` (Delete Row/Col), or `Backspace` in empty line | Click `R`/`C` tab + `Backspace` (Touch: tap tab for `+ Before / + After / Delete`) |
| **Reorder** | Pivot / swap rows or columns | — | Drag `R`/`C` outer rail tabs |
| **Navigation** | Cell-to-cell / exit matrix | `Tab` / `Shift + Tab` (row-major); exits after bottom-right | Direct click inside cells (zero interior hover popups) |

### Matrix Behavioral Laws
* **Ghost-Preview Elastic Shrink:** Empty trailing rows/columns shrink immediately. Shrinking across any non-empty cell (including `0`) slides the closing bracket inward while leaving trimmed cells visible outside as **faded semi-transparent ghost text** inside a soft warning tint. Tapping `Expand` rescues ghosted cells back into solid ink before creating blank slots. Releasing the chord displays one portal-mounted inline confirmation bar (`Drop 1 column (3 cells)? [Confirm · Enter] [Cancel · Esc]`) committing as one atomic `Ctrl + Z` batch. Internal populated deletions reuse the exact same in-place ghost preview.
* **Outer Rail Hover Isolation:** The `+` trigger lives **strictly on the seam gaps of the `inline_start` row rail and top column rail**—never inside matrix cell interiors. Hovering a seam projects a thin dashed preview line **clamped strictly inside the matrix brackets**. Hovering directly over a tab body (`R2`, `C2`) stays strictly for selecting or drag-reordering.
* **Baselines & Soft Targets:** Hard structural floor is `$1 \times 1$` (empty `$1 \times 1$` unwraps cleanly to scalar math on `Backspace`); no manual user-configured minimum locks. Declarations (`param A` `$\in \mathbb{R}^{2 \times 3}$`) and square operators (`det`, `inv`) display non-blocking type-driven soft target badges (`$2 \times 4$` expected `$2 \times 3$`, `square required`).
* **Typed Holes & Sparse Fill:** New cells spawn as empty typed holes (never silent `0`s), paired with `Ctrl + .` quick actions `Fill empty with 0` and `Fill identity`.
* **Visual Clarity Without Space Handcuffs:** `Space` inserts normal `VisualSpacer`s inside matrix cells. Clarity is delivered via full-width active-cell tinting, a focused `(R, C)` micro-bar, and two independent per-matrix toggles (**`Row lines`** and **`Col lines`**) overriding a sheet default. Helper lines draw as thin low-contrast SVG hairlines down existing gap midpoints (zero layout shift; inset slightly on curved parentheses) so they remain unmistakably subordinate to full-opacity solid ink semantic partition/augmentation bars.

---

## 9. Comments, Spacing, Deterministic Autocomplete & Notebook Mode

* **`"` Visual Comments (`SolverProfile`):** Double-quote `"` inserts a lightweight freely styled visual comment/text box (bold, italic, underline, semantic theme-safe color swatches via floating selection mini-toolbar, independent `dir="auto"`). Ignored by execution as **token-separating trivia** (`12"note"34` stays separate tokens; `3"note"v` lowers identically to `3 v`). Grammar positions expecting future executable strings (e.g., `title := "..."`) reserve plain unstyled string literals cleanly.
* **`VisualSpacer`:** First-class visual spacing node preserved visually and across saves; silently stripped as token-separating trivia inside `LowerToInput` (eliminating MathLive's `\quad` warning noise). Collapses to a single ASCII `' '` on `text/plain` copy while remaining lossless in native AST clipboard and explicit `"Copy LaTeX (preserve spacing)"`.
* **Deterministic Offline Autocomplete:**
  * **Sources:** Static Command/Symbol Trie + AST Grammar-Slot Vocabulary (after `$\in$`, `unit`, `use`, `where`) + Live Sheet Symbol Table.
  * **Triggers:** `\` prefix (instant popover with 2D glyph preview), finite grammar slots, `$\ge 2$` contiguous letters inside a formula (never 1 letter), or manual trigger **`Alt + /`** (primary, collision-free across US/ISO/Arabic keyboards and Linux GNOME/IBus) with **`Ctrl + \`** as secondary alias.
  * **Acceptance Discipline:** `Tab` accepts the top item; `Enter` (solve) and `Space` (`VisualSpacer`) never silently accept unless the user explicitly navigated into the popup via `ArrowDown`/`ArrowUp`; `Esc` closes immediately.
* **Notebook Unification (`EditorProfile::Notebook`):**
  * Single engine, single continuous paragraph stream mixing `ProseRun` and 2D `MathNode`s on one baseline, one caret, one normalized selection, one undo timeline—zero inline math modal boxes and zero heuristic prose/math auto-guessing.
  * Controlled by an explicit **`Prose | Math`** toggle in the Notebook `Home` ribbon + **`Alt + M`** keyboard chord (avoiding `Ctrl + M` browser/terminal conflicts) + subtle caret color cue (neutral ink in `Prose`, steel-blue in `Math`).
  * `Space` remains uniform (`VisualSpacer` in `Math` mode; word space in `Prose` mode); caret-synced ribbon state flips automatically when stepping onto existing math or prose, and highlighting a range + toggling converts cleanly in one undo step.

---

## 10. Day-1 Arabic RTL Ground Foundations

1. **Digits:** Western Arabic `0`–`9` exclusively, always LTR.
2. **Logical AST:** Direction-neutral structural slots (`base`, `script`, `radicand`, `index`, `cells[r][c]`).
3. **Logical Layout Axes:** Stage A computes `inline_start`/`inline_end` and `block_start`/`block_end`, projecting to physical `x` only at final emission (auto-mirroring matrix resize arrows, staircase exponent indent, radical hooks, closing `$\urcorner$` ticks, and row rail side).
4. **OpenType `rtlm` Support:** Layout engine reserves `rtlm` glyph-substitution slots for mirrored operators, radicals, and integrals (verified against **XITS Math**).
5. **Token-Level DOM `<span>`s:** Cursive multi-letter Arabic operators emit inside a single `<span>` for native HarfBuzz shaping; separate algebraic variables emit as distinct `<span>`s so they never accidentally join cursively.
6. **Independent Bidi Isolation:** Prose runs and `"..."` comment boxes carry independent `dir="auto"` so bilingual equations and notes never scramble punctuation.

---

## 11. Performance Budgets & Anti-Freeze Engineering

### CI-Enforced Performance Budgets

| Interaction | Target Budget | Key Mechanism |
| :--- | :--- | :--- |
| **Normal keystroke** (edit + layout + overlay + DOM patch) | `$< 2\text{ ms}$` (p99 `$< 4\text{ ms}$`) | Generational arena + `$O(\text{depth})$` dirty bubbling |
| **Caret move / hover rail / focus highlight** | `$< 0.5\text{ ms}$` | Stage B-only fast path (skips Stage A layout) |
| **Edit inside 1,000-term polynomial or `$10 \times 10$` matrix** | `$< 3\text{ ms}$` | Dirty-ancestor bounding-box cutoff |
| **Open 300-block Notebook document** | `$< 40\text{ ms}$` | `content-visibility: auto` + cached intrinsic heights |
| **Cold Wasm boot** | `$< 25\text{ ms}$` (`$< 250\text{ KB}$` gzipped) | `lto = true`, `codegen-units = 1`, `wasm-opt`, streaming compile |

### Core Optimization & Stability Guarantees
* **Generational Arena Storage:** `SlotMap` for `DocTree` nodes paired with parallel `SecondaryMap` layout caches and reusable scratch `Vec` buffers.
* **Zero-Copy Wasm Binary Op-Stream:** Rust writes flat typed commands (`MOVE_NODE`, `SET_PATH`, `SET_TEXT`, `SET_CLASS`, `REMOVE_NODE`) into a reusable Wasm linear-memory buffer; JS reads via zero-copy `DataView`/`Float32Array` with one boundary crossing per frame.
* **Write-Only DOM Patcher + Paint Coalescing:** Positions keyed nodes with `transform: translate3d(x, y, 0)`, never interleaves `getBoundingClientRect()` mid-patch, renders row geometry in one shared `<svg>`, and coalesces Stage C DOM paints to `requestAnimationFrame` while processing every Rust `EditorCommand` deterministically.
* **Browser Containment & Giant Outputs:** CSS `contain: layout style paint` per math row; `content-visibility: auto` + `contain-intrinsic-size` for large Notebooks; structural AST fold chips (`+ [580 terms]`) for giant CAS expansions.
* **Anti-Freeze & Crash Proofing:** Iterative explicit-stack tree traversals (zero Wasm stack overflow on 5,000-deep pastes); asynchronous `doc_version: u64` decoupling for `rezanova-input` diagnostics/refactors (stale versions silently dropped).

---

## 12. Wave Execution Roadmap (`E0` to `E3`)

| Wave | Scope & Deliverables | Hard Exit Gate |
| :--- | :--- | :--- |
| **`E0` — Spec & Skeleton** | Freeze this handoff; scaffold 5-crate Rust workspace + thin TS shell with Portal host; integrate `read-fonts` + STIX Two Math metrics; wire `proptest` & golden zero-shift harness | `cargo check` enforces crate firewall; `read-fonts` extracts STIX Two Math constants; zero-shift test harness green |
| **`E1` — Core 2D Engine** | `DocTree` (`SlotMap`, `DocumentSchemaVersion`, Phase 3 AST slots), LCA selection + 2-stage Backspace, Rust `hit_test()`, Stage A layout, Stage B overlays (incl. sub-descender squiggles), binary Wasm patcher + `<textarea>` IME bridge + clipboard/paste importer | `$< 2\text{ ms}$` keystroke benchmark green; WebKitGTK + Chromium IBus/dead-key IME smoke tests pass; LTR + XITS RTL snapshots pass |
| **`E2` — Equation Cutover** | `LowerToInput` adapter, Standard Mode Option 1 + Advanced Mode semantic coloring, deterministic `\` / `Alt + /` autocomplete (retiring `/param`), 3-bucket refactors, full Equation cutover, **delete MathLive from Equation** | `$100\%$` existing `rezanova-equation` corpus passes via native `DocTree`; zero string-bridge round-trips |
| **`E3` — Matrices & Notebook** | Full matrix suite (elastic ghost-shrink, rail seams, `Row/Col lines`, semantic partition bars, soft targets, `Fill 0`/`Identity`); `EditorProfile::Notebook` with `Prose \| Math` (`Alt + M`) + mixed inline-flow line breaker; **delete MathLive from Notebook** | 300-block Notebook opens `$< 40\text{ ms}$`; zero MathLive dependency remaining in repository |