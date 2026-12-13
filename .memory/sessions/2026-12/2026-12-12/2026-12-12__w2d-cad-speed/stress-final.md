# W2d after the build: raw report, the eight stress cases

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Output of `tests/cad_measure.rs::gate0_stress_cases` (vectors profile, feature `profile`), 2026-12-12, commit 18/n (code as at 17/n). Native times ran beside the scoped Rust gate in part, so they may be high; work counts are unaffected. Compare `gate0-stress.md` (commit 6/n).

| Case | At Gate 0 (6/n) | After the build (18/n) | Where the rest of the work is |
| --- | --- | --- | --- |
| 1 | stopped | stopped (decomposes in 1.4·10⁸) | describing the answer: closed forms at algebraic samples, 99% (decision 54) |
| 2 | solved, 7.40·10⁹ | solved, 2.06·10⁹ | describing the answer 83%, verifier 16% |
| 3 | stopped | stopped (decomposes in 4.7·10⁹) | describing the answer 75% (decision 54) |
| 4 | stopped | stopped (decomposes in 10⁸) | describing the answer 99.5% (decision 54) |
| 5 | solved, 1.86·10¹⁰ | solved, 11.6·10⁶ | — |
| 6 | stopped | solved, 32.9·10⁶ | — |
| 7 | stopped | solved, 8.53·10⁹ | the verifier's check of the answer's ends, 99.9% |
| 8 (IMO 2006 P3) | stopped | solved and verified, 4.63·10⁸, M ∈ [9√2/32, ∞) | — |

## w2-cadspeed-001

Outcome: stopped. Native time: 41.6 s. Work: 19999827243.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_region_closed | 127 | 19854627150 | 99.3% | 19854660535 |
| roots_factor | 2054 | 81947876 | 0.4% | 81947876 |
| roots_isolate | 2259 | 25090719 | 0.1% | 25090719 |
| fiber_norm | 597 | 23168035 | 0.1% | 23168035 |
| cad_region | 1 | 5268167 | 0.0% | 19860332661 |
| sign_nonzero | 7178 | 4383737 | 0.0% | 4383737 |
| cad_decompose | 1 | 1618109 | 0.0% | 139483986 |
| fiber_separate | 597 | 1232333 | 0.0% | 1232333 |
| fiber_isolate | 580 | 993376 | 0.0% | 106402309 |
| sign_zero | 29 | 604557 | 0.0% | 604557 |
| cad_project | 1 | 300742 | 0.0% | 300742 |
| cad_region_bound | 558 | 286869 | 0.0% | 343573 |
| fiber_algebraic | 597 | 181465 | 0.0% | 136060010 |
| cad_region_merge | 1068 | 60386 | 0.0% | 19854720921 |
| fiber_rational | 407 | 50818 | 0.0% | 1401807 |
| fiber_filter | 597 | 2308 | 0.0% | 4919414 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| fiber_tower_norm | 154 | 0 | 0.0% | 0 |
| precision_exact | 1048 | 71924 | 0.0% | 0 |
| precision_nonzero_32 | 6132 | 4312035 | 0.0% | 0 |
| precision_zero_liouville | 27 | 604335 | 0.0% | 0 |
| sign_liouville_fallback | 27 | 0 | 0.0% | 27 |
| signs_exact_zero | 187 | 0 | 0.0% | 187 |
| signs_known_zero | 595 | 0 | 0.0% | 595 |
| signs_section_query | 1104 | 88334006 | 0.4% | 167 |
| signs_section_sweep | 254 | 247018 | 0.0% | 0 |
| signs_sector | 340 | 54926 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 2 | 8·8 | 15953492 | 160229407 | 8 | 4 | 4 | 1616537 |
| 3 | 2 | 8·8 | 14022066 | 202892162 | 8 | 11 | 18 | 15655890 |
| 3 | 2 | 5·20 | 10764061 | 7970106567 | 0 | 0 | 0 | 4998942676 (stopped) |
| 3 | 2 | 8·8 | 7828393 | 186271279 | 8 | 11 | 22 | 15670232 |
| 3 | 2 | 5·20 | 5158227 | 15156559539 | 0 | 0 | 0 | 4999853910 (stopped) |

