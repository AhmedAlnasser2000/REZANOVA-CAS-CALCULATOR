# GUIDE6 completion · 2026-12-19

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

## Handoff received
- 2026-12-19: continued from codex's GUIDE-REFERENCE3 on branch codex/guide-reference1 at a92d7218. The owner pushed the branch to continue with another agent, set the scope through GUIDE9 and asked to plan and decide GUIDE6 first. Read AGENTS.md, .memory/PROTOCOL.md, current-state, the GUIDE-REFERENCE3 dossier and its control audit before planning.

## Scope
- Notebook, History and Settings reference under docs/architecture/guide/guide6-plan.md, which the owner approved after settling ten choices one at a time.
- Guide now has 31 articles and 38 checked examples. Three articles are new: format, pages and notebook-settings. Five are extended: write, library, share, history and settings. Every earlier article and section ID is kept.
- The Notebook articles moved from content/app.ts to content/notebook.ts, and History and Settings to content/settings.ts.
- Controls that exist but do nothing are documented as such. Features the earlier inventory named but the app lacks are stated where a reader would look. Five earlier Guide statements that the source contradicts are corrected.
- Two Guide links added: Settings (Need help? card, to the section for the category in view) and the History header. Nothing inside Notebook changed. No page behavior changed.
- Inventory has 72 groups: 57 reviewed and 15 partial. Fourteen partial rows wait for the owner's browser run, three of those also for a desktop-app check. The platform-specific install prompts row is unchanged and was outside this stage.
- Twelve defects recorded in docs/architecture/guide/guide6-audit.md and .memory/open-questions.md. None repaired.
- No engine examples: these pages compute nothing. The root-style section is checked against normalizeSymbolicDisplayLatex.

## Limits met and what the owner chose
- The authoring environment cannot download a test browser. The owner chose to run e2e/guide6.spec.ts on his PC.
- Desktop-only controls cannot be reached by a browser test. The owner chose to have them written from source with a desktop checklist.

## Handoff
- Read verification-summary.md and manual-checklist.md here, and docs/architecture/guide/guide6-audit.md, before continuing.
- Outstanding for GUIDE6: the owner's browser run and checklist. When recorded, change the `browserRun` and `desktopCheck` rows in src/lib/guide/coverage.ts to reviewed and update the counts in guide-plan.md, the audit and current-state.
- Next roadmap stages by owner decision: GUIDE7, GUIDE8 and GUIDE9. GUIDE8 still waits on the open question about an isolated temporary workspace.
- origin/main moved to 6b6ecf5a during this session (PHONE-KEYBOARD-FIX #132 and a cargo bump #125). The branch is two commits behind it and was not merged or rebased.
- Durable files updated: .memory/current-state.md, .memory/decisions.md, .memory/open-questions.md, .memory/journal/2026-12/2026-12-19.md and this session's four records.
