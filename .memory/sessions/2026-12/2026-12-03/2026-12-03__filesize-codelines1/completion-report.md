# Completion report: FILESIZE-CODELINES1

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
- Gate label: backend (repository tooling and policy; no app or kernel code)

## Outcome

- **The rule** (user decisions 2026-12-02 and 2026-12-03): caps count code lines only.
  - The default is 1,300 code lines for production files and 1,500 for tests, for TypeScript in `src/` and Rust in `crates/`.
  - Comments (including JSDoc, JSX comments and Rust doc comments) and blank lines never count. A line holding code and a trailing comment counts once; string and template contents are code.
- **`tools/file-sizes-core.mjs`:**
  - `countCodeLines` counts with TypeScript's own parser (token lines, skipping JSDoc nodes and empty JSX expressions) and a small Rust lexer (line, doc and nested block comments; strings, raw and byte strings; char literals versus lifetimes).
  - Validation parses only files whose total line count is above their cap, so the whole gate runs in under half a second.
  - The error reports code lines and the total.
- **Frozen entries:** `FROZEN_BASELINE_ENTRIES` keeps `src/AppMain.tsx`, `src/AppMain.ui.test.tsx`, `src/lib/guide/content/selectors.ts` and `src/app/logic/appFlowHandlers.ts` at their caps (3,304, 2,539, 2,498, 1,342) until the user discusses them. `--update-baseline` skips them while their files exist.
- **Baseline:** `src/types/calculator/runtime-types.ts` left the baseline. Its cap of 1,299 is at or below the new default, which the loader rejects; its effective cap is now 1,300, and it has 1,244 code lines. Nothing was lowered.
- **Policy:** `AGENTS.md` (File-Size Ratchet Policy and the native-core Rust line) and `crates/README.md` state the new rule, including "do not park code in comments to get under a cap".

## Handoff

- **The frozen entries** wait for the user's discussion.
- **Durable memory updated:** this dossier, the 2026-12-03 journal, `.memory/decisions.md`, and the roadmap's FILESIZE-CODELINES1 row.