## w2-cadspeed-002

Outcome: solved. Native time: 26.5 s. Work: 2064532764.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_region_closed | 1204 | 1705414271 | 82.6% | 1709169647 |
| roots_isolate | 59634 | 119423409 | 5.8% | 119423409 |
| cad_verify_cells | 1 | 105359609 | 5.1% | 298468361 |
| roots_factor | 55581 | 29242797 | 1.4% | 29242797 |
| sign_nonzero | 50344 | 28462192 | 1.4% | 28462192 |
| fiber_norm | 7510 | 21194598 | 1.0% | 21194598 |
| fiber_separate | 7510 | 15020898 | 0.7% | 15020898 |
| fiber_isolate | 7510 | 9969133 | 0.5% | 134399174 |
| sign_zero | 2282 | 8719058 | 0.4% | 8719058 |
| cad_decompose | 2 | 4785119 | 0.2% | 43272388 |
| fiber_rational | 6572 | 4168787 | 0.2% | 13340063 |
| cad_project | 7 | 3914722 | 0.2% | 3914722 |
| fiber_algebraic | 7530 | 2626443 | 0.1% | 211748565 |
| cad_verify_samples | 1 | 1568513 | 0.1% | 1645508 |
| cad_region_merge | 1980 | 1027976 | 0.0% | 1713664578 |
| cad_region | 1 | 618495 | 0.0% | 1714946058 |
| cad_region_bound | 990 | 618123 | 0.0% | 662745 |
| cad_verify | 1 | 464039 | 0.0% | 320894820 |
| cad_verify_order | 1 | 25163 | 0.0% | 3364365 |
| fiber_filter | 7510 | 23378 | 0.0% | 37201718 |
| cad_verify_second | 1 | 0 | 0.0% | 16545904 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| fiber_tower_norm | 112 | 0 | 0.0% | 0 |
| precision_exact | 1090 | 2910 | 0.0% | 0 |
| precision_nonzero_32 | 49254 | 28459282 | 1.4% | 0 |
| precision_zero_liouville | 2282 | 8719058 | 0.4% | 0 |
| sign_liouville_fallback | 2282 | 0 | 0.0% | 2282 |
| signs_exact_zero | 534 | 0 | 0.0% | 534 |
| signs_known_zero | 1560 | 0 | 0.0% | 1560 |
| signs_section_query | 4536 | 12336325 | 0.6% | 384 |
| signs_section_sweep | 226 | 135885 | 0.0% | 0 |
| signs_sector | 322 | 4830 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 6 | 8 | 1856401 | 1851512 | 8 | 12 | 1 | 9154 |
| 2 | 6 | 8 | 1488694 | 1468448 | 8 | 12 | 1 | 9049 |
| 2 | 4 | 8 | 1304675 | 1298484 | 8 | 12 | 1 | 9154 |
| 3 | 1 | 6·6 | 1227225 | 1174949 | 12 | 16 | 35 | 12719459 |
| 3 | 2 | 6·6 | 1218510 | 1169206 | 12 | 16 | 35 | 12719459 |

## w2-cadspeed-003

