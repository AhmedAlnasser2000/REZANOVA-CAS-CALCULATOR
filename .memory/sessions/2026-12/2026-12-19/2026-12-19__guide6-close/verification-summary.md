# GUIDE6 close verification · 2026-12-19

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

## backend
- Guide unit tests: 70 pass in seven files, including the new `phone-input.test.ts` (3) and three new checks in `guide6.test.ts`. Each new check failed on the defect or old text it names before the change.
- Notebook export and storage unit tests pass (120 tests with the Guide's, 17 files).
- `tsc -b` (through the build), ESLint on every changed file, stylelint on `shell.css`, the colour-literal gate, the 21 static gates and the memory protocol: see the closing commit.

## ui
- Component tests: History (10), Settings, Notebook recovery and the library session (26 in all) pass; the two Notebook tests that click or check Open in Tool pass (run by name, not Notebook's full suite).
- History's selection test was rewritten first to state the fixed behaviour and failed on the old code ("element is not disabled").
- Browser, Chromium: `guide6` (7), `guide-page` and `guide-reference3`: 22 pass on the merged branch.
- First run of `guide6`: 4 of 7 passed. The three failures and one misleading screenshot were faults in the spec (tab kind, hidden switch input, a button name with its state, a screenshot before History loaded).
- Phone: the touch-phone scenario now opens all nine Settings categories at 360 px and fails if any choice's label is wider than its button. It failed on Display before the stylesheet change and passes after. Before and after pictures of Settings → Notebook were looked at and sent to the owner.
- Looked at: History's header with its Guide link beside Delete Selected; Settings' Need help card; the GUIDE6 articles at 360 px.

## Not checked anywhere yet
- Desktop-only controls: the `.cwiznb` package, Export recovery copy, the native save dialog, the UI Scale slider, desktop file storage.
- The system print dialog's output, Word's rendering of an exported `.docx`, and a physical phone.
- WebKit (Safari's engine) for these specs.
