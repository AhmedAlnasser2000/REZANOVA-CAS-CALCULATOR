# Equation benchmark: report

Written by `crates/rezanova-equation/tests/benchmark.rs` (REZANOVA_BENCHMARK_REPORT); the cases are in `cases.jsonl`, the pinned grades in `grades.tsv`. Times are native, on the machine that wrote this file: they are published, never a grade.

**All cases:** fail 1, gap 41, parked 56, pass 256, review 7, weaker form 16.

| Wave | Grades |
| --- | --- |
| W2 | fail 1, gap 3, pass 39, review 4, weaker form 3 |
| W3 | gap 4, parked 29, pass 23, review 2 |
| W4 | gap 6, parked 25, pass 11, weaker form 3 |
| W5 | gap 6, parked 2, pass 11, weaker form 8 |
| W6 | gap 15 |
| phase1 | gap 7, pass 172, review 1, weaker form 2 |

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
| p1-poly-002 | pass | 1 | 3.2 | x = -√2 ⏎ x = √2 |
| p1-poly-003 | pass | 1 | 8.1 | x = ∛2 |
| p1-poly-004 | pass | 3 | 5.0 | x ≈ 1.167304 ⏎   the real root of x^5 - x - 1 = 0 |
| p1-rat-001 | pass | 2 | 1.9 | No solution |
| p1-rad-001 | pass | 1 | 1.9 | x = 6 |
| p1-exp-001 | pass | 1 | 1.9 | x = 0 ⏎ x = 1 |
| p1-log-001 | gap | 5 | 1.0 | Not solved yet: non-rational multiple of a logarithm |
| p1-trig-001 | pass | 1 | 9.9 | x = π/6 + 2πk, k ∈ ℤ ⏎ x = 5π/6 + 2πk, k ∈ ℤ |
| p1-abs-001 | pass | 1 | 0.9 | x ∈ [-1, 4] |
| p1-ineq-001 | pass | 1 | 0.9 | x ∈ (-∞, -1) ∪ (4, ∞) |
| p1-sys-001 | pass | 1 | 8.2 | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) |
| p1-param-001 | pass | 1 | 13.0 | If a = 0: ⏎   x = -1 ⏎ If a ≠ 0 and a ≤ 1/4: ⏎   x = (-1 - √(1 - 4a))/(2a) ⏎   x = (-1 + √(1 - 4a))/(2a) ⏎ If a > 1/4: ⏎   No solution |
| p1-lambert-001 | pass | 1 | 48.6 | x = -2 - W₀(-e^(-2)) ⏎ x = -2 - W₋₁(-e^(-2)) |
| nabs-001 | pass | 1 | 1.6 | x ∈ {0} ∪ [1, ∞) |
| nabs-002 | pass | 1 | 1.3 | x ∈ (0, 1) |
| nabs-003 | gap | 5 | 0.4 | Assuming a > 0 ⏎ Not solved yet: mixed or nested kernels of the target with parameters (follow-up ledger) |
| w5-denest-001 | weaker form | 3 | 4.1 | x ≈ -3.146264 ⏎   the smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ -0.317837 ⏎   the 2nd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 0.317837 ⏎   the 3rd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 3.146264 ⏎   the largest real root of x^4 - 10x^2 + 1 = 0 |
| w5-cubic-001 | weaker form | 3 | 2.7 | x ≈ -1.879385 ⏎   the smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 0.347296 ⏎   the 2nd smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 1.532089 ⏎   the largest real root of x^3 - 3x + 1 = 0 |
| w3-qe-001 | pass | 1 | 2.0 | a ∈ (-2, 2) |
| w4-cplx-001 | pass | 1 | 6.1 | x = i ⏎ x = -i |
| w4-lambert-001 | gap | 5 | 0.2 | Not solved yet: the variable outside exponential or logarithmic kernels over ℂ (Lambert class) |
| w5-floor-001 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w6-ode-001 | gap | 5 | 0.0 | Refused by the page: A derivative cannot be solved yet. |
| grpA-L1008 | gap | 5 | 260.6 | Stopped: the work limit was reached. |
| grpA-L474 | gap | 5 | 305.6 | Stopped: the work limit was reached. |
| p1-poly-005 | pass | 1 | 1.1 | x = 2 |
| p1-poly-006 | pass | 1 | 0.9 | x = 6 |
| p1-poly-007 | pass | 1 | 0.9 | x = -2 ⏎ x = 2 |
| p1-poly-008 | pass | 1 | 1.0 | x = -1 |
| p1-poly-009 | pass | 1 | 5.1 | x = (1 - √5)/2 ⏎ x = (1 + √5)/2 |
| p1-poly-010 | pass | 1 | 1.3 | x = -1/2 ⏎ x = 2 |
| p1-poly-011 | pass | 1 | 1.4 | x = 1 ⏎ x = 2 ⏎ x = 3 |
| p1-poly-012 | pass | 1 | 1.2 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| p1-poly-013 | pass | 1 | 1.4 | x = -2 ⏎ x = -1 ⏎ x = 1 ⏎ x = 2 |
| p1-poly-014 | pass | 1 | 1.2 | x = -2 ⏎ x = 2 |
| p1-poly-015 | pass | 1 | 1.2 | x = -1 |
| p1-poly-016 | pass | 1 | 1.0 | x = 1 |
| p1-poly-017 | pass | 1 | 1.3 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| p1-poly-018 | pass | 2 | 0.9 | No solution |
| p1-poly-019 | pass | 2 | 1.6 | No solution |
| p1-poly-020 | weaker form | 3 | 5.1 | x ≈ 2.094551 ⏎   the real root of x^3 - 2x - 5 = 0 |
| p1-poly-021 | pass | 1 | 5.3 | x = 1 - √2 ⏎ x = 1 + √2 |
| p1-poly-022 | pass | 1 | 1.1 | x = 3/2 |
| p1-poly-023 | pass | 1 | 1.8 | x = -1 ⏎ x = 1 |
| p1-poly-024 | pass | 1 | 4.1 | x = -√3 ⏎ x = √3 |
| p1-poly-025 | pass | 1 | 1.5 | x = -1 ⏎ x = 1 ⏎ x = 2 |
| p1-poly-026 | pass | 1 | 0.5 | x = 0 |
| p1-poly-027 | pass | 1 | 1.7 | x = -2 ⏎ x = 1 ⏎ x = 3 |
| p1-poly-028 | pass | 1 | 1.4 | x = 1 |
| p1-rat-002 | pass | 1 | 1.5 | x = 2 |
| p1-rat-003 | pass | 1 | 2.3 | x = -3/5 ⏎ x = 2 |
| p1-rat-004 | pass | 1 | 1.3 | x = -1 |
| p1-rat-005 | pass | 2 | 1.1 | No solution |
| p1-rat-006 | pass | 2 | 1.4 | No solution |
| p1-rat-007 | pass | 1 | 1.8 | x ∈ (-∞, -3) ∪ [2, ∞) |
| p1-rat-008 | pass | 1 | 1.4 | x ∈ (-∞, 0) ∪ (1, ∞) |
| p1-rat-009 | pass | 1 | 1.5 | x ∈ (-∞, -2) ∪ (-2, ∞) |
| p1-rad-002 | pass | 1 | 1.4 | x = 9 |
| p1-rad-003 | pass | 1 | 2.0 | x = 3 |
| p1-rad-004 | pass | 1 | 2.0 | x = 4 |
| p1-rad-005 | pass | 1 | 2.4 | x = 9 |
| p1-rad-006 | pass | 1 | 1.3 | x = 7 |
| p1-rad-007 | pass | 2 | 0.8 | No solution |
| p1-rad-008 | pass | 1 | 3.0 | x = -4 ⏎ x = 4 |
| p1-rad-009 | pass | 1 | 3.0 | x = 6 |
| p1-exp-002 | pass | 1 | 1.2 | x = 3 |
| p1-exp-003 | pass | 1 | 3.9 | x = ln(5) |
| p1-exp-004 | pass | 1 | 2.1 | x = 0 ⏎ x = 1 |
| p1-exp-005 | pass | 1 | 1.2 | x = 3 |
| p1-exp-006 | pass | 2 | 0.6 | No solution |
| p1-exp-007 | pass | 1 | 4.8 | x = 0 ⏎ x = ln(2) |
| p1-exp-008 | pass | 1 | 19.6 | x = ln(3)/(ln(3) - ln(2)) |
| p1-exp-009 | pass | 1 | 0.9 | x = 3 |
| p1-log-002 | pass | 1 | 2.0 | x = e^2 |
| p1-log-003 | pass | 1 | 1.0 | x = 0 |
| p1-log-004 | pass | 1 | 8.5 | x = 3 |
| p1-log-005 | pass | 1 | 2.2 | x = 100 |
| p1-log-006 | pass | 1 | 3.3 | x = -e ⏎ x = e |
| p1-log-007 | pass | 1 | 3.0 | x = e^(-1) |
| p1-log-008 | pass | 1 | 5.8 | x = e ⏎ x = e^2 |
| p1-log-009 | pass | 1 | 1.9 | x = 3 |
| p1-trig-002 | pass | 1 | 5.1 | x = π/2 + πk, k ∈ ℤ |
| p1-trig-003 | pass | 1 | 7.4 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-004 | pass | 1 | 2.6 | x = πk, k ∈ ℤ |
| p1-trig-005 | pass | 1 | 8.4 | x = -π/3 + 2πk, k ∈ ℤ ⏎ x = π/3 + 2πk, k ∈ ℤ |
| p1-trig-006 | pass | 2 | 0.6 | No solution |
| p1-trig-007 | pass | 1 | 24.1 | x = π/4 + πk/2, k ∈ ℤ |
| p1-trig-008 | pass | 1 | 3.9 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-009 | pass | 1 | 8.7 | x = π/4 + πk, k ∈ ℤ |
| p1-trig-010 | pass | 1 | 8.3 | x = 2πk/3, k ∈ ℤ |
| p1-trig-011 | pass | 1 | 2.4 | x ∈ (2πk, π + 2πk), k ∈ ℤ |
| p1-trig-012 | pass | 1 | 6.1 | x = -2π/3 + 2πk, k ∈ ℤ ⏎ x = 2π/3 + 2πk, k ∈ ℤ |
| p1-trig-013 | pass | 1 | 6.7 | x = π/3 + πk, k ∈ ℤ |
| p1-abs-002 | pass | 1 | 0.9 | x = -2 ⏎ x = 8 |
| p1-abs-003 | pass | 1 | 1.4 | x = -5 ⏎ x = 1 |
| p1-abs-004 | pass | 2 | 0.4 | No solution |
| p1-abs-005 | pass | 1 | 0.7 | x ∈ (-2, 4) |
| p1-abs-006 | pass | 1 | 0.8 | x ∈ (-∞, -6] ∪ [2, ∞) |
| p1-abs-007 | pass | 1 | 4.0 | x = -√7 ⏎ x = -1 ⏎ x = 1 ⏎ x = √7 |
| p1-abs-008 | pass | 1 | 1.5 | x ∈ [0, 2] |
| p1-abs-009 | pass | 1 | 1.0 | x ∈ [1, ∞) |
| p1-ineq-002 | pass | 1 | 0.7 | x ∈ (-2, 2) |
| p1-ineq-003 | pass | 1 | 0.9 | x ∈ [2, 3] |
| p1-ineq-004 | pass | 1 | 1.4 | x ∈ (-1, 0) ∪ (1, ∞) |
| p1-ineq-005 | pass | 1 | 1.0 | All real numbers |
| p1-ineq-006 | pass | 2 | 0.6 | No solution |
| p1-ineq-007 | pass | 1 | 0.8 | x = 1 |
| p1-ineq-008 | pass | 1 | 0.8 | x ∈ (4, ∞) |
| p1-ineq-009 | pass | 1 | 1.1 | x ∈ (-2, -1) ∪ (1, 2) |
| p1-sys-002 | pass | 1 | 0.8 | (x, y) = (2, 1) |
| p1-sys-003 | pass | 1 | 1.0 | (x, y) = (3, 2) |
| p1-sys-004 | pass | 1 | 1.4 | (x, y, z) = (1, 2, 3) |
| p1-sys-005 | pass | 2 | 0.5 | No solution |
| p1-sys-006 | pass | 1 | 1.4 | (x, y) = (2, 3) ⏎ (x, y) = (3, 2) |
| p1-sys-007 | pass | 1 | 1.5 | (x, y) = (3, 4) ⏎ (x, y) = (4, 3) |
| p1-sys-008 | pass | 1 | 1.4 | (x, y) = (0, 0) ⏎ (x, y) = (2, 4) |
| p1-sys-009 | pass | 1 | 14.9 | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (-√2/2, √2/2) ⏎ (x, y) = (√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) |
| p1-param-002 | pass | 1 | 2.6 | If a ≠ 0: ⏎   x = 1/a ⏎ Otherwise: ⏎   No solution |
| p1-param-003 | review | 1 | 2.9 | If a ≥ 0: ⏎   x = √a ⏎   x = -√a ⏎ Otherwise: ⏎   No solution |
| p1-param-004 | pass | 1 | 1.0 | x = b - a |
| p1-param-005 | pass | 1 | 8.7 | If a = 0 and b = 0: ⏎   All real numbers ⏎ If a = 0 and b ≠ 0: ⏎   No solution ⏎ If a ≠ 0: ⏎   x = -b/a |
| p1-param-006 | pass | 1 | 1.8 | x = a |
| p1-param-007 | pass | 1 | 3.0 | If a ≠ 0: ⏎   x = a ⏎ Otherwise: ⏎   No solution |
| p1-lambert-002 | pass | 1 | 20.7 | x = W₀(1) |
| p1-lambert-003 | pass | 1 | 27.0 | x = W₀(1) |
| p1-lambert-004 | pass | 1 | 29.8 | x = -W₀(-ln(2)/4)/ln(2) ⏎ x = 4 |
| p1-lambert-005 | pass | 1 | 34.7 | x = e^W₀(1) |
| p1-cplx-001 | pass | 1 | 10.3 | x = 2i ⏎ x = -2i |
| p1-cplx-002 | pass | 1 | 16.4 | x = -1 + 2i ⏎ x = -1 - 2i |
| p1-cplx-003 | pass | 1 | 23.5 | x = 1 ⏎ x = (-1 + i√3)/2 ⏎ x = (-1 - i√3)/2 |
| p1-cplx-004 | pass | 1 | 8.6 | x = -1 ⏎ x = 1 ⏎ x = i ⏎ x = -i |
| p1-cplx-005 | pass | 1 | 2.3 | x = -√2 ⏎ x = √2 |
| nabs-004 | pass | 1 | 1.2 | x = -2 ⏎ x = 0 ⏎ x = 2 |
| nabs-005 | pass | 1 | 0.9 | x ∈ (-∞, 0] |
| nabs-006 | pass | 1 | 1.3 | x ∈ [1, ∞) |
| nabs-007 | pass | 1 | 3.4 | x = 0 ⏎ x = 2/3 ⏎ x = 2 |
| nabs-008 | pass | 1 | 1.7 | x ∈ [0, ∞) |
| nabs-009 | pass | 1 | 2.5 | x ∈ {0} ∪ [3, ∞) |
| nabs-010 | pass | 1 | 2.2 | x = -2 ⏎ x = 0 ⏎ x = 4 ⏎ x = 6 |
| w2-fact-001 | pass | 1 | 1.8 | x = -1 ⏎ x = 1 |
| w2-fact-002 | pass | 1 | 2.3 | x = 1 |
| w2-fact-003 | pass | 1 | 1.1 | x = -1 ⏎ x = 1 |
| w2-fact-004 | pass | 1 | 15.5 | x = -1 + i ⏎ x = -1 - i ⏎ x = 1 + i ⏎ x = 1 - i |
| w2-fact-005 | pass | 1 | 1.0 | x = 1 ⏎ x = 1000000 |
| w2-fact-006 | pass | 1 | 2.2 | x = -2 ⏎ x = -1/2 ⏎ x = 1/3 ⏎ x = 3 |
| w2-fact-007 | pass | 1 | 48.8 | x = (-1 + i√3)/2 ⏎ x = (-1 - i√3)/2 ⏎ x = (1 + i√3)/2 ⏎ x = (1 - i√3)/2 |
| w2-fact-008 | pass | 1 | 6.0 | x = -√3 ⏎ x = -√2 ⏎ x = √2 ⏎ x = √3 |
| w2-fact-009 | pass | 1 | 2.3 | x = -2 ⏎ x = -1 ⏎ x = 1 ⏎ x = 2 |
| w2-fact-010 | weaker form | 3 | 3.9 | x ≈ -0.754878 ⏎   the real root of x^3 - x^2 + 1 = 0 |
| w2-gcd-001 | pass | 2 | 1.7 | No solution |
| w2-big-001 | pass | 1 | 0.7 | x = -111111111 ⏎ x = 111111111 |
| w2-zero-001 | pass | 1 | 6.2 | x = 0 |
| w2-zero-002 | pass | 1 | 2.5 | x = 1 |
| w2-numfield-001 | pass | 1 | 2.8 | x = √2 |
| w2-numfield-002 | pass | 1 | 12.8 | x = √2 ⏎ x = √3 |
| w2-numfield-003 | pass | 1 | 5.5 | x = -2√3 ⏎ x = √3 |
| w2-sys-001 | weaker form | 3 | 10.2 | (x, y) ≈ (-1.931852, -0.517638) ⏎   x: the smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the 2nd smallest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (-0.517638, -1.931852) ⏎   x: the 2nd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the smallest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (0.517638, 1.931852) ⏎   x: the 3rd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the largest real root of y^4 - 4y^2 + 1 = 0 ⏎ (x, y) ≈ (1.931852, 0.517638) ⏎   x: the largest real root of x^4 - 4x^2 + 1 = 0 ⏎   y: the 3rd smallest real root of y^4 - 4y^2 + 1 = 0 |
| w2-sys-002 | pass | 1 | 5.0 | (x, y, z) = (-1, 0, 1) ⏎ (x, y, z) = (-1, 1, 0) ⏎ (x, y, z) = (0, -1, 1) ⏎ (x, y, z) = (0, 1, -1) ⏎ (x, y, z) = (1, -1, 0) ⏎ (x, y, z) = (1, 0, -1) |
| w2-sys-003 | pass | 1 | 2.2 | (x, y) = (0, 0) ⏎ (x, y) = (1, 1) |
| w2-sys-004 | pass | 1 | 4.6 | (x, y, z) = (1, 1, 1) |
| w2-sys-005 | pass | 1 | 1.8 | (x, y) = (1, 2) ⏎ (x, y) = (2, 1) |
| w2-sys-006 | pass | 1 | 2.5 | (x, y) = (-2, -1) ⏎ (x, y) = (-2, 1) ⏎ (x, y) = (2, -1) ⏎ (x, y) = (2, 1) |
| w2-sys-007 | pass | 2 | 1.3 | No solution |
| w2-sys-008 | pass | 1 | 1.6 | (x, y, z) = (1, 2, 3) |
| w2-sys-009 | pass | 1 | 4.8 | (x, y) = (-1, 0) ⏎ (x, y) = ((1 - √5)/2, (1 - √5)/2) ⏎ (x, y) = (0, -1) ⏎ (x, y) = ((1 + √5)/2, (1 + √5)/2) |
| w2-homog-001 | pass | 1 | 2.1 | (x, y) = (3/2, 3/2) ⏎ (x, y) = (2, 1) |
| w2-cad-001 | pass | 1 | 21.0 | -1 < x ≤ -√2/2 and -√(1 - x^2) < y < √(1 - x^2) ⏎ or -√2/2 < x < √2/2 and x < y < √(1 - x^2) |
| w2-cad-002 | pass | 1 | 12.3 | 0 ≤ x ≤ 1 and 1 - x ≤ y ≤ √(1 - x^2) |
| w3-qe-002 | pass | 1 | 3.1 | a ∈ (-∞, -2] ∪ [2, ∞) |
| w3-qe-003 | pass | 1 | 2.5 | a ∈ (1/4, ∞) |
| w3-qe-004 | pass | 1 | 1.7 | a ∈ (-∞, 0] |
| w3-qe-005 | pass | 1 | 2.0 | a ∈ (0, ∞) |
| w3-qe-006 | pass | 1 | 4.0 | a ∈ (-∞, 2] |
| w3-qe-007 | pass | 1 | 12.0 | y ∈ [-1, √2/2) |
| w3-qe-008 | pass | 1 | 6.6 | b ≥ 0 |
| w3-qe-009 | pass | 2 | 2.6 | No solution |
| w3-qe-010 | pass | 1 | 3.7 | All real numbers |
| w3-qe-011 | pass | 1 | 3.7 | a ∈ (-1, 2) |
| w3-qe-012 | pass | 1 | 2.4 | a ∈ (-∞, 1/4] |
| w3-qe-013 | gap | 5 | 0.2 | Not solved yet: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters |
| w3-par-001 | pass | 1 | 15.3 | (x, y) = ((a + b)/2, (a - b)/2) |
| w3-par-002 | pass | 1 | 19.8 | If a = 1: ⏎   x = 1 - y, y ∈ ℝ ⏎ If a = -1: ⏎   No solution ⏎ If a^2 ≠ 1: ⏎   (x, y) = (1/(a + 1), 1/(a + 1)) |
| w3-par-003 | gap | 5 | 0.7 | Not solved yet: a nonlinear system with parameters (follow-up ledger) |
| w3-par-004 | review | 1 | 18.5 | If b = a^2/4: ⏎   x = -a/2 ⏎ If b < a^2/4: ⏎   x = (-a + √(a^2 - 4b))/2 ⏎   x = (-a - √(a^2 - 4b))/2 ⏎ If b > a^2/4: ⏎   No solution |
| w3-par-005 | pass | 1 | 3.0 | If a ≥ 0: ⏎   x = a^2 ⏎ Otherwise: ⏎   No solution |
| w3-par-006 | review | 1 | 3.9 | If a = 0: ⏎   x = 0 ⏎ If a > 0: ⏎   x = a ⏎   x = -a ⏎ If a < 0: ⏎   No solution |
| w3-par-007 | pass | 1 | 3.8 | If a > 0: ⏎   x ∈ (-√a, √a) ⏎ Otherwise: ⏎   No solution |
| w3-par-008 | pass | 1 | 3.6 | If a = 0: ⏎   No solution ⏎ If a > 0: ⏎   x ∈ (1/a, ∞) ⏎ If a < 0: ⏎   x ∈ (-∞, 1/a) |
| w3-par-009 | pass | 1 | 3.4 | x = ∛a |
| w3-par-010 | pass | 1 | 1.9 | If a > 0: ⏎   x = ln(a) ⏎ Otherwise: ⏎   No solution |
| w3-par-011 | pass | 1 | 1.2 | x = e^a |
| w3-par-012 | pass | 1 | 17.3 | If a = -1: ⏎   x = -π/2 + 2πk, k ∈ ℤ ⏎ If a = 1: ⏎   x = π/2 + 2πk, k ∈ ℤ ⏎ If a^2 < 1: ⏎   x = arcsin(a) + 2πk, k ∈ ℤ ⏎   x = π - arcsin(a) + 2πk, k ∈ ℤ ⏎ If a^2 > 1: ⏎   No solution |
| w3-par-013 | gap | 5 | 0.5 | Not solved yet: a nonlinear system with parameters (follow-up ledger) |
| w3-par-014 | gap | 5 | 0.3 | Not solved yet: transcendental constants or functions of the parameters together with parameters (follow-up ledger) |
| w3-ineq-001 | pass | 1 | 2.6 | 0 < x < 1 and 0 < y < 1 - x |
| w3-ineq-002 | pass | 1 | 3.5 | -1 ≤ x ≤ 1 and x^2 ≤ y ≤ 1 |
| w4-cplx-002 | weaker form | 3 | 9.3 | z ≈ -0.707107 - 0.707107i ⏎   a root of z^4 + 1 = 0 ⏎ z ≈ 0.707107 + 0.707107i ⏎   a root of z^4 + 1 = 0 |
| w4-cplx-003 | pass | 1 | 28.5 | z = -2 ⏎ z = 1 + i√3 ⏎ z = 1 - i√3 |
| w4-cplx-004 | weaker form | 3 | 15.6 | z ≈ -1.414214 + 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ -1.414214 - 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ 1.414214 + 1.414214i ⏎   a root of z^4 + 16 = 0 ⏎ z ≈ 1.414214 - 1.414214i ⏎   a root of z^4 + 16 = 0 |
| w4-quad-001 | pass | 1 | 12.0 | z = -1 ⏎ z = -i |
| w4-exp-001 | pass | 1 | 2.4 | z = 2πki, k ∈ ℤ |
| w4-exp-002 | pass | 1 | 3.1 | z = πi + 2πki, k ∈ ℤ |
| w4-log-001 | weaker form | 3 | 9.0 | z ≈ 1.000000i ⏎   a root of z^2 + 1 = 0 |
| w4-sin-001 | pass | 1 | 104.2 | z = π/2 + 2πk - ln(2 + √3)i, k ∈ ℤ ⏎ z = π/2 + 2πk - ln(2 - √3)i, k ∈ ℤ |
| w4-cos-001 | pass | 1 | 9.0 | z = π/2 + πk, k ∈ ℤ |
| w4-arcsin-001 | gap | 5 | 0.2 | Not solved yet: asin of the variable over ℂ |
| w4-poly-001 | pass | 3 | 23.1 | z ≈ 1.167304 ⏎   the real root of z^5 - z - 1 = 0 ⏎ z ≈ -0.764884 + 0.352472i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ -0.764884 - 0.352472i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ 0.181232 + 1.083954i ⏎   a root of z^5 - z - 1 = 0 ⏎ z ≈ 0.181232 - 1.083954i ⏎   a root of z^5 - z - 1 = 0 |
| w4-grpA-L473 | gap | 5 | 395.5 | Stopped: the work limit was reached. |
| w4-cert-001 | pass | 4 | 26.6 | x ≈ 0.739085 ⏎   the root of x - cos(x) = 0 between 1/2 and 3/4 |
| w4-cert-002 | pass | 4 | 120.5 | x ≈ -1.895494 ⏎   the root of x/2 - sin(x) = 0 between -31/16 and -15/8 ⏎ x = 0 ⏎ x ≈ 1.895494 ⏎   the root of x/2 - sin(x) = 0 between 15/8 and 31/16 |
| w4-cert-003 | pass | 4 | 184.6 | x ≈ -1.315974 ⏎   the root of x^2 + e^x - 2 = 0 between -3/2 and -5/4 ⏎ x ≈ 0.537274 ⏎   the root of x^2 + e^x - 2 = 0 between 1/2 and 3/4 |
| w5-floor-002 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w5-floor-003 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lceil” is not part of the input language. |
| w5-floor-004 | gap | 5 | 0.0 | Refused by the page: unknown-command: “lfloor” is not part of the input language. |
| w5-quintic-001 | pass | 1 | 34.8 | x = 2^(1/5) |
| w5-denest-002 | pass | 1 | 7.0 | x = -1 - √2 ⏎ x = 1 + √2 |
| w5-denest-003 | weaker form | 3 | 5.6 | x ≈ -1.931852 ⏎   the smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ -0.517638 ⏎   the 2nd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ 0.517638 ⏎   the 3rd smallest real root of x^4 - 4x^2 + 1 = 0 ⏎ x ≈ 1.931852 ⏎   the largest real root of x^4 - 4x^2 + 1 = 0 |
| w5-radical-001 | pass | 1 | 5.3 | x = -2 - √3 ⏎ x = -2 + √3 ⏎ x = 4 |
| w5-radical-002 | pass | 1 | 9.9 | x = -∛2 ⏎ x = 1 |
| w5-radical-003 | weaker form | 3 | 11.2 | x = ∛2 ⏎ x ≈ -0.629961 + 1.091124i ⏎   a root of x^3 - 2 = 0 ⏎ x ≈ -0.629961 - 1.091124i ⏎   a root of x^3 - 2 = 0 |
| w5-cyclic-001 | weaker form | 3 | 9.9 | x ≈ -1.918986 ⏎   the smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ -1.309721 ⏎   the 2nd smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ -0.284630 ⏎   the 3rd smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ 0.830830 ⏎   the 4th smallest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 ⏎ x ≈ 1.682507 ⏎   the largest real root of x^5 + x^4 - 4x^3 - 3x^2 + 3x + 1 = 0 |
| w5-cubic-002 | weaker form | 3 | 3.4 | x ≈ -1.532089 ⏎   the smallest real root of x^3 - 3x - 1 = 0 ⏎ x ≈ -0.347296 ⏎   the 2nd smallest real root of x^3 - 3x - 1 = 0 ⏎ x ≈ 1.879385 ⏎   the largest real root of x^3 - 3x - 1 = 0 |
| w5-galois-001 | weaker form | 3 | 20.1 | x ≈ -0.809017 + 0.587785i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ -0.809017 - 0.587785i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ 0.309017 + 0.951057i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 ⏎ x ≈ 0.309017 - 0.951057i ⏎   a root of x^4 + x^3 + x^2 + x + 1 = 0 |
| w5-trig-001 | pass | 1 | 15.4 | x = 2πk, k ∈ ℤ ⏎ x = π/2 + 2πk, k ∈ ℤ |
| w5-trig-002 | pass | 1 | 41.6 | x = πk, k ∈ ℤ ⏎ x = π/4 + πk/2, k ∈ ℤ |
| w5-trig-003 | pass | 1 | 11.5 | x = π/2 + 2πk, k ∈ ℤ |
| w5-trig-004 | pass | 1 | 21.7 | x = π/2 - arctan(4/3) + 2πk, k ∈ ℤ |
| w5-implicit-001 | pass | 3 | 5.3 | x ∈ (r₁, ∞) ⏎   r₁ ≈ 1.167304: the real root of r₁^5 - r₁ - 1 = 0 |
| w5-implicit-002 | weaker form | 3 | 4.4 | x ∈ (-∞, r₁) ⏎   r₁ ≈ 2.094551: the real root of r₁^3 - 2r₁ - 5 = 0 |
| w5-check-001 | gap | 5 | 0.2 | Not supported: no target variable |
| w5-check-002 | gap | 5 | 0.4 | Not supported: no target variable |
| w5-simplify-001 | pass | 1 | 0.5 | x = 0 |
| w5-simplify-002 | pass | 1 | 3.3 | x = 2 |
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
| adv-extraneous-001 | pass | 1 | 1.6 | x = 4 |
| adv-extraneous-002 | pass | 2 | 1.8 | No solution |
| adv-domain-001 | gap | 5 | 0.9 | Not solved yet: an identity in the logarithm |
| adv-domain-002 | pass | 2 | 1.0 | No solution |
| adv-domain-003 | gap | 5 | 0.0 | (weekly lane: not run here) |
| adv-domain-004 | pass | 1 | 0.9 | x ∈ (-∞, 0) ∪ (0, ∞) |
| adv-domain-005 | pass | 1 | 0.7 | x ∈ (0, ∞) |
| adv-domain-006 | pass | 1 | 0.6 | All real numbers |
| adv-domain-007 | pass | 2 | 0.4 | No solution |
| adv-domain-008 | pass | 1 | 3.7 | x = 2 |
| adv-branch-001 | pass | 1 | 1.1 | x ∈ [0, ∞) |
| adv-branch-002 | pass | 1 | 1.0 | x ∈ (-∞, 0] |
| adv-branch-003 | pass | 1 | 0.4 | All real numbers |
| adv-branch-004 | pass | 1 | 0.8 | x ∈ [0, ∞) |
| adv-branch-005 | gap | 5 | 2.0 | Not solved yet: mixed transcendental kernels |
| adv-branch-006 | gap | 5 | 0.8 | Not solved yet: the variable outside trig kernels |
| adv-branch-007 | gap | 5 | 0.2 | Not supported: absolute values and radicals of the target are decided over the reals only |
| adv-ineq-001 | pass | 1 | 1.3 | x ∈ {1} ∪ [2, ∞) |
| adv-ineq-002 | pass | 1 | 1.2 | x ∈ (2, ∞) |
| adv-ineq-003 | pass | 1 | 1.1 | x ∈ (1, ∞) |
| adv-ineq-004 | pass | 1 | 0.6 | x ∈ (-∞, 0) ∪ (0, ∞) |
| adv-ineq-005 | pass | 1 | 1.5 | x = -1 ⏎ x = 0 ⏎ x = 1 |
| adv-param-001 | pass | 1 | 3.5 | If a = 1: ⏎   All real numbers ⏎ Otherwise: ⏎   x = a + 1 |
| adv-param-002 | pass | 1 | 0.2 | All real numbers |
| adv-param-003 | pass | 2 | 0.2 | No solution |
| adv-system-001 | pass | 1 | 1.3 | x = 1 - y, y ∈ ℝ |
| adv-system-002 | pass | 2 | 1.6 | No solution |
| adv-system-003 | weaker form | 1 | 2.2 | x = 0, y ∈ ℝ, y = 0 |
| adv-zero-001 | pass | 2 | 3.0 | No solution |
| adv-zero-002 | pass | 1 | 2.8 | All real numbers |
| adv-num-001 | pass | 1 | 7.0 | x = 100000000 - 3√1111111111111111 ⏎ x = 100000000 + 3√1111111111111111 |
| adv-num-002 | pass | 1 | 1.2 | x = 1 ⏎ x = 10000000001/10000000000 |
| adv-num-003 | pass | 1 | 18.6 | x = 1 ⏎ x = 2 ⏎ x = 3 ⏎ x = 4 ⏎ x = 5 ⏎ x = 6 ⏎ x = 7 ⏎ x = 8 ⏎ x = 9 ⏎ x = 10 ⏎ x = 11 ⏎ x = 12 ⏎ x = 13 ⏎ x = 14 ⏎ x = 15 ⏎ x = 16 ⏎ x = 17 ⏎ x = 18 ⏎ x = 19 ⏎ x = 20 |
| adv-num-004 | gap | 5 | 0.0 | (weekly lane: not run here) |
| adv-num-005 | pass | 1 | 5.6 | x = -1 ⏎ x = 1 |
| adv-trans-001 | pass | 1 | 2.7 | x = 2 |
| adv-trans-002 | pass | 1 | 4.8 | x = e^(-1) ⏎ x = e |
| adv-trans-003 | pass | 1 | 1.2 | x = 2 |
| adv-trans-004 | pass | 1 | 16.0 | x = 1/(πk - π), k ∈ ℤ, k ≤ 0 ⏎ x = 1/(π + πk), k ∈ ℤ, k ≥ 0 |
| adv-trans-005 | pass | 1 | 17.8 | x = 2πk, k ∈ ℤ ⏎ x = π/3 + 2πk/3, k ∈ ℤ |
| w2-fact-011 | pass | 1 | 89.4 | x = -1 ⏎ x = 1 |
| w2-fact-012 | fail | 6 | 3359.6 | Canonical result rejected: Canonical result exceeds the 10000 node limit. |
| w2-fact-013 | weaker form | 3 | 5026.0 | x ≈ -11.344708 ⏎   the smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -8.516281 ⏎   the 2nd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -7.880607 ⏎   the 3rd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -6.872572 ⏎   the 4th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -6.053206 ⏎   the 5th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -5.382332 ⏎   the smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -5.052180 ⏎   the 6th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -4.711459 ⏎   the 7th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -4.044145 ⏎   the 8th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -3.408471 ⏎   the 9th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -3.224779 ⏎   the 10th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -2.589104 ⏎   the 11th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -2.553905 ⏎   the 2nd smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -1.918231 ⏎   the 3rd smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -1.883032 ⏎   the 12th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -1.581070 ⏎   the 13th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -1.247357 ⏎   the 14th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -0.910196 ⏎   the 4th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ -0.580044 ⏎   the 15th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ -0.239323 ⏎   the 16th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.239323 ⏎   the 17th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.580044 ⏎   the 18th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 0.910196 ⏎   the 5th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 1.247357 ⏎   the 19th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.581070 ⏎   the 20th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.883032 ⏎   the 21st smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 1.918231 ⏎   the 6th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 2.553905 ⏎   the 7th smallest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 2.589104 ⏎   the 22nd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 3.224779 ⏎   the 23rd smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 3.408471 ⏎   the 24th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 4.044145 ⏎   the 25th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 4.711459 ⏎   the 26th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 5.052180 ⏎   the 27th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 5.382332 ⏎   the largest real root of x^8 - 40x^6 + 352x^4 - 960x^2 + 576 = 0 ⏎ x ≈ 6.053206 ⏎   the 28th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 6.872572 ⏎   the 29th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 7.880607 ⏎   the 30th smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 8.516281 ⏎   the 31st smallest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 ⏎ x ≈ 11.344708 ⏎   the largest real root of x^32 - 448x^30 + 84864x^28 - 9028096x^26 + 602397952x^24 - 26625650688x^22 + 801918722048x^20 - 16665641517056x^18 + 239210760462336x^16 - 2349014746136576x^14 + 15459151516270592x^12 - 65892492886671360x^10 + 172580952324702208x^8 - 255690851718529024x^6 + 183876928237731840x^4 - 44660812492570624x^2 + 2000989041197056 = 0 |
| w2-numfield-004 | pass | 1 | 14.5 | x = √2 ⏎ x = √3 |
| w2-numfield-005 | pass | 1 | 6.9 | x = 1 ⏎ x = √2 |
| w2-mvfact-001 | pass | 1 | 2.8 | x = a ⏎ x = -a |
| w2-mvfact-002 | pass | 1 | 3.8 | x = -b ⏎ x = -a |
| w2-mvfact-003 | pass | 1 | 6.3 | If a ≤ 0: ⏎   x = 0 ⏎ Otherwise: ⏎   x = 0 ⏎   x = √a ⏎   x = -√a |
| w2-mvfact-004 | pass | 1 | 28.3 | If a ≤ 1: ⏎   x = √(1 - a) ⏎   x = √(4 - a) ⏎   x = -√(1 - a) ⏎   x = -√(4 - a) ⏎ If 1 < a ≤ 4: ⏎   x = √(4 - a) ⏎   x = -√(4 - a) ⏎ If a > 4: ⏎   No solution |
| w2-mvfact-005 | pass | 1 | 4.2 | x = -b ⏎ x = -a |
| w2-cad-003 | pass | 1 | 3.3 | x > 0 and -x < y < x |
| w2-cadspeed-001 | gap | 5 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-002 | review | 3 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-003 | gap | 5 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-004 | gap | 5 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-005 | review | 3 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-006 | review | 3 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-007 | review | 3 | 0.0 | (weekly lane: not run here) |
| w2-cadspeed-008 | pass | 1 | 0.0 | (weekly lane: not run here) |
| letters-001 | pass | 1 | 15.1 | If PV = 0 and nR = 0: ⏎   All real numbers ⏎ If PV ≠ 0 and nR = 0: ⏎   No solution ⏎ If nR ≠ 0: ⏎   T = PV/(nR) |
| letters-002 | pass | 1 | 47.4 | If F = 0 and Gmn = 0: ⏎   All real numbers except 0 ⏎ If F = 0 and Gmn ≠ 0: ⏎   No solution ⏎ If F ≠ 0 and Gmn = 0: ⏎   No solution ⏎ If FGmn < 0: ⏎   No solution ⏎ If FGmn > 0: ⏎   r = -√(FGmn)/F ⏎   r = √(FGmn)/F |
| letters-003 | pass | 1 | 26.1 | If b^2 - r^2 = 0: ⏎   x = a ⏎ If r^2 - b^2 > 0: ⏎   x = a + √(r^2 - b^2) ⏎   x = a - √(r^2 - b^2) ⏎ If b^2 - r^2 > 0: ⏎   No solution |
| letters-004 | pass | 1 | 83.2 | If N = B and N₀ = 0 and k ≠ 0: ⏎   All real numbers ⏎ If N₀ = N - B and k = 0: ⏎   All real numbers ⏎ If N ≠ B and N₀ = 0 and k ≠ 0: ⏎   No solution ⏎ If N₀ ≠ N - B and k = 0: ⏎   No solution ⏎ If N₀ ≠ 0 and k ≠ 0 and N₀(B - N) ≥ 0: ⏎   No solution ⏎ If k ≠ 0 and N₀(N - B) > 0: ⏎   t = -ln((N - B)/N₀)/k |
| letters-005 | pass | 1 | 54.0 | If k ≠ 0 and m(a - g) = 0: ⏎   v = 0 ⏎ If k = 0 and m(a - g) = 0: ⏎   All real numbers ⏎ If k = 0 and m(a - g) ≠ 0: ⏎   No solution ⏎ If km(a - g) > 0: ⏎   No solution ⏎ If km(g - a) > 0: ⏎   v = -√(gkm - akm)/k ⏎   v = √(gkm - akm)/k |
| letters-006 | pass | 1 | 23.8 | If u = f and u ≠ 0: ⏎   No solution ⏎ If f = 0 and u ≠ 0: ⏎   No solution ⏎ If u = 0: ⏎   No solution ⏎ If f ≠ 0 and u ≠ f and u ≠ 0: ⏎   v = fu/(u - f) |
| letters-007 | pass | 1 | 44.3 | If E = ghm and m ≠ 0: ⏎   v = 0 ⏎ If E = 0 and m = 0: ⏎   All real numbers ⏎ If E ≠ 0 and m = 0: ⏎   No solution ⏎ If m(E - ghm) > 0: ⏎   v = √(2Em - 2ghm^2)/m ⏎   v = -√(2Em - 2ghm^2)/m ⏎ If m(ghm - E) > 0: ⏎   No solution |
| letters-008 | pass | 1 | 15.8 | If b = a and c = 0: ⏎   All real numbers ⏎ If b = a and c ≠ 0: ⏎   No solution ⏎ If b ≠ a: ⏎   x = c/(a - b) |
| letters-009 | pass | 1 | 41.4 | If b = a and c = 0: ⏎   All real numbers ⏎ If b = a and c ≠ 0: ⏎   No solution ⏎ If b ≠ a and c = 0: ⏎   x = 0 ⏎ If c(a - b) > 0: ⏎   x = √(ac - bc)/(a - b) ⏎   x = -√(ac - bc)/(a - b) ⏎ If c(b - a) > 0: ⏎   No solution |
| letters-010 | pass | 1 | 34.0 | If c = -(a - b)^2/4: ⏎   x = (a + b)/2 ⏎ If c < -(a - b)^2/4: ⏎   No solution ⏎ If c > -(a - b)^2/4: ⏎   x = (a + b + √(a^2 - 2ab + b^2 + 4c))/2 ⏎   x = (a + b - √(a^2 - 2ab + b^2 + 4c))/2 |
| letters-011 | pass | 1 | 80.3 | If a = 0 and c ≤ -b: ⏎   No solution ⏎ If a = 0 and c > -b: ⏎   All real numbers ⏎ If a < 0 and c = -b: ⏎   All real numbers except 0 ⏎ If a > 0 and c ≤ -b: ⏎   No solution ⏎ If a < 0 and c > -b: ⏎   All real numbers ⏎ If a > 0 and c > -b: ⏎   x ∈ (-√(ab + ac)/a, √(ab + ac)/a) ⏎ If a < 0 and c < -b: ⏎   x ∈ (-∞, √(ab + ac)/a) ∪ (-√(ab + ac)/a, ∞) |
| letters-012 | pass | 1 | 25.9 | If c = a and d ≤ b: ⏎   No solution ⏎ If c = a and d > b: ⏎   All real numbers ⏎ If c > a: ⏎   x ∈ ((d - b)/(a - c), ∞) ⏎ If c < a: ⏎   x ∈ (-∞, (d - b)/(a - c)) |
| letters-013 | pass | 1 | 20.0 | If a = 0 and d = -b - c: ⏎   All real numbers ⏎ If a = 0 and d ≠ -b - c: ⏎   No solution ⏎ If a ≠ 0: ⏎   x = (b + c + d)/a |
| letters-014 | pass | 1 | 230.9 | If I = g(b^2 + cv) and q = 0 and kT ≠ 0: ⏎   All real numbers ⏎ If I ≠ g(b^2 + cv) and q = 0 and kT ≠ 0: ⏎   No solution ⏎ If kT = 0: ⏎   No solution ⏎ If I = g(b^2 + cv) and J = 0 and q ≠ 0 and kT ≠ 0: ⏎   All real numbers ⏎ If I ≠ g(b^2 + cv) and J = 0 and q ≠ 0 and kT ≠ 0: ⏎   No solution ⏎ If J ≠ 0 and q ≠ 0 and kT ≠ 0 and J(b^2g + cgv - I - J) ≥ 0: ⏎   No solution ⏎ If q ≠ 0 and J(I - b^2g - cgv + J) > 0 and kT ≠ 0: ⏎   V = kTln((I - b^2g - cgv + J)/J)/q |