Outcome: stopped. Native time: 74.2 s. Work: 19999999875.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_region_closed | 101 | 15057599539 | 75.3% | 15057622623 |
| roots_isolate | 17111 | 2921062050 | 14.6% | 2921062050 |
| roots_factor | 16184 | 769101986 | 3.8% | 769101986 |
| sign_nonzero | 61591 | 428654171 | 2.1% | 428654171 |
| cad_region | 1 | 218507014 | 1.1% | 15276817281 |
| fiber_norm | 4194 | 215066786 | 1.1% | 215066786 |
| sign_zero | 253 | 170462800 | 0.9% | 170462800 |
| cad_decompose | 1 | 109440784 | 0.5% | 4723172889 |
| fiber_separate | 4194 | 58143882 | 0.3% | 58143882 |
| fiber_isolate | 4151 | 39126425 | 0.2% | 3719234387 |
| fiber_algebraic | 4237 | 10227183 | 0.1% | 4613305799 |
| cad_project | 2 | 1534957 | 0.0% | 1534957 |
| cad_region_bound | 898 | 548780 | 0.0% | 657799 |
| fiber_rational | 2850 | 465855 | 0.0% | 8299132 |
| cad_region_merge | 1701 | 29845 | 0.0% | 15057652468 |
| fiber_filter | 4194 | 18113 | 0.0% | 598089778 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| constraint_curtain_fallback | 1 | 0 | 0.0% | 1 |
| fiber_tower_norm | 1048 | 0 | 0.0% | 0 |
| precision_exact | 13247 | 1047136 | 0.0% | 0 |
| precision_nonzero_32 | 48396 | 427607864 | 2.1% | 0 |
| precision_zero_liouville | 201 | 170461971 | 0.9% | 0 |
| sign_liouville_fallback | 246 | 0 | 0.0% | 246 |
| signs_exact_zero | 233 | 0 | 0.0% | 233 |
| signs_known_zero | 7455 | 0 | 0.0% | 7455 |
| signs_section_query | 464 | 197231478 | 1.0% | 57 |
| signs_section_sweep | 13644 | 54869974 | 0.3% | 0 |
| signs_sector | 26766 | 47594347 | 0.2% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 2 | 10·40 | 138109131 | 19980940725 (stopped) | 0 | 0 | 0 | 4999758541 (stopped) |
| 3 | 2 | 10·40 | 118058436 | 19999999534 (stopped) | 0 | 0 | 0 | 4999425646 (stopped) |
| 3 | 2 | 10·40 | 89219818 | 19999999812 (stopped) | 0 | 0 | 0 | 4999339067 (stopped) |
| 3 | 2 | 10·40 | 89219818 | 19999999863 (stopped) | 0 | 0 | 0 | 4999423865 (stopped) |
| 3 | 2 | 10·40 | 89219330 | 19999999429 (stopped) | 0 | 0 | 0 | 4999784111 (stopped) |

## w2-cadspeed-004

Outcome: stopped. Native time: 48.8 s. Work: 19999999968.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_region_closed | 443 | 19895525225 | 99.5% | 19901072773 |
| roots_factor | 11695 | 56773749 | 0.3% | 56773749 |
| roots_isolate | 12244 | 12140109 | 0.1% | 12140109 |
| fiber_norm | 1963 | 9613651 | 0.0% | 9613651 |
| cad_decompose | 1 | 8573987 | 0.0% | 96355265 |
| sign_nonzero | 21749 | 7849876 | 0.0% | 7849876 |
| fiber_separate | 1963 | 2140967 | 0.0% | 2140967 |
| fiber_isolate | 1963 | 1690593 | 0.0% | 60361726 |
| sign_zero | 188 | 1635012 | 0.0% | 1635012 |
| cad_region | 1 | 1555301 | 0.0% | 19903634138 |
| cad_project | 1 | 747438 | 0.0% | 747438 |
| fiber_algebraic | 2007 | 656694 | 0.0% | 82000881 |
| cad_region_bound | 1274 | 612695 | 0.0% | 717776 |
| cad_region_merge | 2496 | 279015 | 0.0% | 19901361061 |
| fiber_rational | 1377 | 189728 | 0.0% | 2974556 |
| fiber_filter | 1963 | 5363 | 0.0% | 8748131 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| fiber_tower_norm | 375 | 0 | 0.0% | 0 |
| precision_exact | 8455 | 742146 | 0.0% | 0 |
| precision_nonzero_32 | 13296 | 7107756 | 0.0% | 0 |
| precision_zero_liouville | 186 | 1634986 | 0.0% | 0 |
| sign_liouville_fallback | 188 | 0 | 0.0% | 188 |
| signs_exact_zero | 84 | 0 | 0.0% | 84 |
| signs_known_zero | 3546 | 0 | 0.0% | 3546 |
| signs_section_sweep | 7386 | 3225982 | 0.0% | 0 |
| signs_sector | 13971 | 3829262 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 2 | 6·6 | 6933254 | 40661268 | 6 | 3 | 3 | 453820 |
| 3 | 2 | 4·16 | 3243036 | 436036615 | 16 | 16 | 79 | 1841600564 |
| 3 | 1 | 6·6 | 3148502 | 8016519 | 6 | 3 | 3 | 453304 |
| 2 | 4 | 6 | 2959711 | 2960239 | 6 | 3 | 1 | 8442 |
| 3 | 1 | 6·6 | 1969520 | 5262558 | 6 | 3 | 3 | 453820 |

