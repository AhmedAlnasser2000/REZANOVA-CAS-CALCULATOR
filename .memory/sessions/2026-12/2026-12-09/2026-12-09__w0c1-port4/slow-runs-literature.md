# Equation's slow runs: the literature, condensed

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-09. The user brought each source as a PDF; each was converted to text or read from page images, and
only the parts named were read. Citations were checked against the source itself. "Read" means the named parts;
nothing here is quoted beyond a few words. Status: **core** (in the baseline), **cited** (to read when its wave's
specification is written), **background**, or **dropped**. The plan that uses them is
[slow-runs-evaluation.md](slow-runs-evaluation.md).

## Tails at ±∞ and zero tests (W4, group A)

- **G. Pólya, G. Szegő, *Problems and Theorems in Analysis II*, Part V, ch. 1, problems 75 and 77** (Springer, ISBN
  978-3-642-61905-2). Core. Problem 75: Σ Pᵢ(x)e^{aᵢx} with Pᵢ of degree mᵢ − 1 has at most Σ mᵢ − 1 real zeros
  (eˣ − x² − 2: at most 3). Problem 77 (Laguerre): for Σ aₖe^{λₖx}, sign changes minus real zeros is a non-negative
  even number; the proof divides by e^{λx} and differentiates. The root count half of W4's Layer 1.
- **A. Strzeboński, "Real root isolation for exp–log–arctan functions", J. Symbolic Comput. 47 (2012) 282–314,
  doi 10.1016/j.jsc.2011.11.004.** Core. Read §1, §2 (Def. 10, Prop. 11, Thm 13), Thm 25, Algorithms 44–45.
  - Weak Fourier sequences give Budan–Fourier counts; an algorithm builds one for any exp–log–arctan function.
  - Tails: limit signs (Gruntz) plus doubling outward until the counts agree.
  - A tail closes with no limit once every member has the same sign at a point c: group A closes at c = 2.
  - Its answers never depend on Schanuel's conjecture; only the proof that it terminates does.
  - Not claimed: completeness on simple-root problems. Supersedes the ISSAC 2008 exp–log paper (its abstract).
- **D. Richardson, "How to recognize zero", J. Symbolic Comput. 24(6) (1997) 627–645.** Core. Read §1–2 and §5.
  - Zero recognition for elementary numbers: interval exclusion; Wu stratification with a topological-degree proof; LLL
    candidates proven before use.
  - Thm 5.1: if it terminates, its answer is correct (no conjecture); if it does not, the input is a counterexample to
    Schanuel's conjecture.
  - Needs Wu's characteristic sets, not in our plan (a W4/W5 decision).
- **J. Shackell, "Growth estimates for exp-log functions", J. Symbolic Comput. 10 (1990) 611–632.** Core (Layer 2).
  Read §1. An explicit algorithm for eventual dominance, signs at ∞ and limits, modulo a zero test for constants. It
  does **not** give the finite point beyond which a sign holds.
- **B. Salvy, D. Richardson, J. Shackell, J. van der Hoeven, "Asymptotic expansions of exp-log functions", ISSAC '96,
  309–313, doi 10.1145/236869.237089.** Core (Layer 2). Read in full. Multiseries over an asymptotic basis built on
  the fly; always yields the dominant term, given an oracle for zero-equivalence (Theorem 1 is conditional on it).
- **D. Gruntz, *On Computing Limits in a Symbolic Manipulation System*, PhD thesis, ETH Zürich, 1996.** Cited (Layer 2;
  citation confirmed through the Hardy-fields paper).
- **J. Shackell, *Symbolic Asymptotics*, Springer, 2004.** Cited.
- **M. Aschenbrenner, L. van den Dries, J. van der Hoeven, "The theory of maximal Hardy fields", arXiv:2408.05232.**
  Background. Exp-log functions lie in a Hardy field, so each is eventually of one sign: a tail prover can terminate in
  principle. Oscillating kernels are outside it, matching our refusal for oscillating tails.
