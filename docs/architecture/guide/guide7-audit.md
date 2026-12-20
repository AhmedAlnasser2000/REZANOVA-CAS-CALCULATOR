# GUIDE7 acceptance audit

Branch `claude/guide7`, 19 December 2026, under [the GUIDE7 plan](guide7-plan.md). This records what the machine checks established, what the owner's read established, the faults found and how each was settled, and what remains unverified. GUIDE7 is done when the pull request's CI passes with every Guide spec; the chapters are signed off.

## What the checks establish

| Check | Scope | Where |
| --- | --- | --- |
| Examples on screen | All 38 worked examples open from their article in a new tab and run; the answer contains each `shows` fragment (Equation and Integration from Copy LaTeX, a refusal from its heading, Graphing from each row's item kind) | `e2e/guide7-examples.spec.ts`, `src/lib/guide/examples.test.ts` |
| Message routes | 28 routed messages, each scoped to its workspace; the longest matching text wins | `src/lib/guide/message-route.ts`, `message-route.test.ts` |
| Explain links | Every place the app draws a routed message offers Explain (or a link to the same section); two exemptions are recorded with reasons | `src/lib/guide/explain-sites.test.ts`, `e2e/guide7-routes.spec.ts` |
| Links into the Guide | Each workspace's Guide links, Notebook's File → Guide, the search route of every routed message, a phone at 360 px | `e2e/guide7-routes.spec.ts` |
| Control census | 309 controls on 8 pages, on a 1280 × 800 desktop and a 360 px touch phone; every drawn control is in the list and every listed control is drawn; each maps to a section whose text names it | `e2e/guide7-census.spec.ts`, `src/lib/guide/controls.ts`, `control-names.test.ts` |
| Source scan | Every control label written in the code is in the census list or among 138 controls reached elsewhere (each with its section); no exceptions; one unrendered file skipped with a check | `src/lib/guide/control-scan.ts`, `control-scan.test.ts` |
| CI | The e2e job runs all six Guide browser specs; the alignment gate fails if one is left out or a new one is not added | `tools/ci-gate-alignment-core.mjs` |

The checks show that a label and a destination exist and that the examples' answers match. They cannot show that every explanatory sentence is true; that is the owner's read.

## Faults found and fixed

Each with a test that failed before the fix (decision 3: wording, labels and small layout).

- Settings' number steppers were named "-" and "+"; each is now named after its setting.
- The Math Field Tools grip was still named "Move Math Authoring".
- The Block inspector's close tooltip said "Collapse inspector".
- The complex status line reported "0 branch cuts in view" when the cuts were not determined, and said "holomorphic" without its domain (outside review).
- The complex article said every input has an output; it now names the poles (outside review).
- An investigation named an article by its old title (outside review).
- The rational example skipped the step from a = ±i/2 to x ± i (outside review).
- The complex status line ended ".;", and its empty-map prompt "..".
- Guide sentences were added for controls the Guide did not name (Tasks 7 and 8; listed in the build ledger).

## Recorded, not changed

- Notebook's picture size, wrap, crop and rotate controls (`NotebookPictureFormatControls`) are written but no page renders them; the Guide describes the Picture Format tab as it is.
- Integration's Conditions show internal labels ("Source exclusion (division:7)") and repeat `1 ≠ 0` (owner: "Record for Integration").
- A shared article's breadcrumb names its home chapter; Back returns to the chapter the reader came from (checked in Chromium). Not a fault.

## The owner's read

The read pack (a private page) showed the Guide's home, all 12 chapter pages and all 31 articles at desktop and 360 px phone width, with the 38 examples' answers beside each article's own words. Codex's editorial review of the pack (kept in the dossier with Claude's evaluation) found four wording faults, fixed above; the owner left its investigation-style pilots to GUIDE9.

| Chapter | Signed off | Owner's words |
| --- | --- | --- |
| Getting started, Mathematical input, Equation, Graphing, New Integration, Notebook, Settings and History, Troubleshooting, Algebra and functions, Logic and sets, Curves and surfaces, Calculus | 2026-12-19, all twelve | "i didnt read fully but from what i saw it is good. lets finish guide 7" |

The sign-off was given on a partial read, after the outside review's corrections.

## Not verified

- A physical phone, WebKit and the desktop app: the checks ran in Chromium with phone emulation.
- The desktop-only controls of three inventory rows (GUIDE6's owner check, still pending).
- The CI result: CI runs on the pull request.
