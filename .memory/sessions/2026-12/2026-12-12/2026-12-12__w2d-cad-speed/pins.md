# W2d: work pins moved by each step (decision 49)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Each W2d step that leaves every recorded output unchanged (the referee checks pass) re-pins work and allocation, with the user's standing approval (`docs/architecture/equation/w2-spec.md` decision 49). Totals are work, allocation and the digest of every output with its usage, from `tests/vectors/*-outputs.txt`. Each new pin is checked with both digit sizes.

| Step | Pin | Before | After | Change |
| --- | --- | --- | --- | --- |
| 9/n: ranked verifier orders, separate verifier cache | responses | 91,055,990,854 work, 1,522,109,905 allocation, fnv1a64:33d24660a5a2f7f5 | 91,065,561,536 work, 1,524,876,698 allocation, fnv1a64:1dedcb1eecd29342 | +9,570,682 work (+0.011%), +2,766,793 allocation |
| 9/n | base, polynomial | unchanged | unchanged | — |
| 10/n: known zeros | responses | 91,065,561,536 work, 1,524,876,698 allocation, fnv1a64:1dedcb1eecd29342 | 91,053,518,390 work, 1,518,635,188 allocation, fnv1a64:194b7cd8dd435566 | −12,043,146 work (−0.013%), −6,241,510 allocation |
| 10/n | base, polynomial | unchanged | unchanged | — |
| 12/n: sectors first and sectors only at bound levels | base, polynomial, responses | — | unchanged | — |
| 13/n: direct isolation over ℚ(θ); the verifier lifting sectors only (decision 51) | base, polynomial, responses | — | unchanged | — |
| 14/n: the homogeneity split, off by default (decision 52; also checked on) | base, polynomial, responses | — | unchanged | — |
| 15/n: the norm over the tower (lifting and the region builder's merge checks) | responses | 91,053,518,390 work, 1,518,635,188 allocation, fnv1a64:194b7cd8dd435566 | 91,050,925,816 work, 1,517,092,930 allocation, fnv1a64:3c562c64382458bb | −2,592,574 work (−0.003%), −1,542,258 allocation |
| 15/n | base, polynomial | unchanged | unchanged | — |
| 16/n: exact zero decisions | responses | 91,050,925,816 work, 1,517,092,930 allocation, fnv1a64:3c562c64382458bb | 91,051,162,148 work, 1,517,230,964 allocation, fnv1a64:1cb46adc28a6eae8 | +236,332 work (+0.0003%), +138,034 allocation |
| 16/n | base, polynomial | unchanged | unchanged | — |
| 17/n: the remaining zero tests exact; Liouville only as the filter's counted fallback | responses | 91,051,162,148 work, 1,517,230,964 allocation, fnv1a64:1cb46adc28a6eae8 | 91,051,391,916 work, 1,517,375,646 allocation, fnv1a64:26fb492cf8d3b8e8 | +229,768 work (+0.00025%), +144,682 allocation |
| 17/n | base, polynomial | unchanged | unchanged | — |
