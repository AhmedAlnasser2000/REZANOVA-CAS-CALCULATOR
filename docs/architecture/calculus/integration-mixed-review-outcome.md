# Integration mixed decisions and readable answers: outcome of the outside review

Date: 2026-12-02. Recorded by Claude (Opus 5.5) with the project owner.

**Inputs:**
- the [handoff](integration-mixed-and-readability-review-handoff.md) sent to Gemini;
- Gemini's review and its Amendment 1, kept verbatim in the [session dossier](../../../.memory/sessions/2026-12/2026-12-02/2026-12-02__integration-mixed-review/);
- Claude's checks of both: literature searches and exact computations. The computation scripts are kept out of git, in the ignored `.task_tmp/2026-12-02__integration-mixed-review/checks/` folder (no milestone has been launched, so no code is added to the repository); their results are recorded in the dossier's verification summary.

**Status:** these are review inputs for planning the stage-9 gates. The owner approved the [roadmap](integration-reconstruction-roadmap.md) update on 2026-12-02. Nothing here authorizes implementation; each gate still gets its own specification.

## 1. Accepted, with the evidence

- **Blake Part III's correction to Part II's tower builder.** Part III (arXiv 2610.04477, p. 6) says that adjoining a new exponential must first apply the Risch structure theorem, including the fractional case θ_k = θ′^d with θ′ = e^{η_k/d}. Without it, 14 of Part II's answers changed, and 7 were false non-elementarity certificates.
  - The handoff listed Part III from its abstract only. That was Claude's miss, caught by Gemini.
  - **Our engine appears to cover it.** The adopted one-exponential path picks one generator from the least common multiple of the rate denominators (`src/lib/symbolic-engine/integration/core/exponential-normalization-classification.ts`, lines 28–42). The tower admission records a dependent exponential's least radical index (`core/structured-differential-admission.ts`, line 31). This was established by reading the code; Blake's cases were not run.
  - **9A fixtures:** Blake's dependent-exponential cases, starting with ∫ e^{2x}/(e^x + 1) dx = e^x − log(1 + e^x).
- **The constant field of a mixed tower (answers correction C2).**
  - First take R = O_fin ∩ O_∞, the algebraic closure of B in E. Every constant of E lies in R.
  - Then C_E = ker(D) on R: solve D**a** + M**a** = 0 over B.
  - Checks: y² = x over Q(x)(e^x) gives no new constant, because the indicial root −1/2 is not an integer. P4 finds √2.
- **One shared solver for linear differential systems over Q(x)** (Barkatou 1999, J. Symbolic Comput. 28; Barkatou–Cluzeau–El Bacha–Weil, ISSAC 2012). It would serve three steps:
  - 9A's constants;
  - 9B's coupled and parametric Risch equations over an algebraic parent;
  - the Manin test (§4).
  
  Over deeper towers no complete solver is established yet (§3).
- **Transcendental constants** such as e³ are kept as symbols. Constants count as independent only when that is proved (Lindemann–Weierstrass). Otherwise the answer is "undecided".
- **Gemini accepts all of corrections C1–C9** from the 2026-11-23 round.
- **Constant (isotrivial) part of the Jacobian.** Option 1 only: return "undecided", with the reason "the residue divisor, modulo special places, lies in the constant part of the Jacobian". Real-valued heights over number fields are dropped. They would need certified numerics, which requires the owner's Arb permission.
- **Readability.**
  - Option A stands: the familiar verified form is shown first, and the root sum goes under "Exact form".
  - Rioboo's LogToReal/LogToAtan is the basis: arctangents of polynomials, continuous on the whole real line.
  - R4 gains a rule: drop a condition P(e^x) ≠ 0 when P has no positive real root (proved by Sturm or Descartes).
  - Both reviews recommend building and checking the readable form at display time, so the stored schema-7 result is unchanged. The schema-7 integration validator accepts an exact list of fields, so an optional new field would be rejected. The owner has not confirmed this yet (open question).

## 2. Corrections to the review, fixed here

