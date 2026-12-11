# W2c measurement: the method settings and the cap

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## How

`REZANOVA_MEASURE_REPORT=… cargo test --profile vectors -p rezanova-equation --features profile --test multivariate_measure -- --ignored --nocapture` on commit 13/n (`690c22da`), 139 s. The `vectors` profile is optimised with overflow checks, so its times run about 3–4 times a release build's (Fateman: 0.85–1.4 s in release, 3.1–5.5 s here). Every setting gave the same factorization on every case (the harness asserts it).

## Reading

- **The recorded runs' polynomials** (213 distinct, two or more variables, at the three wiring points) are all small: at most 141,954 work units (Lecerf for two variables) or 90,093 (EEZ); 0.87M and 0.72M in total.
- **Two variables:** EEZ beats Lecerf 2010 on every dense product (degree 8, two factors: 2.9M against 14.1M; degree 6, three factors: 1.9M against 14.7M), and equals it elsewhere.
- **Three or more variables** (with EEZ for the bivariate image): the hybrid beats EEZ on the Wang-shape leading coefficient (1.20M against 1.33M), three factors in four variables (0.44M against 0.93M), three dense factors in three variables (7.7M against 16.0M) and two in four (38.1M against 44.7M); they tie on the five-variable and two-factor three-variable cases; EEZ is 6% lighter on Fateman (102.7M against 109.4M). Totals: EEZ/Hybrid 169.6M, EEZ/EEZ 178.3M, Lecerf/EEZ 202.8M, Lecerf/Hybrid 337.8M.
- **Work against time:** after 13/n the factorizers run at about 120–175M units a second in release (Fateman), so a cap of 10⁸ units is about a second natively.


Work units and native milliseconds per setting (bivariate method / several-variable method). "stopped" is past the page's budget (2·10¹⁰).

