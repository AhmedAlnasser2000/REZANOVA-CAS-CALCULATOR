# W0B-1 Part 1b Manual Verification Checklist

Date: 2026-12-06. For the user's next round of live testing on the Equation page.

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

- **A Names panel** beside the rows: Solve for, the names that may be solved for instead, the parameters, the constants and the readings.
- **A Problems panel:**
  - every error, warning and hint, with its fixes listed;
  - "Hide this rule" with Undo;
  - a hidden filter.
- **Settings → Equation:** a switch per warning and hint rule.
- **Maths in messages, readings and fixes renders as maths.**

## Steps

1. **The panel.** Open Equation on a wide window.
   - The Names and Problems panels sit to the right of the rows.
   - Make the window narrow (under 1000 px): the panel moves below the answer.
2. **Solve for.** Type `x^2=k`.
   - Solve for shows x, and Parameters shows k with "Solve for k".
   - Click it: k joins Solve for. Click × on a chip: it goes back.
   - Remove every chip: the list stays empty and Solve asks for an unknown.
   - Click Automatic.
3. **Warnings stay in the panel.** Add a `param` row with `m`.
   - "m is declared but not used" appears in Problems, not under the row.
   - The rows do not move.
   - Use m in row 1: the warning goes, and the rows still do not move.
4. **Hiding.** On a warning, click "Hide this rule".
   - The line goes, and "… is hidden. Undo" appears. Click Undo: it comes back.
   - Hide it again: "1 hidden" appears. Click it: the line shows dimmed with "Show this rule".
5. **Settings.** Open Settings → Equation.
   - The hidden rule's switch is off. Turn it on: the warning shows again on the page.
   - Errors have no switch.
6. **Keyboard.** In a row, press Ctrl+Shift+M (⌘+Shift+M on macOS): the Problems heading takes the focus. Tab moves through the panel.
7. **"Row n".** In a problem line, "Row n" puts the cursor in the row it names. The cursor lands at the end; placing it exactly comes with E2.
8. **Maths in texts.**
   - `sequence a_n`: the note under the row and the panel line show a(n) and aₙ as maths, not as `a_n`.
   - Readings such as a plain log show "log" as maths.
9. **Readings and fixes are shown only.** A reading chip has no menu, and a fix is text, not a button. Both come with the native editor (E2).

## Known Limits

- **No marks inside the fields,** no lightbulb, no completion, and no applying fixes: these come with the native editor's E2.
- **On the desktop app,** Notebook preferences and History's notation are not kept after a save. Found, not fixed (open questions).
