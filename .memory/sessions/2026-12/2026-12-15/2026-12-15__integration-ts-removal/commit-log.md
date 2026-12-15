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
