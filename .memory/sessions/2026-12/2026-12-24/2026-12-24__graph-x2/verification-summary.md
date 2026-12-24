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

## Hand-over records (2026-12-24)

- The hand-over study ran in the prototype only (outside git): native, Chrome 159.0.8154.112 and Firefox 159.0 (SIMD build), 18 stress tests and 14 typed inputs, every isolation result checked in every engine (`x2-handover-results.md`).
- The run was planned with an expected cost and a cutoff per part (native about 4 min, 400 s per case; browsers about 6 min each, 900 s per case). Native took 4 min, Chrome 5.5 min, Firefox 7 min. Peak memory 0.22 GB native, 245 MB in the browser.
- Before commit: `npm run test:memory-protocol` with Node 26 (41 validator tests, protocol validation, journal coverage) passes; `git diff --check` is clean. No code changed.

## Numerics answer records (2026-12-24)

- The step times ran in the prototype only (outside git): native 14.7 s and 0.12 GB peak; Chrome 159.0.8154.112, 33 s and 117 MB (expected about 15 s and 40 s, cutoff 180 s). The cover figures come from the benchmark's earlier runs, unchanged.
- Before commit: `npm run test:memory-protocol` with Node 26 and `git diff --check` (results in the pull request).
