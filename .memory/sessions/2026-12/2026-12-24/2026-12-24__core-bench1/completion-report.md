# Completion report — CORE-BENCH1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Outcome

One speed benchmark for the whole Rust core, and SPIKE1 retired.

- **What it does:** `node tools/core-bench.mjs` builds a base commit and the current tree, runs 630 problems of Equation, Integration and Graphing on both in Chromium, and passes only if every answer is byte-identical, no problem is more than 2% slower and no group more than 1%. How to use it: `benchmarks/core/README.md`.
- **What it runs through:** Equation and Integration use the modules the app ships. `crates/rezanova-bench` holds 13 cases those modules do not export (six CAD and three Gröbner cases from SPIKE1, four of Graphing's exact tier), with pinned answers.
- **It was proved both ways:** the same build against itself passes, and a planted delay is caught, down to 2.9% on one problem.
- **Rules changed** (`AGENTS.md`): a change to `rezanova-bigint`'s kernels, thresholds or representation runs this benchmark instead of the SPIKE1 cases; new switch points use BIGINT3's confirmation-window rule.
- **Removed:** `crates/rezanova-spike`, `tools/spike1`, `benchmarks/spike1/cases.json`. SPIKE1's results stay as history.

## Differences from the approved plan

- **The timing method** (§4 of the plan): the first design failed its own test. Each side now has three copies and counts by its fastest run, on a page with a fine clock; a suspect must be slower in three browsers; a group with many suspects fails at once.
- **JSON:** the crate reads cases with `rezanova-contract` instead of carrying SPIKE1's own reader.
- **20 problems are left out,** not the three first seen: the scan found more over 5 seconds.
- **Finished builds are kept** and used again for the same committed crates.

## Limits

- It measures the SIMD browser build only, in Chromium. That is the build the app loads wherever the browser has SIMD.
- Graphing has four heavy cases and no typed group, because the app does not use its exact tier yet. The numerics and primes crates join when they have code.
- It sees time, not memory use. SPIKE1's peak-memory counter went with it.

## Durable memory files updated

`AGENTS.md`, `.memory/decisions.md`, `.memory/approvals.md`, `.memory/open-questions.md`, `.memory/current-state.md`, `.memory/journal/2026-12/2026-12-24.md`, this dossier, and `docs/architecture/bigint/bigint-roadmap.md`.
