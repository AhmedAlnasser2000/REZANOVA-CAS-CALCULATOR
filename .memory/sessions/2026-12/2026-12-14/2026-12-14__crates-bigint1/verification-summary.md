# CRATES-BIGINT1 verification summary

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
- commit_hash: recorded in the pull request (a commit cannot hold its own hash)

## Scope
- `rezanova-bigint`'s manifest, README, license files and public docs; the license-file check; one CI step.

## Commands
- `cargo publish -p rezanova-bigint --dry-run` in `crates/`: 48 files (source, tests, README, LICENSE, NOTICE), 316.5 KiB (82.8 KiB compressed); verified and stopped before upload. The name was free on crates.io when checked (2026-12-13).
- Pinned Rust 1.100.1: `cargo fmt --all --check`; clippy with `-D warnings` for 64-bit digits, 32-bit digits (`rezanova-bigint/limb32`) and wasm32 over the workspace; `cargo test -p rezanova-bigint` with both digit sizes, including the README's doctest; `RUSTDOCFLAGS="-D warnings" cargo doc -p rezanova-bigint --no-deps`. The generated docs' public pages name no gate or decision.
- Rust 1.88.0: `cargo +1.88.0 test -p rezanova-bigint` passes (the new CI step); Rust 1.85.0 fails on let chains, so 1.88 is the lowest version that works.
- `no_std`: the crate builds for `thumbv7em-none-eabihf`, a target with no standard library, with both digit sizes; it needs `alloc`.
- `node --test tools/validate-license-headers.test.mjs` (9 of 9) and `node tools/validate-license-headers.mjs`; a planted change to the crate's `LICENSE` fails it.
- `test:ci-gate-alignment`, `tools/rust-core-policy` (test and check), `test:file-sizes`, `test:memory-protocol`, run directly with Node 22.
- Not run here: the rest of `npm run test:rust-core -- --all` (the optimized vector lanes, the WebAssembly and harness builds and the BigInt comparison) and the npm-based suites; CI runs them. The changes to bigint's sources are documentation only, but they change the binder's, Equation's and Integration's build identities (FNV hashes over these sources); only the identities' pattern is checked since LICENSE-APACHE1.

## Publication check · 2026-12-15 (backend, pass)
- [agent: codex | model: gpt-6-astra | agent_family: astra | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: codex | recorded_by_agent_model: gpt-6-astra | recorded_by_agent_family: astra | verified_by_agent: codex | verified_by_agent_model: gpt-6-astra | verified_by_agent_family: astra | attribution_basis: mixed] The local dry run at `4c1549953` packaged and built 48 files. After Ahmed published, the [registry](https://crates.io/api/v1/crates/rezanova-bigint/0.1.0) reported Apache-2.0, Rust 1.88 and an active version. The registry, downloaded archive and dry run all matched SHA-256 `a86dc8b7d44866bbfd39071678b4a1b68a7873542b64e714c8fa3bfdefd6e602`. [Versioned documentation](https://docs.rs/rezanova-bigint/0.1.0/rezanova_bigint/) returned HTTP 200 with rustdoc HTML.
