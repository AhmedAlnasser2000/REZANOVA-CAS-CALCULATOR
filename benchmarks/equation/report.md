# Equation benchmark: report

Written by `crates/rezanova-equation/tests/benchmark.rs` (REZANOVA_BENCHMARK_REPORT); the cases are in `cases.jsonl`, the pinned grades in `grades.tsv`. Times are native, on the machine that wrote this file: they are published, never a grade.

**All cases:** fail 2, gap 41, parked 56, pass 231, review 7, weaker form 26.

| Wave | Grades |
| --- | --- |
| W2 | fail 1, gap 3, pass 36, review 4, weaker form 6 |
| W3 | gap 4, parked 29, pass 23, review 2 |
| W4 | gap 6, parked 25, pass 8, weaker form 6 |
| W5 | gap 6, parked 2, pass 11, weaker form 8 |
| W6 | gap 15 |
| phase1 | fail 1, gap 7, pass 153, review 1, weaker form 6 |

## Cross-check

**Giac, SymPy, Maxima, PARI/GP and QEPCAD B were used only as black boxes, through their public commands: no internals were inspected, and no code was copied or linked. They never grade; every disagreement is read by hand.** Their programs and outputs are in `crosscheck.jsonl`, the verdicts in `crosscheck-verdicts.tsv`; a verdict marked `auto:` there comes from a numeric comparison with the hand-derived answer, and an unread output is left for review.

| Tool | Version | agree | partial | cannot | disagree | unread |
| --- | --- | --- | --- | --- | --- | --- |
| giac | Giac/Xcas 1.9.0.93+dfsg2-2 | 111 | 6 | 11 | 1 | 183 |
| maxima | Maxima 5.46.0-11build3 | 98 | 21 | 24 | 3 | 132 |
| pari | PARI/GP 2.15.4-2.1build1 | 57 | 0 | 0 | 0 | 7 |
| qepcad | QEPCAD B 1.74+ds-4build2 | 10 | 0 | 0 | 0 | 24 |
| sympy | SymPy 1.14.0 | 128 | 3 | 41 | 2 | 136 |

