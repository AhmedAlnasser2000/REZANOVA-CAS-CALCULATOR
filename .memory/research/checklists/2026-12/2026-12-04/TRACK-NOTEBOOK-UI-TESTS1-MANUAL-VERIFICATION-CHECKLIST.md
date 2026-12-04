# NOTEBOOK-UI-TESTS1 Manual Verification Checklist

Date: 2026-12-04. **Written late:** required by `.memory/PROTOCOL.md` before the next track (the Graphing kernel roadmap) started; missed and found in the 2026-12-04 audit.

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

- **Tests:** the Notebook UI tests pass again in jsdom (full UI suite 71/71 files), so `main`'s `ci-linux` is green.
- **Undo and Redo keep the user's selection:** in the Notebook page and in the header and footer editors (`NotebookHistorySelectionExtension`), as before Tiptap 3.35.1.
- **Two clicks are now Chromium specs:** clicking a separate equation to select it, and clicking a container's label again after the caret left it.

## Manual App Steps

1. **Select-all round trip:** select all (Ctrl+A), change the line spacing, then Undo, then Redo.
   - Expected: everything stays selected after each step, and a second spacing change applies to the whole document.
2. **Selection at the moment of Undo:** select one word and make it bold; Undo; click elsewhere; Redo.
   - Expected: the word is selected again after Redo.
3. **Inspector through Undo and Redo:** select a container and change its accent colour; Undo; Redo.
   - Expected: the inspector stays on that container throughout.
4. **Header and footer editor:** repeat step 2 there.
   - Expected: the same behaviour.
5. **Container selection:** in a new notebook, insert an academic container; click the empty line below it; click the container's label.
   - Expected: the container replaces the empty first line; the inspector closes on the outside click and shows the container on the label click.
6. **Formula placement:** insert an inline formula, choose "Separate equation", click the equation, then choose "In text".
   - Expected: it becomes inline again.
7. **Section rename:** rename a section in the inspector.
   - Expected: the section's title on the page updates at once.

## Expected Results

- Undo and Redo never lose the user's selection. Redo restores the selection from the moment of the Undo; undoing a redone step restores the one from the moment of the Redo.
- Clicks select what is under the pointer; the inspector follows the selection.