## w2-cadspeed-005

Outcome: solved. Native time: 0.6 s. Work: 11593805.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_factor | 1565 | 4458157 | 38.5% | 4458157 |
| cad_project | 7 | 2456355 | 21.2% | 2456355 |
| cad_verify_cells | 1 | 975267 | 8.4% | 3224527 |
| roots_isolate | 1766 | 765050 | 6.6% | 765050 |
| fiber_norm | 232 | 740211 | 6.4% | 740211 |
| sign_nonzero | 1796 | 542807 | 4.7% | 542807 |
| fiber_separate | 232 | 392689 | 3.4% | 392689 |
| fiber_isolate | 232 | 293769 | 2.5% | 4425534 |
| cad_decompose | 2 | 277358 | 2.4% | 5905773 |
| sign_zero | 106 | 156212 | 1.3% | 156212 |
| fiber_rational | 299 | 134628 | 1.2% | 956948 |
| cad_verify_samples | 1 | 90675 | 0.8% | 99423 |
| cad_region_bound | 128 | 88907 | 0.8% | 111621 |
| fiber_algebraic | 240 | 65124 | 0.6% | 6813337 |
| cad_verify | 1 | 33631 | 0.3% | 6537247 |
| cad_region | 1 | 26311 | 0.2% | 209793 |
| cad_verify_order | 1 | 23879 | 0.2% | 2011248 |
| fiber_filter | 232 | 760 | 0.0% | 697301 |
| cad_region_merge | 256 | 734 | 0.0% | 71528 |
| cad_region_closed | 4 | 4 | 0.0% | 4 |
| cad_verify_second | 1 | 0 | 0.0% | 1132283 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| fiber_tower_norm | 6 | 0 | 0.0% | 0 |
| precision_exact | 198 | 2478 | 0.0% | 0 |
| precision_nonzero_32 | 1598 | 540329 | 4.7% | 0 |
| precision_zero_liouville | 106 | 156212 | 1.3% | 0 |
| sign_liouville_fallback | 106 | 0 | 0.0% | 106 |
| signs_exact_zero | 38 | 0 | 0.0% | 38 |
| signs_known_zero | 152 | 0 | 0.0% | 152 |
| signs_section_query | 124 | 692415 | 6.0% | 16 |
| signs_section_sweep | 104 | 35040 | 0.3% | 0 |
| signs_sector | 160 | 2400 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 4 | 4·4 | 400858 | 401699 | 8 | 13 | 16 | 237370 |
| 3 | 1 | 4·4 | 259148 | 255236 | 8 | 8 | 8 | 238104 |
| 3 | 4 | 4·2 | 206552 | 207519 | 4 | 4 | 1 | 77509 |
| 3 | 4 | 4·4 | 188858 | 185336 | 8 | 8 | 8 | 238104 |
| 3 | 4 | 4·4 | 173813 | 326359 | 8 | 7 | 5 | 218364 |

## w2-cadspeed-006

