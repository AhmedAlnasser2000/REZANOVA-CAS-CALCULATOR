# Verification summary — W0A-8 CONSTANT1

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

## Checks

- **Rust:**
  - `cargo test -p rezanova-input`, every suite passing:
    - `tests/constants.rs` (9), with every fix and switch re-bound;
    - the parser's constant forms in `tests/declarations.rs`;
    - the meaning field's UTF-16 positions in `tests/contract.rs`;
    - `constant` rows in the sweeps;
  - `cargo test -p rezanova-input-wasm`;
  - `tools/input-wasm-check.mjs` on the plain build: 1,540 corpus rows bind as native, the meanings document reads.
- **Seam 1:** `npm run report:input-seam1` gives 1,397 same, 110 unread, 9 explained, 11 new-only, 13 today-only, 0 unexplained. The only change is the report's "contract version 2" line, updated with `npm run update:input-seam1`.
- **Unit:** 15 vitest tests in `src/lib/mathlive-ext`.
- **Playwright:** 31 checks on the prototype, 7 of them on `constant` rows, plus marks following a moved field and a model check of the meaning field.
- **The published page:** in claude.ai's viewer it binds "Diode with q and k", with both slots, both Constants chips and no problems.
- **Mutation checks:** 6, each caught (W0A-8 spec §5).
- **Gates:** `tsc -b`, ESLint, `test:file-sizes`, `test:ci-gate-alignment`, `test:memory-protocol`, `test:app-identity` and `test:rust-core` (Node 24).
- **Not run:** Integration tests (the user's standing instruction) and Notebook's (user). No app code changed outside the unwired package.
