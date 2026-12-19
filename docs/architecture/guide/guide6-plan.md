# GUIDE6 plan

Notebook, History and Settings reference · 19 December 2026 · written against branch `codex/guide-reference1` at `a92d7218`

Approved by the owner on 19 December 2026, after he settled each choice below one at a time. A commit and a push each need his separate yes.

## 1. Owner decisions

| # | Question | Decision (19 December 2026) |
| --- | --- | --- |
| 1 | Controls that do nothing, and features the inventory names but the app lacks | Document them as they are |
| 2 | Floating objects before the Schema 15 redesign | Document them briefly now |
| 3 | Shape of the reference | Add three new articles |
| 4 | Build tools in the agent's cloud workspace | Install them (done; the test browser is blocked there) |
| 5 | Browser checks the agent cannot run | The owner runs them on his PC |
| 6 | Desktop-only features | Write them now from source |
| 7 | Guide links on the pages | Settings and History only |
| 8 | Where defects are recorded | The GUIDE6 audit and repository memory |
| 9 | The sentence dropped from `.memory/current-state.md` | Restore it |
| 10 | Name of the stage | GUIDE6 |

## 2. What the source review found

The coverage inventory (`src/lib/guide/coverage.ts`) lists two missing and nine partial groups for these pages. Reading the current source changes what several of those gaps mean. Each point is rechecked against the components before a sentence about it is published.

**Named in the inventory, but not in the app today**

| Inventory wording | What the source shows |
| --- | --- |
| Home ribbon "find" | No Find or Replace in the Notebook ribbon. The only search box is the Outline filter, which matches headings, captioned figures, containers and sections. |
| Layout "crop" | The crop handles exist, but nothing in the rendered interface turns crop mode on. The Picture Format controls that did are no longer mounted. |
| Layout "page references" | No cross-references, page references, footnotes or table of contents. |
| Authoring "evidence editing" | Evidence blocks are read-only placeholders. |
| History "live jobs" | The page can draw running rows, but nothing passes it any. |

**Visible controls with no effect today**

- Notebook preferences: 6 of 32 are read by the app (default view, initial Outline, initial Inspector, left rail default, autosave delay, periodic versions). The other 26 are saved and never read.
- Settings → General: "History Enabled" and "Detailed Facts" have no reader. "Output Style" only sets the style of new Equation drafts. The "Runtime Status" cards are fixed text.
- History: no current workspace writes entries. "Replay in Current Tab" and "Open in New Tab" always answer "Unavailable: being rebuilt".
- Notebook math "Open in Tool": Equation opens the workspace menu without carrying the expression, and Calculate is unavailable.

**Statements already in the Guide that the source contradicts**

- `write/layout`: an image can be cropped (crop is unreachable).
- `settings/runtime`: the editor can be restarted under Runtime (no such control in Settings).
- `library/save`: "Keep autosave enabled" (Notebook autosave cannot be turned off).
- `library` and `share`: the `.cwiznb` package is offered to every reader, but it is disabled in the browser.
- `history/ledger`: replay "can" show an unavailable notice (it always does).

Per decision 1, the Guide states each of these as it is. Per decision 8, each goes into the audit and into `.memory/open-questions.md` for the workspace owners. GUIDE6 fixes none of them.

## 3. Articles and sections

Existing article and section IDs stay. New IDs are marked **new**.

### Notebook chapter

| Article | Sections | Closes |
| --- | --- | --- |
| `write` Build a mathematical notebook | `structure`, `objects`, `layout` (kept, corrected) · **new** `inspector` · **new** `reorder` · **new** `math-tools` · **new** `evidence` | Authoring partial |
| **new** `format` Format text and paragraphs | `font` · `lists` · `paragraph` · `styles` · `edit` (Undo, Redo, Ctrl+S, the selection toolbar, and where to search since there is no Find) | Home ribbon missing |
| **new** `pages` Lay out pages and pictures | `setup` · `running` · `views` · `pictures` · `floating` (short, per decision 2, and marked for rewriting at Schema 15) | Layout partial |
| `library` Save and recover a notebook | `save`, `recover` (kept, corrected) · **new** `manage` · **new** `versions` · **new** `failures` · **new** `storage` | Library partial |
| `share` Choose an export format | `formats` (kept, corrected) · **new** `pdf` · **new** `word` · **new** `web` · **new** `package` · **new** `report` | Export partial |

### Settings and History chapter

