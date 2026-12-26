# W3 · Gemini's review, checked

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

The owner switched this session from Opus 5.6 back to Opus 5.5 before Gemini's reply arrived (2026-12-24). The measurement, the handoff and the sources list before this file were written by Opus 5.6 and stay as they are.

**Gemini did not see our code** (owner, 2026-12-24: "note that gemini didnt see the repo so careful"). Every statement it makes about our code is a guess from the handoff, and is checked below.

The review is kept word for word in `gemini-review.md`. Each claim below was checked in one of four ways:
- against our code;
- by running today's solver (natively, page limits, `main` at `1089c5bf`);
- with exact rational arithmetic;
- in the sources, where we could open them.

## 1. The five defects Gemini found in the plan

| Claim | Verdict | Evidence | What changes |
| --- | --- | --- | --- |
| **A5 with several constants is wrong.** A rational sample for π is used while e is placed, so (2π − 2e − 1)x > 0 gives x > 0 | **Right, for the plan as worded.** With π replaced by 7/2, the section of e sits at 3 > e. At π it sits at 2.64 < e | Today's solver answers x < 0 correctly: there are no letters, so today's route for constants decides the coefficient's sign directly | A5 locates the point of all constants at once. A box with rational ends around (π, e, …) is narrowed until no polynomial of the projection, at any level, can vanish on it. A rational point of the box then lies in the same cell. If a polynomial vanishes at the constants, the box never gets there and the run stops at the work limit |
| **A5 can divide by zero** for (ln 4 − 2 ln 2)x = a | **Right for the same wording**; the box above removes it | Today's solver answers correctly (a = 0: every x; otherwise none). The coefficient is recognised as 0 before anything else | A test for W3a, which must keep that answer |
| **A3 can use a polynomial whose sign is not constant on a cell** (a derivative, a factor of the border or discrimination polynomial) | **Right.** Brown adds such a polynomial to the projection set and closes it under projection (thesis §4.2.1); the plan did not say so | Gemini's example: 2a on the cell −1 < a < 1 | Every candidate outside the projection set is added to it, and the decomposition of the letters is refined. A cell whose lifting was cut short by early truth is divided further where a condition needs it |
| **Part B, the letter m = ln(1 + r):** dropping facts makes impossible cases, and a wrong answer under ∃ | **Right.** (1 + r)ᵗ = e with rt ≤ 1 has solutions only for −1 < r < 0 | Checked by hand. Today's solver refuses it | For W3b. Every case that mixes r and m must get a proof that it is not empty: a certified rational witness, or a certified proof of emptiness, else a refusal. Under ∃, such an abstraction may refute but never prove |
| **A4 joins cases one way only** and loses the line of solutions in ax + by = a, bx + ay = b | **Right for the wording.** The join must hold both ways | Today's solver answers correctly in four cases: the existing proof of every tidied answer compares both ways (EQUATION-TIDY2) | Joining keeps the comparison both ways. The problem becomes a test |
| **Part B with letters in the argument:** sin(ax), e^(ax) when a = 0 | **Right** | Today's route for one function already splits a = 0 (`parameters/kernels.rs`) | W3b keeps that split for every substitution |

## 2. Machinery Gemini proposes

| Proposal | Verdict | Evidence |
| --- | --- | --- |
| **Symmetric unknowns** become the elementary symmetric polynomials and one polynomial T^k − e₁T^(k−1) + … | **Right, exact and general.** It solves the three problems that hit the work limit | Today's solver on T³ − aT² + bT − c answers in 0.4 s, while x + y + z = a, xy + yz + zx = b, xyz = c stops after 105 s. T² − sT + p = 0 gives the one short condition p ≤ s²/4. The triangle problem T4 is symmetric in b and c; Gemini's reduction to one quadratic checks by hand. ∃x∃y∃z: x + y + z = 0 ∧ x² + y² + z² = 1 ∧ xyz = a gives \|a\| ≤ √6/18, checked |
| **The Brown–McCallum projection** in place of Lazard's | **Right in substance.** Davenport, Nair, Sankaran and Uncu (2023) state that it differs from Lazard's by dropping trailing coefficients that a test does not require. They quote 27% of the cells | It changes the cells of every decomposition, and possibly the recorded answers. None of W3a's measured problems needs it |
| **Virtual substitution in front of the CAD** | Right; planned as C2 | A1 is already its linear case for equations |
| **SIMPLECAD** (Brown 2001; thesis chapter 3) before A3 | Right; cheap, and it shortens the search | Taken into A3 |
| **Hermite matrices, generic RUR** for the open cells | Possible, not needed now | The 2026 draft by Davenport, England and McCallum (arXiv 2604.23873, §3) does W3a's task with a CAD, as we plan. Its method gives the open cells only, and the authors write that complete answers cost more |
| **Certificates built from the solver's cells** (compositional proofs, coverings) | For W3d's handoff | — |

## 3. The order

Gemini proposes to build first one representation of algebraic numbers and the smaller projection, then virtual substitution, several equational constraints and symmetry, and only then the letters.