Outcome: solved. Native time: 0.9 s. Work: 32853240.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_verify_cells | 1 | 16922962 | 51.5% | 26695456 |
| roots_factor | 4279 | 8574849 | 26.1% | 8574849 |
| roots_isolate | 4608 | 4245420 | 12.9% | 4245420 |
| cad_verify_samples | 1 | 971550 | 3.0% | 989973 |
| cad_project | 7 | 528138 | 1.6% | 528138 |
| sign_nonzero | 1653 | 277398 | 0.8% | 277398 |
| cad_decompose | 2 | 194641 | 0.6% | 3855642 |
| fiber_norm | 146 | 173718 | 0.5% | 173718 |
| fiber_separate | 146 | 170373 | 0.5% | 170373 |
| cad_region_closed | 28 | 160489 | 0.5% | 198209 |
| fiber_isolate | 146 | 152803 | 0.5% | 3328421 |
| fiber_rational | 409 | 85527 | 0.3% | 801558 |
| sign_zero | 84 | 67828 | 0.2% | 67828 |
| cad_verify | 1 | 51333 | 0.2% | 30345368 |
| cad_region_bound | 115 | 48231 | 0.1% | 71892 |
| cad_region | 1 | 19818 | 0.1% | 576697 |
| cad_region_merge | 230 | 19309 | 0.1% | 484654 |
| cad_verify_order | 1 | 12664 | 0.0% | 428845 |
| fiber_algebraic | 149 | 12183 | 0.0% | 4023292 |
| fiber_filter | 146 | 559 | 0.0% | 336129 |
| cad_verify_second | 1 | 0 | 0.0% | 2096653 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 288 | 10033 | 0.0% | 0 |
| precision_nonzero_32 | 1383 | 267803 | 0.8% | 0 |
| precision_zero_liouville | 66 | 67390 | 0.2% | 0 |
| sign_liouville_fallback | 71 | 0 | 0.0% | 71 |
| signs_exact_zero | 8 | 0 | 0.0% | 8 |
| signs_known_zero | 124 | 0 | 0.0% | 124 |
| signs_section_query | 176 | 72041 | 0.2% | 26 |
| signs_section_sweep | 83 | 28675 | 0.1% | 0 |
| signs_sector | 151 | 10322 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | 5 | 429993 | 430566 | 5 | 4 | 1 | 6870 |
| 3 | 3 | 5 | 429836 | 430409 | 5 | 4 | 1 | 6870 |
| 3 | 3 | 5 | 366705 | 367408 | 5 | 5 | 1 | 6967 |
| 2 | 3 | 5 | 352874 | 353577 | 5 | 5 | 1 | 6967 |
| 2 | 3 | 5 | 339970 | 340673 | 5 | 5 | 1 | 6967 |

## w2-cadspeed-007

