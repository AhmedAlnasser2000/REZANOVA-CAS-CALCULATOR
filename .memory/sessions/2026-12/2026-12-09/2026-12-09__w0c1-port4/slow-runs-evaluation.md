# Equation's slow runs: evaluation of Gemini's review, and the approved plan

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

Date: 2026-12-09. Inputs: [the handoff](slow-runs-handoff.md), [Gemini's review](slow-runs-gemini-review.md), the
user's decisions of the same day, and 25 papers and book sections the user brought, read and condensed in
[slow-runs-literature.md](slow-runs-literature.md). Approved by the user on 2026-12-09 and recorded in W0C-1 PORT4's
first commit.

## Evaluation of the review

| Review point | Checked | Outcome |
| --- | --- | --- |
| §1.1 the gate after W5, before U1 | W5 changes answers (exact trig reduction) and simplifies them | **Adopted.** |
| §1.2 Rolle/Descartes counting in W4, group A as acceptance | Pólya–Szegő II, problems 75 and 77 (read) | **Adopted,** with Strzeboński's Fourier sequences as the general, proven form (2012, read). |
| §1.3 group C unparked after PARITY1, keyed on WebAssembly time | recorded times (spec §10) | **Adopted and widened by the user:** one rule, over 1 s in WebAssembly; group A returns too, its "stopped" pinned. |
| §1.4 Schanuel ruled out | Richardson 1997 Thm 5.1; Strzeboński 2012 §1, Thm 25 | **Adopted, refined:** a procedure that is always correct and whose *termination* alone depends on the conjecture is allowed; it answers "stopped" when the budget ends. |
| §2.1 a limit at ∞ does not prove a finite tail root-free | correct (eˣ − 10¹⁰⁰x² has a root near 241) | **Adopted.** |
| §2.1 Layer 2: prove \|h([m, ∞))\| < 1 by interval arithmetic | plain interval evaluation cannot bound x¹⁰⁰e⁻ˣ on an unbounded [m, ∞) | **Corrected:** limit signs from Shackell 1990 or Gruntz, constants by Richardson's test, the finite point from Strzeboński's doubling outward; scoped at W4's spec (user). Shackell gives the sign at ∞, not the point (read). |
| §2.1 Strzeboński 2008/2012 "complete on all simple-root problems" without Schanuel | not stated in the 2012 paper (read); the 2008 paper is superseded by it | **Dropped.** "Sound without Schanuel" is confirmed. |
| §2.2 the 3-way trig dispatch and the ℚ(β) check of arctan β | the L430 factorization checks out; the three bugs of a blind tan x are real | **Adopted with two corrections (user):** Chebyshev in sin(gx) only when every frequency over g is odd; the checker is complete (arcsin, arccos and arctan families, the poles, u = ±i removed over ℂ, β ∈ [−1, 1] over ℝ). |
| §2.3 profile each wave's claimed runs first | — | **Adopted** (user). |
| §2.3 WebAssembly's 2.7× is the 32-bit multiply | consistent with the other runs' 1.5–2.3× | **Adopted:** no limb micro-optimisation. |
| §2.4 L1472 by same-field reduction; Calcium's design for RootOf | Calcium §2.2, §3.3 (read) | **Adopted, scope narrowed (user):** Calcium's algebraic part only. Calcium's own answers are always proven ("heuristics" there means relation search), so this is a scope choice, not a soundness need. |
| §2.4 witness certificates only if the checker verifies them | — | **Adopted.** |
| §3 L430 over ℂ in both W2 and W5 | — | **Adopted** (user): whichever gets it answered closes it. |
| §4 eight papers added | each read, or its citation confirmed | **Adopted** except: Bini–Fiorentino 2000 cited, to read at W4's spec; Strzeboński–Tsigaridas ISSAC 2012 cited (the long version read covers multiple extensions in §6); van der Hoeven LNM 1888 background only. |

## The approved plan

### The 13 parked runs (recorded 2026-12-08: TypeScript / native / WebAssembly)
- **Group A, unanswered ("stopped"):** L473 and L474 (eˣ = x² + 2), L1008 (|x² + 1| = |eˣ|); 0.4–0.5 s in WebAssembly.
- **Group B, slow:** L430 over ℂ (29.5 / 20.9 / 56.1 s, stopped), L1472 (4.8 / 1.7 / 3.4 s), L430 over ℝ (1.8 / 1.1 / 1.8 s).
- **Group C, no longer slow in Rust:** E7 over ℂ, L76, L1122, L1313, L1467, L927 and L966 over ℂ; 0.17–0.93 s in WebAssembly.

### Decided (user, 2026-12-09)
1. **Parking:** all 13 stay parked through PARITY1. After it, one rule keyed on the recorded WebAssembly time: only runs over
   1 s stay parked (L430 over ℂ, L430 over ℝ, L1472). Group A returns with its "stopped" result pinned; group C returns.
2. **PORT4's own slow runs:** recorded once, then parked under the same rule.
3. **W1:** enters the parked runs from their recorded numbers without running them; group A is graded "gap".
4. **Profiling:** W2, W3, W4 and W5 each profile the runs they claim at their start (our work meter by module plus a sampling
   profiler), and record the breakdown in that wave's records.
5. **Ownership:**
   - W2: the exact zero test (instead of refining to Liouville's bound) and number-field factoring. Claims L430 over ℂ.
   - W3: one RootOf design, same-field arithmetic in ℚ(α), witness certificates. Claims L1472.
   - W4: ball arithmetic, centred and slope forms, interval Newton, composed sums, certified complex roots, Rolle/Fourier tails.
     Claims group A (L473, L474 and L1008 are its acceptance cases), the complex runs and group C.
   - W5: the 3-way trig dispatch and the full simplifier. Claims L430 over ℝ and ℂ.
   - L430 over ℂ is claimed by both W2 and W5; whichever gets it answered closes it.
6. **The dedicated gate:** after W5, before U1. It profiles what is still parked, labels each cause (poor optimisation, missing
   machinery or broken logic), fixes leftovers, returns fixed runs to the ordinary lanes and names an owner for anything left.
7. **Schanuel's conjecture:** never assumed. Sound procedures whose termination depends on it are allowed; when the budget
   ends the answer is "stopped".
8. **Layer 2 (dominance at ±∞):** scoped when W4's spec is written; not an acceptance requirement.
9. **Corrections to Gemini's review, accepted:**
   - Chebyshev in sin(gx) only when every frequency divided by g is odd; otherwise u = tan(gx/2).
   - W5's checker is complete: arctan, arcsin and arccos families, the poles x = (π + 2kπ)/g, u = ±i removed over ℂ, and
     β ∈ [−1, 1] over ℝ; checking only that each family satisfies the equation is not enough.
   - W3 takes only Calcium's algebraic part: the fast ball check with an exact fallback in ℚ(α).
10. **Recording:** in PORT4's first commit.

### Adopted from Gemini's review (unchanged)
- W5's 3-way exact trig dispatch: Chebyshev for pure-cosine and odd pure-sine polynomials; u = tan(gx/2) for real-coefficient
  ones, with the poles checked and, over ℂ, gcd(P(u), u² + 1) divided out; t = e^{igz} (t = 0 filtered) for complex
  coefficients. Values like sin(m·arctan β) are checked algebraically in ℚ(β), never through numeric complex logs.
- Witness certificates replace re-proving only if the checker verifies the certificate itself, never a solver flag.
- WebAssembly's 2.7× on L430 over ℂ is the 32-bit multiply; no limb micro-optimisation, the algorithmic fixes remove it.

### What the literature settled
1. **Schanuel:** Richardson 1997 (Thm 5.1) and Strzeboński 2012 answer correctly without the conjecture; only termination
   depends on it. Gemini's "complete on simple roots" is not claimed by either source and is dropped.
2. **W4's tails, Layer 1:** Strzeboński's Fourier sequences, with Pólya–Szegő II, Part V, problems 75 and 77 for counting
   the zeros of exponential sums. A tail closes with no limit at all once every function in the chain has the same sign at a
   point c; group A closes at c = 2 (eˣ − x² − 2 and its first three derivatives are positive there).
3. **W4's tails, Layer 2 (when the chain keeps sign changes at ∞):** the signs of the limits by Shackell 1990 or Gruntz 1996,
   constants decided by Richardson's zero test ("stopped" if it does not finish); the finite point comes from Strzeboński's
   doubling outward. This replaces Gemini's "|h| < 1 by interval arithmetic". Shackell gives the sign at ∞, not the point.
4. **W4's numbers:** Arb-style balls for narrow values (Arb's own paper says balls are not for wide ranges); for wide ranges,
   Neumaier's centred and slope forms (below).
5. **W4's complex roots:** MPSolve's approach for all roots (Aberth, precision raised only for clusters, counts certified by
   Gerschgorin disks); Pellet/Graeffe counting (Becker et al.) for local questions, clusters and approximate coefficients.
   Ccluster's own authors report MPSolve faster for all roots.
6. **W4's real roots:** ANewDsc instead of our Vincent–Collins–Akritas isolator; its heuristics choose only speed (the spec
   says so). Kerber–Sagraloff for the decimals of algebraic roots in balls.