| Case | Grade | Rung | Native ms | The page's text |
| --- | --- | --- | --- | --- |
| p1-poly-001 | pass | 1 | 1.6 | x = 2 ⏎ x = 3 |
| p1-poly-002 | pass | 1 | 2.6 | x = -√2 ⏎ x = √2 |
| p1-poly-003 | pass | 1 | 6.6 | x = ∛2 |
| p1-poly-004 | pass | 3 | 4.5 | x ≈ 1.167304 ⏎   the real root of x^5 - x - 1 = 0 |
| p1-rat-001 | pass | 2 | 1.7 | No solution |
| p1-rad-001 | pass | 1 | 2.1 | x = 6 |
| p1-exp-001 | pass | 1 | 1.3 | x = 0 ⏎ x = 1 |
| p1-log-001 | gap | 5 | 0.4 | Not solved yet: non-rational multiple of a logarithm |
| p1-trig-001 | pass | 1 | 7.0 | x = π/6 + 2πk, k ∈ ℤ ⏎ x = 5π/6 + 2πk, k ∈ ℤ |
| p1-abs-001 | pass | 1 | 0.8 | x ∈ [-1, 4] |
| p1-ineq-001 | pass | 1 | 0.8 | x ∈ (-∞, -1) ∪ (4, ∞) |
| p1-sys-001 | pass | 1 | 8.9 | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) |
| p1-param-001 | pass | 1 | 10.9 | If a = 0: ⏎   x = -1 ⏎ If a ≠ 0 and a ≤ 1/4: ⏎   x = (-1 - √(1 - 4a))/(2a) ⏎   x = (√(1 - 4a) - 1)/(2a) ⏎ If a > 1/4: ⏎   No solution |
| p1-lambert-001 | pass | 1 | 45.4 | x = -2 - W₀(-e^(-2)) ⏎ x = -2 - W₋₁(-e^(-2)) |
| nabs-001 | pass | 1 | 1.6 | x ∈ {0} ∪ [1, ∞) |
| nabs-002 | pass | 1 | 1.1 | x ∈ (0, 1) |
| nabs-003 | gap | 5 | 0.3 | Assuming a > 0 ⏎ Not solved yet: mixed or nested kernels of the target with parameters (follow-up ledger) |
| w5-denest-001 | weaker form | 3 | 4.1 | x ≈ -3.146264 ⏎   the smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ -0.317837 ⏎   the 2nd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 0.317837 ⏎   the 3rd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 3.146264 ⏎   the largest real root of x^4 - 10x^2 + 1 = 0 |
| w5-cubic-001 | weaker form | 3 | 2.4 | x ≈ -1.879385 ⏎   the smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 0.347296 ⏎   the 2nd smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 1.532089 ⏎   the largest real root of x^3 - 3x + 1 = 0 |
| w3-qe-001 | pass | 1 | 1.5 | a ∈ (-2, 2) |
| w4-cplx-001 | weaker form | 1 | 5.9 | x = √(-1) ⏎ x = -√(-1) |
| w4-lambert-001 | gap | 5 | 0.2 | Not solved yet: the variable outside exponential or logarithmic kernels over ℂ (Lambert class) |
| w5-floor-001 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w6-ode-001 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| grpA-L1008 | gap | 5 | 251.3 | Stopped: the work limit was reached. |
| grpA-L474 | gap | 5 | 240.3 | Stopped: the work limit was reached. |
| p1-poly-005 | pass | 1 | 0.6 | x = 2 |
| p1-poly-006 | pass | 1 | 0.5 | x = 6 |
| p1-poly-007 | pass | 1 | 0.5 | x = -2 ⏎ x = 2 |
| p1-poly-008 | pass | 1 | 0.4 | x = -1 |
| p1-poly-009 | pass | 1 | 3.1 | x = (1 - √5)/2 ⏎ x = (1 + √5)/2 |
| p1-poly-010 | pass | 1 | 0.8 | x = -1/2 ⏎ x = 2 |
| p1-poly-011 | pass | 1 | 1.4 | x = 1 ⏎ x = 2 ⏎ x = 3 |
| p1-poly-012 | pass | 1 | 0.8 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| p1-poly-013 | pass | 1 | 0.9 | x = -2 ⏎ x = -1 ⏎ x = 1 ⏎ x = 2 |
| p1-poly-014 | pass | 1 | 0.8 | x = -2 ⏎ x = 2 |
| p1-poly-015 | pass | 1 | 1.2 | x = -1 |
| p1-poly-016 | pass | 1 | 1.1 | x = 1 |
| p1-poly-017 | pass | 1 | 0.9 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| p1-poly-018 | pass | 2 | 0.5 | No solution |
| p1-poly-019 | pass | 2 | 1.0 | No solution |
| p1-poly-020 | weaker form | 3 | 3.2 | x ≈ 2.094551 ⏎   the real root of x^3 - 2x - 5 = 0 |
| p1-poly-021 | pass | 1 | 6.1 | x = 1 - √2 ⏎ x = 1 + √2 |
| p1-poly-022 | pass | 1 | 0.7 | x = 3/2 |
| p1-poly-023 | pass | 1 | 1.3 | x = -1 ⏎ x = 1 |
| p1-poly-024 | pass | 1 | 2.6 | x = -√3 ⏎ x = √3 |
| p1-poly-025 | pass | 1 | 0.8 | x = -1 ⏎ x = 1 ⏎ x = 2 |
| p1-poly-026 | pass | 1 | 0.3 | x = 0 |
| p1-poly-027 | pass | 1 | 1.1 | x = -2 ⏎ x = 1 ⏎ x = 3 |
| p1-poly-028 | pass | 1 | 0.9 | x = 1 |
| p1-rat-002 | pass | 1 | 0.8 | x = 2 |
| p1-rat-003 | pass | 1 | 1.3 | x = -3/5 ⏎ x = 2 |
| p1-rat-004 | pass | 1 | 0.7 | x = -1 |
| p1-rat-005 | pass | 2 | 0.7 | No solution |
| p1-rat-006 | pass | 2 | 0.8 | No solution |
| p1-rat-007 | pass | 1 | 1.0 | x ∈ (-∞, -3) ∪ [2, ∞) |
| p1-rat-008 | pass | 1 | 0.8 | x ∈ (-∞, 0) ∪ (1, ∞) |
| p1-rat-009 | pass | 1 | 1.0 | x ∈ (-∞, -2) ∪ (-2, ∞) |
| p1-rad-002 | pass | 1 | 0.8 | x = 9 |
| p1-rad-003 | pass | 1 | 1.1 | x = 3 |
| p1-rad-004 | pass | 1 | 1.3 | x = 4 |
| p1-rad-005 | pass | 1 | 1.3 | x = 9 |
| p1-rad-006 | pass | 1 | 0.7 | x = 7 |
| p1-rad-007 | pass | 2 | 0.4 | No solution |
| p1-rad-008 | pass | 1 | 1.6 | x = -4 ⏎ x = 4 |
| p1-rad-009 | pass | 1 | 1.6 | x = 6 |
| p1-exp-002 | pass | 1 | 0.7 | x = 3 |
| p1-exp-003 | pass | 1 | 1.9 | x = ln(5) |
| p1-exp-004 | pass | 1 | 2.7 | x = 0 ⏎ x = 1 |
| p1-exp-005 | pass | 1 | 0.7 | x = 3 |
| p1-exp-006 | pass | 2 | 0.4 | No solution |
| p1-exp-007 | pass | 1 | 3.2 | x = 0 ⏎ x = ln(2) |
| p1-exp-008 | pass | 1 | 10.1 | x = -ln(3)/(ln(2) - ln(3)) |
| p1-exp-009 | pass | 1 | 0.8 | x = 3 |
| p1-log-002 | pass | 1 | 1.9 | x = e^2 |
| p1-log-003 | pass | 1 | 0.9 | x = 0 |
| p1-log-004 | pass | 1 | 8.0 | x = 3 |
| p1-log-005 | pass | 1 | 1.9 | x = 100 |
| p1-log-006 | pass | 1 | 3.0 | x = -e ⏎ x = e |
| p1-log-007 | pass | 1 | 1.8 | x = e^(-1) |
| p1-log-008 | pass | 1 | 3.6 | x = e ⏎ x = e^2 |
| p1-log-009 | pass | 1 | 1.7 | x = 3 |
| p1-trig-002 | pass | 1 | 2.7 | x = π/2 + πk, k ∈ ℤ |
| p1-trig-003 | pass | 1 | 7.2 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-004 | pass | 1 | 1.5 | x = πk, k ∈ ℤ |
| p1-trig-005 | pass | 1 | 5.2 | x = -π/3 + 2πk, k ∈ ℤ ⏎ x = π/3 + 2πk, k ∈ ℤ |
| p1-trig-006 | pass | 2 | 0.3 | No solution |
| p1-trig-007 | pass | 1 | 12.8 | x = π/4 + πk/2, k ∈ ℤ |
| p1-trig-008 | pass | 1 | 2.3 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-009 | pass | 1 | 7.5 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-010 | pass | 1 | 7.8 | x = 2πk/3, k ∈ ℤ |
| p1-trig-011 | pass | 1 | 2.6 | x ∈ (2πk, π + 2πk), k ∈ ℤ |
| p1-trig-012 | pass | 1 | 5.6 | x = -2π/3 + 2πk, k ∈ ℤ ⏎ x = 2π/3 + 2πk, k ∈ ℤ |
| p1-trig-013 | pass | 1 | 6.2 | x = π/3 + πk, k ∈ ℤ |
| p1-abs-002 | pass | 1 | 0.8 | x = -2 ⏎ x = 8 |
| p1-abs-003 | pass | 1 | 1.3 | x = -5 ⏎ x = 1 |
| p1-abs-004 | pass | 2 | 0.3 | No solution |
| p1-abs-005 | pass | 1 | 0.6 | x ∈ (-2, 4) |
| p1-abs-006 | pass | 1 | 0.7 | x ∈ (-∞, -6] ∪ [2, ∞) |
| p1-abs-007 | pass | 1 | 3.9 | x = -√7 ⏎ x = -1 ⏎ x = 1 ⏎ x = √7 |
| p1-abs-008 | pass | 1 | 1.1 | x ∈ [0, 2] |
| p1-abs-009 | pass | 1 | 0.7 | x ∈ [1, ∞) |
| p1-ineq-002 | pass | 1 | 0.5 | x ∈ (-2, 2) |
| p1-ineq-003 | pass | 1 | 0.5 | x ∈ [2, 3] |
| p1-ineq-004 | pass | 1 | 0.7 | x ∈ (-1, 0) ∪ (1, ∞) |
| p1-ineq-005 | pass | 1 | 0.7 | All real numbers |
| p1-ineq-006 | pass | 2 | 0.4 | No solution |
| p1-ineq-007 | pass | 1 | 0.6 | x = 1 |
| p1-ineq-008 | pass | 1 | 0.5 | x ∈ (4, ∞) |
| p1-ineq-009 | pass | 1 | 0.7 | x ∈ (-2, -1) ∪ (1, 2) |
| p1-sys-002 | pass | 1 | 0.7 | (x, y) = (2, 1) |
| p1-sys-003 | pass | 1 | 0.7 | (x, y) = (3, 2) |
| p1-sys-004 | pass | 1 | 1.1 | (x, y, z) = (1, 2, 3) |
| p1-sys-005 | pass | 2 | 0.5 | No solution |
| p1-sys-006 | pass | 1 | 1.0 | (x, y) = (2, 3) ⏎ (x, y) = (3, 2) |
| p1-sys-007 | pass | 1 | 1.1 | (x, y) = (3, 4) ⏎ (x, y) = (4, 3) |
| p1-sys-008 | pass | 1 | 1.2 | (x, y) = (0, 0) ⏎ (x, y) = (2, 4) |
| p1-sys-009 | pass | 1 | 14.8 | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (-√2/2, √2/2) ⏎ (x, y) = (√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) |
| p1-param-002 | pass | 1 | 1.9 | If a ≠ 0: ⏎   x = 1/a ⏎ Otherwise: ⏎   No solution |
| p1-param-003 | review | 1 | 2.9 | If a ≥ 0: ⏎   x = √a ⏎   x = -√a ⏎ Otherwise: ⏎   No solution |
| p1-param-004 | pass | 1 | 4.1 | x = b - a |
| p1-param-005 | pass | 1 | 3.8 | If a = 0 and b = 0: ⏎   All real numbers ⏎ If a = 0 and b ≠ 0: ⏎   No solution ⏎ If a ≠ 0: ⏎   x = -b/a |
| p1-param-006 | pass | 1 | 1.5 | x = a |
| p1-param-007 | pass | 1 | 2.4 | If a ≠ 0: ⏎   x = a ⏎ Otherwise: ⏎   No solution |
| p1-lambert-002 | pass | 1 | 19.1 | x = W₀(1) |
| p1-lambert-003 | pass | 1 | 18.0 | x = W₀(1) |
| p1-lambert-004 | pass | 1 | 24.7 | x = -W₀(-ln(2)/4)/ln(2) ⏎ x = 4 |
| p1-lambert-005 | pass | 1 | 23.2 | x = e^W₀(1) |
| p1-cplx-001 | weaker form | 1 | 7.1 | x = √(-4) ⏎ x = -√(-4) |
| p1-cplx-002 | weaker form | 1 | 12.1 | x = (√(-16) - 2)/2 ⏎ x = (-2 - √(-16))/2 |
| p1-cplx-003 | weaker form | 1 | 20.4 | x = 1 ⏎ x = (√(-3) - 1)/2 ⏎ x = (-1 - √(-3))/2 |
| p1-cplx-004 | weaker form | 1 | 6.9 | x = -1 ⏎ x = 1 ⏎ x = √(-1) ⏎ x = -√(-1) |
| p1-cplx-005 | pass | 1 | 2.2 | x = -√2 ⏎ x = √2 |
| nabs-004 | pass | 1 | 1.0 | x = -2 ⏎ x = 0 ⏎ x = 2 |
| nabs-005 | pass | 1 | 0.6 | x ∈ (-∞, 0] |
| nabs-006 | pass | 1 | 0.8 | x ∈ [1, ∞) |
| nabs-007 | pass | 1 | 2.5 | x = 0 ⏎ x = 2/3 ⏎ x = 2 |
| nabs-008 | pass | 1 | 1.1 | x ∈ [0, ∞) |
| nabs-009 | pass | 1 | 1.3 | x ∈ {0} ∪ [3, ∞) |
| nabs-010 | pass | 1 | 1.1 | x = -2 ⏎ x = 0 ⏎ x = 4 ⏎ x = 6 |
| w2-fact-001 | pass | 1 | 1.5 | x = -1 ⏎ x = 1 |
| w2-fact-002 | pass | 1 | 0.9 | x = 1 |
| w2-fact-003 | pass | 1 | 0.9 | x = -1 ⏎ x = 1 |
| w2-fact-004 | weaker form | 1 | 12.9 | x = (√(-4) - 2)/2 ⏎ x = (-2 - √(-4))/2 ⏎ x = (2 + √(-4))/2 ⏎ x = (2 - √(-4))/2 |
| w2-fact-005 | pass | 1 | 0.7 | x = 1 ⏎ x = 1000000 |
| w2-fact-006 | pass | 1 | 1.9 | x = -2 ⏎ x = -1/2 ⏎ x = 1/3 ⏎ x = 3 |
| w2-fact-007 | weaker form | 1 | 36.0 | x = (√(-3) - 1)/2 ⏎ x = (-1 - √(-3))/2 ⏎ x = (1 + √(-3))/2 ⏎ x = (1 - √(-3))/2 |
| w2-fact-008 | pass | 1 | 4.9 | x = -√3 ⏎ x = -√2 ⏎ x = √2 ⏎ x = √3 |
| w2-fact-009 | pass | 1 | 1.2 | x = -2 ⏎ x = -1 ⏎ x = 1 ⏎ x = 2 |
| w2-fact-010 | weaker form | 3 | 2.8 | x ≈ -0.754878 ⏎   the real root of x^3 - x^2 + 1 = 0 |
| w2-gcd-001 | pass | 2 | 1.1 | No solution |
| w2-big-001 | pass | 1 | 0.5 | x = -111111111 ⏎ x = 111111111 |
| w2-zero-001 | pass | 1 | 4.7 | x = 0 |
| w2-zero-002 | pass | 1 | 1.8 | x = 1 |
| w2-numfield-001 | pass | 1 | 2.7 | x = √2 |
| w2-numfield-002 | pass | 1 | 10.3 | x = √2 ⏎ x = √3 |
| w2-numfield-003 | pass | 1 | 5.0 | x = -2√3 ⏎ x = √3 |
| w2-sys-001 | weaker form | 3 | 7.2 | (x, y) ≈ (-1.931852, -0.517638) ⏎   x: the smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the 2nd smallest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (-0.517638, -1.931852) ⏎   x: the 2nd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the smallest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (0.517638, 1.931852) ⏎   x: the 3rd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the largest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (1.931852, 0.517638) ⏎   x: the largest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the 3rd smallest real root of y^4 - 4y^2 + 1 = 0 |
| w2-sys-002 | pass | 1 | 4.8 | (x, y, z) = (-1, 0, 1) ⏎ (x, y, z) = (-1, 1, 0) ⏎ (x, y, z) = (0, -1, 1) ⏎ (x, y, z) = (0, 1, -1) ⏎ (x, y, z) = (1, -1, 0) ⏎ (x, y, z) = (1, 0, -1) |
| w2-sys-003 | pass | 1 | 1.6 | (x, y) = (0, 0) ⏎ (x, y) = (1, 1) |
| w2-sys-004 | pass | 1 | 2.3 | (x, y, z) = (1, 1, 1) |
| w2-sys-005 | pass | 1 | 1.2 | (x, y) = (1, 2) ⏎ (x, y) = (2, 1) |
| w2-sys-006 | pass | 1 | 3.2 | (x, y) = (-2, -1) ⏎ (x, y) = (-2, 1) ⏎ (x, y) = (2, -1) ⏎ (x, y) = (2, 1) |
| w2-sys-007 | pass | 2 | 1.4 | No solution |
| w2-sys-008 | pass | 1 | 1.9 | (x, y, z) = (1, 2, 3) |
| w2-sys-009 | pass | 1 | 10.4 | (x, y) = (-1, 0) ⏎ (x, y) = ((1 - √5)/2, (1 - √5)/2) ⏎ (x, y) = (0, -1) ⏎ (x, y) = ((1 + √5)/2, (1 + √5)/2) |
| w2-homog-001 | pass | 1 | 1.8 | (x, y) = (3/2, 3/2) ⏎ (x, y) = (2, 1) |
| w2-cad-001 | pass | 1 | 14.8 | -1 < x ≤ -√2/2 and -√(1 - x^2) < y < √(1 - x^2) ⏎ or -√2/2 < x < √2/2 and x < y < √(1 - x^2) |
| w2-cad-002 | pass | 1 | 4.5 | 0 ≤ x ≤ 1 and 1 - x ≤ y ≤ √(1 - x^2) |
| w3-qe-002 | pass | 1 | 1.6 | a ∈ (-∞, -2] ∪ [2, ∞) |
| w3-qe-003 | pass | 1 | 1.3 | a ∈ (1/4, ∞) |
| w3-qe-004 | pass | 1 | 0.9 | a ∈ (-∞, 0] |
| w3-qe-005 | pass | 1 | 0.9 | a ∈ (0, ∞) |
| w3-qe-006 | pass | 1 | 2.1 | a ∈ (-∞, 2] |
| w3-qe-007 | pass | 1 | 6.3 | y ∈ [-1, √2/2) |
| w3-qe-008 | pass | 1 | 3.3 | b ≥ 0 |
| w3-qe-009 | pass | 2 | 1.3 | No solution |
| w3-qe-010 | pass | 1 | 2.7 | All real numbers |
| w3-qe-011 | pass | 1 | 1.9 | a ∈ (-1, 2) |
| w3-qe-012 | pass | 1 | 1.4 | a ∈ (-∞, 1/4] |
| w3-qe-013 | gap | 5 | 0.1 | Not solved yet: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters |
| w3-par-001 | pass | 1 | 5.7 | (x, y) = ((b + a)/2, (a - b)/2) |
| w3-par-002 | pass | 1 | 5.6 | If a = 1 and a^2 = 1: ⏎   x = 1 - ay, y ∈ ℝ ⏎ If a ≠ 1 and a^2 = 1: ⏎   No solution ⏎ If a^2 ≠ 1: ⏎   (x, y) = ((1 - a)/(1 - a^2), (1 - a)/(1 - a^2)) |
| w3-par-003 | gap | 5 | 0.4 | Not solved yet: a nonlinear system with parameters (follow-up ledger) |
| w3-par-004 | review | 1 | 16.6 | If b = a^2/4: ⏎   x = -a/2 ⏎ If b < a^2/4: ⏎   x = (√(a^2 - 4b) - a)/2 ⏎   x = (-√(a^2 - 4b) - a)/2 ⏎ If b > a^2/4: ⏎   No solution |
| w3-par-005 | pass | 1 | 1.6 | If a ≥ 0: ⏎   x = a^2 ⏎ Otherwise: ⏎   No solution |
| w3-par-006 | review | 1 | 1.3 | If a = 0: ⏎   x = 0 ⏎ If a > 0: ⏎   x = a ⏎   x = -a ⏎ If a < 0: ⏎   No solution |
| w3-par-007 | pass | 1 | 2.7 | If a > 0: ⏎   x ∈ (-√a, √a) ⏎ Otherwise: ⏎   No solution |
| w3-par-008 | pass | 1 | 1.9 | If a = 0: ⏎   No solution ⏎ If a > 0: ⏎   x ∈ (1/a, ∞) ⏎ If a < 0: ⏎   x ∈ (-∞, 1/a) |
| w3-par-009 | pass | 1 | 2.7 | x = ∛a |
| w3-par-010 | pass | 1 | 1.6 | If a > 0: ⏎   x = ln(a) ⏎ Otherwise: ⏎   No solution |
| w3-par-011 | pass | 1 | 1.0 | x = e^a |
| w3-par-012 | pass | 1 | 6.2 | If a = -1: ⏎   x = -π/2 + 2πk, k ∈ ℤ ⏎ If a = 1: ⏎   x = π/2 + 2πk, k ∈ ℤ ⏎ If a^2 < 1: ⏎   x = arcsin(a) + 2πk, k ∈ ℤ ⏎   x = π - arcsin(a) + 2πk, k ∈ ℤ ⏎ If a^2 > 1: ⏎   No solution |
| w3-par-013 | gap | 5 | 0.4 | Not solved yet: a nonlinear system with parameters (follow-up ledger) |
| w3-par-014 | gap | 5 | 0.1 | Not solved yet: transcendental constants or functions of the parameters together with parameters (follow-up ledger) |
| w3-ineq-001 | pass | 1 | 1.9 | 0 < x < 1 and 0 < y < 1 - x |
| w3-ineq-002 | pass | 1 | 2.5 | -1 ≤ x ≤ 1 and x^2 ≤ y ≤ 1 |
| w4-cplx-002 | weaker form | 3 | 6.6 | z ≈ -0.707107 - 0.707107i ⏎   a root of z^4 + 1 = 0 ⏎ z ≈ 0.707107 + 0.707107i ⏎   a root of z^4 + 1 = 0 |
| w4-cplx-003 | weaker form | 1 | 19.1 | z = -2 ⏎ z = (2 + √(-12))/2 ⏎ z = (2 - √(-12))/2 |
| w4-cplx-004 | weaker form | 3 | 11.3 | z ≈ -1.414214 + 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ -1.414214 - 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ 1.414214 + 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ 1.414214 - 1.414214i ⏎   a root of z^4 + 16 = 0 |
| w4-quad-001 | weaker form | 1 | 8.7 | z = -1 ⏎ z = -√(-1) |
| w4-exp-001 | pass | 1 | 1.0 | z = 2πki, k ∈ ℤ |
| w4-exp-002 | pass | 1 | 1.1 | z = πi + 2πki, k ∈ ℤ |
| w4-log-001 | weaker form | 3 | 5.4 | z ≈ 1.000000i ⏎   a root of z^2 + 1 = 0 |
| w4-sin-001 | pass | 1 | 100.4 | z = 2πk - ln(2 + √3)i + π/2, k ∈ ℤ ⏎ z = 2πk + π/2 - ln(2 - √3)i, k ∈ ℤ |
| w4-cos-001 | pass | 1 | 4.7 | z = πk + π/2, k ∈ ℤ |
| w4-arcsin-001 | gap | 5 | 0.1 | Not solved yet: asin of the variable over ℂ |
| w4-poly-001 | pass | 3 | 16.3 | z ≈ 1.167304 ⏎   the real root of z^5 - z - 1 = 0 ⏎ z ≈ -0.764884 + 0.352472i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ -0.764884 - 0.352472i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ 0.181232 + 1.083954i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ 0.181232 - 1.083954i ⏎   a root of z^5 - z - 1 = 0 |
| w4-grpA-L473 | gap | 5 | 315.4 | Stopped: the work limit was reached. |
| w4-cert-001 | pass | 4 | 20.9 | x ≈ 0.739085 ⏎   the root of x - cos(x) = 0 between 1/2 and 3/4 |
| w4-cert-002 | pass | 4 | 99.6 | x ≈ -1.895494 ⏎   the root of x/2 - sin(x) = 0 between -31/16 and -15/8 ⏎ x = 0 ⏎ x ≈ 1.895494 ⏎   the root of x/2 - sin(x) = 0 between 15/8 and 31/16 |
| w4-cert-003 | pass | 4 | 127.0 | x ≈ -1.315974 ⏎   the root of x^2 - 2 + e^x = 0 between -3/2 and -5/4 ⏎ x ≈ 0.537274 ⏎   the root of x^2 - 2 + e^x = 0 between 1/2 and 3/4 |
| w5-floor-002 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w5-floor-003 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lceil” is not part of the input language. |
| w5-floor-004 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w5-quintic-001 | pass | 1 | 23.7 | x = 2^(1/5) |
| w5-denest-002 | pass | 1 | 7.3 | x = -1 - √2 ⏎ x = 1 + √2 |
| w5-denest-003 | weaker form | 3 | 4.1 | x ≈ -1.931852 ⏎   the smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ -0.517638 ⏎   the 2nd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ 0.517638 ⏎   the 3rd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ 1.931852 ⏎   the largest real root of x^4 - 4x^2 + 1 = 0 |
| w5-radical-001 | pass | 1 | 6.6 | x = -2 - √3 ⏎ x = √3 - 2 ⏎ x = 4 |
| w5-radical-002 | pass | 1 | 7.1 | x = -∛2 ⏎ x = 1 |
| w5-radical-003 | weaker form | 3 | 8.2 | x = ∛2 ⏎ x ≈ -0.629961 + 1.091124i ⏎   a root of x^3 - 2 = 0 ⏎ x ≈ -0.629961 - 1.091124i ⏎   a root of x^3 - 2 = 0 |
| w5-cyclic-001 | weaker form | 3 | 6.9 | x ≈ -1.918986 ⏎   the smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ -1.309721 ⏎   the 2nd smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ -0.284630 ⏎   the 3rd smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ 0.830830 ⏎   the 4th smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ 1.682507 ⏎   the largest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 |
| w5-cubic-002 | weaker form | 3 | 2.5 | x ≈ -1.532089 ⏎   the smallest real root of x^3 - 3x - 1 = 0 ⏎ x ≈ -0.347296 ⏎   the 2nd smallest real root of x^3 - 3x - 1 = 0 ⏎ x ≈ 1.879385 ⏎   the largest real root of x^3 - 3x - 1 = 0 |
| w5-galois-001 | weaker form | 3 | 13.4 | x ≈ -0.809017 + 0.587785i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ -0.809017 - 0.587785i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ 0.309017 + 0.951057i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ 0.309017 - 0.951057i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 |
| w5-trig-001 | pass | 1 | 10.8 | x = 2πk, k ∈ ℤ ⏎ x = π/2 + 2πk, k ∈ ℤ |
| w5-trig-002 | pass | 1 | 30.8 | x = πk, k ∈ ℤ ⏎ x = π/4 + πk/2, k ∈ ℤ |
| w5-trig-003 | pass | 1 | 7.6 | x = π/2 + 2πk, k ∈ ℤ |
| w5-trig-004 | pass | 1 | 75.8 | x = π/2 - arctan(4/3) + 2πk, k ∈ ℤ |
| w5-implicit-001 | pass | 3 | 3.9 | x ∈ (r₁, ∞) ⏎   r₁ ≈ 1.167304: the real root of r₁^5 - r₁ - 1 = 0 |
| w5-implicit-002 | weaker form | 3 | 3.3 | x ∈ (-∞, r₁) ⏎   r₁ ≈ 2.094551: the real root of r₁^3 - 2r₁ - 5 = 0 |
| w5-check-001 | gap | 5 | 0.1 | Not supported: no target variable |
| w5-check-002 | gap | 5 | 0.3 | Not supported: no target variable |
| w5-simplify-001 | pass | 1 | 0.3 | x = 0 |
| w5-simplify-002 | pass | 1 | 2.6 | x = 2 |
| w6-ode-002 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-003 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-004 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-005 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-006 | gap | 5 | 0.0 | Refused by the page: function-power: A power on the function \(y\) reads two ways.; A derivative cannot be solved yet. |
| w6-ode-007 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-008 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-009 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-010 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-ode-011 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| w6-rec-001 | gap | 5 | 0.0 | Refused by the page: A matrix entry cannot be solved yet. |
| w6-rec-002 | gap | 5 | 0.0 | Refused by the page: A matrix entry cannot be solved yet. |
| w6-rec-003 | gap | 5 | 0.0 | Refused by the page: A matrix entry cannot be solved yet. |
| w6-rec-004 | gap | 5 | 0.0 | Refused by the page: A matrix entry cannot be solved yet. |
| parked-L57-complex | parked | 0 | 0.0 |  |
| parked-L60-real | parked | 0 | 0.0 |  |
| parked-L62-real | parked | 0 | 0.0 |  |
| parked-L62-complex | parked | 0 | 0.0 |  |
| parked-L318-real | parked | 0 | 0.0 |  |
| parked-L430-real | parked | 0 | 0.0 |  |
| parked-L430-complex | parked | 0 | 0.0 |  |
| parked-L587-real | parked | 0 | 0.0 |  |
| parked-L587-complex | parked | 0 | 0.0 |  |
| parked-L589-real | parked | 0 | 0.0 |  |
| parked-L589-complex | parked | 0 | 0.0 |  |
| parked-L602-real | parked | 0 | 0.0 |  |
| parked-L602-complex | parked | 0 | 0.0 |  |
| parked-L605-real | parked | 0 | 0.0 |  |
| parked-L605-complex | parked | 0 | 0.0 |  |
| parked-L623-real | parked | 0 | 0.0 |  |
| parked-L646-real | parked | 0 | 0.0 |  |
| parked-L646-complex | parked | 0 | 0.0 |  |
| parked-L651-real | parked | 0 | 0.0 |  |
| parked-L651-complex | parked | 0 | 0.0 |  |
| parked-L663-real | parked | 0 | 0.0 |  |
| parked-L663-complex | parked | 0 | 0.0 |  |
| parked-L669-real | parked | 0 | 0.0 |  |
| parked-L669-complex | parked | 0 | 0.0 |  |
| parked-L683-real | parked | 0 | 0.0 |  |
| parked-L685-real | parked | 0 | 0.0 |  |
| parked-L762-real | parked | 0 | 0.0 |  |
| parked-L762-complex | parked | 0 | 0.0 |  |
| parked-L771-real | parked | 0 | 0.0 |  |
| parked-L771-complex | parked | 0 | 0.0 |  |
| parked-L805-real | parked | 0 | 0.0 |  |
| parked-L805-complex | parked | 0 | 0.0 |  |
| parked-L851-real | parked | 0 | 0.0 |  |
| parked-L851-complex | parked | 0 | 0.0 |  |
| parked-L857-complex | parked | 0 | 0.0 |  |
| parked-L859-complex | parked | 0 | 0.0 |  |
| parked-L877-real | parked | 0 | 0.0 |  |
| parked-L877-complex | parked | 0 | 0.0 |  |
| parked-L904-real | parked | 0 | 0.0 |  |
| parked-L904-complex | parked | 0 | 0.0 |  |
| parked-L1156-complex | parked | 0 | 0.0 |  |
| parked-L1176-real | parked | 0 | 0.0 |  |
| parked-L1180-complex | parked | 0 | 0.0 |  |
| parked-L1309-real | parked | 0 | 0.0 |  |
| parked-L1309-complex | parked | 0 | 0.0 |  |
| parked-L1353-complex | parked | 0 | 0.0 |  |
| parked-L1432-complex | parked | 0 | 0.0 |  |
| parked-L1454-real | parked | 0 | 0.0 |  |
| parked-L1472-real | parked | 0 | 0.0 |  |
| parked-L1475-real | parked | 0 | 0.0 |  |
| parked-L1476-real | parked | 0 | 0.0 |  |
| parked-L1477-complex | parked | 0 | 0.0 |  |
| parked-L1478-real | parked | 0 | 0.0 |  |
| parked-L1479-real | parked | 0 | 0.0 |  |
| parked-L1533-real | parked | 0 | 0.0 |  |
| parked-L1533-complex | parked | 0 | 0.0 |  |
| adv-extraneous-001 | pass | 1 | 1.1 | x = 4 |
| adv-extraneous-002 | pass | 2 | 1.3 | No solution |
| adv-domain-001 | gap | 5 | 0.6 | Not solved yet: an identity in the logarithm |
| adv-domain-002 | pass | 2 | 0.8 | No solution |
| adv-domain-003 | gap | 5 | 927074.0 | Stopped: the work limit was reached. |
| adv-domain-004 | pass | 1 | 6328.3 | x ∈ (-∞, 0) ∪ (0, ∞) |
| adv-domain-005 | pass | 1 | 0.7 | x ∈ (0, ∞) |
| adv-domain-006 | pass | 1 | 0.4 | All real numbers |
| adv-domain-007 | pass | 2 | 0.5 | No solution |
| adv-domain-008 | pass | 1 | 2.4 | x = 2 |
| adv-branch-001 | pass | 1 | 0.8 | x ∈ [0, ∞) |
| adv-branch-002 | pass | 1 | 0.7 | x ∈ (-∞, 0] |
| adv-branch-003 | pass | 1 | 0.3 | All real numbers |
| adv-branch-004 | pass | 1 | 0.6 | x ∈ [0, ∞) |
| adv-branch-005 | gap | 5 | 1.3 | Not solved yet: mixed transcendental kernels |
| adv-branch-006 | gap | 5 | 0.5 | Not solved yet: the variable outside trig kernels |
| adv-branch-007 | gap | 5 | 0.1 | Not supported: absolute values and radicals of the target are decided over the reals only |
| adv-ineq-001 | pass | 1 | 0.9 | x ∈ {1} ∪ [2, ∞) |
| adv-ineq-002 | pass | 1 | 0.9 | x ∈ (2, ∞) |
| adv-ineq-003 | pass | 1 | 0.7 | x ∈ (1, ∞) |
| adv-ineq-004 | pass | 1 | 0.4 | x ∈ (-∞, 0) ∪ (0, ∞) |
| adv-ineq-005 | pass | 1 | 1.0 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| adv-param-001 | pass | 1 | 2.3 | If a = 1: ⏎   All real numbers ⏎ Otherwise: ⏎   x = 1 + a |
| adv-param-002 | pass | 1 | 0.1 | All real numbers |
| adv-param-003 | pass | 2 | 0.1 | No solution |
| adv-system-001 | pass | 1 | 1.0 | x = 1 - y, y ∈ ℝ |
| adv-system-002 | fail | 6 | 0.9 | verification-failed: a finite answer for an infinite system |
| adv-system-003 | weaker form | 1 | 3.0 | x = 0, y ∈ ℝ, y = 0 |
| adv-zero-001 | pass | 2 | 2.3 | No solution |
| adv-zero-002 | pass | 1 | 2.1 | All real numbers |
| adv-num-001 | pass | 1 | 17.5 | x = 100000000 - 3√1111111111111111 ⏎ x = 100000000 + 3√1111111111111111 |
| adv-num-002 | pass | 1 | 0.9 | x = 1 ⏎ x = 10000000001/10000000000 |
| adv-num-003 | pass | 1 | 14.3 | x = 1 ⏎ x = 2 ⏎ x = 3 ⏎ x = 4 ⏎ x = 5 ⏎ x = 6 ⏎ x = 7 ⏎ x = 8 ⏎ x = 9 ⏎ x = 10 ⏎ x = 11 ⏎ x = 12 ⏎ x = 13 ⏎ x = 14 ⏎ x = 15 ⏎ x = 16 ⏎ x = 17 ⏎ x = 18 ⏎ x = 19 ⏎ x = 20 |
| adv-num-004 | gap | 5 | 295.8 | Stopped: the work limit was reached. |
| adv-num-005 | pass | 1 | 4.3 | x = -1 ⏎ x = 1 |
| adv-trans-001 | pass | 1 | 1.9 | x = 2 |
| adv-trans-002 | pass | 1 | 3.3 | x = e^(-1) ⏎ x = e |
| adv-trans-003 | pass | 1 | 0.9 | x = 2 |
| adv-trans-004 | pass | 1 | 7.1 | x = 1/(πk - π), k ∈ ℤ, k ≤ 0 ⏎ x = 1/(πk + π), k ∈ ℤ, k ≥ 0 |
| adv-trans-005 | pass | 1 | 12.5 | x = 2πk, k ∈ ℤ ⏎ x = π/3 + 2πk/3, k ∈ ℤ |
| w2-fact-011 | pass | 1 | 61.1 | x = -1 ⏎ x = 1 |
| w2-fact-012 | fail | 6 | 2742.2 | Canonical result rejected: Canonical result exceeds the 10000 node limit. |
| w2-fact-013 | weaker form | 3 | 3487.1 | x ≈ -11.344708 ⏎   the smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -8.516281 ⏎   the 2nd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -7.880607 ⏎   the 3rd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -6.872572 ⏎   the 4th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -6.053206 ⏎   the 5th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -5.382332 ⏎   the smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -5.052180 ⏎   the 6th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -4.711459 ⏎   the 7th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -4.044145 ⏎   the 8th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -3.408471 ⏎   the 9th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -3.224779 ⏎   the 10th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -2.589104 ⏎   the 11th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -2.553905 ⏎   the 2nd smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -1.918231 ⏎   the 3rd smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -1.883032 ⏎   the 12th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -1.581070 ⏎   the 13th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -1.247357 ⏎   the 14th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -0.910196 ⏎   the 4th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -0.580044 ⏎   the 15th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -0.239323 ⏎   the 16th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.239323 ⏎   the 17th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.580044 ⏎   the 18th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.910196 ⏎   the 5th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 1.247357 ⏎   the 19th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.581070 ⏎   the 20th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.883032 ⏎   the 21st smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.918231 ⏎   the 6th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 2.553905 ⏎   the 7th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 2.589104 ⏎   the 22nd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 3.224779 ⏎   the 23rd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 3.408471 ⏎   the 24th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 4.044145 ⏎   the 25th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 4.711459 ⏎   the 26th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 5.052180 ⏎   the 27th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 5.382332 ⏎   the largest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 6.053206 ⏎   the 28th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 6.872572 ⏎   the 29th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 7.880607 ⏎   the 30th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 8.516281 ⏎   the 31st smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 11.344708 ⏎   the largest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 |
| w2-numfield-004 | pass | 1 | 9.4 | x = √2 ⏎ x = √3 |
| w2-numfield-005 | pass | 1 | 4.2 | x = 1 ⏎ x = √2 |
| w2-mvfact-001 | pass | 1 | 2.1 | x = a ⏎ x = -a |
| w2-mvfact-002 | pass | 1 | 6.9 | x = -b ⏎ x = -a |
| w2-mvfact-003 | pass | 1 | 4.1 | If a ≤ 0: ⏎   x = 0 ⏎ Otherwise: ⏎   x = 0 ⏎   x = √a ⏎   x = -√a |
| w2-mvfact-004 | weaker form | 1 | 14.9 | If a ≤ 1: ⏎   x = √(-4(a - 1))/2 ⏎   x = √(-4(a - 4))/2 ⏎   x = -√(-4(a - 1))/2 ⏎   x = -√(-4(a - 4))/2 ⏎ If 1 < a ≤ 4: ⏎   x = √(-4(a - 4))/2 ⏎   x = -√(-4(a - 4))/2 ⏎ If a > 4: ⏎   No solution |
| w2-mvfact-005 | pass | 1 | 6.0 | x = -b ⏎ x = -a |
| w2-cad-003 | pass | 1 | 1.7 | x > 0 and -x < y < x |
| w2-cadspeed-001 | gap | 5 | 26444.5 | Stopped: the work limit was reached. |
| w2-cadspeed-002 | review | 3 | 14584.3 | -√42/4 < x ≤ r₂ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y < r₆ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or y = r₆ and z = 0 ⏎ or r₂ < x ≤ r₇ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y < r₈ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₈ ≤ y < r₆ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or y = r₆ and z = 0 ⏎ or r₇ < x < r₉ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y < r₁₁ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₁ ≤ y < r₈ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₈ ≤ y < r₆ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or y = r₆ and z = 0 ⏎ or r₉ ≤ x < r₁₂ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y < r₆ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or y = r₆ and z = 0 ⏎ or r₁₂ ≤ x < 0 and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < 0 and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or 0 < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y < r₆ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or y = r₆ and z = 0 ⏎ or 0 < x ≤ r₁₃ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₁₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₄ ≤ y < r₁₅ and z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₅ ≤ y < 0 and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or 0 < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y ≤ r₈ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₈ < y < r₁₁ and z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎ or r₁₃ < x < r₁₆ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₁₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₄ ≤ y < r₁₅ and z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₅ ≤ y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y ≤ r₈ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₈ < y < r₁₁ and z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎ or r₁₆ ≤ x < r₁₇ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y ≤ r₁₀ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₀ < y < r₁₁ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₁₁ ≤ y ≤ r₈ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎ or r₁₇ ≤ x ≤ r₁₈ and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   or r₅ < y ≤ r₈ and z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎ or r₁₈ < x < √42/4 and: ⏎   y = r₃ and z = 0 ⏎   or r₃ < y < r₄ and: ⏎     z = -√(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎     or z = √(4x^2 - y^4 - x^4 - 2x^2y^2 - 4y^2) ⏎   r₂ ≈ -1.158054: the 2nd smallest real root of r₂^4 - 17r₂^2 + 21 = 0 ⏎   r₃: the smallest real root of y^4 + 4y^2 + 2x^2y^2 + x^4 - 4x^2 = 0 in y ⏎   r₄: the smallest real root of y^4 + 3y^2 + 2x^2y^2 + 3 + x^4 - 5x^2 = 0 in y ⏎   r₅: the 2nd smallest real root of y^4 + 2x^2y^2 + 3y^2 + 3 + x^4 - 5x^2 = 0 in y ⏎   r₆: the 2nd smallest real root of y^4 + 2x^2y^2 + 4y^2 + x^4 - 4x^2 = 0 in y ⏎   r₇ ≈ -0.878266: the 2nd smallest real root of 3r₇^6 - 56r₇^4 + 9r₇^2 + 25 = 0 ⏎   r₈: the 2nd smallest real root of y^4 + 4y^2 + 2x^2y^2 + x^4 - 3x^2 = 0 in y ⏎   r₉ ≈ -0.877964: the smallest real root of 25r₉^4 - 5r₉^2 - 11 = 0 ⏎   r₁₀: the 3rd smallest real root of y^6 + 5y^4 + 2x^2y^4 - 6x^2y^2 + x^4y^2 + x^4 = 0 in y ⏎   r₁₁: the 4th smallest real root of y^6 + 5y^4 + 2x^2y^4 + x^4y^2 - 6x^2y^2 + x^4 = 0 in y ⏎   r₁₂ ≈ -0.835000: the 2nd smallest real root of r₁₂^4 - 5r₁₂^2 + 3 = 0 ⏎   r₁₃ ≈ 0.835000: the 3rd smallest real root of r₁₃^4 - 5r₁₃^2 + 3 = 0 ⏎   r₁₄: the smallest real root of y^6 + 5y^4 + 2x^2y^4 - 6x^2y^2 + x^4y^2 + x^4 = 0 in y ⏎   r₁₅: the smallest real root of y^4 + 2x^2y^2 + 4y^2 + x^4 - 3x^2 = 0 in y ⏎   r₁₆ ≈ 0.877964: the largest real root of 25r₁₆^4 - 5r₁₆^2 - 11 = 0 ⏎   r₁₇ ≈ 0.878266: the 3rd smallest real root of 3r₁₇^6 - 56r₁₇^4 + 9r₁₇^2 + 25 = 0 ⏎   r₁₈ ≈ 1.158054: the 3rd smallest real root of r₁₈^4 - 17r₁₈^2 + 21 = 0 |
| w2-cadspeed-003 | gap | 5 | 47162.7 | Stopped: the work limit was reached. |
| w2-cadspeed-004 | gap | 5 | 32691.6 | Stopped: the work limit was reached. |
| w2-cadspeed-005 | review | 3 | 238.5 | 0 < x < r₁ and r₂ < y < r₃ and z = r₄ ⏎ or 1 < x < 3 and 0 < y < r₅ and z = r₄ ⏎   r₁ ≈ 0.643594: the largest real root of r₁^4 + 2r₁^2 - 1 = 0 ⏎   r₂: the 3rd smallest real root of 2x^2y^4 + y^4 + x^4y^4 + 2x^4y^2 + 8x^2y^2 - 10y^2 + 9 - 10x^2 + x^4 = 0 in y ⏎   r₃: the 4th smallest real root of x^4y^4 + y^4 + 2x^2y^4 + 8x^2y^2 + 2x^4y^2 - 10y^2 + 9 - 10x^2 + x^4 = 0 in y ⏎   r₄: the 2nd smallest real root of z^4 + 2y^2z^2 + 6z^2 + 2x^2z^2 + 9 - 10x^2 + x^4 + y^4 + 2x^2y^2 - 10y^2 = 0 in z ⏎   r₅: the 2nd smallest real root of 2x^2y^4 + x^4y^4 + y^4 - 10y^2 + 2x^4y^2 + 8x^2y^2 + 9 - 10x^2 + x^4 = 0 in y |
| w2-cadspeed-006 | review | 3 | 515.4 | -√2 < x < 0 and -√(2 - x^2) < y < √(2 - x^2) and z = r₂ ⏎ or x = 0 and: ⏎   -√2 < y < 0 and z = r₂ ⏎   or 0 < y < √2 and z = r₂ ⏎ or 0 < x < 1 and: ⏎   -√(2 - x^2) < y < -√(x^3) and z = r₂ ⏎   or y = -√(x^3) and z = r₄ ⏎   or -√(x^3) < y ≤ 0 and z = r₅ ⏎   or 0 < y ≤ 3x^2/2 - x^3/2 and: ⏎     z = r₂ ⏎     or z = r₅ ⏎   or 3x^2/2 - x^3/2 < y < √(x^3) and: ⏎     z = r₂ ⏎     or z = r₄ ⏎     or z = r₅ ⏎   or y = √(x^3) and: ⏎     z = r₂ ⏎     or z = r₄ ⏎   or √(x^3) < y < √(2 - x^2) and z = r₂ ⏎ or 1 ≤ x < √2 and: ⏎   -√(2 - x^2) < y ≤ 0 and z = r₅ ⏎   or 0 < y < √(2 - x^2) and: ⏎     z = r₂ ⏎     or z = r₅ ⏎   r₂: the smallest real root of z^3 - 3xz + 2y = 0 in z ⏎   r₄: the 2nd smallest real root of z^3 - 3xz + 2y = 0 in z ⏎   r₅: the 3rd smallest real root of z^3 - 3xz + 2y = 0 in z |
| w2-cadspeed-007 | review | 3 | 25441.8 | -1 < x < 0 and: ⏎   y = (2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) and z = 1 - x(2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) ⏎   or y = (2√(1 - x^4 + x^2) + 2x)/(2 + 2x^2) and z = 1 - x(2√(1 - x^4 + x^2) + 2x)/(2 + 2x^2) ⏎ or 0 ≤ x ≤ 1 and y = (2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) and z = 1 - x(2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) ⏎ or 1 < x < r₁ and: ⏎   y = (2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) and z = 1 - x(2x - 2√(1 - x^4 + x^2))/(2 + 2x^2) ⏎   or y = (2√(1 - x^4 + x^2) + 2x)/(2 + 2x^2) and z = 1 - x(2√(1 - x^4 + x^2) + 2x)/(2 + 2x^2) ⏎ or x = r₁ and y = r₂ and z = (3 - √5)/2 ⏎   r₁ ≈ 1.272020: the largest real root of r₁^4 - r₁^2 - 1 = 0 ⏎   r₂ ≈ 0.485868: the largest real root of r₂^4 + 4r₂^2 - 1 = 0 |
| w2-cadspeed-008 | pass | 1 | 7982.9 | M ∈ [9√2/32, ∞) |
