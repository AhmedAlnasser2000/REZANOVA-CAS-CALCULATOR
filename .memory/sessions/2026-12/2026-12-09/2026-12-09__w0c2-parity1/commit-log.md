# Commit log — W0C-2 PARITY1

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

Branch `claude/w0c2-parity1`, made new from `main` at `0493bc18` (after W0C-1 PORT4, #93).

1. `cdec982a` 1/5: the plan and its decisions.
2. `17cca1a3` 2/5: the page's reading, on both engines.
3. `130a05e2` 3/5: the Equation page answers with Rust.
4. `6e8a1b3c` 4/5: the TypeScript Equation engine retired.
5. `f2f0fb45` 5/5: the slow runs re-keyed, the parity report and the records.
6. `70500c42` 5/5 (cont.): the verification summary, after the last lanes and mutation check.
7. `c6ea41a6` the seam-impact scripts build the modules they need (CI's seam-impact step runs before any module is built).
8. `bc2c625b` the golden step's history, corrected in the spec (red on `main` from #91, not #90).

Merged by the user on 2026-12-10 as one squash commit, `f339daac` (#94); the branch's commit IDs above stay on `claude/w0c2-parity1` while it exists.

The mutation checks ran in the working tree, one at a time; each mutated file was restored (from a backup copy where the file had uncommitted changes) and checked clean before the next, so no commit holds a mutated file. One pull request.
