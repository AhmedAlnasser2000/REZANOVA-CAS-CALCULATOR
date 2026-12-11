# W2: the algebra and CAD speed spine

Date: 2026-12-11. Status: **W2a merged (#104, 2026-12-11; §3, §4). W2b planned and approved by the user (2026-12-11; decisions 11–13); its handoff to Gemini (`w2b-number-fields-handoff.md`) awaits the review.** It is the second Phase 2 wave of the [Phase 2 roadmap](equation-phase2-roadmap.md), after W1 (complete with #100).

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
| W2a ✔ | The factoring base: LLL and van Hoeij's recombination for factoring in one variable over ℤ (merged, #104) |
| **W2b** | Number fields: Trager's norms, Belabas's relative van Hoeij |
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

**User, 2026-12-11, on the results (§4):**

8. **The cache's work pins are re-pinned:** every recorded vector's output is unchanged, and only work moved.
9. **Three benchmark cases are added:** x¹²⁰ − 1 = 0, S₅·S₃ = 0 (its answer a weaker form) and S₆(x) = 0 (a fail on the canonical result's node limit, an open question outside W2a).
10. **L² stays, off by default.** The exact integral LLL is the default. L² is measured again in W2b and removed later only with the user's approval.

**User, 2026-12-11, planning W2b:**

11. **Both number-field methods, kept by measurement** (user: "Both, kept by measurement"): Trager's (the norm with a square-free shift, factored over ℚ by W2a, gcds in K[y]) and Belabas's relative van Hoeij (lifting modulo a prime of degree one, a CLD lattice with [K:ℚ] columns per coefficient on W2a's LLL, cut and recombiner). The faster is kept, as with the LLLs.
12. **Wired into the library and Equation's zeros of polynomials with algebraic coefficients** (user: "Library + Equation's zeros"): coefficients with several algebraic numbers go to one field through a primitive element and split exactly, replacing the tensor-product norm and the Liouville filter there. CAD's fibers stay for W2e or W3.
13. **A handoff to Gemini first** (user), evaluated before anything is built.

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
  - It keeps the Gram determinants d_k and the scaled λ as integers; δ = 0.99 (as built); no deep insertions.
  - Its cut test is exact and free: ‖b_k*‖² = d_k/d_{k−1}.
- **A multiprecision float of our own:** a BigInt mantissa and an exponent, rounded to nearest, with an outward-rounded interval form. No hardware floats, so it is the same natively and in WebAssembly.
- **L²** (Nguyen–Stehlé) on that float, at the paper's precision for the dimension plus a margin.
  - Its cut test is certified interval Gram–Schmidt, with exact fraction-free Gram determinants as the fallback.
- **The cut module:** given a basis and a proven bound B² on the true factors' vectors, it removes trailing vectors with ‖b_k*‖² > B², certified. It is shared with W2b.
- **van Hoeij's recombination,** in Hart–van Hoeij–Novocin's form, as a "knapsack recombiner" that W2b reuses:
  - the coefficients of the logarithmic derivative (CLDs) of f·fᵢ′/fᵢ mod pᵃ for the lifted factors fᵢ;
  - columns fed gradually from both ends, each LLL followed by the certified cut;
  - lifting from the smallest p^a the columns need (any exponent, through the moduli p^⌈a/2^i⌉), with the exponent doubled when more is needed, accounting for lc(f);
  - a test as soon as the basis is a 0/1 partition: each part's lc(f)·∏fᵢ mod pᵃ, in symmetric representation, made primitive and tried by exact division, with lifting continuing if a part fails.
  
  As built, the bound on every CLD coefficient of a true factor is n·‖f‖₁, derived in `van_hoeij.rs` (§4.1); the paper's sharper per-coefficient bounds wait for its sources.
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

W2a was built on `claude/w2a-factoring` (commits 5/n–14/n), with the dossier `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2a-factoring/`.

### 4.1 What was built

New modules in `crates/rezanova-equation/src/core/algebra/`, each with its tests:

| Module | What it does |
| --- | --- |
| `bigfloat.rs` | A multiprecision float (BigInt mantissa, exponent), rounded in a chosen direction, and outward-rounded intervals |
| `lll.rs` | The exact integral LLL (Cohen 2.6.7), δ = 0.99, with the Gram determinants d_k |
| `lll_float.rs` | L² (Nguyen–Stehlé) on that float, at 2d + 64 bits, δ̄ = 0.995, η̄ = 0.505 |
| `lattice_cut.rs` | The cut: exact from the d_k, or certified by interval Gram–Schmidt with the exact fallback |
| `van_hoeij.rs` | Hart–van Hoeij–Novocin's recombination: CLDs, columns from both ends, LLL and cut after each, every partition proved by exact division |
| `hensel.rs` (extended) | Lifting to any p^a through p^⌈a/2^i⌉; today's p^(2^j) chain and its charges unchanged |
| `factor.rs` (extended) | `Factoring {threshold, lll}`, the large path, the cache |

**The CLD bound (derived for W2a).** For a true factor g with roots α, (f/g)·g′ = Σ f/(x − α). The k-th coefficient of f/(x − α) is Σ_{i>k} fᵢα^(i−k−1) = −Σ_{i≤k} fᵢα^(i−k−1), at most ‖f‖₁ for |α| ≤ 1 by the first form and for |α| ≥ 1 by the second. So every coefficient is at most n·‖f‖₁: no 2ⁿ factor, unlike the Mignotte-type bound.

**The large path** (more than R modular factors at today's three primes):
1. Deflation f(x) = g(x^q) for the smallest prime q dividing the exponents' gcd.
2. Ten suitable primes with Musser's degree sets: only degrees 0 and n left proves irreducibility.
3. Zassenhaus at the best prime if r ≤ R, else van Hoeij, whose first step (the singleton sweep) removes every lifted factor that is a true factor on its own, the linear ones among them (decision 6's stripping of linear factors).

**The settings:**
- **R = 18,** the largest modular factor count in any recorded run (L417 over ℂ), so every recorded run keeps today's path. The measured crossover is lower, between r = 8 and 16 (§4.2).
- **The exact integral LLL is the default;** L² is a tested option (user, decision 10).

### 4.2 Measurements

`tests/factoring_measure.rs`, optimised (`vectors` profile), 64-bit digits, the page's work budget 2·10¹⁰. Work is the meter's units; times are native, never graded.

| Polynomial | Zassenhaus (today's path) | Large path, exact LLL | Large path, L² |
| --- | --- | --- | --- |
| S₃ (degree 8) | 59,466 · 0.000 s | 220,900 · 0.002 s | 241,001 · 0.003 s |
| S₄ (degree 16) | 300,325 · 0.003 s | 950,512 · 0.008 s | 1,038,547 · 0.010 s |
| S₄·S₃·(x² + 3) (degree 26, 3 factors) | 912,405 · 0.011 s | 1,583,409 · 0.013 s | 1,708,713 · 0.018 s |
| S₅ (degree 32) | 57,495,675 · 1.823 s | 4,466,532 · 0.035 s | 5,271,501 · 0.053 s |
| x¹²⁰ − 1 (16 factors) | 254,691,150 · 0.670 s | 9,848,760 · 0.041 s | 10,043,132 · 0.046 s |
| S₆ (degree 64) | stopped at 2·10¹⁰ | 37,775,090 · 0.371 s | 72,843,955 · 1.002 s |
| S₇ (degree 128) | stopped at 2·10¹⁰ | 494,211,098 · 4.157 s | 1,398,584,033 · 18.613 s |

Each cell is the work in units, then the native time. Every run that finishes gives the factorization known by construction.

- **Zassenhaus wins up to about r = 14** (S₃ with r = 4, S₄ with r = 8, S₄·S₃·(x² + 3)). **Van Hoeij wins from r = 16** (S₅, x¹²⁰ − 1) by 13 to 50 times, and it alone finishes S₆ (r = 32) and S₇ (r = 64).
- **The exact LLL beats L²** on every polynomial measured, by up to 4.5 times on S₇, so it is the default.

### 4.3 L430 over ℂ

- **Its degree-400 factorization now finishes:** today's primes give r = 70, ten primes r = 40, and van Hoeij finishes in **6.1·10⁹ units**, where Zassenhaus stopped unfinished after 1.6·10¹⁰.
- **One fix came from tracing it:** lifting only to p^(2^j) had taken the precision to 3,328 bits for a need of about 1,670 (p ≈ 2²⁶). Lifting to exactly p^a brought the factorization within the budget.
- **The run still stops on the work budget:** factoring is now 31% of the run, and real-root isolation 47%. It stays parked for W4 (ANewDsc) or W5 (the trig dispatch). Details: the dossier's `profile.md`.

### 4.4 Pins and benchmark

- **Every recorded vector's output is unchanged:** all 23,018 (base, polynomial, responses) byte for byte against main.
- **The cache lowered work** on 4,112 vectors and raised it by 12–16 units on 53 (a missed lookup). The three work pins were re-pinned (user, decision 8):

  | Pin | Main | W2a |
  | --- | --- | --- |
  | Base | 637,784,815 | 599,495,158 |
  | Polynomial | 44,005,939 | 23,601,759 |
  | Responses | 93,253,224,282 | 91,189,800,136 |

- **Three benchmark cases** (user, decision 9):

  | Case | Grade | W2a | Main |
  | --- | --- | --- | --- |
  | x¹²⁰ − 1 = 0 | pass | 0.07 s | 2.1 s |
  | S₅·S₃ = 0 (degree 40) | weaker form, all 40 roots correct | 4.4 s | 238 s |
  | S₆(x) = 0 (degree 64) | fail: the canonical result's 10,000-node limit | factored in 3.3 s | stopped (288 s) |

### 4.5 Mutations

| Mutation | Caught by |
| --- | --- |
| Lovász's condition weakened | The LLL property tests (2 fail) |
| A cut with a wrong bound | The van Hoeij and large-path tests (5 fail) |
| A partition accepted without exact division | The van Hoeij and large-path tests (4 fail) |
| The threshold set to 0 | The outputs pins (work changes; every output stays the same) |
| L²'s precision lowered | At 8 bits the larger knapsack lattice fails; at 16 bits only the precision test fails, because the exact check still finds the basis reduced: precision affects speed and termination, never an answer |

Two mutations first showed as hangs. The factoring tests now run on a finite work budget, so a reduction or recombination that never ends fails.

### 4.6 Open

- The canonical result's node limit (S₆), outside W2a.
- L430 over ℂ, parked for W4 or W5.
- R: lowering it towards the measured crossover changes recorded runs' paths.
- Gemini's sources, still unread: Hart–van Hoeij–Novocin's sharper bounds may lower the precision further.
- L², measured again in W2b.
