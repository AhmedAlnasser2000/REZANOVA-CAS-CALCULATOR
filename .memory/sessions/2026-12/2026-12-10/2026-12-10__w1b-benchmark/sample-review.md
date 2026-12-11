# W1b sample review: 27 cases to settle the format

Date: 2026-12-10. Specification: `docs/architecture/equation/w1-spec.md` §4. Review page (private claude.ai artifact): https://claude.ai/artifact/MzPH3TBqJHhRpQZpa2Raj7

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## What this is

The user asked to see about 20 finished cases first, only to settle the format and notation; approval stays with the whole set at once. Every expected answer was derived by hand (numeric values by exact rational bisection in a script of my own, no CAS). For 12 of the 27 problems the engine's answer was seen once during the format probe, before these cases were written; their derivations are independent, and their notation follows the page's.

## Grades (native, product mode, the page's limits)

pass 16, gap 7, review 3, parked 1. Nothing failed. The slowest run took about 0.2 s (group A, stopping on the work limit).

| Case | Wave, family | Ref. rung | Expected (by hand) | The page shows | Grade | Cross-check (G, S, M, P, Q) |
| --- | --- | --- | --- | --- | --- | --- |
| p1-poly-001 | phase1, polynomial | 1 | x = 2 ⏎ x = 3 | x = 2 ⏎ x = 3 | pass (rung 1) | a a a a · |
| p1-poly-002 | phase1, polynomial | 1 | x = -√2 ⏎ x = √2 | x = -√2 ⏎ x = √2 | pass (rung 1) | a a a a · |
| p1-poly-003 | phase1, polynomial | 1 | x = ∛2 | x = ∛2 | pass (rung 1) | a a p a · |
| p1-poly-004 | phase1, polynomial | 3 | x ≈ 1.167304 ⏎   the real root of x^5 - x - 1 = 0 | x ≈ 1.167304 ⏎   the real root of x^5 - x - 1 = 0 | pass (rung 3) | a a p a · |
| p1-rat-001 | phase1, rational | 2 | No solution | No solution | pass (rung 2) | a a a · · |
| p1-rad-001 | phase1, radical | 1 | x = 6 | x = 6 | pass (rung 1) | a a a · · |
| p1-exp-001 | phase1, exponential | 1 | x = 0 ⏎ x = 1 | x = 0 ⏎ x = 1 | pass (rung 1) | a a c · · |
| p1-log-001 | phase1, logarithm | 1 | x = 4 | Not solved yet: non-rational multiple of a logarithm | gap (rung 5) | a c D · · |
| p1-trig-001 | phase1, trigonometric | 1 | x = π/6 + 2πk, k ∈ ℤ ⏎ x = 5π/6 + 2πk, k ∈ ℤ | x = π/6 + 2πk, k ∈ ℤ ⏎ x = 5π/6 + 2πk, k ∈ ℤ | pass (rung 1) | p a a · · |
| p1-abs-001 | phase1, absolute-value | 1 | x ∈ [-1, 4] | x ∈ [-1, 4] | pass (rung 1) | a a · · · |
| p1-ineq-001 | phase1, polynomial-inequality | 1 | x ∈ (-∞, -1) ∪ (4, ∞) | x ∈ (-∞, -1) ∪ (4, ∞) | pass (rung 1) | a a · · a |
| p1-sys-001 | phase1, system | 1 | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) | (x, y) = (-√2/2, -√2/2) ⏎ (x, y) = (√2/2, √2/2) | pass (rung 1) | a a a · · |
| p1-param-001 | phase1, parametric | 1 | If a = 0: ⏎   x = -1 ⏎ If a ≠ 0 and a ≤ 1/4: ⏎   x = (-1 - √(1 - 4a))/(2a) ⏎   x = (√(1 - 4a) - 1)/(2a) ⏎ If a > 1/4: ⏎   No solution | If a = 0: ⏎   x = -1 ⏎ If a ≠ 0 and a ≤ 1/4: ⏎   x = (-1 - √(1 - 4a))/(2a) ⏎   x = (√(1 - 4a) - 1)/(2a) ⏎ If a > 1/4: ⏎   No solution | pass (rung 1) | p p p · · |
| p1-lambert-001 | phase1, lambert | 1 | x = -2 - W₀(-e^(-2)) ⏎ x = -2 - W₋₁(-e^(-2)) | x = -2 - W₀(-e^(-2)) ⏎ x = -2 - W₋₁(-e^(-2)) | pass (rung 1) | a c c · · |
| nabs-001 | phase1, nested-absolute-value | 1 | x ∈ {0} ∪ [1, ∞) | x ∈ {0} ∪ [1, ∞) | pass (rung 1) | a a a · · |
| nabs-002 | phase1, nested-absolute-value | 1 | x ∈ (0, 1) | x ∈ (0, 1) | pass (rung 1) | c D · · · |
| nabs-003 | phase1, nested-absolute-value | 1 | x ∈ {0} ∪ [a, ∞) | Assuming a > 0 ⏎ Not solved yet: mixed or nested kernels of the target with parameters (follow-up ledger) | gap (rung 5) | a a · · · |
| w2-denest-001 | W2, radical-denesting | 1 | x = -√2 - √3 ⏎ x = √2 - √3 ⏎ x = √3 - √2 ⏎ x = √2 + √3 | x ≈ -3.146264 ⏎   the smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ -0.317837 ⏎   the 2nd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 0.317837 ⏎   the 3rd smallest real root of x^4 - 10x^2 + 1 = 0 ⏎ x ≈ 3.146264 ⏎   the largest real root of x^4 - 10x^2 + 1 = 0 | review (rung 3) | a p a a · |
| w5-cubic-001 | W5, galois-cyclic | 1 | x = 2cos(8π/9) ⏎ x = 2cos(4π/9) ⏎ x = 2cos(2π/9) | x ≈ -1.879385 ⏎   the smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 0.347296 ⏎   the 2nd smallest real root of x^3 - 3x + 1 = 0 ⏎ x ≈ 1.532089 ⏎   the largest real root of x^3 - 3x + 1 = 0 | review (rung 3) | p p p a · |
| w3-qe-001 | W3, quantifier-elimination | 1 | a ∈ (-2, 2) | a ∈ (-2, 2) | pass (rung 1) | · · · · a |
| w4-cplx-001 | W4, complex-polynomial | 1 | x = -i ⏎ x = i | x = √(-1) ⏎ x = -√(-1) | review (rung 1) | a a a a · |
| w4-lambert-001 | W4, complex-lambert | 1 | (written) z = 20 − W_k(e²⁰), k ∈ ℤ; one real solution, k = 0: z ≈ 2.842439 | Not solved yet: the variable outside exponential or logarithmic kernels over ℂ (Lambert class) | gap (rung 5) | p c p · · |
| w5-floor-001 | W5, floor | 1 | x ∈ [2, 3) | Refused by the page: unknown-command: “lfloor” is not part of the input language. | gap (rung 5) | c c · · · |
| w6-ode-001 | W6, ode | 1 | (written) y(x) = C·eˣ, C ∈ ℝ | Refused by the page: A derivative cannot be solved yet. | gap (rung 5) | a a a · · |
| grpA-L1008 | phase1, exponential | 1 | x = 0 | Stopped: the work limit was reached. | gap (rung 5) | p c c · · |
| grpA-L474 | phase1, exponential | 4 | x ≈ 1.319074 | Stopped: the work limit was reached. | gap (rung 5) | a c c · · |
| parked-L62-real | phase1, parametric | 1 | z = a ⏎ z = b ⏎ z = c ⏎ z = d ⏎ z = f ⏎ z = g ⏎ z = h ⏎ z = j ⏎ z = k ⏎ z = l ⏎ z = m ⏎ z = n ⏎ z = p | — | parked (rung 0) | a a a · · |

