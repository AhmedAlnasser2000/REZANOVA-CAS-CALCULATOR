# W2e Gate 0: every case's sections (raw)

Verbatim reports of `tests/systems_measure.rs` (`gate0_suite`), five runs on 2026-12-12; the summary is `../gate0.md`.


## w2e-katsura-5

Outcome: stopped. Native time: 145.6 s. Work: 19999998976 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 29 | 10082782381 | 50.4% | 10082782381 |
| v_rur | 1 | 8012140317 | 40.1% | 8012140317 |
| zd_eliminant | 6 | 704038859 | 3.5% | 704038859 |
| v_substitute | 1 | 408369943 | 2.0% | 408369943 |
| zd_rur | 1 | 353248531 | 1.8% | 353248531 |
| v_hermite | 1 | 112013953 | 0.6% | 112013953 |
| zd_hermite | 1 | 112013953 | 0.6% | 112013953 |
| zd_eliminant_roots | 6 | 85954804 | 0.4% | 85954804 |
| groebner_tracked | 1 | 42918253 | 0.2% | 42918253 |
| zd_match | 1 | 41083976 | 0.2% | 41083976 |
| v_buchberger | 1 | 16114266 | 0.1% | 16114266 |
| v_signature | 1 | 9534539 | 0.0% | 9534539 |
| zd_signature | 1 | 9534539 | 0.0% | 9534539 |
| groebner | 1 | 5181607 | 0.0% | 5181607 |
| v_cofactors | 1 | 2859113 | 0.0% | 2859113 |
| v_multiplication | 1 | 890084 | 0.0% | 890084 |
| zd_multiplication | 1 | 890084 | 0.0% | 890084 |
| roots_isolate | 49 | 8151 | 0.0% | 8151 |
| v_reduce | 1 | 5840 | 0.0% | 5840 |
| roots_factor | 49 | 3576 | 0.0% | 3576 |
| v_roots | 1 | 3543 | 0.0% | 3543 |
| v_separating | 1 | 1600 | 0.0% | 1600 |
| systems_decide | 1 | 386 | 0.0% | 1311946774 |
| systems_verify | 1 | 193 | 0.0% | 18687634025 |
| zd_roots | 1 | 35 | 0.0% | 35 |
| v_match | 1 | 0 | 0.0% | 10082782381 |
| v_points | 1 | 0 | 0.0% | 18503297784 |
| zd_forms | 84 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 1306764781 |
| (outside every section) | — | 406450 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 22 | 506 | 88 | 32 | 92 | 203 | 32 | 16 | 32 | 106 | 110 |
| verifier | 6 | 22 | 506 | 88 | 32 | 92 | 203 | 32 | 16 | 32 | 106 | 1411 |

Counted: v_same_root differs: 8 of 28.

## w2e-reimer-4

Outcome: stopped. Native time: 78.2 s. Work: 19999981081 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 16512709377 | 82.6% | 16512709377 |
| v_substitute | 1 | 2644806105 | 13.2% | 2644806105 |
| zd_match | 1 | 245910540 | 1.2% | 245910540 |
| zd_rur | 1 | 186024423 | 0.9% | 186024423 |
| zd_eliminant | 4 | 95650000 | 0.5% | 95650000 |
| groebner_tracked | 1 | 79368918 | 0.4% | 79368918 |
| v_hermite | 1 | 68671412 | 0.3% | 68671412 |
| zd_hermite | 1 | 68671412 | 0.3% | 68671412 |
| v_cofactors | 1 | 41593043 | 0.2% | 41593043 |
| zd_roots | 1 | 34962717 | 0.2% | 34962717 |
| v_buchberger | 1 | 5932649 | 0.0% | 5932649 |
| v_signature | 1 | 3129311 | 0.0% | 3129311 |
| zd_signature | 1 | 3129311 | 0.0% | 3129311 |
| zd_eliminant_roots | 4 | 1955518 | 0.0% | 1955518 |
| groebner | 1 | 1794566 | 0.0% | 1794566 |
| v_separating | 1 | 1129771 | 0.0% | 1129771 |
| v_multiplication | 1 | 399825 | 0.0% | 399825 |
| zd_multiplication | 1 | 399825 | 0.0% | 399825 |
| v_reduce | 1 | 52216 | 0.0% | 52216 |
| roots_factor | 16 | 22595 | 0.0% | 22595 |
| roots_isolate | 16 | 3174 | 0.0% | 3174 |
| systems_decide | 1 | 290 | 0.0% | 638498602 |
| systems_verify | 1 | 145 | 0.0% | 19357792772 |
| v_points | 1 | 0 | 0.0% | 19158645253 |
| zd_forms | 32 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 636703746 |
| (outside every section) | — | 3663938 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 4 | 17 | 418 | 19 | 36 | 24 | 44 | 36 | 8 | 36 | 135 | 133 |
| verifier | 4 | 17 | 418 | 19 | 36 | 24 | 44 | 36 | 8 | 36 | 135 | 2253 |

## w2e-reimer-5

Outcome: stopped. Native time: 1307.4 s. Work: 20000000000 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_hermite | 1 | 19938895531 | 99.7% | 19938895531 |
| groebner | 1 | 35592351 | 0.2% | 35592351 |
| zd_multiplication | 1 | 25474022 | 0.1% | 25474022 |
| systems_decide | 1 | 1442 | 0.0% | 19999963346 |
| zero_dim_points | 1 | 0 | 0.0% | 19964369553 |
| (outside every section) | — | 36654 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 38 | 2792 | 52 | 144 | — | — | — | — | — | — | — |

## w2e-chandra-6

Outcome: stopped. Native time: 58.9 s. Work: 19995184943 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 14762503393 | 73.8% | 14762503393 |
| zd_match | 1 | 2468845786 | 12.3% | 2468845786 |
| zd_rur | 1 | 878711211 | 4.4% | 878711211 |
| zd_eliminant | 6 | 772069062 | 3.9% | 772069062 |
| zd_eliminant_roots | 6 | 720188922 | 3.6% | 720188922 |
| v_signature | 1 | 78004822 | 0.4% | 78004822 |
| zd_signature | 1 | 78004822 | 0.4% | 78004822 |
| v_hermite | 1 | 64979334 | 0.3% | 64979334 |
| zd_hermite | 1 | 64979334 | 0.3% | 64979334 |
| v_buchberger | 1 | 19455681 | 0.1% | 19455681 |
| groebner_tracked | 1 | 4946594 | 0.0% | 4946594 |
| groebner | 1 | 1960761 | 0.0% | 1960761 |
| v_cofactors | 1 | 551145 | 0.0% | 551145 |
| v_multiplication | 1 | 348453 | 0.0% | 348453 |
| zd_multiplication | 1 | 348453 | 0.0% | 348453 |
| v_reduce | 1 | 5747 | 0.0% | 5747 |
| systems_decide | 1 | 386 | 0.0% | 4985108772 |
| systems_verify | 1 | 193 | 0.0% | 14930795362 |
| zd_roots | 1 | 35 | 0.0% | 35 |
| v_points | 1 | 0 | 0.0% | 14762503393 |
| zd_forms | 192 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 4983147625 |
| (outside every section) | — | 79280809 | 0.4% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 32 | 583 | 120 | 32 | 145 | 265 | 32 | 32 | 32 | 831 | 851 |
| verifier | 6 | 32 | 583 | 120 | 32 | 145 | 265 | 32 | 32 | — | — | — |

## w2e-ipp

Outcome: stopped. Native time: 49.0 s. Work: 19999585141 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 19999497699 | 100.0% | 19999497699 |
| systems_decide | 1 | 0 | 0.0% | 19999497699 |
| (outside every section) | — | 87442 | 0.0% | — |

No pass reached a zero-dimensional quotient.


## w2e-katsura-6

