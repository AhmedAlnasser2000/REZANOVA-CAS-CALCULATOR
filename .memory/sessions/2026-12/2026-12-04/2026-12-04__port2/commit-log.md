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

  Committed after the results report and the owner's OK. Commit `493c93d9`.
- **Before G2:** the session's scratch area was cleared, which removed the worktree folder and its ignored `.task_tmp/` scripts. The branch and its commits were safe in the repository. `git worktree prune` removed the missing folders' entries, and the worktree was re-added for `claude/integration-port2`.
- **G2a, Hermite reduction in t and the residues:**
  - `exp_hermite` and `exp_residue`, with their tests;
  - the harness's G2 replay and the WebAssembly harness kind 5;
  - the exporter `vectors-exp-g2.ts`, the shared `lowered-text.ts`, `text.ts`'s new forms, and `exp-g2.tsv`;
  - the records.

  Committed once complete and verified, without a report: the owner's decision for this gate only. Commit `0dddbb73`.
- **G2b, the Laurent part through the Risch equation, and the candidate:**
  - `rde`, `exp_sum` and `exp_decision`, with their tests;
  - G2a's `log_term` taking its weight as input;
  - the exporter's and harness's candidate fields, and the regenerated `exp-g2.tsv`;
  - the stop sweeps, the corpus laws and the records.

  Committed after the results report and the owner's OK. Commit `1c025ebf`.
- **G3a, verification and proof kind 2 for exponential answers:**
  - `exp_primitive` (moved from `exp_decision`, with `certify_log_term`), `exp_verify` with `check.rs`, and `proof/exp.rs`;
  - the new wire forms;
  - `tests/proof_exp.rs` and the stop sweeps;
  - the records.

  Committed once complete and verified, without a report: the owner's decision for G3. Commit `3734e70f`.
- **G3b, non-elementarity certificates and proof kinds 3 and 4:**
  - `exp_certificate` with `check.rs`, and `proof/negative.rs`;
  - the shared condition codec and the Q(x)[z] wire form;
  - `rde` keeping its evidence, and `exp_residue` exposing the resultant's inputs;
  - `check_log_term` shared;
  - `tests/proof_negative.rs`, the stop sweeps and the records.

  Committed after the results report and the owner's OK. Commit `96442dbb`.
- **After G4's report:** the session's scratch area was cleared again, removing the worktree with G4's uncommitted work. G4 was replayed from its scripted changes onto a durable worktree at `~/.cache/rezanova-worktrees/port2`.
- **G4, the readability algebra for exponential answers:**
  - `readable_exp` with its tests;
  - `readable.rs` refactored (`log_groups`, `check_groups`, `Positivity`);
  - `sturm::positive_on_half_line`;
  - `tests/readable_exp.rs`, the stop sweeps and the records.

  Committed after the results report and the owner's OK. Commit `67acbf3b`.
- **G5a, the contract, records and parity for exponential results:**
  - `rust-records.ts` (exponential records and their projection) with its test;
  - the shared `referee.ts`, `records.ts` and `records-exp.ts`;
  - `contract/exp.rs` and `replay_rational` for cancelling exponentials;
  - `records-exp.tsv`, the regenerated `records.tsv`, the re-pinned `records-digest.txt`;
  - `wasm-parity.mjs`, the contract and records tests, and the records.

  Committed once verified, without a report: the owner's decision for G5. Commit `44c62623`.
- **G5b, the widened corpus, budgets, timings and the parity report:**
  - `corpus-exponential.json` (+22 cases);
  - the regenerated `exp-g1.tsv`, `exp-g2.tsv` and `records-exp.tsv`, and the re-pinned digest;
  - the updated pinned counts;
  - `wasm-parity.mjs`'s exponential-atom check;
  - the parity report and the records.

  Committed after the results report and the owner's OK. The PR is not pushed: the owner will explain the repository's changes first.
