# W2d Gate 0: raw report, the eight stress cases

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Output of `tests/cad_measure.rs::gate0_stress_cases` (vectors profile, feature `profile`, `GATE0_ORDERS=1`), 2026-12-12, commit 6/n. Cases 1, 7 and 8 below are from the re-run with budget-stopped signs labelled `sign_stopped` (commit 7/n); the other cases ran while the recorded-runs measurement also ran, so their native times are high (work counts are unaffected). The summary is `gate0.md`.

## w2-cadspeed-001

Outcome: stopped. Native time: 21.8 s. Work: 19978792246.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| sign_zero | 355 | 10212347758 | 51.1% | 10212347758 |
| roots_factor | 816 | 3736364166 | 18.7% | 3736364166 |
| roots_isolate | 920 | 3263228380 | 16.3% | 3263228380 |
| sign_stopped | 1 | 2062967684 | 10.3% | 2062967684 |
| sign_nonzero | 3702 | 465206029 | 2.3% | 465206029 |
| fiber_norm | 175 | 234263211 | 1.2% | 234263211 |
| fiber_separate | 175 | 2195276 | 0.0% | 2195276 |
| fiber_isolate | 175 | 1737308 | 0.0% | 7000437792 |
| cad_project | 1 | 300742 | 0.0% | 300742 |
| cad_decompose | 1 | 139817 | 0.0% | 19978781650 |
| fiber_rational | 207 | 24034 | 0.0% | 810910 |
| fiber_algebraic | 175 | 6230 | 0.0% | 7655812457 |
| fiber_filter | 175 | 1015 | 0.0% | 387745563 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 523 | 41633 | 0.0% | 0 |
| precision_nonzero_32 | 3310 | 465174871 | 2.3% | 0 |
| precision_zero_liouville | 224 | 10212337283 | 51.1% | 0 |
| signs_section_known | 265 | 9818438475 | 49.1% | 265 |
| signs_section_query | 487 | 421925309 | 2.1% | 69 |
| signs_section_sweep | 112 | 7254640 | 0.0% | 0 |
| signs_sector | 153 | 11026430 | 0.1% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 1 | 8·24 | 5267662896 | 5267658820 | 0 | 0 | 0 | 4999972051 (stopped) |
| 3 | 1 | 8·16 | 937317142 | 934120481 | 0 | 0 | 0 | 4998441505 (stopped) |
| 3 | 1 | 8·16 | 803664936 | 934121698 | 0 | 0 | 0 | 4998441463 (stopped) |
| 3 | 1 | 8·8 | 104778419 | 23005989 | 8 | 11 | 11 | 15642675 |
| 3 | 1 | 8·8 | 80204473 | 73773427 | 8 | 11 | 1 | 15631135 |

## w2-cadspeed-002

