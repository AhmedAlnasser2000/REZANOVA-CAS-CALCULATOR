# Commit log: PORT1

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

- **G0, scope by execution** (`b0b358a6`): the plan, the measured scope and the records (docs and memory only). One pull request with one commit per gate (user decision 2026-12-03).
- **G1, the foundation:**
  - `crates/rezanova-integration` (layers L0–L3), its 37 tests and the 273 differential vectors;
  - the vector exporter `tools/integration-port/vectors.ts`;
  - the crate's place in `tools/run-rust-core.mjs` and in the crates README;
  - the records.
  
  Committed after the results report to the owner (user rule, 2026-12-03). Commit `8f8a6704`.
- **CI gate (CI-LANES3):** delivered as its own pull request (#50) from `main`, by the owner's decision; it is not part of this branch.
- **G2, the rational decision:**
  - the normalization, Hermite, formal-primitive, LRT and candidate modules, with their tests;
  - the corpus (`tools/integration-port/corpus.json`), the G2 exporter (`vectors-g2.ts`), and the printers shared with G1 (`text.ts`);
  - 119 differential vectors;
  - the records.
  
  Committed after the results report and the owner's OK (2026-12-03). Commit `e64de244`.
- **History of the hashes:**
  - G0–G2 were first committed as `00426c2a`, `78234d9f` and `2b962e38` (authored as Claude).
  - Before ever being pushed, they were re-authored in the owner's name (AUTHORSHIP1 decision) and signed.
  - They were then rebased onto `main` at `e9235671`; the trees are unchanged except for the records' conflict resolution.
  - Before G5, G0–G4 were rebased again onto `main` at `2d667b7c` (INPUT1's #55 and #56), re-signed in the owner's name. Shared lists (workspace members, the runner's 32-bit test list) keep both sides; the records keep both entries. 
  - Before the pull request, with the owner's OK, the branch was rebased once more onto `main` at `51940098` (#57–#59 and the Graphing input-profiles records); only the two append-only logs conflicted, and both sides were kept. The hashes above are the current ones.
- **G3, the verifier and proof format v1:**
  - `verify` and `proof` with their tests;
  - the Integration crate's AUTHORSHIP1 metadata and license header;
  - the records.
  
  Committed after the results report and the owner's OK (2026-12-03). Commit `4969841e`.
- **G4, the readability algebra:**
  - `quadratic`, `sturm`, `realform` and `readable`, with their tests;
  - the corpus coverage test;
  - the records.
  
  Committed after the results report and the owner's OK. Commit `5d0fe4e9`.
- **G5, the boundary, the referee harness and parity:**
  - the kernel's `contract` (with its JSON reader and writer) and `harness` modules, and the boundary crate `rezanova-integration-wasm` (raw exports; `rint_vectors` only in harness builds);
  - the records adapter `src/lib/calculus/new-integration/rust-records.ts` with its unit test, the exporter `tools/integration-port/records.ts`, and the WebAssembly check `tools/integration-port/wasm-parity.mjs`;
  - the corpus widened to 178 cases, the regenerated G2 vectors, `records.tsv` and its pinned digest;
  - the crate's place in `tools/run-rust-core.mjs`, `tools/wasm-builds.mjs`, the policy's boundary list, AGENTS.md and the crates README;
  - the records.
  
  Committed after the results report and the owner's OK.
- **Merged:** the owner squash-merged PR #60 into `main` as `3fb17e07` (2026-12-03). The gate commits above stay readable in the pull request. The merge run found one broken test (kernel isolation), fixed by CI-LANES4.
