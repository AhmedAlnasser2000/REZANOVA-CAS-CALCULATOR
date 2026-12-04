# Completion report — NOTEBOOK-UI-TESTS1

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

## Why

DEPS-SECURITY1 gate 1 (Tiptap 3.35.1, `prosemirror-view` 1.44.0) left 8 Notebook UI tests (jsdom) failing, accepted for a follow-up; after its merge `main`'s `ci-linux` stopped at "Run UI tests". Route `DIRECT`, root only. Branch `claude/notebook-ui-tests1` from `main` `b338f7d6`; its own pull request (user: not PR #62).

## Findings (each measured; the Chromium probes are throwaway scripts in the ignored `.task_tmp/notebook-ui-tests1/`)

- **Clicks:** since `prosemirror-view` 1.43, ProseMirror places a click's caret from `elementFromPoint`/`caretPositionFromPoint` and prevents the default. jsdom has no layout, and three Notebook test files stub `elementFromPoint` to return the whole editor, so every click landed near the document start, or ProseMirror treated it as inside the first block.
- **Document shape:** inserting a container into an empty notebook replaces the empty paragraph. Real Chromium does this on both 1.42.9 and 1.44; only jsdom under 1.42 kept the paragraph first, which tests had come to rely on.
- **Undo/Redo:** `prosemirror-history` 1.5.2 (2026-11-19) leaves a cursor near the change instead of restoring the user's selection; after Ctrl+A → spacing → Undo → Redo the select-all is lost and the inspector can lose its block. Users see this (tests 243 and 487).
- **Redraw timing:** a section's title field and the inspector update a moment after a change (Tiptap 3.35's React node views); tests checked immediately.
- **jsdom limits that remain:** zero-size elements stop ProseMirror recognising a click on a formula block; after a container label click, ProseMirror re-reads jsdom's page selection ~50 ms later as a gap cursor. Chromium gets both right.

## Changes (user decisions, 2026-12-03)

- `src/test/setup-ui.ts`: while a mouse-down or mouse-up is delivered, `elementFromPoint` and `caretPositionFromPoint` answer with the clicked element (caret at the end of its text, or at the start of an empty block), then each file's own stubs are restored; a no-op `Selection.modify`.
- `NotebookHistorySelectionExtension.ts` (main canvas and running matter): redo restores the selection the user had at the undo, and undoing a redone step the one they had at the redo, only onto the identical document; equal to plain `prosemirror-history` 1.5.1 on the same steps (checked by running 1.5.1). Its test file has 4 cases, including the 1.5.2 contrast.
- `NotebookPage.ui.test.tsx`: `paragraphOutside(container)` replaces "the first `<p>`" (tests 319, 348); waits for redraws (1214, and the inspector in 319); test 860 no longer clicks the new equation and test 319 selects the container through its header's click handler, both with comments pointing to the Chromium cases.
- `e2e/notebook-rich-authoring.spec.ts`: two Chromium cases: clicking a separate equation (after moving the caret away) selects it and "In text" converts it back; clicking a container's label after the caret left it brings the inspector back.
- Closing records for DEPS-SECURITY1: the posture line in `current-state.md`; the follow-up item in `open-questions.md` marked resolved.

## Correction 2026-12-04 (audit of this milestone's process)

Recorded by claude / claude-opus-5-5 / opus-5.5 (live); details in `.memory/sessions/2026-12/2026-12-04/2026-12-04__graph-kernel-roadmap1/completion-report.md`.

- **Gate type: `ui`.** UI test infrastructure plus Notebook's Undo/Redo behaviour. `docs/workflow/commit-first-gates.md` requires the label, and the gate summary had omitted it.
- **No manual verification checklist was written** before the next track (the Graphing kernel roadmap) started (`.memory/PROTOCOL.md`). It was written on 2026-12-04: `.memory/research/checklists/2026-12/2026-12-04/TRACK-NOTEBOOK-UI-TESTS1-MANUAL-VERIFICATION-CHECKLIST.md`.
- **The resolved follow-up question stayed in `open-questions.md`,** marked resolved there instead of being moved to `closed-questions.md`. It was moved on 2026-12-04.
- **Undo/Redo selection was verified only in jsdom.** The real-browser check was run on 2026-12-04 (see the audit's verification).