7. **W2 and W3:** for polynomials with algebraic coefficients, choose by profile between the norm route and working directly
   on approximated coefficients; Strzeboński–Tsigaridas show the direct route wins as the extension degree grows.
8. **W3's RootOf:** Calcium-style ball check with an exact ℚ(α) fallback, multiple extensions (Strzeboński–Tsigaridas, the
   bivariate RUR report); Calcium confirms factoring dominates resultant arithmetic; Las Vegas steps only with a fixed seed.
   Calcium's own answers are always proven ("heuristics" there means relation search), so taking only its algebraic part is
   a scope choice, not a soundness need.
9. **For later:** Richardson's general zero test needs Wu's characteristic sets, which are not in the plan (a W4/W5 decision).

### What the last two sources add (Neumaier §2.3, §5.1–5.2; Bostan–Flajolet–Salvy–Schost 2006)
10. **Range enclosures (W4; Neumaier §2.3):** our `range_of` is plain interval evaluation, which overestimates in proportion
    to the width. W4 adds one recursive pass over the expression graph that carries value, range and slope together (the
    inclusion algebra; slopes for exp, ln, sin, cos, tan, √, powers and |·| are given), with slope and bicentred forms: the
    overestimate shrinks with the square of the width, and the range is exact where the derivative keeps one sign. The same
    pass gives a computable bound on its own overestimate. Neumaier warns that how f′ is written changes the enclosure
    "drastically", so the slope algebra is preferred over evaluating a symbolic derivative on intervals.
