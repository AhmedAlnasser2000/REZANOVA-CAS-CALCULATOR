# NUMERICS N1: commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: readers of the literature (subagents of the same session)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-6
- committed_by_agent_family: opus-5.6
- attribution_basis: live

## Commits

On branch `claude/numerics-n1`, made from `claude/numerics-n0` at `f1183ab7`. The session commits and pushes to it freely and asks before its pull request (owner, 2026-12-24).

- Records: the request to the bigint session, the handoff for the outside review, the review checked, the readers' reports and the list of papers.
- The specification and the owner's decisions.
- The type `Dyadic`, its costs and its tests (native, both digit sizes). The golden cases and the proofs follow, so `tools/proofs-check.mjs` does not pass on this branch yet.
- 906 golden cases for the exact numbers, with answers and work counts from a separate Python program (`golden-cases.py.txt`).
- Records: Graphing's package, the block count on its polynomials, and the fourth reader's report.
- Proofs, first part: the facts assumed about bigint, the references for every operation and their tests.
- **Integration's G2b question** (2026-12-24, through the owner): its needs and our answer are in `integration-g2b.md`. Item 1 (balls) is gate N2; item 2 (rounded numbers without a radius) goes to the owner in N2's specification.
