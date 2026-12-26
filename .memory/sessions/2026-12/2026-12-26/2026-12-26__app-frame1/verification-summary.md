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

## F2 (`ui`)

| Check | Result |
| --- | --- |
| Interface tests of the shell, the workspaces, the runtime and the shared parts | pass (366 tests, 4 skipped) |
| Unit tests of the Guide, Notebook, the language, the app state, the app and the tools | pass (656 tests) |
| Browser specs on the production build, in Chromium, but for the speed specs | pass, but for the editor's selection colour, which fails on `main` too |
| The Guide's list of controls against the controls drawn | the same, on a computer and a phone |
| Every "You type" word, typed in Equation | gives its symbol |
| History with drawn formulas | opens in 0.33 s, as with their code; it keeps 80 entries |
| Type check, eslint, stylelint (311 allowed findings are now 205), dead code, file sizes, license headers, colour literals (lowered), compartment boundaries, theme tools, graph contracts, memory protocol, whitespace | pass |

Found by the tests and fixed in the app:
- Equation was 3 px wider than a phone's screen, so it could be pushed sideways;
- a search that found a symbol in the folded group left the group closed;
- from an article to Symbols and back, the way back was lost.

Left for F5: Firefox, the fresh-eyes test, planted faults, and speed against `main`.

## F3 (`ui`)

| Check | Result |
| --- | --- |
| Unit tests of Graphing, the shared parts and the Guide | pass (344 tests) |
| Interface tests of Graphing and the shared parts | pass (117 tests) |
| Browser specs of Graphing, the Guide, the frame and the menus, on the production build, in Chromium, but for the speed specs | pass, but for the editor's selection colour (`graphing-minimum-visible`), which fails on `main` too |
| The graph's share of the window | 66.6% at 1440 × 810, 53.3% at 900 × 700; with Analyze open 43.8% and 30.0% |
| A marker of Analyze in Both | within 1.5 px of its true place |
| The Guide's list of controls against the controls drawn; the Guide's graph pictures | the same |
| Type check, eslint, stylelint (one allowed finding fewer), dead code, file sizes, license headers, colour literals (lowered), compartment boundaries, theme tools, graph contracts, memory protocol, whitespace | pass |

Tests that changed with the design: the complex switch and its text are looked for in the toolbar and the status line, and Analyze beside the graph instead of over it. The spike test of `graphing-engine1` now also accepts the point's name, "Maximum", which F2's build shows there too.

Left for F5: Firefox, the fresh-eyes test, planted faults, and speed against `main`.

## After F3: the 2×2 colours and the slow complex maps (`runtime`)

| Check | Result |
| --- | --- |
| Unit tests of Graphing (`src/lib/graphing`, `src/app/graphing`) and the Guide | pass |
| Re f of (z³ − 1)/(z² + 1) near z = 5, windows 1400 to 1456 px wide | before: 20% to 49% of the colour range; now 43% in each |
| The new browser test of the colours, on the graphics card and without it | passes; fails on F3's build, as it should |
| The compiled function against the public evaluator, 45 functions at 204 points (cuts, axes, beside poles) | the same wherever both have a value, but for the sign on a branch cut at a negative zero, which was wrong in the compiled one |
| Time until the picture shows, in the app | (z³ − 1)/(z² + 1): 6.3 s, now 0.17 s; √(z³ − 1): 4.0 s, now 0.19 s; 1/(z² + 1): 1.3 s, now 0.08 s |

Found and fixed in the compiled function, which loci used already: a negative power threw an error beside its pole; ln had the wrong sign on its cut at a negative zero; a zero base with a positive fractional power had no value.