Outcome: stopped. Native time: 337.1 s. Work: 19999995807 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_rur | 1 | 14915732625 | 74.6% | 14915732625 |
| zd_hermite | 1 | 4487239933 | 22.4% | 4487239933 |
| zd_signature | 1 | 433132953 | 2.2% | 433132953 |
| groebner | 1 | 150503123 | 0.8% | 150503123 |
| zd_multiplication | 1 | 13343160 | 0.1% | 13343160 |
| systems_decide | 1 | 898 | 0.0% | 19999952692 |
| zero_dim_points | 1 | 0 | 0.0% | 19849448671 |
| (outside every section) | — | 43115 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 7 | 41 | 1970 | 156 | 64 | 156 | 262 | 64 | 32 | — | — | — |

## w2e-eco-8

Outcome: stopped. Native time: 1424.4 s. Work: 19999999999 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_eliminant | 8 | 10779436265 | 53.9% | 10779436265 |
| groebner_tracked | 1 | 5643569878 | 28.2% | 5643569878 |
| zd_rur | 1 | 1774080598 | 8.9% | 1774080598 |
| zd_hermite | 1 | 1128812642 | 5.6% | 1128812642 |
| zd_match | 1 | 319472465 | 1.6% | 319472465 |
| zd_eliminant_roots | 8 | 180289564 | 0.9% | 180289564 |
| groebner | 1 | 82083362 | 0.4% | 82083362 |
| zd_signature | 1 | 62719500 | 0.3% | 62719500 |
| zd_multiplication | 1 | 11784658 | 0.1% | 11784658 |
| roots_factor | 126 | 112760 | 0.0% | 112760 |
| roots_isolate | 126 | 24788 | 0.0% | 24788 |
| systems_decide | 1 | 1026 | 0.0% | 14338680147 |
| zd_roots | 1 | 67 | 0.0% | 67 |
| systems_verify | 1 | 0 | 0.0% | 5643569878 |
| zd_forms | 48 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 14256595759 |
| (outside every section) | — | 17612426 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 8 | 56 | 2762 | 48 | 64 | 48 | 55 | 64 | 8 | 64 | 180 | 186 |

## w2e-d1

Outcome: stopped. Native time: 104.5 s. Work: 19999992393 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 11795786261 | 59.0% | 11795786261 |
| zd_hermite | 1 | 7897908615 | 39.5% | 7897908615 |
| zd_multiplication | 1 | 306264884 | 1.5% | 306264884 |
| systems_decide | 1 | 1154 | 0.0% | 19999960914 |
| zero_dim_points | 1 | 0 | 0.0% | 8204173499 |
| (outside every section) | — | 31479 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 12 | 79 | 1296 | 2113 | 48 | — | — | — | — | — | — | — |


## w2e-cyclic-6

Outcome: stopped. Native time: 388.6 s. Work: 19999999873 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 7793251878 | 39.0% | 7793251878 |
| zd_rur | 1 | 7139373089 | 35.7% | 7139373089 |
| zd_hermite | 1 | 5045974881 | 25.2% | 5045974881 |
| zd_signature | 1 | 16239339 | 0.1% | 16239339 |
| zd_multiplication | 1 | 5131560 | 0.0% | 5131560 |
| systems_decide | 1 | 1874 | 0.0% | 19999972621 |
| zero_dim_points | 1 | 0 | 0.0% | 12206718869 |
| (outside every section) | — | 27252 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 45 | 1117 | 34 | 156 | 36 | 34 | 156 | 24 | — | — | — |

## w2e-cyclic-7

Outcome: stopped. Native time: 298.1 s. Work: 19999998545 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 19999956969 | 100.0% | 19999956969 |
| systems_decide | 1 | 0 | 0.0% | 19999956969 |
| (outside every section) | — | 41576 | 0.0% | — |

No pass reached a zero-dimensional quotient.

## w2e-noon-5

Outcome: stopped. Native time: 824.5 s. Work: 20000000000 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_hermite | 1 | 19992830496 | 100.0% | 19992830496 |
| groebner | 1 | 3680187 | 0.0% | 3680187 |
| zd_multiplication | 1 | 3454877 | 0.0% | 3454877 |
| systems_decide | 1 | 2332 | 0.0% | 19999967892 |
| zero_dim_points | 1 | 0 | 0.0% | 19996285373 |
| (outside every section) | — | 32108 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 72 | 2343 | 20 | 233 | — | — | — | — | — | — | — |

## w2e-chandra-7

Outcome: stopped. Native time: 115.3 s. Work: 19999998197 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_rur | 1 | 14553042190 | 72.8% | 14553042190 |
| zd_signature | 1 | 3994948702 | 20.0% | 3994948702 |
| zd_hermite | 1 | 1436252832 | 7.2% | 1436252832 |
| groebner | 1 | 13649920 | 0.1% | 13649920 |
| zd_multiplication | 1 | 2039460 | 0.0% | 2039460 |
| systems_decide | 1 | 898 | 0.0% | 19999934002 |
| zero_dim_points | 1 | 0 | 0.0% | 19986283184 |
| (outside every section) | — | 64195 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 7 | 64 | 1928 | 159 | 64 | 199 | 359 | 64 | 64 | — | — | — |

## w2e-cyclic-5-c

Outcome: stopped. Native time: 112.0 s. Work: 19997387379 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 491 | 14179275147 | 70.9% | 14179275147 |
| zd_match | 1 | 3240326583 | 16.2% | 3240462589 |
| zd_eliminant | 5 | 613720329 | 3.1% | 613720329 |
| v_rur | 1 | 608127077 | 3.0% | 608127077 |
| zd_rur | 1 | 481423801 | 2.4% | 481423801 |
| v_substitute | 1 | 443922063 | 2.2% | 443922063 |
| v_hermite | 1 | 175610599 | 0.9% | 175610599 |
| zd_hermite | 1 | 175610599 | 0.9% | 175610599 |
| zd_roots | 1 | 6114323 | 0.0% | 6114323 |
| groebner_tracked | 1 | 5900311 | 0.0% | 5900311 |
| v_cofactors | 1 | 1967811 | 0.0% | 1967811 |
| v_signature | 1 | 1643929 | 0.0% | 1643929 |
| zd_signature | 1 | 1643929 | 0.0% | 1643929 |
| v_buchberger | 1 | 1319308 | 0.0% | 1319308 |
| groebner | 1 | 738029 | 0.0% | 738029 |
| v_multiplication | 1 | 523824 | 0.0% | 523824 |
| zd_multiplication | 1 | 523824 | 0.0% | 523824 |
| zd_eliminant_roots | 5 | 263005 | 0.0% | 263005 |
| v_separating | 1 | 162757 | 0.0% | 162757 |
| roots_isolate | 735 | 111725 | 0.0% | 111725 |
| zd_forms | 300 | 95084 | 0.0% | 136006 |
| roots_factor | 735 | 15846 | 0.0% | 15846 |
| v_reduce | 1 | 8022 | 0.0% | 8022 |
| v_roots | 1 | 2263 | 0.0% | 2263 |
| systems_decide | 1 | 702 | 0.0% | 4520501130 |
| systems_verify | 1 | 351 | 0.0% | 15418463462 |
| v_match | 1 | 0 | 0.0% | 14179275147 |
| v_points | 1 | 0 | 0.0% | 15231489307 |
| zero_dim_points | 1 | 0 | 0.0% | 4519762399 |
| (outside every section) | — | 58336138 | 0.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 262 |
| verifier | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 1085 |

Counted: v_same_root differs: 362 of 490.


## w2e-katsura-7

Outcome: stopped. Native time: 385.5 s. Work: 20000000000 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 13633357876 | 68.2% | 13633357876 |
| zd_hermite | 1 | 5937653923 | 29.7% | 5937653923 |
| zd_multiplication | 1 | 428931378 | 2.1% | 428931378 |
| systems_decide | 1 | 2050 | 0.0% | 19999945227 |
| zero_dim_points | 1 | 0 | 0.0% | 6366585301 |
| (outside every section) | — | 54773 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 8 | 69 | 6709 | 395 | 128 | — | — | — | — | — | — | — |