| Item | The review said | Correct |
|---|---|---|
| Weierstrass map for P9/N8 | V = 2(x(u + t² + xt − 1) + (2u + 2t² + 2xt + 7 − x²)t) | V = 2[x(w − 4) + (2w + 8 − x²)t], w = u + t² + xt. The printed formula does not land on the curve; its listed points do agree with the corrected formula. |
| Discriminant at x = 1 | −4,279,910,400 | −2,476,800 (nonzero, so good reduction holds) |
| N8 step 1 | "dt/u is holomorphic at every finite branch point" | Replaced by the argument in §3 (the branch points move with x) |
| Bronstein 1992 (J. Symbolic Comput. 13(4)) | Amendment: "monomial extensions only, not algebraic curves", pp. 413–439 | The abstract covers coefficients "built up from the rational functions by finitely many algebraic and primitive adjunctions"; pages 413–440 |
| Bronstein ISSAC '91, pp. 241–246 | cited | Title confirmed (through Blake Part II); venue and pages still unconfirmed |
| Shioda citations | arXiv 2512.25009, 2603.24666 | Removed by the amendment. Replacements verified: Shioda 1990, *Comment. Math. Univ. St. Paul.* 39, 211–240; Schütt–Shioda, *Mordell–Weil Lattices*, Springer 2019, Ergebnisse vol. 70 |
| Miller 2012 "builds on Kauers" | claimed | Dropped (unconfirmed). Kauers 2008 is a heuristic. |
| Student explanation, pole-free remainder | "each log term has poles" | Separate logarithms can cancel each other's poles. Corrected wording: "Every logarithmic term would need zero residue at every point once the terms are combined; logarithms that cancel everywhere combine into the logarithm of a function with no zeros or poles, which is a constant. And a non-constant function's derivative always has a pole of order at least two. So a nonzero pole-free differential on a curve of genus at least one has no elementary antiderivative." |
| Amendment §2.3, "the negative direction holds at every tower depth" | unconditional | True mathematically, but "no witness exists" is only proved when the system solver is complete over that field. That holds over Q(x) (Barkatou); for deeper towers it is not established. Until it is, a missing witness there returns "undecided". |

## 3. Fixtures P9 and N8, corrected and checked

**The curve.**
- Base: K = Q(x) with derivation d/dx, and t = e^x.
- Curve: C_x : u² = t⁴ + 2x t³ + 8t² − 8x t + 1. At t = 2 this gives u² = 49 for every x.
- Map: w = u + t² + xt, U = 2w, V = 2[x(w − 4) + (2w + 8 − x²)t].
- It lands on E_x : V² = U³ + 8U² − 4(4x² + 1)U + 4(17x² − 8).
- Discriminant: Δ = 256(1024x⁶ − 15803x⁴ + 1504x² + 3600). Δ(0) = 921,600 and Δ(1) = −2,476,800.
- j-invariant: j = 1024(12x² + 19)³ / (1024x⁶ − 15803x⁴ + 1504x² + 3600). It is not constant, so the curve really varies with x.

**Points**, writing Φ(P) for the point of the class P − ∞⁺:
- Q1 = Φ(P0⁺) = (2, −6x)
- Q2 = Φ(P0⁻) = (−2, −10x)
- Q3 = Φ(∞⁻) = (x² − 8, x(16 − x²)) = Q1 + Q2
- Q_R = Φ(R⁺) = (4x + 22, 30(x + 4))
- Φ(R⁻) = (4x − 6, 2x + 8) = Q3 − Q_R

**P9 (positive).**
- Integrand: f = [((x² − x − 10)t³ + (9x − 13)t² + (4x² + 4x − 10)t + 3(x + 1)) + ((x² + x − 10)t + 3(x + 1))u] / (u((x² − 10)t + 6x)).
- Antiderivative: F = ln(u + t² + xt − 1). DF = f holds exactly.
- div(u + t² + xt − 1) = P_norm + P0⁺ − 2∞⁺, where P_norm lies over (x² − 10)t + 6x = 0.
- Φ(P_norm) = (2, 6x) = −Q1. So the normal divisor has infinite order but lies in the span of the special places. A test that only checks whether the divisor has finite order fails on it.

