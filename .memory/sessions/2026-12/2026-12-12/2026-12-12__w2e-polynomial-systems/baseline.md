# W2e baseline: the stress suite on today's engine

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


Recorded so that later measurements compare against these runs instead of repeating them (user, 2026-12-12). Every run is in `baseline.jsonl`, one line per run, with its outcome, point count, native seconds, exact work, every profile section (calls, inclusive work), the work by file and the page's text. The engine logs are verbatim in `raw/`.

- **Engine:** `main` at `8f0ff82e` (W2d merged); W2e's branch changes no engine code up to 2/n. Vectors profile, feature `profile`, the page's limits (2·10¹⁰ work units), requests read as the page reads them.
- **Machine:** 4 cores, shared with Singular and msolve while most runs ran, so the times are high and only indicative. **Work counts are exact and repeatable**: compare work, not time.
- **Runs:** the 24 family systems and 5 application systems over ℝ (2026-12-12), then once more the 12 that finished, to read their point counts from the document, and the 8 complex twins (decision 64). A re-run reproduced every work count exactly.
- **Counts:**
  - **msolve 0.6.5** (`-P 1`) gives every system's distinct complex solutions and isolated real ones.
  - **Singular 4.3.2** gives `vdim` (with multiplicity) from `std`, or from `modStd` where `std` took over 15 minutes. Its real count is the Hermite form's signature, from `nrRootsDeterm`, where that finished.
  - Where both counted, they agree exactly, so every solution is simple.

## The runs

Shares are of the run's work, by profile section (inclusive): the verifier (`systems_verify`), computing the points (`zero_dim_points`), and both Gröbner calls (`groebner`, `groebner_tracked`; the latter is inside the verifier).

