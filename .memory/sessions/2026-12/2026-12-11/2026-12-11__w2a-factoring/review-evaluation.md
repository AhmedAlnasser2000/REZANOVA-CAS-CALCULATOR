# W2a: evaluation of Gemini's outside review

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

Date: 2026-12-11. Input: Gemini's review of `docs/architecture/equation/w2a-factoring-handoff.md` (`gemini-review.md` in this folder), which answers the handoff's first version: it still speaks of L430's 21 s and a degree-144 polynomial, not the measured profile.

**How each point was checked:**
- **The mathematics** by hand.
- **The engineering claims** against our own measurements (`profile.md`).
- **The sources** could not be opened from this session: the environment this session runs in allows no research hosts (arxiv.org is allowed only in the repository's own environment, which this session cannot move to). The user is bringing them. Until then, every claim that rests only on a source is marked **source not yet read**.

**Verdict:**
- **Both "mandatory corrections" are sound improvements.** The first is a speed matter, not a soundness one; the second fills a real gap in the handoff.
- **Most answers are adopted.** Three items need your decision (§4).
- **Two claims need correcting:** the cyclotomic splitting remark and the L430 premise (§3).

## 1. The two corrections

| # | Claim | Checked | Outcome |
|---|---|---|---|
| C1 | Exact rational Gram–Schmidt for the cutting test blows up; use certified ball Gram–Schmidt with an exact fallback | **Sound as an alternative; the slowdown figure is unverified.** The cutting theorem holds: for v = Σ cᵢbᵢ, the b_d* component of v is c_d·b_d*, so ‖v‖² ≥ c_d²‖b_d*‖² > B² whenever c_d ≠ 0 and ‖b_d*‖² > B². Any rigorous test of ‖b_d*‖² > B² is enough. On the integral LLL's path the test is free and exact: ‖b_k*‖² = d_k/d_{k−1} from its stored Gram determinants. On L²'s path an exact test needs fraction-free Gram determinants, whose sizes grow with d·log B; a certified interval test with outward rounding is cheaper and equally rigorous. The 5–10× figure (FLINT, Johansson, August 2025): **source not yet read**. | **Adopt for L²:** a certified interval Gram–Schmidt on our multiprecision float (outward rounding), with an exact fallback (fraction-free determinants) when the interval contains B². The integral LLL keeps its exact d_k. Which one runs is measured. |
| C2 | For f with lc(f) ≠ 1, the coefficients of the logarithmic derivative (CLDs) are taken from f·fᵢ′/fᵢ mod pᵃ; early partition tests are separate from the proven cutting bound | **Correct.** For a primitive g dividing f in ℤ[x], f·g′/g = (f/g)·g′ ∈ ℤ[x]. Logarithmic derivatives add, so Σ_{i∈S} f·fᵢ′/fᵢ ≡ f·g′/g (mod pᵃ) for the true factor g with p-adic factors S, whatever its leading coefficient. A partition test at low precision is safe: the cutting proves that every true factor's vector lies in the span. A 0/1 partition whose parts each divide f exactly is then the factorization, irreducible parts included. A reconstruction that fails at low precision only means lifting further. | **Adopt.** The handoff's draft did not say which logarithmic derivative; this fills it. |

## 2. Answers Q1–Q9

| Q | Answer | Checked | Outcome |
|---|---|---|---|
| Q1 | Hart–van Hoeij–Novocin's CLDs over van Hoeij 2002's traces. Lazy lifting from a small precision; columns fed from both ends; test a 0/1 partition as soon as one appears | **Consistent with the mathematics** (C2). The paper's own CLD bounds and schedule: **source not yet read**. | **Adopt** the variant, the lazy lifting and the early test. The CLD bounds are written from the paper once read. |
| Q2 | Three gaps: non-monic f; the exact bound after scaling; no Mignotte precision needed at the end | **Correct** (C1, C2). Correctness never depends on the precision, but success does: the symmetric reconstruction needs pᵃ > 2·\|lc(f)\|·‖g‖∞. Below that a candidate fails exact division, and lifting continues. | **Adopt.** |
| Q3 | L² is provable with about (log₂ 3)·d ≈ 1.6d bits, independent of the entries' size. Use a BigInt-based float, plus balls for the cut | **Consistent with Nguyen–Stehlé's theorem as known** (precision d·log₂((1+η)²/(δ−η²)) + o(d), giving log₂ 3 as δ → 1 and η → 1/2). The paper itself: **source not yet read**. | **Adopt:** a float of our own (BigInt mantissa and exponent), at the paper's precision for the dimension plus a margin, and outward-rounded intervals for the cut. |
| Q4 | Cohen's Algorithm 2.6.7 (de Weger's integral LLL); δ = 3/4 unless measured; no deep insertions. Predicts L² 10–100× faster from d ≈ 30 | The algorithm choice agrees with the handoff. The speed-up is a prediction. | **Adopt** the algorithm. Both LLLs are measured as you decided; the prediction is tested, not assumed. |
| Q5 | Switch on r, with R about 12–16, measured. Sample 5–10 primes and intersect degree sets (Musser 1978). Deflate f(x) = g(xᵏ). Strip linear factors first | **Measured on L430** (`profile.md`). With ten primes, the degree-400 polynomial drops from r = 70 to 40 and the degree-90 one from 19 to 9. The degree sets prove one degree-20 polynomial irreducible. The polynomials of degree 90, 40, 20 and 10 are polynomials in x²; the degree-400 one is not. | **Adopt, measured.** *Where they apply is decision §4.2.* |
| Q6 | A stress set: Swinnerton-Dyer S₃–S₇ by resultants; composed sums; cyclotomic products; non-monic (rev S₄); unbalanced degrees; later van Hoeij's M₁₂,₅ and M₁₂,₆ | The definitions check (Sₖ has degree 2ᵏ and r ≥ 2^(k−1) at every prime; Φ₁₀₅·Φ₁₆₅ has degree 48 + 80 = 128). One correction in §3. The M₁₂ data (degrees 792 and 924, 72 and 84 local factors): **source not yet read**. | **Adopt** items 1–5. The M₁₂ polynomials wait until their data is read from van Hoeij 2002. |
| Q7 | Pitfalls: exact rational Gram–Schmidt (C1); bad primes; unbalanced degrees; a large lc(f); keep L²'s inner loop clean | The bad-prime pitfall is **confirmed by our profile**: the degree-400 polynomial has between 40 and 208 modular factors across the first ten primes. The lc(f) point checks (Q2). The FLINT remarks: **source not yet read**. | **Adopt.** |
| Q8 | One LLL-and-certified-cut module and one gradual "knapsack recombiner" that W2b reuses, with n integer columns per CLD over a number field of degree n | Sound design; consistent with how the relative method works over ℤ-bases | **Adopt.** |
| Q9 | Profile L430 first; charge `Ctx` in proportion to d² per LLL step; check S₆/S₇ give identical bases and work on every target | The profile is done. Charging: our big-integer operations already charge, and the float's operations will too. Identical bases: already planned. | **Adopt.** |

