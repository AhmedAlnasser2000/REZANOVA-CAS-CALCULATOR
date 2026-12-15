# CRATES-BIGINT1 completion report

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
- Make `rezanova-bigint` ready for crates.io under the Apache License 2.0; the owner publishes it himself (owner, 2026-12-14). No new release or tag (no v0.4.0 for now).
- Gate label: backend. The owner settled six choices one at a time (`.memory/decisions.md`, CRATES-BIGINT1), approved the plan and asked for this branch and its pull request. Nothing merges or publishes until he does.

## What Changed
- `crates/rezanova-bigint/Cargo.toml`: version 0.1.0, `publish = ["crates-io"]` (the workspace default stays `false` for the other twelve crates), description, keywords, categories, `rust-version = "1.88"`, `readme` and `include`.
- `crates/rezanova-bigint/README.md` (new): the crate's public documentation and docs.rs front page (`#![doc = include_str!("../README.md")]`), with an example run as a doctest.
- `crates/rezanova-bigint/LICENSE` (a copy of the root one) and `NOTICE` (new, without ITF1788's part, which belongs to the graph crate's test file).
- Public doc lines without gate names or decision notes: the crate docs (`lib.rs`, now the README plus a plain comment), `cost`'s module docs, `EuclidStop`, `BigInt::ext_gcd_until` and `BigInt::to_f64_scaled`. Comments on internal code are unchanged.
- `tools/license-headers-core.mjs` and its test: a crate's `LICENSE` must equal the root one (line endings aside), and a published crate must ship `LICENSE` and `NOTICE`.
- `.github/workflows/ci.yml`: the `rust-core` job installs Rust 1.88 and runs `cargo +1.88.0 test -p rezanova-bigint`.
- `crates/README.md` and `CHANGELOG.md` (Unreleased).

## Verification
- See `verification-summary.md`.

## Commits
- See `commit-log.md`.

## Follow-Ups
- The owner merges the pull request, then runs `cargo publish -p rezanova-bigint` from `crates/`, signed in to his own crates.io account. A published version can be yanked but never deleted.
- A new Zenodo version of the source is a separate step, on his yes.

## Publication check · 2026-12-15 (backend, pass)
- [agent: codex | model: gpt-6-astra | agent_family: astra | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: codex | recorded_by_agent_model: gpt-6-astra | recorded_by_agent_family: astra | verified_by_agent: codex | verified_by_agent_model: gpt-6-astra | verified_by_agent_family: astra | attribution_basis: mixed] Ahmed published `rezanova-bigint` 0.1.0. Codex verified publication. The remaining GitHub and Zenodo release decisions are separate.