| Run | Domain | Outcome | Points / reference | Seconds | Work | Verifier | Points | Gröbner |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| katsura-3 | real | solved | 6 / 6 | 0.2 | 2,837,620 | 30.1% | 29.0% | 3.9% |
| katsura-4 | real | solved | 12 / 12 | 2.9 | 116,598,357 | 75.5% | 18.1% | 1.3% |
| katsura-5 | real | stopped | — / 16 | 80.8 | 19,999,998,976 | 93.4% | 6.5% | 0.2% |
| katsura-6 | real | stopped | — / 32 | 214.3 | 19,999,995,807 | — | 99.2% | 0.8% |
| katsura-7 | real | stopped | — / 44 | 262.6 | 20,000,000,000 | — | 31.8% | 68.2% |
| katsura-8 | real | stopped | — / 84 | 180.8 | 19,999,998,537 | — | — | 100.0% |
| cyclic-4 | real | incomplete | — / — | 0.0 | 39,176 | — | — | 69.6% |
| cyclic-5 | real | solved | 10 / 10 | 47.2 | 3,583,069,642 | 62.7% | 37.2% | 0.2% |
| cyclic-6 | real | stopped | — / 24 | 262.1 | 19,999,999,873 | — | 61.0% | 39.0% |
| cyclic-7 | real | stopped | — / 56 | 282.9 | 19,999,998,545 | — | — | 100.0% |
| eco-5 | real | solved | 4 / 4 | 0.1 | 2,508,948 | 44.4% | 34.7% | 18.2% |
| eco-6 | real | solved | 4 / 4 | 1.1 | 27,926,508 | 58.3% | 35.0% | 12.8% |
| eco-7 | real | solved | 8 / 8 | 29.1 | 2,158,032,261 | 91.5% | 7.8% | 6.5% |
| eco-8 | real | stopped | — / 8 | 1255.9 | 19,999,999,999 | 28.2% | 71.3% | 28.6% |
| noon-3 | real | solved | 7 / 7 | 3.6 | 679,279,022 | 98.0% | 1.9% | 0.0% |
| noon-4 | real | stopped | — / 15 | 179.5 | 19,999,688,441 | 69.8% | 30.2% | 0.0% |
| noon-5 | real | stopped | — / 11 | 778.2 | 20,000,000,000 | — | 100.0% | 0.0% |
| reimer-3 | real | solved | 4 / 4 | 0.2 | 6,071,309 | 41.7% | 35.5% | 6.3% |
| reimer-4 | real | stopped | — / 8 | 51.5 | 19,999,981,081 | 96.8% | 3.2% | 0.4% |
| reimer-5 | real | stopped | — / 24 | 1313.6 | 20,000,000,000 | — | 99.8% | 0.2% |
| chandra-4 | real | solved | 8 / 8 | 0.6 | 20,187,868 | 59.0% | 13.7% | 0.6% |
| chandra-5 | real | error | — / 16 | 14.8 | 2,308,801,343 | 95.9% | 4.1% | 0.0% |
| chandra-6 | real | stopped | — / 32 | 61.5 | 19,995,184,943 | 74.7% | 24.9% | 0.0% |
| chandra-7 | real | stopped | — / 64 | 116.6 | 19,999,998,197 | — | 99.9% | 0.1% |
| boon | real | solved | 8 / 8 | 4.9 | 91,492,977 | 96.0% | 1.1% | 36.1% |
| heart | real | solved | 2 / 2 | 11.8 | 895,225,363 | 99.1% | 0.1% | 87.7% |
| ipp | real | stopped | — / 10 | 59.7 | 19,999,585,141 | — | — | 100.0% |
| d1 | real | stopped | — / 16 | 109.8 | 19,999,992,393 | — | 41.0% | 59.0% |
| bacillus | real | stopped | — / 12 | 201.9 | 19,999,998,781 | — | 97.7% | 2.3% |
| katsura-4-c | complex | solved | 16 / 16 | 3.7 | 153,986,390 | 76.0% | 17.6% | 1.0% |
| cyclic-5-c | complex | stopped | — / 70 | 125.3 | 19,997,387,379 | 77.1% | 22.6% | 0.0% |
| eco-6-c | complex | solved | 16 / 16 | 2.9 | 64,672,385 | 43.8% | 46.6% | 5.5% |
| noon-3-c | complex | solved | 21 / 21 | 12.2 | 1,963,108,708 | 98.1% | 1.8% | 0.0% |
| reimer-3-c | complex | solved | 12 / 12 | 0.5 | 13,718,058 | 30.2% | 38.9% | 2.8% |
| chandra-4-c | complex | solved | 8 / 8 | 0.6 | 20,174,205 | 59.0% | 13.8% | 0.6% |
| boon-c | complex | solved | 8 / 8 | 4.8 | 91,481,100 | 96.1% | 1.1% | 36.1% |
| heart-c | complex | solved | 4 / 4 | 13.2 | 896,957,864 | 99.0% | 0.2% | 87.5% |

**Notes on outcomes:**
- `error` (Chandra-5 over ℝ): the answer was solved and verified, then rejected by the canonical result's 10,000-node limit (the limit S₆(x) = 0 met in W2a; an open question, not W2e's).
- `incomplete` (Cyclic-4): "a positive-dimensional system that is not triangular" (decision 60).
- `stopped`: the page's work limit; the run's work is the cap.

## The reference counts