Outcome: solved. Native time: 37.7 s. Work: 8528151401.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| cad_verify_cells | 1 | 8520029429 | 99.9% | 8523352835 |
| roots_isolate | 6885 | 2985950 | 0.0% | 2985950 |
| roots_factor | 6697 | 1677760 | 0.0% | 1677760 |
| cad_verify_samples | 1 | 915487 | 0.0% | 926669 |
| cad_region_closed | 52 | 787501 | 0.0% | 830203 |
| cad_project | 7 | 557845 | 0.0% | 557845 |
| fiber_norm | 123 | 177201 | 0.0% | 177201 |
| sign_nonzero | 1452 | 173017 | 0.0% | 173017 |
| cad_decompose | 2 | 161604 | 0.0% | 2006678 |
| cad_verify | 1 | 99851 | 0.0% | 8525981893 |
| cad_region_bound | 142 | 63073 | 0.0% | 75100 |
| fiber_separate | 123 | 35062 | 0.0% | 35062 |
| cad_region_merge | 284 | 31664 | 0.0% | 861867 |
| fiber_isolate | 123 | 27297 | 0.0% | 766917 |
| fiber_rational | 298 | 22532 | 0.0% | 413942 |
| fiber_algebraic | 128 | 18676 | 0.0% | 1159201 |
| cad_region | 1 | 17541 | 0.0% | 954721 |
| cad_verify_order | 1 | 17451 | 0.0% | 444516 |
| sign_zero | 72 | 17364 | 0.0% | 17364 |
| fiber_filter | 123 | 290 | 0.0% | 148068 |
| cad_verify_second | 1 | 0 | 0.0% | 1133313 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| fiber_tower_norm | 24 | 0 | 0.0% | 0 |
| precision_exact | 801 | 42603 | 0.0% | 0 |
| precision_nonzero_32 | 715 | 134428 | 0.0% | 0 |
| precision_zero_liouville | 8 | 13350 | 0.0% | 0 |
| sign_liouville_fallback | 8 | 0 | 0.0% | 8 |
| signs_exact_zero | 42 | 0 | 0.0% | 42 |
| signs_known_zero | 276 | 0 | 0.0% | 276 |
| signs_section_query | 750 | 425069 | 0.0% | 106 |
| signs_section_sweep | 86 | 16499 | 0.0% | 0 |
| signs_sector | 138 | 7171 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 1 | 4·8 | 71140 | 1456209 | 8 | 6 | 14 | 3821436 |
| 2 | 2 | 4 | 68676 | 68811 | 4 | 1 | 1 | 4211 |
| 3 | 2 | 4·4 | 43511 | 108622 | 4 | 1 | 2 | 82935 |
| 3 | 1 | 4 | 34948 | 35124 | 4 | 1 | 1 | 4208 |
| 3 | 1 | 4 | 34375 | 34551 | 4 | 1 | 1 | 4208 |

## w2-cadspeed-008

Outcome: solved. Native time: 10.5 s. Work: 462838482.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| field_isolate | 56 | 194023305 | 41.9% | 195971637 |
| cad_project | 8 | 145251599 | 31.4% | 145251599 |
| field_square_free | 56 | 115028200 | 24.9% | 115028200 |
| roots_factor | 899 | 3145212 | 0.7% | 3145212 |
| field_merge | 14 | 2032757 | 0.4% | 2063629 |
| sign_nonzero | 8807 | 1998623 | 0.4% | 1998623 |
| roots_isolate | 923 | 706334 | 0.2% | 706334 |
| cad_decompose | 3 | 209626 | 0.0% | 359069471 |
| cad_region | 1 | 98488 | 0.0% | 106578 |
| field_sectors | 160 | 84026 | 0.0% | 313165773 |
| fiber_rational | 202 | 83938 | 0.0% | 3764111 |
| cad_verify_order | 1 | 24230 | 0.0% | 103485095 |
| field_between | 66 | 17995 | 0.0% | 18281 |
| cad_verify_samples | 1 | 5394 | 0.0% | 439490 |
| cad_verify | 1 | 4787 | 0.0% | 282301599 |
| cad_region_bound | 9 | 3524 | 0.0% | 8090 |
| cad_verify_cells | 1 | 2931 | 0.0% | 23086 |
| fiber_algebraic | 8 | 248 | 0.0% | 1208 |
| cad_region_merge | 18 | 0 | 0.0% | 0 |
| cad_verify_second | 1 | 0 | 0.0% | 178349141 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 64 | 19133 | 0.0% | 0 |
| precision_nonzero_32 | 8725 | 1957540 | 0.4% | 0 |
| precision_nonzero_64 | 18 | 21950 | 0.0% | 0 |
| signs_sector | 92 | 27845 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2 | 1 | 2 | 151 | 1688 | 2 | 10 | 1 | 2443 |
| 2 | 1 | 12 | 151 | 1688 | 12 | 28 | 1 | 15878 |
| 2 | 1 | 12 | 151 | 1688 | 12 | 28 | 1 | 15877 |
| 2 | 1 | 2 | 151 | 1688 | 2 | 10 | 1 | 2442 |
| 2 | 1 | 2 | 151 | 1688 | 2 | 10 | 1 | 2443 |

