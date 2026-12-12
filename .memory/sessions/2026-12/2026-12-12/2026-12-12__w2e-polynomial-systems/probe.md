# W2e planning: the probe of the systems route

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live


Date: 2026-12-12, on `main` at `8f0ff82e` (W2d merged), through the uncommitted scratch runner `crates/rezanova-equation/tests/scratch_w2d.rs` (vectors profile, feature `profile`). The requests were read as the page reads them (`tools/equation-benchmark/reading.ts`), with the page's limits (2·10¹⁰ work units). Native times ran beside the weekly benchmark lane and may be high; work counts are unaffected. It chose W2e's shape (`docs/architecture/equation/w2-spec.md` decisions 57–61, §8.1).

Shares are of each run's work, by profile section: the verifier (`systems_verify`), computing the points (`zero_dim_points`), and both Gröbner calls (`groebner` and `groebner_tracked`, the latter inside the verifier). A first reading in the planning conversation took the verifier's and the points' shares from the per-file counts instead; this table corrects it.

| Run | Domain | Outcome | Time | Work | Verifier | Points | Gröbner bases |
| --- | --- | --- | --- | --- | --- | --- | --- |
| katsura3 | real | solved | 0.15 s | 2,815,608 | 29.8% | 29.3% | 3.2% |
| katsura4 | real | solved | 2.86 s | 116,567,191 | 75.5% | 18.1% | 1.3% |
| katsura5 | real | stopped | 82.27 s | 19,999,999,778 | 93.4% | 6.5% | 0.2% |
| katsura4c | complex | solved | 4.31 s | 153,956,576 | 76.0% | 17.6% | 1.0% |
| cyclic4 | real | refused: a positive-dimensional system that is not triangular (follow-up ledger) | 0.00 s | 39,176 | — | — | 69.6% |
| cyclic5 | complex | stopped | 111.62 s | 19,998,067,160 | 77.1% | 22.6% | 0.04% |
| cyclic5r | real | solved | 51.81 s | 3,374,562,399 | 59.8% | 40.2% | 0.2% |
| dense3 | real | solved | 0.15 s | 2,546,829 | 34.1% | 29.1% | 3.9% |
| dense4 | real | no solution | 3.44 s | 485,570,617 | 95.7% | 4.1% | 0.9% |
| posdim1 | real | solved | 0.03 s | 447,722 | — | 17.8% | 2.1% |
| posdim2 | real | refused: a positive-dimensional system that is not triangular (follow-up ledger) | 0.00 s | 22,379 | — | — | 53.4% |

## The rows

The dense systems' coefficients are random small integers (Python's `random.seed(11)`), kept here so the runs can be repeated.

| Run | Rows |
| --- | --- |
| katsura3 | `x+2y+2z+2w=1` ; `2w^2+2z^2+2y^2+x^2=x` ; `2wz+2yz+2xy=y` ; `2wy+2xz+y^2=z` |
| katsura4 | `x+2y+2z+2w+2v=1` ; `2v^2+2w^2+2z^2+2y^2+x^2=x` ; `2vw+2wz+2yz+2xy=y` ; `2vz+2wy+2xz+y^2=z` ; `2vy+2wx+2yz=w` |
| katsura5 | `x+2y+2z+2w+2v+2u=1` ; `2u^2+2v^2+2w^2+2z^2+2y^2+x^2=x` ; `2uv+2vw+2wz+2yz+2xy=y` ; `2uw+2vz+2wy+2xz+y^2=z` ; `2uz+2vy+2wx+2yz=w` ; `2uy+2vx+2wy+z^2=v` |
| katsura4c | `x+2y+2z+2w+2v=1` ; `2v^2+2w^2+2z^2+2y^2+x^2=x` ; `2vw+2wz+2yz+2xy=y` ; `2vz+2wy+2xz+y^2=z` ; `2vy+2wx+2yz=w` |
| cyclic4 | `w+x+y+z=0` ; `wx+xy+yz+wz=0` ; `wxy+xyz+wyz+wxz=0` ; `wxyz=1` |
| cyclic5 | `v+w+x+y+z=0` ; `vw+wx+xy+yz+vz=0` ; `vwx+wxy+xyz+vyz+vwz=0` ; `vwxy+wxyz+vxyz+vwyz+vwxz=0` ; `vwxyz=1` |
| cyclic5r | `v+w+x+y+z=0` ; `vw+wx+xy+yz+vz=0` ; `vwx+wxy+xyz+vyz+vwz=0` ; `vwxy+wxyz+vxyz+vwyz+vwxz=0` ; `vwxyz=1` |
| dense3 | `x+2y+z+x^2+2xy+2xz-2y^2-2yz+2z^2=2` ; `3x+2y-2z-3x^2+xy-xz-2y^2-3yz+2z^2=5` ; `-3x+2y+z+x^2+3xy+3xz+2y^2+3yz-2z^2=4` |
| dense4 | `-3w+2x-3y-3z-3w^2-2wx-2wy+2wz-3x^2+xy-xz+y^2+2yz-2z^2=3` ; `-2w+3x-y+z-3w^2+3wx-3wy+wz+3x^2-xy+xz+2y^2-3yz+3z^2=-1` ; `-w-2x+2y-z-3w^2-3wx+2wy-3wz+x^2-3xy-xz+y^2-3yz-3z^2=5` ; `-3w-2x-2y-3z+w^2+wx+3wy+wz+x^2-3xy+2xz+3y^2-2yz+3z^2=-1` |
| posdim1 (targets x, y, z) | `x^2+y^2+z^2=1` ; `x+y+z=1` |
| posdim2 (targets x, y, z, w) | `x^2+y^2+z^2+w^2=4` ; `xy=zw` ; `x+y+z+w=2` |

