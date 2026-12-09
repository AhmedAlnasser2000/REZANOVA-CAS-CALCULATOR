# Equation's slow runs: what we will do, and literature to add (handoff for review)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Written 2026-12-09 for Gemini's outside review, after PORT3 (#89), and handed over by the user as it stands below. Its
plan was revised after the review and the literature reading; the approved version is
[slow-runs-evaluation.md](slow-runs-evaluation.md).


## Context
- Calcwiz (REZANOVA CAS): the Equation solver is being ported from TypeScript to Rust (W0C-1, in parts).
  - The frozen TypeScript engine is the referee, and Rust must match it byte for byte. PORT3 is merged and matches on all 699 runs.
  - 13 corpus runs took over 1 s in TypeScript. They were checked and timed once, then "parked": no lane runs them until a gate fixes them (owner's rule).
- Ground rules:
  - answers are exact and verified;
  - no heuristics without the owner's approval;
  - our own code, with no outside math libraries;
  - only typed work, memory and Stop limits (no caps);
  - time is measured, never a grade;
  - no math is shared between workspaces.
- Causes below come from reading the code and the recorded answers. Nothing has been profiled yet; that is the gate's first step.

## The 13 runs (TypeScript / native Rust / WebAssembly)
**A. Unanswered:** both engines spend the whole work budget, then answer "stopped".
- eˣ = x² + 2, written two ways (L473, L474): 0.8 s / 0.2 s / 0.4–0.5 s.
- |x²+1| = |eˣ| (L1008): 0.85 / 0.18 / 0.41 s. The true answer {0} is found but lost.
- sin 4x + sin 6x = 1 over ℂ (L430): 29.5 / 20.9 / 56.1 s. WebAssembly takes 2.7× native's time here, against 1.5–2.3× elsewhere: big-integer work dominates, and WebAssembly uses 32-bit digits.

**B. Answered, still slow in Rust:**
- |x⁷ − x| = 5 (L1472): 4.8 / 1.7 / 3.4 s.
- sin 4x + sin 6x = 1 over ℝ (L430): 1.8 / 1.1 / 1.8 s.

**C. Answered, no longer slow in Rust:** 7 runs, 0.6–1.2 s / 0.1–0.6 s / 0.2–0.9 s.
- (ln x)⁶ − 5(ln x)³ + 4 = 0 over ℂ;
- sin z + log z + 2^z = 0;
- sin z + cos z = 3 over ℂ (two spellings);
- ln(x−1) + 1/(x−2) = 3 (two spellings);
- √(x+1) + e^{−x} = 2.

## Causes
1. **Group A (eˣ vs x²): missing machinery.**
   - The zero finder must prove there is no root on the tail [m, ∞). Its only tools: the interval range of f excludes 0, the range of f′ excludes 0, or the limit at ∞ is known.
   - For eˣ − x² − 2, all three fail: both ranges are (−∞, ∞), and the limit is ∞ − ∞, which the limits module does not decide.
   - So the tail cut moves outward (m → 2m + 1 → …) until the budget ends.
2. **L430 over ℂ: a poor substitution, plus slow algebraic-number machinery.**
   - t = e^{2iz} gives t⁶ + t⁵ − 2i·t³ − t − 1 = 0, whose coefficients involve i. Its roots have degree 12 over ℚ.
   - Then come: the norm, factoring, certified complex roots (Aberth plus Smale's α-test), the families z = (Log t + 2πik)/(2i), and an exact complex check.
   - Likely costs: exact real and imaginary parts through resultants (candidates of degree up to 144 to factor), and zero tests that refine down to Liouville's bound.
   - With u = tan x instead, the equation becomes (u + 1)(u⁵ − 3u⁴ + 6u³ + 14u² − 11u + 1) = 0, over ℚ and with no i. That gives x = −π/4 + kπ exactly, and x = arctan β + kπ for the quintic's roots β.
   - The tan poles x = π/2 + kπ are checked separately; they are not solutions here.
3. **L1472: a method choice.**
   - Each branch x⁷ − x = ±5 has one real root α of degree 7.
   - The check x⁷ − x ≥ 0 at α goes through resultant arithmetic, which builds candidates of degree up to 49.
   - In ℚ(α), the same value reduces to exactly 5 by one division by α's minimal polynomial.
4. **L430 over ℝ and group C's real runs: a method choice.**
   - Roots are isolated by bisection, with plain interval arithmetic on exact rationals.
   - Each root is narrowed to 6 decimals by bisection (about 20 halvings, each costlier than the last).
   - The independent check then re-proves the whole line from scratch.

None of the 13 is a wrong answer. The closest to a logic flaw: group A's loops can only end when the budget runs out.

## What we will do (proposed)
The order of the plan: PORT4 → PARITY1 (TypeScript retired) → E (the native editor) → H (History) → W1 (measurement) → W2 (algebra and CAD speed) → W3 (real QE, one RootOf design) → W4 (complex numbers and certified numerics) → W5 (kernels, families, presentation, the full simplifier) → U1–U3 (units) → W6 → the deep-nesting close-out.

1. **No fix gate now.** Almost every fix is already planned for W2–W5, so a gate now would duplicate them or be redone.
2. **Through PORT4, PARITY1, E and H, the runs stay parked.**
   - PORT4's own slow runs follow the same rule: record once, then park.
   - PARITY1 cites the recorded match instead of running them again.
3. **W1:** the benchmark harness enters the parked runs from their recorded numbers, without running them. Group A is graded "gap".
4. **Each of W2–W5 names the parked runs it is expected to fix,** and may run exactly those as its evidence:
   - **W2:** the exact zero test instead of the Liouville bound; number-field factoring. Claims L430 over ℂ.
   - **W3:** one RootOf design, with same-field arithmetic in ℚ(α); witness certificates instead of re-proving. Claims L1472.
   - **W4:** ball arithmetic; composed sums; contour-proven complex roots; interval Newton, Krawczyk, Hansen–Sengupta and mean-value forms; quadratic refinement for decimals; Rolle/Descartes counting for exponential sums with automatic root bounds. Claims group A, the complex runs and group C.
   - **W5:** the exact trig reduction (u = tan x), which changes answers from numeric to exact; the full simplifier. Claims L430 over ℝ and ℂ.
5. **A dedicated gate after W5, before U1.**
   - It profiles whatever is still parked.
   - It labels each run's cause: poor optimisation, missing machinery or broken logic.
   - It fixes leftovers, returns fixed runs to the ordinary lanes, and gives anything left a named owner.
   - Nothing after it touches this machinery, so nothing is redone.

## Open decisions (recommendation first)
1. **Gate placement:** after W5 (recommended), or after W4? After W4 is earlier, but W5's simplifier and trig reduction would then change these runs again.
2. **Rolle counting for exponential sums:** name it explicitly in W4, with group A as acceptance cases (recommended), or leave it to the dedicated gate?
3. **Group C:** keep it parked until the gate (the current rule), or return it to the ordinary lanes after PARITY1, sorted by WebAssembly time instead of TypeScript's?
4. **Schanuel's conjecture:** stays ruled out unless the owner approves it.

## Literature to add (new to our plan)
- **Asymptotics and proofs at ±∞ (group A):**
  - D. Gruntz, *On Computing Limits in a Symbolic Manipulation System*, PhD thesis, ETH Zürich, 1996 (the MRV algorithm decides ∞ − ∞ for exp-log functions).
  - D. Richardson, B. Salvy, J. Shackell, J. van der Hoeven, "Asymptotic expansions of exp-log functions", ISSAC 1996.
  - J. Shackell, *Symbolic Asymptotics*, Springer, 2004.
  - G. Pólya, G. Szegő, *Problems and Theorems in Analysis II*, Part V (Descartes' rule of signs for exponential sums; the source for "Descartes/Rolle counting for exponential sums").
  - A. G. Khovanskii, *Fewnomials*, AMS, 1991 (root-count bounds for Pfaffian functions).
  - A. Strzeboński, "Real root isolation for exp-log functions", ISSAC 2008.
  - A. Strzeboński, "Real root isolation for exp-log-arctan functions", J. Symbolic Comput. 47, 2012. Complete, but its zero test assumes Schanuel's conjecture, so it is gated.
- **Complex roots (L430 over ℂ, the complex runs):**
  - D. A. Bini, L. Robol, "Solving secular and polynomial equations: a multiprecision algorithm", J. Comput. Appl. Math. 272, 2014 (MPSolve).
  - R. Becker, M. Sagraloff, V. Sharma, C. Yap, "A near-optimal subdivision algorithm for complex root isolation based on the Pellet test and Newton iteration", J. Symbolic Comput. 86, 2018 (follows the 2013 root-clustering paper already cited).
- **Certified real numerics (group C, L430 over ℝ):**
  - A. Neumaier, *Interval Methods for Systems of Equations*, Cambridge University Press, 1990 (mean-value forms, interval Newton).
  - M. Kerber, M. Sagraloff, "Efficient real root approximation", ISSAC 2011 (quadratic refinement for isolated roots; extends Abbott's method, already used for algebraic roots, to the decimals of numeric roots).
- **Trig equations (method, not a paper):** the u = tan x (Weierstrass) substitution turns a trig polynomial into a polynomial over ℚ, with the poles x = π/2 + kπ checked separately. Over ℂ it avoids the ℚ(i) coefficients that the e^{2iz} substitution brings in.

## Already in our plan (for reference)
- Strzeboński's exact zero test (W2) and his cylindrical decomposition for systems transcendental in the first variable (J. Symbolic Comput. 2011, W4).
- Trager norms with relative van Hoeij factoring and LLL recombination (W2).
- Bostan–Flajolet–Salvy–Schost composed sums (J. Symbolic Comput. 2006, W4).
- Ball arithmetic (W4).
- The Hansen–Sengupta contractor (W4).
- Contour-proven complex roots by the argument principle (W4).
- Abbott's quadratic interval refinement (built for algebraic roots).
- Taylor models (deferred).
- Schanuel's conjecture (gated: owner decision first).
- Cohen's number-field arithmetic and dynamic evaluation (D5).

## Questions for the reviewer
1. Is the gate's place (after W5, before U1) right, or would you move it?
2. For group A without Schanuel's conjecture: is Rolle/Descartes counting with automatic root bounds enough, or do we need MRV asymptotics too?
3. Is the tan substitution complete and safe for trig polynomials over ℝ and ℂ, and should it replace e^{2iz}?
4. Is there literature we missed for any of the four causes?
