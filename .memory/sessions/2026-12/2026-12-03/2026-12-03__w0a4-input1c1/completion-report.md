# Completion report — W0A-4 INPUT1 part 4c-1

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

## Outcome

- **Decisions (user, 2026-12-03):** 4c in two pull requests; seam 1 through the TypeScript engine's expression store, enforced by a tool and a pinned report (no CI job), with a strict explanation rule (a rule's switch or fix must close the difference). The user follows the roadmap rather than hurrying the UI.
- **New:** `crates/rezanova-input/src/contract/` (our own JSON writer and strict reader; `rows_from_json`, `bound_json`, `bind_json`, `rows_json`), `crates/rezanova-input-wasm/` (raw exports `ri_alloc`, `ri_free`, `ri_bind`, `ri_out_ptr`, `ri_out_len`, `ri_version`, `ri_max_depth`), `tools/input-wasm-check.mjs`, `crates/rezanova-input/tests/contract.rs` and `tests/data/corpus-contract.txt`.
- **Wiring:** the workspace members; the policy's boundary crates (`UNSAFE_ALLOWED`, its comment, `AGENTS.md`, `crates/README.md`); `tools/run-rust-core.mjs` (the WebAssembly builds, the 32-bit tests, the module check for both builds).
- **Taken while building, for the user to confirm** (spec §14): UTF-16 positions; two named, versioned contracts with a strict reader; a fixed key order; stable ids; a `std` boundary crate with `ri_max_depth`; a verbose output; the TypeScript decoder with 4c-2.
- **Records:** the INPUT1 spec (§1, §2, §10, new §14), the roadmap, memory, the 4b-2b commit log's missing merge commit; `rezanova-input`'s crate doc no longer mentions the deleted `read-in-4b-2`.