Outcome: solved. Native time: 36.7 s. Work: 7404695731.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| sign_zero | 2866 | 3735264235 | 50.4% | 3735264235 |
| sign_nonzero | 63826 | 1077327569 | 14.5% | 1077327569 |
| cad_verify_cells | 1 | 462410299 | 6.2% | 1021270796 |
| roots_isolate | 60221 | 217985351 | 2.9% | 217985351 |
| roots_factor | 58438 | 112570630 | 1.5% | 112570630 |
| fiber_norm | 6568 | 49391231 | 0.7% | 49391231 |
| fiber_separate | 6568 | 19995633 | 0.3% | 19995633 |
| fiber_isolate | 6568 | 12275180 | 0.2% | 321852871 |
| fiber_rational | 5073 | 2902943 | 0.0% | 10101380 |
| cad_decompose | 2 | 1631639 | 0.0% | 4523634792 |
| cad_verify_samples | 1 | 1567982 | 0.0% | 1641193 |
| cad_project | 2 | 1152011 | 0.0% | 1152011 |
| cad_verify | 1 | 464020 | 0.0% | 3114588039 |
| fiber_algebraic | 6602 | 169574 | 0.0% | 1251028746 |
| fiber_filter | 6568 | 21344 | 0.0% | 759052968 |
| cad_verify_second | 1 | 0 | 0.0% | 2090802856 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 2102 | 15588 | 0.0% | 0 |
| precision_nonzero_32 | 61870 | 1077315619 | 14.5% | 0 |
| precision_zero_liouville | 2720 | 3735260597 | 50.4% | 0 |
| signs_section_known | 2014 | 3322539909 | 44.9% | 2014 |
| signs_section_query | 5784 | 630251508 | 8.5% | 360 |
| signs_section_sweep | 380 | 198094 | 0.0% | 0 |
| signs_sector | 552 | 8280 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 4 | 4·4 | 23803923 | 810444 | 8 | 23 | 32 | 369098 |
| 3 | 4 | 4·4 | 23803923 | 810443 | 8 | 23 | 32 | 369293 |
| 3 | 4 | 4·4 | 20725941 | 1814401 | 8 | 22 | 32 | 1461000 |
| 3 | 4 | 4·4 | 20725941 | 1814400 | 8 | 22 | 32 | 1460810 |
| 3 | 4 | 4·12 | 18367548 | 17268937 | 12 | 23 | 54 | 8429796 |

## w2-cadspeed-003

Outcome: stopped. Native time: 20.5 s. Work: 19999564848.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_isolate | 368 | 18582556956 | 92.9% | 18582556956 |
| roots_factor | 361 | 1101669003 | 5.5% | 1101669003 |
| fiber_norm | 32 | 230424105 | 1.2% | 230424105 |
| sign_zero | 78 | 68603702 | 0.3% | 68603702 |
| sign_nonzero | 450 | 12515822 | 0.1% | 12515822 |
| fiber_separate | 31 | 1887939 | 0.0% | 1887939 |
| fiber_isolate | 32 | 1196311 | 0.0% | 19684728878 |
| cad_project | 1 | 582830 | 0.0% | 582830 |
| cad_decompose | 1 | 105785 | 0.0% | 19999555143 |
| fiber_rational | 83 | 11187 | 0.0% | 654595 |
| fiber_algebraic | 34 | 1407 | 0.0% | 19928570793 |
| fiber_filter | 31 | 96 | 0.0% | 11076465 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 152 | 11512 | 0.0% | 0 |
| precision_nonzero_32 | 338 | 12507284 | 0.1% | 0 |
| precision_zero_liouville | 38 | 68600728 | 0.3% | 0 |
| signs_section_known | 62 | 58947989 | 0.3% | 62 |
| signs_section_query | 116 | 10325122 | 0.1% | 15 |
| signs_section_sweep | 25 | 80767 | 0.0% | 0 |
| signs_sector | 36 | 237518 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 1 | 10·20 | 18675299531 | 19999510261 (stopped) | 0 | 0 | 0 | 4999658979 (stopped) |
| 3 | 1 | 10·10 | 1232583131 | 1232474115 | 10 | 8 | 20 | 10896441 |
| 3 | 1 | 4·12 | 8850058 | 8848517 | 12 | 16 | 54 | 183647331 |
| 2 | 4 | 10 | 4453587 | 4455320 | 10 | 8 | 1 | 17292 |
| 2 | 3 | 10 | 2505246 | 2506979 | 10 | 8 | 1 | 17292 |

## w2-cadspeed-004

