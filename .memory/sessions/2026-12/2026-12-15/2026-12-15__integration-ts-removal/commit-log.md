# INTEGRATION-TS-REMOVAL commit log

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/integration-ts-removal`, from `main` at `51861952`, tagged `pre-integration-ts-removal`)

1. C0, Integration PORT4 records: PORT4 closed (#118 merged G16–G17), and INTEGRATION-TS-REMOVAL planned (owner decisions, 2026-12-15; spec `docs/architecture/calculus/integration-ts-removal-spec.md`).
2. G1, the couplings cut: the printer's integration test checks exact values with its own BigInt evaluator (12 points) instead of the kernel's rational functions; the integration and exponential presentation tests take their documents from Rust; `tools/website-examples.ts` runs Rust for Integration and the website's examples are regenerated (Integration's text unchanged, Equation's "Nested radicals" interval refreshed by its own engine, owner decision).
3. G2, the engine and everything only it needed, deleted at once so every commit builds: `src/lib/symbolic-engine/integration/` (the engine and its tests), the 13 referee modules of `src/lib/calculus/new-integration/` with their 8 tests and the 2 isolation tests, the TypeScript tools, converters and corpora of `tools/integration-port/` (`wasm-parity.mjs` stays), the integration-heavy and slow-cases lanes (`tools/integration-heavy-*`, both Vitest configs, the `ci.yml` job, the release step, `integration-slow.yml`, the npm scripts); edited: `types.ts` (the referee's limits), `vitest.config.ts`, the CI-gate validator and its tests, the compartments manifest and its validator's fixtures, the printer-migration registry and its accepted baseline (lowered; missing floors are zero), the seam-impact registry, `eslint-suppressions.json`. 782 files deleted (67,400 lines).
4. G3, records and the report: AGENTS.md (the Integration rule: Rust's frozen vectors, canonical records and proofs are the reference, the TypeScript engine at the tag `pre-integration-ts-removal`; the test-file rule without the removed path), `crates/README.md` (one note on the removed tools; Rust's doc comments naming them stay as provenance), the roadmap row, the spec's status and results, the current state, the journal, this dossier's completion report and verification summary.
