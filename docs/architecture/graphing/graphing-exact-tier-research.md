# Graphing Research Record: the Exact Tier and the Finishing Rule

Date: 2026-12-04. Status: **record of what was read and what it supports.** It backs the [Graphing roadmap](graphing-roadmap.md) and the [outcome ladder](graphing-outcome-ladder.md). The working notes (about 800 lines, with more page references) stay outside the repository; this is their condensed, corrected form.

## 1. How the reading was done

- **23 papers, read in full** (605 pages) on 2026-12-04. Page numbers below refer to the versions listed in §8.
- **An outside review** (Gemini) of the resulting proposal, and **all 14 sources it supplied**, read in full on the same day (§5). The reviewer had read abstracts and excerpts only and had not seen the repository, so each claim was checked against its source.
- **Two live checks** on 2026-12-04: CORE-MATH's worst-case page and the CurveTopology.jl documentation.
- **Rules:** a paper counts only when read in full; a statement taken from a paper carries its page; an inference of ours is labelled as ours.
- **We have measured nothing ourselves.** Every timing below is a paper's own.

## 2. What the papers agree on

1. **Two kinds of input, two kinds of "finished".**
   - *Exact classes*, where the complete answer is computable and the method ends on its own:
     - polynomial curves F(x, y) = 0 with rational coefficients, including singular points, isolated points, tangencies and vertical asymptotes (4, 6, 11);
     - one-variable functions built from exp, log, arctan and algebra, with repeated roots (C, D);
     - one-variable polynomials in x, sin x and cos x, including infinitely many roots as periodic families (13).
   - *Everything else*, where no method ends on its own at a singular point or a repeated root:
     - Tupper's loop runs "while" undecided pixels remain (A §9), and "no fixed algorithm can produce correct black and white graphs of arbitrary formulae" (A §4);
     - real root isolation by subdivision terminates only without multiple roots, unless a resolution rule is added (16 p. 6);
     - "the certification of solutions of over-determined systems is theoretically out of reach of numerical methods in the general case" (7 p. 4).
2. **Outside the exact classes, correctness is resolution-based.** An algorithm takes a resolution ε and must be correct for every ε; its tests are conservative and convergent and may answer "indeterminate" (16 pp. 2–5). A threshold test `|D| < ε` is called unjustified "ε-tweaking" (16 p. 2). Tupper's three pixel states never produce a wrong picture (A §16).
3. **No practical certified purely numerical method exists for general singular curves** (7 p. 5; 8; 9; 12; 15 p. 3; 16 p. 4). The complete methods combine exact algebra with certified numerics (6).
4. **Fixed double precision cannot finish.** Every complete method raises precision in rounds: from 63 bits, doubling (2 p. 8); up to 2048 bits (6 §3.2.2); proof boxes of diameter 10⁻¹⁷ to 10⁻²¹ (7 Table 3, p. 19); rounds 1, 2, 4, … (11 Remark 3).
5. **The hard part is the special vertical line:** a one-variable polynomial that is not square-free and whose coefficients are algebraic numbers known only approximately (11 p. 3; 6: "the most time-consuming part").
6. **Plain numerics fail silently.** A double-precision projection method gave 21 wrong answers with no warning; marching-squares tracing was wrong on 43 of 72 line arrangements (10 §7.4, SM2.1). The same paper's exact reference method lost a root on an interval endpoint (10 p. 41). A test referee must be exact, and exact code needs the same care.
7. **Root clustering** proves "exactly k roots in this disc, counted with multiplicity" by a Pellet-type test, also for analytic functions. It cannot tell a k-fold root from k close roots (B; 16 p. 13).

## 3. What each paper is used for