Cross-check letters: a agree, p partial, c cannot, D disagree, · not asked (the translation does not offer that problem to that tool).

## Findings

- **A Phase 1 gap:** log₂(x) + log₂(x − 2) = 3 is refused ("non-rational multiple of a logarithm").
- **Floors are not in the input language yet** (`\lfloor` is an unknown command): the page refuses the row before the solver.
- **x² + 1 = 0 over ℂ is shown as √(−1) and −√(−1)**, not i and −i.
- **x⁴ − 10x² + 1 and x³ − 3x + 1** are answered as roots of the polynomial (rung 3); Giac and Maxima denest the first to ±√2 ± √3, and the second's real exact form is 2cos(2kπ/9) (casus irreducibilis).
- **Group A:** |x² + 1| = |eˣ| has the exact answer x = 0, yet the engine stops on the work limit.
- **The cross-check systems are not referees:** SymPy says |x − |x − 1|| < 1 has no solution (it is (0, 1)); Maxima adds x = −2 to the log₂ equation; Maxima's real root of x⁵ − x − 1 is wrong from the 8th digit.

## Questions for the user (format only)

1. The expected answer is the page's exact text. Is that the comparison wanted?
2. The rung is read from the document: radicals and closed forms 1, "No solution" 2, roots of a polynomial 3, certified numerics 4, refusals and stops 5.
3. The three cases on review: accepted form, weaker form or wrong?
4. Points of a parameter answer: alphabetical, or the engine's order (the recorded L62 answer lists h, c, a, n, …)?
