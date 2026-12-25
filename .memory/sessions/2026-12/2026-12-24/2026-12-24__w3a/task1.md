# W3a Task 1: systems with letters through the decomposition

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Group A of the W3 measurement (32 systems with letters, read as the page reads them), native, `vectors` profile. Before Task 1 every nonlinear one was refused ("a nonlinear system with parameters").

| Id | Rows | Status | ms | Answer (start) |
| --- | --- | --- | --- | --- |
| A01 | x^2+y^2=a ; y=x | independent | 21 | If a = 0: /   (x, y) = (0, 0) / If a > 0: /   (x, y) = (√a√2/2, √a√2/2 |
| A02 | x+y=s ; xy=p | independent | 373 | If p = 0 and s = 0: /   (x, y) = (0, 0) / If p > 0 and s = -2√p: /   ( |
| A03 | x^2+y^2=r^2 ; y=mx+c | tested | 2261 | If c = 0 and m = 0 and r = 0: /   (x, y) = (0, 0) / If c = 0 and m = 0 |
| A04 | x^2+y^2=r^2 ; y=mx | independent | 78 | If r = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (-√(m^2r^2 + r |
| A05 | y=x^2 ; y=ax+b | independent | 280 | If b = -a^2/4: /   (x, y) = (a/2, a^2/4) / If b < -a^2/4: /   No solut |
| A06 | x^2+y^2=a ; x^2-y^2=b | independent | 1124 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b ≠ 0: /   No s |
| A07 | y=ax ; y=x^2 | independent | 9 | If a = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (0, 0) /   (x, |
| A08 | x+y=1 ; x^2+y^2=a | independent | 87 | If a = 1/2: /   (x, y) = (1/2, 1/2) / If a > 1/2: /   (x, y) = (1/2 +  |
| A09 | x^2=a ; y^2=b | independent | 41 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b < 0: /   No s |
| A10 | \frac{x^2}{a^2}+\frac{y^2}{b^2}=1 ; y=mx+c | tested | 4804 | If a = 0: /   No solution / If a ≠ 0 and b < 0 and c < b and m = √(a^2 |
| A11 | (x-h)^2+(y-k)^2=r^2 ; y=0 | independent | 50 | Assuming y = 0 / If (k + r - y)(r - k + y) = 0: /   x = h / If (k + r  |
| A12 | x^2+y^2=1 ; (x-a)^2+y^2=1 | independent | 69 | If a = 0: /   x = -1 and y = 0 /   or -1 < x < 1 and: /     y = -√(1 - |
| A13 | v=u+gt ; s=ut+\frac{gt^2}{2} | tested | 1881 | If g = 0 and s = 0 and v = 0: /   u = 0 / If g ≠ 0 and s = 0 and v = 0 |
| A14 | v=u+gt ; s=ut+\frac{gt^2}{2} | independent | 785 | If g < 0 and s > 0 and u = √(-2gs): /   (t, v) = (-√(-2gs)/g, 0) / If  |
| A15 | mx+ny=p ; mx^2+ny^2=q | tested | 6041 | If m = 0 and n = 0 and p = 0 and q = 0: /   All (x, y) / If m ≠ 0 and  |
| A16 | x+y+z=a ; xy+yz+zx=b ; xyz=c | did not finish in 240 s | | symmetric unknowns: Task 2 |
| A17 | x^2+ay=0 ; y^2+ax=0 | independent | 39 | If a = 0: /   (x, y) = (0, 0) / Otherwise: /   (x, y) = (0, 0) /   (x, |
| A18 | ax+by=c ; x^2+y^2=1 | tested | 2836 | If a = 0 and b = 0 and c = 0: /   x = -1 and y = 0 /   or -1 < x < 1 a |
| A19 | \frac{xy}{x+y}=p ; x+y=s | independent | 1206 | If p = 0 and s = 0: /   No solution / If p = 0 and s ≠ 0: /   (x, y) = |
| A20 | x+y=a ; xy=b ; x>0 ; y>0 | independent | 79 | If a > 0 and b = a^2/4: /   (x, y) = (a/2, a/2) / If a > 0 and b ≤ 0:  |
| A21 | xy=a ; x^2+y^2=b | independent | 344 | If a = 0 and b = 0: /   (x, y) = (0, 0) / If a = 0 and b < 0: /   No s |
| A22 | y=\frac{a}{x} ; y=x+b | independent | 145 | If a = 0 and b = 0: /   No solution / If a = 0 and b ≠ 0: /   (x, y) = |
| A23 | ax^2+y=1 ; x+y=1 | independent | 25 | If a = 0: /   (x, y) = (0, 1) / Otherwise: /   (x, y) = (0, 1) /   (x, |
| A24 | x^2+y^2+z^2=1 ; z=ax ; y=x | independent | 229 | (x, y, z) = (-√(a^2 + 2)/(a^2 + 2), -√(a^2 + 2)/(a^2 + 2), -a√(a^2 + 2 |
| A25 | x^2-y=a ; y^2-x=a | independent | 360 | If a = -1/4: /   (x, y) = (1/2, 1/2) / If -1/4 < a ≤ 3/4: /   (x, y) = |
| A26 | x^3+y=a ; x+y=1 | independent | 1773 | If a = 1 - 2√3/9: /   (x, y) = (-2√3/3, (3 + 2√3)/3) /   (x, y) = (√3/ |
| A27 | ax+by=e ; cx+dy=f | refused | 0 | Not solved yet: transcendental constants or functions of the parameter |
| A28 | x+ay=1 ; y+az=1 ; z+ax=1 | independent | 100 | If a ≠ -1: /   (x, y, z) = (1/(a + 1), 1/(a + 1), 1/(a + 1)) / Otherwi |
| A29 | x+y=a ; x<y | independent | 6 | x < a/2 and y = a - x |
| A30 | \sqrt{x}+\sqrt{y}=a ; x-y=b | refused | 0 | Not solved yet: kernels of the targets with parameters in a system (fo |
| A31 | e^x+e^y=a ; x+y=b | refused | 0 | Not solved yet: kernels of the targets with parameters in a system (fo |
| A32 | x^2+y^2=a ; x>y | independent | 20 | If a > 0: /   -√a√2/2 < x ≤ √a√2/2 and y = -√(a - x^2) /   or √a√2/2 < |

- `independent` is the checker's proof; `tested` is a second decomposition that agrees, with part of the answer unproven.
- Still refused: A27 (the letter e is read as Euler's number), A30 and A31 (letters inside √ and exp: W3b).
- A10 (the ellipse and the line) finishes in 4.8 s. The slow joining of cases found in the planning measurement came with experiment 1's extra row; it is fixed anyway (`join_opposites` builds each key once).
- The display of numbered roots in points ("(x, y) ≈ (r₁, a/x)", binders numbered from r₉) is left to Task 3's values.

## Recorded answers after Task 1

- `responses_match_their_record`: all 5,695 byte for byte (5,693 exact, 2 by meaning as before). Routes: all as recorded.
- `response_outputs_are_the_same_everywhere`: the pinned total changes by work only, 90,866,907,188 → 90,866,899,910 units (−7,278) and allocation 1,275,316,529 → 1,275,312,125, from building each case's key once. Not re-pinned: it goes on the list for the owner.
- Benchmark: w3-par-003 and w3-par-013 move from `gap` to `review` (answered; equivalent forms to grade). On the list.
- The triangle problem's work is measured in Task 5, with the other profile runs.

## Task 2, first part: linear unknowns first

Group A again with linear unknowns before the decomposition: every answered system proven (`independent`) or `tested` (A03, A10, A15, A18), none failing its check, and shorter answers, for example x + y = s, xy = p: "If p = s²/4: (x, y) = (s/2, s/2); if p > s²/4: no solution; if p < s²/4: two points", and y = ax, y = x² without cases. Two rules came out of the run:
- nested cells (and points whose coordinates refer to other unknowns) are written in the order of the problem's unknowns, so the unknown removed must be the last one; among equal choices the later unknown is taken, and otherwise the problem is decided whole;
- only polynomial rows are used, since a row with a denominator carries a condition of its own.

## Task 2, second part: symmetric unknowns

- Group A: 24 proven, 4 tested, none failing (A27, A30, A31 refused as before). x + y = s, xy = p: "If p = s²/4: (x, y) = (s/2, s/2); if p > s²/4: no solution; if p < s²/4: ((s − √(s² − 4p))/2, (s + √(s² − 4p))/2) and the other order", as in the design's §3.
- The checker caught a wrong answer during the build: x + y = 1, x² + y² = a came out as "no solution". The case a ≥ 1/2 lists two root formulas that meet at a = 1/2, and the point taken in the case was a = 1/2, where each formula looked like a double root. Now n formulas for degree n are taken as the n roots in every order; with fewer, the multiplicities are read at a point, and formulas meeting there make the step refuse. Kept as a test.
- Vieta's system waits for Task 3: the cubic's cases are written with radicals, and no exact point of such a case can be found.
- Not built, by decision 10: symmetric blocks under ∃ (those problems are answered today, S2 in 0.4 s), and hidden linear equations from a Gröbner basis are left until a refused problem needs them; blocks smaller than all the unknowns are not detected.

## Task 3, first part: conditions on two or more letters as signs

- The regions are today's merged descriptions (each piece now remembers which cells of its stack it covers); regions with the same answer form a group. The letter levels' projection polynomials keep their sign on every cell, so a sign read at a cell's sample holds on the whole cell and nothing has to be added to the decomposition. For each group, cell by cell (full-dimensional cells first), a cover picks the sign conditions that exclude the most cells of the other groups, the weaker form (≥, ≠) among equals; each case also excludes the cells of its group that earlier cases hold on, so cases never overlap. A cell whose lifting stopped early has no sign above its level: the decomposition is then lifted in full (the design's rule 4). Signs that cannot tell two groups apart leave today's bounds in place.
- Two faults found on the way, both caught by the checker: cases built per cell instead of per merged region (11 cases where today's answer is one plain set), and overlapping cases of one group next to a cell whose lifting had stopped. Both fixed.
- Results: x³ + ax + b, x³ + bx + a and x⁵ + ax + b give the design's four cases each, proven; the letter names no longer decide (x³ + bx + a was refused). (x⁵ + a)/(x − m) is answered and proven. Group A: 24 proven, 4 tested, none failing.
- Not yet: values where roots meet are still numbered roots (x = r₁, r₂ instead of x = 3b/a, −3b/(2a)); the symmetric step therefore still refuses Vieta's double-root case, and Vieta stops at the work limit as before. The numbered-root bound of the design's §6 has not been needed by any problem measured so far.
- Ported unit test `parameters_as_outer_levels_give_verified_case_trees`: the cubic 6 → 4 cases, x² < a, x > b 4 → 5 cases (one old case needed b < −√a). On the owner's list.
- Recorded answers after this part: 12 entries change, 6 problems with their page copies (L66, L658, L686, L804, L885, L1255), all CAD-route problems with two or more letters; the other 5,681 replay exactly, the routes all as recorded. Not re-recorded: they go on the owner's list with Task 5.
