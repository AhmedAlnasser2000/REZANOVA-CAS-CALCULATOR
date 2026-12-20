# GUIDE8 acceptance audit

Branch `claude/guide8`, 19–20 December 2026, under [the GUIDE8 plan](guide8-plan.md). This records what the checks established, the faults found and how each was settled, what is left for the owner's read, and what was not verified.

## What the checks establish

| Check | Scope | Where |
| --- | --- | --- |
| Reading starts nothing | Opening the graph article starts no Graphing sampling or analysis worker; the pictures show | `e2e/guide8.spec.ts` |
| The live parabola | Try it here draws; the slider and a row edit redraw; Reset (also while a sample is running) restores a = 2 and the rows; Close stops it and returns focus; leaving mid-run is clean | `e2e/guide8.spec.ts`, `GuideLiveGraph.ui.test.tsx` |
| Practice is never saved | Edits stay while the Guide tab is open and clear on reload; Open in New Tab carries them to one new Graph tab and leaves other tabs alone; local storage is unchanged apart from the reading position; a Graph tab is Ready after practice | `e2e/guide8.spec.ts`, `live-graph-session.test.ts` |
| The fixed view | A drag and a wheel leave the view unchanged; a tap still traces; on a 360 px touch phone a swipe over the graph scrolls the article and a tapped row opens the keyboard | `GraphSvgViewport.ui.test.tsx`, `e2e/guide8.spec.ts` |
| The pictures | Nine pictures are what Graphing draws (regenerated and compared in Chromium, standard rendering); each is under 60 KB, uses only listed elements, attributes and series, and carries no colour; a tampered file is refused | `e2e/guide8.spec.ts`, `src/lib/guide/pictures/index.test.ts`, `GuidePicture.ui.test.tsx` |
| Controls named | The live graph's controls are in the census and the source scan | `e2e/guide7-census.spec.ts`, `src/lib/guide/controls.ts` |
| CI | The e2e job runs the GUIDE8 spec with every Guide browser spec; the alignment gate holds it | `tools/ci-gate-alignment-core.mjs`, `.github/workflows/ci.yml` |

## Faults found and fixed

- **A crash in Graphing, found by the browser checks.** About one Try it here in ten showed the crash screen: a sample's buffers were released twice. The Graph controller's effect after a render set the newest-result reference back to the result that render drew, so when results arrived close together an older one was retired a second time (code since PTX-REAL-POI1, 2026-09-30; a Graph tab could meet it too). Fixed with `src/app/graphing/graph-sample-results.ts`, which keeps the newest result and releases each older one once; a second path (a dropped result whose buffers were all empty reported 0 bytes and was released again) is closed in the release itself. Tests: four for the keeper (two fail with the old behaviour), one for releasing twice; 48 tries clean after the fix.
- **The tan x picture had no asymptotes** although its text named them: asymptotes draw only for a selected curve. The picture is now made with Asymptotes set to Always.
- **The path picture's text called the curve closed**; it is not. Reworded.
- **The live-graph launcher** first sat in the app runtime, which may not import a workspace (compartment gate); it stays in the Guide workspace.

## Recorded, not changed

- The parameter row keeps showing its written definition (a = 2) while the slider shows the current value (3). A Graph tab does the same. For Graphing.
- At 360 px the leftmost tick label of the live graph reads 5, not −5: Graph places the label at the edge and the minus is cut. Same renderer as a Graph tab. For Graphing.
- `graphing-minimum-visible.spec.ts:71` fails before and after GUIDE8 (the minifier writes `#5598ff61`); already in open questions.

## The owner's read

A private page showed the parabola before, during (a = 2, −2, 3) and after a try, and the nine picture cards with their text alternatives, at 360 px and desktop. The owner closed GUIDE8 without reading it: "Close it I will read at Guide 9". The read, and the two recorded Graph observations, move to GUIDE9.

## Not verified

- A physical phone, WebKit and the desktop app: the checks ran in Chromium with phone emulation.
- The owner's read (moved to GUIDE9).
- CI on GitHub for GUIDE8: it runs on GUIDE8's pull request.
