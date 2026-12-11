# Commit log — W1b the Equation benchmark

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

Branch `claude/w1b-benchmark`, made from `main` at `65f476a4` (the W1a close-out, #99).

1. `b119e850` 1/n: the decisions before building.
2. `e60f26a4` 2/n: the old benchmark dropped; the case format, harness and cross-check.
3. `dddd67a5` 3/n: the sample's review, and a machine-readable harness report.
4. `6778860e` 4/n: the format settled on the sample.
5. `fdf337ae` 5/n: the 304 cases and their first grades.
6. `9905fafb` 6/n: CI wiring, the WebAssembly check and the weekly lane.
7. `a3e072dc` 7/n: the benchmark report.
8. `9563d35f` 8/n: 40 adversarial cases and the full cross-check.
9. `e29cf06a` Python bytecode ignored (`__pycache__/`, committed by mistake and removed).
10. `d272a86a` 9/n: the 344 grades pinned, and the first fail found.
11. `2554d68e` 10/n: the whole-set review record.
12. `56bf14ae` 11/n: approved by the user; the `proposed` markers removed, the report's cross-check section, the results and the records.
13. `178193a0` 11/n (cont.): the final report, from the whole run with the weekly lane.
14. `53573a84` 12/n: the verification summary and the mutation checks.
15. `fba35b03` 12/n (cont.): this log's hashes.
16. 13/n: W1 ends with this part; W1c not built, the olympiad set lost (user, 2026-12-11).

The mutation checks ran in the working tree, one at a time; each file was restored and checked clean before the next, so no commit holds a mutated file. The case-writing scripts live in the agent's scratchpad and are not committed; `cases.jsonl` is the record.