| # | Paper | Verdict | Why |
| --- | --- | --- | --- |
| A | Tupper 2001 | use | pixel states and the never-wrong rule, for all input |
| 16 | Yap 2019 | use | definitions: soft predicate, resolution-exact, precision tied to the box |
| B | Yap–Sagraloff–Sharma 2013 | use | proved root counts for analytic functions |
| 1, 2 | Sagraloff–Mehlhorn; Kobel–Rouillier–Sagraloff | use | Descartes with a Newton step; gain only on clustered roots (a tree of 33,500 nodes becomes 47 on a Mignotte polynomial, 2 p. 13); square-free input needed; multiplicity of a cluster never certified (1 p. 6) |
| 3 | Ergür–Tonelli-Cueto–Tsigaridas 2025 | use | Descartes over Sturm: expected Õ(d² + dτ) against Õ(d²τ); Sturm "slower … by several orders of magnitude, almost always" (pp. 4, 19, 22) |
| 4, 6 | Bisolve; GeoTop | use | two curves; one curve. Symbolic work limited to resultants and gcds, no change of coordinates. Times in C++ with GPU resultants, 2012 hardware: degree 6 in 0.14–0.98 s, degree 15 in 0.9–13 s (6 Table D.7) |
| 11 | Diatta et al. 2021 | use | no shear; vertical asymptotes directly; branches counted from a box boundary; the undecidable corner cases do not change the answer (Prop. 23) |
| C, D | Strzeboński 2008, 2012 | use | the exp–log–arctan class. Answers do not depend on Schanuel's conjecture; only termination of the sign test does (D) |
| 13 | Chen et al. 2023 | use, heavier | the x, sin x, cos x class. As written it needs irreducible factors of a two-variable polynomial (Algorithm 4 line 5; Algorithm 5's input; p. 29) |
| F | Brisebarre et al. 2025 | use, corrected | what correct rounding promises. Its statement on sin, cos, tan is out of date (§6, item 1) |
| 12 | Burr–Byrd–Lee 2025 | lead | certified tracking of smooth arcs and transverse crossings |
| 15 | Liang–Mourrain–Pavone 2008 | lead | Bernstein sign test for polynomial cells; "we do not certify the topology at singular points" (p. 3) |
| 7 | Imbach–Moroz–Pouget 2015 | lead | curves that are a resultant or discriminant; nodes and ordinary cusps only |
| 8 | Krait et al. 2019 | lead | projections of smooth space curves; an extended abstract |
| 9 | Chen–Wu–Feng 2019 | lead | a drawing ε-close to the curve; natural clusters of singular points |
| 17 | Moroz 2021 | lead | very high degree at machine precision; its acceptance test runs in plain doubles (our reading of the listing) |
| 10 | Deng 2026 | lead, two ideas | "no event, no change" along a parameter; a coefficient test. The method itself: smooth curves only, nothing certified (pp. 1, 23) |
| 5 | Bouzidi et al. 2013 (RUR) | candidate | its authors call that version "more of a theoretical than a practical interest" (p. 25); the 2016 form is now in use (§5, G8) |
| 14 | Hart–van Hoeij–Novocin 2011 | not used | falls back to Zassenhaus at ten or fewer modular factors |
| E | Massri (preprint) | lead | theory only, no implementation; to be tested, not excluded |

## 4. Tools examined

- **Graphest** 1.9.1 (source read): ends when every pixel is decided, with a depth floor, a memory limit and an optional timeout; depends on MPFR and FLINT/Arb.
- **GrafEq** (manual read): end states "precision is exhausted" and "subdivisions are exhausted"; a Halt command.
- **CurveTopology.jl** (method page and documentation read, built 18 November 2026): §5, G1.

## 5. The outside review and its sources

### 5.1 What its sources say

| # | Source | Read | What it establishes |
| --- | --- | --- | --- |
| G1 | CurveTopology.jl, method page and documentation | in full | Implements the no-shear line of paper 11 on the C library LACE. The resultant is split into generic factors, where the special point comes from a rational formula, and non-generic ones, handled with "the RUR of {P, ∂P/∂Y}". Roots on the special lines are counted by Sturm–Habicht sequences. It does **not** use paper 11's box counting. "No complexity analysis"; no benchmark. "The points of the regular fibres are exact to the pixel, the segments joining them are not certified." Refines to 1/16 of a pixel. |
| G2 | Katsamaki, Rouillier, arXiv 2611.15307 | 6 pp. | A guide for control engineers, not a curve-topology paper. LACE is "built on GMP, MPFR and MPFI". A worked precision ladder (53 bits decide 4 of 10 signs, 212 bits decide all). |
| G3 | Katsamaki, Rouillier, Tsigaridas, Zafeirakopoulos, PTOPO, JSC 2022 | 30 pp. | Exact topology of rational parametric curves in parameter space, without an implicit equation. Finds its special parameters by the RUR of a two-variable system (pp. 4, 13–16). "An isolated point on a real curve can only occur for complex values of the parameter" (p. 12); such points are part of its curve. Arcs are drawn "by sampling". Maple implementation. |
| G4 | Keeter, Fidget slides, 2024 | all | A tape is shortened per region by recording one choice per `min`/`max` clause. The fast path is a JIT in hand-written assembly; the interpreter was about 2.6 times slower in its own table. |
| G5 | Imbach, Pan, Yap, Ccluster, 2018 | 9 pp. | Subdivision root clustering, "based on the arb library". Wins when roots in a small box are wanted; for all roots "MPSolve remains unchallenged" (100–200 times faster). |
| G6 | Becker, Sagraloff, Sharma, Xu, Yap, arXiv 2105.05183 | 39 pp. | Local root clustering with approximate coefficients; no square-free requirement; halting proved. |
| G7 | Sagraloff, Mehlhorn, arXiv 1308.4088 v1 | identified | An earlier version of paper 1. |
| G8 | Bouzidi, Lazard, Moroz, Pouget, Rouillier, Sagraloff, J. Complexity 2016 | 49 pp. | Two-variable systems by RUR in Õ_B(d⁶ + d⁵τ), computed modulo primes. No implementation or timings in the paper. |
| G9 | Monagan, van Hoeij, arXiv 1601.01038 | 36 pp. | Modular gcd of one-variable polynomials over number fields. |
| G10 | Zimmermann, lecture slides | 65 slides | "the TMD is now fully solved for univariate binary64 functions"; pow, atan2, hypot remain open. |
| G11 | Johansson, arXiv 1705.03266 | 16 pp. | The Lambert W function in Arb. Useful pattern: approximate in floating point, then certify with intervals; branch cuts in interval arithmetic. |
| G12 | Johansson, arXiv 1410.7176 | 15 pp. | exp, sin, cos, log, atan up to about 4096 bits with rigorous bounds: table-based argument reduction and Taylor series on fixed-point digit arrays. Not correctly rounded. Proof by hand analysis plus an exhaustive symbolic run. At 53 bits, about 4 to 7 times slower than a double-precision libm (Table 3). |
| G13 | CORE-MATH `exp.wc` | header | Hard-to-round test inputs for exp. |
| G14 | F. Rouillier's research page | screenshots | Background on LACE and discriminant varieties. |

Live checks: CORE-MATH's worst-case page says "For binary64, all worst cases cover the full range of the function", with exceptions only for pow, atan2, hypot and atan2pi.

### 5.2 What held

- The app can switch to Rust directly after K5 (adopted).
- Paper 11's line has an implementation now, CurveTopology.jl.
- Our three inferences were each incomplete (§6, item 3).
- Pellet-type tests need a disc without poles.
- Cauchy estimates bound every Taylor coefficient on a disc, and Jensen's formula bounds the number of roots from above (we re-derived both). The bound is an upper bound, not a proved count.
- Per-cell tape shortening is a sound addition (G4).
- Coordinates should not be tied to pixel size.

### 5.3 What did not hold

| The review said | The source says |
| --- | --- |
| arXiv 2611.15307 is the CurveTopology method paper | It is a control-engineering guide (G2) |
| CurveTopology uses paper 11's Proposition 23 | It analyses inside the fibres (G1) |
| Keep the RUR out; add PTOPO | Both PTOPO and CurveTopology use the RUR (G1, G3) |
| The isolated point "does not exist on the real curve" | PTOPO counts it as part of the curve (G3 p. 12). For a graph of real t it is left out by the user's decision. |
| Ccluster costs Õ(d(L+d)) and should be the primary solver | Õ(d²(L+d)); far slower than the Aberth-type solver for all roots (G5) |
| The statement on hardest-to-round cases is "still accurate" | It is out of date for sin, cos, tan (G10; CORE-MATH) |
| arXiv 1705.03266 gives general ball-arithmetic methods | It is about the Lambert W function (G11) |
| An any-precision ball type is "modest" | It needs fixed-point digit arithmetic, verified tables and a proof per function (G12) |
| Fidget shortens tapes for `abs` and piecewise, without `unsafe` | The slides name only `min`/`max`; the fast path is assembly (G4). Extending it to `abs` and conditions is our design. |

### 5.4 Not supplied, so not judged

Mehlhorn–Sagraloff–Wang 2015; Kobel–Sagraloff 2015; Cheng et al. 2010; the van der Hoeven–Lecerf and Villard papers on resultants; CoqInterval; Lazard–Rouillier 2007; the Ccluster and CurveTopology repositories.

## 6. Corrections to earlier statements of ours

1. **Hardest-to-round cases.** We wrote (from paper F) that they are unknown for sin and cos beyond |x| ≤ 2¹¹ and for tan beyond 10.5π. They are now known over the full range for every one-variable double function. Correct rounding with bounded precision is therefore reachable for those; only the two-variable functions have no bound. The kernel roadmap's target stands for one-variable functions.
2. **"Paper 11 has no implementation."** Its line has one now (G1), with a different local analysis and uncertified segments.
3. **Three inferences of ours were incomplete:**
   - a branch can turn inside a pixel column, so points with a horizontal tangent are events for the drawing, besides the special x-values;
   - a proved label under a moving parameter also changes at a zero of a leading coefficient and when a feature crosses the viewport edge, not only at a root of the discriminant;
   - the implicit equation of a rational parametric curve can contain real points that no real parameter reaches, and it loses the parameter range.
4. **The RUR exclusion** rested on the 2013 paper's own remark; the 2016 form is used by two current tools.
5. **Claims that the full reading overturned earlier:** "sin(1/x) is undecidable per pixel"; "exp and log stay interval-only"; "ANewDsc is the one-variable method"; "paper 8 is a general numerical alternative".
6. **"Theory only" is not a reason to exclude a method** (user, 2026-12-04). Tests of an implementation give its speed; its correctness comes from the proof. Methods without an implementation are leads to test.

## 7. Our own inferences, not from any paper

- Square-free splitting may be enough for paper 13, replacing its factoring step by gcds (Props 5.1 and 5.2 give simple roots for square-free input). Unproved.
- For all roots of a special line an Aberth-type solver with certified discs fits; for roots inside the viewport, subdivision clustering fits (from G5's own comparison).
- A word-size prime field for X1 is Graphing's own code; `rezanova-bigint`'s three transform primes are private and too few.

## 8. Sources

### 8.1 The 23 papers

| # | Paper | Where | Pages |
| --- | --- | --- | --- |
| A | J. Tupper, *Reliable two-dimensional graphing methods for mathematical formulae with two free variables*, SIGGRAPH 2001 | doi 10.1145/383259.383267 | 10 |
| B | C. Yap, M. Sagraloff, V. Sharma, *Analytic root clustering: a complete algorithm using soft zero tests*, CiE 2013 (authors' version with proofs) | LNCS 7921, pp. 434–444 | 17 |
| C | A. Strzeboński, *Real root isolation for exp-log functions*, ISSAC 2008 | doi 10.1145/1390768.1390810 | 11 |
| D | A. Strzeboński, *Real root isolation for exp-log-arctan functions*, J. Symbolic Computation, 2012 | ScienceDirect S0747717111001908 | 33 |
| E | Massri, *Certified topology of real sparse plane curves* (preprint) | SSRN 7553179 | 17 |
| F | N. Brisebarre, G. Hanrot, J.-M. Muller, P. Zimmermann, *Correctly rounded evaluation of a function: why, how, and at what cost?*, ACM Computing Surveys, 2025 | https://dl.acm.org/doi/10.1145/3747840 | 34 |
| 1 | M. Sagraloff, K. Mehlhorn, *Computing real roots of real polynomials* | https://arxiv.org/abs/1308.4088 (v2) | 44 |
| 2 | A. Kobel, F. Rouillier, M. Sagraloff, *Computing real roots of real polynomials … and now for real!* | https://arxiv.org/abs/1605.00410 | 18 |
| 3 | A. Ergür, J. Tonelli-Cueto, E. Tsigaridas, *Beyond worst-case analysis for symbolic computation: root isolation algorithms* | https://arxiv.org/abs/2506.04436 | 27 |
| 4 | E. Berberich, P. Emeliyanenko, M. Sagraloff, *An elimination method for solving bivariate polynomial systems* | https://arxiv.org/abs/1010.1386 | 16 |
| 5 | Y. Bouzidi, S. Lazard, M. Pouget, F. Rouillier, *Rational univariate representations of bivariate systems and applications* | https://arxiv.org/abs/1303.5042 (v2) | 32 |
| 6 | E. Berberich, P. Emeliyanenko, A. Kobel, M. Sagraloff, *Exact symbolic-numeric computation of planar algebraic curves* | https://arxiv.org/abs/1201.1548 | 46 |
| 7 | R. Imbach, G. Moroz, M. Pouget, *Numeric certified algorithm for the topology of resultant and discriminant curves* | https://arxiv.org/abs/1412.3290 (v2) | 27 |
| 8 | G. Krait, S. Lazard, G. Moroz, M. Pouget, *Numerical algorithm for the topology of singular plane curves*, EuroCG 2019 | EuroCG 2019 proceedings | 6 |
| 9 | C. Chen, W. Wu, Y. Feng, *Visualizing planar and space implicit real algebraic curves with singularities* | https://arxiv.org/abs/1912.07507 | 25 |
| 10 | W. Deng, *Recovering the topology of a real plane algebraic curve by tropical homotopy* | https://arxiv.org/abs/2610.34392 (v1) | 43 |
| 11 | D. N. Diatta, S. Diatta, F. Rouillier, M.-F. Roy, M. Sagraloff, *Bounds for polynomials on algebraic numbers and application to curve topology* | https://arxiv.org/abs/1807.10622 (v4) | 66 |
| 12 | M. Burr, M. Byrd, K. Lee, *Certified algebraic curve projections by path tracking* | https://arxiv.org/abs/2502.05357 (v2) | 23 |
| 13 | R. Chen, H. Li, B. Xia, T. Zhao, T. Zheng, *Isolating bounded and unbounded real roots of a mixed trigonometric-polynomial* | https://arxiv.org/abs/2301.05847 | 42 |
| 14 | W. Hart, M. van Hoeij, A. Novocin, *Practical polynomial factoring in polynomial time*, ISSAC 2011 | authors' copy | 7 |
| 15 | C. Liang, B. Mourrain, J.-P. Pavone, *Subdivision methods for the topology of 2d and 3d implicit curves*, 2008 | authors' copy | 16 |
| 16 | C. Yap, *Towards soft exact computation*, CASC 2019 (updated July 2026) | doi 10.1007/978-3-030-26831-2_16 | 17 |
| 17 | G. Moroz, *New data structure for univariate polynomial approximation and applications to root isolation, numerical multipoint evaluation, and other problems* | https://arxiv.org/abs/2106.02505 (v4) | 28 |

Papers A to F and 8, 14, 15 are held as files by the user.

### 8.2 The outside review's sources

| # | Where |
| --- | --- |
| G1 | https://rouillie.gitlabpages.inria.fr/curvetopology/ and its method page |
| G2 | https://arxiv.org/abs/2611.15307 |
| G3 | https://hal.science/hal-03090184v3 |
| G4 | https://www.mattkeeter.com/research/fidget-2024.pdf |
| G5 | https://arxiv.org/abs/1806.10584 |
| G6 | https://arxiv.org/abs/2105.05183 |
| G7 | https://arxiv.org/abs/1308.4088 (v1) |
| G8 | https://inria.hal.science/hal-01114767v2 |
| G9 | https://arxiv.org/abs/1601.01038 |
| G10 | https://members.loria.fr/PZimmermann/talks/module4.pdf |
| G11 | https://arxiv.org/abs/1705.03266 |
| G12 | https://arxiv.org/abs/1410.7176 |
| G13 | CORE-MATH, `src/binary64/exp/exp.wc`; worst-case page https://core-math.gitlabpages.inria.fr/worst.html |
| G14 | https://who.paris.inria.fr/Fabrice.Rouillier/research.html |

The sources behind the kernel's arithmetic are listed in the [kernel roadmap](graph-kernel-roadmap.md) §8.