| Group | Case | Vars | Total degree | Terms | Factors | Lecerf/Hybrid | Lecerf/EEZ | EEZ/Hybrid | EEZ/EEZ |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| stress | Lee 2x²y − x² + 6xy − 44y + 1 | 2 | 3 | 5 | 1 | 425 / 0.1 | 425 / 0.0 | 425 / 0.0 | 425 / 0.1 |
| stress | Gao (y² − x)² − 2(x + 1)² | 2 | 4 | 5 | 1 | 1179 / 0.1 | 1179 / 0.1 | 1179 / 0.1 | 1179 / 0.1 |
| stress | (x + y)⁴ + 1 | 2 | 4 | 6 | 1 | 6133 / 0.3 | 6133 / 0.3 | 6133 / 0.3 | 6133 / 0.3 |
| stress | three bivariate factors | 2 | 9 | 29 | 3 | 814706 / 12.9 | 814706 / 12.8 | 184978 / 5.5 | 184978 / 5.6 |
| stress | Wang-shape leading coefficient | 3 | 13 | 66 | 3 | 1186121 / 37.8 | 1331409 / 49.2 | 1195952 / 41.7 | 1331409 / 51.4 |
| stress | three factors, 4 variables | 4 | 7 | 44 | 3 | 366218 / 16.5 | 931421 / 34.2 | 444793 / 15.6 | 931421 / 32.2 |
| stress | Kaltofen gives up | 3 | 5 | 17 | 2 | 9186 / 0.4 | 9186 / 0.4 | 9186 / 0.4 | 9186 / 0.3 |
| stress | (x + y + z)⁴ + 1 | 3 | 4 | 16 | 1 | 9370 / 0.4 | 9370 / 0.3 | 9370 / 0.4 | 9370 / 0.4 |
| stress | dense: 2 factors, 2 variables, degree 8 | 2 | 16 | 151 | 2 | 14050107 / 214.5 | 14050107 / 213.3 | 2885402 / 67.2 | 2885402 / 70.5 |
| stress | dense: 3 factors, 2 variables, degree 6 | 2 | 18 | 189 | 3 | 14668834 / 274.6 | 14668834 / 340.6 | 1935462 / 56.3 | 1935462 / 47.9 |
| stress | dense: 2 factors, 3 variables, degree 4 | 3 | 8 | 162 | 2 | 2613531 / 59.3 | 2147148 / 50.9 | 2236035 / 54.1 | 2147148 / 49.6 |
| stress | dense: 3 factors, 3 variables, degree 3 | 3 | 9 | 218 | 3 | 9219782 / 132.0 | 15960344 / 426.9 | 7714330 / 140.3 | 15960344 / 408.2 |
| stress | dense: 2 factors, 4 variables, degree 3 | 4 | 6 | 208 | 2 | 38254776 / 1240.2 | 44736514 / 1608.6 | 38097227 / 1280.4 | 44736514 / 1346.6 |
| stress | dense: 2 factors, 5 variables, degree 2 | 5 | 4 | 123 | 2 | 5520414 / 222.7 | 5452710 / 239.8 | 5490178 / 222.1 | 5452710 / 202.9 |
| stress | Fateman f(f + 1), f = (1 + x + y + z)²⁰ + 1 | 3 | 40 | 12341 | 3 | 251066645 / 5529.7 | 102664230 / 3132.1 | 109362960 / 3365.5 | 102664230 / 3233.6 |
| profile | cad:responses:L57/real | 5 | 5 | 7 | 1 | 12396 / 0.7 | 12396 / 0.6 | 12396 / 0.6 | 12396 / 0.6 |
| profile | cad:responses:L1289/real | 2 | 1 | 2 | 1 | 433 / 0.1 | 433 / 0.0 | 433 / 0.0 | 433 / 0.0 |
| profile | cad:responses:L57/real | 4 | 5 | 3 | 1 | 1445 / 0.1 | 1445 / 0.1 | 1445 / 0.1 | 1445 / 0.1 |
| profile | cad:responses:L1255/real | 4 | 7 | 6 | 1 | 2097 / 0.1 | 2097 / 0.1 | 2097 / 0.1 | 2097 / 0.1 |
| profile | product:responses:Q1/real | 4 | 3 | 3 | 1 | 1378 / 0.1 | 1378 / 0.1 | 1378 / 0.1 | 1378 / 0.1 |
| profile | product:responses:L66/real | 4 | 4 | 3 | 1 | 1447 / 0.1 | 1447 / 0.1 | 1447 / 0.1 | 1447 / 0.1 |
| profile | product:responses:L782/real | 4 | 2 | 8 | 2 | 5481 / 0.3 | 5481 / 0.3 | 5481 / 0.3 | 5481 / 0.3 |
| profile | cad:responses:L57/real | 2 | 3 | 4 | 3 | 10122 / 0.5 | 10122 / 0.5 | 10122 / 0.5 | 10122 / 0.5 |
| profile | cad:responses:L57/real | 5 | 5 | 7 | 1 | 7870 / 0.5 | 7870 / 0.4 | 7870 / 0.4 | 7870 / 0.4 |
| profile | cad:responses:L1180/real | 4 | 45 | 2 | 1 | 37081 / 1.1 | 37081 / 1.0 | 37081 / 1.0 | 37081 / 1.2 |
| profile | cad:responses:L57/real | 2 | 4 | 5 | 4 | 14695 / 0.7 | 14695 / 0.6 | 14695 / 0.6 | 14695 / 0.6 |
| profile | cad:responses:L129/real | 3 | 3 | 7 | 1 | 5635 / 0.3 | 5635 / 0.3 | 5635 / 0.2 | 5635 / 0.2 |
| profile | cad:responses:L620/real | 3 | 5 | 9 | 1 | 4469 / 0.2 | 4469 / 0.2 | 4469 / 1.3 | 4469 / 0.4 |
| profile | cad:responses:L885/real | 3 | 3 | 2 | 1 | 273 / 0.1 | 273 / 0.0 | 273 / 0.0 | 273 / 0.0 |
| profile | cad:responses:L1362/real | 3 | 2 | 3 | 1 | 610 / 0.1 | 610 / 0.1 | 610 / 0.1 | 610 / 0.1 |
| profile | cad:responses:L580/real | 3 | 3 | 5 | 1 | 1309 / 0.1 | 1309 / 0.1 | 1309 / 0.1 | 1309 / 0.1 |
| profile | cad:responses:L580/real | 3 | 3 | 5 | 1 | 1292 / 0.1 | 1292 / 0.1 | 1292 / 0.1 | 1292 / 0.1 |
| profile | cad:responses:L129/real | 3 | 3 | 7 | 1 | 4245 / 0.3 | 4245 / 0.6 | 4245 / 0.4 | 4245 / 0.2 |
| profile | cad:responses:L620/real | 3 | 5 | 9 | 1 | 4581 / 0.2 | 4581 / 0.2 | 4581 / 0.2 | 4581 / 0.2 |
| profile | cad:responses:L1171/real | 3 | 4 | 5 | 1 | 1451 / 0.1 | 1451 / 0.1 | 1451 / 0.1 | 1451 / 0.1 |
| profile | cad:responses:L1171/real | 3 | 4 | 5 | 1 | 1431 / 0.1 | 1431 / 0.1 | 1431 / 0.1 | 1431 / 0.1 |
| profile | cad:responses:L499/real | 3 | 4 | 6 | 1 | 1846 / 0.1 | 1846 / 0.1 | 1846 / 0.1 | 1846 / 0.1 |
| profile | cad:responses:L499/real | 3 | 4 | 6 | 1 | 1824 / 0.1 | 1824 / 0.1 | 1824 / 0.1 | 1824 / 0.1 |
| profile | product:responses:L499/real | 3 | 4 | 6 | 1 | 1802 / 0.1 | 1802 / 0.1 | 1802 / 0.1 | 1802 / 0.1 |
| profile | cad:responses:L1255/real | 4 | 7 | 6 | 1 | 4681 / 0.2 | 4681 / 0.2 | 4681 / 0.2 | 4681 / 0.2 |
| profile | cad:responses:L66/real | 4 | 4 | 3 | 1 | 2208 / 0.1 | 2208 / 0.1 | 2208 / 0.1 | 2208 / 0.1 |
| profile | cad:responses:L459/real | 7 | 5 | 2 | 1 | 7038 / 0.5 | 7038 / 0.5 | 7038 / 0.5 | 7038 / 0.5 |
| profile | cad:responses:L903/real | 3 | 12 | 3 | 1 | 4349 / 0.2 | 4349 / 0.2 | 4349 / 0.2 | 4349 / 0.2 |
| profile | cad:responses:L57/real | 2 | 1 | 2 | 1 | 280 / 0.0 | 280 / 0.0 | 280 / 0.1 | 280 / 0.0 |
| profile | cad:responses:L1255/real | 3 | 1 | 3 | 1 | 615 / 0.0 | 615 / 0.0 | 615 / 0.0 | 615 / 0.0 |
| profile | product:responses:L775/real | 3 | 1 | 3 | 1 | 605 / 0.0 | 605 / 0.0 | 605 / 0.0 | 605 / 0.0 |
| profile | cad:responses:L1387/real | 3 | 1 | 3 | 1 | 589 / 0.0 | 589 / 0.0 | 589 / 0.0 | 589 / 0.0 |
| profile | product:responses:L119/real | 3 | 1 | 3 | 1 | 563 / 0.0 | 563 / 0.0 | 563 / 0.0 | 563 / 0.0 |
| profile | cad:responses:L580/real | 2 | 1 | 2 | 1 | 307 / 0.0 | 307 / 0.0 | 307 / 0.0 | 307 / 0.0 |
| profile | product:benchmark:p1-param-005 | 3 | 2 | 2 | 1 | 366 / 0.0 | 366 / 0.0 | 366 / 0.0 | 366 / 0.0 |
| profile | product:benchmark:w3-par-004 | 3 | 2 | 3 | 1 | 636 / 0.0 | 636 / 0.0 | 636 / 0.0 | 636 / 0.0 |
| profile | product:responses:L658/real | 3 | 3 | 3 | 1 | 669 / 0.0 | 669 / 0.1 | 669 / 0.0 | 669 / 0.0 |
| profile | cad:responses:L57/real | 3 | 5 | 2 | 1 | 378 / 0.0 | 378 / 0.0 | 378 / 0.0 | 378 / 0.0 |
| profile | product:responses:L903/real | 3 | 12 | 3 | 1 | 1216 / 0.1 | 1216 / 0.1 | 1216 / 0.1 | 1216 / 0.1 |
| profile | product:responses:L852/real | 3 | 4 | 3 | 1 | 736 / 0.0 | 736 / 0.0 | 736 / 0.0 | 736 / 0.0 |
| profile | product:responses:L112/real | 3 | 6 | 3 | 1 | 897 / 0.0 | 897 / 0.0 | 897 / 0.0 | 897 / 0.0 |
| profile | cad:responses:L320/real | 3 | 3 | 3 | 1 | 645 / 0.0 | 645 / 0.0 | 645 / 0.0 | 645 / 0.0 |
| profile | cad:benchmark:w3-qe-009 | 3 | 2 | 3 | 1 | 991 / 0.1 | 991 / 0.0 | 991 / 0.0 | 991 / 0.1 |
| profile | cad:benchmark:w3-qe-008 | 3 | 2 | 4 | 1 | 1986 / 0.1 | 1986 / 0.1 | 1986 / 0.1 | 1986 / 0.1 |
| profile | cad:benchmark:w3-qe-008 | 3 | 2 | 4 | 1 | 1301 / 0.1 | 1301 / 0.1 | 1301 / 0.1 | 1301 / 0.1 |
| profile | product:responses:L783/real | 3 | 2 | 6 | 2 | 8684 / 0.4 | 8684 / 0.4 | 8684 / 0.3 | 8684 / 0.3 |
| profile | product:responses:L778/real | 3 | 2 | 4 | 2 | 4699 / 0.2 | 4699 / 0.2 | 4699 / 0.2 | 4699 / 0.2 |
| profile | cad:responses:L443/real | 2 | 2 | 2 | 1 | 870 / 0.1 | 870 / 0.1 | 870 / 0.1 | 870 / 0.1 |
| profile | cad:responses:L658/real | 3 | 3 | 3 | 1 | 1012 / 0.1 | 1012 / 0.1 | 1012 / 0.0 | 1012 / 0.0 |
| profile | product:responses:L775/real | 3 | 3 | 7 | 3 | 8012 / 0.4 | 8012 / 0.4 | 8012 / 0.4 | 8012 / 0.4 |
| profile | cad:responses:L320/real | 3 | 3 | 3 | 1 | 1130 / 0.1 | 1130 / 0.1 | 1130 / 0.1 | 1130 / 0.1 |
| profile | cad:responses:L852/real | 3 | 4 | 3 | 1 | 2151 / 0.1 | 2151 / 0.1 | 2151 / 0.1 | 2151 / 0.1 |
| profile | cad:responses:L1255/real | 3 | 5 | 11 | 5 | 13509 / 0.7 | 13509 / 0.6 | 13509 / 0.6 | 13509 / 0.7 |
| profile | cad:responses:L686/real | 2 | 5 | 2 | 1 | 1013 / 0.1 | 1013 / 0.1 | 1013 / 0.1 | 1013 / 0.1 |
| profile | cad:responses:L112/real | 3 | 6 | 3 | 1 | 2755 / 0.1 | 2755 / 0.1 | 2755 / 0.1 | 2755 / 0.1 |
| profile | cells:responses:L152/real | 2 | 1 | 3 | 1 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 |
| profile | cells:responses:L863/real | 2 | 1 | 3 | 1 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 |
| profile | cad:responses:L303/real | 2 | 1 | 3 | 1 | 203 / 0.0 | 203 / 0.0 | 203 / 0.0 | 203 / 0.0 |
| profile | cells:responses:L776/real | 2 | 5 | 10 | 4 | 2449 / 0.1 | 2449 / 0.1 | 2449 / 0.1 | 2449 / 0.1 |
| profile | cells:responses:L1159/real | 2 | 2 | 3 | 1 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 |
| profile | cells:responses:L1477/real | 2 | 5 | 4 | 1 | 276 / 0.0 | 276 / 0.0 | 276 / 0.0 | 276 / 0.0 |
| profile | cells:responses:L492/real | 2 | 2 | 3 | 1 | 216 / 0.0 | 216 / 0.0 | 216 / 0.0 | 216 / 0.0 |
| profile | cells:responses:L495/real | 2 | 2 | 4 | 2 | 791 / 0.1 | 791 / 0.1 | 791 / 0.1 | 791 / 0.1 |
| profile | cad:benchmark:w2-cad-001 | 2 | 2 | 3 | 1 | 456 / 0.1 | 456 / 0.1 | 456 / 0.1 | 456 / 0.1 |
| profile | cad:responses:L129/real | 2 | 3 | 4 | 1 | 4850 / 0.3 | 4850 / 0.3 | 4850 / 0.2 | 4850 / 0.2 |
| profile | cad:responses:L129/real | 2 | 3 | 5 | 2 | 20751 / 0.7 | 20751 / 0.6 | 12418 / 0.7 | 12418 / 0.6 |
| profile | cad:responses:L620/real | 2 | 5 | 4 | 1 | 3514 / 0.2 | 3514 / 0.2 | 3514 / 0.2 | 3514 / 0.2 |
| profile | cad:responses:L620/real | 2 | 5 | 7 | 2 | 72804 / 1.6 | 72804 / 1.5 | 39571 / 1.2 | 39571 / 1.2 |
| profile | cells:responses:L84/real | 2 | 2 | 2 | 1 | 160 / 0.0 | 160 / 0.0 | 160 / 0.0 | 160 / 0.0 |
| profile | cells:responses:L209/real | 2 | 2 | 3 | 1 | 234 / 0.0 | 234 / 0.0 | 234 / 0.0 | 234 / 0.0 |
| profile | cad:responses:L499/real | 2 | 6 | 9 | 5 | 6866 / 0.3 | 6866 / 0.3 | 6866 / 0.3 | 6866 / 0.3 |
| profile | cells:responses:L210/real | 2 | 1 | 3 | 1 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 |
| profile | cells:responses:L1179/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cells:responses:L330/real | 2 | 2 | 2 | 1 | 216 / 0.0 | 216 / 0.0 | 216 / 0.0 | 216 / 0.0 |
| profile | cad:responses:L1171/real | 2 | 6 | 8 | 1 | 4312 / 0.2 | 4312 / 0.2 | 4312 / 0.2 | 4312 / 0.2 |
| profile | cad:responses:L1171/real | 2 | 6 | 8 | 1 | 3756 / 0.2 | 3756 / 0.2 | 3756 / 0.2 | 3756 / 0.2 |
| profile | cells:responses:L140/real | 2 | 3 | 3 | 1 | 522 / 0.1 | 522 / 0.1 | 522 / 0.1 | 522 / 0.1 |
| profile | cells:responses:L682/real | 2 | 3 | 3 | 1 | 300 / 0.0 | 300 / 0.0 | 300 / 0.0 | 300 / 0.0 |
| profile | cells:responses:L1346/real | 2 | 2 | 4 | 1 | 332 / 0.0 | 332 / 0.0 | 332 / 0.0 | 332 / 0.0 |
| profile | cells:responses:L151/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cad:responses:L580/real | 2 | 4 | 6 | 1 | 611 / 0.1 | 611 / 0.1 | 611 / 0.1 | 611 / 0.0 |
| profile | cells:responses:L1234/real | 2 | 13 | 15 | 1 | 90093 / 1.0 | 90093 / 0.9 | 90093 / 1.0 | 90093 / 0.9 |
| profile | cells:responses:L491/real | 2 | 2 | 3 | 1 | 234 / 0.0 | 234 / 0.0 | 234 / 0.0 | 234 / 0.0 |
| profile | cells:responses:L494/real | 2 | 2 | 4 | 2 | 819 / 0.1 | 819 / 0.1 | 819 / 0.1 | 819 / 0.0 |
| profile | cad:responses:L499/real | 2 | 2 | 3 | 1 | 311 / 0.0 | 311 / 0.0 | 311 / 0.0 | 311 / 0.0 |
| profile | cad:responses:L499/real | 2 | 4 | 3 | 1 | 389 / 0.0 | 389 / 0.0 | 389 / 0.0 | 389 / 0.0 |
| profile | cells:responses:L1490/real | 2 | 1 | 3 | 1 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 |
| profile | cells:responses:L1088/real | 2 | 1 | 3 | 1 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 |
| profile | cells:responses:L218/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cells:responses:L944/real | 2 | 2 | 3 | 1 | 498 / 0.1 | 498 / 0.1 | 498 / 0.1 | 498 / 0.1 |
| profile | cells:responses:L1089/real | 2 | 1 | 3 | 1 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 |
| profile | cells:responses:L1507/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cells:responses:L814/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cells:responses:L811/real | 2 | 1 | 3 | 1 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 | 221 / 0.0 |
| profile | cells:responses:L960/real | 2 | 2 | 3 | 1 | 498 / 0.1 | 498 / 0.1 | 498 / 0.1 | 498 / 0.1 |
| profile | cells:responses:L110/real | 2 | 6 | 8 | 1 | 358 / 0.0 | 358 / 0.0 | 358 / 0.0 | 358 / 0.0 |
| profile | cells:responses:L108/real | 2 | 4 | 6 | 1 | 298 / 0.0 | 298 / 0.0 | 298 / 0.0 | 298 / 0.0 |
| profile | cells:responses:L945/real | 2 | 1 | 3 | 1 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 | 211 / 0.0 |
| profile | cells:responses:L548/real | 2 | 3 | 4 | 1 | 255 / 0.0 | 255 / 0.0 | 255 / 0.0 | 255 / 0.0 |
| profile | cells:responses:L553/real | 2 | 4 | 4 | 1 | 269 / 0.0 | 269 / 0.0 | 269 / 0.0 | 269 / 0.0 |
| profile | cells:responses:L1353/real | 2 | 36 | 37 | 1 | 1245 / 0.1 | 1245 / 0.1 | 1245 / 0.1 | 1245 / 0.1 |
| profile | cells:responses:L571/real | 2 | 6 | 7 | 1 | 345 / 0.0 | 345 / 0.0 | 345 / 0.0 | 345 / 0.0 |
| profile | cells:responses:L576/real | 2 | 8 | 7 | 1 | 373 / 0.0 | 373 / 0.0 | 373 / 0.0 | 373 / 0.0 |
| profile | cells:responses:L585/real | 2 | 9 | 10 | 1 | 435 / 0.0 | 435 / 0.0 | 435 / 0.0 | 435 / 0.0 |
| profile | cells:responses:L597/real | 2 | 12 | 13 | 1 | 525 / 0.0 | 525 / 0.0 | 525 / 0.0 | 525 / 0.0 |
| profile | cells:responses:L1157/real | 2 | 15 | 16 | 1 | 615 / 0.0 | 615 / 0.0 | 615 / 0.0 | 615 / 0.0 |
| profile | cells:responses:L1156/real | 2 | 18 | 19 | 1 | 705 / 0.1 | 705 / 0.0 | 705 / 0.0 | 705 / 0.1 |
| profile | cells:responses:L1432/real | 2 | 21 | 22 | 1 | 795 / 0.1 | 795 / 0.0 | 795 / 0.0 | 795 / 0.0 |
| profile | cells:responses:L1254/real | 2 | 10 | 7 | 1 | 401 / 0.0 | 401 / 0.0 | 401 / 0.0 | 401 / 0.0 |
| profile | cells:responses:L1259/real | 2 | 14 | 9 | 1 | 489 / 0.0 | 489 / 0.0 | 489 / 0.0 | 489 / 0.0 |
| profile | cells:responses:L549/real | 2 | 3 | 4 | 1 | 244 / 0.0 | 244 / 0.0 | 244 / 0.0 | 244 / 0.0 |
| profile | cells:responses:L554/real | 2 | 4 | 4 | 1 | 257 / 0.0 | 257 / 0.0 | 257 / 0.0 | 257 / 0.0 |
| profile | cad:benchmark:w3-qe-003 | 2 | 3 | 3 | 1 | 304 / 0.0 | 304 / 0.0 | 304 / 0.0 | 304 / 0.0 |
| profile | cells:responses:L1256/real | 2 | 4 | 8 | 1 | 597 / 0.0 | 597 / 0.1 | 597 / 0.0 | 597 / 0.0 |
| profile | cells:responses:L567/real | 2 | 3 | 4 | 1 | 529 / 0.1 | 529 / 0.1 | 529 / 0.1 | 529 / 0.1 |
| profile | cells:responses:L1237/real | 2 | 2 | 3 | 1 | 277 / 0.0 | 277 / 0.0 | 277 / 0.0 | 277 / 0.0 |
| profile | cells:responses:L1400/real | 2 | 3 | 4 | 1 | 507 / 0.1 | 507 / 0.1 | 507 / 0.1 | 507 / 0.1 |
| profile | cells:responses:L840/real | 2 | 2 | 3 | 1 | 270 / 0.0 | 270 / 0.0 | 270 / 0.0 | 270 / 0.0 |
| profile | cells:benchmark:adv-system-002 | 2 | 2 | 3 | 1 | 456 / 0.1 | 456 / 0.1 | 456 / 0.1 | 456 / 0.1 |
| profile | cells:responses:L1291/real | 2 | 3 | 4 | 1 | 348 / 0.0 | 348 / 0.0 | 348 / 0.0 | 348 / 0.0 |
| profile | cells:responses:L615/real | 2 | 3 | 4 | 1 | 4850 / 0.3 | 4850 / 0.3 | 4850 / 0.3 | 4850 / 0.2 |
| profile | cad:benchmark:w3-qe-010 | 2 | 3 | 3 | 1 | 309 / 0.0 | 309 / 0.0 | 309 / 0.0 | 309 / 0.0 |
| profile | cells:responses:L1397/real | 2 | 4 | 4 | 1 | 3491 / 0.2 | 3491 / 0.2 | 3491 / 0.2 | 3491 / 0.2 |
| profile | cells:responses:L130/real | 2 | 4 | 4 | 1 | 8002 / 0.4 | 8002 / 0.3 | 8002 / 0.3 | 8002 / 0.3 |
| profile | cad:benchmark:w3-qe-006 | 2 | 4 | 3 | 1 | 344 / 0.0 | 344 / 0.0 | 344 / 0.0 | 344 / 0.0 |
| profile | cells:responses:L621/real | 2 | 6 | 4 | 1 | 3537 / 0.2 | 3537 / 0.2 | 3537 / 0.2 | 3537 / 0.2 |
| profile | cells:responses:L857/real | 2 | 6 | 4 | 1 | 7042 / 0.4 | 7042 / 0.3 | 7042 / 0.3 | 7042 / 0.3 |
| profile | cells:benchmark:p1-param-001 | 2 | 3 | 3 | 1 | 289 / 0.0 | 289 / 0.0 | 289 / 0.0 | 289 / 0.0 |
| profile | cad:responses:L580/real | 2 | 2 | 2 | 1 | 154 / 0.0 | 154 / 0.0 | 154 / 0.0 | 154 / 0.0 |
| profile | cells:responses:Q2/real | 2 | 5 | 3 | 1 | 354 / 0.0 | 354 / 0.0 | 354 / 0.0 | 354 / 0.0 |
| profile | cells:responses:L845/real | 2 | 3 | 2 | 1 | 190 / 0.0 | 190 / 0.0 | 190 / 0.0 | 190 / 0.0 |
| profile | cad:benchmark:w3-qe-011 | 2 | 2 | 4 | 1 | 387 / 0.0 | 387 / 0.0 | 387 / 0.0 | 387 / 0.0 |
| profile | cells:responses:L680/real | 2 | 3 | 3 | 1 | 335 / 0.0 | 335 / 0.0 | 335 / 0.0 | 335 / 0.0 |
| profile | cells:responses:L854/real | 2 | 4 | 3 | 1 | 364 / 0.0 | 364 / 0.0 | 364 / 0.0 | 364 / 0.0 |
| profile | cad:responses:L620/real | 2 | 10 | 18 | 1 | 37237 / 1.0 | 37237 / 1.0 | 37237 / 0.9 | 37237 / 0.9 |
| profile | cad:responses:L580/real | 2 | 4 | 6 | 1 | 608 / 0.1 | 608 / 0.0 | 608 / 0.0 | 608 / 0.0 |
| profile | cad:responses:L129/real | 2 | 6 | 12 | 1 | 9932 / 0.3 | 9932 / 0.3 | 9932 / 0.3 | 9932 / 0.3 |
| profile | cells:responses:L501/real | 2 | 14 | 6 | 2 | 1712 / 0.1 | 1712 / 0.1 | 1712 / 0.1 | 1712 / 0.1 |
| profile | cells:responses:L488/real | 2 | 4 | 6 | 2 | 1393 / 0.1 | 1393 / 0.1 | 1393 / 0.1 | 1393 / 0.1 |
| profile | cells:responses:L493/real | 2 | 4 | 9 | 4 | 65478 / 1.4 | 65478 / 1.3 | 32842 / 1.0 | 32842 / 1.0 |
| profile | cells:responses:L899/real | 2 | 6 | 12 | 3 | 141954 / 2.5 | 141954 / 2.5 | 72288 / 1.6 | 72288 / 1.5 |
| profile | cells:responses:L957/real | 2 | 2 | 3 | 1 | 243 / 0.0 | 243 / 0.0 | 243 / 0.0 | 243 / 0.0 |
| profile | cells:responses:L958/real | 2 | 2 | 3 | 1 | 243 / 0.0 | 243 / 0.0 | 243 / 0.0 | 243 / 0.0 |
| profile | cells:responses:page/L949/real | 2 | 1 | 3 | 1 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 | 229 / 0.0 |
| profile | cells:responses:L959/real | 2 | 2 | 3 | 1 | 542 / 0.1 | 542 / 0.1 | 542 / 0.1 | 542 / 0.1 |
| profile | cad:responses:L66/real | 4 | 4 | 3 | 1 | 1504 / 0.1 | 1504 / 0.1 | 1504 / 0.1 | 1504 / 0.1 |
| profile | cad:responses:L111/real | 3 | 6 | 2 | 1 | 1755 / 0.1 | 1755 / 0.2 | 1755 / 0.1 | 1755 / 0.1 |
| profile | cad:responses:L903/real | 3 | 12 | 3 | 1 | 1321 / 0.1 | 1321 / 0.1 | 1321 / 0.1 | 1321 / 0.1 |
| profile | cad:responses:L112/real | 3 | 6 | 3 | 1 | 951 / 0.1 | 951 / 0.0 | 951 / 0.0 | 951 / 0.0 |
| profile | cad:responses:L111/real | 3 | 6 | 2 | 1 | 548 / 0.0 | 548 / 0.0 | 548 / 0.0 | 548 / 0.0 |
| profile | cad:responses:L66/real | 3 | 2 | 2 | 1 | 388 / 0.0 | 388 / 0.0 | 388 / 0.0 | 388 / 0.0 |
| profile | cad:responses:L658/real | 3 | 3 | 3 | 1 | 702 / 0.1 | 702 / 0.0 | 702 / 0.0 | 702 / 0.0 |
| profile | cad:responses:L852/real | 3 | 4 | 3 | 1 | 785 / 0.0 | 785 / 0.0 | 785 / 0.0 | 785 / 0.0 |
| profile | cad:responses:L459/real | 7 | 5 | 2 | 1 | 12106 / 1.0 | 12106 / 0.8 | 12106 / 0.8 | 12106 / 0.8 |
| profile | cad:responses:L1180/real | 4 | 45 | 2 | 1 | 6136 / 0.3 | 6136 / 0.2 | 6136 / 0.2 | 6136 / 0.2 |
| profile | product:responses:L781/real | 3 | 2 | 4 | 2 | 1313 / 0.1 | 1313 / 0.1 | 1313 / 0.1 | 1313 / 0.1 |
| profile | product:responses:L441/real | 3 | 2 | 2 | 1 | 414 / 0.0 | 414 / 0.0 | 414 / 0.0 | 414 / 0.0 |
| profile | cells:responses:L759/real | 2 | 12 | 13 | 12 | 32297 / 1.1 | 32297 / 1.0 | 32297 / 1.0 | 32297 / 1.1 |
| profile | cells:responses:L61/real | 2 | 1 | 2 | 1 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 |
| profile | cells:responses:L949/real | 2 | 1 | 2 | 1 | 202 / 0.0 | 202 / 0.0 | 202 / 0.0 | 202 / 0.0 |
| profile | cells:responses:L956/real | 2 | 2 | 3 | 1 | 238 / 0.0 | 238 / 0.0 | 238 / 0.0 | 238 / 0.0 |
| profile | cells:responses:L145/real | 2 | 12 | 2 | 1 | 354 / 0.0 | 354 / 0.0 | 354 / 0.0 | 354 / 0.0 |
| profile | cells:responses:L65/real | 2 | 13 | 2 | 1 | 368 / 0.0 | 368 / 0.0 | 368 / 0.0 | 368 / 0.0 |
| profile | cells:responses:L99/real | 2 | 2 | 2 | 1 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 |
| profile | cells:responses:L107/real | 2 | 3 | 2 | 1 | 228 / 0.0 | 228 / 0.0 | 228 / 0.0 | 228 / 0.0 |
| profile | cells:responses:L948/real | 2 | 3 | 2 | 1 | 230 / 0.0 | 230 / 0.0 | 230 / 0.0 | 230 / 0.0 |
| profile | cells:responses:L101/real | 2 | 4 | 2 | 1 | 242 / 0.0 | 242 / 0.0 | 242 / 0.0 | 242 / 0.0 |
| profile | cells:responses:L102/real | 2 | 5 | 2 | 1 | 256 / 0.0 | 256 / 0.0 | 256 / 0.0 | 256 / 0.0 |
| profile | cells:responses:L882/real | 2 | 1 | 2 | 1 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 |
| profile | cells:responses:L380/real | 2 | 1 | 2 | 1 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 |
| profile | cells:responses:L1489/real | 2 | 1 | 2 | 1 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 |
| profile | cad:benchmark:w3-qe-012 | 2 | 2 | 3 | 1 | 260 / 0.0 | 260 / 0.0 | 260 / 0.0 | 260 / 0.0 |
| profile | cad:responses:L148/real | 2 | 1 | 2 | 1 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 | 200 / 0.0 |
| profile | cells:responses:L94/real | 2 | 1 | 2 | 1 | 193 / 0.0 | 193 / 0.0 | 193 / 0.0 | 193 / 0.0 |
| profile | cad:responses:L903/real | 2 | 12 | 2 | 1 | 336 / 0.0 | 336 / 0.0 | 336 / 0.0 | 336 / 0.0 |
| profile | cad:responses:L528/real | 2 | 2 | 2 | 1 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 |
| profile | cad:responses:L531/real | 2 | 2 | 2 | 1 | 206 / 0.0 | 206 / 0.0 | 206 / 0.0 | 206 / 0.0 |
| profile | cells:responses:L59/real | 2 | 3 | 2 | 1 | 219 / 0.0 | 219 / 0.0 | 219 / 0.0 | 219 / 0.0 |
| profile | cells:responses:L906/real | 2 | 6 | 3 | 1 | 276 / 0.0 | 276 / 0.0 | 276 / 0.0 | 276 / 0.0 |
| profile | cad:responses:L852/real | 2 | 4 | 2 | 1 | 232 / 0.0 | 232 / 0.0 | 232 / 0.0 | 232 / 0.0 |
| profile | cells:responses:L103/real | 2 | 5 | 2 | 1 | 245 / 0.0 | 245 / 0.0 | 245 / 0.0 | 245 / 0.0 |
| profile | cad:responses:L112/real | 2 | 6 | 2 | 1 | 258 / 0.0 | 258 / 0.0 | 258 / 0.0 | 258 / 0.0 |
| profile | cad:responses:L905/real | 2 | 2 | 2 | 1 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 | 214 / 0.0 |
| profile | cad:responses:L842/real | 3 | 2 | 2 | 1 | 414 / 0.0 | 414 / 0.0 | 414 / 0.0 | 414 / 0.0 |
| profile | cells:responses:L332/real | 2 | 2 | 2 | 1 | 564 / 0.1 | 564 / 0.0 | 564 / 0.0 | 564 / 0.0 |
| profile | cells:responses:L777/real | 2 | 2 | 2 | 2 | 1068 / 0.1 | 1068 / 0.1 | 1068 / 0.1 | 1068 / 0.1 |
| profile | cells:responses:L961/real | 2 | 4 | 3 | 1 | 1017 / 0.1 | 1017 / 0.1 | 1017 / 0.1 | 1017 / 0.1 |
| profile | cad:responses:L528/real | 2 | 2 | 2 | 1 | 564 / 0.0 | 564 / 0.0 | 564 / 0.0 | 564 / 0.0 |
| profile | cad:responses:L905/real | 2 | 2 | 2 | 1 | 574 / 0.0 | 574 / 0.0 | 574 / 0.0 | 574 / 0.0 |
| profile | cells:responses:L449/real | 2 | 2 | 2 | 1 | 557 / 0.0 | 557 / 0.1 | 557 / 0.0 | 557 / 0.0 |
| profile | cad:responses:L320/real | 2 | 2 | 2 | 1 | 567 / 0.0 | 567 / 0.0 | 567 / 0.0 | 567 / 0.0 |
| profile | cells:benchmark:p1-param-006 | 2 | 2 | 3 | 2 | 4397 / 0.2 | 4397 / 0.2 | 4397 / 0.2 | 4397 / 0.2 |
| profile | cad:responses:L443/real | 2 | 2 | 2 | 1 | 761 / 0.1 | 761 / 0.1 | 761 / 0.1 | 761 / 0.1 |
| profile | cad:responses:L320/real | 2 | 3 | 2 | 1 | 805 / 0.1 | 805 / 0.1 | 805 / 0.1 | 805 / 0.1 |
| profile | cad:responses:L852/real | 2 | 4 | 3 | 2 | 4655 / 0.2 | 4655 / 0.2 | 4655 / 0.2 | 4655 / 0.2 |
| profile | cad:responses:L658/real | 2 | 3 | 2 | 1 | 789 / 0.1 | 789 / 0.1 | 789 / 0.1 | 789 / 0.1 |
| profile | cells:responses:L962/real | 2 | 4 | 3 | 1 | 1023 / 0.1 | 1023 / 0.1 | 1023 / 0.1 | 1023 / 0.1 |
| profile | cad:responses:L66/real | 3 | 3 | 2 | 1 | 1144 / 0.1 | 1144 / 0.1 | 1144 / 0.1 | 1144 / 0.0 |
| profile | cells:responses:L333/real | 2 | 3 | 2 | 1 | 677 / 0.0 | 677 / 0.0 | 677 / 0.0 | 677 / 0.0 |
| profile | cells:responses:L757/real | 2 | 3 | 4 | 3 | 6426 / 0.2 | 6426 / 0.2 | 6426 / 0.2 | 6426 / 0.2 |
| profile | cells:responses:L779/real | 2 | 3 | 2 | 2 | 21705 / 0.7 | 21705 / 0.6 | 12346 / 0.6 | 12346 / 0.5 |
| profile | cad:responses:L112/real | 2 | 6 | 4 | 3 | 7032 / 0.3 | 7032 / 0.3 | 7032 / 0.2 | 7032 / 0.2 |
| profile | cells:responses:L334/real | 2 | 4 | 2 | 1 | 790 / 0.1 | 790 / 0.0 | 790 / 0.0 | 790 / 0.0 |
| profile | cad:responses:L320/real | 2 | 4 | 3 | 2 | 5880 / 0.2 | 5880 / 0.2 | 5880 / 0.2 | 5880 / 0.2 |
| profile | cells:responses:L1229/real | 2 | 5 | 2 | 1 | 903 / 0.1 | 903 / 0.0 | 903 / 0.0 | 903 / 0.0 |
| profile | cad:responses:L686/real | 2 | 5 | 2 | 1 | 896 / 0.1 | 896 / 0.0 | 896 / 0.0 | 896 / 0.0 |
| profile | cad:responses:L903/real | 2 | 12 | 7 | 6 | 16019 / 0.5 | 16019 / 0.5 | 16019 / 0.5 | 16019 / 0.5 |
| profile | cells:responses:L774/real | 2 | 12 | 2 | 11 | 3274 / 0.2 | 3274 / 0.1 | 3274 / 0.1 | 3274 / 0.1 |
| profile | cells:responses:L772/real | 2 | 3 | 2 | 3 | 1159 / 0.1 | 1159 / 0.1 | 1159 / 0.1 | 1159 / 0.1 |
| profile | cells:responses:L773/real | 2 | 5 | 2 | 4 | 1453 / 0.1 | 1453 / 0.1 | 1453 / 0.1 | 1453 / 0.1 |
| profile | cells:responses:L784/real | 2 | 7 | 2 | 4 | 1509 / 0.1 | 1509 / 0.1 | 1509 / 0.1 | 1509 / 0.1 |

## Totals and maxima of work

| Group | Statistic | Lecerf/Hybrid | Lecerf/EEZ | EEZ/Hybrid | EEZ/EEZ |
| --- | --- | --- | --- | --- | --- |
| profile | total | 872597 | 872597 | 719370 | 719370 |
| profile | largest | 141954 | 141954 | 90093 | 90093 |
| stress | total | 337787427 | 202783716 | 169573610 | 178255911 |
| stress | largest | 251066645 | 102664230 | 109362960 | 102664230 |
