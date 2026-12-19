# GUIDE6 control review

Reviewed against `a92d7218` plus this stage's working changes on 19 December 2026. This document records how the Guide covers the Notebook, History and Settings pages as they are. No page's behavior was changed. Two Guide links were added, to Settings and to History.

The review read the source of each page, and a second independent read then checked every behavior the articles state against the source. Neither was made in a browser: the authoring environment cannot download one. The [plan](guide6-plan.md) gives the owner's decisions, including that he runs the browser spec on his PC.

## Notebook

| Current actions and boundaries | Guide destination | Source authority |
| --- | --- | --- |
| Blank document, four starter templates, sections, academic containers, text, math, evidence placeholder | write/structure, write/objects, write/evidence | NotebookPage, document/templates, document/semantics |
| Block inspector modes, math placement, preserved source, Open in Tool targets, container identity, accent, collapsible | write/inspector | NotebookInspector, NotebookStructuredBlockInspector, tool-targets |
| Grips on equations, evidence, containers and sections, inspector moves for math, containers and sections, Outline row actions, outline filter | write/reorder, format/edit | NotebookInspector, NotebookOutline |
| Math Field Tools, symbol tabs, document-only entries, matrix picker, math size and cancel marks | write/math-tools | NotebookAuthoringKeyboard, authoring-keyboard/registry |
| Home: font marks, highlight and text color, font size 50–249%, selection toolbar | format/font | NotebookRichToolbar, NotebookSelectionToolbar, NotebookFontSizeControl |
| Home: bullet and number styles, list promotion, indent 0–288 pt, alignment, line and paragraph spacing | format/lists, format/paragraph | NotebookParagraphControls, document/types |
| Home: paragraph styles, Undo, Redo, Ctrl+S | format/styles, format/edit | NotebookRichToolbar, useNotebookLibrarySession |
| Layout: paper, orientation, margin presets, custom margins 0–144 pt | pages/setup | NotebookLayoutControls, document/page-layout |
| Header and footer regions, page number, start at 1–9999, different first page, overflow notice | pages/running | NotebookRichToolbar, NotebookRunningMatter, NotebookCanvasOverlays |
| Print and Draft, page break, forced Draft above 5,000 blocks | pages/views | NotebookLayoutControls, NotebookPage, document/performance-fixture |
| Image insertion, accepted types, size limits and refusals, resize and rotate by handle and keyboard, alternative text, caption, Figure numbering | pages/pictures | NotebookImageNodeView, NotebookImageDetailsDialog, media/image |
| Floating blocks by drag, picture targets (Wrap left, Normal flow, Wrap right, Float here), Objects & Layers order, clamping, return to flow, wrap fallback | pages/floating | NotebookFloatingBlockInteraction, NotebookObjectLayers, document/page-layout |
| Save status, autosave, Ctrl+S, browser and desktop libraries | library/save, library/storage | NotebookPage, useNotebookLibrarySession, persistence/service |
| Open view, selection, context menu, rename, duplicate, Trash, blocked while open in another tab | library/manage, library/recover | NotebookFileBackstage |
| Snapshot reasons, periodic interval, 50 snapshots and 30 days, restore without confirmation | library/versions | useNotebookLibrarySession, persistence/contracts |
| Save failed banner and its three actions, four open-failure screens, raw recovery | library/failures | NotebookPage, useNotebookLibrarySession |
| PDF preview scopes and system print dialog | share/pdf | NotebookPdfExportDialog, NotebookPrintProjection |
| Word export scope, equations, kept and approximated formatting | share/word | NotebookDocxExportDialog, publication/docx, docx-math |
| Web package contents, static math, default running matter only | share/web | NotebookWebExportDialog, publication/web |
| Portable package save and import, disabled in the browser | share/package, library/storage | NotebookFileBackstage, persistence/export-save |
| Compatibility report, save-location fallback | share/report | publication/projection, persistence/export-save |

Notebook source names are under `src/app/shell/notebook` and `src/lib/notebook` unless they are pages under `src/app/shell`.

## History

| Current actions and boundaries | Guide destination | Source authority |
| --- | --- | --- |
| Search fields, workspace chips, date range, timeline, ledger columns and status | history/filters | HistoryPage, history-page-model |
| Row selection, Select visible entries, selection across filters, Delete Selected | history/select | HistoryPage |
| Inspector, Copy Result, Delete, replay refusal | history/ledger | HistoryPage, AppMain |
| No workspace writes History; one-time clear and incompatible-record notices | history/notices | useHistoryRuntime, history-retirement-wipe, result-cleanup-notice |

