# Commit log — DEPS-SECURITY1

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## Commits

Authored in the user's name with Claude as co-author (AUTHORSHIP1). One commit per gate (user decision); branch `claude/deps-security1` from `origin/main` `484e0f1b`.

- Gate 1: Tiptap 3.35.1 and `prosemirror-view` 1.44.0, `eef7c368` (earlier `91458ac6` on `51940098`; first written as `3c3da695`).
- Gate 2: `zip` 9.9.0 with the zip 3 package fixture and its import and byte-exact export tests, `ea17473b` (earlier `ea8be6ac`).
- Gate 3: `zod` 4.6.7, `0cbb4b98` (earlier `75a3a714`).
- Gate 4: Tauri 2.13.0 with its plugins and npm packages, `3486419e` (earlier `a199f6af`).
- Gate 5: the export freeze fix and its source-check guard, `b8ed8dfa` (earlier `eae9207e`).
- Gate 6: the desktop crate's tests in CI (this commit; earlier `61670259`).

Pull request #62 opened 2026-12-03 with the six gates on `51940098`. GitHub reported conflicts with `main` (`3fb17e07`, `8fc5710a`) in two append-only logs, so its CI could not run. The user had the branch rebased onto `8fc5710a` (both sides kept in `.memory/decisions.md` and the 2026-12-03 journal; every other file's change identical, checked with `git range-diff`) and force-pushed, so that both squash and rebase merging stay available. The user merges.
