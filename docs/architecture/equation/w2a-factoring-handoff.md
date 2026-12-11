# Factoring over ℤ with LLL and van Hoeij's recombination — handoff for review (W2a)

Date: 2026-12-11. Status: **planned, not built; shared for review before any code.** This handoff is written for an outside reviewer who has not seen the repository. We ask for suggestions, risks and better alternatives where they are relevant (§7). Please give real, checked citations, and say plainly when you are not sure.

## 1. Context

REZANOVA is an open-source mathematics workbench (MIT licence): React and TypeScript in the browser, and the same page inside a Tauri desktop shell.
- **Equation** is the universal solver. It decides equations, inequalities and systems over ℝ and ℂ, with parameters.
- **Its exact engine is in Rust** (`crates/rezanova-equation`). It runs compiled to WebAssembly in a Web Worker on web and desktop, and natively in tests. Its big integers are our own crate (`rezanova-bigint`): 64-bit digits natively, 32-bit digits in WebAssembly.
- **Phase 2** of the roadmap adds the machinery the solver lacks, in waves W1–W6. W1 (housekeeping and a 344-case benchmark with hand-derived answers) is complete. **W2 is "the algebra and CAD speed spine".**

**Every answer is graded on a ladder,** strongest first:
1. an exact answer, verified;
2. a proof of impossibility;
3. an exact representation (a root of a polynomial, `RootOf`);
4. a certified numeric answer;
5. a typed refusal, or a stop on the work budget;
6. anything wrong, always a failure.

**Ground rules (decided by the project owner; please design within them):**
1. **Exact only.** Which algorithm runs may change speed, never a result.
2. **Deterministic and identical everywhere:** the same output, and the same work count, natively and in WebAssembly, with 64-bit and 32-bit digits. No hardware floating point may influence a result. Fixed seeds only.
3. **Our own code only.** No outside crates or libraries, not even in tests. Other systems (PARI/GP, Giac, SymPy, Maxima) are run as separate programs for cross-checks and never decide anything.
4. **A deterministic work budget, not time.** Every step charges a context (`Ctx`). The page's budget is 2·10¹⁰ units. A run that exhausts it ends with a typed "stopped", never a partial or guessed answer.
5. **No heuristic decides an answer.** Heuristics may choose only speed. Every result is proven or checked exactly.
6. **Schanuel's conjecture is never assumed.**
7. **Time is measured and published, never a grade or a limit.**

## 2. Today's factoring over ℚ

`crates/rezanova-equation/src/core/algebra/factor.rs` (ported from the old TypeScript engine, byte for byte):
1. **Square-free decomposition** over ℚ by Yun's algorithm, checked (`square_free.rs`).
2. **For each square-free part, the primitive integer polynomial f of degree n,** then:
   - **The prime:** word primes below 2²⁶, taken in descending order. Three suitable primes are sampled (p ∤ lc(f), f square-free mod p), and the one with the fewest modular factors (counted by distinct-degree factorization) is kept. If one gives a single factor, f is irreducible and the search stops.
   - **Modular factoring:** distinct-degree factorization, then Cantor–Zassenhaus equal-degree splitting with a fixed seeded generator (`finite_field.rs`).
   - **Hensel lifting:** multifactor lifting through a balanced factor tree (`hensel.rs`), to the smallest p^(2^j) above 2·|lc(f)|·B, where B = 2ⁿ·(⌊‖f‖₂⌋ + 1) is a Mignotte-type bound.
   - **Recombination:** Zassenhaus's subset search. Subsets of the r lifted factors are tried by increasing size, up to half the remaining pool. Each candidate is the leading-coefficient-adjusted product in symmetric representation, filtered by the constant-term divisibility test and then tried by exact division. Factors found leave the pool. Each subset charges one work unit, besides its arithmetic.
3. **The result is multiplied back and compared exactly** (`verify_factorization`). Factors are sorted by multiplicity, then by degree.

Thirteen modules call this factoring: algebraic-number arithmetic and `RootOf`, the univariate and number-field decisions, generators, parameter cells, unit-circle and root identities, and zero-dimensional systems and their verifier. Gröbner bases are Buchberger's over ℚ; there is no multivariate factoring yet.

**Where it hurts, measured (2026-12-11).** The slow run "L430 over ℂ", sin 4x + sin 6x = 1 solved over ℂ, stops on the page's work budget of 2·10¹⁰ units. A profile of the work meter (each unit charged, by the source file of its caller) gives:

| What | Work | Share of the run |
| --- | --- | --- |
| All 51 factorizations over ℤ | 1.76·10¹⁰ | 88% |
| One polynomial of degree 400 with r = 70 modular factors: Zassenhaus tried 11,563 subsets before the budget ran out | 1.62·10¹⁰ | 81% |
| One polynomial of degree 90 with r = 19, factored three times (30,523 subsets each) | 3 × 4.6·10⁸ | 7% |
| Polynomials of degree 40 (r = 10) and 45 (r = 11), each factored three times | about 2.8·10⁷ | 0.1% |