Outcome: stopped. Native time: 39.9 s. Work: 19999999965.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_isolate | 5786 | 8931970972 | 44.7% | 8931970972 |
| sign_zero | 2093 | 6454338150 | 32.3% | 6454338150 |
| sign_nonzero | 20665 | 2558089322 | 12.8% | 2558089322 |
| roots_factor | 5424 | 1905808646 | 9.5% | 1905808646 |
| fiber_norm | 1018 | 115630310 | 0.6% | 115630310 |
| fiber_separate | 1017 | 18128451 | 0.1% | 18128451 |
| fiber_isolate | 1018 | 13801741 | 0.1% | 10848671678 |
| cad_decompose | 1 | 1328026 | 0.0% | 19999989400 |
| cad_project | 1 | 747438 | 0.0% | 747438 |
| fiber_rational | 741 | 102101 | 0.0% | 1950286 |
| fiber_algebraic | 1043 | 41074 | 0.0% | 12399427529 |
| fiber_filter | 1017 | 3169 | 0.0% | 1279059682 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 4746 | 454534 | 0.0% | 0 |
| precision_nonzero_32 | 16405 | 2557684216 | 12.8% | 0 |
| precision_zero_liouville | 1607 | 6454288722 | 32.3% | 0 |
| signs_section_known | 1937 | 6399062344 | 32.0% | 1937 |
| signs_section_sweep | 4021 | 432565963 | 2.2% | 0 |
| signs_sector | 7581 | 763849318 | 3.8% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 2 | 6·12 | 2545759866 | 2536776678 | 12 | 11 | 41 | 2125571791 |
| 3 | 2 | 6·12 | 1272327789 | 2536776515 | 12 | 11 | 41 | 2125574797 |
| 3 | 2 | 6·12 | 1272325138 | 2536772800 | 12 | 11 | 41 | 2125572703 |
| 3 | 2 | 6·12 | 1272325118 | 2536772778 | 12 | 11 | 41 | 2125569535 |
| 3 | 2 | 4·16 | 437217318 | 436036615 | 16 | 16 | 79 | 1841600564 |

## w2-cadspeed-005

Outcome: solved. Native time: 17.1 s. Work: 18619546845.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| sign_zero | 601 | 10711979514 | 57.5% | 10711979514 |
| fiber_norm | 377 | 6320886629 | 33.9% | 6320886629 |
| sign_nonzero | 5739 | 857326023 | 4.6% | 857326023 |
| roots_factor | 2613 | 618482921 | 3.3% | 618482921 |
| roots_isolate | 2986 | 94514677 | 0.5% | 94514677 |
| fiber_isolate | 377 | 8204034 | 0.0% | 719193874 |
| fiber_separate | 377 | 4955747 | 0.0% | 4955747 |
| cad_verify_cells | 1 | 1688780 | 0.0% | 7411163336 |
| cad_project | 2 | 759535 | 0.0% | 759535 |
| cad_decompose | 2 | 261170 | 0.0% | 11207567316 |
| fiber_rational | 282 | 140303 | 0.0% | 1690846 |
| cad_verify_samples | 1 | 90675 | 0.0% | 99423 |
| fiber_algebraic | 383 | 34082 | 0.0% | 7866142403 |
| cad_verify | 1 | 33631 | 0.0% | 18607797339 |
| fiber_filter | 377 | 1891 | 0.0% | 722769973 |
| cad_verify_second | 1 | 0 | 0.0% | 11196464814 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 355 | 5361 | 0.0% | 0 |
| precision_nonzero_32 | 5432 | 857322131 | 4.6% | 0 |
| precision_zero_liouville | 553 | 10711978045 | 57.5% | 0 |
| signs_section_known | 347 | 10290341528 | 55.3% | 347 |
| signs_section_query | 582 | 457814771 | 2.5% | 54 |
| signs_section_sweep | 136 | 76538 | 0.0% | 0 |
| signs_sector | 186 | 2790 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 4 | 8·8 | 1318332569 | 1344465364 | 0 | 0 | 0 | 4999992996 (stopped) |
| 3 | 4 | 8·8 | 800089717 | 1344465364 | 0 | 0 | 0 | 4999992996 (stopped) |
| 3 | 4 | 8·8 | 800089717 | 1344465364 | 0 | 0 | 0 | 4999992996 (stopped) |
| 3 | 4 | 8·8 | 800089717 | 1344465364 | 0 | 0 | 0 | 4999992996 (stopped) |
| 3 | 4 | 8·8 | 800085509 | 1341551612 | 0 | 0 | 0 | 4999992996 (stopped) |

