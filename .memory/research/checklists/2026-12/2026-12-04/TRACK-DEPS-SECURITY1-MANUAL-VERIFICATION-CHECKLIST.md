# DEPS-SECURITY1 Manual Verification Checklist

Date: 2026-12-04. **Written late:** `.memory/PROTOCOL.md` requires this checklist before the next track starts. It was missed when NOTEBOOK-UI-TESTS1 began on 2026-12-03, and was found in the 2026-12-04 audit (`.memory/sessions/2026-12/2026-12-04/2026-12-04__graph-kernel-roadmap1/`).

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

## What Is Achieved Now

- **Notebook editor:** Tiptap 3.35.1 with `prosemirror-view` 1.44.0. This fixes the paste XSS, Tiptap's `mergeAttributes` prototype pollution and its Markdown ReDoS.
- **Desktop packages:** `zip` 9.9.0 reads and writes Notebook packages (`.cwiznb`). A package exported with `zip` 3.0.0 is a permanent test fixture, and the export must still write the same bytes.
- **Result validation:** `zod` 4.6.7 validates every workspace's result shape.
- **Desktop app:** runs on Tauri 2.13.0 (new GTK 0.19 / WebKitGTK 3.1 bindings, plugins and npm packages to match; minimum Rust 1.94). All five remaining desktop alerts are cleared.
- **Export:** desktop export (Word, PDF, Web, `.cwiznb`) no longer freezes the app, and a source-check test guards the cause.
- **CI:** the desktop crate's library tests run in `ci-linux` and the release workflow (`npm run test:desktop-rust`).

## Manual App Steps

Desktop steps use the debug or release desktop app. A throwaway profile (`XDG_DATA_HOME=<empty folder>`) protects real data.

1. **Notebook paste and editing** (web and desktop):
   - Paste rich text from a web page, then plain text.
   - Type a paragraph and apply bold, italic, a heading and a list.
   - Insert an image and a floating object; scroll across a page break.
   - Expected: content appears as pasted, with no script running and no console errors. Formatting, images, floating objects and pagination behave as before.
2. **Desktop package round trip:**
   - Export a notebook as `.cwiznb` through the save dialog, then import it back.
   - Also import an older package, such as `src-tauri/src/notebook_storage/fixtures/zip3-package.cwiznb`.
   - Expected: the same notebook comes back each time. The fixture opens as "Written with zip 3", with a paragraph, a formula and an SVG image.
3. **Desktop exports:**
   - Export Word, then PDF (print or save), then Web.
   - Start one more export and cancel its dialog.
   - Expected: each dialog opens and the app stays responsive, with no "not responding" prompt. Files open in other programs. Cancel returns to the export panel with no error.
4. **Desktop clipboard:** copy mathematics out to another program, and paste text in from outside.
   - Expected: both directions work.
5. **Desktop window and scale:** open the app; set UI scale to 125 % and 150 %, then back.
   - Expected: the title bar and edges look normal and the Graph page fits the window. Tauri 2.13's content area is 44 px taller than before.
6. **Graphing on desktop:** draw `z=x^2+y^2` in 3D and a complex plot.
   - Expected: the 3D surface and the complex colouring render on the GPU, as before.
7. **Results across workspaces** (`zod` validation): solve two equations in New Equation and two integrals in New Integration; analyse a curve in Graphing.
   - Expected: results render normally, with no "invalid result" or shape errors.
8. **Desktop persistence:** change a setting and run a calculation; quit and reopen the app.
   - Expected: the setting and history are kept.

## Expected Results

- **Security:** no step reproduces a security alert's behaviour, and no step freezes the desktop app.
- **Behaviour:** everything not listed behaves as before the milestone. Any difference is a bug to report.
- **Known exception:** Word export shows formulas as LaTeX in LibreOffice. That is a known older issue (`open-questions.md`), not caused by this milestone.
