# RUST-CI-PERFORMANCE1 verification · 2026-12-19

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

## Handoff
- Codex's planning handoff (`completion-report.md`, this folder) was taken over by Claude on 2026-12-19 at the
  owner's word ("You, now, before 9A"; "forget codex, you now only"). Its records were uncommitted in the main folder
  on the merged `codex/guide-reference1`; they were carried to `claude/rust-ci-performance1` (from main `c77c4b2e0`)
  with main's later entries kept. The copies in the main folder were left for the owner.
- Main requires Node 26 (#136): the pinned one was installed by `node tools/install-node.mjs` into
  `~/.cache/rezanova-node`, outside the repository.

## backend
- **G1:** `npm run test:rust-core -- --all --print-scope`: 43 steps, as the handoff counted, plus CI's Rust 1.88 test
  of `rezanova-bigint`.
- **G2 measurement** (owner: optimized only), `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release-like `vectors`
  profile with debug assertions and overflow checks:
  - 64-bit digits: build 68.5 s, tests 273.0 s; 541 passed, 0 failed, 24 ignored.
  - 32-bit digits: build 68.0 s, tests 334.4 s; 541 passed, 0 failed, 24 ignored.
  - No doc tests in either crate; no `cfg` on the build profile in either crate.
  - A first run that began with the unoptimized build was stopped at the owner's word before any result.
- **G2 change:** `node --test tools/rust-core-scope.test.mjs tools/rust-core-policy.test.mjs`: 14 pass (one new).
  `--all --print-scope`: 45 steps. The scoped plan for a change to `crates/rezanova-integration/` runs its two
  optimized steps, clippy and its WebAssembly checks, and skips both unoptimized test steps; for a change to
  `crates/rezanova-bigint/` the unoptimized steps name every other crate and Integration runs optimized.
  `cargo test --workspace --exclude rezanova-integration --exclude rezanova-integration-wasm --no-run` builds, with
  no Integration test binary. ESLint on the three changed files: clean.

- **G3:** `node tools/run-rust-core.mjs --all --print-scope` equals G2's listing apart from the new `gate tests` step
  (same order and arguments); the four `--part` listings (13, 5, 14 and 14 steps) together equal it, each step once;
  `--part wasm` is refused. `node --test` of the scope, policy and gate tests: 20 pass. `npm run test:ci-gate-alignment`:
  64 pass. `bash tools/run-zizmor.sh` (offline, its own pinned environment in the scratch folder): no findings.
  ESLint on the six tool files: clean. The workers have not run on GitHub yet (owner: only at the end).

## Not checked yet
- The whole `--all` run, the four workers on GitHub and CI's own times: the final pull request's CI (G6).
