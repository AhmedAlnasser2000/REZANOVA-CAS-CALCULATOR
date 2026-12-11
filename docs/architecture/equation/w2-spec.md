# W2: the algebra and CAD speed spine

Date: 2026-12-11. Status: **W2a planned and approved by the user (2026-12-11); its design reviewed by Gemini and evaluated, with the user's decisions; building.** It is the second Phase 2 wave of the [Phase 2 roadmap](equation-phase2-roadmap.md), after W1 (complete with #100).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## 1. What W2 does

**The roadmap's W2 row:**
- native factorization: several variables (a dense factorizer, Lecerf or Wang's EEZ, and Monagan–Tuncer, chosen by measurement), number fields (Trager plus Belabas's relative van Hoeij), LLL recombination;
- multi-modular F4 with the Gröbner walk and exact checks;
- Strzeboński's exact zero test;
- homogeneity by cases, verifier orders, virtual substitution;
- it claims L430 over ℂ with W5, profiled first.

**The gates, in the proposed order** (revisited after each gate's profile):

| Gate | Content |
| --- | --- |
| **W2a** | The factoring base: LLL and van Hoeij's recombination for factoring in one variable over ℤ |
| W2b | Number fields: Trager's norms, Belabas's relative van Hoeij |
| W2c | Several variables: the dense factorizer and Monagan–Tuncer |
| W2d | Multi-modular F4 with the Gröbner walk |
| W2e | CAD speed: the exact zero test, homogeneity by cases, verifier orders, virtual substitution |

**Rules carried over:**
- exact only;
- identical natively and in WebAssembly, with both digit sizes;
- our own code only;
- a run out of budget is "stopped";
- no heuristic decides an answer;
- Schanuel is never assumed;
- time never grades;
- the parked slow runs stay parked until SLOWRUNS1, except a wave's profile of the runs it claims.

## 2. Decisions

**User, 2026-12-11:**
1. **W2a is the first gate:** profile L430 over ℂ, then LLL and van Hoeij's recombination for one variable over ℤ.
2. **Both LLLs are built,** the exact integral LLL and the floating-point L², and the faster on the stress set is kept.
3. **Zassenhaus's subset search stays below a measured threshold R on r,** the number of modular factors; van Hoeij runs above it.
4. **A handoff to Gemini came first** ([handoff](w2a-factoring-handoff.md)). The review and its evaluation are in `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2a-factoring/`.
5. **The cut on L²'s path uses certified intervals:** outward-rounded Gram–Schmidt on our own multiprecision float, with an exact fallback only when the interval contains the bound (Gemini's suggestion).
6. **The cheap pre-steps run only when r is large.** Today's three primes come first. Only when they give r > R does the factorizer sample up to ten primes with Musser's degree sets, deflate f(x) = g(xᵏ) and strip linear factors. Every run that factors today keeps its path, work and pins.
7. **A factorization cache within one run is part of W2a.** Every recorded run that repeats a factorization changes its work count; those pins are listed and re-pinned with the user's approval.

## 3. W2a: the factoring base

### 3.1 The profile (the slow-runs plan: W2 profiles the run it claims at its start)

- **L430 over ℂ** (sin 4x + sin 6x = 1) stops on the work budget, with **88% of its work in 51 factorizations over ℤ.**
- **One polynomial of degree 400 with r = 70 takes 81%:** Zassenhaus tried 11,563 of about 2⁶⁹ subsets. With ten primes its r would be 40, still van Hoeij's case.
- **A degree-90 polynomial with r = 19 is factored three times** (r = 9 at a better prime).
- **Callgrind agrees:** 90% of the instructions are in the subset search.
- **Where the polynomials come from:** minimal-polynomial candidates for sums of algebraic numbers (`algebraic::arithmetic::combine`), while computing imaginary parts of the complex roots.

Details: `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2a-factoring/profile.md`. The profile is a test-only feature `profile` (`core/profile.rs`, `tests/profile.rs`), never in the product.

### 3.2 The design

