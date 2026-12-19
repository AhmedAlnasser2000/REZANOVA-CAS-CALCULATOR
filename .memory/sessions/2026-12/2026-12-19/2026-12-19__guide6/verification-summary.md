# GUIDE6 verification · 2026-12-19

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

## backend
- 64 Guide unit tests passed across the six src/lib/guide test files. Seven are new in guide6.test.ts: quoted labels and messages against the files that draw them, formatting and page limits against the document model's constants, snapshot rules, applied and unapplied Notebook preferences by scanning the source for readers, Settings and History labels against the English language pack, the absence of a History writer, the root-style results against normalizeSymbolicDisplayLatex, and the Guide link targets.
- The repository's affected-test selector against HEAD ran 65 unit tests in six files. All passed.
- Incremental TypeScript, ESLint on the touched files, file sizes, licence headers, diff hygiene and the production build with its service worker passed. Memory validation passed after these records were written.

- A second, independent read checked each behavior the eight articles state against the source. It confirmed most and found 18 statements that were wrong or misleading, among them how pictures wrap, which blocks can float, what Close without saving does and what a row click does to ticks in History. All 18 were corrected before these records were written.

## ui
- The affected-test selector against HEAD ran 42 component tests in eight files. All passed. Three are new: the Settings Guide link per category, the History Guide link, and History's Select visible entries ticking only drawn rows while Delete Selected removes ticked rows that a filter hides.
- Playwright could not run. The environment sets PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 and an unreachable PLAYWRIGHT_DOWNLOAD_HOST, and its browser directory is empty. Command attempted: `npx playwright install chromium`. The block is deliberate and was not worked around.
- e2e/guide6.spec.ts holds seven scenarios and lists under `npx playwright test e2e/guide6.spec.ts --list`. It has not been run. Its selectors were taken from existing specs and from source, so its first run also tests the spec.
- Missing visual risk until the owner's run: phone overflow of the eight articles, the placement of the two new Guide links, and every statement about what a page shows that only a rendered page can confirm. Nothing in GUIDE6 is presented as visually verified.

## Not checked anywhere yet
- Desktop-only controls: the .cwiznb package, Export recovery copy, the native save dialog, the UI Scale slider and desktop file storage.
- The output of the system print dialog, Word's rendering of an exported .docx, and a physical phone.

## Evidence locations
- Tests: src/lib/guide/guide6.test.ts, src/lib/guide/content.test.ts, src/app/shell/SettingsPage.ui.test.tsx, src/app/shell/HistoryPage.ui.test.tsx.
- Control review and defects: docs/architecture/guide/guide6-audit.md.
- No raw captures exist. The owner's run writes screenshots under test-results/.