- **J. van der Hoeven, *Transseries and Real Differential Algebra*, Springer LNM 1888, 2006.** Background (theory; its
  effective counterparts are in the author's 1997 thesis).
- **P. Bürgisser, A. Ergür, J. Tonelli-Cueto, "On the number of real zeros of random fewnomials", arXiv:1811.09425.**
  Background. Its bounds are probabilistic; Descartes and Khovanskii are recapped as theory.
- **A. G. Khovanskii, *Fewnomials*, AMS, 1991.** Dropped (bounds exponential in the number of terms; not a
  certification tool).

## Range enclosures and certified real numerics (W4, group C, L430 over ℝ)

- **A. Neumaier, *Interval Methods for Systems of Equations*, Cambridge University Press, 1990 (ISBN
  978-0-521-33196-8), §2.3 and §5.1–5.2.** Core. Read from page images (PDF page = book page + 15).
  - **§2.3:** the mean value form's overestimate shrinks with the square of the width (Cor. 2.3.4), with a computable
    a-posteriori bound. Slope forms typically halve it. Bicentred forms give the exact range when f′ keeps its sign.
  - **§2.3, inclusion algebras:** one recursive pass computes value, range and slope, with slopes given for exp, ln,
    sin, cos, tan, √, powers and |·|. How f′ is written changes the enclosure "drastically".
  - **§5.1:** the Newton, Krawczyk and Hansen–Sengupta operators (H ⊆ K). Inclusion in the interior proves exactly one
    zero; an empty intersection proves none. The midpoint and C = (mid A)⁻¹ are Krawczyk's optimal choices (Thm 5.1.9).
  - **§5.2:**
    - nested iterations;
    - the warning to evaluate F(x̃) with outward rounding;
    - the algorithm: a point Newton guess, then the interval step;
    - quadratic convergence with a Newton point (Thm 5.2.14, 5.2.15).
- **F. Johansson, "Arb: efficient arbitrary-precision midpoint-radius interval arithmetic", IEEE Trans. Comput. 66(8)
  (2017) 1281–1292, doi 10.1109/TC.2017.2690633.** Core. Read §1–3.
  - Balls: a full-precision midpoint and a 30-bit radius rounded upward. That is about (1 + ε)× plain floats, and about
    half the cost of endpoint intervals.
  - Predicates are three-valued.
  - Meant for narrow values: wide ranges need centred or Taylor forms.
  - Blueprint only (Arb itself uses GMP, MPFR and FLINT).
- **M. Kerber, M. Sagraloff, "Efficient real root approximation", ISSAC 2011.** Core. Read abstract and introduction.
  Quadratic interval refinement (Abbott's QIR) with approximate coefficients and adaptive precision: the ball version
  of our SIGNREFINE1, for algebraic roots.
- **A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials … and now for real!", ISSAC 2016,
  doi 10.1145/2930889.2930937.** Core. ANewDsc: Descartes tests, Newton steps toward clusters, approximate arithmetic;
  its heuristics choose only speed and fall back to the proven model.

## Complex roots (W4, the complex runs, L430 over ℂ)

- **D. A. Bini, L. Robol, "Solving secular and polynomial equations: a multiprecision algorithm", J. Comput. Appl.
  Math. 272 (2014) 276–292, doi 10.1016/j.cam.2013.04.037.** Core. Read in full.
  - MPSolve: Aberth iteration on a secular form, with precision doubled only for unresolved clusters.
  - Certified counts from Gerschgorin disks, which are rigorous only with outward rounding.
- **R. Becker, M. Sagraloff, V. Sharma, C. Yap, "A near-optimal subdivision algorithm for complex root isolation based
  on the Pellet test and Newton iteration", J. Symbolic Comput. 86 (2018) 51–96 (arXiv:1509.06231).** Core.
  - Pellet's test after Graeffe iterations returns a proven root count or "no information".
  - Works from approximate coefficients; needs square-free input.
- **R. Becker, M. Sagraloff, V. Sharma, J. Xu, C. Yap, "Complexity analysis of root clustering for a complex
  polynomial", ISSAC 2016, 71–78, doi 10.1145/2930889.2930939.** Core. Local clustering; square-free input not needed.
- **R. Imbach, V. Y. Pan, C. Yap, "Implementation of a near-optimal complex root clustering algorithm" (Ccluster), ICMS
  2018, arXiv:1806.10584.** Core. Its authors report MPSolve faster for all roots; Ccluster for local questions.
- **D. A. Bini, G. Fiorentino, "Design, analysis, and implementation of a multiprecision polynomial rootfinder",
  Numer. Algorithms 23 (2000) 127–173.** Cited (if W4 takes the MPSolve route).
- **A. Bostan, P. Flajolet, B. Salvy, É. Schost, "Fast computation of special resultants", J. Symbolic Comput. 41(1)
  (2006) 1–29, doi 10.1016/j.jsc.2005.07.001.** Core. Read abstract, §1 (Thm 1), §5.
  - Composed sums and products through power sums: O(M(D)) field operations in characteristic 0.
  - §5, the sums of two distinct roots: degree d(d − 1)/2. For exact Re and Im this is 66 instead of 144 for L430 over
    ℂ; factoring stays.
  - Graeffe polynomials are composed products.

## Algebraic numbers and RootOf (W2, W3)

- **F. Johansson, "Calcium: computing in exact real and complex fields", arXiv:2011.01728 (2020).** Core. Read §2.2,
  §2.3 headings, §3.3.
  - The zero test: reduction ideal, then ball exclusion, then searched relations proven before use; otherwise
    "Unknown".
  - Algebraic numbers: minimal polynomial plus an isolating ball. Factoring "nearly always dominates" resultant
    arithmetic.
  - We take the algebraic part only (user).
- **A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in an extension field", arXiv:1101.4369 (J.
  Symbolic Comput. 92 (2019) 31–51).** Core.
  - The norm route against working directly on approximated coefficients: the direct route wins as the extension
    degree grows.
  - §6: multiple extensions.
- **A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in multiple extension fields", ISSAC 2012.**
  Cited.
- **Y. Bouzidi, S. Lazard, G. Moroz, M. Pouget, F. Rouillier, M. Sagraloff, "Improved algorithms for solving
  bivariate systems via Rational Univariate Representations", Inria report hal-01114767 (2015).** Core (W3, systems).
  - Separating forms, RURs and certified isolation of all complex solutions.
  - Its Las Vegas steps need a fixed seed to stay reproducible.

## Dropped as not on the list

- **A. Bostan, P. Gaudry, É. Schost, SIAM J. Comput. 36(6) (2007) 1777–1806** (linear recurrences; a different paper
  from the composed sums one).
- **P. Alvandi, M. Kazemi, M. Moreno Maza, "Computing limits of real multivariate rational functions", ISSAC 2016**
  (not univariate tails).
- **Pólya–Szegő volume I** (the wrong volume; the material is in volume II).
