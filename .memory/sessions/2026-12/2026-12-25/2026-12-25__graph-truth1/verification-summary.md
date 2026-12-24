# Verification summary — GRAPH-TRUTH1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## T1 (`ui`)

| Check | Result |
| --- | --- |
| Unit tests of Graphing (app, points, analysis, contracts, parser, evaluator, scene, headless) and the Guide page | 417 pass |
| Interface tests of Graphing and the Guide page | 68 pass |
| Fifteen browser specs on the production build | 112 of 113 pass; the other (`graphing-minimum-visible`, the editor's selection colour) fails on `main` too |
| Graphics and speed specs | 26 of 27 pass; the throttled speed contract fails on this machine on `main` too |
| Speed, four alternated runs of each build | longest task 53, 54, 63 and 66 ms, `main` 61, 53, 65 and 50 ms; editor feedback 59, 58, 61 and 66 ms, `main` 61, 64, 60 and 59 ms: no difference beyond the noise |
| Planted faults, one at a time in separate copies | 35 of 35 caught |
| Type check, eslint, stylelint, dead code, file sizes, license headers, graph contracts with the boundary ratchet, memory protocol, whitespace | pass |
| `src/lib/guide` | 86 of 91 pass; the five others are Equation examples and fail on `main` in the same place, with engine files copied from an older build |
| The same clicks in both builds, side by side | six scenes compared by eye |