## w2e-katsura-8

Outcome: stopped. Native time: 195.6 s. Work: 19999998537 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 1 | 19999927206 | 100.0% | 19999927206 |
| systems_decide | 1 | 0 | 0.0% | 19999927206 |
| (outside every section) | — | 71331 | 0.0% | — |

No pass reached a zero-dimensional quotient.

## w2e-noon-4

Outcome: stopped. Native time: 197.4 s. Work: 19999688441 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 13508283924 | 67.5% | 13508283924 |
| zd_rur | 1 | 3722982656 | 18.6% | 3722982656 |
| zd_eliminant | 4 | 1128258653 | 5.6% | 1128258653 |
| zd_match | 1 | 699575836 | 3.5% | 699575836 |
| v_hermite | 1 | 256555569 | 1.3% | 256555569 |
| zd_hermite | 1 | 256555569 | 1.3% | 256555569 |
| v_signature | 1 | 192199197 | 1.0% | 192199197 |
| zd_signature | 1 | 192199197 | 1.0% | 192199197 |
| zd_roots | 1 | 33969769 | 0.2% | 33969769 |
| v_buchberger | 1 | 5817844 | 0.0% | 5817844 |
| zd_eliminant_roots | 4 | 969781 | 0.0% | 969781 |
| groebner_tracked | 1 | 464752 | 0.0% | 464752 |
| v_multiplication | 1 | 286549 | 0.0% | 286549 |
| zd_multiplication | 1 | 286549 | 0.0% | 286549 |
| groebner | 1 | 283535 | 0.0% | 283535 |
| v_cofactors | 1 | 135906 | 0.0% | 135906 |
| roots_factor | 14 | 14769 | 0.0% | 14769 |
| roots_isolate | 14 | 2475 | 0.0% | 2475 |
| v_reduce | 1 | 704 | 0.0% | 704 |
| systems_decide | 1 | 586 | 0.0% | 6035082131 |
| systems_verify | 1 | 293 | 0.0% | 13963744738 |
| v_points | 1 | 0 | 0.0% | 13508283924 |
| zd_forms | 60 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 6034798010 |
| (outside every section) | — | 844328 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 4 | 28 | 443 | 15 | 73 | 15 | 84 | 73 | 15 | 73 | 308 | 312 |
| verifier | 4 | 28 | 443 | 15 | 73 | 15 | 84 | 73 | 15 | — | — | — |

## w2e-bacillus

