# Commit log — GRAPH-KERNEL1 K1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- committed_by_agent: claude
- committed_by_agent_model: claude-fable-5-2
- committed_by_agent_family: fable-5.2
- attribution_basis: live

## Commits

Authored in the user's name with Claude as co-author, in the agent's own worktree. Three pull requests; one commit per gate, each after its results are reported and the user approves; the user merges.

### K1a, branch `claude/graph-k1a`, from `main` `26a9fc5b`

- The colour fix of GRAPH-MOTION1: one commit (approved with K1's plan).
- G1, crates and wiring: one commit.
- G2, exact rationals: one commit.

Merged by the user as #92 (`42448c3b`).

### K1b, branch `claude/graph-k1b`, from `main` `42448c3b`

- G3, exact directed rounding: one commit, approved by the user on its results (2026-12-10: "you can commit"). Amended once before any push, on the user's decision the same day, to correct where the rounding rule comes from (Kashiwagi 2014); the code is unchanged.
- G4, intervals and decorations: one commit, approved by the user on its results (2026-12-10: "you can commit G4").
- G5, the tape, the evaluator, lists and shortening: one commit, approved by the user on its results (2026-12-10: "Yes for all").

Pushed and opened as pull request #96 on the user's word (2026-12-10), after main was merged into the branch on his instruction ("resolve conflicts beforehand"); the two conflicts were in append-only records and both sides are kept.

Merged by the user as #96 (`2d76e098`) on 2026-12-10. Its `ci-linux` had failed in one unit test of today's TypeScript analysis, by timing (a limit of 500 ms on the real clock, on a busy machine); the fix is its own pull request, #97 (a fixed clock in ten test calls).

### K1c, branch `claude/graph-k1c`, started again from `main` at `2d76e098` (the same tree as K1b's tip)

- G6, the WebAssembly boundary: one commit, approved by the user on its results (2026-12-10: "Yes you are allowed").
- G7a, the corpus and parity with today's evaluator, with the constant rule: one commit, approved by the user on its results (2026-12-10: "Yes"), after the correction of the example first given for the rule. Not pushed.
- G8, exact typed numbers inside operations: one commit, approved by the user on its results in the planning round that followed (2026-12-10: "Commit G8 now"). Not pushed. Order of work: G8 was built after G7a. The gates after it are G9 (exact on the cell) and G10 (the benchmark, named G7b until 2026-12-10); from G9 on the numbers follow the order of work (user).
- G9, exact on the cell: one commit, approved by the user on its results (2026-12-10: "yes commit G9"). Not pushed. On his instruction G10 is not started after it.
- G10, the fast paths and first figures, with K1's closing records (the completion report's last sections, the manual verification checklist): one commit, approved by the user on its results (2026-12-11: "yes accept the miss and commit G10"). With it K1's exit criteria are met, and on his word of the same message the branch is pushed and pull request K1c opened; he merges.
