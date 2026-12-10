# The native editor's scope (analysis of the hardened E0 handoff)

Date: 2026-12-10. Input: `native-editor-handoff-e0-hardened.md` in this folder (the user's upload, kept verbatim). Outcome: the user moved E0–E3 after W5 and SLOWRUNS1, before U1 (user: "yes delay the editor").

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

## What the handoff asks for

- **Model:** a new schema-versioned document tree (about 15 node kinds) with undo, selection algebra, two-stage structural deletion and hit-testing.
- **Layout:** our own TeX-box layout on OpenType MATH metrics: SVG-stretched radicals, big operators, script staircases, right-to-left logical axes, and a mixed prose-and-maths line breaker.
- **Overlays:** six read-only visual aids (focus lineage, radical roof, operator scope, matrix guides, diagnostic squiggles, refactor preview).
- **Browser shell:** a DOM/SVG patcher fed from WebAssembly memory, a portal layer, a hidden `<textarea>` for keyboard and IME, a host measurement cache.
- **Clipboard and paste:** JSON, plain text and MathML out; LaTeX and Unicode in.
- **Accessibility:** a MathML or speech projection.
- **Solver features:** Standard and Advanced modes, three colouring modes, deterministic autocomplete, three-bucket refactoring.
- **Matrices:** the full matrix suite.
- **Notebook:** a unified prose-and-maths editor.
- **Arabic right-to-left** from day one.
- **Budgets:** millisecond budgets enforced in CI.
- **Structure:** five Rust crates and a TypeScript package.

## Size and risk

- **Rough estimate (not measured):** 40–60k lines of Rust plus several thousand of TypeScript. For scale, `rezanova-equation` is 68k lines and `rezanova-input` 14.7k.
- **No referee:** the Equation port was fast because TypeScript gave a byte-for-byte answer for every run. An editor has none; its pace is set by the user's live testing (IME and dead keys on WebKitGTK, Arabic, caret feel), as in W0B-1 1b and 1c, over a much larger surface.
- **MathLive today:** 22 source files import it (about 9.4k lines of TypeScript touch it). It drives the input fields of Equation, Integration, Graphing, Notebook and 8 app-shell files, every read-only answer (`src/lib/display/math-static-markup-cache.ts`), and Notebook's print and PDF output.

## Beyond the plan adopted on 2026-12-05

- A separate document tree lowered into `rezanova-input`, where the roadmap decided one tree (the editor edits `rezanova-input`'s lossless tree).
- The Notebook prose-and-maths editor (effectively a rich-text editor).
- The full matrix suite, while the solver takes no matrix input (matrix equations are Phase 3).
- Refactoring, colouring modes and formatted comments.

## Conflicts with the repository's rules (open questions for E0)

1. **Outside crates:** the Rust policy allows only `rezanova-*` crates in `crates/Cargo.lock`. The handoff names `read-fonts`, `slotmap`, `proptest`, `cargo-fuzz` and `wasm-bindgen`. Either the user grants an exception, or we write our own MATH-table reader and keep raw WebAssembly exports, as every engine does.
2. **Time as a CI gate:** "time is measured, never a grade". Wall-clock checks in CI fail under load (GRAPH-MOTION1's analysis test failed this way on #94). Budgets could be measured on real machines, with CI checking deterministic counts such as layout boxes per keystroke.
3. **Code in E0:** the handoff's E0 scaffolds crates; the roadmap's E0 is the specification and an outside review, approved before any editor code.
4. **Unassigned work:** the cutover of Integration, Graphing and the shell, the answer renderer, printing and PDF, the on-screen keypad and touch input, while E3's exit says "zero MathLive dependency remaining".
5. **An unverified claim:** "ttf-parser … unmaintained under RUSTSEC-2026-0192"; it matters only if a library is chosen.

## Why after W5

- **W1–W5 are the maths;** none needs the editor.
- **The input language is settled by then:** `RootOf`, intervals and piecewise forms (W3–W5) are designed in before the editor's tree is.
- **Units come next:** `UnitExpr` and `Uncertainty` are first-class editor nodes, and U1–U3 follow E3.
- **History follows** (after U3): it stores the editor's tree, with units, from its first version.
- **The cost:** MathLive stays frozen through W1–W5, and the editor pain log stays open until the cutover.
