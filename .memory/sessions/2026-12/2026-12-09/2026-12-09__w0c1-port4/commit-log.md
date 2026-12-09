# Commit log — W0C-1 PORT4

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

Branch `claude/w0c1-port4`, made new from `main` at `af038d6f` (after PORT3, #89, and Integration's PORT4 G0–G1, #90); it holds only W0C-1 PORT4's commits.

1. `fd51e367` 1/5: the slow runs' plan, PORT4's records, certified system points (with the correctly rounded floats and the `vectors` profile).
2. `23eaccd8` 2/5: the leaves (CAD, parameter leaves, zero-dimensional systems, the real restriction), with 55 leaf cases.
3. `b6206c13` 3/5: the routing cycle, the full router and every verifier; certified points in the document; the union fix in both engines; TypeScript's suites.
4. `a0d47f78` 4/5: every route's vectors (group 8, the seeded systems), the sticky stop, refusals where TypeScript stopped.
5. `bacc8075` 4/5 (cont.): the slow file checked once (both digit sizes, both WebAssembly builds), its pins, then parked.
6. 5/5: two cases from the mutation checks, spec §9, §10 and §14, and the records.

The mutation checks ran in the working tree, one at a time, with a backup of the file. Each was reverted before the next and checked against the backup, so no commit holds a mutated file. One pull request.