## 3. Corrections to the review

1. **L430's premise.** The review assumes the degree-144 polynomial and expects composed sums (W4) to shrink it to degree 66 "before W2a even runs".
   - The profile shows the dominant polynomial has **degree 400 with 70 modular factors**, and it is not a polynomial in xᵏ.
   - Composed sums remain W4's, but they do not remove W2a's need.
   - The review answered the handoff's first version.
2. **Cyclotomic splitting.** Φₘ "splits heavily mod p ≡ 1 (mod 15)" is imprecise. Modulo p ∤ m, Φₘ is a product of φ(m)/ord_m(p) irreducibles, each of degree ord_m(p). For Φ₁₀₅ and Φ₁₆₅ that depends on p's order modulo 105 and 165, not modulo 15.
3. **§2 of the review ("superior machinery")** is already in the roadmap:
   - composed sums: W4;
   - F4 with RUR: W2d, and W3's option A;
   - cylindrical algebraic coverings: W3's CAlC-1;
   - Vincent–Collins–Akritas: today's real-root isolator; W4 plans ANewDsc.
   
   Demin–Rouillier, ICMS 2026, arXiv:2607.06397: **source not yet read**, and outside W2a.

## 4. Decided by the user (2026-12-11)

1. **The cut on L²'s path:** certified intervals, outward-rounded on our own multiprecision float, with an exact fallback only when the interval contains the bound (user: "Certified intervals"). The integral LLL keeps its exact Gram determinants.
2. **The cheap pre-steps run only when r is large** (user: "Only when r is large"):
   - today's three primes first;
   - only if they give r above the threshold: up to ten primes with Musser's degree sets, deflation, and stripping linear factors.
   
   Every run that factors today keeps its path, work and pins.
3. **A factorization cache within one run, in W2a** (user: "Yes, in W2a"). Every recorded run that repeats a factorization changes its work count; those pins are listed and re-pinned with the user's approval.

## 5. Sources to read (the user is bringing them)

1. F. Johansson, "Optimizing multiprecision LLL in FLINT" (blog, August 2025): the exact-rational Gram–Schmidt and cancellation-check remarks.
2. W. Hart, M. van Hoeij, A. Novocin, "Practical polynomial factoring in polynomial time", ISSAC 2011: the CLD definition and bounds, the column order, the lifting schedule, the early test.
3. P. Q. Nguyen, D. Stehlé, "An LLL algorithm with quadratic complexity", SIAM J. Comput. 39(3), 2009: the precision theorem.
4. K. Belabas, M. van Hoeij, J. Klüners, A. Steel, "Factoring polynomials over global fields", J. Théor. Nombres Bordeaux 21(1), 2009 (arXiv math/0409510): the CLD bounds, as a second source.
5. M. van Hoeij, "Factoring polynomials and the knapsack problem", J. Number Theory 95, 2002: the M₁₂,₅ and M₁₂,₆ polynomials, for later.

## 6. As built (2026-12-11)

- **Q1 (the variant):** Hart–van Hoeij–Novocin's CLDs, columns from both ends, a partition tested after every column, lifting lazy. Without the paper, the CLD bound is our own, n·‖f‖₁, proved in `van_hoeij.rs` (specification §4.1). It has no 2ⁿ factor, which the first draft (n·2ⁿ·‖f‖₂) had.
- **Q2 (the correctness argument):** as evaluated. A partition is accepted only when every rebuilt part divides f exactly; a part that does not rebuild is rebuilt once at the Mignotte-type precision, and is too fine if it fails there.
- **Q3 and Q4 (the LLLs):** both built. The exact LLL was faster on every polynomial measured, so it is the default; L² stays off by default (user).
- **Q5 (the threshold and pre-steps):** R = 18 keeps every recorded run's path; ten primes with Musser's degree sets and deflation run above it. Linear factors are stripped by van Hoeij's singleton sweep, which removes every lifted factor that is a true factor on its own (the linear ones among them), each proved by exact division; no separate step was built.
- **Q9 (L430 first):** done. Its degree-400 factorization now finishes; the run stops in real-root isolation, outside W2a.
- **One thing the review did not foresee:** lifting only to p^(2^j) can double the precision needed (3,328 bits for about 1,670 on L430's polynomial). Lifting to exactly p^a fixed it.