**N8 (negative).** Integrand: f = 7t/((t − 2)u) = 7e^x / ((e^x − 2)√(e^{4x} + 2x e^{3x} + 8e^{2x} − 8x e^x + 1)).
- **Poles of f.** R± = (2, ±7) are unramified normal places with residues ±1 (the residue is 7/u).
  - At a branch place P (u = 0, over a root t_P of the quartic), f has a simple pole in the local parameter u.
  - Since t_P is algebraic over Q(x) and nonzero, D(t − t_P) = t − t_P′ is not divisible by t − t_P, so Du has a simple pole at P.
  - Hence a function regular at P has a derivative with at most a simple pole there. A function with a pole of order m ≥ 1 has a derivative with a pole of order exactly m + 2. A logarithm with a zero or pole at P contributes a double pole.
  - With f having only a simple pole at P, any elementary antiderivative v₀ + Σ cᵢ log vᵢ has v₀ regular at P and Σ cᵢ ord_P(vᵢ) = 0. The branch places therefore do not enlarge the span.
  - Elementary integrability requires [R⁺ − R⁻] ∈ span_Q(S), where S = {P0±, ∞±}. Since [R⁺ − R⁻] = 2Q_R − Q3, this holds if and only if Q_R ∈ span_Q(Q1, Q2).
- **Proof A (specialization).** At x = 0, good reduction holds and E₀ : V² = (U + 8)(U − 2)(U + 2).
  - Q1(0), Q2(0) and Q3(0) have order 2.
  - 2Q_R(0) has U = 17/4, which is not an integer, so Q_R(0) has infinite order by Nagell–Lutz.
  - Specialization is a group homomorphism, so Q_R ∉ span_Q(Q1, Q2), and ∫ f dx is not elementary.
- **Proof B (Manin map, §4).** The only relation among the images is Q1 + Q2 − Q3 = 0.
- **Rank.** Q1 and Q2 are independent (proof B), so the special places span rank exactly 2. At x = 1, U(4Q1) = 513/49 and U(4Q2) = −47/9.

## 4. The Manin map in genus 1: first result

The amendment's §2.1 construction was run exactly on E_x:
- **Ingredients.**
  - Basis: ω = dU/V and η = U dU/V.
  - Lift of d/dx: U is held fixed.
  - Third-kind differential: η_P = (V + V_P) dU / (2V(U − U_P)), with residue +1 at P and −1 at O.
  - Then reduce ∇η_P to coordinates in the basis.
- **Homomorphism checks.** Each combination that should vanish lands exactly in the image of ∇, with the witness c·ω:
  - Q1 + Q2 − Q3: c = −x/2;
  - doubling, 2Q1 − 2·Q1: c = (2x² − 5)/(3x);
  - negation, Q1 + (−Q1): c = 0.
- **Decision.** Solve c₁v(Q1) + c₂v(Q2) + c₃v(Q3) + c_R v(Q_R) = ∇**w** for rational **w**.
  - The Gauss–Manin matrix has simple poles at the roots of δ = 1024x⁶ − 15803x⁴ + 1504x² + 3600 (δ is squarefree).
  - Its residues there are nilpotent (trace 0, and the determinant's numerator is divisible by δ), so **w** has no finite poles.
  - At infinity the residue has eigenvalues ±1/2 and the right side is O(1), so deg **w** ≤ 1.
  - The only solutions are multiples of (1, 1, −1, 0). A wider search (degree ≤ 14 over δ²) agrees.
- **What this does not settle yet:**
  - bounds in general (Barkatou's method gives them);
  - the step that extracts rational relations when the constant field is a larger number field (amendment §2.2, correct as stated);
  - complete solvers over deeper towers (§2 last row).

## 5. Still open

- **Owner:** confirm that the readable form is built at display time, with no schema change.
- **Sources the owner will fetch:**
  - Miller 2012 thesis (TTU repository);
  - Juan 2015 (ACM Commun. Comput. Algebra 49(1));
  - Bronstein 1990 (J. Symbolic Comput.) and the ISSAC '91 algebraic-curve RDE paper;
  - Schultz 2015 (its link is dead).
  
  Raab's 2012 thesis is downloaded but not read. Du–Raab 2025 has been read only through p. 5.
- **The research step before 9C:** carry the Manin prototype from this curve to general genus-1 bounds, then to higher genus and deeper towers.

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
- Review provenance: Gemini review and Amendment 1 (user-supplied, 2026-12-02), read in full; Claude's literature searches and exact computations.
