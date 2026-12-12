# W2e commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/w2-next-gate`, restarted from `main` at `8f0ff82e` after W2d's merge)

0. `db5953ce` 0/n: W2d's close-out (#110 merged; the weekly lane's re-run passed); decisions 57–61 and spec §8 (W2e becomes polynomial systems, scoped by Gate 0 on a public stress suite); the probe (`probe.md`).
1. `2840f6c3` 1/n: the suite's tooling. `tools/equation-benchmark/families.mjs` generates the classic families (Katsura, Cyclic, Eco, Noon, Reimer, Chandra) from their definitions. Cases gain a `count` field (validator), and the benchmark harness fails a counted case whose finite answer has another number of points. `crosscheck.py` gains Singular and msolve backends and a `--tools` option.
2. `91b1db61` 2/n: the generator gains a small expression parser and the five application systems listed with counts in PolynomialTestSystems.jl (MIT; boon, heart, ipp, d1, bacillus), each cited to its original paper (decision 58 as the user kept it: equations only from MIT listings or papers the user brings); 19 letters for unknowns; `crosscheck.py` reads msolve's plain fractions (its linear form) as well as dyadic bounds.
3. `8a590930` 3/n: the suite (decisions 58a, 62–64): `benchmarks/equation/w2e-stress.jsonl` (37 cases with reference counts and sources) and its page-read requests (`requests.ts --suite`); the generator's `--suite` mode, reference counts and complex twins; the baseline of every run on today's engine (`baseline.md`, `baseline.jsonl`, `raw/`).