| Gemini's reason | Checked |
| --- | --- |
| The letters need one representation of algebraic numbers first | **Not supported.** Experiment 1 answered 20 of 25 systems with letters with today's numbers. Its failures are a slow joining of cases, a checker limit (a root of degree 3 or more as the value of one of several unknowns), the symmetric Vieta system and the letter e read as a number. None is about representations |
| Part B needs virtual substitution, since \|x − a\| + \|x − b\| ≤ c took 126 s | **Misread.** The 126 s came from our hand rewrite with t² = (x − a)². The plan splits a linear absolute value into two branches instead. All eight branch problems of \|x − a\| + \|x − b\| (equation and ∃) took at most 0.11 s each |
| W3a stalls on systems with two or three equations without several equational constraints | **Not seen.** Experiment 1 answered most such systems within two seconds. The one that stopped is symmetric |
| The certificate format should be designed with the CAD work | Reasonable. W3a can keep each proof step small, as EQUATION-CHECK1 does |

**Recommendation:** keep "letters first", with Gemini's corrections, and add the symmetric unknowns to W3a. W3b's square roots would profit from the quadratic case of virtual substitution for equations; it can move from W3c to W3b if W3b's measurement asks for it.

## 4. Answers to the sixteen questions, in short

- **Q3, A1:** sound as written. If x disappears from every row, x is free. Blow-up comes from pivots on letters; linear blocks are solved together (fraction-free elimination), and pivots with other unknowns are left to the CAD when they raise degrees.
- **Q4:** unite overlapping branches on one decomposition of the letters alone. This matches the plan.
- **Q6:** many groups are sound if every sign used is constant on every cell (§1 row 3). Gemini's preference for the reader is signs up to degree 4 and numbered roots beyond (owner's decision).
- **Q7:** "undetermined" is sound when it matches every sign; otherwise divide the cell.
- **Q8:** values without vanishing denominators: test whether 1 lies in the ideal of the leading coefficients first. Multiplicities on a boundary come from subresultants of f and f′, repeated (Yun's decomposition). The newer method of Qin, Xia and Yang (arXiv 2412.20332) does this with fewer nested conditions.
- **Q9:** the box of §1.
- **Q13:** "an atom with a term that has no value is false". Today's solver already behaves this way without quantifiers: √(x − a) > b with b < 0 gives x ≥ a. Then ∀x: √x ≥ 0 is false over ℝ (owner's decision; it belongs to W3c).
- **Q14:** coverings win on true-or-false questions, not clearly on elimination of our size. That matches C4, which measures first.
- **Q15, Q16:** for W3d. Gemini proposes coverings for empty real sets, since a sum-of-squares deformation doubles the degree.

## 5. The ten problems

Every answer was checked by hand: case by case, with the domains of logarithms and roots. Gemini's answers are all right.

| # | Problem | Today |
| --- | --- | --- |
| 1 | (2π − 2e − 1)x > 0 | right: x < 0 |
| 2 | (ln 4 − 2 ln 2)x = a | right |
| 3, 4 | (1 + r)ᵗ = e ∧ rt ≤ 1; (1 + r)ᵗ = 1 + 2r ∧ t ≤ 1 | refused |
| 5 | sin(ax) + cos(ax) = b | refused |
| 6 | ln(ax) = ln(a − x) | refused. The plan combines logarithms and keeps each argument's own condition (ax > 0, a − x > 0), so it does not lose −1 < a < 0. Gemini's warning is about splitting ln(ax), which the plan does not do. Still a good test |
| 7 | ln(x − a)·ln(x + a) = 0 | refused. A product is split into its factors, each with both domains |
| 8 | √(ax) = x + 1 | refused |
| 9 | ax + by = a, bx + ay = b | right, 4 cases |
| 10 | e^(ax) + e^(2ax) = b | refused |

All ten join the tests of W3a or W3b.

## 6. Mistakes in the review

- **The double root in the Vieta case has the wrong sign.** Gemini writes (9c − ab)/(2(a² − 3b)); it is (ab − 9c)/(2(a² − 3b)). Checked exactly on 500 cubics with a double root: Gemini's form is wrong in 459, the corrected one in none. For roots 1, 1, 2 (a = 4, b = 5, c = 2) Gemini's form gives −1.
- **The 126 s** (§3 above).
- **Problem 6** aims at a rule the plan does not have (§5).
- **Q16 assumes we already have a single-cell projection** ("your existing Lazard single-cell projection"). We do not: the engine has no single-cell or levelwise construction. Coverings for W3d's empty real sets would have to build it first.
- **Its order (§3) assumes "multiple incompatible algebraic-number representations"** that would collide in W3a. That is a guess; §3 shows that W3a's measured problems do not run into it.

## 7. Sources

- **Read here:** Davenport, Nair, Sankaran, Uncu 2023 (the passage on the Brown–McCallum projection); Davenport, England, McCallum 2026, preliminary draft, arXiv 2604.23873, §1–3; the first page of Qin, Xia, Yang 2024, arXiv 2412.20332.
- **Named by Gemini and not opened:** Brown and McCallum 2020 (CASC); Brown 2001 (J. Symbolic Comput. 31), whose chapter 3 of the thesis we have; Farmer on partial functions; the compositional proof system of Nalbach and others; Safey El Din 2007.
