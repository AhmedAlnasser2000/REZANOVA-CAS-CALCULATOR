# Verification summary — GRAPH X2 records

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
- attribution_basis: live

## Gate (backend, records only)

- `npm run test:memory-protocol` steps run with Node 26: the validators' 40 unit tests, `validate-memory-protocol.mjs` and `validate-journal-coverage.mjs` pass.
- `git diff --check` is clean.
- No code changed. The benchmark's evidence (native, Chrome 159, Firefox 159; every isolation result checked by sign change and disjointness in the browser, and by a PmV count or a gap certificate natively) is summarised in `x2-benchmark-results.md`. The raw results stay local in `.task_tmp/graph-x2/x2-bench/results/`.