By the caller of each charge, 97.7% of the work is big-integer arithmetic: the meter attributes it to the arithmetic, not to the algorithm that calls it. With r = 70 the subset search cannot finish (about 2⁶⁹ subsets); this is the case van Hoeij's method is for. The repeated factorizations are a separate matter, a cache within one run.

## 3. W2 and this gate

W2's row in the roadmap:
- native factorization:
  - several variables, by a dense factorizer (Lecerf 2007 with Lecerf 2010's recombination, or Wang's EEZ) for small dense inputs and Monagan–Tuncer for sparse ones, chosen by measurement;
  - number fields, by Trager plus Belabas's relative van Hoeij;
  - LLL recombination;
- multi-modular F4 with the Gröbner walk and exact checks;
- Strzeboński's exact zero test;
- homogeneity by cases, several verifier variable orders, virtual substitution.

**Proposed gate order:**
1. W2a, the factoring base (this handoff);
2. W2b, number fields;
3. W2c, several variables;
4. W2d, multi-modular F4 with the walk;
5. W2e, CAD speed.

The order will be revisited with W2a's profile.

**Decided by the project owner for W2a (2026-12-11):**
1. **The first gate is the factoring base:** profile L430 over ℂ, then build LLL and van Hoeij's recombination for factoring in one variable over ℤ. Trager's norms and multivariate Hensel lifting both come down to this, and norms are where r is large.
2. **Both LLLs are built,** an exact integral LLL and the floating-point L², and the one that measures faster on a stress set is kept.
3. **Zassenhaus's subset search stays below a measured threshold,** and van Hoeij runs above it. Every polynomial the engine factors today would keep its path, its work count and its pinned outputs.

## 4. The draft design

New files in `crates/rezanova-equation/src/core/algebra/`:
- **`lll.rs`: an exact integral LLL.** It is fraction-free, keeps the Gram–Schmidt data as integers (de Weger; Cohen, Algorithm 2.6.7), uses δ = 3/4 or a measured δ closer to 1, and charges `Ctx`.
- **`bigfloat.rs` and `lll_float.rs`: L² (Nguyen–Stehlé).**
  - It runs on a small multiprecision float of our own: a BigInt mantissa and an exponent, rounded to nearest.
  - Its precision is the one Nguyen–Stehlé's analysis requires for the dimension.
  - No hardware floats are used, so it is the same natively and in WebAssembly.
- **`van_hoeij.rs`: the recombination.**
  - **Lattice:** built from the Hensel-lifted factors. Columns are fed in gradually (coefficients of the logarithmic derivative, as in Hart–van Hoeij–Novocin), with an LLL after each.
  - **Cutting:** the last basis vectors are dropped when their Gram–Schmidt norm exceeds the bound on the true factors' vectors. This test is made with exact rational Gram–Schmidt norms, whichever LLL ran.
  - **The partition check:** when the remaining basis (in echelon form) consists of 0/1 vectors forming a partition of the r factors, the candidate factors are rebuilt and proven by exact division. Otherwise lifting continues to a higher power of p, and more columns are fed.
  - **Budget:** every step charges `Ctx`, so a run out of budget stops as today.
- **`factor.rs`:** `recombine` runs Zassenhaus while r ≤ R (R measured) and van Hoeij above. The verification is unchanged.

**The correctness argument we intend to rely on:**
1. **The cutting step never removes a true factor.** The 0/1 vectors of the true factors lie in the lattice and are short. So a vector whose Gram–Schmidt norm exceeds the bound can be cut without losing them, provided the bound and the Gram–Schmidt norms are exact.
2. **The partition is the true factorization.** If the remaining basis is a 0/1 partition, every true factor is a union of parts. If each part's product divides f exactly, each part is a union of true factors. Together, the parts are exactly the true factors, so each found factor is irreducible.
3. **LLL only finds a short basis.** Its quality affects speed, never the result.

**Tests planned:**
- **A stress set whose factorizations are known by construction:** products of polynomials proven irreducible (cyclotomics, Swinnerton-Dyer polynomials S₃–S₆, Eisenstein polynomials).
  - Zassenhaus and van Hoeij are compared where both finish (r up to about 16).
  - van Hoeij runs alone above that: S₆ has degree 64 and at least 32 modular factors for every prime, since each √pᵢ lies in F_{p²}.
- **Exact checks of LLL's output:** size reduction, the Lovász condition, and that both LLLs give bases of the same lattice.
- **The same digests natively and in WebAssembly.**
- **Every recorded result of the engine unchanged** (5,695 response vectors and a pinned total of work).

## 5. What we already know we will need later (context only)