**Every order of the second decomposition** (own context, page budget, cold caches):

| Order | Work | Finished |
| --- | --- | --- |
| x,y,z | 11106508 | true |
| x,z,y | 370997087 | true |
| y,x,z | 11106508 | true |
| y,z,x | 370997087 | true |
| z,x,y | 11196477805 | true |
| z,y,x | 11196477805 | true |

## w2-cadspeed-006

Outcome: stopped. Native time: 54.5 s. Work: 19999998973.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_factor | 19463 | 13714700634 | 68.6% | 13714700634 |
| roots_isolate | 20314 | 3674692605 | 18.4% | 3674692605 |
| sign_zero | 2379 | 1139771517 | 5.7% | 1139771517 |
| sign_nonzero | 18926 | 941431434 | 4.7% | 941431434 |
| fiber_norm | 950 | 378430263 | 1.9% | 378430263 |
| cad_verify_cells | 1 | 110463734 | 0.6% | 17858784215 |
| fiber_separate | 949 | 21471362 | 0.1% | 21471362 |
| fiber_isolate | 950 | 15727103 | 0.1% | 17379543578 |
| cad_decompose | 2 | 1129808 | 0.0% | 2139426830 |
| cad_verify_samples | 1 | 971550 | 0.0% | 982317 |
| cad_project | 3 | 574242 | 0.0% | 574242 |
| fiber_rational | 1602 | 201294 | 0.0% | 2801399 |
| cad_verify | 1 | 51326 | 0.0% | 19995299807 |
| fiber_algebraic | 1198 | 49806 | 0.0% | 18494568201 |
| fiber_filter | 949 | 2855 | 0.0% | 677843836 |
| cad_verify_second | 1 | 0 | 0.0% | 2135398841 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| constraint_curtain_fallback | 1 | 0 | 0.0% | 1 |
| precision_exact | 6735 | 377027 | 0.0% | 0 |
| precision_nonzero_32 | 13033 | 941102581 | 4.7% | 0 |
| precision_zero_liouville | 1537 | 1139723343 | 5.7% | 0 |
| signs_section_known | 2014 | 1130130365 | 5.7% | 2014 |
| signs_section_query | 280 | 339617 | 0.0% | 40 |
| signs_section_sweep | 3524 | 86084387 | 0.4% | 5 |
| signs_sector | 7094 | 149680860 | 0.7% | 9 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | 12·12 | 12852369435 | 19999984416 (stopped) | 0 | 0 | 0 | 4999994875 (stopped) |
| 3 | 3 | 6·12 | 2706541109 | 2643069163 | 0 | 0 | 0 | 4999920042 (stopped) |
| 3 | 3 | 6·12 | 1876848738 | 2643069163 | 0 | 0 | 0 | 4999920042 (stopped) |
| 3 | 3 | 6·6 | 121947931 | 121748370 | 6 | 4 | 2 | 3599208 |
| 3 | 1 | 6·12 | 84637006 | 78237754 | 0 | 0 | 0 | 4999920125 (stopped) |

**Every order of the second decomposition** (own context, page budget, cold caches):

| Order | Work | Finished |
| --- | --- | --- |
| x,y,z | 4030358 | true |
| x,z,y | 9398663 | true |
| y,x,z | 2350696 | true |
| y,z,x | 5342129041 | true |
| z,x,y | 15108118 | true |
| z,y,x | 2135657847 | true |

## w2-cadspeed-007

