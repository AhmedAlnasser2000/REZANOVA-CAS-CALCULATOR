# W2's next gate: the profile that chose it

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-12, on `main` at `2e5db72c` (W2c merged) with the profile meters of commit `c589034b` (feature `profile` only: inclusive work by section; no result or work count changes). It chose the next gate (decision 33: CAD speed first, renamed W2d; F4 renamed W2e) and W2d's scope (decisions 35–37).

- **Gröbner bases cost almost nothing.** Over every recorded vector (base, polynomial, responses) and the 278 per-PR benchmark cases, a Gröbner basis took at most 2,275 work units in any run. The recorded responses never reach the polynomial-systems decision (their 111 system-route runs end on the system route's other paths: linear, elimination, or a refusal). Two classic systems, Katsura-3 and a dense three-variable quadratic system, solve in 0.16 s with Gröbner bases under 3% of their work; the zero-dimensional points and the verifier take the rest.
- **CAD stops.** Of the user's October CAD stress cases (`equation-reconstruction-roadmap.md`, "exact zero signs" and "the verifier's second decomposition"), solved for x, y and z with the page's limits (2·10¹⁰ work units), six stop and two finish heavily; IMO 2006 P3 stops too.
- **Where CAD's work goes:** fibres over algebraic sample points (the tensor-product norm, its real roots, candidates kept by vanishing), zero signs refined down to Liouville's bound, the verifier's second decomposition in the reversed order, and nonzero signs at high precision. The projection and the fibres over rational points cost almost nothing.

## How

- `cargo test --profile vectors -p rezanova-equation --features profile --test profile -- --ignored --exact profile_systems_and_cad_sections` (the lanes and the benchmark).
- The stress cases through a scratch runner (not committed) on requests read as the page reads them (`tools/equation-benchmark/reading.ts`), with the same meters plus `sign_at_point` (zero and nonzero) and `fiber_roots` (algebraic and rational sample points), and the work by file.

## The stress cases (vectors profile, native)

Inclusive sections overlap (a sign decided inside a fibre counts in both), so a row's figures do not add up.

| Case | Rows | Time | Work | Outcome | Fibres over algebraic points | Zero signs | Nonzero signs | Verifier |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| liou-1 | xy + yz + zx = 1, x² + y² + z² < 4, z ≤ (x² − y²)/(x + 2) ∨ y > x² | 21 s | 2.0·10¹⁰ | stopped | 7.7·10⁹ (175 calls) | 10.2·10⁹ (355) | 2.5·10⁹ | — |
| liou-2 | (x² + y²)² − 4(x² − y²) + z² = 0, x² + y² + z² < 3, z > (x² − y²)/y ∨ x + z ≤ 0 | 35 s | 7.4·10⁹ | solved | 1.3·10⁹ (6,602) | 3.7·10⁹ (2,866) | 1.1·10⁹ | 3.1·10⁹ |
| liou-3 | xyz + xy + yz + zx = 0, x² + y² + z² < 4, z² ≤ x − y ∨ x² + y² ≥ 1 | 20 s | 2.0·10¹⁰ | stopped | 19.9·10⁹ (34) | 0.07·10⁹ | 0.01·10⁹ | — |
| liou-4 | z/(x − y) < x/(x + y), x² + y² + z² < 2, z ≥ xy ∨ x² + y² > 1 | 36 s | 2.0·10¹⁰ | stopped | 12.4·10⁹ (1,043) | 6.5·10⁹ (2,093) | 2.6·10⁹ | — |
| order-1 | (x² + y² + z² + 3)² − 16(x² + y²) = 0, z > xy, x > 0, y > 0 | 12 s | 1.9·10¹⁰ | solved | 7.9·10⁹ (383) | 10.7·10⁹ (601) | 0.9·10⁹ | 18.6·10⁹ |
| order-2 | z³ − 3xz + 2y = 0, x² + y² < 2, z > x ∨ yz < 0 | 43 s | 2.0·10¹⁰ | stopped (in the verifier) | 18.5·10⁹ (1,198) | 1.1·10⁹ | 0.9·10⁹ | 2.0·10¹⁰ |
| order-3 | x² + y² + z² = 2, xy + z = 1, x³ − y + z > 0, z > 0 ∨ x < y | 25 s | 2.0·10¹⁰ | stopped (in the verifier) | 14.7·10⁹ (367) | 0.8·10⁹ | 4.7·10⁹ | 2.0·10¹⁰ |
| IMO 2006 P3 | ∀a ∀b ∀c: ab(a² − b²) + bc(b² − c²) + ca(c² − a²) ≤ M(a² + b² + c²)² | 10 s | 2.0·10¹⁰ | stopped | 14.7·10⁹ (15) | 0.0·10⁹ | 5.3·10⁹ | — |
| Katsura-3 | four quadrics in w, x, y, z | 0.16 s | 2.8·10⁶ | solved | — | — | — | systems verifier 0.8·10⁶ |
| dense3 | three dense quadrics in x, y, z | 0.16 s | 3.2·10⁶ | solved | — | — | — | systems verifier 1.5·10⁶ |

By file, the stopping cases spend 72–99% in `algebraic/refine.rs` (refining coordinates for signs and roots), `algebraic/real_roots.rs` (Vincent–Collins–Akritas with a Sturm cross-check, on the norms), `algebra/factor.rs` (factoring the norms) and `algebraic/root_of.rs`; `cad/sign.rs` itself takes 0–3%.

Read with the page's reading, liou-2 and order-1 take one unknown (the rows have one equation) and answer "Not solved yet: a parameter case bounded by a root of degree ≥ 3 in the other parameters"; the October tests solved for x, y and z, as above.

## The lanes and the benchmark

### base

16791 runs, 599495158 work units in all.

| Section | Runs reaching it | Calls | Inclusive work | Share |
| --- | --- | --- | --- | --- |
| liouville | — | 0 (0 zero) | 0 | 0.000% |

### polynomial

532 runs, 23482619 work units in all.

| Section | Runs reaching it | Calls | Inclusive work | Share |
| --- | --- | --- | --- | --- |
| liouville | — | 153 (24 zero) | 531643 | 2.264% |

### responses

5695 runs, 91055990854 work units in all.

| Section | Runs reaching it | Calls | Inclusive work | Share |
| --- | --- | --- | --- | --- |
| cad_decompose | 101 | 359 | 77066916 | 0.085% |
| cad_project | 101 | 389 | 3339243 | 0.004% |
| cad_verify | 86 | 86 | 40804313 | 0.045% |
| liouville | — | 900 (158 zero) | 2210326 | 0.002% |

### benchmark

278 runs, 60298461103 work units in all.

| Section | Runs reaching it | Calls | Inclusive work | Share |
| --- | --- | --- | --- | --- |
| cad_decompose | 17 | 46 | 1081400 | 0.002% |
| cad_project | 17 | 46 | 128704 | 0.000% |
| cad_verify | 17 | 17 | 622951 | 0.001% |
| groebner | 16 | 20 | 10819 | 0.000% |
| groebner_tracked | 15 | 15 | 14534 | 0.000% |
| systems_decide | 16 | 17 | 751145 | 0.001% |
| systems_verify | 15 | 15 | 455455 | 0.001% |
| zero_dim_points | 13 | 13 | 679781 | 0.001% |
| liouville | — | 64 (16 zero) | 26857 | 0.000% |

### Heaviest runs in groebner

| Run | groebner | Run's work |
| --- | --- | --- |
| benchmark:w2-sys-004 | 1550 | 135425 |
| benchmark:w2-sys-002 | 1392 | 304954 |
| benchmark:w2-sys-005 | 1161 | 45195 |
| benchmark:w2-sys-001 | 1006 | 312808 |
| benchmark:p1-sys-007 | 845 | 43789 |
| benchmark:w2-homog-001 | 843 | 58489 |
| benchmark:adv-system-003 | 536 | 76167 |
| benchmark:w2-sys-006 | 490 | 114435 |
| benchmark:p1-sys-006 | 445 | 37745 |
| benchmark:p1-sys-001 | 433 | 503401 |
| benchmark:p1-sys-009 | 431 | 1027338 |
| benchmark:p1-sys-008 | 426 | 42676 |

### Heaviest runs in groebner_tracked

| Run | groebner_tracked | Run's work |
| --- | --- | --- |
| benchmark:w2-sys-004 | 2275 | 135425 |
| benchmark:w2-sys-002 | 2167 | 304954 |
| benchmark:w2-sys-005 | 1678 | 45195 |
| benchmark:w2-sys-001 | 1348 | 312808 |
| benchmark:p1-sys-007 | 1170 | 43789 |
| benchmark:w2-homog-001 | 1168 | 58489 |
| benchmark:w2-sys-006 | 723 | 114435 |
| benchmark:p1-sys-009 | 664 | 1027338 |
| benchmark:p1-sys-001 | 648 | 503401 |
| benchmark:p1-sys-008 | 641 | 42676 |
| benchmark:p1-sys-006 | 599 | 37745 |
| benchmark:w2-sys-009 | 442 | 222691 |

### Heaviest runs in zero_dim_points

| Run | zero_dim_points | Run's work |
| --- | --- | --- |
| benchmark:w2-sys-002 | 158201 | 304954 |
| benchmark:p1-sys-009 | 91228 | 1027338 |
| benchmark:w2-sys-009 | 85346 | 222691 |
| benchmark:w2-sys-004 | 75805 | 135425 |
| benchmark:w2-sys-001 | 57686 | 312808 |
| benchmark:w2-sys-006 | 56042 | 114435 |
| benchmark:w2-sys-003 | 30546 | 59693 |
| benchmark:p1-sys-001 | 28740 | 503401 |
| benchmark:w2-homog-001 | 25621 | 58489 |
| benchmark:p1-sys-008 | 20573 | 42676 |
| benchmark:p1-sys-007 | 17312 | 43789 |
| benchmark:w2-sys-005 | 16773 | 45195 |

### Heaviest runs in systems_verify

| Run | systems_verify | Run's work |
| --- | --- | --- |
| benchmark:w2-sys-002 | 116602 | 304954 |
| benchmark:p1-sys-009 | 63539 | 1027338 |
| benchmark:w2-sys-001 | 46535 | 312808 |
| benchmark:w2-sys-004 | 45405 | 135425 |
| benchmark:w2-sys-006 | 38840 | 114435 |
| benchmark:w2-sys-009 | 31920 | 222691 |
| benchmark:w2-sys-003 | 19879 | 59693 |
| benchmark:w2-homog-001 | 18117 | 58489 |
| benchmark:w2-sys-005 | 16836 | 45195 |
| benchmark:p1-sys-007 | 15275 | 43789 |
| benchmark:p1-sys-008 | 14408 | 42676 |
| benchmark:p1-sys-006 | 13390 | 37745 |

### Heaviest runs in cad_decompose

| Run | cad_decompose | Run's work |
| --- | --- | --- |
| responses:L1180/real | 6235270 | 10900673 |
| responses:page/L1180/real | 6235270 | 10900673 |
| responses:L580/real | 4625467 | 12964777 |
| responses:L608/real | 4625467 | 12969539 |
| responses:page/L580/real | 4625467 | 12964769 |
| responses:page/L608/real | 4625467 | 12969531 |
| responses:L591/real | 4131327 | 12341816 |
| responses:page/L591/real | 4131327 | 12341808 |
| responses:L620/real | 2817875 | 4780133 |
| responses:page/L620/real | 2817875 | 4780115 |
| responses:L1171/real | 2186065 | 6671859 |
| responses:L1172/real | 2186065 | 6677067 |

### Heaviest runs in cad_verify

| Run | cad_verify | Run's work |
| --- | --- | --- |
| responses:L1180/real | 4730223 | 10900673 |
| responses:page/L1180/real | 4730223 | 10900673 |
| responses:L620/real | 4292524 | 4780133 |
| responses:page/L620/real | 4292524 | 4780115 |
| responses:L499/real | 4039181 | 5249304 |
| responses:page/L499/real | 4039181 | 5249235 |
| responses:L57/real | 1299137 | 3411060 |
| responses:page/L57/real | 1299137 | 3411042 |
| responses:L459/real | 1061296 | 2527340 |
| responses:page/L459/real | 1061296 | 2527340 |
| responses:L66/real | 998406 | 2110837 |
| responses:L804/real | 998406 | 2110837 |

### Heaviest runs in Liouville's zero decisions

| Run | Liouville | Run's work |
| --- | --- | --- |
| polynomial:L1257/complex | 492555 | 1253124 |
| responses:L1257/real | 492555 | 1366574 |
| responses:L1257/complex | 492555 | 3432417 |
| responses:page/L1257/real | 492555 | 1366556 |
| responses:page/L1257/complex | 492555 | 3432399 |
| responses:L861/complex | 24658 | 7708838 |
| responses:page/L861/complex | 24658 | 7708848 |
| responses:L860/complex | 13875 | 3055440 |
| responses:page/L860/complex | 13875 | 3055450 |
| polynomial:L173/complex | 6859 | 269287 |
| responses:L173/real | 6859 | 408517 |
| responses:L173/complex | 6859 | 354484 |