## Settings

| Current actions and boundaries | Guide destination | Source authority |
| --- | --- | --- |
| Output Style, Offline card, fixed status card, inactive switches | settings/general | SettingsPage, OfflineStatusPanel |
| UI Scale, Math Size, Result Size, High Contrast, Math Notation | settings/display | SettingsPage, app-state/ui-scale |
| Approximate digits, Notation, Scientific format | settings/math | SettingsPage |
| Power / Root Style, Flatten Nested Roots When Safe, preview | settings/roots | SettingsPage, display/notation/symbolic-display |
| Save Calculator Memory, two autosave modes, 20-second floor, reset | settings/memory | SettingsPage, useCalculatorMemoryPersistence |
| Editor restart on a crashed field | settings/runtime | MathEditor |
| History Page Notation, rendered-math confirmation, Reset History | settings/privacy | SettingsPage |
| Language | settings/language | SettingsPage, language/types |
| Six applied Notebook preferences | notebook-settings/view, interface, saving | NotebookSettingsPanel, useNotebookUiState, NotebookPage |
| Twenty-six Notebook preferences that are saved and not applied | notebook-settings/pending | NotebookSettingsPanel, notebook/preferences |

## Named in the earlier inventory, absent from the app

The GUIDE-REFERENCE3 inventory listed these as documentation gaps. They are not features of the current app, so the Guide says so where a reader would look.

| Inventory wording | What the source shows | Guide wording |
| --- | --- | --- |
| Home ribbon find | No Find or Replace. The Outline filter matches headings, captioned figures, containers and sections | format/edit |
| Crop | Crop handles exist, but nothing rendered turns crop mode on. `NotebookPictureFormatControls` is exported and not mounted | pages/pictures, write/layout |
| Page references | No cross-references, page references, footnotes or table of contents | Not mentioned |
| Evidence editing | Evidence blocks are read-only placeholders | write/evidence |
| History live jobs | `HistoryPage` can draw running rows. `ActiveSurfaceHost` passes none | history/notices |

## Defects recorded for the workspace owners

The owner decided that the Guide documents these as they are and that GUIDE6 repairs none of them. Each is also a dated entry in `.memory/open-questions.md`.

1. **Notebook preferences without effect.** 26 of the 32 preferences in Settings → Notebook have no reader outside the settings panel, its schema and its defaults. `guide6.test.ts` lists them and fails when one gains or loses a reader.
2. **Crop is unreachable.** See above. The earlier Guide text told readers to crop an image.
3. **Picture Format controls are not mounted.** Width presets, alignment, the wrap menu, crop and 90° rotation live in `NotebookPictureFormatControls`, which no component renders. Dragging a picture still reaches Wrap left, Wrap right, Normal flow and Float here. Nothing reaches the in-front and behind wraps.
4. **History has no writer.** `appendHistoryEntry` has no caller. Replay in Current Tab and Open in New Tab always refuse. The running-row display and its Stop button receive no data.
5. **Settings switches without effect.** History Enabled and Detailed Facts have no reader. The Runtime Status cards are fixed text. The History Enabled hint mentions a quick history button that no longer exists. **Partly fixed at the GUIDE6 close:** the History Enabled hint no longer names the quick history button. The switches still have no reader.
6. **Open in Tool.** Calculate is marked live although that workspace is unavailable. Equation opens the workspace menu and does not carry the expression. **Partly fixed at the GUIDE6 close:** Calculate is marked authoring only, so Open in Tool is unavailable for it. Equation still does not carry the expression.
7. **The earlier app name in messages.** The open-failure screens and several storage messages still say Calcwiz. **Fixed at the GUIDE6 close:** Notebook's messages, its newer-schema error and its Web and Word exports say REZANOVA.
8. **Restore has no confirmation.** Selecting a snapshot in Version History restores it at once. A snapshot of the current work is taken first, so the step can be reversed.
9. **Select visible entries** ticks the rows drawn in the virtualized list, not every row that matches the filter, and ticks persist when a filter hides them. Delete Selected then removes hidden rows. **Delete Selected fixed at the GUIDE6 close:** it removes only the ticked records the current filter shows, and is unavailable while every ticked record is hidden. Select visible entries still ticks the drawn rows only.
10. **Initial Inspector, Collapsed.** The first selection of math, a container or a section switches the inspector to automatic, so Collapsed behaves like Auto from then on.
11. **Header and footer colors.** While a header or footer is edited, Highlight and Text color apply one fixed color with no palette.
12. **Moving text from the keyboard.** Paragraphs, headings and lists have no move control, and blocks have no keyboard drag.