| Article | Sections | Closes |
| --- | --- | --- |
| `history` Where did my result go? | `drafts`, `ledger` (kept, corrected) · **new** `filters` · **new** `select` · **new** `notices` | History partial |
| `settings` Adjust appearance and defaults | `display`, `math`, `runtime` (kept, corrected) · **new** `general` · **new** `roots` · **new** `memory` · **new** `privacy` · **new** `language` | Four Settings partials |
| **new** `notebook-settings` Notebook preferences | `view` · `saving` · `interface` · `pending` (preferences that are saved but not yet applied) | Notebook preferences missing |

`coverage.ts` gains keys for the new sections and restates each partial or missing row against what the app does. `domains.ts` lists the three new articles in the `notebook` and `app` chapters.

The one formula, for the `roots` section: $\sqrt[3]{\sqrt{x}} = \sqrt[6]{x}$ for $x \ge 0$.

Desktop-only features (decision 6) are written from source: the `.cwiznb` package, Export recovery copy, the native save dialog, the UI Scale slider and desktop file storage. The audit marks each as source-only.

## 4. Other changes in the repository

- **Guide links (decision 7):** a link to `settings` on the Settings page and to `history` on the History page, using the existing `GuideLink` component. Nothing inside Notebook.
- **Memory (decision 9):** one sentence restored in `.memory/current-state.md`: Guide is a singleton page tab, and Guide and Notebook have no Order of Execution runtime context.
- **Records the repository's rules require:** the journal entry for the day, the current-state refresh, a decisions entry for the ten decisions above, open questions for the defects, and a session folder `2026-12-19__guide6` with completion, verification, manual checklist and commit records. Attribution follows `.memory/PROTOCOL.md`.
- **This plan** is saved as `docs/architecture/guide/guide6-plan.md`, beside a new `guide6-audit.md`.

## 5. Examples and tests

- **Engine examples: none.** These three pages compute nothing, and the Guide's example launcher only targets Equation, Integration and Graphing. Each article gets short numbered walkthroughs instead.
- **Content checks (unit), run by the agent.** `content.test.ts` is extended so the text cannot drift from the app: Settings category names, Notebook ribbon tab and group names, the list of applied Notebook preferences, the snapshot limits, the autosave options, and the exact messages for save failure, open failure and History notices each have to appear in, or route by search to, their section. Those messages join `MESSAGE_LINKS`.
- **Component checks, run by the agent.** The Guide page tests cover the new articles, deep links, and the two new Guide links.
- **Browser spec, run by the owner (decision 5).** A new `e2e/guide6.spec.ts`: every walkthrough on desktop Chromium, the changed articles expanded at 360 px for overflow, deep links and Back, and an emulated touch phone for the Notebook ribbon and Settings. The agent writes it without being able to run it, so a first run may fail on the spec's own selectors. The agent fixes those from the owner's output.
- **Routine gates, run by the agent.** Focused Guide tests, incremental TypeScript, ESLint on touched files, file sizes, licence headers, memory validation, diff hygiene. No other workspace's suites.

## 6. Who verifies what

| Area | How |
| --- | --- |
| Text against the app's labels, limits and messages; components without a browser | The agent, in a cloud workspace with Node 24, the npm packages and the three Rust engines. It cannot download a test browser |
| Web behaviour in a real browser, desktop and emulated phone | The owner, on his PC: one command for `e2e/guide6.spec.ts`, plus a short look-over checklist |
| Desktop-only features, what the print dialog produces, Word's rendering of a `.docx`, a physical phone | The owner's checklist. Until then the audit marks them as not checked |

## 7. Order of work

1. Control audit, written to `docs/architecture/guide/guide6-audit.md`.
2. Notebook: `write`, `format`, `pages`.
3. Notebook: `library`, `share`.
4. `history`.
5. `settings`, `notebook-settings`.
6. Inventory, unit and component tests, the browser spec, the two Guide links.
7. Repository records.
8. The agent's checks pass. It reports and asks for a yes to commit and push to `codex/guide-reference1`, as one commit named GUIDE6, in the owner's name with the agent as co-author. The verification record says the browser run is pending.
9. The owner pulls, runs the browser spec and the checklist, and sends the output. Any correction goes in before the stage is called complete, and the record is updated.

## 8. Out of scope

Notebook behaviour changes, repairs to the defects found, the Schema 15 redesign, Aero styling, the Rust port, inline experiments (GUIDE8) and the cross-link acceptance pass over other chapters (GUIDE7).