New modules in `crates/rezanova-equation/src/core/algebra/`:
- **The exact integral LLL** (de Weger; Cohen, Algorithm 2.6.7).
  - It keeps the Gram determinants d_k and the scaled λ as integers; δ = 3/4 unless a closer δ measures faster; no deep insertions.
  - Its cut test is exact and free: ‖b_k*‖² = d_k/d_{k−1}.
- **A multiprecision float of our own:** a BigInt mantissa and an exponent, rounded to nearest, with an outward-rounded interval form. No hardware floats, so it is the same natively and in WebAssembly.
- **L²** (Nguyen–Stehlé) on that float, at the paper's precision for the dimension plus a margin.
  - Its cut test is certified interval Gram–Schmidt, with exact fraction-free Gram determinants as the fallback.
- **The cut module:** given a basis and a proven bound B² on the true factors' vectors, it removes trailing vectors with ‖b_k*‖² > B², certified. It is shared with W2b.
- **van Hoeij's recombination,** in Hart–van Hoeij–Novocin's form, as a "knapsack recombiner" that W2b reuses:
  - the coefficients of the logarithmic derivative (CLDs) of f·fᵢ′/fᵢ mod pᵃ for the lifted factors fᵢ;
  - columns fed gradually from both ends, each LLL followed by the certified cut;
  - lifting in doubling steps from a small precision that accounts for lc(f);
  - a test as soon as the basis is a 0/1 partition: each part's lc(f)·∏fᵢ mod pᵃ, in symmetric representation, made primitive and tried by exact division, with lifting continuing if a part fails.
  
  The paper's CLD bounds and column order are written from the paper once it is read (the user is bringing it).
- **`factor.rs`:**
  - a cache of square-free factorizations within one context;
  - today's three primes; if their best r ≤ R, today's path exactly;
  - otherwise the pre-steps (decision 6), then Zassenhaus if r ≤ R at the new prime, else van Hoeij;
  - `verify_factorization` unchanged;
  - every new step charges the context, including the float's operations and each LLL step in proportion to its size.

**The correctness argument:**
1. **The CLDs of true factors are integral.** For a primitive g dividing f, f·g′/g = (f/g)·g′ ∈ ℤ[x]. Logarithmic derivatives add, so the 0/1 vector of a true factor maps to its CLDs modulo pᵃ.
2. **The cut never removes a true factor.** For v = Σ cᵢbᵢ, ‖v‖² ≥ c_d²·‖b_d*‖². If ‖b_d*‖² > B² is certified, every vector with ‖v‖² ≤ B², the true factors' included, has c_d = 0.
3. **A tested partition is the factorization.** The true factors' vectors lie in the span of the remaining 0/1 partition, so each true factor is a union of parts. Exact division shows each part is a union of true factors. So the parts are the irreducible factors, whatever the precision reached. Precision affects only whether a reconstruction succeeds; if one fails, lifting continues.
4. **LLL's quality affects speed only.** Answers are never decided by floating point: the cut is certified, and factors are proven by exact division and by multiplying back.

### 3.3 Tests and measurement

- **The stress set,** with factorizations known by construction (from the review, corrected):
  - Swinnerton-Dyer polynomials S₃–S₇ (irreducible; r ≥ 2^(k−1) at every prime);
  - composed sums of irreducibles;
  - products of cyclotomic polynomials;
  - non-monic inputs (rev S₄, large leading coefficients);
  - unbalanced degrees ((x² + 1)·S₅);
  - the polynomials met in L430.
- **Differential tests:** Zassenhaus and van Hoeij compared wherever both finish. Both LLLs checked exactly (size reduction, Lovász condition, the same lattice).
- **Native and WebAssembly:** the same digests and work counts in both builds, with both digit sizes.
- **Measurements, recorded in the dossier:**
  - the threshold R;
  - which LLL is kept;
  - the precision margin;
  - L430 over ℂ again.
- **Pins:**
  - every run with r ≤ R at today's primes keeps its path;
  - the cache's changes to work counts are listed for approval;
  - if L430 over ℂ is answered, its result and its return from parking are listed for approval.
- **The benchmark:** a few W2a cases with hand-derived answers, approved by the user with the PR.

## 4. Results

(W2a: to be written when built.)