11. **Isolated zeros (W4; Neumaier §5.1–5.2):**
    - Interval Newton (in one variable it equals Hansen–Sengupta) proves existence and uniqueness in one test,
      N(x) ⊆ int(x), and absence by an empty intersection. Today `certify_isolated` bisects until the derivative's range
      excludes 0 on every piece, and the decimals are narrowed by bisection.
    - A point Newton guess followed by the interval step converges quadratically: about 5 steps for 6 decimals instead of
      about 20 halvings. Group C's real runs and L430 over ℝ are where this should show (profile first).
    - Rules for W4's spec: the guess (floats or rationals) only chooses the point and the interval step proves; with balls,
      f at the guess is evaluated as a thin ball with outward rounding (otherwise, the book warns, a solution can vanish).
    - Changing the narrowing changes the isolating intervals written into answers, so W4 re-pins those vectors.
    - Systems: PORT4 ports our Krawczyk as is (its midpoint and C ≈ (mid J)⁻¹ are already the optimal choices, Thm 5.1.9);
      W4 may upgrade to Hansen–Sengupta (always at least as sharp), slope matrices and the combined Newton step.
12. **Composed sums (W4 as planned; BFSS 2006):** near-linear in field operations through power sums. For exact Re/Im the
    polynomial of sums of two distinct roots has degree d(d − 1)/2: 66 instead of 144 for L430 over ℂ, built faster.
    Factoring it stays (W2), and W5's tan(gx/2) route avoids it altogether. Graeffe polynomials for Pellet counting are
    composed products. W3's exact fallback for numbers in different fields uses the same operations. It is not the fix for
    L1472 (W3's same-field reduction is).

### The literature baseline
- **Core, read and confirmed:**
  - W2–W3: A. Strzeboński, E. P. Tsigaridas, "Univariate real root isolation in an extension field", arXiv:1101.4369
    (J. Symbolic Comput. 92 (2019) 31–51); F. Johansson, "Calcium", arXiv:2011.01728 (2020); Y. Bouzidi et al., "Improved
    algorithms for solving bivariate systems via Rational Univariate Representations", hal-01114767 (2015).
  - W4 numbers: F. Johansson, "Arb", IEEE Trans. Comput. 66(8) (2017) 1281–1292; A. Neumaier, *Interval Methods for Systems of
    Equations*, CUP 1990, §2.3 and §5.1–5.2; M. Kerber, M. Sagraloff, "Efficient real root approximation", ISSAC 2011;
    A. Kobel, F. Rouillier, M. Sagraloff, "Computing real roots of real polynomials … and now for real!", ISSAC 2016.
  - W4 complex roots: D. A. Bini, L. Robol, J. Comput. Appl. Math. 272 (2014) 276–292; R. Becker, M. Sagraloff, V. Sharma,
    C. Yap, J. Symbolic Comput. 86 (2018) 51–96; R. Becker, M. Sagraloff, V. Sharma, J. Xu, C. Yap, ISSAC 2016, 71–78;
    R. Imbach, V. Y. Pan, C. Yap, ICMS 2018 (Ccluster); A. Bostan, P. Flajolet, B. Salvy, É. Schost, J. Symbolic Comput.
    41(1) (2006) 1–29.
  - W4 tails and zero tests: G. Pólya, G. Szegő, *Problems and Theorems in Analysis II*, Part V, ch. 1, problems 75 and 77;
    A. Strzeboński, J. Symbolic Comput. 47 (2012) 282–314; J. Shackell, J. Symbolic Comput. 10 (1990) 611–632; B. Salvy,
    D. Richardson, J. Shackell, J. van der Hoeven, "Asymptotic expansions of exp-log functions", ISSAC '96, 309–313;
    D. Richardson, "How to recognize zero", J. Symbolic Comput. 24(6) (1997) 627–645.
- **Cited, to read when W4's spec is written:** D. Gruntz, PhD thesis, ETH Zürich, 1996 (Layer 2); D. A. Bini, G. Fiorentino,
  Numer. Algorithms 23 (2000) 127–173 (if the MPSolve route is chosen); A. Strzeboński, E. P. Tsigaridas, ISSAC 2012 (multiple
  extensions; the arXiv long version covers them in §6); J. Shackell, *Symbolic Asymptotics*, Springer, 2004.
- **Background only:** Aschenbrenner, van den Dries, van der Hoeven, maximal Hardy fields (arXiv:2408.05232); van der Hoeven,
  *Transseries and Real Differential Algebra*, LNM 1888; Bürgisser, Ergür, Tonelli-Cueto, random fewnomials.
- **Dropped:** Khovanskii, *Fewnomials*; Alvandi, Kazemi, Moreno Maza, ISSAC 2016 (multivariate limits); Bostan, Gaudry,
  Schost 2007 (a different paper); Strzeboński ISSAC 2008 (superseded by the 2012 paper, per its abstract).
