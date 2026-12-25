# Evaluation of Gemini's second reply: closed forms and repeating answers

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live


Date: 2026-12-23. The reply is in `gemini-review-2.md`. Every wrong answer it lists was given to the real checker, its 13 problems were run on the real engine, and its branch-cut values were computed. The tests stay in `src/core/review_tests.rs`.

## 1. Summary

- **One real bug found, in my code.** For roots inside roots, the check removed the wrong variable when it eliminated the roots. So "1 + √(1 − x²) keeps its sign" was built from a wrong polynomial, and Gemini's first example crashed the checker. Fixed at the cause. The 4,000 changed answers held none that passed because of it, but one could have.
- **None of its wrong answers is accepted today.** The examples against regions, curtains, single points, families and exclusions are all refused. Several of them were aimed at steps that the handoff described too briefly: the code already did what the review asks for.
- **One growth problem confirmed and fixed:** the search over the signs of the conditions went on after a case was settled.
- **One of its two "most important" claims on ℂ is wrong:** cos(arctan u) = 1/√(1 + u²) does hold on the cuts under the usual definition of arctan.
- **Its best idea is a certificate for "none is missing"** that does not run the same method again. That is new work, and the owner decides when.

## 2. Regions and systems (its question 1)

| Claim | Verdict | Evidence |
|---|---|---|
| y = √(1 + √(1 − x²))·√(1 − √(1 − x²)) passes for y² = x², y ≥ 0 | **Did not pass, but crashed the checker. Fixed** | Now refused at x = −2. The code collects inner radicands and divisors, as the review demands; the handoff did not say so |
| (x − 2)/(x − 2) passes for y = 1 | **Wrong** | Refused at x = 2 |
| The single point (0, 0) passes for x² + y² < 1 | **Wrong** | Refused at x = 0, y = −1/2. When a coordinate is not a boundary, the full second pass runs, as the review requires |
| (−1, 1) passes beside x > 0, (x + 1)(y − 1) = 0 | **Wrong** | Refused at that point |
| z = 0 or x = 0 passes for xz = 0, z² − 2wz + 1 > 0 (a curtain) | **Wrong** | Refused at w = −2, x = 0. When the equation vanishes over a cell, the whole decomposition runs again without the reduction. The rule itself is right: Davenport, Nair, Sankaran and Uncu 2023, read for W2 (w2-spec §7) |
| Lazard's evaluation is needed where a polynomial of the problem vanishes over a cell | **Right, and already there** | `cad/fiber.rs`, since the first version |

## 3. Lists of cases (§2.2)

| Claim | Verdict | Evidence |
|---|---|---|
| Visiting every combination of signs grows like 3ᵏ | **Right for some lists. Fixed** | The search cut off impossible combinations, but went on after a case was settled. Now it stops there: 20 conditions take 29,000 units. Before, a limit made such an answer "Tested", never wrong |
| Swapped ends pass when a < 0 | **Wrong** | All six cases of ax² + bx + c < 0 with swapped ends are refused |
| a = 0 makes the identity empty | **Wrong** | a ≠ 0 must follow from the case, or the case is split |

## 4. The zero test (its questions 2 and 3)

| Claim | Verdict | Evidence |
|---|---|---|
| cos(arctan u) and sin(arctan u) fail on the cuts "under every convention" | **Wrong** | With arctan z = (i/2)(ln(1 − iz) − ln(1 + iz)), arctan(±2i) = ±π/2 ± 0.549306i, and both rules hold to 16 digits. They fail only for the other value, which differs by π |
| cos(arcsin u) = √(1 − u²) depends on the convention at u = 2 | **Right** | It holds for −i·ln(iz + √(1 − z²)), and fails for the value that C and Python give |
| e^(r·ln u) = uʳ only for the principal power | **Right, and so here** | The engine has only the principal power |
| tan(a + b) fails at poles | **Right, not used** | The rule here turns by whole quarters and by sine and cosine |
| A rule must not divide by a hidden zero | **Right. Guarded** | e^W(u) = u/W(u) now needs an enclosure that shows u ≠ 0 |
| Write sine and cosine as exponentials | **Useful later** | It is the engine's own way over ℂ. Over ℝ the present rules prove 33 of the 39 closed forms; the others have numeric roots or √10 |
| Unwinding numbers, ln(ab), arccos(−u) and others | **Mostly there** | ln(ab) with a, b > 0 and the odd functions are used. The new inverse-function rules are used over ℝ only, where no branch matters |

## 5. Families (its questions 4, 5, 6 and 8)

| Claim | Verdict | Evidence |
|---|---|---|
| A missing family or a doubled step passes, because nothing proves completeness | **Wrong for the code, fair for the handoff** | The exact method runs again for every family, over ℝ and ℂ, and must give the same set. The handoff said so only for ℝ |
| A hole inside an interval passes: sin x > 0, sin x ≠ 1 | **Wrong** | Refused by the same second run |
| x = ln(±arccos(π/6) + 2πk) is wrong over ℝ for k < 0 | **Right about the handoff's text** | The engine's own answer has k ≥ 0 and k ≥ 1 |
| 1 − 2πik ≠ 0 needs a method | **Right** | (eˣ − 1)/(1 − x) = 0 stays "Tested" today. Its first step (a real part that is a constant, not zero) is cheap |
| A chain of equivalences can certify that none is missing | **Right, and the best idea here** | Each step is a theorem such as "sin u = c exactly when …". It would also prove sin(cos eˣ) = 1/2. Not built |
| Its tables for e^(ax) = b and sin(Az + B) = c | **Right** | Checked by hand; they match the engine's cases over ℝ. tan never takes the values ±i |

## 6. Polynomials with letters over ℂ (its question 7)

| Claim | Verdict | Evidence |
|---|---|---|
| D can vanish: (x − 1)/a = 0 at a = 0 | **Right, handled** | A divisor that is zero in a case leaves no solution; the engine's two cases are proven |
| An excluded root can meet a kept one: (x² − 1)/(x − 1) = a at a = 2 | **Right, handled** | The case a = 2 is its own; both cases are proven |
| Leading coefficients must not vanish in the case | **Right, handled** | They are reduced under the case's conditions first |
| Use Nullstellensatz instead of real decomposition over ℂ | **Already so** | The prover uses Gröbner bases with checked cofactors over ℂ |

## 7. Its test problems

Solved, and equal to its exact answers: 1, 2, 3, 6, 8, 9, 10, 11. Not solved by the engine today, which says so: 4, 5, 7, 12, and both parts of 13 (W3 and later). No answer of the engine disagrees with the review.
