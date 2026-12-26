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

## After F3: the inverse functions, and Analyze on the compiled function (`runtime`)

| Check | Result |
| --- | --- |
| The six inverse functions at 472 points (|z| from 1e-9 to 1e300, beside the branch points and the cuts), against values with 400 digits | relative error at most 2.5e-16; the textbook formulas were off by more than 1e-10 at 19 to 122 of the points, and had no value at up to 35 |
| The same on the cuts, both signs of zero | the public evaluator's value wherever it has one |
| The graphics card's formulas in single precision, |z| from 1e-6 to 1e15 | relative error at most 3.8e-7; arcsin, arccos and arsinh were wrong or undefined from about 1,000 |
| `graphing-gpu-parity`, with three new programs far out; gpu-complex, complex-loci, ptx | pass (13 tests, Chromium) |
| Unit tests (`src/lib/graphing`, `src/app/graphing`) and interface tests of Graphing | pass (723 and 75 tests) |
| Analyze's search for zeros, before and now | (z³ − 1)/(z² + 1): 8.4 s, now 4 ms; 0.5z² + 0.3: none, now both |
| Type check, eslint, stylelint, dead code, file sizes, license headers, graph contracts, compartment boundaries, memory protocol, whitespace | pass |

## After F3: every zero and pole of a quotient of polynomials (`runtime`)

| Check | Result |
| --- | --- |
| (z − 1)³(z + 2)², z²⁰ − 1 in Analyze | before: 28 entries for 2 zeros, and 13 of 20; now 2 with multiplicity 3 and 2, and all 20 |
| 17 formulas, degree up to 60, with repeated, shared and close factors | every root in a proved disc of radius at most 1.6e-14, or exact; 0.1 to 55 ms, 0.4 s for a dense one of degree 60 |
| (z − 1)(z − 2)…(z − 20) + 0.001, whose coefficients do not fit a double | all 20 roots proved |
| (z³ − z − 1)² = 0 as an equation | before: an error; now 3 roots, each with multiplicity 2 |
| Unit tests (`src/lib/graphing`, `src/app/graphing`, `src/lib/guide`) and interface tests of Graphing | pass (826 and 76 tests) |
| ptx, ptx2, ptx3, complex-loci, gpu-complex, gpu-parity, frame, panels, guide-reference3, minimum-visible, engine1, consistency (Chromium) | pass, but for the editor's selection colour (`graphing-minimum-visible`), which fails on `main` too |
| Type check, eslint, stylelint, dead code, file sizes, license headers, colour literals, graph contracts, compartment boundaries, memory protocol, whitespace | pass |

Test that changed: in `graphing-ptx2`, the readout of the zero at 1 is "z = 1", exact, where it was "z = 1.00000 + 0.00000i".