## Statements corrected in existing sections

| Section | Earlier statement | Now |
| --- | --- | --- |
| write/layout | Select an image to resize, crop or rotate it | Resize or rotate. Cropping cannot be started from the current controls |
| settings/runtime | Restart the editor under Runtime | A failed math field shows Restart Editor in place. Settings has none |
| library/save | Keep autosave enabled | Autosave cannot be turned off. Settings → Notebook sets its delay |
| library, share | A `.cwiznb` copy for every reader | Packages are saved and imported in the desktop app. Browser readers export PDF, Word or Web |
| history/ledger | Replaying an old workspace can show an unavailable notice | Every stored record's workspace is being rebuilt, so both replay buttons refuse |
| history summary | The current computing pages do not add new entries | Same fact, and the page shows earlier records only |

## Publication evidence

- **Text against source.** `src/lib/guide/guide6.test.ts` checks every quoted label and message against the file that draws it, every stated limit against its constant, the snapshot rules, the applied and unapplied Notebook preferences by scanning for readers, the Settings and History labels against the English language pack, the absence of a History writer, and the root-style results against `normalizeSymbolicDisplayLatex`.
- **Routing.** `content.test.ts` checks the new message links, section IDs, search routes and the expandable root-style section.
- **Components.** `SettingsPage.ui.test.tsx` and `HistoryPage.ui.test.tsx` check the two Guide links, that Select visible entries ticks only drawn rows, and that Delete Selected removes ticked rows a filter hides.
- **Browser.** `e2e/guide6.spec.ts` covers phone reading of the eight articles, message routes, the two links, each Settings category, the empty History page, the Notebook ribbon and File dialog, and a touch phone. It first ran in Chromium at the GUIDE6 close (19 December 2026, see below).
- **Not checked anywhere yet.** Desktop-only controls (the `.cwiznb` package, Export recovery copy, the native save dialog, the UI Scale slider, desktop file storage), the output of the system print dialog, Word's rendering of an exported `.docx`, and a physical phone.

The inventory now has 72 task groups. 57 are reviewed. 14 wait for the owner's browser run, three of them also for a desktop-app check. One more, the platform-specific install prompts from the getting-started stage, remains partial and was outside this stage. None is missing. The Guide has 31 articles and 38 checked examples.

## GUIDE6 close (19 December 2026)

Done by Claude Opus 5.5, which took over from Claude Fable 5.2 when the owner switched models. Records: `.memory/sessions/2026-12/2026-12-19/2026-12-19__guide6-close/`.

- **The browser run.** `e2e/guide6.spec.ts` ran in Chromium on the branch with main's latest changes brought in. Four of seven scenarios passed at once. The other three, and one screenshot, failed on faults in the spec, not in the app or the Guide's text: a wrong tab kind (`settings-page` for `settings`), a click on a switch's hidden input, an exact match on a button whose name carries its state, and a History screenshot taken while the page was still loading. With those fixed, all seven pass, with `guide-page` and `guide-reference3` (22 in all).
- **A thirteenth defect, found by the run and fixed.** On a 360 px phone, Settings' rows of choices clipped long labels ("Moderate" ran into "Wide", "Behind" read "Behin", "Collapsed" read "Collap", Display's "Rendered" was cut). On phones a choice now takes its label's width and a row that does not fit wraps. The touch-phone scenario checks every category.
- **Fixed by the owner's decision:** defects 9 (Delete Selected), 7 (earlier app name), 5 (History Enabled hint) and 6 (Calculate in Open in Tool), as marked above. The other eight stay recorded.
- **Updated for main's phone keyboard (PHONE-KEYBOARD-FIX):** keyboard/touch now says that touching a field opens the keyboard, a sweep only scrolls, and a long press selects with an edit bar. `src/lib/guide/phone-input.test.ts` ties it to the keyboard's code.
- **The inventory.** 67 groups are reviewed and 5 are partial: three wait for the owner's desktop-app check, one for the Schema 15 rewrite of floating pictures, and one for platform-specific install prompts. None is missing.
