# Commit log — W1a housekeeping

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

Branch `claude/w1a-housekeeping`, made from `main` at `49d87c6e` (the Wave 0 close-out, #95).

1. `650998a3` 1/n: W1's specification and decisions.
2. `2592463f` 2/n: the nested-absolute-value bug fixed in the verifier.
3. `89147117` 3/n: `unconfirmed` deleted, the TypeScript side.
4. `22d056ab` 2/n (cont.): the one-point interval found at no extra work.
5. `086dfca8` 3/n (cont.): `unconfirmed` deleted, the Rust side.
6. `f794c4e4` 4/n: the records, and the reader test written for clippy.
7. `a05bf3cb` 4/n (cont.): the verification summary and the mutation checks.
8. `eb10f914` merge of `main` (two Graphing PRs, #96 and #97); the record conflicts kept both sides.
9. `8154d2db` `test:feature-probes` builds the Equation module (CI's seam-impact step). Pushed about two minutes after the user merged the PR at `eb10f914`, so it was not in the merge.

Merged by the user as #98 (squash `eb3aa59c`, 2026-12-10). The ninth commit is ported to `main` on branch `claude/w1a-closeout` with these records.

The mutation checks ran in the working tree, one at a time; each file was restored and checked clean before the next, so no commit holds a mutated file. One pull request, squash-merged by the user.