Open: maps that are not quotients of polynomials keep the search from 57 points: it finds 21 of the 86 zeros of sin(z²) in the first view, and the proved total says so. Its own step, right after F3b (the owner's decision).

## F3b: the 3D spaces (`ui`)

| Check | Result |
| --- | --- |
| Contrast of the ten curve colours against sky, horizon and ground of all four spaces | at least 3:1, with a thin dark edge around curves and points in Studio, Day and Evening (without it many failed on Day and on Evening's horizon) |
| graphing-spaces (new), graphing-three-controls, graphing-panels, gpu-surfaces, security-policy, guide7-census, guide-reference3, opens-at-its-control (Chromium) | pass |
| `graphing-minimum-visible` | pass, but for the editor's selection colour, which fails on `main` too |
| Unit tests (graphing, guide, app state, feature probes) and interface tests (Graphing, shell, Guide) | pass |
| Turning a scene, 1000 × 600 pixels, against `main` on the same machine, with its graphics card | the same: a surface 2.1 ms a picture (2.4 on `main`), five curves 2.1 ms (1.9), within the spread of the runs |
| The same without a graphics card | slower: a surface 18 ms (13), five curves 37 ms (18). The curves' edge costs about 12 ms, the endless ground about 6 |
| Pictures: four spaces on a computer and a phone; from below, far out, from the top and the front, without perspective; 18 different graphs | looked at |
| Type check, eslint, stylelint, dead code, file sizes, license headers, colour literals, theme tools, graph contracts, compartment boundaries, memory protocol, whitespace | pass |

Tests that changed: in `graphing-three-controls`, the list of themes is the one of the dimension, and the places it clicks follow the lower first view. In `view-camera.test.ts`, the surfaces that open from another side follow it too. In the feature probes, a test's old name (renamed in F2) is corrected.

Seen in the pictures and there before this step (the surface sampler is unchanged): the edge of a surface that ends, such as a half sphere, is jagged; a surface with a pole, such as z = 10/(xy) or z = tan(x/3), fills the picture with its height; jumps, as in a staircase, are joined by walls. Not supported: F(x, y, z) = 0, curves in space, and surfaces given by two parameters.

## F4: the phone (`ui`)

| Check | Result |
| --- | --- |
| `e2e/phone-layout.spec.ts` (new): title bar, tab list, sheets, the graph's share, dragging without a new graph size, typing upright and on its side, Analyze and the exact view back, finger sizes at 390 and 360 px, turning the phone | pass (Chromium; Firefox has no phone emulation) |
| graphing-panels at all five sizes, app-frame, graphing-frame, phone-keyboard, and the finger tests of graphing-axis-numbers, graphing-three-controls, guide6, guide8 and guide-reference3 | pass |
| Unit tests (graphing, shell, components, keyboard, guide, language) and interface tests (Graphing, shell, components, app) | pass |
| Pictures at 390 × 844, 360 × 640 and 844 × 390 of Graphing in all its states and of every page | looked at |
| Type check, lint, dead code, file sizes, license headers, colour literals, theme tools, graph contracts, compartment boundaries, memory protocol, whitespace | pass |

Found by these checks and fixed here: a tip that stayed over Analyze after its button was pressed; two toolbar buttons of 36 px; a toolbar 15 px too wide on the phone's side; empty room under the row being typed in; Settings and History drawn over themselves on the phone's side.

Tests that changed: those that used the tabs or the settings' list of sections on a phone use the title bar and the dropdown. The Guide has two new sections, "On a phone" and "Graph on a phone".

## F5: the final checks (`ui`)

| Check | Result |
| --- | --- |
| A tester with fresh eyes, on all pages, a computer and a phone | 15 findings. Those of the frame are fixed, each with a test; the older ones are in the completion report |
| A reviewer, over the whole branch | no lost work, crash or wrong mathematics; five defects, fixed, each with a test |
| 22 planted faults in placing, naming, the sheets and the keyboard code | each caught, after two tests were added |
| The new browser tests on F4's build | all fail there, as they should |
| Firefox: phone-layout, app-frame, opens-at-its-control, graphing-frame, graphing-panels, graphing-spaces | pass, but for three phone tests that the test tool cannot run there (it cannot turn a phone page, drag with a finger or imitate a notch). F4's note that Firefox has no phone emulation was wrong |
| Contrast of every text on all pages, normal and high contrast, on a computer and a phone | at least 4.5:1, after the placeholders of Equation and Integration were darkened (1.3:1 before) |
| Moving and zooming a graph, dragging the sheet, against `main` on the same machine | 60 pictures a second in both; at most one of 596 late |
| Opening the "+" list, a tab's "…", Analyze, against `main` (median) | 7.3 ms (6.7), 6.3 ms (2.8), 15.6 ms (11.9): all inside one picture of 16.7 ms |
| Code loaded at the start, against `main` | 752 kB (733), compressed. The limit of 732 kB is passed on `main` already |
| The speed test on a processor slowed four times (`graphing-performance`), four runs on each build | fails, as on `main`: 26.7 ms a picture (22.6), first picture 167 ms (138). With a window that makes the graph as large as on `main`: 22.7 ms and 141 ms. So the difference is the graph's 33% larger area |
| All unit tests, once on the final code | pass (1,753) |
| All interface tests | pass (542, 4 skipped) |
| All browser tests, once, in Chromium | pass, but for two that fail on `main` too: the editor's selection colour (`graphing-minimum-visible`) and the speed test above. Four in `graphing-ui1` and `guide7-census` failed first, because they expected the frame from before F4; corrected and run again |
| Every static check of CI that needs no Rust, lint, type check, whitespace | pass |
| The kernel's formula list (`k1-corpus.json`) and its two pins | follow the 19 formulas that this branch's tests added and the one they dropped; no answer to any other formula changed; both Rust tests pass |

Found by the full run and fixed here: the Guide's list of controls lacked the phone's title bar, its list of tabs, the sheet's handle and the list of Real, Complex and Both; CI's list of browser tests lacked `guide-symbols`. Not run here, as nothing they cover changed: the other Rust checks, the website, the fuzz replays and the proofs. CI runs them.

## F6 and F7: formulas with i, and tabs that come back (`ui`)

| Check | Result |
| --- | --- |
| 12,000 random complex formulas and 12,000 real ones, against the value as typed | before: 65 wrong, 53 refused, 1 with lost points; after: none |
| The kernel's formula list and its two pins | 693 cases (679 before), from the new tests; both Rust tests pass |
| A reviewer who had not seen the tab-saving code | ten defects, each shown in a browser. Nine fixed, each with a test: a freeze when the browser blocks site data, Back over newer work, windows over one another without locks, a long name that lost its tab, an error at the start that came back every time, the privacy switch not holding in other windows, a new window taking another's tabs, doubled tabs on a full disk, doubled older drafts. The tenth is older and Notebook's own: F8 |
| Planted faults in the new code | 41, and 11 more after the review: all caught, five of them after a test was added; one showed a line without use, removed |
| Unit tests of the touched parts; interface tests of the frame and its runtime | 624 and 222 pass |
| Browser tests: `open-tabs` (10, new) and the specs that use tabs, drafts, Settings, the Guide and Graphing's panels | pass |
| Desktop settings (`src-tauri`) | the six tests of kept settings pass |

## F8: a notebook keeps its last words (`ui`)

| Check | Result |
| --- | --- |
| Which write survives a reload: 20 reloads each with 10 kB, 1 MB and 10 MB, in Chromium and Firefox | one write with `commit()`: 20 of 20 each time; the same without it: 0 of 20; localStorage: 20 of 20 up to 1 MB, 0 of 20 with 10 MB |
| Text, a formula, and a word in a notebook of 160,000 characters, typed and reloaded in the same moment | kept in both browsers (new tests in `open-tabs`); before, all lost |
| Unit tests of the copies: a save still on its way, another window's newer text, two windows, a full disk, a deleted notebook, a browser that keeps nothing | pass (8, new) |
| 13 planted faults | caught, one after the order of handing over was made explicit |

## The full set on the final code, before the push

| Check | Result |
| --- | --- |
| All unit tests | pass (1,823) |
| All interface tests | pass (550, 4 skipped) |
| All browser tests, in Chromium | 398 of 400 pass. The other two fail on `main` too: the editor's selection colour (`graphing-minimum-visible`, the same colour written another way) and the speed test on a slowed processor (`graphing-performance`). Both are repaired in F9 |
| The desktop app's Rust tests | pass (86) |
| Lint, type check, every static check of CI that needs no Rust | pass |
| `bundle-size`, which CI does not run | fails, as on `main`: 757 kB at the start (733 on `main`), limit 732 |

## F9: Graphing keeps up without a graphics card (`ui`, `backend`)

| Check | Result |
| --- | --- |
| The speed test on a processor slowed four times, before | `main` and this branch fail, four runs each: 34 to 50 ms and 50 to 67 ms a picture (limit 24), longest work 51 to 65 and 69 to 83 ms (50), typing 58 to 61 and 65 to 69 ms (50), first picture 121 to 165 and 143 to 196 ms (150) |
| The same test after, eight runs in a row | all pass: 16.8 ms, no long work, 37 to 40 ms, 91 to 128 ms. At most 3 of about 85 pictures late |
| The cause, shown by switching one thing at a time | with the layer hidden, both builds run at 60 pictures a second; with the old checksum, the first picture takes 186 to 207 ms, with the new one 104 to 122 |
| A real graphics card (NVIDIA RTX 5070 Ti) | full sharpness all the time, as before |
| Checksums, old against new code | equal for 484 scenes, with letters of many scripts |
| 18 planted faults | caught, three of them after a test was added |
| The two tests changed | the selection's colour is compared as the browser reads it; the speed test clicks the row before it types. No limit was changed |

The full set again, on the code of F9 joined with `main` (#186), before the push:

| Check | Result |
| --- | --- |
| All unit tests | pass (1,840) |
| All interface tests | pass (552, 4 skipped). One failed in a first run beside five other checks, when the camera's flight took longer than the test's second; alone it passes 6 of 6 |
| All browser tests, in Chromium | 402 of 404 pass, with the speed test and the selection's colour. The other two are below |
| Notebook PDF preview | the test typed 10 ms after a button that gives the focus back one frame later, so its "3" went into the footer (5 of 30 runs). It now waits for the focus: 60 of 60. The app is unchanged |
| The phone keyboard's long press | a fault of the maths library, older than this milestone; repaired in F10 |
| The desktop app's Rust tests, lint, type check, 30 static checks | pass (86 Rust tests) |

## F10: every key of the maths keyboard has its own symbol (`ui`)

| Check | Result |
| --- | --- |
| Page openings on a phone with a key that shows another key's symbol | before: 27 of 800 (on `main`'s build 4 of 200). After: 0 of 400 |
| What such a key types, pressed in the browser | what it shows: 7 typed 4, ÷ typed +, 5 typed ¬ |
| The real library with the same number drawn for every key (new unit test) | alone: all three keys show "="; with the fix: 7, 4 and = |
| The same on the phone's 117 keys in the browser (new test) | before: 5 names for 117 keys; after: 117 names, and 7−4x=9 is typed as pressed |
| The version | `package.json`, the lock file and the installed package are 0.111.4 (new test) |
| Security updates | not held back: Dependabot's source returns only listed versions for them, and our entry lists none (`ignore_condition.rb`, read 2026-12-26) |

The full set on the final code, before the push:

| Check | Result |
| --- | --- |
| All browser tests, in Chromium | pass (405) |
| All unit tests | pass (1,843) |
| All interface tests | pass (552, 4 skipped) |
| The desktop app's Rust tests, lint, type check, 30 static checks | pass (86 Rust tests) |
