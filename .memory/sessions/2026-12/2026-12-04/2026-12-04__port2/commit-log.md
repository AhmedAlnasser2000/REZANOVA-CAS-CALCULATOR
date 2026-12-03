# Commit log: PORT2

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

One pull request at the end, one commit per gate (owner decision, 2026-12-04). Branch `claude/integration-port2` from `main` at `9c36d2e4`. Authored in the owner's name, with Claude as co-author, and signed.

- **G0, scope by execution:**
  - the plan (`docs/architecture/calculus/integration-port2-spec.md`) and the measured scope;
  - the roadmap's PORT1, PORT2 and PORT3 rows;
  - CI-LANES4's CI results and the slow-cases decision;
  - the records.

  Docs and memory only. Committed after the results report and the owner's OK. Commit `09aaa9d3`.
- **G1, the exponential field and normalization:**
  - `differential`, `admission`, `execution_input`, and the generalized `normalize` (with `basis` and `classify`), with their tests;
  - the harness's `exp` replay and the WebAssembly harness kinds 3 and 4;
  - the exponential corpus (`corpus-exponential.json`), the exporter `vectors-exp-g1.ts` and its text forms, `exp-g1.tsv` and `exp-laws.tsv`;
  - the records digest re-pinned (usage only);
  - the records.

  Committed after the results report and the owner's OK.