Outcome: stopped. Native time: 186.6 s. Work: 19999998781 (equal to the baseline's (stopped)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_hermite | 1 | 19490167943 | 97.5% | 19490167943 |
| groebner | 1 | 453770557 | 2.3% | 453770557 |
| zd_multiplication | 1 | 55991761 | 0.3% | 55991761 |
| systems_decide | 1 | 882 | 0.0% | 19999931143 |
| zero_dim_points | 1 | 0 | 0.0% | 19546159704 |
| (outside every section) | — | 67638 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 10 | 37 | 1201 | 763 | 44 | — | — | — | — | — | — | — |


## w2e-katsura-3

Outcome: solved, 6 points. Native time: 0.2 s. Work: 2837620 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 31 | 360098 | 12.7% | 360098 |
| zd_eliminant_roots | 4 | 291698 | 10.3% | 291698 |
| v_rur | 1 | 203247 | 7.2% | 203247 |
| zd_rur | 1 | 150215 | 5.3% | 150215 |
| zd_match | 1 | 144740 | 5.1% | 144740 |
| zd_eliminant | 4 | 108697 | 3.8% | 108697 |
| v_hermite | 1 | 102388 | 3.6% | 102388 |
| zd_hermite | 1 | 102388 | 3.6% | 102388 |
| groebner_tracked | 1 | 78736 | 2.8% | 78736 |
| v_substitute | 1 | 35459 | 1.2% | 35459 |
| roots_isolate | 184 | 33804 | 1.2% | 33804 |
| groebner | 1 | 33261 | 1.2% | 33261 |
| roots_factor | 184 | 30604 | 1.1% | 30604 |
| v_cofactors | 1 | 22142 | 0.8% | 22142 |
| v_buchberger | 1 | 21829 | 0.8% | 21829 |
| v_multiplication | 1 | 14290 | 0.5% | 14290 |
| zd_multiplication | 1 | 14290 | 0.5% | 14290 |
| v_signature | 1 | 11887 | 0.4% | 11887 |
| zd_signature | 1 | 11887 | 0.4% | 11887 |
| v_reduce | 1 | 2534 | 0.1% | 2534 |
| v_separating | 1 | 356 | 0.0% | 356 |
| v_roots | 1 | 213 | 0.0% | 213 |
| systems_decide | 1 | 66 | 0.0% | 857253 |
| systems_verify | 1 | 33 | 0.0% | 853212 |
| zd_roots | 1 | 11 | 0.0% | 11 |
| v_match | 1 | 0 | 0.0% | 360098 |
| v_points | 1 | 0 | 0.0% | 599373 |
| zd_forms | 16 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 823926 |
| (outside every section) | — | 1062747 | 37.5% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 4 | 7 | 45 | 17 | 8 | 18 | 52 | 8 | 6 | 8 | 17 | 18 |
| verifier | 4 | 7 | 45 | 17 | 8 | 18 | 52 | 8 | 6 | 8 | 17 | 37 |

Counted: v_same_root differs: 7 of 31.

## w2e-katsura-4

Outcome: solved, 12 points. Native time: 3.1 s. Work: 116598357 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 83 | 58070543 | 49.8% | 58070543 |
| v_rur | 1 | 22823579 | 19.6% | 22823579 |
| zd_match | 1 | 8539884 | 7.3% | 8611596 |
| zd_rur | 1 | 4178600 | 3.6% | 4178600 |
| zd_eliminant | 5 | 3408144 | 2.9% | 3408144 |
| v_hermite | 1 | 2837499 | 2.4% | 2837499 |
| zd_hermite | 1 | 2837499 | 2.4% | 2837499 |
| v_substitute | 1 | 1899121 | 1.6% | 1899121 |
| zd_eliminant_roots | 5 | 1798084 | 1.5% | 1798084 |
| groebner_tracked | 1 | 1238615 | 1.1% | 1238615 |
| v_buchberger | 1 | 643385 | 0.6% | 643385 |
| groebner | 1 | 331465 | 0.3% | 331465 |
| roots_isolate | 1124 | 233436 | 0.2% | 233436 |
| v_signature | 1 | 195529 | 0.2% | 195529 |
| zd_signature | 1 | 195529 | 0.2% | 195529 |
| v_cofactors | 1 | 190963 | 0.2% | 190963 |
| v_multiplication | 1 | 112713 | 0.1% | 112713 |
| zd_multiplication | 1 | 112713 | 0.1% | 112713 |
| roots_factor | 1124 | 98661 | 0.1% | 98661 |
| zd_forms | 46 | 41594 | 0.0% | 71712 |
| v_reduce | 1 | 4502 | 0.0% | 4502 |
| v_roots | 1 | 731 | 0.0% | 731 |
| v_separating | 1 | 726 | 0.0% | 726 |
| systems_decide | 1 | 162 | 0.0% | 21473811 |
| systems_verify | 1 | 81 | 0.0% | 88017987 |
| zd_roots | 1 | 19 | 0.0% | 19 |
| v_match | 1 | 0 | 0.0% | 58070543 |
| v_points | 1 | 0 | 0.0% | 82794700 |
| zero_dim_points | 1 | 0 | 0.0% | 21142184 |
| (outside every section) | — | 6804580 | 5.8% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 46 |
| verifier | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 251 |

Counted: v_same_root differs: 23 of 83.

## w2e-cyclic-4

Outcome: incomplete. Native time: 0.0 s. Work: 39176 (equal to the baseline's (incomplete)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner | 2 | 27275 | 69.6% | 27275 |
| systems_decide | 1 | 0 | 0.0% | 27275 |
| (outside every section) | — | 11901 | 30.4% | — |

No pass reached a zero-dimensional quotient.

## w2e-cyclic-5

Outcome: solved, 10 points. Native time: 54.5 s. Work: 3583069642 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 106 | 1009136661 | 28.2% | 1009136661 |
| zd_eliminant | 5 | 613720329 | 17.1% | 613720329 |
| v_rur | 1 | 608127077 | 17.0% | 608127077 |
| zd_rur | 1 | 481423801 | 13.4% | 481423801 |
| v_substitute | 1 | 443922063 | 12.4% | 443922063 |
| v_hermite | 1 | 175610599 | 4.9% | 175610599 |
| zd_hermite | 1 | 175610599 | 4.9% | 175610599 |
| zd_match | 1 | 54334099 | 1.5% | 54470105 |
| zd_roots | 1 | 6114323 | 0.2% | 6114323 |
| groebner_tracked | 1 | 5900311 | 0.2% | 5900311 |
| v_cofactors | 1 | 1967811 | 0.1% | 1967811 |
| v_signature | 1 | 1643929 | 0.0% | 1643929 |
| zd_signature | 1 | 1643929 | 0.0% | 1643929 |
| v_buchberger | 1 | 1319308 | 0.0% | 1319308 |
| groebner | 1 | 738029 | 0.0% | 738029 |
| v_multiplication | 1 | 523824 | 0.0% | 523824 |
| zd_multiplication | 1 | 523824 | 0.0% | 523824 |
| zd_eliminant_roots | 5 | 263005 | 0.0% | 263005 |
| v_separating | 1 | 162757 | 0.0% | 162757 |
| zd_forms | 20 | 95084 | 0.0% | 136006 |
| roots_isolate | 309 | 65572 | 0.0% | 65572 |
| roots_factor | 309 | 14570 | 0.0% | 14570 |
| v_reduce | 1 | 8022 | 0.0% | 8022 |
| systems_decide | 1 | 702 | 0.0% | 1334508646 |
| systems_verify | 1 | 351 | 0.0% | 2248322996 |
| v_roots | 1 | 283 | 0.0% | 283 |
| v_match | 1 | 0 | 0.0% | 1009136661 |
| v_points | 1 | 0 | 0.0% | 2061348841 |
| zero_dim_points | 1 | 0 | 0.0% | 1333769915 |
| (outside every section) | — | 198780 | 0.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 262 |
| verifier | 5 | 20 | 226 | 8 | 70 | 8 | 18 | 70 | 10 | 70 | 258 | 1085 |

Counted: v_same_root differs: 34 of 106.

## w2e-eco-5

Outcome: solved, 4 points. Native time: 0.2 s. Work: 2508948 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_eliminant_roots | 5 | 378892 | 15.1% | 378892 |
| groebner_tracked | 1 | 368152 | 14.7% | 368152 |
| v_cofactors | 1 | 218638 | 8.7% | 218638 |
| v_rur | 1 | 173446 | 6.9% | 173446 |
| v_same_root | 22 | 129299 | 5.2% | 129299 |
| zd_rur | 1 | 129074 | 5.1% | 129074 |
| zd_eliminant | 5 | 125001 | 5.0% | 125001 |
| zd_match | 1 | 115731 | 4.6% | 115731 |
| v_hermite | 1 | 96023 | 3.8% | 96023 |
| zd_hermite | 1 | 96023 | 3.8% | 96023 |
| groebner | 1 | 88699 | 3.5% | 88699 |
| v_buchberger | 1 | 64393 | 2.6% | 64393 |
| v_substitute | 1 | 26959 | 1.1% | 26959 |
| roots_factor | 116 | 26335 | 1.0% | 26335 |
| roots_isolate | 116 | 21012 | 0.8% | 21012 |
| v_multiplication | 1 | 15921 | 0.6% | 15921 |
| zd_multiplication | 1 | 15921 | 0.6% | 15921 |
| v_signature | 1 | 11018 | 0.4% | 11018 |
| zd_signature | 1 | 11018 | 0.4% | 11018 |
| v_reduce | 1 | 10641 | 0.4% | 10641 |
| v_separating | 1 | 438 | 0.0% | 438 |
| v_roots | 1 | 87 | 0.0% | 87 |
| systems_decide | 1 | 82 | 0.0% | 960452 |
| systems_verify | 1 | 41 | 0.0% | 1115056 |
| zd_roots | 1 | 11 | 0.0% | 11 |
| v_match | 1 | 0 | 0.0% | 129299 |
| v_points | 1 | 0 | 0.0% | 330229 |
| zd_forms | 10 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 871671 |
| (outside every section) | — | 386093 | 15.4% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 11 | 78 | 7 | 8 | 7 | 14 | 8 | 4 | 8 | 17 | 20 |
| verifier | 5 | 11 | 78 | 7 | 8 | 7 | 14 | 8 | 4 | 8 | 17 | 30 |

Counted: v_same_root differs: 2 of 22.

## w2e-eco-6

Outcome: solved, 4 points. Native time: 1.2 s. Work: 27926508 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 6091715 | 21.8% | 6091715 |
| groebner_tracked | 1 | 2970800 | 10.6% | 2970800 |
| v_hermite | 1 | 2441103 | 8.7% | 2441103 |
| zd_hermite | 1 | 2441103 | 8.7% | 2441103 |
| zd_rur | 1 | 2300776 | 8.2% | 2300776 |
| zd_eliminant | 6 | 2167393 | 7.8% | 2167393 |
| zd_eliminant_roots | 6 | 1981075 | 7.1% | 1981075 |
| v_same_root | 26 | 1901515 | 6.8% | 1901515 |
| v_buchberger | 1 | 1741745 | 6.2% | 1741745 |
| zd_match | 1 | 633537 | 2.3% | 633537 |
| groebner | 1 | 597059 | 2.1% | 597059 |
| v_cofactors | 1 | 593084 | 2.1% | 593084 |
| v_substitute | 1 | 261605 | 0.9% | 261605 |
| v_multiplication | 1 | 143572 | 0.5% | 143572 |
| zd_multiplication | 1 | 143572 | 0.5% | 143572 |
| v_signature | 1 | 113792 | 0.4% | 113792 |
| zd_signature | 1 | 113792 | 0.4% | 113792 |
| roots_factor | 132 | 32330 | 0.1% | 32330 |
| roots_isolate | 132 | 24744 | 0.1% | 24744 |
| v_reduce | 1 | 8508 | 0.0% | 8508 |
| v_separating | 1 | 880 | 0.0% | 880 |
| systems_decide | 1 | 194 | 0.0% | 10378520 |
| v_roots | 1 | 131 | 0.0% | 131 |
| systems_verify | 1 | 97 | 0.0% | 16268547 |
| zd_roots | 1 | 19 | 0.0% | 19 |
| v_match | 1 | 0 | 0.0% | 1901515 |
| v_points | 1 | 0 | 0.0% | 8255846 |
| zd_forms | 12 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 9781267 |
| (outside every section) | — | 1222367 | 4.4% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 42 |
| verifier | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 87 |

Counted: v_same_root differs: 2 of 26.

## w2e-eco-7

Outcome: solved, 8 points. Native time: 32.0 s. Work: 2158032261 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 1418076007 | 65.7% | 1418076007 |
| v_same_root | 66 | 245472991 | 11.4% | 245472991 |
| groebner_tracked | 1 | 134557927 | 6.2% | 134557927 |
| v_cofactors | 1 | 95735123 | 4.4% | 95735123 |
| zd_eliminant | 7 | 51768305 | 2.4% | 51768305 |
| v_hermite | 1 | 44039305 | 2.0% | 44039305 |
| zd_hermite | 1 | 44039305 | 2.0% | 44039305 |
| zd_rur | 1 | 34124451 | 1.6% | 34124451 |
| v_buchberger | 1 | 23261209 | 1.1% | 23261209 |
| zd_match | 1 | 18297431 | 0.8% | 18297431 |
| zd_eliminant_roots | 7 | 17523737 | 0.8% | 17523737 |
| v_substitute | 1 | 10389914 | 0.5% | 10389914 |
| groebner | 1 | 5782304 | 0.3% | 5782304 |
| v_signature | 1 | 1688927 | 0.1% | 1688927 |
| zd_signature | 1 | 1688927 | 0.1% | 1688927 |
| v_multiplication | 1 | 1186079 | 0.1% | 1186079 |
| zd_multiplication | 1 | 1186079 | 0.1% | 1186079 |
| roots_factor | 382 | 94000 | 0.0% | 94000 |
| roots_isolate | 382 | 69876 | 0.0% | 69876 |
| v_reduce | 1 | 50555 | 0.0% | 50555 |
| v_separating | 1 | 1898 | 0.0% | 1898 |
| systems_decide | 1 | 450 | 0.0% | 174411024 |
| v_roots | 1 | 411 | 0.0% | 411 |
| systems_verify | 1 | 225 | 0.0% | 1974460571 |
| zd_roots | 1 | 35 | 0.0% | 35 |
| v_match | 1 | 0 | 0.0% | 245472991 |
| v_points | 1 | 0 | 0.0% | 1673941221 |
| zd_forms | 42 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 168628270 |
| (outside every section) | — | 8996790 | 0.4% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 7 | 30 | 724 | 22 | 32 | 22 | 35 | 32 | 8 | 32 | 83 | 88 |
| verifier | 7 | 30 | 724 | 22 | 32 | 22 | 35 | 32 | 8 | 32 | 83 | 286 |

Counted: v_same_root differs: 10 of 66.

## w2e-noon-3

Outcome: solved, 7 points. Native time: 4.0 s. Work: 679279022 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 325497843 | 47.9% | 325497843 |
| v_same_root | 28 | 295394258 | 43.5% | 295394258 |
| v_substitute | 1 | 42725364 | 6.3% | 42725364 |
| zd_rur | 1 | 6325749 | 0.9% | 6325749 |
| zd_eliminant | 3 | 2001733 | 0.3% | 2001733 |
| v_hermite | 1 | 1742451 | 0.3% | 1742451 |
| zd_hermite | 1 | 1742451 | 0.3% | 1742451 |
| zd_match | 1 | 1469587 | 0.2% | 1469587 |
| zd_roots | 1 | 657615 | 0.1% | 657615 |
| v_signature | 1 | 333585 | 0.0% | 333585 |
| zd_signature | 1 | 333585 | 0.0% | 333585 |
| zd_eliminant_roots | 3 | 218082 | 0.0% | 218082 |
| v_buchberger | 1 | 112264 | 0.0% | 112264 |
| v_separating | 1 | 52721 | 0.0% | 52721 |
| groebner_tracked | 1 | 30611 | 0.0% | 30611 |
| groebner | 1 | 21282 | 0.0% | 21282 |
| v_multiplication | 1 | 19787 | 0.0% | 19787 |
| zd_multiplication | 1 | 19787 | 0.0% | 19787 |
| v_cofactors | 1 | 11649 | 0.0% | 11649 |
| roots_factor | 40 | 9231 | 0.0% | 9231 |
| roots_isolate | 40 | 6912 | 0.0% | 6912 |
| v_reduce | 1 | 438 | 0.0% | 438 |
| v_roots | 1 | 249 | 0.0% | 249 |
| systems_decide | 1 | 128 | 0.0% | 12789999 |
| systems_verify | 1 | 64 | 0.0% | 665921284 |
| v_match | 1 | 0 | 0.0% | 295394258 |
| v_points | 1 | 0 | 0.0% | 663670435 |
| zd_forms | 21 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 12768589 |
| (outside every section) | — | 551596 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 77 |
| verifier | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 785 |

Counted: v_same_root differs: 5 of 28.

## w2e-reimer-3

Outcome: solved, 4 points. Native time: 0.4 s. Work: 6071309 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_rur | 1 | 674869 | 11.1% | 674869 |
| v_hermite | 1 | 613402 | 10.1% | 613402 |
| zd_hermite | 1 | 613402 | 10.1% | 613402 |
| v_same_root | 12 | 556275 | 9.2% | 556275 |
| zd_rur | 1 | 555026 | 9.1% | 555026 |
| zd_eliminant_roots | 3 | 413434 | 6.8% | 413434 |
| groebner_tracked | 1 | 323113 | 5.3% | 323113 |
| zd_eliminant | 3 | 267741 | 4.4% | 267741 |
| zd_match | 1 | 247836 | 4.1% | 247836 |
| v_cofactors | 1 | 129674 | 2.1% | 129674 |
| v_buchberger | 1 | 88560 | 1.5% | 88560 |
| v_substitute | 1 | 84527 | 1.4% | 84527 |
| groebner | 1 | 62160 | 1.0% | 62160 |
| v_signature | 1 | 38243 | 0.6% | 38243 |
| zd_signature | 1 | 38243 | 0.6% | 38243 |
| v_multiplication | 1 | 20376 | 0.3% | 20376 |
| zd_multiplication | 1 | 20376 | 0.3% | 20376 |
| roots_factor | 48 | 15079 | 0.2% | 15079 |
| roots_isolate | 48 | 9336 | 0.2% | 9336 |
| v_reduce | 1 | 3419 | 0.1% | 3419 |
| v_separating | 1 | 346 | 0.0% | 346 |
| v_roots | 1 | 339 | 0.0% | 339 |
| systems_decide | 1 | 74 | 0.0% | 2218307 |
| systems_verify | 1 | 37 | 0.0% | 2533180 |
| zd_roots | 1 | 15 | 0.0% | 15 |
| v_match | 1 | 0 | 0.0% | 556275 |
| v_points | 1 | 0 | 0.0% | 1316356 |
| zd_forms | 12 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 2156073 |
| (outside every section) | — | 1295407 | 21.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 14 |
| verifier | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 22 |

Counted: v_same_root differs: 0 of 12.

## w2e-chandra-4

Outcome: solved, 8 points. Native time: 0.9 s. Work: 20187868 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 32 | 8984085 | 44.5% | 8984085 |
| v_rur | 1 | 2120596 | 10.5% | 2120596 |
| zd_match | 1 | 1075219 | 5.3% | 1075219 |
| zd_eliminant_roots | 4 | 709544 | 3.5% | 709544 |
| zd_rur | 1 | 608574 | 3.0% | 608574 |
| v_substitute | 1 | 491694 | 2.4% | 491694 |
| zd_eliminant | 4 | 205810 | 1.0% | 205810 |
| v_hermite | 1 | 131180 | 0.6% | 131180 |
| zd_hermite | 1 | 131180 | 0.6% | 131180 |
| roots_factor | 256 | 84607 | 0.4% | 84607 |
| groebner_tracked | 1 | 80717 | 0.4% | 80717 |
| roots_isolate | 256 | 52684 | 0.3% | 52684 |
| groebner | 1 | 49981 | 0.2% | 49981 |
| v_buchberger | 1 | 42399 | 0.2% | 42399 |
| v_signature | 1 | 30802 | 0.2% | 30802 |
| zd_signature | 1 | 30802 | 0.2% | 30802 |
| v_multiplication | 1 | 13324 | 0.1% | 13324 |
| zd_multiplication | 1 | 13324 | 0.1% | 13324 |
| v_cofactors | 1 | 12672 | 0.1% | 12672 |
| v_reduce | 1 | 2502 | 0.0% | 2502 |
| v_roots | 1 | 1043 | 0.0% | 1043 |
| v_separating | 1 | 356 | 0.0% | 356 |
| systems_decide | 1 | 66 | 0.0% | 2824511 |
| systems_verify | 1 | 33 | 0.0% | 11911403 |
| zd_roots | 1 | 11 | 0.0% | 11 |
| v_match | 1 | 0 | 0.0% | 8984085 |
| v_points | 1 | 0 | 0.0% | 11597774 |
| zd_forms | 32 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 2774464 |
| (outside every section) | — | 5314663 | 26.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 201 |
| verifier | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 268 |

Counted: v_same_root differs: 0 of 32.

## w2e-chandra-5

Outcome: Canonical result rejected: Canonical result exceeds the 10000 node limit.. Native time: 18.6 s. Work: 2308801343 (equal to the baseline's (error)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 80 | 1774737855 | 76.9% | 1774737855 |
| v_rur | 1 | 403248486 | 17.5% | 403248486 |
| zd_match | 1 | 39953304 | 1.7% | 39953304 |
| v_substitute | 1 | 29304988 | 1.3% | 29304988 |
| zd_rur | 1 | 23751595 | 1.0% | 23751595 |
| zd_eliminant_roots | 5 | 16243277 | 0.7% | 16243277 |
| zd_eliminant | 5 | 9087446 | 0.4% | 9087446 |
| v_hermite | 1 | 2975873 | 0.1% | 2975873 |
| zd_hermite | 1 | 2975873 | 0.1% | 2975873 |
| v_signature | 1 | 1590885 | 0.1% | 1590885 |
| zd_signature | 1 | 1590885 | 0.1% | 1590885 |
| v_buchberger | 1 | 880374 | 0.0% | 880374 |
| groebner_tracked | 1 | 592150 | 0.0% | 592150 |
| groebner | 1 | 305037 | 0.0% | 305037 |
| v_cofactors | 1 | 79390 | 0.0% | 79390 |
| v_multiplication | 1 | 67469 | 0.0% | 67469 |
| zd_multiplication | 1 | 67469 | 0.0% | 67469 |
| v_roots | 1 | 12467 | 0.0% | 12467 |
| v_reduce | 1 | 3987 | 0.0% | 3987 |
| v_separating | 1 | 726 | 0.0% | 726 |
| systems_decide | 1 | 162 | 0.0% | 93975067 |
| systems_verify | 1 | 81 | 0.0% | 2213494731 |
| zd_roots | 1 | 19 | 0.0% | 19 |
| v_match | 1 | 0 | 0.0% | 1774737855 |
| v_points | 1 | 0 | 0.0% | 2207304522 |
| zd_forms | 80 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 93669868 |
| (outside every section) | — | 1331545 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 16 | 179 | 91 | 16 | 122 | 207 | 16 | 16 | 16 | 394 | 412 |
| verifier | 5 | 16 | 179 | 91 | 16 | 122 | 207 | 16 | 16 | 16 | 394 | 847 |

Counted: v_same_root differs: 0 of 80.

## w2e-boon

Outcome: solved, 8 points. Native time: 6.1 s. Work: 91492977 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_cofactors | 1 | 52630223 | 57.5% | 52630223 |
| groebner_tracked | 1 | 32885053 | 35.9% | 32885053 |
| v_same_root | 72 | 1796386 | 2.0% | 1796386 |
| zd_match | 1 | 506739 | 0.6% | 552762 |
| roots_isolate | 1696 | 367444 | 0.4% | 367444 |
| v_rur | 1 | 262151 | 0.3% | 262151 |
| v_substitute | 1 | 243933 | 0.3% | 243933 |
| zd_rur | 1 | 167330 | 0.2% | 167330 |
| groebner | 1 | 145713 | 0.2% | 145713 |
| zd_eliminant | 6 | 142500 | 0.2% | 142500 |
| zd_roots | 1 | 94174 | 0.1% | 94174 |
| roots_factor | 1696 | 28033 | 0.0% | 28033 |
| v_hermite | 1 | 22876 | 0.0% | 22876 |
| zd_hermite | 1 | 22876 | 0.0% | 22876 |
| zd_eliminant_roots | 6 | 21946 | 0.0% | 21946 |
| zd_forms | 48 | 18347 | 0.0% | 46023 |
| v_multiplication | 1 | 10698 | 0.0% | 10698 |
| zd_multiplication | 1 | 10698 | 0.0% | 10698 |
| v_buchberger | 1 | 9194 | 0.0% | 9194 |
| v_reduce | 1 | 4660 | 0.0% | 4660 |
| v_separating | 1 | 2795 | 0.0% | 2795 |
| v_signature | 1 | 1168 | 0.0% | 1168 |
| zd_signature | 1 | 1168 | 0.0% | 1168 |
| v_roots | 1 | 275 | 0.0% | 275 |
| systems_decide | 1 | 98 | 0.0% | 1159265 |
| systems_verify | 1 | 49 | 0.0% | 87869461 |
| v_match | 1 | 0 | 0.0% | 1796386 |
| v_points | 1 | 0 | 0.0% | 2305540 |
| zero_dim_points | 1 | 0 | 0.0% | 1013454 |
| (outside every section) | — | 2096450 | 2.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 79 |
| verifier | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 152 |

Counted: v_same_root differs: 12 of 72.

## w2e-heart

Outcome: solved, 2 points. Native time: 15.0 s. Work: 895225363 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner_tracked | 1 | 778934118 | 87.0% | 778934118 |
| v_cofactors | 1 | 104991999 | 11.7% | 104991999 |
| groebner | 1 | 5991503 | 0.7% | 5991503 |
| v_substitute | 1 | 1147197 | 0.1% | 1147197 |
| v_same_root | 16 | 984362 | 0.1% | 984362 |
| v_rur | 1 | 625877 | 0.1% | 625877 |
| v_reduce | 1 | 466185 | 0.1% | 466185 |
| zd_rur | 1 | 393881 | 0.0% | 393881 |
| zd_eliminant | 8 | 227318 | 0.0% | 227318 |
| zd_eliminant_roots | 8 | 135269 | 0.0% | 135269 |
| zd_match | 1 | 117984 | 0.0% | 117984 |
| v_multiplication | 1 | 28611 | 0.0% | 28611 |
| zd_multiplication | 1 | 28611 | 0.0% | 28611 |
| v_hermite | 1 | 19067 | 0.0% | 19067 |
| zd_hermite | 1 | 19067 | 0.0% | 19067 |
| roots_factor | 64 | 18769 | 0.0% | 18769 |
| roots_isolate | 64 | 11952 | 0.0% | 11952 |
| v_buchberger | 1 | 4500 | 0.0% | 4500 |
| v_signature | 1 | 3776 | 0.0% | 3776 |
| zd_signature | 1 | 3776 | 0.0% | 3776 |
| v_separating | 1 | 414 | 0.0% | 414 |
| v_roots | 1 | 153 | 0.0% | 153 |
| systems_decide | 1 | 66 | 0.0% | 6917482 |
| systems_verify | 1 | 33 | 0.0% | 887206292 |
| zd_roots | 1 | 7 | 0.0% | 7 |
| v_match | 1 | 0 | 0.0% | 984362 |
| v_points | 1 | 0 | 0.0% | 2758003 |
| zd_forms | 16 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 925913 |
| (outside every section) | — | 1070868 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 268 |
| verifier | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 379 |

Counted: v_same_root differs: 0 of 16.

## w2e-katsura-4-c

Outcome: solved, 16 points. Native time: 4.7 s. Work: 153986390 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 107 | 87034497 | 56.5% | 87034497 |
| v_rur | 1 | 22823579 | 14.8% | 22823579 |
| zd_match | 1 | 14544227 | 9.4% | 14615939 |
| zd_rur | 1 | 4178600 | 2.7% | 4178600 |
| zd_eliminant | 5 | 3408144 | 2.2% | 3408144 |
| v_hermite | 1 | 2837499 | 1.8% | 2837499 |
| zd_hermite | 1 | 2837499 | 1.8% | 2837499 |
| v_substitute | 1 | 1899121 | 1.2% | 1899121 |
| zd_eliminant_roots | 5 | 1798084 | 1.2% | 1798084 |
| groebner_tracked | 1 | 1238615 | 0.8% | 1238615 |
| v_buchberger | 1 | 643385 | 0.4% | 643385 |
| groebner | 1 | 331465 | 0.2% | 331465 |
| roots_isolate | 1124 | 233436 | 0.2% | 233436 |
| v_signature | 1 | 195529 | 0.1% | 195529 |
| zd_signature | 1 | 195529 | 0.1% | 195529 |
| v_cofactors | 1 | 190963 | 0.1% | 190963 |
| v_multiplication | 1 | 112713 | 0.1% | 112713 |
| zd_multiplication | 1 | 112713 | 0.1% | 112713 |
| roots_factor | 1124 | 98661 | 0.1% | 98661 |
| zd_forms | 66 | 41594 | 0.0% | 71712 |
| v_reduce | 1 | 4502 | 0.0% | 4502 |
| v_roots | 1 | 1055 | 0.0% | 1055 |
| v_separating | 1 | 726 | 0.0% | 726 |
| systems_decide | 1 | 162 | 0.0% | 27478154 |
| systems_verify | 1 | 81 | 0.0% | 116982265 |
| zd_roots | 1 | 19 | 0.0% | 19 |
| v_match | 1 | 0 | 0.0% | 87034497 |
| v_points | 1 | 0 | 0.0% | 111758978 |
| zero_dim_points | 1 | 0 | 0.0% | 27146527 |
| (outside every section) | — | 9223992 | 6.0% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 46 |
| verifier | 5 | 13 | 157 | 36 | 16 | 43 | 95 | 16 | 12 | 16 | 46 | 251 |

Counted: v_same_root differs: 27 of 107.

## w2e-eco-6-c

Outcome: solved, 16 points. Native time: 2.4 s. Work: 64672385 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_match | 1 | 20987376 | 32.5% | 20987376 |
| v_same_root | 146 | 13942143 | 21.6% | 13942143 |
| v_rur | 1 | 6091715 | 9.4% | 6091715 |
| groebner_tracked | 1 | 2970800 | 4.6% | 2970800 |
| v_hermite | 1 | 2441103 | 3.8% | 2441103 |
| zd_hermite | 1 | 2441103 | 3.8% | 2441103 |
| zd_rur | 1 | 2300776 | 3.6% | 2300776 |
| zd_eliminant | 6 | 2167393 | 3.4% | 2167393 |
| zd_eliminant_roots | 6 | 1981075 | 3.1% | 1981075 |
| v_buchberger | 1 | 1741745 | 2.7% | 1741745 |
| groebner | 1 | 597059 | 0.9% | 597059 |
| v_cofactors | 1 | 593084 | 0.9% | 593084 |
| v_substitute | 1 | 261605 | 0.4% | 261605 |
| v_multiplication | 1 | 143572 | 0.2% | 143572 |
| zd_multiplication | 1 | 143572 | 0.2% | 143572 |
| v_signature | 1 | 113792 | 0.2% | 113792 |
| zd_signature | 1 | 113792 | 0.2% | 113792 |
| roots_factor | 131 | 32327 | 0.0% | 32327 |
| roots_isolate | 131 | 24534 | 0.0% | 24534 |
| v_reduce | 1 | 8508 | 0.0% | 8508 |
| v_separating | 1 | 880 | 0.0% | 880 |
| v_roots | 1 | 575 | 0.0% | 575 |
| systems_decide | 1 | 194 | 0.0% | 30732359 |
| systems_verify | 1 | 97 | 0.0% | 28309619 |
| zd_roots | 1 | 19 | 0.0% | 19 |
| v_match | 1 | 0 | 0.0% | 13942143 |
| v_points | 1 | 0 | 0.0% | 20296918 |
| zd_forms | 84 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 30135106 |
| (outside every section) | — | 5573546 | 8.6% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 42 |
| verifier | 6 | 20 | 263 | 19 | 16 | 19 | 30 | 16 | 4 | 16 | 38 | 87 |

Counted: v_same_root differs: 50 of 146.

## w2e-noon-3-c

Outcome: solved, 21 points. Native time: 11.4 s. Work: 1963108708 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 170 | 1555610156 | 79.2% | 1555610156 |
| v_rur | 1 | 325497843 | 16.6% | 325497843 |
| v_substitute | 1 | 42725364 | 2.2% | 42725364 |
| zd_match | 1 | 24414919 | 1.2% | 24414919 |
| zd_rur | 1 | 6325749 | 0.3% | 6325749 |
| zd_eliminant | 3 | 2001733 | 0.1% | 2001733 |
| v_hermite | 1 | 1742451 | 0.1% | 1742451 |
| zd_hermite | 1 | 1742451 | 0.1% | 1742451 |
| zd_roots | 1 | 657615 | 0.0% | 657615 |
| v_signature | 1 | 333585 | 0.0% | 333585 |
| zd_signature | 1 | 333585 | 0.0% | 333585 |
| zd_eliminant_roots | 3 | 218082 | 0.0% | 218082 |
| v_buchberger | 1 | 112264 | 0.0% | 112264 |
| v_separating | 1 | 52721 | 0.0% | 52721 |
| groebner_tracked | 1 | 30611 | 0.0% | 30611 |
| groebner | 1 | 21282 | 0.0% | 21282 |
| v_multiplication | 1 | 19787 | 0.0% | 19787 |
| zd_multiplication | 1 | 19787 | 0.0% | 19787 |
| v_cofactors | 1 | 11649 | 0.0% | 11649 |
| roots_factor | 48 | 11128 | 0.0% | 11128 |
| roots_isolate | 48 | 8220 | 0.0% | 8220 |
| v_roots | 1 | 771 | 0.0% | 771 |
| v_reduce | 1 | 438 | 0.0% | 438 |
| systems_decide | 1 | 128 | 0.0% | 35735331 |
| systems_verify | 1 | 64 | 0.0% | 1926137704 |
| v_match | 1 | 0 | 0.0% | 1555610156 |
| v_points | 1 | 0 | 0.0% | 1923886855 |
| zd_forms | 63 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 35713921 |
| (outside every section) | — | 1216325 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 77 |
| verifier | 3 | 11 | 85 | 13 | 21 | 13 | 49 | 21 | 7 | 21 | 73 | 785 |

Counted: v_same_root differs: 104 of 170.

## w2e-reimer-3-c

Outcome: solved, 12 points. Native time: 0.5 s. Work: 13718058 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| zd_match | 1 | 3426165 | 25.0% | 3426165 |
| v_same_root | 48 | 2171173 | 15.8% | 2171173 |
| v_rur | 1 | 674869 | 4.9% | 674869 |
| v_hermite | 1 | 613402 | 4.5% | 613402 |
| zd_hermite | 1 | 613402 | 4.5% | 613402 |
| zd_rur | 1 | 555026 | 4.0% | 555026 |
| zd_eliminant_roots | 3 | 413434 | 3.0% | 413434 |
| groebner_tracked | 1 | 323113 | 2.4% | 323113 |
| zd_eliminant | 3 | 267741 | 2.0% | 267741 |
| v_cofactors | 1 | 129674 | 0.9% | 129674 |
| v_buchberger | 1 | 88560 | 0.6% | 88560 |
| v_substitute | 1 | 84527 | 0.6% | 84527 |
| groebner | 1 | 62160 | 0.5% | 62160 |
| v_signature | 1 | 38243 | 0.3% | 38243 |
| zd_signature | 1 | 38243 | 0.3% | 38243 |
| v_multiplication | 1 | 20376 | 0.1% | 20376 |
| zd_multiplication | 1 | 20376 | 0.1% | 20376 |
| roots_factor | 48 | 15079 | 0.1% | 15079 |
| roots_isolate | 48 | 9336 | 0.1% | 9336 |
| v_reduce | 1 | 3419 | 0.0% | 3419 |
| v_roots | 1 | 987 | 0.0% | 987 |
| v_separating | 1 | 346 | 0.0% | 346 |
| systems_decide | 1 | 74 | 0.0% | 5396636 |
| systems_verify | 1 | 37 | 0.0% | 4148726 |
| zd_roots | 1 | 15 | 0.0% | 15 |
| v_match | 1 | 0 | 0.0% | 2171173 |
| v_points | 1 | 0 | 0.0% | 2931902 |
| zd_forms | 36 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 5334402 |
| (outside every section) | — | 4148281 | 30.2% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 14 |
| verifier | 3 | 7 | 69 | 8 | 12 | 8 | 20 | 12 | 4 | 12 | 13 | 22 |

Counted: v_same_root differs: 12 of 48.

## w2e-chandra-4-c

Outcome: solved, 8 points. Native time: 0.6 s. Work: 20174205 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_same_root | 32 | 8984085 | 44.5% | 8984085 |
| v_rur | 1 | 2120596 | 10.5% | 2120596 |
| zd_match | 1 | 1075219 | 5.3% | 1075219 |
| zd_eliminant_roots | 4 | 709544 | 3.5% | 709544 |
| zd_rur | 1 | 608574 | 3.0% | 608574 |
| v_substitute | 1 | 491694 | 2.4% | 491694 |
| zd_eliminant | 4 | 205810 | 1.0% | 205810 |
| v_hermite | 1 | 131180 | 0.7% | 131180 |
| zd_hermite | 1 | 131180 | 0.7% | 131180 |
| roots_factor | 256 | 84607 | 0.4% | 84607 |
| groebner_tracked | 1 | 80717 | 0.4% | 80717 |
| roots_isolate | 256 | 52684 | 0.3% | 52684 |
| groebner | 1 | 49981 | 0.2% | 49981 |
| v_buchberger | 1 | 42399 | 0.2% | 42399 |
| v_signature | 1 | 30802 | 0.2% | 30802 |
| zd_signature | 1 | 30802 | 0.2% | 30802 |
| v_multiplication | 1 | 13324 | 0.1% | 13324 |
| zd_multiplication | 1 | 13324 | 0.1% | 13324 |
| v_cofactors | 1 | 12672 | 0.1% | 12672 |
| v_reduce | 1 | 2502 | 0.0% | 2502 |
| v_roots | 1 | 1043 | 0.0% | 1043 |
| v_separating | 1 | 356 | 0.0% | 356 |
| systems_decide | 1 | 66 | 0.0% | 2824511 |
| systems_verify | 1 | 33 | 0.0% | 11911403 |
| zd_roots | 1 | 11 | 0.0% | 11 |
| v_match | 1 | 0 | 0.0% | 8984085 |
| v_points | 1 | 0 | 0.0% | 11597774 |
| zd_forms | 32 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 2774464 |
| (outside every section) | — | 5301000 | 26.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 201 |
| verifier | 4 | 8 | 56 | 63 | 8 | 90 | 136 | 8 | 8 | 8 | 183 | 268 |

Counted: v_same_root differs: 0 of 32.

## w2e-boon-c

Outcome: solved, 8 points. Native time: 4.2 s. Work: 91481100 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| v_cofactors | 1 | 52630223 | 57.5% | 52630223 |
| groebner_tracked | 1 | 32885053 | 35.9% | 32885053 |
| v_same_root | 72 | 1796386 | 2.0% | 1796386 |
| zd_match | 1 | 506739 | 0.6% | 552762 |
| roots_isolate | 1696 | 367444 | 0.4% | 367444 |
| v_rur | 1 | 262151 | 0.3% | 262151 |
| v_substitute | 1 | 243933 | 0.3% | 243933 |
| zd_rur | 1 | 167330 | 0.2% | 167330 |
| groebner | 1 | 145713 | 0.2% | 145713 |
| zd_eliminant | 6 | 142500 | 0.2% | 142500 |
| zd_roots | 1 | 94174 | 0.1% | 94174 |
| roots_factor | 1696 | 28033 | 0.0% | 28033 |
| v_hermite | 1 | 22876 | 0.0% | 22876 |
| zd_hermite | 1 | 22876 | 0.0% | 22876 |
| zd_eliminant_roots | 6 | 21946 | 0.0% | 21946 |
| zd_forms | 48 | 18347 | 0.0% | 46023 |
| v_multiplication | 1 | 10698 | 0.0% | 10698 |
| zd_multiplication | 1 | 10698 | 0.0% | 10698 |
| v_buchberger | 1 | 9194 | 0.0% | 9194 |
| v_reduce | 1 | 4660 | 0.0% | 4660 |
| v_separating | 1 | 2795 | 0.0% | 2795 |
| v_signature | 1 | 1168 | 0.0% | 1168 |
| zd_signature | 1 | 1168 | 0.0% | 1168 |
| v_roots | 1 | 275 | 0.0% | 275 |
| systems_decide | 1 | 98 | 0.0% | 1159265 |
| systems_verify | 1 | 49 | 0.0% | 87869461 |
| v_match | 1 | 0 | 0.0% | 1796386 |
| v_points | 1 | 0 | 0.0% | 2305540 |
| zero_dim_points | 1 | 0 | 0.0% | 1013454 |
| (outside every section) | — | 2084573 | 2.3% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 79 |
| verifier | 6 | 12 | 31 | 9 | 8 | 13 | 11 | 8 | 8 | 8 | 87 | 152 |

Counted: v_same_root differs: 12 of 72.

## w2e-heart-c

Outcome: solved, 4 points. Native time: 11.9 s. Work: 896957864 (equal to the baseline's (solved)).

| Section | Calls | Exclusive | Share | Inclusive |
| --- | --- | --- | --- | --- |
| groebner_tracked | 1 | 778934118 | 86.8% | 778934118 |
| v_cofactors | 1 | 104991999 | 11.7% | 104991999 |
| groebner | 1 | 5991503 | 0.7% | 5991503 |
| v_same_root | 32 | 2036484 | 0.2% | 2036484 |
| v_substitute | 1 | 1147197 | 0.1% | 1147197 |
| v_rur | 1 | 625877 | 0.1% | 625877 |
| zd_match | 1 | 544064 | 0.1% | 544064 |
| v_reduce | 1 | 466185 | 0.1% | 466185 |
| zd_rur | 1 | 393881 | 0.0% | 393881 |
| zd_eliminant | 8 | 227318 | 0.0% | 227318 |
| zd_eliminant_roots | 8 | 135269 | 0.0% | 135269 |
| v_multiplication | 1 | 28611 | 0.0% | 28611 |
| zd_multiplication | 1 | 28611 | 0.0% | 28611 |
| v_hermite | 1 | 19067 | 0.0% | 19067 |
| zd_hermite | 1 | 19067 | 0.0% | 19067 |
| roots_factor | 64 | 18769 | 0.0% | 18769 |
| roots_isolate | 64 | 11952 | 0.0% | 11952 |
| v_buchberger | 1 | 4500 | 0.0% | 4500 |
| v_signature | 1 | 3776 | 0.0% | 3776 |
| zd_signature | 1 | 3776 | 0.0% | 3776 |
| v_separating | 1 | 414 | 0.0% | 414 |
| v_roots | 1 | 299 | 0.0% | 299 |
| systems_decide | 1 | 66 | 0.0% | 7343562 |
| systems_verify | 1 | 33 | 0.0% | 888258560 |
| zd_roots | 1 | 7 | 0.0% | 7 |
| v_match | 1 | 0 | 0.0% | 2036484 |
| v_points | 1 | 0 | 0.0% | 3810271 |
| zd_forms | 32 | 0 | 0.0% | 0 |
| zero_dim_points | 1 | 0 | 0.0% | 1351993 |
| (outside every section) | — | 1325021 | 0.1% | — |

| Pass | width | basis | basis_terms | basis_bits | d | matrix_bits | hermite_bits | rank | real | eliminant_degree | eliminant_bits | rur_bits |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| solver | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 268 |
| verifier | 8 | 9 | 36 | 238 | 4 | 442 | 451 | 4 | 2 | 4 | 182 | 379 |

Counted: v_same_root differs: 0 of 32.

