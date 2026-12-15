# JOURNAL-COVERAGE1 completion report

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Task Goal
- Make a missing journal entry fail the memory check, and make filling missing entries the owner's call (owner decisions, 2026-12-15; `.memory/decisions.md`).
- Then, after he merged #116: make a green memory check policy ("No agent shall let this validator be red without my approval"), enforced by git hooks before every commit and push.
- Found in Integration PORT4: AGENTS.md already asked for a journal note after every task, but PORT4's journal stopped after G1 (2026-12-09) and no check noticed; the gap ran from G2a to G15e (2026-12-09 to 2026-12-15).
- The owner chose its own small pull request, a check by commit day (not by dossier entry), and his review of the PORT4 entries already drafted in #116.

## What Changed
- `tools/validate-journal-coverage.mjs` (new) and its test: every day with a commit on the branch, compared with the merge base with `origin/main`, needs an entry the branch adds to that day's journal. The day is the author date in its own time zone. Merge commits and bots' commits are not counted. Without `origin/main` the check is skipped with a note, except in a pull request's CI.
- `npm run test:memory-protocol` runs the new test and check after the existing ones, so `test:gate`, ci-linux and the release workflow pick it up unchanged.
- `AGENTS.md`, Memory Policy: the journal path corrected to `YYYY-MM/YYYY-MM-DD.md`, and the two rules (an entry for every commit day; missing entries filled only with the owner's review and approval).
- `.memory/PROTOCOL.md`: a Journal Coverage section with the check's details and the fill rule (`attribution_basis: historical-user-confirmed`).
- The memory check stays green (AGENTS.md, Memory Policy; PROTOCOL.md, The Memory Check Stays Green): no agent commits, pushes or leaves its branch with it red without the owner's approval for that case, recorded in `.memory/approvals.md`; skipping or switching off the hooks is the same breach.
- `.githooks/pre-commit` and `.githooks/pre-push` run the memory validator and the journal check; `tools/install-git-hooks.mjs` (npm's `prepare` step) switches them on with `core.hooksPath`, skipped in CI and outside a git work tree, never failing an install, and warns instead of overriding another hooks path. The journal check gains `--pending-commit` for the pre-commit hook: the commit being made counts as today's, and only staged entries count.

## Verification
- See `verification-summary.md`.

## Commits
- See `commit-log.md`.

## Follow-Ups
- PORT4's 24 drafted entries in #116 wait for the owner's review, then become `historical-user-confirmed`.