Outcome: stopped. Native time: 26.0 s. Work: 19986107298.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_isolate | 2448 | 10847535388 | 54.3% | 10847535388 |
| sign_stopped | 1 | 4538401732 | 22.7% | 4538401732 |
| roots_factor | 2332 | 3576917902 | 17.9% | 3576917902 |
| sign_zero | 620 | 756133644 | 3.8% | 756133644 |
| sign_nonzero | 5449 | 130402530 | 0.7% | 130402530 |
| fiber_norm | 328 | 56269309 | 0.3% | 56269309 |
| fiber_separate | 328 | 47748751 | 0.2% | 47748751 |
| fiber_isolate | 328 | 29490731 | 0.1% | 14451417041 |
| cad_project | 3 | 1729546 | 0.0% | 1729546 |
| cad_decompose | 2 | 350791 | 0.0% | 19984973801 |
| fiber_rational | 450 | 38417 | 0.0% | 2189770 |
| fiber_algebraic | 367 | 11574 | 0.0% | 14679741273 |
| cad_verify | 1 | 5559 | 0.0% | 19983565936 |
| fiber_filter | 328 | 737 | 0.0% | 124036885 |
| cad_verify_second | 1 | 0 | 0.0% | 19983560164 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| constraint_curtain_fallback | 1 | 0 | 0.0% | 1 |
| precision_exact | 1998 | 124000 | 0.0% | 0 |
| precision_nonzero_32 | 3739 | 130295848 | 0.7% | 0 |
| precision_zero_liouville | 332 | 756116326 | 3.8% | 0 |
| signs_section_known | 518 | 753411333 | 3.8% | 518 |
| signs_section_query | 456 | 165662 | 0.0% | 70 |
| signs_section_sweep | 941 | 4242942 | 0.0% | 0 |
| signs_sector | 1776 | 4438094 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | 8·16 | 13525670236 | 13525042046 | 0 | 0 | 0 | 4999983594 (stopped) |
| 3 | 1 | 8·16 | 871389224 | 870761034 | 0 | 0 | 0 | 4999983594 (stopped) |
| 3 | 1 | 8·8 | 104399321 | 104140468 | 8 | 13 | 1 | 42966837 |
| 3 | 2 | 8·16 | 66127041 | 65908693 | 0 | 0 | 0 | 4999983594 (stopped) |
| 3 | 3 | 8·8 | 39265744 | 39132599 | 8 | 13 | 1 | 42966837 |

## w2-cadspeed-008

Outcome: stopped. Native time: 10.3 s. Work: 19997403854.

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| roots_isolate | 328 | 14488349735 | 72.5% | 14488349735 |
| sign_stopped | 1 | 5229606437 | 26.2% | 5229606437 |
| roots_factor | 308 | 171526024 | 0.9% | 171526024 |
| fiber_norm | 9 | 41438999 | 0.2% | 41438999 |
| sign_nonzero | 172 | 27070182 | 0.1% | 27070182 |
| cad_project | 1 | 20692245 | 0.1% | 20692245 |
| fiber_separate | 9 | 11159024 | 0.1% | 11159024 |
| fiber_isolate | 9 | 6815706 | 0.0% | 14664967332 |
| cad_decompose | 1 | 649374 | 0.0% | 19997392308 |
| sign_zero | 5 | 57733 | 0.0% | 57733 |
| fiber_rational | 54 | 23531 | 0.0% | 1689372 |
| fiber_algebraic | 15 | 3258 | 0.0% | 14744690022 |
| fiber_filter | 9 | 60 | 0.0% | 27116492 |

| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |
| --- | --- | --- | --- | --- |
| precision_exact | 12 | 3469 | 0.0% | 0 |
| precision_nonzero_32 | 161 | 27066919 | 0.1% | 0 |
| precision_zero_liouville | 4 | 57527 | 0.0% | 0 |
| signs_section_known | 2 | 2731 | 0.0% | 2 |
| signs_sector | 14 | 4834 | 0.0% | 0 |

**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):

| Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 10 | 12 | 7286037780 | 7286039063 | 12 | 28 | 1 | 15878 |
| 3 | 10 | 12 | 7139733148 | 7287047858 | 12 | 28 | 1 | 15877 |
| 4 | 4 | 12 | 199722013 | 199723296 | 12 | 28 | 1 | 15877 |
| 4 | 4 | 12 | 114069439 | 114070722 | 12 | 28 | 1 | 15878 |
| 3 | 4 | 12 | 4557782 | 4557782 | 12 | 28 | 1 | 15878 |

