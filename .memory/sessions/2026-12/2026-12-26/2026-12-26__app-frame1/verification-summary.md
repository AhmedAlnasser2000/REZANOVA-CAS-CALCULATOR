# Verification summary — APP-FRAME1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## F1 (`ui`)

| Check | Result |
| --- | --- |
| Interface tests of the shell and the tab bar | pass (163 tests, 4 skipped; the menu's tests again after its last fix) |
| Unit tests of the Guide, the language, the runtime, the shared parts and the 3D controls | pass |
| The changed browser specs, on the production build, in Chromium | pass, but for two that fail on `main` too: the editor's selection colour (`graphing-minimum-visible`) and the throttled speed contract (`graphing-performance`, the same three budgets) |
| All seven pages at 1440 × 810 and 390 × 844 | fill the window exactly; the menus open 4 px under their buttons |
| Type check, eslint, stylelint, dead code, file sizes, license headers, colour literals, compartment boundaries, theme tools, memory protocol, whitespace | pass |

Found by the tests and fixed in the app:
- a menu opened right after a Notebook tab vanished when Notebook took the focus (4 of 4 times on a slowed browser; 0 of 4 now);
- on a phone, the second tap of a double tap on a 3D graph could land on the label that the first one shows, and did nothing (1 of 8 places; 0 of 8 now).

Tests that would have passed without testing were corrected: the "running" word in a tab is now a mark, and five checks still looked for the word. The Guide's control list now also reads names with a colon, which showed two controls missing from it.

Left for F5: Firefox, the fresh-eyes test, planted faults, and speed against `main`.
