# LICENSE-APACHE1 completion report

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
- Move REZANOVA from the MIT License to the Apache License 2.0 alone (owner decisions, 2026-12-13; `.memory/decisions.md`), so that every redistribution carries the author's notice, while keeping MIT-level freedom. Past releases (v0.3.0 and earlier) stay MIT.
- The owner settled five choices and approved the whole plan, then approved preparing this branch and its pull request. Nothing merges until he merges it.

## What Changed
- `LICENSE`: the official Apache-2.0 text, byte for byte (the same SHA-256 as apache.org's `LICENSE-2.0.txt` and ITF1788's copy).
- `NOTICE` (new): REZANOVA CAS, his copyright and a line of credit, then ITF1788's NOTICE unchanged. `.gitattributes` marks it so its "=======" underline is not taken for a merge-conflict marker.
- Headers: 232 MIT headers swapped (4 of them also gained the missing copyright line), and the two header lines added to 2,404 code files (below a shebang or a first-line `@vitest-environment` comment where present).
- Manifests: `crates/Cargo.toml` (the workspace's 13 crates), `src-tauri/Cargo.toml`, `package.json`, `package-lock.json` (the root package only).
- `CITATION.cff`: `license: Apache-2.0` and his ORCID iD.
- README (the summary line, the license section and the line on past releases), `TRADEMARK.md` (Apache wording and the new "The logo and artwork" section), `CONTRIBUTING.md` (contributions under Apache 2.0 by its section 5), `CHANGELOG.md` (Unreleased).
- Website: the footer in English and Arabic, `ASSETS.md` (the license line and a pointer to the art section), `THIRD-PARTY-LICENSE.txt` (the notice and the Apache text).
- ITF1788's README, `docs/release/release-process.md` (release wording) and `docs/pillars/build-identity.md` (current-facing lines that said MIT).
- The check: `tools/license-headers-core.mjs`, `tools/validate-license-headers.mjs` and its test; `npm run test:license-headers` in `test:gate`, both workflows and `STATIC_GATE_COMMANDS`; AGENTS.md's "License Header Policy".
- Left as records: `.memory/` history, the past release checklists, the outside-review handoffs already sent, `website/src/data/history.json`, the Tabler icons (MIT), the fonts (OFL) and ITF1788's own files.

## Verification
- See `verification-summary.md`.

## Commits
- See `commit-log.md`.

## Follow-Ups
- Each on its own yes from the owner: a new release, a new Zenodo version, `rezanova-bigint` on crates.io (he publishes it himself). Patreon funding (`FUNDING.yml`) is on hold.