- **W2b, number fields:** Trager's norm method and Belabas's relative van Hoeij. W2a's lattice and recombination should be reusable there.
- **W2c, several variables:** Hensel lifting in several variables needs univariate factoring at a good evaluation point.
- **W4:** composed sums (Bostan–Flajolet–Salvy–Schost) will build some of these polynomials smaller and faster. Factoring them stays W2's.

## 6. Out of scope for this review

- Number fields, several variables, F4 and CAD speed (later W2 gates). Comments are welcome only where they change W2a's design.
- Any outside library or code, including FLINT's, NTL's or PARI's. Their published descriptions and papers are welcome.
- Any heuristic that would decide an answer, and timing limits.

## 7. Questions

Q1. **Which van Hoeij variant?** van Hoeij 2002 (traces of powers of roots), or Hart–van Hoeij–Novocin 2011 (gradual feeding of the coefficients of the logarithmic derivative, with their bounds)? What lifting schedule, and when should a partition be tested early, before full precision?

Q2. **Is the correctness argument in §4 complete?** In particular: the leading coefficient when lc(f) ≠ 1; the exact bound on the true factors' vectors once the columns are scaled; and whether the final reconstruction needs the full Mignotte precision or can stop earlier with exact division as the proof.

Q3. **L²:** what precision makes Nguyen–Stehlé's L² provable on these lattices (dimension about r plus the number of columns, small entries)? Is a multiprecision float built on our BigInt the right base, or is there a better exact-friendly alternative?

Q4. **The exact LLL:** for lattices with small entries and dimension up to about 100, which integral variant is the best choice: de Weger's, Cohen's Algorithm 2.6.7, or another (for example one with early size reduction or deep insertions)?

Q5. **The threshold:** should the switch be set on r, or on the predicted number of subsets? Which cheap steps would keep r small or prove irreducibility early:
- sampling more primes;
- intersecting the possible-degree sets across primes (Musser 1978);
- shortcuts for binomials, cyclotomic factors, or polynomials in xᵏ?

Q6. **A stress set from the literature:** which polynomials do published factoring benchmarks use (the papers above, Novocin's thesis, FLINT's or Magma's papers)? Please give exact definitions or sources, so that we can derive their factorizations independently.

Q7. **Pitfalls reported in the literature** for implementations of van Hoeij's method (FLINT, NTL, PARI, Magma), as papers or documented descriptions, never code. Examples: bad primes, precision loss, very unbalanced factor degrees, large leading coefficients.

Q8. **W2b:** what should W2a provide so that Belabas's relative van Hoeij can reuse it? Should anything move between W2a and the later W2 gates?

Q9. **Anything we missed** that a careful implementer of this machinery would add to W2a, within the rules of §1.

## 8. How to answer

- Number your answers by question (Q1–Q9), plus any additional points.
- Give real, checked citations: authors, title, venue, year, and a DOI or arXiv number.
- Say plainly when you are not sure, and separate what a source states from your own recommendation.

## 9. References we already use (please correct any that are wrong)

- H. Zassenhaus. On Hensel factorization, I. *J. Number Theory* 1 (1969) 291–311.
- D. G. Cantor, H. Zassenhaus. A new algorithm for factoring polynomials over finite fields. *Math. Comp.* 36 (1981) 587–592.
- M. Mignotte. An inequality about factors of polynomials. *Math. Comp.* 28 (1974) 1153–1157.
- A. K. Lenstra, H. W. Lenstra Jr., L. Lovász. Factoring polynomials with rational coefficients. *Math. Ann.* 261 (1982) 515–534.
- B. M. M. de Weger. Solving exponential Diophantine equations using lattice basis reduction algorithms. *J. Number Theory* 26 (1987) 325–367.
- H. Cohen. *A Course in Computational Algebraic Number Theory.* GTM 138, Springer, 1993, §2.6.
- D. R. Musser. On the efficiency of a polynomial irreducibility test. *J. ACM* 25 (1978) 271–282.
- M. van Hoeij. Factoring polynomials and the knapsack problem. *J. Number Theory* 95 (2002) 167–189.
- K. Belabas. A relative van Hoeij algorithm over number fields. *J. Symbolic Comput.* 37 (2004) 641–668.
- P. Q. Nguyen, D. Stehlé. An LLL algorithm with quadratic complexity. *SIAM J. Comput.* 39(3) (2009) 874–903.
- M. van Hoeij, A. Novocin. Gradual sub-lattice reduction and a new complexity for factoring polynomials. LATIN 2010; *Algorithmica* 63 (2012).
- W. Hart, M. van Hoeij, A. Novocin. Practical polynomial factoring in polynomial time. ISSAC 2011, 163–170.
- D. E. Knuth. *The Art of Computer Programming,* vol. 2, §4.6.2 (Swinnerton-Dyer polynomials as a hard case for Zassenhaus).