## Raw sections

Inclusive work per section, as the scratch runner printed it.

- **katsura3** (2,815,608 units): groebner 1 calls, 26,277; groebner_tracked 1 calls, 65,015; roots_factor 184 calls, 30,604; roots_isolate 184 calls, 33,804; systems_decide 1 calls, 850,269; systems_verify 1 calls, 839,544; zero_dim_points 1 calls, 823,926
- **katsura4** (116,567,191 units): groebner 1 calls, 316,519; groebner_tracked 1 calls, 1,226,185; roots_factor 1124 calls, 98,661; roots_isolate 1124 calls, 233,436; systems_decide 1 calls, 21,458,865; systems_verify 1 calls, 88,005,375; zero_dim_points 1 calls, 21,142,184
- **katsura5** (19,999,999,778 units): groebner 1 calls, 4,873,782; groebner_tracked 1 calls, 40,453,585; roots_factor 49 calls, 3,576; roots_isolate 49 calls, 8,151; systems_decide 1 calls, 1,311,638,949; systems_verify 1 calls, 18,687,947,679; zero_dim_points 1 calls, 1,306,764,781
- **katsura4c** (153,956,576 units): groebner 1 calls, 316,519; groebner_tracked 1 calls, 1,226,185; roots_factor 1124 calls, 98,661; roots_isolate 1124 calls, 233,436; systems_decide 1 calls, 27,463,208; systems_verify 1 calls, 116,969,653; zero_dim_points 1 calls, 27,146,527
- **cyclic4** (39,176 units): groebner 2 calls, 27,275; systems_decide 1 calls, 27,275
- **cyclic5** (19,998,067,160 units): groebner 1 calls, 834,306; groebner_tracked 1 calls, 6,470,109; roots_factor 735 calls, 15,846; roots_isolate 735 calls, 111,725; systems_decide 1 calls, 4,519,899,147; systems_verify 1 calls, 15,419,734,767; zero_dim_points 1 calls, 4,519,064,139
- **cyclic5r** (3,374,562,399 units): groebner 1 calls, 834,306; groebner_tracked 1 calls, 6,470,109; roots_factor 309 calls, 14,570; roots_isolate 309 calls, 65,572; systems_decide 1 calls, 1,357,875,763; systems_verify 1 calls, 2,016,449,665; zero_dim_points 1 calls, 1,357,040,755
- **dense3** (2,546,829 units): groebner 1 calls, 35,452; groebner_tracked 1 calls, 63,031; roots_factor 48 calls, 16,911; roots_isolate 48 calls, 8,592; systems_decide 1 calls, 775,474; systems_verify 1 calls, 867,421; zero_dim_points 1 calls, 739,972
- **dense4** (485,570,617 units): groebner 1 calls, 1,080,276; groebner_tracked 1 calls, 3,114,484; systems_decide 1 calls, 20,823,070; systems_verify 1 calls, 464,623,353; zero_dim_points 1 calls, 19,742,664
- **posdim1** (447,722 units): groebner 12 calls, 9,554; roots_factor 132 calls, 30,453; roots_isolate 132 calls, 28,526; systems_decide 10 calls, 301,190; zero_dim_points 8 calls, 79,719
- **posdim2** (22,379 units): groebner 2 calls, 11,948; systems_decide 1 calls, 11,948
