# Commit log — PRIMES1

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

On branch `claude/happy-gates-m65ahp`, made from `origin/main` `1aa2f50d`, on the owner's word ("Commit and PR now", 2026-12-24):

1. `0387ce18` — PRIMES1 P0: the foundations of rezanova-primes (Tasks 1–4, the policy and CI wiring, the approved spec, and the golden test's include path so that P0 passes the scope guard alone).
2. The commit that adds this file — PRIMES1 P1: machine words (Tasks 5–11, the final review's fixes, the latent fix, and the gate's records).

## How they were made

The work was built as 34 task, fix and checkpoint commits on a working branch, each pushed as a backup to `claude/happy-gates-m65ahp` at the owner's request (last backup `0df55629`). At delivery the two commits were built directly on today's `main` from those trees: the P0 tree is the Task 4 state plus the spec and the include fix, and the P1 tree's crate code, tests, golden files, check script and spec are byte-identical to the reviewed `0df55629`. The shared files (`AGENTS.md`, `crates/Cargo.toml`, `crates/Cargo.lock`, `crates/README.md`, `tools/rust-core-*.mjs`) keep main's lines and add the primes entries. The branch was then pushed with force-with-lease over the backup history, which the owner approved for the squash.