| System | msolve: complex / real | Singular: vdim / real | Published |
| --- | --- | --- | --- |
| katsura-3 | 8 / 6 | 8 / 6 | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| katsura-4 | 16 / 12 | 16 / 12 | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| katsura-5 | 32 / 16 | 32 / 16 | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| katsura-6 | 64 / 32 | 64 / — (modStd, vdim only) | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| katsura-7 | 128 / 44 | 128 / — (modStd, vdim only) | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| katsura-8 | 256 / 84 | 256 / — (modStd, vdim only) | 2ⁿ complex (Katsura et al. 1987; msolve paper Table 1 for n = 9–14; PHC Table VII: katsura5 = 32) |
| cyclic-4 | positive-dimensional | dim 1 | positive-dimensional (Björck and Fröberg 1991) |
| cyclic-5 | 70 / 10 | 70 / 10 | PHC Table VI: 70, 156, 924 for n = 5, 6, 7 (Björck and Fröberg 1991; Backelin and Fröberg 1991) |
| cyclic-6 | 156 / 24 | 156 / — (modStd, vdim only) | PHC Table VI: 70, 156, 924 for n = 5, 6, 7 (Björck and Fröberg 1991; Backelin and Fröberg 1991) |
| cyclic-7 | 924 / 56 | 924 / — (modStd, vdim only) | PHC Table VI: 70, 156, 924 for n = 5, 6, 7 (Björck and Fröberg 1991; Backelin and Fröberg 1991) |
| eco-5 | 8 / 4 | 8 / 4 | PHC Table VI: 8, 16, 32, 64 for n = 5–8 (Morgan 1987); msolve paper: 2ⁿ⁻² for n = 10–14 |
| eco-6 | 16 / 4 | 16 / 4 | PHC Table VI: 8, 16, 32, 64 for n = 5–8 (Morgan 1987); msolve paper: 2ⁿ⁻² for n = 10–14 |
| eco-7 | 32 / 8 | 32 / 8 | PHC Table VI: 8, 16, 32, 64 for n = 5–8 (Morgan 1987); msolve paper: 2ⁿ⁻² for n = 10–14 |
| eco-8 | 64 / 8 | 64 / — (modStd, vdim only) | PHC Table VI: 8, 16, 32, 64 for n = 5–8 (Morgan 1987); msolve paper: 2ⁿ⁻² for n = 10–14 |
| noon-3 | 21 / 7 | 21 / 7 | PHC Table VII: 21, 73, 233 for n = 3–5 (Noonburg 1989); msolve paper: 3ⁿ − 2n for n = 7, 8 |
| noon-4 | 73 / 15 | 73 / — (modStd, vdim only) | PHC Table VII: 21, 73, 233 for n = 3–5 (Noonburg 1989); msolve paper: 3ⁿ − 2n for n = 7, 8 |
| noon-5 | 233 / 11 | 233 / — (modStd, vdim only) | PHC Table VII: 21, 73, 233 for n = 3–5 (Noonburg 1989); msolve paper: 3ⁿ − 2n for n = 7, 8 |
| reimer-3 | 12 / 4 | 12 / — (modStd, vdim only) | no published count found for n = 3, 4; tools only |
| reimer-4 | 36 / 8 | 36 / — (modStd, vdim only) | no published count found for n = 3, 4; tools only |
| reimer-5 | 144 / 24 | 144 / — (modStd, vdim only) | PHC Table VII: 144 (Traverso 1993) |
| chandra-4 | 8 / 8 | 8 / — (modStd, vdim only) | PolynomialTestSystems.jl: mixed volume 2ⁿ⁻¹ (an upper bound); counts by the tools |
| chandra-5 | 16 / 16 | 16 / — (modStd, vdim only) | PolynomialTestSystems.jl: mixed volume 2ⁿ⁻¹ (an upper bound); counts by the tools |
| chandra-6 | 32 / 32 | 32 / — (modStd, vdim only) | PolynomialTestSystems.jl: mixed volume 2ⁿ⁻¹ (an upper bound); counts by the tools |
| chandra-7 | 64 / 64 | 64 / — (modStd, vdim only) | PolynomialTestSystems.jl: mixed volume 2ⁿ⁻¹ (an upper bound); counts by the tools |
| boon | 8 / 8 | 8 / 8 | PolynomialTestSystems.jl: 8 complex, 8 real; PHC Table VI: 8 |
| heart | 4 / 2 | 4 / 2 | PolynomialTestSystems.jl: 4 complex, 2 real; PHC Table VI: 4 |
| ipp | 64 / 10 | 64 / — (modStd, vdim only) | PolynomialTestSystems.jl: 10 real (32 complex), PHC Table VI: 48 complex, for the mechanism's exact data; the listing's 8-digit coefficients give a generic system (64 = mixed volume); referenced by its real count (decision 63) |
| d1 | 48 / 16 | 48 / — (modStd, vdim only) | PolynomialTestSystems.jl: 48 complex, 16 real; PHC Table VI: 48 |
| bacillus | 44 / 12 | 44 / — (modStd, vdim only) | PolynomialTestSystems.jl: 44 complex |

**Where both tools counted, they agree exactly** (28 of the 28 zero-dimensional systems for the complex count, 10 for the real count; Cyclic-4 is positive-dimensional for both).
**ipp:** Singular confirms 64 complex solutions for the system as written, so the listing's 32 and PHC's 48 belong to the mechanism's exact data, not to the rounded coefficients.
