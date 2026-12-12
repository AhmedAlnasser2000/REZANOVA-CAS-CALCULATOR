# W2d Gate 0: raw report, the recorded runs and the daily benchmark

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Output of `tests/cad_measure.rs::gate0_recorded_runs` (vectors profile, feature `profile`), 2026-12-12, commit 6/n. The summary is `gate0.md`.

23296 runs, 151977429734 work units; 118 reach a decomposition.

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| constraint_curtain_fallback | 30 | 0 | 0.0% | 30 |
| precision_exact | 41602 | 1873786 | 0.0% | 0 |
| precision_nonzero_32 | 15976 | 5530128 | 0.0% | 0 |
| precision_zero_liouville | 3565 | 81147854 | 0.1% | 0 |
| signs_section_known | 7634 | 14251700 | 0.0% | 7634 |
| signs_section_query | 821 | 139503 | 0.0% | 59 |
| signs_section_sweep | 1685 | 235368 | 0.0% | 902 |
| signs_sector | 15107 | 1032009 | 0.0% | 3042 |

**Quantified, homogeneous in all bound variables (the planned split):** 0 runs. 

**Quantified, homogeneous in some bound variables only:** 0 runs. 

**Regions homogeneous in two or more free variables (cones):** 54 runs. responses:L57/real, responses:L66/real, responses:L111/real, responses:L127/real, responses:L148/real, responses:L443/real, responses:L459/real, responses:L506/real, responses:L511/real, responses:L693/real, responses:L707/real, responses:L720/real, responses:L804/real, responses:L827/real, responses:L842/real, responses:L887/real, responses:L891/real, responses:L892/real, responses:L922/real, responses:L926/real, responses:L975/real, responses:L981/real, responses:L1255/real, responses:L1289/real, responses:L1374/real, …

**Weighted-homogeneous in the bound variables only:** 0 runs. 
