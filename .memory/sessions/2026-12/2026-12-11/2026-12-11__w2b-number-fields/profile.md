# W2b: the profile of the zeros of polynomials with algebraic coefficients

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

Date: 2026-12-11. W2's rule is to profile before building (plan Step 3). These are the before-numbers for W2b's measurements.

## How it was measured

- **The runs:**
  - every recorded vector (base, polynomial, responses), as the vectors lane runs them;
  - every benchmark case that is neither parked nor weekly, as the benchmark test runs them.
- **The tool:** W2a's test-only `profile` feature, extended for W2b:
  - each search for zeros of a polynomial with algebraic coefficients (`decision/univariate.rs::zeros_of`) records its path, its degree, its generators' minimal polynomials, the norm's degree and its work by phase;
  - also recorded: every tensor-product norm and every exact zero decision by Liouville's bound;
  - observed on a separate context, so the run is untouched: the degree of γ₁ + 2γ₂ + 3γ₃ + …, a lower bound on the true field degree [K:ℚ] and equal to it when that sum is primitive.
- **The command:** `cargo test --profile vectors -p rezanova-equation --features profile --test profile profile_algebraic_coefficients -- --ignored --nocapture` (126 s).

## Result

**By lane:**

| Lane | Runs | Runs reaching these zeros | Work of all runs | Work in these zero searches | Share |
| --- | --- | --- | --- | --- | --- |
| base | 16,791 | 0 | 599,495,158 | 0 | 0 |
| polynomial | 532 | 21 | 23,601,759 | 1,587,022 | 6.72% |
| responses | 5,695 | 372 | 91,189,800,136 | 256,749,166 | 0.28% |
| benchmark | 270 | 10 | 60,296,048,981 | 814,972 | 0.00% |

**By path:**

| Path | Searches | Work | Norm | Factor | Gcd in K[y] | Roots | Assignment |
| --- | --- | --- | --- | --- | --- | --- | --- |
| one generator (dynamic evaluation) | 1,965 | 104,419,637 | 40,166,672 | 23,524,734 | 19,591,277 | 7,099,307 | 13,092,632 (disks) |
| several (tensor norm) | 365 | 154,731,523 | 99,480,261 | 43,045,520 | — | 4,357,445 | 7,568,085 (Liouville) |

**Findings:**
- **Every one of the 365 searches with several generators has an inflated norm:** its degree is above n·deg(γ₁ + 2γ₂ + …) in all of them.
- **The heaviest is L417 over ℂ** (and its page variant). Four generators, z² ∓ 2z + 2 and z² ∓ 2z + 10, all lie in ℚ(i):
  - the tensor norm has degree 144 = 9·16, where the field gives 18;
  - the norm costs 21.4M units and its factoring 12.4M, for 35.2M per search;
  - the second search, with the factoring cached, still costs 22.4M.
- **L1477 over ℝ:** two cubic generators in one cubic field; the norm has degree 36 where 12 would do.
- **The one-generator path** spends most of its work on the norm by companion-matrix determinants (40M) and its factoring (23.5M). L857 is a linear polynomial over a field of degree 18: its zero is one element of K, yet a degree-18 norm is factored.
- **CAD's fibers made no tensor norm** in any recorded run.
- **Liouville's bound:** 4,139 exact zero decisions cost 10.4M units. The 1,085 that found a zero, and so refined down to the bound, took 9.8M of them.

**Reading it:**
- **The primitive element removes the inflation** in all 365 several-generator searches (decisions 12 and 14). L417's norm drops from degree 144 to 18.
- **The share of the whole is small:** 0.28% of the responses' work. W2b is about capability and the library for later gates (W2c, W2e, W5) more than about recorded speed. The measurement test is where the two methods are compared.
- **Every recorded run that reaches these zeros will change its work count.** Its outputs must not change. The pins are re-pinned with the user's approval (decision 17).
