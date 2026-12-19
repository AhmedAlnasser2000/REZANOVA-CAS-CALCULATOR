# GUIDE6 manual review

## Attribution
- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What is achieved now
- Notebook, History and Settings reference in eight Guide articles, checked against the pages' source. The browser run and the desktop-app checks below are the owner's.

## Browser run
1. `npm ci`, then `npm run build`.
2. `npx playwright test e2e/guide6.spec.ts --project=chromium`
3. Expected: seven passes. A failure on a selector is a fault in the spec, which was written without a browser. Send the output either way.
4. Look through the screenshots under test-results/. Expected: no clipped text at 360 px, the Guide link in the History header sits beside Delete Selected, and Open in Guide sits inside the Need help? card in Settings.

## Manual app steps and expected results
1. Open a Notebook. On Home, confirm there is no Find. Type in Find in document above the Outline. Expected: it filters headings and containers, not body text.
2. Insert a picture and select it. Expected: resize and rotate handles, a Picture Format tab with two buttons that open Picture details, and no way to start cropping.
3. Drag the picture by its Move image grip across the text. Expected: Wrap left, Normal flow and Wrap right as targets. In Print view drag it onto the page outside the text column. Expected: Float here, then the picture stays put and Objects & Layers lists it. Drag a separate equation into empty page space. Expected: Float here.
4. Open File → Version History. Expected: the line about 50 snapshots and 30 days. Selecting a snapshot restores at once, and a new snapshot of the earlier state appears.
5. In Settings → Notebook change Paper and Grid, then open a new Notebook. Expected: no effect, as the Guide says. Change Default view to Draft and open a new Notebook. Expected: it opens in Draft.
6. In Settings → Math choose Prefer Roots and switch Flatten Nested Roots When Safe off and on. Expected: the preview shows a nested root, then a sixth root. Under Prefer Powers and Auto it shows a power.
7. Open History. Expected: no entries from the current workspaces. With older entries, tick some, apply a filter that hides them and choose Delete Selected. Expected: the hidden ticked entries are deleted too.

## Desktop app only
1. File → Save portable Notebook (.cwiznb), then Import .cwiznb. Expected: an independent copy opens.
2. Force a save failure if practical. Expected: Retry, Export recovery copy and Close without saving.
3. Settings → Display. Expected: UI Scale is a slider from 80% to 200%.
4. Export Word (.docx) and open it in a word processor. Expected: editable equations, yellow highlights, each section after the first on a new page.
