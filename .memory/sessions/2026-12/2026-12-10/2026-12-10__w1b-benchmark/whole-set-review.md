# W1b whole-set review: 344 cases for approval at once

Date: 2026-12-10. Specification: `docs/architecture/equation/w1-spec.md` §4. Review page (private claude.ai artifact, version 2): https://claude.ai/artifact/MzPH3TBqJHhRpQZpa2Raj7. The 27-case format sample that came first is in `sample-review.md` in this folder; its format decisions hold, and its grades are superseded by this record.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## What is under review

- **The cases:** `benchmarks/equation/cases.jsonl`, 344 cases. Every expected answer and reference rung was derived by hand; numeric values come from exact rational bisection in a script of my own. No CAS was used as a referee.
  - 245 written for the roadmap's families and waves.
  - 40 adversarial cases (`adv-*`), in the classes catalogued by Wester (1999) and Stoutemyer (1991). They were written for this benchmark, not copied.
  - The 56 parked slow runs (`parked-*`) and the 3 group A cases (`grpA-*`, `w4-grpA-*`).
- **The grades:** `benchmarks/equation/grades.tsv`, pinned from a native run of every non-parked case, the two weekly-lane cases included. Product mode, the page's limits.
- **The proposals:** 62 cases carry a `proposed` note. These are alternatives or weaker forms that I added after seeing the engine's answer, each checked by hand against the derivation. They need your approval because they were not written blind.
- **The cross-check:** `benchmarks/equation/crosscheck.jsonl` (Giac, SymPy, Maxima, PARI/GP, QEPCAD B) and the verdicts in `crosscheck-verdicts.tsv`. A cross-check never grades.

## Grades

| Wave | pass | weaker form | gap | review | fail | parked |
| --- | --- | --- | --- | --- | --- | --- |
| Phase 1 | 153 | 6 | 7 | 1 | 1 | 0 |
| W2 | 27 | 4 | 0 | 0 | 0 | 0 |
| W3 | 23 | 0 | 4 | 2 | 0 | 29 |
| W4 | 8 | 6 | 6 | 0 | 0 | 25 |
| W5 | 11 | 8 | 6 | 0 | 0 | 2 |
| W6 | 0 | 0 | 15 | 0 | 0 | 0 |
| **All** | **222** | **24** | **38** | **3** | **1** | **56** |

Both WebAssembly builds (plain and SIMD) grade the 267 per-PR cases exactly as the native run does.

## The fail

- **adv-system-002:** x² + y² = −1 over ℝ, with targets x and y.
  - The answer is "No solution", since x² + y² ≥ 0 > −1.
  - The page shows "verification-failed: a finite answer for an infinite system".
  - The verifier caught an internal error. Nothing wrong was shown as an answer, but it is a bug to fix.

## The three cases on review

`p1-param-003` (x² = a), `w3-par-004` (x² + ax + b = 0) and `w3-par-006` (|x| = a). Each is correct, but its points are not in the alphabetical order decided on the sample. They stay on review until the order question is settled.

## Findings

- **Display:**
  - x² + y² = 0 is shown as "x = 0, y ∈ ℝ, y = 0" (`adv-system-003`). It is correct but reads as a degenerate family; a W3 display finding.
  - Complex roots are written with √(−1), √(−4) and (√(−16) − 2)/2. These are weaker forms, a W4 display finding.
  - The simplifier leaves (1 − a)/(1 − a²) for 1/(a + 1) and a redundant "a = 1 and a² = 1" (`w3-par-002`).
- **Gaps that belong to waves already done:**
  - log₂(x) + log₂(x − 2) = 3 is refused (`p1-log-001`, Phase 1).
  - |x − |x − a|| = a with a > 0 is refused (`nabs-003`).
- **Gaps waiting for their waves:**
  - `\lfloor` and `\lceil` are not in the input language (W5).
  - ODEs and recurrences are refused (W6).
  - The adversarial domain and branch traps are refused: ln(x²) = 2 ln x, arcsin(sin x) = x, sin(arcsin x) = x, and √(z²) = z over ℂ.
  - Group A stops on the work limit; L1008 has the exact answer x = 0.
- **The weekly lane:**
  - sin x / x = 1 (`adv-domain-003`) runs to the work limit in about 13 minutes natively.
  - x¹⁰⁰¹ − x = 0 (`adv-num-004`) stops after 39 s, although x¹⁰⁰¹ − x = x(x¹⁰⁰⁰ − 1).
  - Time never grades; both cases are gaps.
- **Recorded parked answers that look wrong.** Each was recorded from the old TypeScript engine and is never run until SLOWRUNS1.
  - L605 has a branch under the impossible condition 0 < (c + a)^(1/8) ≤ 0.
  - L57 has a = 0 branches that divide by 3ab².
- **Strengths:**
  - log_x 4 = 2, and the isolated point of (x − 1)²(x − 2) ≥ 0;
  - √(x²) = x;
  - hidden exact zeros, and the quadratic built to cancel;
  - the near-double root, and the expanded Wilkinson polynomial.

## Cross-check

| Verdict | Count |
| --- | --- |
| agree | 396 |
| partial | 29 |
| cannot | 75 |
| disagree | 6 |
| unread | 482 |

- **The six disagreements are all the tool's error:**
  - SymPy on nabs-002 and p1-log-004;
  - Maxima on p1-log-001, p1-log-004 and adv-domain-008;
  - Giac on adv-system-003.
- **How the verdicts were made.** Verdicts marked "auto:" come from a numeric comparison with the hand-derived answers. "Unread" outputs could not be compared that way, and they are shown on the page as they are.

## What to approve, all at once

1. The 344 cases: their expected answers, reference rungs and derivations.
2. The 62 proposals.
3. The three cases kept on review for point order.
4. The findings above, and recording the fail (`adv-system-002`) as a bug.
5. The weekly lane for the two slow adversarial cases.
6. The cross-check verdicts, the unread ones included.
