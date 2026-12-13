# W2: the algebra and CAD speed spine

Date: 2026-12-11. Status: **W2a merged (#104, 2026-12-11; §3, §4). W2b merged (#107, 2026-12-11; decisions 11–21, §5). W2c merged (#108, 2026-12-12; decisions 22–32, §6). W2d, CAD speed, merged (#110, 2026-12-12; decisions 33–56, §7). W2e, polynomial systems, merged (#112, 2026-12-13; decisions 57–106, §8). W2 is complete (decisions 107–109, §9).** It is the second Phase 2 wave of the [Phase 2 roadmap](equation-phase2-roadmap.md), after W1 (complete with #100).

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
- an exact zero test for the decomposition's signs (the roadmap attributed it to Strzeboński; W2d's review A found no such named test, so it is designed under its own name, `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/review-evaluation.md`);
- homogeneity by cases, verifier orders, virtual substitution (moved to W3, decision 36);
- it claims L430 over ℂ with W5, profiled first.

**The gates, in the proposed order** (revisited after each gate's profile):

| Gate | Content |
| --- | --- |
| W2a ✔ | The factoring base: LLL and van Hoeij's recombination for factoring in one variable over ℤ (merged, #104) |
| W2b ✔ | Number fields: Trager's norms, Belabas's relative van Hoeij (merged, #107) |
| W2c ✔ | Several variables: Wang's EEZ for two, Lee's hybrid for more, Lecerf's methods as settings, Lecerf 2007 as a fallback; Monagan–Tuncer deferred (merged, #108; §6) |
| W2d ✔ | CAD speed: direct isolation over ℚ(θ), the norm over a tower, exact zero decisions, sectors-only and sectors-first lifting at bound levels, ranked verifier orders; the homogeneity split built but off (merged, #110; decisions 33–56, §7) |
| W2e ✔ | Polynomial systems: a public stress suite and Gate 0, then the RUR modulo primes, certified signature bases, positive dimension and exact real-root isolation; F4 with the Gröbner walk closed by measurement (merged, #112; decisions 57–106, §8; decision 109) |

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

**User, 2026-12-11, on Gemini's review of W2b (§5):**

14. **The primitive element is built as a tower** (user: "Tower"): each new generator's minimal polynomial is factored over the field built so far, so a generator already in the field costs nothing, and every step has the true degree.
15. **A modular gcd in K[y] is measured first** (user: "Measure first"): plain Euclid in K[y] is built and profiled; a modular gcd (Langemyr–McCallum, Encarnación) comes only if the gcd dominates, with the user's approval then.
16. **The reduction of the defining polynomial, a multimodular resultant and composed sums are deferred unless measured** (user: "Defer unless measured"); composed sums stay W4's.
17. **A root search stops once deg g roots are proven** (user: "Adopt, re-pin later"), on today's one-generator path too. Outputs stay byte for byte; the changed work pins are listed for the user's approval.

**User, 2026-12-11, on W2b's results (§5.4):**

18. **The relative van Hoeij is the default method over number fields** (user: "Relative van Hoeij (Recommended)"); Trager's method stays a tested option.
19. **The work pins are re-pinned** (user: "Re-pin (Recommended)"): every recorded output is unchanged, and only work moved.
20. **W2b's benchmark cases are added** (user: "All three (Recommended)"). The first proposed case was already in the benchmark (w2-numfield-002), so two are new: w2-numfield-004 and w2-numfield-005.
21. **L² stays off by default** (user: "Keep it off by default (Recommended)").

**User, 2026-12-11, planning W2c:**

22. **Lecerf's and Wang's dense factorizers, both built and kept by measurement** (user: "Lecerf + Wang's EEZ, measured"): Lecerf 2010's bivariate recombination with Lecerf 2007's line reduction for three or more variables, and Wang's EEZ. The faster is the default, as with the LLLs and the number-field methods. Monagan–Tuncer is deferred until W2d or W5 meets sparse inputs with many variables: it is Monte Carlo and gives no irreducibility certificate (Integration's PORT3 research and Gemini's SIMPLIFY-DESIGN1 review both found this).
23. **Wired into the library, CAD's projection, the one-parameter cells and the zero-product split** (user: "Library + the product split too"). The projection's and the cells' bases are factored into irreducibles, so factors of degree ≤ 2 get closed forms where "k-th root" bounds stand today. The zero-product split factors a polynomial in the target and the parameters that is not written as a product. Every recorded vector whose output changes is listed for the user's approval.
24. **A handoff to Gemini first** (user: "Yes, handoff first (Recommended)"), evaluated against its sources before anything is built; the user brings any paper that cannot be accessed.
25. **Built natively** (user: "Build natively (Recommended)"): Equation's own code on its own types. Integration's Lecerf factorizer (its PORT3 G1) is read in its specification as a design reference only; nothing is copied.

**User, 2026-12-11, on Gemini's review of W2c** (evaluation: `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2c-several-variables/review-evaluation.md`):

26. **Three or more variables: the hybrid, with Lecerf 2007 as a fallback** (user: "Hybrid + Lecerf 2007 fallback"). This replaces decision 22's route for three or more variables:
    - a two-variable image factored by Lecerf 2010, then the other variables lifted by Wang's EEZ (after Lee 2013, as the review proposes);
    - measured against EEZ from a one-variable image, as decision 22 measures Lecerf against EEZ;
    - Lecerf 2007's deterministic Algorithm 1 kept as a certified fallback for dense inputs. Its change of variables makes sparse inputs dense, so it never runs first.

    Two variables stay as decided: Lecerf 2010 against EEZ.
27. **Multivariate deflation is added as a shortcut** (user: "Deflation only (Recommended)"): F = G(x₁^q₁, …) is factored through G, and each factor of G is factored again after the substitution. Newton-polytope irreducibility tests and convex-dense factorization (Berthomieu and Lecerf 2012) are deferred to a later gate.
28. **Lee's thesis first** (user: "I'll bring it (Recommended)"): M. Lee, *Factorization of multivariate polynomials*, PhD thesis, TU Kaiserslautern, 2013. The hybrid's leading-coefficient step is designed from it before this spec's W2c section is written.

29. **Two variables: Wang's EEZ by default** (user: "EEZ (Recommended)"), from the measurement (`.memory/sessions/2026-12/2026-12-11/2026-12-11__w2c-several-variables/measurement.md`): EEZ beats Lecerf 2010 on every dense bivariate product (2.9M against 14.1M work units at degree 8; 1.9M against 14.7M with three factors) and ties elsewhere. Lecerf 2010 stays selectable (`Factoring.mv2`).
30. **Three or more variables: the hybrid by default** (user: "Hybrid (Recommended)"): lighter than EEZ on four of the seven several-variable cases, about twice on the harder ones; EEZ is 6% lighter on Fateman's. EEZ stays selectable (`Factoring.mvn`).
31. **The cap is 10⁸ work units** (user: "10^8 units (Recommended)"): about a second natively; the recorded runs need at most 0.14M, the dense stress cases up to 45M, Fateman's degree-40 case about 103–109M (it then keeps today's path at the wiring points).
32. **The 18 changed recorded runs are approved and re-recorded** (user: "Approve and re-record (Recommended)"), with the responses' work pin (`changed-vectors.md`).

The evaluation's other outcomes need no decision, since they follow the review's checked answers:
- Lecerf 2010 lifts modulo one word prime and takes its kernel there; rational lifting happens only when the polynomial factors, for the recombined groups.
- BHKS's Newton-polygon check runs at the precision Lecerf already needs, and nothing is lifted further.
- The factorizer gets a fixed absolute work cap per call, set by measurement; a stop on it keeps today's path.
- EEZ's modulus uses the multivariate Mahler bound.
- The review's quadratic closed-form correction is already handled in `cad/region.rs`, and its curtain detection already in `cad/decompose.rs`.


**User, 2026-12-12, on the next gate** (the profile: `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/profile.md`):

33. **CAD speed comes next and takes the name W2d; F4 with the Gröbner walk becomes W2e** (user: "option 1 but since we are changing gate order like we are starting e before d then e becomes d and d becomes e to avoid ambiguity in history"). Gröbner bases cost at most 2,275 work units in any recorded run or benchmark case, while six of the user's October CAD cases and IMO 2006 P3 still stop at the page's 2·10¹⁰ units.
34. **A handoff to Gemini first** (user: "Yes, handoff first (Recommended)"); the user reads or brings any paper that cannot be opened here.
35. **Fibres over ℚ(α) are part of W2d** (user: "Add it to W2d (Recommended)"): the largest measured cost (up to 19.9·10⁹ units) is the fibre over an algebraic sample point by the tensor-product norm; W2b left it open (§5.5).
36. **Virtual substitution moves to W3** (user: "Move it to W3 (Recommended)"): none of the measured stops needs it; it sits in front of W3's quantifier-elimination stack.
37. **All eight stress cases enter the benchmark** (user: "All as benchmark cases"): IMO 2006 P3 with its published answer M ≥ 9√2/32; the seven three-variable regions with written answers, checked by the engine's verifier and by QEPCAD B (cross-check only, never a referee).

**User, 2026-12-12, on W2d's design** (after two outside reviews of the [handoff](w2d-cad-speed-handoff.md): review A from GPT Astra 6.3, review B from Gemini; both verbatim with one evaluation in `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/`):

38. **The lifting route: a lazy field, both isolators, chosen by measurement** (user: "Lazy field, measured (Recommended)"). The parent's number field is built only when a child is lifted over a cell with algebraic coordinates; fibres get a square-free decomposition with gcd splitting, never a general factorization; degree-1 fibres are solved directly; direct isolation over the field and the norm of each square-free block are both built, the default set by measurement. The triangular tower without a primitive element (Strzeboński–Tsigaridas 2012) is deferred.
39. **The verifier keeps re-derivation strength and says so** (user: "Keep it, label it (Recommended)"). Its second decomposition uses legal orders only (quantifier blocks respected, a distinct whole tuple), ranked cheaply, in one full attempt. A proof-strength verifier (the rows XOR the answer, or the answer's polynomials in the second projection) and review B's certificate verifier are recorded for a later gate.
40. **Where only one legal order exists, the second decomposition reuses it and the proof record says so** (user: "Same order, recorded (Recommended)"); no output or grade changes.
41. **Bound levels lift sectors only for closed formulas under ∀ and open ones under ∃, and sectors first otherwise** (user: "Sectors only (Recommended), Sectors first (Recommended)"). Equational-constraint lifting at lower levels with implicit constraints, and linear-constraint substitution, go to W3.
42. **Homogeneity for bound variables now; region cones and weighted homogeneity decided from Gate 0's counts** (user: "Bound now; count, decide later (Recommended)"). Either can be added later without discarding W2d's work.
43. **The modular nonzero filter is decided at Gate 0** (user: "Decide at Gate 0 (Recommended)"), by counting enclosures that keep 0 for nonzero values.
44. **Gate 0 first** (user: "Gate 0 first (Recommended)"): exclusive work counts, replayable captures of the worst fibres and the reviews' quick experiments, before any new path is built.
45. **Decision 38 stands after Iwane, Yanami, Anai and Yokoyama (SNC 2009), and Gate 0 measures the field's swell** (user: "Keep 38; Gate 0 measures swell (Recommended)"). That paper reports that the primitive-element representation "frequently suffered from overwhelming coefficient swells", and uses a tower with dynamic evaluation instead. Gate 0 measures W2b's field build on the stress cases' deepest cells (the bit sizes of the field's polynomial and of each coordinate, and the work) before any lifting code. If swell dominates, the tower with dynamic evaluation comes back as a decision.

**User, 2026-12-12, after Gate 0** (`.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/gate0.md`):

46. **Cells with two or more algebraic coordinates are lifted in a tower with dynamic evaluation** (user: "Tower + dynamic evaluation (Recommended)").
    - **Why:** W2b's combined field could not be built within 5·10⁹ units for the heaviest cells of six stress cases; the build itself is the cost (decision 45's trigger).
    - **The tower:** each coordinate stays a root of its own section polynomial over the coordinates below (Iwane, Yanami, Anai and Yokoyama, SNC 2009). Computation is modulo that triangular system; a zero divisor splits it, and the isolating intervals pick the branch.
    - **Cells with one algebraic coordinate** use its field ℚ(α), which costs nothing to build.
    - **Measurement:** the tower is built after the cheaper wins and measured against the norm.
47. **The modular nonzero filter is not built** (user: "Don't build it (Recommended)"). No nonzero sign in the 23,296 recorded runs or the stress cases needed more than 32 bits. It is reopened if a later profile shows hard nonzero signs.
48. **Region cones and weighted homogeneity stay deferred** (user: "Keep both deferred (Recommended)"). No daily run needs them; the 54 homogeneous region runs are parameter scalings that already finish.

**User, 2026-12-12, during the build:**

49. **Work-only re-pins are approved as W2d's steps land** (user: "Approve work-only re-pins (Recommended)"): whenever every recorded output is unchanged (the referee checks pass), work and allocation pins are re-pinned, each step's totals before and after listed in the dossier's `pins.md`. Any output change still comes to the user first.
50. **Where only one legal order exists, the reuse is written in this spec (§7.2.5) and the verifier's documentation, not on each answer** (user: "In the spec and verifier docs (Recommended)"). The CAD verifier passes or fails and writes no proof record, so a per-answer note would change recorded outputs; this replaces decision 40's "the proof record says so". The CAD verifier itself stays in W2d (decision 39); only its proof-strength upgrade was deferred.
51. **The verifier's second decomposition lifts sectors only wherever the solver's would** (user: "Sectors only too (Recommended)"), stopping at the first deciding cell, instead of lifting every cell of a bound level (§7.2.3's earlier "neither change applies in `full` mode"). The verifier still re-derives the answer in another legal order, with its own projection and cells. The sectors-only rule is no longer re-checked by the verifier itself. It is a theorem (McCallum 1993; Strzeboński 2000), and unit tests and mutations compare it with full lifting. Measured on case 8 (IMO 2006 P3): with full lifting the verifier stops at 19.7·10⁹ units; with sectors only, the case solves and verifies in about 10 s (§7.2.3).
52. **The homogeneity split is built but off by default** (user: "Built, off by default (Recommended)"), behind `CadSettings::homogeneity`, with its unit tests (§7.2.4). As decided in 42, with the v = 0 cases, it made case 8, the only bound-homogeneous case measured, stop at 2·10¹⁰ units instead of solving in 10 s. Without the v = 0 cases, which is sound where the formula is closed under ∀ or open under ∃, it saved 2%. It is switched on only if a later problem measures a gain.
53. **All of §7.2.2's adopted sign items are built in W2d** (user: "All adopted sign items"), each measured, before the tests, mutations and PR: exact zero decisions, adaptive precision, the stack sign sweep, signed resultants and the local Sturm–Tarski query.
54. **Describing an answer's regions stays as it is in W2d** (user: "Later gate (Recommended)"). Merging cells evaluates written radical bounds exactly at algebraic samples, which stops case 4 (§7.4); the fix belongs to the gate that owns answer presentation. Asked again once cases 1 and 3 stopped there too (16/n), the user kept it ("Keep for later gate").
55. **The stack sign sweep, signed resultants and the local Sturm–Tarski query are not built** (user: "Skip both, record why (Recommended)"). After exact zeros and the tower (16/n, 17/n), signs cost under 2% of every stress case that runs to the end. The sweep's signs cost at most 0.3%, and nonzero signs at constraint sections at most 1.8% (case 2: 37M of 2.06·10⁹ units, whose work is 83% answer description and 16% verifier). They are reopened if a later profile shows sign-heavy runs.
56. **The stress cases' benchmark grades are re-pinned as graded** (user: "Re-pin; 6, 7 stay review (Recommended)"). `w2-cadspeed-008` goes from gap to pass: its text is the expected M ∈ [9√2/32, ∞). `w2-cadspeed-006` and `007` go from gap to review at rung 3, pinned as 002 and 005 were. Their answers are verified exactly, and a numeric spot check against the hand answers found no disagreement (6: 199,785 points, 7: 363,906). Their forms are pending, so all four are classified when answer description is built (decision 54).

**User, 2026-12-12, planning W2e** (after W2d's merge; a probe of classic systems measured the systems route, §8.1):

57. **W2e becomes "polynomial systems", and its build is decided by Gate 0** (user: "Decided by Gate 0 (Recommended)"). It goes in this order:
    1. a stress suite;
    2. a Gate 0 profile of that suite;
    3. the build chosen from the numbers.

    Multi-modular F4 with the Gröbner walk stays a candidate. It is built only if Gate 0 shows Gröbner cost. In the probe, Gröbner bases took at most 4% of any solved system's work, and at most 0.2% of every system that stopped.
58. **The suite's sources** (user: "Classic families", "Application systems"):
    - **The classic families** are generated from their definitions at rising n: Katsura, Cyclic, Eco, Noon, Reimer, Chandra and Henrion.
    - **The application systems** come from Verschelde's PHCpack database and the PoSSo suite, limited to those with rational coefficients.
      - Each is transcribed from its original paper, which is cited.
      - Each transcription is checked against PolynomialTestSystems.jl (MIT) and PHCpack's listing.
      - No GPL-3 data file enters the repository.
    - **Left out:** the CAD/QE sets (the Bath CAD Example Bank, SMT-LIB's nonlinear real arithmetic) and ODEbase belong to W3.
59. **The suite's references** (user: "Published + 2 tools (Recommended)"):
    - **The reference:** each case's published solution count, complex and, where published, real.
    - **The confirmation:** Singular and msolve, run as black boxes through their public commands.
    - **Neither tool is a referee.** A disagreement is read by hand, as with QEPCAD B in W1b and W2d.
60. **Positive-dimensional systems that are not triangular** (Cyclic-4 is refused today) enter the suite, graded gap. Whether W2e closes them is decided at Gate 0 (user: "Measure, decide at Gate 0 (Recommended)").
61. **A handoff for outside review comes after Gate 0** (user: "Handoff after Gate 0 (Recommended)"). It is written with Gate 0's numbers. The user sends it out, and I evaluate the reviews against the literature before any build.

**User, 2026-12-12, building the suite** (the sources the user brought: the msolve paper and PHCpack's ACM TOMS article; the environment's network widened to PHC's pages and msolve-examples by the user):

58a. **Decision 58 kept as written** (user: "Only MIT/paper sources"): application systems come only from MIT listings or papers the user brings, never from PHC's GPL-3 database file. msolve-examples has no licence, so its Henrion systems are left out until the user brings Henrion's paper. The five application systems are PolynomialTestSystems.jl's (MIT): boon, heart, ipp, d1, bacillus.
62. **The suite is in no graded lane until W2e's build** (user: "We won't put them in a lane before we build or extend current machinery because I believe they will be tremendously faster"). It lives in `benchmarks/equation/w2e-stress.jsonl` with its page-read requests (`w2e-stress-requests.jsonl`). Gate 0 and later measurements compare against the recorded baseline (the dossier's `baseline.jsonl`) instead of re-running it (user).
63. **ipp is referenced by its real count** (user: "Reference 10 real (Recommended)"). The listing's 32 complex and PHC's 48 are for the mechanism's exact data. With the listing's 8-digit coefficients the system has 64 complex solutions (msolve and Singular agree; 64 is its mixed volume). Its 10 real solutions agree everywhere.
64. **Complex twins** (user: "A few complex twins (Recommended)") for Katsura-4, Cyclic-5, Eco-6, Noon-3, Reimer-3, Chandra-4, boon and heart, graded later on their complex counts.

**User, 2026-12-12, after Gate 0** (§8.3; the dossier's `gate0.md`):

65. **W2e builds all four** (user: "Verifier", "Linear algebra", "Gröbner basis", "Positive dimension"):
    - the verifier's arithmetic (the RUR kept as gᵥ/g′, substitution and matching in that form, a cheaper membership certificate than cofactors);
    - the quotient's linear algebra (the Hermite form, characteristic polynomials and the RUR without order-D⁴ dense work);
    - the Gröbner basis (F4 or multi-modular Buchberger, with the walk where an order change is needed);
    - positive-dimensional systems that are not triangular (Cyclic-4).
66. **Multi-modular arithmetic is allowed, with an exact check** (user: "Yes, exact check (Recommended)"). Images modulo several primes are rebuilt by the Chinese remainder theorem and rational reconstruction. An exact check over ℚ then decides; nothing is assumed from the images. This is new machinery, approved for W2e.
67. **The order is verifier, then linear algebra, then basis** (user: "Verifier → algebra → basis (Recommended)"). Positive dimension comes last, as the one item the order leaves out. After each step, only the cases it targets are re-run, compared with `gate0.jsonl`, and the next wall recorded.
68. **The handoff asks four questions** (user): the trace form and the RUR; a cheaper certificate; F4 against multi-modular Buchberger; coordinate matching.
69. **The handoff is written only after every source it rests on has been read** (user: "The gemeni handoff should be after you read all the sources"). Sources out of this environment's reach are listed for the user, who brings them ("Any resource you wasn't able to access I will bring").
70. **The handoff asks a fifth question: positive-dimensional systems that are not triangular** (user: "Yess ask me for it regarding the fifth question"). It asks how to split such a system into pieces that the parametric answer can describe, exactly, over ℂ and over ℝ. Its ten sources join the reading list.
71. **The reading is closed after seven batches** (user: "last batch. tell me the result and final picture for gemeni so we see his suggestions where relevant"). This amends decision 69. Fifteen listed sources were never brought: 2, 3, 4, 7, 14, 15, 16, 18, 19, 22, 26, 27, 30, 35 and 36. The handoff lists them as unread, so the review can say which matter (the dossier's `sources.md`). The handoff is `w2e-polynomial-systems-handoff.md`.

**User, 2026-12-12, after Gemini's review** (the dossier's `gemini-review.md` and `review-evaluation.md`; §8.5):

72. **The certificate for systems with solutions at infinity is Gao–Volny–Wang's cover criterion on a signature basis** (user: "Cover criterion (Recommended)").
    - The handoff's own certificate (its §6.2) is withdrawn: Theorem 2.4 of Idrees–Pfister–Steidel fails for inhomogeneous input.
    - Systems without solutions at infinity use substitution plus the homogenized check: one homogeneous basis modulo p, whose Hilbert polynomial must be D. In the suite that is the Katsura family.
    - Every other zero-dimensional system uses substitution plus the cover criterion.
73. **The basis modulo each prime follows the certificate** (user: "Follow the certificate (Recommended)"). Since decision 72 chose the cover criterion, it is a signature algorithm with F4-style reductions.
74. **The three sources the review names are read before §8's design is written** (user: "Read all three first"): Faugère's F4 (19), Traverso's Gröbner trace (18) and Gao–Volny–Wang (35). The user brings them; none is reachable here (Gao–Volny–Wang is not on arXiv).
75. **Proving that a positive-dimensional piece has no real point is deferred to W3** (user: "Defer to W3 (Recommended)"). W2e decomposes over ℂ and handles the easy real cases. A piece whose real emptiness is hard gets a typed refusal until then.

**User, 2026-12-12, approving the design** (§8.6):

76. **§8.6 is the W2e design** (user: "yes start. ask me where neded"). The build starts at step 1.
77. **The homogenized check moves from step 1 to step 3** (user: "Move it to step 3 (Recommended)"). It needs a basis modulo a prime, and Gate 0 shows it would save almost nothing in step 1: Katsura's tracked basis is at most 4% of its verifier's work. Step 3's signature algorithm modulo primes will compute that basis too, so no Buchberger modulo p is written twice.
   - Step 1 is now the rational-form substitution and separating check, and matching by minimal polynomials from resultants.

**User, 2026-12-12, during step 1** (§8.7):

78. **Claimed points are matched through the eliminants' irreducible factors, not resultants** (user: "Eliminant factors (Recommended)"). This amends §8.6 item 4.
    - Both are exact. Every coordinate of a solution is a root of its eliminant (Stickelberger), so the factor a claimed coordinate's disk singles out must be its minimal polynomial.
    - **Measured:** the resultant version ended 5 of the 6 verifier stops, and on Chandra-6 one resultant alone cost 1.36·10¹⁰ units. The eliminant version ends all 6. It costs more on Cyclic-5 over ℂ (9.2·10⁹ against 5.4·10⁹) and Noon-4 (1.25·10¹⁰ against 1.07·10¹⁰).

**User, 2026-12-12, before step 2** (§8.6 step 2):

79. **The verifier checks the solver's representation as a claim instead of recomputing it** (user: "Check the solver's RUR", after asking what the difference was). This is the plan of the handoff's §6.4, which the review agreed with.
    - **The claim:** f, g₁, the gᵥ, the separating form and the eliminants travel with the outcome in a new slot of its proof log (`ProofLog::rur`). The slot is in memory only and never enters the answer document.
    - **The verifier** proves the claim against its own certified basis: deg f = D, gcd(f, g₁) = 1, the separating identity, and every input substituted. Each eliminant is proven by membership: χ(xᵥ) reduces to 0.
    - **Both options are equally safe,** since every check is exact. The choice halves the modular work.
80. **Systems outside shape position keep today's route over ℚ** (user: "Keep today's ℚ route (Recommended)"). This covers systems that are not radical, or where no separating form is found at the primes tried. Every suite case Gate 0 measured is radical and in shape position. Design item 5's modular trace form waits for a measured case.

**User, 2026-12-12, during step 2:**

81. **Each slow stress case gets a three-minute ceiling, in measurements and tests only, never in the app** (user: "give each of these slow cases a 3 min ceiling if it is viable mathematically, otherwise we deffer them to slow cases lane or when a new machinery solves their issue in W2 or later WAVES"; "Measurement & targets (Recommended)"; "the 3 min ceiling is only for measurements and tests, never for APP!").
    - **The cut:** a wall-clock deadline that only the `profile` feature reads (`profile::set_deadline`, checked in `Ctx::tick`). The app's WebAssembly crate never builds that feature.
    - **The app** keeps its deterministic work limit, 2·10¹⁰ units, so answers stay identical everywhere.
    - **Grading:** a case counts as solved only if it finishes within three minutes. A case that cannot, with the machinery W2e builds, is deferred to the slow lane, or to the machinery and wave its wall needs, named per case.
82. **A new W2e step: fast exact real-root isolation** (user: "Add a W2e step (Recommended)"), built after step 3.
    - **Why:** under the three-minute ceiling, Reimer-5, Chandra-7 and Bacillus stop in real-root isolation of univariate polynomials of degree 44–144 with large coefficients. Today's method is Vincent–Collins–Akritas bisection with exact Taylor shifts (75–86% of their work), cross-checked by a Sturm count.
    - **Before building:** the technique is chosen after reading and brought to the user (e.g. Descartes' rule with fast Taylor shifts, as in ANewDsc).
    - **Until then** the three cases are graded gaps.
    - **The cost:** the routine is shared by the whole engine, so its work pins move everywhere.
83. **Answers over the answer document's node limit are deferred to a later wave** (user: "Option 1", with the question where the limit comes from). Katsura-5, Katsura-6, Chandra-5 and Chandra-6 find and verify all their solutions in under three minutes, then exceed `CANONICAL_RESULT_MAX_NODES` = 10,000.
    - **The limit** is the shared answer-contract bound, defined in TypeScript (`src/lib/result-contract/limits.ts`, the original) and mirrored in Rust (`crates/rezanova-contract/src/limits.rs`), next to depth 64 and 640 KB.
    - **Changing it** means both sides together, a product decision.
    - **The lasting fix** is a compact answer form (the representation once, each point a root of it), for the later wave on large algebraic answers. The S₆(x) open question since W2a meets the same limit.
84. **Step 3's modular reductions are done one at a time first** (user: "One at a time first (Recommended)"). Gao–Volny–Wang leave F4-style batching open (§5).
    - **Data structures:** hashed monomials and divisor masks.
    - **Batching is built only if** measurement on the targets shows the modular reductions are the wall. The exact rebuild over ℚ is expected to cost more.
    - **For scale:** Roune–Stillman's signature algorithm needs 2.8 s for Katsura-10 modulo 101 with no batching.
    - Amends §8.6 step 3.
85. **The verifier rebuilds the basis over ℚ from the solver's trace** (user: "Solver's trace (Recommended)", after asking the difference). The trace is the list of J-pairs that become basis elements or syzygies, in order.
    - **It travels with the claim** of decision 79, in memory only.
    - **The verifier** redoes every reduction over ℚ and checks the cover criterion itself. A wrong trace can only make it fail, never make it accept.
    - **One modular basis is computed per answer.** The solver has already proven the trace, so the verifier never meets an unlucky prime.
    - Amends §8.6 step 3, where the verifier repeated the whole certificate.
86. **Step 3 certifies the exact basis rather than avoiding it** (user: "Certified exact basis (Recommended)").
    - **Why:** the route that used the modular basis only (commit 32/n) stopped on Eco-8, D1 and Cyclic-6 while proving the eliminants. Without the exact basis there are no exact multiplication matrices, and substituting the representation into a degree-D eliminant grows the coefficients at every Horner step. The cover certificate's rebuild over ℚ, once reduced, is the ideal's reduced basis: identical to Buchberger's on every case tested, at a fraction of its cost (Cyclic-6: 2·10⁶ units against Buchberger's stop at 2·10¹⁰; Cyclic-7: 4.8·10⁹ for the rebuild and 1.2·10⁷ for the reduction).
    - **What:** the modular signature run, its recipe followed over ℚ with the cover criterion checked, then the reduction. It replaces Buchberger's grevlex basis in the solver, which keeps Buchberger only when no prime certifies. In the verifier it replaces the tracked cofactors and Buchberger's criterion, following the solver's recipe (decision 85). Step 2's machinery runs unchanged, eliminants by membership included, and answers stay byte-identical.
    - **Dropped:** item 2a's homogenized check (decision 77 had moved it to step 3), and the solver's use of the modular basis alone.
    - Amends §8.6 item 2 and the build's step 3.
87. **Step 4 decomposes a positive-dimensional system only until each piece is triangular** (user: "option 1 and record option 2 for later if needed", after asking the difference).
    - **The aim is the solution set:** pieces that today's triangular route can write as formulas (free variables, the rest functions of them).
    - **Skipped:** embedded components, whose points lie on larger pieces, and primality proofs. Cyclic-4 becomes its two curves.
    - **Full primary decomposition** (every primary component, primality proven, embedded ones and multiplicities) is recorded for later, if a feature needs the components themselves.
88. **The verifier proves a decomposed answer by a split certificate** (user: "A split certificate (Recommended)").
    - **The claim carries the pieces of each split by h.** The verifier checks that each piece contains the inputs (its points are solutions), and that h^k times each piece's generators reduces to zero by the certified basis of I.
    - **Together these prove V(I) ⊆ V(pieces) ∪ V(I + ⟨h⟩).** The proof is exact, with no re-derivation.
89. **The certified machinery is extended to lex and block orders** (user: "Extend the certified machinery"). Step 3's signature run, rebuild over ℚ and cover check work in any term order, so every basis step 4 uses is certified the same way and equals Buchberger's.
90. **Spec §8.10 is step 4's design** (user: "Approve and build (Recommended)"). It is built in its order: term orders, dimension, the split, the verifier, tests.

**User, 2026-12-13, during step 4** (§8.10):

91. **Every dependent target goes through the parameters gate, and W2e's progress goes out for review** (user: "Option 1 but write a handoff for what we achieved so far in w2e and the decision we took till now so we seek suggestions and superior machinery if needed").
    - **The gap it closes.** §8.10 assumed that each piece's lex basis, after factoring, has today's triangular form: every dependent target but the last is linear in itself. Probes found natural pieces where that fails and factoring cannot help, both refused today:
      - a circle at two heights, x² + y² = 1 and z² = 1 in x, y, z (x is not linear);
      - xz = y and y² = z (x = y/z: linear, but with a coefficient).
    - **The route:** from the last dependent target back, the elements of the piece's lex basis whose lowest variable is that target are solved for it by the parameters gate, with the free targets and the targets after it as parameters. Their values are substituted into the earlier ones, as today's route does for the last target. This amends §8.10 items 4 and 6.
    - **Today's route runs first,** so every answer it gives today is unchanged.
    - **The handoff** (`w2e-progress-handoff.md`) reports steps 1–3 and 4a, decisions 57–91, the step-4 design and the remaining walls. It asks for better machinery where it exists. The build continues meanwhile; the reviews are evaluated against the literature before anything changes (as with decision 61).

**User, 2026-12-13, after Gemini's second review** (§8.12; the dossier's `review-2-evaluation.md`):

92. **Pieces are closed: whole curves, not curves with holes** (user: "Closed: whole curves (Recommended)", after asking the difference).
    - Each piece is solved on all of V(J), with the points where h = 0 included, and the rest's parts that lie on it are dropped by proven containment. Cyclic-4 reads as its two curves.
    - On a degenerate branch, the gate may find that an earlier dependent target takes every value. That target then becomes a free parameter of the branch, as the last target already can today.
93. **The free targets are chosen by a degree rule** (user: "Degree rule (Recommended)"). Among the maximal independent sets of size dim I, the chosen one minimizes the sum, over the dependent targets, of each one's largest degree in the input equations. Ties go to the latest targets. It only chooses the route, so every answer stays exact. This amends §8.10 item 2. The twisted cubic shows why: with U = {z} it needs a cube root, a split and a three-equation group, and with U = {x} it is y = x², z = x³.
94. **A target with several equations is solved by comprehensive Gröbner systems** (user: "Comprehensive Gröbner systems"; Kapur–Sun–Wang, ISSAC 2010).
    - They partition the parameter space into cases, each with a Gröbner basis that stays valid on it, built from block-order bases that step 4a already certifies.
    - **The paper is brought by the user before this part is designed in detail** (user: "i will bring the paper if you cant access it"); it is not on arXiv.
    - Until it is built, such a group gets a typed refusal.
95. **The verifier proves J = I : h^∞ from the elimination basis's recipe** (user: "Elimination recipe (Recommended)"). This amends decision 88's mechanism; the guarantee is unchanged.
    - The verifier itself builds the inputs I ∪ {1 − t·h} and certifies that block basis from its recipe. Its t-free elements generate exactly I : h^∞, so no h^k·g reductions are needed, and I ⊆ J follows.
    - **The rest is checked too** (the review's finding; it implements decision 88). The verifier builds R's inputs, I's generators and h, and certifies R's basis from its recipe, which proves R = I + ⟨h⟩.

**User, 2026-12-13, after reading Kapur–Sun–Wang** (§8.13; the dossier's `literature-notes.md`, batch 12):

96. **A comprehensive system's degenerate branches are solved as new systems** (user: "As new systems (Recommended)").
    - For a target with several equations, Kapur–Sun–Wang's algorithm runs with that target as the only unknown and the later targets as parameters. Its main branch gives one equation for the target where its leading coefficient h ≠ 0, which the parameters gate solves with h ≠ 0 kept.
    - Each degenerate branch adds its equation hᵢ = 0 to the piece, and the whole decomposition solves it again. No radical ever enters a condition.
    - The recursion ends because each step adds an equation not in the ideal.
    - A point the main branch misses comes from a degenerate branch, and stays listed unless it is proven inside a shown piece.

**User, 2026-12-13, after step 4** (§8.14):

97. **Step 5 is built in full, ANewDsc included** (user: "Full step 5 with ANewDsc").
    - It brings the two exact fixes the second review's evaluation confirmed: over ℝ, points are matched without isolating each eliminant over ℂ, and only f's real roots are isolated.
    - It brings ANewDsc, Sagraloff–Mehlhorn's isolation, with a deterministic choice of admissible points in place of Kobel–Rouillier–Sagraloff's random one.
    - The technique's detail is designed after reading Sagraloff–Mehlhorn (arXiv:1308.4088, fetched) and Rouillier–Zimmermann 2004 (to be brought by the user), and the user approves it before the build (decision 82).
98. **One W2e pull request, after step 5** (user: "After step 5 (Recommended)"). Before it opens, Playwright runs on the Equation page for the newly solved cases (Cyclic-6, Eco-8, Cyclic-4), and AGENTS.md is re-read.

**User, 2026-12-13, after step 5's measurements** (§8.15; the dossier's `step5.md`):

99. **ANewDsc is dropped from W2e** (user: "Drop it from W2e (Recommended)"; amends decision 97).
    - Measured first: once the root bound is tight, plain Descartes isolation is 0.6–4% of each of the four cases. ANewDsc could only speed up that share.
    - Step 5 is the three exact fixes below plus decision 97's real-only work over ℝ.
    - ANewDsc stays a candidate for a case whose measurement shows a need.
100. **The root bound is the smaller of Cauchy's and Fujiwara's** (user: "Smaller of the two (Recommended)").
    - Fujiwara's bound is rounded up to a power of two. Both are proven bounds.
    - Isolating intervals, which answer documents carry, change only where Fujiwara's is smaller. The throwaway experiment changed 7 runs (14 responses), 2 decisions and 40 base vectors, with the visible text unchanged in all. They are listed, checked and re-recorded.
101. **The Sturm cross-check is replaced by a recheck of the Descartes certificate** (user: "Recheck Descartes (Recommended)").
    - Real isolation records every final interval of its subdivision with its claimed count, 0 or 1.
    - A separate routine checks the certificate:
      - it recomputes each interval's count from f;
      - it checks that the intervals tile the range;
      - it checks that the bound holds;
      - it recounts the roots.
    - Outputs are unchanged. Work pins move wherever real roots are isolated and are re-pinned.
102. **Fujiwara's bound is rounded tightly, to 2^(k+1)** (user: "Tight, 2^(k+1) (Recommended)"; completes decision 100).
    - Decision 100's counts came from an experiment that rounded to 2^(k+2).
    - With the tight rounding, 37 recorded runs (72 responses: most also through the page), 18 decisions and 78 base vectors change. Each change is only the isolating interval of the same real root, or the certified disk of the same complex root (6 base vectors' root arithmetic). They are re-recorded (the dossier's `step5-changed-vectors.md`).
    - **Corrected:** the copy button's LaTeX includes the interval. So 19 runs' copy text changes ("in (0, 25177/2048)" becomes "in (0, 16)" for S4), against 4 with the looser rounding. The rows on screen change in none.
103. **The spike's recorded CAD answers take the engine's new intervals** (user: "Option 2").
    - `benchmarks/spike1/expected.json`, written by the retired TypeScript engine, differed in 5 of its 6 CAD answers. Only the roots' `lo`/`hi` changed: the same polynomials, root counts and signs.
    - Those five take Rust's output. AGENTS.md's sentence on spike parity is unchanged.
    - Its wording is discussed with the user at the end of this gate.
104. **No parity with TypeScript for Equation** (user: "we finished with typescript so no longer we compare anything to it or even maintain parity at all").
    - AGENTS.md drops its spike-parity clause.
    - Its Native-core "Parity" bullet becomes a rule: Equation is never compared with TypeScript, and its recorded vectors are its own outputs, changed only with the user's approval.
105. **The spike's output checks are removed** (user: "Remove them (Recommended)"): the parity test, the two WebAssembly parity steps and `expected.json`. The spike stays a timing workload. This is in its own pull request after W2e (user: "Their own PR after W2e (Recommended)").
106. **Equation's recorded vectors stay as its own record** (user: "Keep, reword only (Recommended)"). The TypeScript and "referee" wording leaves their names and comments, in the same follow-up pull request.
107. **W2 closes with one pull request** (user: "One close-out PR (Recommended)", 2026-12-13, after #112 merged): the close-out records together with decisions 105–106's cleanup (§9).
108. **L430 over ℂ is profiled once at the close** (user: "Profile it now (Recommended)"), since W2 claims it and step 5 replaced what stopped it in W2a. It still stops (§9.2) and stays parked for W4 and W5.
109. **F4 with the Gröbner walk is closed by measurement, and W2e's three stopped systems go to SLOWRUNS1** (user: "Close F4, stops to SLOWRUNS1 (Recommended)"). Gate 0 found Gröbner bases a small share of every system, and step 3's certified signature bases replaced the planned F4. Katsura-8, Cyclic-7 and ipp are recorded with their measured causes (§9.3) for SLOWRUNS1, which profiles leftovers and names their owners.

The evaluation's other outcomes need no decision (both reviews agree, and outputs are unchanged): known zeros carried per cell; exact zero decisions in the field; a stack sign sweep; signed resultants and a local Sturm–Tarski query for hard signs; adaptive precision from 64 bits with quadratic interval refinement; Liouville's bound only as a counted fallback; separate refinement caches for the solver and the verifier.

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

## 5. W2b: number fields

Handoff: [w2b-number-fields-handoff.md](w2b-number-fields-handoff.md). Gemini's review and its evaluation: `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2b-number-fields/` (`gemini-review.md`, `review-evaluation.md`).

### 5.1 The review's outcome

- **A soundness bug in the draft of Belabas's method was found and fixed.**
  - **The bug:** when ℤ[θ′] is smaller than the ring of integers O_K, a true factor's coefficients of the logarithmic derivative (CLDs) can lie outside ℤ[θ′]. Their lattice vector is then not short, and the cut could drop a true factor.
  - **The fix:** every CLD and every rebuilt factor is multiplied by M′(r_a) mod p^a, because M′(θ′)·O_K ⊆ ℤ[θ′] (Euler's lemma). It needs no maximal order and no integer factoring.
- **The lattice is kept small:**
  - the CLD columns are windowed through the reduced basis of 𝔭^a, as W2a scales its columns;
  - the kept vectors may be projected back to ℤ^r after each cut (built as W2a: columns kept; §5.2).
- **Two of the review's claims were corrected:** Dedekind's cubic as a denominator case, and the converse of the primitive-element gcd test (`review-evaluation.md` §3).
- **The sources the user brought were read:** Belabas 2004, BHKS 2009, and Encarnación 1995 (`review-evaluation.md` §5). They correct the review in five places:
  - **Which method wins where is reversed.** Belabas expects Trager's method to be faster when deg f is small against d, and uses it when 3·deg f < d. His relative method wins on Φₙ(X + Y) over small fields. Decision 11's measurement settles it.
  - **The M′(θ′) multiplier is not in the papers read.** It rests on Euler's lemma, proven here. Belabas multiplies by a rational multiple of the index instead.
  - **"CML" is not Belabas's term.** The projection is his Strategy A (BHKS's Proposition 5.2); he found Strategy B, decreasing p-adic precision, faster.
  - **The density of degree-one primes** is more than 1/d (Belabas's Remark 3.5), sharper than Gemini's 1/d!.
  - **The reduction of 𝔭^a uses |·|₂, not T₂.** That is Belabas's choice too, so that an integral LLL applies.
- **K's arithmetic keeps θ as given, integral or not** (Encarnación 1995: converting to an integral generator costs O(n⁵) against O(n³)). Only Belabas's lattice uses θ′.

### 5.2 The design (draft, revised by the review)

Notation: K = ℚ(θ). M ∈ ℤ[z] is the monic integral minimal polynomial of θ′ = ℓθ, where ℓ is the leading coefficient of θ's primitive minimal polynomial. d = [K:ℚ] and n = deg f.

**`number_field.rs`:** K's arithmetic, lifted from `decision/number_field_zeros.rs`:
- elements as polynomials in θ with rational coefficients (as today's code), with θ kept as given;
- the inverse, and division, Euclid's gcd and square-free part in K[y];
- the norm Res_z(M, F) by exact evaluation and interpolation.

**`primitive_element.rs`, a tower (decision 14):**
1. Each generator γⱼ's minimal polynomial is factored over K_{j−1} by `factor_over_k`.
2. The factor h vanishing at γⱼ is picked by certified disks, exactly as in the zero assignment.
3. If deg h = 1, γⱼ ∈ K_{j−1}.
4. Otherwise θⱼ = θⱼ₋₁ + cⱼγⱼ, with cⱼ = 1, −1, 2, −2, …:
   - its characteristic polynomial has degree D·deg h and, when square-free, is its minimal polynomial;
   - γⱼ is the root of the linear gcd of mⱼ(y) and μⱼ₋₁(θⱼ − cⱼy) over ℚ(θⱼ). A gcd that is not linear moves to the next cⱼ.

Every γᵢ = Pᵢ(θ) is checked exactly: M divides mᵢ(Pᵢ), and Pᵢ(θ)'s disk lies in γᵢ's isolating region.

**`trager.rs`:** f is made monic over K, then multiplied by one rational denominator.
1. **The shift:** s = 0, 1, −1, 2, … The first s whose norm modulo one word prime is square-free at full degree is certified good, so no integer norm is built for a bad s. There are at most C(d,2)·n² bad shifts.
2. **The factors:** N is factored with `factor_q`, which takes W2a's large path when N has many modular factors. The gᵢ come from gcds in K[y].
3. **The proof:** each gᵢ is irreducible because N(gᵢ) = Nᵢ is irreducible over ℚ, and the product is checked exactly.

**`relative_van_hoeij.rs`:**
1. **The prime:** degree-one primes 𝔭 = (p, θ′ − r), with gcd(M, M′) = 1 mod p, lc(f)(r) ≢ 0 and f mod 𝔭 square-free. Several are sampled, with Musser's degree sets intersected.
2. **Lifting:** r is lifted to r_a by Newton's method, then W2a's `hensel_lift_exponent` lifts f's factors over ℤ/p^aℤ.
3. **The CLDs:** each is multiplied by M′(r_a). Each coordinate in the power basis of ℤ[θ′] is at most B_coord = n·‖M‖₁·Σₛ‖f^σₛ‖₁ ≤ d·n·‖M‖₁·B₁(f, M), derived by Lagrange interpolation over the embeddings (`review-evaluation.md` Q3).
4. **The lattice:**
   - B, an LLL-reduced basis of 𝔭^a ∩ ℤ[θ′], and the integer matrix A = p^a·B⁻¹;
   - each CLD coefficient j gives d columns, one per coordinate u: the residues c·A₀ᵤ mod p^a, scaled as W2a scales its columns (bound Gᵤ = B_coord·Σ_k \|A_{k,u}\|);
   - the cut bound r + Σᵤ E_u², with E_u = ⌈2^w·B_coord·Σⱼ\|A_{j,u}\|/p^a⌉ + r/2;
   - the columns are kept, as in W2a; projecting back to ℤ^r (Belabas's Strategy A) was not needed at these sizes and is left for measurement.
5. **The rebuild:** each part's product is multiplied by M′(r_a)·lc(f)(r_a), and each coefficient is recovered by rounding against B. Each candidate is proved by exact division in K[y]. A failed rebuild at a low precision proves nothing.

**`factor_over_k`:** square-free decomposition, then `Factoring.nf: NfMethod { Trager, RelativeVanHoeij }`, the default set by measurement (decision 11).

**The zeros:** several generators go to one field through the primitive element. As built, f ∈ K[y] takes route (a); route (b) is left open (§5.5):
- **(a) Today's route:** the norm factored over ℚ, gcds in K[y].
- **(b) Factor first:** factor over K. Each irreducible g gives h, the square-free part of N(g), which is irreducible over ℚ, so no factoring is needed.

**The assignment of h's roots:**
- by certified disks of g and h/g, as today;
- with three exact shortcuts:
  - a g over ℚ takes all of h's roots;
  - a linear g's root is its own value;
  - the search stops once deg g roots are proven (decision 17).

### 5.3 Deferred unless measured

- A modular gcd in K[y] (decision 15).
- A reduction of the defining polynomial, and a multimodular resultant (decision 16).
- Composed sums (W4).

### 5.4 Results

W2b was built on `claude/w2b-number-fields`. The dossier is `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2b-number-fields/`.

**What was built** (in `crates/rezanova-equation/src/core/`):

| Module | What it does |
| --- | --- |
| `algebra/number_field.rs` | K = ℚ[z]/(m): field operations, K[y] division, Euclid's gcd, Yun's square-free decomposition, the shift f(y + c), the norm by resultants at points and interpolation |
| `algebra/trager.rs` | Trager's method, the shift certified square-free modulo a word prime |
| `algebra/relative_van_hoeij.rs` | The relative van Hoeij: degree-one primes with Musser's degree sets, lifting through r_a, CLDs times M′(r_a), W2a's lattice and cut, the rebuild by rounding against 𝔭^a's reduced basis times M′(r_a)·D, proof by exact division |
| `algebra/number_field_factor.rs` | `factor_over_k`: square-free parts, then the method in `Factoring.nf` |
| `decision/primitive_element.rs` | The tower (decision 14), every image checked exactly and by disks |
| `decision/number_field_zeros.rs` | The one-field splitter shared by one and several generators, with the exact-count stop (decision 17) |

**Measured** (`tests/number_field_measure.rs`, `measure-report.md` in the dossier):
- **31 stress polynomials:**
  - Swinnerton-Dyer polynomials over subfields;
  - Belabas's Φₙ(y + θ) over ℚ(√2), ℚ(∛3), ℚ(ζ₅) and ℚ(ζ₇);
  - (y − θ)(y + θ) over ℚ(2^(1/16)).
- **Both methods give the same factors on every one.**
- **The relative van Hoeij is faster on 24 of 31,** by up to 636 times: S₄ over ℚ(√2, √3, √5) takes 7.1·10⁶ units against Trager's 4.5·10⁹.
- **Trager is faster on small polynomials over larger fields:** (y − θ)(y + θ) over ℚ(2^(1/16)), and Φ₈ and Φ₁₂ over ℚ(√2) and ℚ(ζ₇). This is Belabas's own observation.
- **L² inside the relative van Hoeij:** 3% less total work, better on 10 of 31, about the same native time (decision 21).

**The recorded runs:**
- **Every one of the 23,018 vectors gives byte for byte the same output** as main's, with either method.
- **Work** (decision 19, re-pinned with the relative van Hoeij):

  | Pin | Main | W2b |
  | --- | --- | --- |
  | Base | 599,495,158 | unchanged |
  | Polynomial | 23,601,759 | 23,482,619 |
  | Responses | 91,189,800,136 | 91,057,814,628 |

- **Searches with several generators:** 365 searches, from 154.7M units to 34.9M. L417 over ℂ saves 57M per run.
- **The primitive element is now most of that cost,** and some small searches cost slightly more than the tensor norm did (up to 0.23M units each).

**The benchmark** (decision 20):
- w2-numfield-004 (complex) and w2-numfield-005 are added; both pass.
- Every other grade holds.

**Mutations** (`verification-summary.md` in the dossier): five, each now caught by a unit test on a finite budget. Three needed new or tightened tests:
- **CLDs without M′(θ′) (the review's C1).** Over ℚ(√5) the mutation survived: the index [O_K : ℤ[√5]] is 2, so twice each true vector is still short and the cut's slack keeps it. Over ℚ(θ) with θ = 1000·√5 the index is 2000, and the mutated method calls Φ₁₅ irreducible, while Trager finds its two quartics. C1 is a correctness fix that shows only when the index is large; that case is now a test.
- **A partition accepted without exact division.** The lattice's precision already exceeds the rebuild bound, so on the stress set it offers only true partitions and the mutation survived. A test now offers every partition of Φ₁₅'s four modular factors over ℚ(√5) to the proof step. Only the true one and the whole are proved.
- **The primitive element without its square-free check.** The test with a non-primitive first multiplier caught it, but by running out of memory: isolating the roots of a square never separates its double roots. That test now runs on a finite budget and stops.

### 5.5 Open

- **Route (b) for the zeros** (factor over K first, then the norm of each factor) is not built; route (a) is what runs.
- **Two of the three assignment shortcuts are not built:** a factor over ℚ, and a linear factor. The exact-count stop is built.
- **A cache of the primitive element within one run** would remove the repeated tower in searches that recur.
- **Belabas's Strategy B** (decreasing p-adic precision), and the projection of Strategy A, are left for measurement.
- **CAD's fibers** still use the tensor-product norm (W2e or W3).


## 6. W2c: several variables

Handoff: [w2c-several-variables-handoff.md](w2c-several-variables-handoff.md), revised against twelve papers before review. Gemini's review, its evaluation, the profile and the notes on every paper read (Lee 2013 included): `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2c-several-variables/` (`gemini-review.md`, `review-evaluation.md`, `profile.md`, `literature-notes.md`).

### 6.1 The review's outcome

- **Lecerf 2010 runs modulo one word prime** (the review's first correction, proven in `review-evaluation.md` A1). For p ∤ lc_y(F)(0)·Res(F(0, y), F_y(0, y)), the fibre's ℚ-factors lift in F_p[[x]][y] and the kernel is taken there. A kernel of dimension 1 proves irreducibility with no rational arithmetic; otherwise only the recombined groups are lifted over ℚ, and the exact product decides.
- **A fixed absolute work cap per factorization** (its third correction). A stop on the cap keeps today's path; running out of the run's budget is a run stop, as everywhere.
- **Three or more variables: Lee's hybrid, with Lecerf 2007 as a fallback** (its fourth correction; decision 26). Lee 2013, read for decision 28, shows two things the review missed:
  - its leading coefficients come from Kaltofen's method, which needs no factoring of lc_x(F) but is often partial, so a multiplier can remain;
  - its Algorithm 9.2 returns "failure" when the bivariate and multivariate factors do not correspond, so fallbacks are required.
- **Already in today's code:** the review's "divide-by-zero" in the quadratic closed form (`cad/region.rs` lowers the degree first) and its curtain detection for equational constraints (`cad/decompose.rs` recomputes the full projection).
- **Eleven of the review's claims were corrected** (`review-evaluation.md` §3).

### 6.2 The design

**The working type.** `cad/recursive.rs` (`RPoly`, recursive dense over ℤ) moves to `algebra/recursive.rs`; `cad::recursive` re-exports it, with no behaviour change. Every shape in the profile already lives in it: CAD's projection holds the two 7-variable resultants of degree 45 as `RPoly` today.

**`factor_zx(ctx, F)`** returns F's irreducible factors over ℤ with multiplicities, primitive and with a positive leading term, in a deterministic order. Every call runs under the cap.
1. **Clean-up:** drop absent variables; split off the content with respect to a chosen variable, factored recursively.
2. **Square-free decomposition** (Yun, with the subresultant gcd; a modular gcd only if measurement asks, Q4).
3. **One variable:** W2a's `factor_q`.
4. **Exact shortcuts:**
   - **deflation** (decision 27): F = G(x₁^q₁, …) with qₖ the gcd of xₖ's exponents. G is factored, and each factor is factored again after the substitution;
   - **linear in some variable:** irreducible once primitive in it;
   - **quadratic in some variable:** it factors exactly when the discriminant is a square in ℤ[the others], found by an exact square root and checked by squaring.
5. **Images** (Lee's conditions): a point, zero coordinates first, keeping every partial degree needed, the image square-free and primitive in the main variable. An irreducible univariate image, or for three or more variables an irreducible bivariate image, proves F irreducible.
6. **The general methods** (§6.2.1–6.2.4), chosen by `Factoring.mv`, whose defaults are set by measurement (decisions 22 and 26).
7. **The product is checked exactly.** Each factor is irreducible by its image certificate: its image is irreducible with the main variable's degree kept, and F is primitive in that variable.

#### 6.2.1 Two variables: Lecerf 2010 (`lecerf.rs`)

In the paper's notation: y main, the series in x, d_y ≤ d_x after exchanging the variables if needed.
1. **The shift:** x ↦ x + b with b = 0, 1, −1, 2, …, until Hypothesis (N) holds (at most 2·d_x·d_y + 1 tries).
2. **The fibre:** F(0, y) factored over ℚ (W2a), never modulo p.
3. **The prime:** the first word prime p with p ∤ c(0)·Res(F(0, y), F_y(0, y)).
4. **Lifting** of the fibre factors, reduced mod p, in F_p[[x]][y] to x^(d_x + 1). They need not stay irreducible mod p.
5. **BHKS's check:** the Newton-polygon equations on the coefficients of Φ(Fⱼ) at the same precision (BHKS Lemmas 3.1, 3.4 and 4.2). Nothing is lifted further.
6. **Lecerf's system:** the map D (Lemma 3) and its kernel mod p (Proposition 1 over ℚ, the inclusion of the true vectors mod p).
7. **The recovery (Algorithm 3):**
   - t = 1: F is irreducible;
   - otherwise stop unless the entries are 0/1 and partition {1…s};
   - lift the t groups' products over ℚ to x^(d_x + 1), rebuild c·∏ as primitive parts, and check the exact product.

   A stop means a bad prime: the next prime is tried, then, after a fixed count, the kernel over ℚ.
8. **Shift back.**

#### 6.2.2 Wang's EEZ (`wang_eez.rs`)

From a univariate image, in two or more variables.
1. **The leading coefficient** lc_x(U) = Ω·∏Fᵢ^eᵢ, factored by `factor_zx`.
2. **The point:** lc_x(U)(a) ≠ 0, the image square-free, every partial degree kept, and Wang's condition (2), tested with gcds (Javadi and Monagan's Algorithm 4). Points come from a fixed sequence.
3. **The image** factored with `factor_q`; several points, keeping the fewest factors (speed only).
4. **The distribution** in reverse order, one copy of Fᵢ(a) divided out at each assignment; a content δ handled by Wang's three steps.
5. **Lifting** one variable at a time, one degree at a time, with the known leading coefficients imposed before each step. The Diophantine equations are solved recursively over the variables (Geddes, Czapor and Labahn's Algorithm 6.2, as Lee uses it), modulo p^k with p^k above twice the multivariate Mahler bound, adjusted for any multiplier (`review-evaluation.md` Q5).
6. **The check:** primitive parts and exact division; extraneous factors recombined by subsets (TRUEFACTORS, with primitive parts).
7. **The fallback** after a fixed number of points: the imposed leading coefficient (U times lc^(r − 1)) with subset recombination, then, within the cap, Javadi and Monagan's substitution xᵢ ↦ x + cᵢxᵢ.

#### 6.2.3 Three or more variables: the hybrid (`hybrid.rs`, decision 26)

1. **The bivariate image** f = F(x₁, x₂, a₃…aₙ) under Lee's conditions, factored by §6.2.1 (or §6.2.2, whichever `Factoring.mv` sets for two variables). One factor proves F irreducible.
2. **The leading coefficients** by Kaltofen's method (Lee's Algorithm 6.11): the square-free parts of the bivariate factors' leading coefficients, a standard GCD-free basis, and its elements Hensel-lifted to factors of sqrf(lc_{x₁}(F)). It gives up, with the whole leading coefficient as the multiplier, when sqrf(l)(a) ≠ sqrf(l(a)). Any multiplier m is imposed: F times m^(r − 1), and every factor's leading coefficient times m.
3. **Lifting** x₃…xₙ as in §6.2.2 step 5 (Lee's Algorithm 6.8).
4. **The check:** primitive parts and exact division.
5. **On failure** (the factors do not correspond, or a division fails):
   - another point, up to a fixed count;
   - then the imposed leading coefficient with subset recombination of the bivariate factors, while 2^(r − 1) stays under a fixed limit;
   - then Lecerf 2007's Algorithm 1.

It is measured against plain EEZ from a univariate image (§6.2.2).

#### 6.2.4 The fallback: Lecerf 2007's Algorithm 1 (`lecerf2007.rs`, decision 26)

1. **Reach Hypothesis (H):** zᵢ ↦ zᵢ + βᵢy with B(β) ≠ 0, then a shift off the discriminant.
2. **Factor** F(0…0, y) over ℚ and lift to (z)^(2d).
3. **The system D_σ** with the Euler operator, its kernel mod p (the argument of §6.2.1).
4. **The groups** lifted over ℚ to (z)^(deg + 1), the exact product checked, the change undone.

It never runs first, because the change makes sparse inputs dense. Under the cap it stops on such inputs, and the caller keeps today's path.

#### 6.2.5 The wiring (decision 23)

- **CAD's projection:** each primitive part is factored before the coprime basis. Distinct irreducible factors are coprime already, so the basis only removes duplicates; factors of degree ≤ 2 in xₖ get closed forms through today's `section_bound`. Valid by McCallum, Parusiński and Paunescu (2019, Definition 2.1 and Algorithm 1). E, the constraint's factors, becomes the irreducible basis elements dividing it; today's curtain check applies to each.
- **The cells:** the same on the bivariate basis in (x, p).
- **The product split:** a side not written as a product is factored, and each factor with positive degree in the target is decided as a written product's are today. A content in the parameters is refused, as today.
- **On a stop on the cap:** today's path is kept in all three places (the unfactored square-free part; no split).
- **Every recorded output that changes** is listed, checked by the engine's verifiers and by hand, approved by the user, and re-recorded. Unchanged outputs stay byte for byte.

### 6.3 Deferred unless measured

- Lee's four heuristics that shrink the multiplier, and Lucks' sparse lifting.
- Javadi and Monagan's sparse p-adic lifting of integer coefficients against a guessed bound.
- Newton-polytope irreducibility tests and convex-dense factorization (Berthomieu and Lecerf 2012; decision 27).
- A modular gcd (Brown) or EEZ-GCD in several variables.
- Monagan–Tuncer and other sparse Hensel lifting (decision 22).

### 6.4 Tests and measurement (planned)

- **The stress set,** each factorization known by construction or proven by hand:
  - products of dense polynomials in 2–5 variables of degree ≤ 6, and of dense bivariate polynomials of bidegree (8, 8);
  - leading coefficients that depend on the other variables, Wang 1978's example among them (leading coefficient 4yz²(y + z)²(y − z));
  - polynomials irreducible over ℚ whose images split at every point or modulo every prime: (x + y)⁴ + 1, S₄(x + y);
  - Lee's 2x²y − x² + 6xy − 44y + 1 (irreducible, f(x, 0) splits);
  - Gao's (y² − x)² − 2(x + 1)² (irreducible over ℚ, splits over ℚ(√2));
  - Fateman's f·(f + 1) with f = (1 + x + y + z)²⁰ + 1: Φ₈(t)·Φ₄₀(t)·(t²⁰ + 2) with t = 1 + x + y + z;
  - Wang 1978's fifteen polynomials; the papers' sharpness families; many factors at the evaluation point; squares and contents;
  - the profile's 22 factorizable polynomials and the two 7-variable resultants.
- **Differential tests:** Lecerf, EEZ, the hybrid and Lecerf 2007 agree on every case where each runs, and every factor is checked by exact division.
- **Measurement** (`tests/multivariate_measure.rs`): work and native time per method and shape. The user sets the defaults and the cap.
- **Mutations,** each caught on a finite budget:
  1. the kernel's dimension not checked;
  2. a modular kernel accepted without the exact product;
  3. a prime dividing the resultant accepted;
  4. EEZ without its leading coefficients;
  5. an extraneous factor accepted without exact division;
  6. the hybrid without Lee's degree conditions;
  7. the projection's factors not made coprime;
  8. the product split taking a factor free of the target;
  9. deflation without the second factoring step;
  10. the methods forced to each other (answers identical).
- **The recorded vectors:** every changed output listed and approved; the work pins re-pinned with approval.
- **Playwright** on the Equation page for the new cases and a few changed outputs.

### 6.5 The build, and where it differs from §6.2

The factorizers are in `crates/rezanova-equation/src/core/algebra/`: `factor_multivariate.rs` (`factor_zx`), `lecerf.rs`, `wang_eez.rs`, `hybrid.rs`, `lecerf2007.rs`, with `mv_hensel.rs` (lifting modulo p^k with known leading coefficients), `mv_recombine.rs` (the prime, the lift-and-prove step, the subset fallback), `bivariate_series.rs` and `multivariate.rs`. `Factoring` gains `mv2` (`Bivariate::{Lecerf, Eez}`) and `mvn` (`Several::{Hybrid, Eez}`); their defaults are EEZ and the hybrid (decisions 29 and 30, by measurement). `Ctx::capped` is the absolute cap (A3): a stop on the cap gives `None` and is cleared, a stop of the context's own budget is kept.

Where the build differs from §6.2, with the reason:
- **Lecerf 2010, step 7:** a bad prime is followed by the next prime, never by the kernel over ℚ. Bad primes divide a nonzero minor of the fixed rational system, so they are finitely many; the kernel over ℚ was not needed.
- **EEZ, step 4:** a point whose image has a content δ ≠ 1 is skipped rather than handled by Wang's three steps (speed only; such a point stays usable by the fallback).
- **EEZ, step 7:** Javadi and Monagan's substitution xᵢ ↦ x + cᵢxᵢ is not built; after the subsets the fallback is Lecerf 2007, as for the hybrid.
- **The hybrid, step 2:** Kaltofen's step also gives up (multiplier l) when s(y, 0) is not primitive or lc_y(s) is not an integer, so that the basis lifts with integer leading coefficients.
- **Lecerf 2007, step 4:** the groups are rebuilt by `mv_hensel` with κ = lc_y imposed on every group (F times κ^(t − 1)) and proven by exact division, instead of a lifting over ℚ to (z)^(deg + 1). After 16 bad primes it stops with a verification failure, which would mean a bug, not an unlucky input.
- **A square-free certificate before Yun** (new): F primitive in v is square-free when an image in v of full degree is square-free (a repeated factor keeps its positive degree in the image); up to eight images are tried before Yun. Yun's subresultant gcd cost 100M of 101M work units on a product of three factors in four variables; the certificate costs a few univariate gcds.
- **The lifting's residuals** (speed only): GCL's Algorithms 6.4 and 6.2 recompute the whole error as a product at every degree, O(d) full products per variable. `mv_hensel` computes only the coefficient of vᵐ, by convolution with running prefix products, and keeps each level's Diophantine data (the cofactor products' coefficients) for the whole stage. The equations and the result are GCL's.
- **The helpers' charging** (`multivariate.rs`): evaluation, shifts, coefficient extraction, truncation and residues walk the recursive tree and charge per node, instead of listing every term and rebuilding the polynomial one monomial at a time (`recursive::from_terms`, quadratic and charged only at the top level, which made Fateman's case run at about 5M work units a second against the engine's usual several hundred million). `from_terms` and `permute` themselves are unchanged, so CAD's work is untouched; W2c's code rebuilds polynomials with `multivariate::build` and `reorder` (sorted terms, O(T log T), one unit per term), which removed 81% of the time on Fateman's case at degree 24 (callgrind). `recursive::add` borrows its operands' coefficients instead of cloning them, with the same charges in the same order.
- **The product split** factors a side only when it is a polynomial in two or more variables: a side in the target alone is already factored by the univariate solver, so such equations keep their route.
- **The cap** is `Factoring.mv_cap`, 10⁸ work units (decision 31), applied by `factor_capped` at the three wiring points.

### 6.6 Results

W2c was built on `claude/w2c-several-variables`. The dossier is `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2c-several-variables/`.

**Measured** (`tests/multivariate_measure.rs`, the dossier's `measurement.md`):
- **213 distinct polynomials** reach the three wiring points from the recorded runs and the benchmark. All are small: at most 0.14M work units each.
- **Every setting gives the same factorization on every case**, the stress set included (the harness asserts it).
- **Two variables:** EEZ beats Lecerf 2010 on every dense product. Degree 8 with two factors: 2.9M against 14.1M units. Degree 6 with three factors: 1.9M against 14.7M.
- **Three or more variables:**
  - the hybrid beats EEZ on four of the seven harder cases, up to 2.1 times (three dense factors in three variables: 7.7M against 16.0M);
  - they tie on two;
  - EEZ is 6% lighter on Fateman's f·(f + 1) (102.7M against 109.4M).
- **Fateman's degree-40 product** factors in 0.85–1.4 s natively in release, down from 62 s before the speed work of §6.5.

**The recorded runs:**
- **18 runs change,** each real and complex, through the referee and the page: 72 entries in `responses.tsv`. Every change is a closed form or a split where a root-of or a radical of a square stood; each was checked by hand (`changed-vectors.md`). They were approved and re-recorded (decision 32).
- **Work pin of the responses:** from 91,057,814,628 units to 91,055,990,854. The wiring adds work, and the new closed forms save more.
- **Unchanged byte for byte, work included:** the base, polynomial and route vectors. The responses' tally holds (5,693 exact).

**The benchmark:** six cases with hand-derived answers, new and proposed for the user's approval with the pull request:
- `w2-mvfact-001` to `w2-mvfact-005`:
  - x² − a² = 0;
  - x(x + a) + b(x + a) = 0;
  - x⁵ − ax³ = 0;
  - (x² + a)² − 5(x² + a) + 4 = 0;
  - x² + (a + b)x + ab = 0.
- `w2-cad-003`: the region x² − y² > 0, x > 0, which is x > 0 and −x < y < x.
- **Five pass.** (x² + a)² − 5(x² + a) + 4 = 0 is a weaker form: the page writes √(1 − a) as √(−4(a − 1))/2, the same values unsimplified.
- **Every other grade holds,** and both WebAssembly builds give the pinned grades.

**Mutations:** 14, 13 of them caught (`verification.md` in the dossier).
- **The hybrid without Lee's stage-wise degree conditions survives by design.** The lifting's bounds are F's full partial degrees, so a degree dropped at a stage is still lifted correctly.
- **Four mutations needed targeted tests.** These are:
  - a partition without its exact product;
  - a candidate without exact division;
  - the hybrid without Kaltofen's leading coefficients;
  - the product split taking a factor free of the target.
- **Two prime checks survived at first** (a lifting prime, or Lecerf's prime, accepted when the image is not square-free modulo it). The word primes lie just below 2²⁶, so no case ever met a bad prime.
  - A test now builds (x − y)(x − y − p₀)(x + y² + 1), whose every image has a double root modulo the first word prime p₀, in two variables and, with z, in three.
  - Both mutated checks then fail with an error.

**Visual:** the six cases on the real Equation page (production build, Chromium). Each answer is "Verified exactly" in 0.1–0.2 s.

### 6.7 Open

- **Wang 1978's fifteen polynomials** are not in the tests: the paper's table was not available. The stress set uses Wang's leading-coefficient shape instead.
- **The parked slow runs were not run** (they stay parked until SLOWRUNS1, as above). Their recorded outputs may go stale where W2c applies; SLOWRUNS1 checks them.
- **√(−4(a − 1))/2 for √(1 − a):** the radical's simplification is the simplifier's (W5, SIMPLIFY-DESIGN1), not the factorizer's.
- **Monagan–Tuncer** (sparse inputs with many variables) waits until W2d or W5 meets them (decision 22).

## 7. W2d: CAD speed

The profile (`.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/profile.md`) put the stopping cases' work in four places:
- fibres over algebraic sample points (the tensor norm, its isolation and the candidates' filter);
- zero signs refined to Liouville's bound;
- the verifier's second decomposition;
- nonzero signs at high precision.

### 7.1 The reviews' outcome

Two outside reviews of the [handoff](w2d-cad-speed-handoff.md): review A (GPT Astra 6.3) and review B (Gemini). Both are kept verbatim, with one evaluation, in `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/`. The evaluation checked them exactly, against our code, by reasoning, and against two papers in hand (Strzeboński–Tsigaridas 2011, arXiv 1101.4369v2; McCallum–Parusiński–Paunescu 2019).

**Corrections to the handoff:**
- **The verifier is not a proof.** Step 2 checks one sample per cell of a second decomposition built from the rows' polynomials. With early truth, one padded point stands for a whole cylinder. An answer wrong inside a cell, away from its sample, passes. This is re-derivation strength, as the module says (decision 39).
- **The top level already lifts only the equational constraint's sections,** and its sectors are false (`cad/decompose.rs`). The handoff's §3 omitted this.
- **"Quantifiers lifted in full, every cell, no early truth" holds only for quantified problems.** Quantifier-free problems get early truth and the constraint reduction in the verifier too (`decompose(store, &p, quantified)`). The draft's §6.4 item 3 ("the full lifting, every cell") would have removed that, so it is withdrawn.
- **Trial evaluation and simple sector samples are already in place:**
  - every cell evaluates the formula three-valued with the signs known so far;
  - bound levels stop at the first deciding cell;
  - `sector_sample` takes integers outside the roots and `simplest_between` inside.
- **The draft's homogeneity had a parity error.** Scaling by 1/|v| > 0 flips no sign, for any degree.
- **A separation bound is not a starting precision.**
- **sotd was misdefined.** It sums the total degrees of the monomials of every projection set.
- **"Strzeboński's exact zero test" is not a named method.** Strzeboński 2006 is validated numerics with an exact fallback.
- **Case 8's equality point gave the minimum.** It was corrected in the benchmark.

**Papers brought by the user afterwards** (read in full where cited):
- **Davenport, Nair, Sankaran and Uncu, ISSAC 2023** (arXiv 2302.05813v2), "Lazard-style CAD and equational constraints": it confirms today's top-level constraint projection, P_L(E) ∪ {res(e, g)}.
  - **Off curtains:** Theorem 3.3 (Brown–McCallum form; the Lazard form is Nair's thesis, Chapter 4) makes every g sign-invariant on the sections of E.
  - **On curtains:** E's lex-least valuation is constant on the cells, which makes it Lazard-delineable (McCallum–Parusiński–Paunescu, Definition 2.10). So a curtain shows at every sample of its cell, and our fallback to the full projection (valid by McCallum–Parusiński–Paunescu) is sound.
  - **Further results, recorded for W3 (§7.4):**
    - at point curtains, lifting by f_α·g_α keeps the reduction (Theorem 4.1);
    - several constraints need a recursive operator and re-projection over curtains (§5).
- **Iwane, Yanami, Anai and Yokoyama, SNC 2009:** successive (tower) representation with dynamic evaluation, against primitive elements' swell (decision 45).
- **Strzeboński–Tsigaridas, ISSAC 2011, the published version:** the same theorems, remark and tables as the arXiv copy.
- **Not CAD:** arXiv 2410.23948 (machine learning for symbolic integration). The ordering paper (Pickering et al. 2024) is still to come.

**From Strzeboński–Tsigaridas 2011:**
- **Bounds:** the norm method costs Õ_B(N¹⁰) (Theorem 8), Sturm Õ_B(N⁸) (Theorem 10), and Sagraloff's modified Descartes Õ_B(N⁷) (Theorem 11).
- **Timings (§5):** the norm is faster at low extension degree, and direct isolation as the degree grows.
- **So the crossover is measured** on our own fibres (decision 38).

### 7.2 The design

#### 7.2.1 Fibres over a lazy field (decision 38; one algebraic coordinate, decision 46)

This subsection applies as written to cells whose sample has **one** algebraic coordinate α, where K = ℚ(α) is built from α's minimal polynomial directly. Cells with two or more go to the tower (§7.2.6, decision 46); W2b's primitive element is not used in lifting.

A cell whose sample has algebraic coordinates α = (α₁, …, α_{k−1}) gets a field K = ℚ(θ) ⊇ ℚ(α) only when one of its children is lifted. That is, never for a level-n cell, and never for a cell whose truth is already fixed.
- **K is W2b's tower:** `decision/primitive_element.rs::primitive_element`, with arithmetic and gcds in `algebra/number_field.rs`.
- **The fibre f(α, xₖ)** has its coefficients reduced in K. If every coefficient is 0, the fibre is nullified, and the Lazard evaluation gives its sections, as today.
- **Degree 1, a·xₖ + b with a ≠ 0** (decided exactly in K): the root is −b/a ∈ K.
- **Higher degree:**
  1. a square-free decomposition over K (`NumberField::square_free`);
  2. then gcd splitting across the level's basis polynomials into pairwise coprime blocks. Each block records the basis polynomials it divides, with their multiplicities.
- **The blocks' roots are distinct,** so ordering roots of different blocks by refinement always terminates, with no zero test. A root shared by two basis polynomials is found structurally, by their gcd over K. Today it is found by an exact comparison.

**Isolation of a block h ∈ K[xₖ]:**
- **(a) The repaired norm.**
  - Steps:
    1. N(h) = res_θ(μ, h) ∈ ℚ[xₖ];
    2. the real roots of its square-free part are isolated (`real_roots_z`);
    3. an isolator (l, r) is kept exactly when h(l) and h(r) differ in sign.
  - Correct because:
    - every root of h is a root of N(h);
    - an isolator of one root of N(h) holds at most one root of h, and that root is simple since h is square-free, so h changes sign across it;
    - l and r are not roots of N(h), hence not of h, so their signs are nonzero and decided by refinement.

  This is Strzeboński–Tsigaridas 2011, §3.2.
- **(b) Direct isolation over K.**
  - Descartes's rule on the Möbius transform (1 + u)^d·h((l + r·u)/(1 + u)), whose coefficients are elements of K.
  - Each coefficient's sign: exactly 0 if it reduces to 0 in K; otherwise refined until certain, which terminates because the value is nonzero.
  - The starting interval comes from a Cauchy bound on enclosures of the coefficients.

**Each root becomes today's exact value** (its minimal polynomial over ℚ, with an isolating interval), so the decomposition's data model is unchanged:
- **the minimal polynomial** is the irreducible factor over ℤ of the block's norm that changes sign on the isolator;
- **the norm** has degree deg h·[K:ℚ], far below today's tensor norm;
- **W2a's van Hoeij** factors it.

Whether a root keeps a relative form (its block over K) to skip that factoring is for the measurement (§7.3).

**Built (13/n): direct isolation for sectors-only stacks.** A bound level that lifts sectors only (§7.2.3) needs one rational in each sector, not the roots themselves. Over a sample whose polynomials depend on one algebraic coordinate θ once the rational coordinates are substituted, its sector samples come from `cad/field_roots.rs`, with no norm and no minimal polynomials:
- **Fibres:** each basis fibre becomes a polynomial in (z, x) = (x_j, x_k) over ℤ, with leading terms in x that vanish at θ dropped (exact: reduction modulo θ's minimal polynomial). A fibre that vanishes identically (nullified) sends the stack back to the norm route, where the Lazard evaluation is.
- **Gcds over K by specialized subresultants,** not Euclid in K[x]. Euclid in K[x] (inverses of leading coefficients) was measured first. On case 8 it spent 2·10¹⁰ units in three square-free reductions, its rational coefficients swelling.
  - **The subresultant PRS** of a and b runs over ℤ[z], with no inverses (`recursive::subresultant_prs`).
  - **Specialization:** subresultants commute with z ↦ θ while the degrees are kept. Over a field, the gcd's degree is the least j whose principal subresultant coefficient is not 0, and the gcd is then S_j.
  - **When the PRS is normal** (each degree one less than the last, from b on), S_j is its element of degree j. The gcd is then the element of least degree whose leading coefficient does not vanish at θ. A PRS that is not normal sends the stack back to the norm route.
- **Coprime parts:**
  1. each fibre is made square-free by its gcd with its derivative;
  2. it is then divided by the square-free part of its gcd with the earlier fibres' product, so the parts' roots are the fibres' distinct roots, each once.
- **Isolation and merging:**
  - each part is isolated over K (Descartes on Möbius transforms; exact zero tests in K);
  - overlapping intervals of different parts are narrowed until they are disjoint, which ends because their roots differ;
  - the samples are a rational below the first root, one strictly between each two neighbours and one above the last.
- **Why it is sound:** every sector of the stack gets a sample. A sample on a section would be harmless too, since any point's truth is computed exactly, but none is produced.
- **The setting:** `CadSettings::field_sectors`.
- **Tests:** unit tests check the samples against known roots (a double root, and a root shared by two fibres) and the route's refusals. Free cells' truths over ±√2 samples match the norm route and full lifting.
- **Results:**
  - recorded outputs and work pins are unchanged (no recorded run reaches the route);
  - case 8's solver now finishes. Its remaining cost was the verifier's full lifting, settled by decision 51 (§7.2.3).

#### 7.2.2 Signs (no decision needed; outputs unchanged)

**Known zeros:**
- at a section's sample, every basis polynomial recorded on the section is 0;
- on a nullified cylinder, the nullified polynomial is 0 at every sample.

Truth uses the original polynomials: the Lazard evaluation gives only the sections (McCallum–Parusiński–Paunescu 2019, Definition 2.6 and Remark 2.8).

**Built (10/n):**
- **The table:** each atom's dividing basis elements are found once per projection (the basis elements are primitive and irreducible, so b divides a exactly when b's pseudo-remainder of a vanishes).
- **The rule:** an atom is zero, with no sign evaluation, at a section of one of them, or on the stack over a cell where one of them is nullified.
- **Results:**
  - case 2 solves in 3.9·10⁹ units (7.4·10⁹ before);
  - case 5 drops to 11.7M (28.5M);
  - recorded outputs are unchanged, and the responses' work falls by 12M (`pins.md`).
- **The setting:** `CadSettings::known_zeros`.

**The stack sign sweep** (not built, decision 55).
- **Setup:** each basis polynomial g at level k that is tracked in the stack (all of them, except at a top level reduced by the equational constraint) has all of its real roots among the stack's sections, with multiplicities from the square-free blocks.
- **The sweep:**
  1. g's sign on the rightmost sector is the sign of its first nonvanishing coefficient at α. That is the leading coefficient, whose sign is known from lower levels, unless the leading coefficient vanishes at α; then the fibre computation decides it exactly in K.
  2. Moving left, the sign is 0 at a root of g, and it flips across a root of odd multiplicity.
  3. On the leftmost sector the result must equal (−1)^deg·sgn(lc). This is a built-in check, since complex roots come in pairs.
- **Soundness:** by continuity of g on each sector.
- **An atom's sign** is the product of the signs of its irreducible factors (basis polynomials, recorded at projection) and its constant.

**Exact zero decisions where the sweep does not reach.** These are a non-constraint polynomial q at a constraint's section β, the verifier's rows, and leading coefficients.
- β is a root of a square-free block h over K, with an isolator.
- Take g = gcd(h, q(α, ·)) over K. Then q(α, β) = 0 exactly when g has a root in β's isolator, which is a sign change of g there (g divides a square-free h, so its roots are simple).
- Otherwise the value is nonzero, and refinement decides its sign.

No Liouville threshold is needed. Liouville's bound stays only as a counted fallback, for a value no exact test covers.

**Built (16/n): exact zero decisions** (decision 53; `CadSettings::exact_zeros`):
- **The rule:** an atom's sign at a sample with an algebraic coordinate is first sought with enclosures of up to 64 bits (`sign::sign_within`), which decide every nonzero sign Gate 0 saw. Past that, the value is tested for zero exactly (`fiber::vanishes_exactly`). With the rational coordinates substituted, let x_j be the highest variable the polynomial depends on. The value is zero exactly when the fibre over α₍<ⱼ₎ vanishes identically, or α_j is one of its real roots: the fibre is computed with the sample's tower (§7.2.6) and compared with α_j exactly. A value that is not zero is then refined until its enclosure excludes 0, which ends, so Liouville's bound is not reached on this path.
- **This is the specialization form of the gcd test above.** The fibre's roots, compared exactly, stand in for the gcd over the field.
- **Tests:** on the circle x² + y² = 4, xy − 2 vanishes at (±√2, ±√2), a zero no enclosure decides. The decomposition and the verified answer are the same with the setting off, and the test itself is checked directly.
- **Results:**
  - **cases 1 and 3:** their decompositions now finish (1.4·10⁸ and 4.7·10⁹ units). Both then stop in describing the answer, as case 4 does (§7.4, decision 54);
  - **recorded runs:** outputs are unchanged; the responses' work rises by 236,332 units (+0.0003%), since an exact fibre test is sometimes dearer than refining a small zero. Re-pinned and checked with both digit sizes (`pins.md`).

**Built (17/n): adaptive precision, and Liouville's bound as the counted fallback** (decision 53):
- **Precision:** signs start at 32 bits and double. The plan's "from 64 bits" was changed by measurement: Gate 0 found every nonzero sign decided at 32 bits, so a higher start only adds cost.
- **Refinement:** every refinement path already uses quadratic interval refinement (SIGNREFINE1's default).
- **The other zero tests take the exact route** (`fiber::sign_exact`): the nullified-fibre test on coefficients, and the region builder's leading-coefficient test. Only the fibre filter's own test keeps Liouville's bound, since an exact test there would compute the same fibre; it is counted (`sign_liouville_fallback`).
- **Results:** zero signs fall from 51 to 29 in case 1 and from 431 to 253 in case 3, with total work about the same. Recorded outputs are unchanged; the responses' work rises by 229,768 units (+0.00025%), re-pinned with both digit sizes.
- **Why it is kept:** a zero refined to Liouville's bound has no useful cost limit (one sign took 8.4·10⁹ units in case 1). The exact test's cost is that of a fibre.

**Hard nonzero signs** (the signed resultant and the Sturm–Tarski query are not built, decision 55):
- **The signed resultant:** at a linear section, sgn q(−B/A) = sgn(res(A·x + B, q))·sgn(A)^deg q, when projection supplied the exact expression. In K, the value is computed directly.
- **A local Sturm–Tarski query:** the sign variations of the signed remainder sequence of (h, h′·q), at l minus at r, give sgn q(β). Signed remainders only, since pseudo-remainders can flip signs.
- **Adaptive precision** from 64 bits, doubling, with `algebraic/refine.rs::quadratic` on every path. Refinements are cached by exact root identity, separately for the solver and the verifier.
- **The modular nonzero filter is not built** (decision 47): no measured nonzero sign needed more than 32 bits.

#### 7.2.3 Bound levels (decision 41)

- **Sectors first:** a bound level's stack is tried at its sectors (rational samples) before its sections, and stops at the first deciding cell. This is sound, since ∀ and ∃ range over a finite set of cells.
- **Sectors only:**
  - the case: below a free cell, the bound block's formula (after negation normal form) is closed (≤, ≥, = joined by ∧, ∨) under ∀, or open (<, >, ≠) under ∃;
  - the rule: only sectors are lifted at the bound levels;
  - why it is sound: a nonempty open set meets a full-dimensional cell, which is a sector at every bound level, has a rational sample there, and is sign-invariant over the free sample (McCallum 1993; Strzeboński 2000; the papers are to be read).
  - In IMO P3, F ≤ M·Q² is closed under ∀. At M's algebraic section the bound fibres still have coefficients in ℚ(√2); the tower does not grow.
- **In `full` mode** (the verifier's quantified pass), every cell of a bound level was lifted at first, so that the verifier re-checked both changes. Since decision 51, the verifier's second decomposition lifts sectors only, and stops at the first deciding cell, wherever the solver's would (`CadSettings::verifier_sectors`). Elsewhere it still lifts every cell in order.
- **Built (12/n):**
  - **Eligibility:** the bound variables form one block, and every atom with a bound variable is ≤, ≥ or = under ∀, or <, > or ≠ under ∃.
  - **Settings:** `CadSettings::sectors_first` and `sectors_only`.
  - **Tests:** unit tests compare the answers and the free cells' truths with both settings off.
  - **Results:** the recorded pins do not move. Case 8 still stops: 97% of its work is now the isolation of norms of degree 120 (degree-10 fibres over M's degree-12 sections). Its sectors-only stacks need the roots' isolating intervals only, so direct isolation over ℚ(M) comes next (§7.2.1).

#### 7.2.4 Homogeneity for bound variables (decision 42)

**When it applies:** every atom is homogeneous of some degree dᵢ in a set S of variables, and every variable of S is bound.

**The split** is made on the outermost variable v of S; the other variables of S must be bound at or after v's block. Three cases:
- **v > 0 and v < 0:** every variable of S is scaled by 1/|v|. Since |v|^dᵢ > 0, no atom's sign changes, for any of the six relations, and v becomes 1 or −1.
- **v = 0:** substituted, and the split recurses on S ∖ {v}.
- **Combining:** the cases are joined by ∧ for ∀ and by ∨ for ∃.

**Proof:** for fixed v ≠ 0, ṽⱼ ↦ |v|·ṽⱼ is a bijection of ℝ through the later quantifiers.

**When every atom has even degree,** the v < 0 case equals the v > 0 case after ṽ ↦ −ṽ, and is dropped. IMO P3 then needs the cases c = 1 and c = 0.

**Outputs are unchanged** (truth values only). Region cones (free variables) and weighted homogeneity stay deferred (decision 48).

**Built (14/n), off by default (decision 52):**
- **The code:** `cad/homogeneous.rs`, called at the start of the solver's decompositions (not the verifier's second one, which re-checks it).
- **S:** the largest subset of the innermost block in which every atom is homogeneous. The pivot is its outermost variable, and the cases are joined inside the block's quantifiers.
- **Tests:** unit tests compare six verified answers with the split on and off (even and odd degrees, ∀ and ∃, two blocks), and check where it does not apply.
- **Measured on case 8** (IMO 2006 P3, the only bound-homogeneous case in the benchmark and recorded runs):
  - without the split, it solves in 10.1 s (4.63·10⁸ units);
  - with it as decided, it stops at 2·10¹⁰. The v = 0 cases' polynomials meet the main case's in the projection, whose cost rises from 1.5·10⁸ to 4.6·10⁹, and the field gcds take 1.5·10¹⁰;
  - without the v = 0 cases (sound where the formula is closed under ∀ or open under ∃, as v ≠ 0 is dense), it solves in 9.45 s (4.53·10⁸, 2% less).
- **Why the gain is small:** the plain CAD already exploits homogeneity. Projecting a polynomial homogeneous in the bound variables gives homogeneous polynomials, which factor into powers of a variable and polynomials in the free ones.
- **Recorded outputs and work pins** are unchanged, with the split on and off.

#### 7.2.5 The verifier (decisions 39 and 40)

- **Legal orders only:** the free variables first, then the quantifier blocks in order, with permutations within a block, and a whole tuple different from the solver's.
- **Ranking: sotd of the order's first projection** (with the constraint's reduction where the decomposition would use it), then the projection's number of polynomials, then the enumeration's order. At most 24 orders besides the solver's are ranked, plus the free names reversed.
  - **Measured on cases 5–7** (`gate0.md`): sotd picks the cheapest order other than the solver's in all three (y, x, z: 11.3M, 2.4M and 6.8M units, against 11.2·10⁹, 2.1·10⁹ and stopped for the reversed order).
  - **Brown's measure** ties in case 6, where one tie-break picks the two bad orders.
  - **gmods** waits for its paper (the upload was another one).
- **One ranked full attempt.** An order that stops is not evidence; a finished one that disagrees is a failure.
- **Where only one legal order exists** (one free name and quantifier blocks of one variable), the second decomposition repeats the solver's order: it re-checks the lifting and the signs, not the order. This is written here and in the verifier's documentation, not on each answer (decision 50).
- **Sectors only at bound levels** wherever the solver lifts sectors only (decision 51, §7.2.3): the second decomposition still re-derives the answer in another order, but trusts the sectors-only rule rather than re-checking it.
- **The verifier refines on a cache of its own;** the solver's narrowed intervals are set aside and given back after.
- **Settings:** `CadSettings::ranked_orders` and `separate_caches` (on by default; off gives the behaviour before W2d).
- **Built (9/n):**
  - cases 5, 6 and 7 now solve and verify, in 0.5 s, 0.9 s and 35 s, with 2.8·10⁷, 3.5·10⁷ and 8.5·10⁹ units;
  - case 7's remaining work is the check of the answer's ends at the second decomposition's samples;
  - recorded outputs are unchanged; the responses' work pin moved by +0.011% (`pins.md`).

#### 7.2.6 Cells with two or more algebraic coordinates: the tower (decision 46)

**Why.** Gate 0's heaviest fibres lie over two algebraic coordinates. Today each coordinate keeps only its minimal polynomial over ℚ, which loses its tie to the coordinates below.
- **In case 1:** α₂ has degree 24 over ℚ, but it is a root of a level-2 section polynomial f₂(α₁, x₂) of small degree in x₂. ℚ(α₁, α₂) then has degree at most 8·deg f₂.
- **Today's tensor norm** multiplies the minimal polynomials' degrees, 8·24 = 192, and isolates the real roots of a polynomial of that degree.
- **W2b's field** recovers the smaller degree, but by factoring α₂'s minimal polynomial over ℚ(α₁), and Gate 0 measured that as the cost.

**The tower.** A sample (α₁, …, α_{k−1}) with algebraic coordinates carries a triangular system T = (t₁(x₁), t₂(x₁, x₂), …), one polynomial for each algebraic coordinate:
- **The first** is its minimal polynomial over ℚ.
- **Each next** is the square-free block over the tower below whose root it is, taken from the section that made it. It need not be irreducible over the tower below.
- **Rational coordinates** are substituted and take no place in T.
- **The isolating intervals** of the coordinates stay with T.

**Operations (dynamic evaluation; Della Dora, Dicrescenzo and Duval 1985; Iwane et al. 2009):**
- **Elements** are polynomials reduced modulo T, each variable below its polynomial's degree.
- **A zero test of an element e at α,** by recursion down the tower: g = gcd(t_j, e) over the tower below, as polynomials in x_j.
  - If g is constant, e is invertible modulo t_j, so e(α) ≠ 0.
  - Otherwise α_j is a root of g exactly when g changes sign across α_j's isolator. g divides the square-free t_j, so its roots are simple; the endpoint signs are nonzero values over the tower below.
  - If α_j is a root of g, e(α) = 0, and t_j is replaced by g (a split). Otherwise t_j is replaced by t_j/g, and e is invertible modulo it.
  - Either way T stays a valid description of α, and it only shrinks.
- **Leading coefficients** in every gcd over the tower are tested the same way. A zero divisor met there splits T the same way, and the branch holding α is kept.
- **The sign of a nonzero element:** interval evaluation over the coordinates' isolators, refined until it excludes 0; this terminates because the value is nonzero.

**Fibres over the tower** follow §7.2.1 with K replaced by T:
- **Linear fibres:** a·xₖ + b, with a's zero test as above, gives the root −b/a, and T grows by a·xₖ + b.
- **Otherwise:**
  1. a square-free decomposition and gcd splitting over T;
  2. each block h is isolated either by its norm over T, N(h) = res_{x₁}(t₁, … res_{x_{k−1}}(t_{k−1}, h)), with endpoint signs, or directly;
  3. a root of block h extends T by h.
- **N(h) has degree deg h·∏ deg_{x_j} t_j,** the degree over ℚ that T describes, not the product of the minimal polynomials' degrees.
- **The endpoint test is correct as in §7.2.1:** the roots of h(α, ·) are roots of N(h), and an isolator of N(h) holds at most one of them, which is simple.

**Minimal polynomials only on demand.** A coordinate's minimal polynomial over ℚ is needed only where an exact value leaves the decomposition (answers, the verifier's comparisons). It is then the irreducible factor of N(h) that changes sign on the isolator.
- **Top-level samples** are never parents, so their signs are taken through T. Whether their exact values are ever needed is settled in the build, from the code that reads them.
- **The data model:** cells keep T beside today's exact values, which are made lazily. How this joins the decomposition's data model is decided in the build; outputs are unchanged.

**Measurement:** the tower path and today's tensor norm are both kept behind a setting until measured on the eight cases and the recorded runs.

**Built (15/n): the norm over the tower.** The measured gain is the norm's degree, so that is what the build takes. Dynamic evaluation, gcd splitting and cells keeping T are not built.
- **The tower:** each cell's sample carries, for each algebraic coordinate, the section polynomial of least degree whose root it is (`lift_cell`, and the region builder's merge checks).
- **The norm:** a fibre over two or more algebraic coordinates takes N = res_{x₁}(t₁, … res_{x_{k−1}}(t_{k−1}, a)) (`fiber.rs::tower_norm`), eliminating each coordinate the running polynomial depends on, from the top down.
- **Soundness:** N vanishes at every root of a(α, ·) without any leading-coefficient condition. Under the specialization φ (x₍<ⱼ₎ = α₍<ⱼ₎, xₖ = β), φ(res_{xⱼ}(tⱼ, Gⱼ)) is either a nonzero multiple of res(φtⱼ, φGⱼ), which vanishes at the common root αⱼ, or zero when both leading coefficients vanish. The candidates are then kept or dropped exactly, as before, and each root keeps its minimal polynomial (an irreducible factor of N), so the data model is unchanged.
- **Which norm:** the tower's, where deg a·∏ deg_{xⱼ} tⱼ is below the minimal polynomials' deg a·∏ [ℚ(αⱼ):ℚ]. Independent coordinates (√2, √3) can make the tower's larger, and both routes give the same exact roots, so this picks the cost only. A norm that vanishes identically falls back.
- **The setting:** `CadSettings::tower` (on).
- **Tests:** on (√2, 2^{1/4}) with tower (x² − 2, y² − x), the tower norm of z² − y − x has degree 8 (16 by minimal polynomials) and the same roots.
- **Results:**
  - the stress cases' norm isolation falls from 1.86·10¹⁰ to 1.7·10⁷ units in case 3, and from 1.0·10¹⁰ to 1.2·10⁷ in case 4; both still stop, for other reasons (below and §7.4);
  - recorded outputs are unchanged, and the responses' work falls by 2,592,574 units (−0.003%), re-pinned and checked with both digit sizes (`pins.md`).
- **What stops cases 1 and 3 now:** exact zero signs at the equational constraint's sections (`signs_section_query`, refined to Liouville's bound), the exact zero decisions of §7.2.2, not yet built.

### 7.3 Gate 0 (decision 44)

Measurement only, under feature `profile`:
- **Exclusive work counts:** a stack of open sections, so each section's work excludes its children's.
- **New sections:**
  - the norm (`eliminate`), the norm's isolation, factoring, and the candidates' filter;
  - `sign_at_point`, split by kind of zero: the section's own polynomial, another basis polynomial, a non-basis atom, a nullified cylinder;
  - the verifier's two steps.
- **Replayable captures** of each stress case's worst fibres (as JSON fixtures for `tests/cad_measure.rs`).
- **The field's swell** (decision 45): W2b's field build on the stress cases' deepest cells (the bit sizes of the field's polynomial and of each coordinate, and the work).
- **How often the constraint's curtain falls back** to the full projection (`Lift::Nullified`).
- **Experiments:**
  - every legal verifier order for cases 5–7;
  - the share of exact sample signs that known zeros and the sweep would remove;
  - the number of enclosures that keep 0 for a nonzero value (decision 43);
  - the benchmark and recorded cases that region cones or weighted homogeneity would help (decision 42).
- **The report:** the dossier's `gate0.md`. The build order follows its counts.

### 7.4 Recorded for later

- **W3:**
  - equational-constraint lifting at lower levels, with implicit constraints (England–Bradford–Davenport 2020; Davenport–Nair–Sankaran–Uncu 2023 §5);
  - point curtains of the constraint lifted by f_α·g_α instead of falling back (Davenport–Nair–Sankaran–Uncu 2023, Theorem 4.1);
  - linear-constraint substitution (virtual substitution's degree-1 case, decision 36);
  - TTICAD and local projections;
  - a proof-strength verifier, and review B's certificate verifier (samples, stack completeness, delineability).
- **Deferred:**
  - Strzeboński–Tsigaridas 2012's isolation in multiple extensions (the tower of decision 46 uses norms and Descartes over T instead);
  - region cones and weighted homogeneity (decision 48);
  - the modular nonzero filter (decision 47).

  Thom encodings are not planned.
- **Found in the build (15/n–16/n), outside CAD lifting (decision 54: a later gate):** cases 1, 3 and 4 now decompose (1.4·10⁸, 4.7·10⁹ and 10⁸ units), but describing their answers stops at the budget (case 1: 127 evaluations, 1.99·10¹⁰ units; case 3: 101, 1.5·10¹⁰). In case 4, merging adjacent cells checks a written bound's closed form, a radical expression such as (2x − 2√(1 − x⁴ + x²))/(2 + 2x²), by evaluating it exactly at a neighbouring cell's algebraic sample (`region.rs::bound_at`): 443 evaluations take 1.99·10¹⁰ units. The check is about the formula as written, so a fibre root cannot replace it. A cheaper exact check (for example certified enclosures that separate unequal values, with an exact test only for equal ones) is for the gate that owns answer presentation.

### 7.5 Tests and measurement (planned)

- **Unit tests, with exact checks:**
  - fibres over K against the tensor norm (random and constructed samples: repeated roots, nullified, linear);
  - known zeros;
  - exact zero decisions against Liouville refinement;
  - the sweep against `sign_at_point`;
  - the signed resultant;
  - Sturm–Tarski;
  - sectors only and sectors first against full stacks;
  - the homogeneity split against the unsplit decision;
  - legal orders.
- **Measurement** (`tests/cad_measure.rs`, ignored): the eight stress cases and every recorded CAD run, old path against new, in work and native time.
- **Recorded vectors:** outputs are expected unchanged, and any change is listed for approval. The work pins are re-pinned with approval, under both digit sizes.
- **Mutations** (from the plan and both reviews), each on a finite budget:
  - a known zero taken for a nonzero;
  - a field zero test skipped;
  - a root assigned to the wrong block;
  - an even multiplicity dropped;
  - overlapping roots merged;
  - the wrong conjugate selected;
  - a square-free quotient treated as a field;
  - a leading sign erased;
  - a Lazard residual used for truth;
  - sectors only on an open ∀ formula;
  - sectors first stopping an ∃ on a false cell;
  - a homogeneity pivot that is not outermost;
  - the charts merged for an odd atom;
  - a verifier order crossing quantifier blocks;
  - a warm cache across runs;
  - the norm path forced (answers identical).
- **Playwright** on the Equation page for the cases that now finish.

### 7.6 Results

W2d was built on `claude/w2-next-gate` (commits 9/n–17/n). The dossier is `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2d-cad-speed/`.

**What was built** (in `crates/rezanova-equation/src/core/cad/`, each behind a `CadSettings` field):
- **The verifier's orders** (9/n, decisions 39, 40, 49): legal orders within quantifier blocks, ranked by sotd, one attempt, with its own refinement cache.
- **Known zeros** (10/n): a section's own basis elements and nullified ones are zero without a sign computation.
- **Sectors first and sectors only at bound levels** (12/n, decision 41).
- **Direct isolation over ℚ(θ)** for sectors-only stacks over one algebraic coordinate (13/n, `field_roots.rs`): Descartes on Möbius transforms with exact zero tests in K, and gcds from the subresultant PRS over ℤ[z] specialized at θ. The verifier lifts sectors only where the solver does (decision 51).
- **The homogeneity split** (14/n, `homogeneous.rs`), off by default (decision 52).
- **The norm over the tower** of section polynomials (15/n, `fiber.rs::tower_norm`), in lifting and in the region builder's merge checks.
- **Exact zero decisions** (16/n–17/n): enclosures of up to 64 bits, then the fibre over the sample's tower compared exactly. Liouville's bound remains only in the fibre filter, counted.
- **Not built:** the stack sign sweep and the signed-resultant and Sturm–Tarski queries (decision 55); the modular filter (decision 47).

**The stress cases** (`tests/cad_measure.rs`, the dossier's `stress-final.md`; Gate 0's numbers in `gate0-stress.md`):

| Case | At Gate 0 | After the build |
| --- | --- | --- |
| 1 | stopped | stopped; decomposes in 1.4·10⁸, then describing the answer (decision 54) |
| 2 | solved, 7.40·10⁹ | solved, 2.06·10⁹ |
| 3 | stopped | stopped; decomposes in 4.7·10⁹, then describing the answer |
| 4 | stopped | stopped; decomposes in 10⁸, then describing the answer |
| 5 | solved, 1.86·10¹⁰ | solved, 11.6·10⁶ |
| 6 | stopped | solved, 32.9·10⁶ |
| 7 | stopped | solved, 8.53·10⁹ (99.9% the verifier's check of the answer's ends) |
| 8 (IMO 2006 P3) | stopped | solved and verified, 4.63·10⁸: M ∈ [9√2/32, ∞) |

**The recorded runs:**
- **Every output is unchanged**, natively and in both WebAssembly builds, with both digit sizes. The responses' tally holds (5,693 exact, 2 by meaning).
- **Work pin of the responses** (decision 49, the dossier's `pins.md`): from 91,055,990,854 units to 91,051,391,916. The base and polynomial pins are unchanged.

**The benchmark** (decision 56): case 8 passes, cases 6 and 7 move from gap to review (rung 3), and every other grade holds. Both WebAssembly builds give the pinned grades on their 278 cases. The weekly lane's re-run on the new pins passed after the pull request was opened (1,034 s; recorded at W2e's start, as the user asked).

**Mutations:** ten, all caught (the dossier's `verification.md`). One of them, a fibre root at or below the coordinate counted as it, survived at first. The zero test's unit test now has that case.
- **The plan's list (§7.5) predates the build.** The sweep and the hard-sign queries have no code to mutate (decision 55).
- **Sections still take the norm route,** now with the tower, and its candidate filter is unchanged. So the plan's block-assignment and conjugate mutations have no new code either.
- **The ten cover what was built.**

**Visual:** the five cases that finish, on the real Equation page (production build, Chromium), each "Verified exactly":
- case 8: 10.6 s;
- case 5: 0.8 s;
- case 6: 1.6 s;
- case 2: 21.3 s;
- case 7: 44.9 s.

### 7.7 Open

- **Describing CAD answers** (cases 1, 3 and 4; decision 54): the gate that owns answer presentation.
- **Case 7's verifier:** almost all its work is the check of the answer's ends at the second decomposition's samples.
- **The forms of cases 2, 5, 6 and 7** are pending; they are classified with answer description (decision 56).
- **The homogeneity split** stays off until a problem measures a gain (decision 52).
- **The parked slow runs were not run** (until SLOWRUNS1).

## 8. W2e: polynomial systems

W2e is planned on `claude/w2-next-gate`. Its dossier is `.memory/sessions/2026-12/2026-12-12/2026-12-12__w2e-polynomial-systems/`.

### 8.1 Why the gate changed (the probe)

The roadmap's W2 row has multi-modular F4 with the Gröbner walk, and decision 33 moved it here after CAD speed. Before planning it, classic systems were run through the engine with the page's limits (the dossier's `probe.md`).

The shares are of each run's work, by profile section: the verifier (`systems_verify`), computing the points (`zero_dim_points`), and both Gröbner calls (`groebner` and `groebner_tracked`, the latter inside the verifier).

| System | Outcome | Verifier | Points | Gröbner bases |
| --- | --- | --- | --- | --- |
| Katsura-3 | solved, 0.15 s, 2.8·10⁶ units | 30% | 29% | 3.2% |
| Katsura-4 | solved, 2.9 s, 1.2·10⁸ | 75% | 18% | 1.3% |
| Katsura-5 | stopped at 2·10¹⁰ | 93% | 6.5% | 0.2% |
| Cyclic-5 over ℂ | stopped at 2·10¹⁰ | 77% | 23% | 0.04% |
| Cyclic-5 over ℝ | solved, 52 s, 3.4·10⁹ | 60% | 40% | 0.2% |
| Dense quadratics, 3 variables | solved, 0.15 s, 2.5·10⁶ | 34% | 29% | 3.9% |
| Dense quadratics, 4 variables | no real solution, 3.4 s, 4.9·10⁸ | 96% | 4% | 0.9% |
| Cyclic-4; a non-triangular positive-dimensional system | refused | — | — | — |

**Where the work goes:**
- **Not the Gröbner basis.** Buchberger's algorithm took at most 4% of any solved system's work, and at most 0.2% of every system that stopped.
- **The zero-dimensional pipeline** (`systems/zero_dim.rs`): the multiplication matrices, the traces, the Hermite form, the rational univariate representation and the isolation.
- **Above all, its verifier** (`systems/verify_nonlinear.rs`, `systems/verify_zero_dim.rs`), which does three things:
  - recomputes the basis with cofactors;
  - recounts the points by the Hermite form's rank and signature;
  - checks the points in their number field.

**What is missing:** positive-dimensional systems that are not triangular are refused outright. That is a capability, not a speed.

### 8.2 The stress suite (decisions 58–60)

- **The classic families** are generated from their definitions, at rising n, past the point where each stops today: Katsura, Cyclic, Eco, Noon, Reimer, Chandra and Henrion.
- **The application systems** have rational coefficients and published counts. Each is transcribed from its original paper.
- **Reference counts** are the published ones, confirmed by Singular and msolve as black boxes.
- **Grading:**
  - the weekly lane, with `form: pending`;
  - a finite answer's number of points is checked against the reference count;
  - a stop is a gap.
- **The user approves the suite** before the pull request.

**As built (1/n–3/n):**
- **37 cases** in `benchmarks/equation/w2e-stress.jsonl`, written by `tools/equation-benchmark/families.mjs --suite`, with requests read as the page reads them (`requests.ts --suite`). They are:
  - Katsura 3–8, Cyclic 4–7, Eco 5–8, Noon 3–5, Reimer 3–5 and Chandra 4–7;
  - boon, heart, ipp, d1 and bacillus;
  - 8 complex twins (decision 64).
- **Counts:** msolve and Singular agree on every complex count (28 zero-dimensional systems) and on the 10 real counts Singular's Hermite count finished. Each published count matches; ipp is the one explained exception (decision 63).
- **The baseline** (the dossier's `baseline.md` and `baseline.jsonl`, raw logs in `raw/`) records every run on today's engine: outcome, points, work, time and every profile section. The suite's requests are byte-identical to the runs'.
  - **On today's engine:** 18 runs give the expected number of points; 17 stop at the work limit; Cyclic-4 is refused; Chandra-5 over ℝ is verified but rejected by the canonical result's 10,000-node limit.
  - **Where the stops spend their work:**
    - the verifier for the middle sizes (Katsura-5 93%, Reimer-4 97%, Chandra-6 75%);
    - computing the points next (Katsura-6 99%, Noon-5 and Reimer-5 ~100%, bacillus 98%);
    - Buchberger itself at the largest (Katsura-7 68%, Katsura-8 100%, Cyclic-7 100%, ipp 100%, d1 59%).

### 8.3 Gate 0 (decision 57)

- **Exclusive profile sections** cover the points' steps and the verifier's steps.
- **The measurement** runs over the suite and every recorded systems run. Beside the work in each section, it records the quotient's dimension, the matrix sizes, the coefficient sizes, and the Gröbner work at the largest n each family reaches.
- **The report** goes to the dossier's `gate0.md`. The user then decides the build and the handoff's questions (decision 61).

**As measured (4/n–5/n, 2026-12-12).** The sections and `tests/systems_measure.rs` change no work: all 37 suite runs used exactly the baseline's work. The user asked for the stopped cases; the 20 runs that end were measured too. The report is the W2e dossier's `gate0.md`. Every stop has one of three walls:

1. **The solver's Gröbner basis:** Katsura-8, Cyclic-7 and ipp. It is also 68% of Katsura-7 and 59% of D1 before they stop further on.
2. **The quotient's dense linear algebra over ℚ, of order D⁴:** eight stops (Katsura-6 and -7, Cyclic-6, Noon-5, Reimer-5, Chandra-7, D1, Bacillus). The steps are the Hermite form built from every basis monomial's matrix, characteristic polynomials by D + 1 determinants, and the powers of M_t. D reaches 233; where D is small, bases reach 2,113 bits.
3. **The verifier:** six stops (Katsura-5, Noon-4, Reimer-4, Chandra-6, Eco-8, Cyclic-5 over ℂ).
   - Its RUR is inverted mod f, with coefficients up to 17 times the solver's bits.
   - `same_root` evaluates each coordinate's minimal polynomial there.
   - Its cofactor-tracked basis costs 23–226 times the plain one where it matters (99% of Heart's work).

Positive dimension has one case, Cyclic-4.

### 8.4 The reading and the handoff (decisions 61, 68–71)

- **The reading** (6/n–17/n): the user brought the sources in seven batches; this environment reaches few paper hosts. 21 of the 36 listed sources and 16 others were read. The notes are the dossier's `literature-notes.md`, and the statuses are in `sources.md`. The user closed the reading after batch 7 (decision 71).
- **The handoff** is `w2e-polynomial-systems-handoff.md`. It asks the five questions with Gate 0's numbers, and a sixth for anything else.
- **Its draft direction** (handoff §6) is the reading's main finding, for the review to check:
  - zero-dimensional systems in shape position are solved modulo primes, with no basis and no D × D matrix over ℚ;
  - the RUR is rebuilt in its rational form xᵢ = Qᵢ(t)/m′(t);
  - it is certified over ℚ by substituting into the inputs in that form (Parisse 2021), together with Theorem 2.4 of Idrees–Pfister–Steidel at one prime where the system is in shape position;
  - today's route stays as the fallback, made faster by Rouillier's O(D³) formulas.
- **Next:** the user sent the handoff to Gemini; §8.5 has the outcome.

### 8.5 The review (decisions 72–75)

**Gemini's review** is the dossier's `gemini-review.md`, and its evaluation is `review-evaluation.md`. Its claims were checked in Singular, against the papers read, and by reasoning.

- **The handoff's certificate was unsound.** Theorem 2.4 of Idrees–Pfister–Steidel fails for inhomogeneous input; two counterexamples are in the evaluation.
- **The homogenized check is sound,** but it covers only systems with no solutions at infinity. In the suite that is the Katsura family, 6 of the 28 zero-dimensional systems.
- **For the rest,** the certificate is the cover criterion on a signature basis (decision 72). The basis modulo each prime is a signature algorithm with F4-style reductions (decision 73).
- **Unchanged by the review:**
  - the verifier's arithmetic in the rational form, with matching by minimal polynomials from resultants;
  - the linear algebra modulo primes (Wiedemann checked by the degree, dense Krylov as the fallback);
  - Descartes' rule for the fallback's real count;
  - MQRR, with the exact check deciding, and Abbott–Bigatti–Robbiano's tuple ordering for primes.
- **Positive dimension:**
  - Cyclic-4 is two curves, and its ideal is not radical (six embedded points).
  - Proving a real piece empty waits for W3 (decision 75).
- **Then:** the user brought F4, Gao–Volny–Wang (its 2010 ePrint version) and Noro's lecture notes, which cover Traverso's trace lifting and Noro–Yokoyama's modular RUR (the dossier's `literature-notes.md`, batches 8–10). The design follows in §8.6.

### 8.6 Design (approved, decision 76; amended by decisions 77, 78, 84, 85 and 86)

**What proves a zero-dimensional answer.** One rule replaces the cofactor-tracked basis, the verifier's Hermite recount and the inverted RUR:
1. **The RUR in its rational form** (xᵢ = Qᵢ(t)/m′(t)):
   - m is square-free (gcd(m, m′) = 1);
   - every input, and t − ℓ(x), vanishes when substituted, as remainders mod m in ℤ[t] (Parisse 2021, Theorem 2).

   This proves I′ ⊆ ⟨S⟩, so the system has at least deg m solutions.
2. **An upper bound dim ℚ[x]/I ≤ deg m,** proven one of two ways:
   - **(a) No solutions at infinity:** the homogenized inputs modulo one prime have Hilbert polynomial deg m (§8.5; in the suite, the Katsura family).
   - **(b) Otherwise:** a grevlex basis of I certified by the cover criterion (decision 72). Its pairs are rebuilt over ℚ from their signatures by regular top-reductions, and every J-pair is covered (Gao–Volny–Wang, Theorem 2.3). Its number of standard monomials must equal deg m.

   Then I′ = ⟨S⟩: exactly deg m solutions, all simple.
3. **Real solutions are the real roots of m,** with no signature needed.
4. **Claimed coordinates are matched by minimal polynomials.** Every coordinate of a solution is a root of its eliminant χᵥ (Stickelberger). Certified disks single out one root of χᵥ for Qᵥ(τ)/m′(τ), and one for the claimed value, whose polynomial must be that root's irreducible factor. One key per point replaces `same_root`. Decision 78 amended this item; it first read "the square-free primitive part of res_t(m_k, m′·X − Qᵥ)", and that resultant measured too costly on Chandra-6.
5. **When the system is not radical or not in shape position** (deg m < D, or no separating form found), today's route stays. It counts with the Hermite form over the certified basis, takes the RUR of the radical (Rouillier, Proposition 5.2), and counts real solutions by Descartes' rule on the trace form's characteristic polynomial rebuilt from primes.

**The build, in decision 67's order.** After each step, the cases it targets are re-run and compared with `gate0.jsonl`.

1. **The verifier's arithmetic.**
   - Substitution and matching in the rational form (items 1 and 4).
   - The homogenized check (item 2a), with a homogeneous basis modulo the verifier's own prime. Decision 77 moved it to step 3.
   - For systems with solutions at infinity, the tracked cofactors stay until step 3.
   - Targets: Katsura-5, Noon-4, Reimer-4, Chandra-6 and Cyclic-5 over ℂ; also Noon-3, Chandra-5, Eco-7 and Cyclic-5.
2. **The linear algebra, modulo primes.** For each word prime from a fixed list (the same in both builds), permissible for the basis:
   - M_t from the basis modulo p;
   - m_p by Berlekamp–Massey from the vector e₁, accepted only when deg m_p = D_p, with dense Krylov or Hessenberg as the fallback (Faugère–Mou; Dumas–Pernet–Wan);
   - the numerators from the Hankel systems;
   - the separating form searched modulo the first prime (a = 0, 1, 2, …);
   - rebuilt over ℚ by the Chinese remainder theorem and MQRR, primes set aside by Abbott–Bigatti–Robbiano's tuple ordering, and then certified by items 1–2.
   - Item 4's eliminants are the characteristic polynomials of the coordinates' multiplication matrices (decision 78). This step computes them modulo primes like m, not over ℚ. It first read "from the resultants of item 4".
   - The fallback's trace form uses Rouillier's O(D³) formulas, or a spanning tree with sparse products for the traces of the basis monomials.
   - Targets: Katsura-6 and -7, Cyclic-6, Noon-5, Reimer-5, Chandra-7, D1, Bacillus and Eco-8.
3. **The basis.**
   - A signature algorithm modulo each prime (decision 73): Gao–Volny–Wang in the g2 order, which processed the fewest J-pairs in its Table 3.2. Reductions are done one at a time, and F4-style batching (left open by Gao–Volny–Wang, §5) waits for a measurement that calls for it (decision 84).
   - The certificate of item 2b rebuilds it over ℚ, and the rebuilt basis, reduced, is the exact reduced basis (decision 86, which replaced "the solver uses the basis modulo primes only"). It replaces Buchberger's algorithm in the solver and the tracked cofactors in the verifier. The verifier follows the solver's trace and repeats the rebuild and the cover check itself (decision 85).
   - Targets: Katsura-8, Cyclic-7, ipp; also Katsura-7, D1 and Cyclic-6; and the cofactor costs of Heart, Boon and Eco-8.
4. **Positive dimension (decision 75).** Over ℂ, Gianni–Trager–Zacharias splitting, with the independent variables read from the basis's leading terms. Real emptiness that is hard is refused until W3. Its design is written before that step, after Kredel–Weispfenning (source 30), which is still unread, is decided on.
5. **Fast exact real-root isolation (decision 82),** after step 3. Its technique is chosen after reading, and the user decides before it is built. Targets: Reimer-5, Chandra-7, Bacillus.

**Deterministic and exact throughout:**
- primes, separating forms and Krylov vectors come from fixed sequences;
- every result is proven over ℚ by items 1–2 or by the fallback;
- a failed check never yields an answer, only more primes, the fallback, or a typed stop.

### 8.7 Step 1, as built (decisions 76–78)

**Built** (`systems/verify_zero_dim.rs`):
- The verifier keeps the RUR as gᵥ/g₁ and never inverts g₁ modulo f.
- The separating check and the substitution are multiplied through by powers of g₁.
- Claimed points are matched through the eliminants' factors (item 4 as amended).
- The cofactor-tracked basis and the Hermite form are unchanged until step 3.

**Measured** on the ten cases step 1 targets (the dossier's `step1.md`):
- **All six verifier stops of Gate 0 end:**
  - Noon-4, Reimer-4 and Cyclic-5 over ℂ are solved;
  - Katsura-5 and Chandra-6 verify, then meet the answer document's 10,000-node limit, which Chandra-5 already met.
- **The runs that already finished** use 1.3–40 times less work.
- **Recorded outputs:** the vectors' pins are byte-identical, since no recorded vector reaches this path.

**Next walls:**
- the RUR's characteristic polynomials and matrix powers (Noon-4, 30% each in the solver and the verifier): step 2;
- the disk isolation of points among the eliminants' roots (Cyclic-5 over ℂ, 35% each): step 2 replaces the solver's matching first.

### 8.8 Step 2, as built (decisions 79–83)

**Built** (the dossier's `step2.md` lists every part):
- **`systems/modular_rur.rs`:** the representation and the eliminants from primes:
  - sparse multiplication matrices, the trace vector and Krylov power sums;
  - Newton's identities for f, Rouillier's formula for the gᵥ, Berlekamp–Massey for each eliminant;
  - rebuilt by the Chinese remainder theorem and maximal-quotient reconstruction, kept once one more prime agrees.
- **`systems/rur_check.rs`:** the exact checks, in the solver and again in the verifier:
  - degree and gcd;
  - the separating identity;
  - every input substituted in integers by a multivariate Horner scheme, with one exact division per equation;
  - each eliminant by membership.
- **The claim (decision 79):** in the proof log's in-memory slot.
- **Systems outside shape position** keep the route over ℚ (decision 80).
- **Matching** refines each root once per width, with gᵥ(τ)/g₁(τ) in certified fixed point.
- **The three-minute measurement ceiling** (decision 81), in the `profile` feature only.

**Measured:** all 37 stress cases, under the ceiling and the page's work limit.
- **22 solved within three minutes,** against 13 at Gate 0. Noon-4, Noon-5, Reimer-4 and Cyclic-5 over ℂ are newly solved, and Noon-5 needs 9.7·10⁹ units.
- **4 verified but over the answer document's 10,000-node limit** (Katsura-5, Katsura-6, Chandra-5, Chandra-6): decision 83.
- **10 still stopped:**
  - in the basis, for step 3: Katsura-7, Katsura-8, Cyclic-6, Cyclic-7, ipp, D1, Eco-8;
  - in real-root isolation, for the new step (decision 82): Reimer-5, Chandra-7, Bacillus.
- **Cyclic-4** (positive dimension) is for step 4.
- **Recorded outputs and pins are unchanged:** no recorded vector reaches this route.

### 8.9 Step 3, as built (decisions 84–86)

**Built** (the dossier's `step3.md` lists every part):
- **`systems/monomial.rs`:** monomials packed in one 128-bit word with guard bits, so products, quotients and divisibility are single word operations.
- **`systems/signature.rs`:** Gao–Volny–Wang in the g2 order modulo a word prime.
  - lc(u) is tracked for the equal-signature cases, and only the minimal syzygy signatures are kept.
  - Reductions are done one at a time (decision 84).
  - The run's recipe is recorded.
  - Cyclic-7 processes the 974 candidates of the paper's Table 3.2.
- **`systems/cover.rs`:** the recipe followed over ℚ, with exact regular reductions and the common content divided out as they go. Then Theorem 2.3(c) is checked on every J-pair. The certified basis is then reduced: it is the ideal's reduced basis, the one Buchberger's algorithm returns.
- **Decision 86:** this certified exact basis replaces Buchberger's grevlex basis in the solver (kept as the fallback) and the tracked cofactors in the verifier, which follows the solver's recipe (decision 85). Step 2's machinery runs unchanged.
- **Removed after measurement:** the route with the modular basis alone, the homogenized check and the eliminant substitution. Eco-8, D1 and Cyclic-6 stopped there.

**Measured:** all 37 stress cases, under the three-minute ceiling and the page's work limit.
- **24 solved** (22 after step 2): Cyclic-6 and Eco-8 are new. Heart and Boon fall from 11 s and 4 s to 0.1 s; Eco-7 from 14 s to 0.9 s.
- **5 verified but over the 10,000-node answer limit** (decision 83): D1 joins.
- **4 stopped in real-root isolation** (the new step 5): Katsura-7 joins Reimer-5, Chandra-7 and Bacillus.
- **2 stopped in step 2's representation at D = 256 and 924** (Katsura-8, Cyclic-7). Their answers would also exceed the node limit.
- **1 stopped in the rebuild over ℚ** (ipp): 1.5·10¹¹ units of intermediate coefficient swell.
- **1 refused** (Cyclic-4, step 4).

**Checks:**
- 20,000 random systems all certified, each equal to Buchberger's basis.
- Eleven of fourteen planted bugs caught; the three survivors are explained in `step3.md`.
- Recorded outputs and pins are unchanged under both digit sizes.

### 8.10 Step 4 design: positive dimension (approved, decision 90; with decisions 75, 87–89; amended by decision 91)

**Sources:** Kredel–Weispfenning (source 30, read; dossier batch 11) and Gianni–Trager–Zacharias (source 29, §§3, 6, 8).

**What answers a system with infinitely many solutions.** Its solution set is written as a union of pieces. Each piece is triangular, which today's route can write as formulas: some targets free, each other one a function of them, with the case conditions the parameters gate gives over ℝ.

1. **Certified bases in any order (decision 89).**
   - `monomial.rs` gains term orders beside grevlex: lex in the targets' order, and block orders (X∖U) ≫ U with grevlex inside each block. Each order compares by a key built from the packed word.
   - The signature run, the rebuild over ℚ, the cover check and the reduction take the order as a parameter. Gao–Volny–Wang's g2 order is compatible with every term order (Huang, Theorem 3.2).
   - **Tests:** every order's certified basis equals Buchberger's on the unit systems and on random systems.
2. **Dimension and the free targets.**
   - From the certified reduced grevlex basis's leading monomials (Kredel–Weispfenning, Theorem 2.1; Carra-Ferro for a reduced basis in any order), DIMREC enumerates the maximal sets U with no leading monomial in U's variables alone. dim I is the largest |U|.
   - **U is chosen by a fixed rule (decision 93, amending the first rule):** among the sets of size dim I, the one whose dependent targets have the smallest summed largest degrees in the input equations, with ties going to the latest targets in the targets' order. The first rule, latest targets only, gave the twisted cubic a cube root and a three-equation group.
3. **The split (Gianni–Trager–Zacharias, Proposition 3.7 and §8).**
   - The certified basis G of I in the block order (X∖U) ≫ U, with lex on X∖U, read over ℚ(U), is a zero-dimensional basis.
   - **h is the product of its leading coefficients in ℚ[U].** Then I : h^∞ = I·ℚ(U)[X∖U] ∩ ℚ[X], the piece of dimension dim I.
   - **The rest, I + ⟨h⟩,** has lower dimension or holds hidden components (Kredel–Weispfenning, Example 2.7). It goes through the whole procedure again, as a finite system (the zero-dimensional route of steps 1–3) or a positive-dimensional one.
4. **Pieces until triangular (decision 87; amended by decision 91).**
   - **Each piece is written by the gated triangular route (decision 91).** From the last dependent target back, the elements of the piece's lex basis whose lowest variable is that target are solved for it by the parameters gate. The free targets and the later targets are its parameters, and the values are substituted into the earlier targets. Today's form (each earlier target linear with a constant coefficient) is the special case the gate solves at once.
   - **Factoring is not built first.** As designed, a piece whose lex basis is not triangular was to be split by factoring its last eliminant over ℚ(U) with W2c's multivariate factoring (Gianni–Trager–Zacharias, §6, algorithm ZPD, with no change of coordinates). The gate already solves any last eliminant, and the earlier targets now go through it too, so factoring is added only for a measured case that needs it.
   - **Recursion ends** when each piece is written, or refused with its reason.
   - **Redundant parts are dropped:** a lower-dimensional piece or point that lies in another piece, proven by membership (the other piece's generators reduce to zero by its basis, or the point satisfies them exactly). Cyclic-4's six embedded points go this way.
5. **The answer:** the union of the pieces' triangular answers, mapped back to the targets' order. Over ℝ, a piece whose real emptiness is hard to prove gets a typed refusal until W3 (decision 75).
6. **The verifier (decision 88).** The claim carries each split (I, h, the pieces J, the rest R = I + ⟨h⟩) with every basis's recipe (decision 85). The verifier:
   - certifies each basis from its recipe, in its order;
   - **the piece (decision 95):** builds the inputs I ∪ {1 − t·h} itself and certifies the elimination basis from its recipe. Its t-free part is J = I : h^∞ exactly, so I ⊆ J (V(J) ⊆ V(I)) and h^k·J ⊆ I. This replaced the first design's h^k·g reductions;
   - **the rest (decision 95):** builds R's inputs (I's generators and h) itself and certifies R's basis, so R = I + ⟨h⟩. Together, V(I) = V(J) ∪ V(R). This applies down the recursion; the finite leaves are verified as in steps 1–3;
   - checks each dropped part's containment;
   - re-runs the gated triangular route (decision 91) on each piece's certified basis, to check the formulas shown.
7. **Build order:**
   1. term orders in the certified machinery;
   2. dimension and DIMREC;
   3. the split, the pieces and redundancy;
   4. the claim and the verifier;
   5. tests, measurement, mutations, records.
8. **Targets:** Cyclic-4 (two curves). New unit cases: Kredel–Weispfenning's Example 1.4 (a plane and a line) and Example 2.7 (a hidden component), a curve with an isolated point, and today's triangular cases unchanged. Decision 91 adds the circle at two heights (x² + y² = 1, z² = 1) and xz = y, y² = z.

**Checked before the build** (scratch probes, 2026-12-13):
- **Cyclic-4.** The free target is d. The lex basis's leading coefficients in ℚ[d] give h = d(d⁴ − 1).
  - The piece is J = I : h^∞ = ⟨a + c, b + d, c²d² − 1⟩, computed with one extra variable in a block order, every basis certified.
  - Today's route solves J exactly: two curves, (∓1/d, −d, ±1/d, d) for d ≠ 0.
  - The rest R = I + ⟨h⟩ has d⁴ = 1 and is finite. Its points lie on the curves and are dropped by containment.
- **The circle at two heights, and xz = y with y² = z,** are refused today. The parameters gate already solves each dependent target's equations with the later targets as parameters, for example x² + y² = 1 for x, or xz = y with xy = 1 for x.
- **The gate refuses some groups:** xy = 0 with xz = 0 for x, with y and z as parameters. So today's route refuses Kredel–Weispfenning's Example 1.4 too, and the target list's "a plane and a line" is a new case, not one of today's. The split handles it before any gate. By hand: U = {y, z}, h = yz, the piece is ⟨x⟩, and the rest's axes reduce to the line y = z = 0.

### 8.11 The progress handoff (decision 91)

`w2e-progress-handoff.md` reports what W2e has built (steps 1–3 and 4a), the decisions so far, step 4's design as amended, and the walls that remain. It asks for better machinery where it exists: the decomposition and its certificate, the gated route's conditions, saturation, fast real-root isolation, the representation at large D, and ipp's rebuild. The user sends it out; the reviews are evaluated against the literature before anything changes.

### 8.12 The second review (decisions 92–95)

Gemini's review of the progress handoff is the dossier's `gemini-review-2.md`, and its evaluation is `review-2-evaluation.md`. Its computable claims were checked in Singular (`raw/review-2-probes*.sing`) and against our code.

- **Right, and fixed without a decision:**
  - §6.4 of the handoff never checked the rest R (now rebuilt from I and h by the verifier, decision 95);
  - the handoff's lex basis for xz = y, y² = z was the saturation's, {y² − z, xz − y, xy − 1}, not the ideal's, {y² − z, xz − y}, whose variety also holds the x-axis;
  - "lowest variable" means the main variable;
  - the recursion ends because each rest strictly contains its ideal, not because the dimension drops.
- **Decided by the user:** closed pieces (92), the degree rule for U (93), comprehensive Gröbner systems for groups of several equations (94), and the elimination recipe as the piece's certificate (95).
- **For step 5 and later, confirmed in the code, not yet decided:**
  - **Over ℝ, every eliminant is isolated over ℂ for matching** (89% of Bacillus, 51% of Chandra-7). Descartes' test on the eliminant's factor over the coordinate's interval would identify the root exactly, with the same points.
  - **Over ℝ, f's complete root catalog, complex roots included, is built** (`roots_counted`). This is likely the bulk of Katsura-7's and Reimer-5's isolation, though not yet measured apart.
  - **The Sturm cross-check is redundant** once Descartes certifies a square-free f. It is shared machinery, so pins elsewhere would move.
  - **Each eliminant runs its own Krylov sequence of 2D products** (`modular_rur.rs`), about 2·keep times f's work. This matters little while decision 83 holds Katsura-8 and Cyclic-7.
  - **ipp could be certified from a homogenized basis rebuilt by the Chinese remainder theorem**, with Arnold's Hilbert-function sandwich. The argument checks out; a measurement comes first.
  - **ANewDsc with a deterministic point choice** is step 5's candidate technique. It needs Sagraloff–Mehlhorn 2016 and Rouillier–Zimmermann 2004.
- **Recorded as an open question:** the parameters gate's verifier re-decides each case at a sample rather than re-proving the case's invariance. That machinery is from Wave 0, and decision 91 now leans on it.

### 8.13 Comprehensive Gröbner systems for targets with several equations (decisions 94, 96)

**Sources:** Kapur–Sun–Wang, ISSAC 2010 and J. Symbolic Comput. 52 (2013), both read (batch 12).

1. **Where it runs.** In the gated route (§8.10 item 4, decision 91), a dependent target x whose group B_x has several elements is passed to Kapur–Sun–Wang's PGBMain. X is {x}, and the parameters are the free targets and the later dependents.
2. **One step.**
   - G is the certified reduced basis of B_x ∪ E in the block order (parameters ≪ x), from step 4a's machinery. G_r is G's parameter-only part. G_m is its element of least degree in x, the one minimal leading power product in a single unknown. h = lc_x(G_m).
   - **Where G_r ≠ 0:** no x.
   - **Where G_r = 0 and h ≠ 0:** x solves G_m = 0, by the parameters gate, with h ≠ 0 kept as a condition.
   - **Where h = 0 (decision 96):** the piece plus h is a new system for the whole decomposition. If G_m is empty, x is free where G_r = 0.
3. **Consistency.** A branch is dropped only when its emptiness is proven, by one of three exact checks:
   - its normal form;
   - in dimension zero, the characteristic polynomial of multiplication by the condition (Proposition 5.3);
   - otherwise, the Rabinowitsch basis with our certified bases.

   A fixed point may prove consistency (CCheck, with any point). An unproven branch stays: it never changes an answer, it can only be a case that never occurs.
4. **The verifier** re-derives each branch: it certifies each block basis from its recipe, with inputs it builds itself, recomputes G_r, G_m and h, and checks that the partition covers the parameter space (Kapur–Sun–Wang 2013, §4.1).
5. **Tests:**
   - Gemini's three lines;
   - Kredel–Weispfenning's Example 1.4 if the split leaves a group there;
   - the twisted cubic in the latest-targets order;
   - every branch of the papers' Example 6.1 / 5.1, F = {ax − b, by − a, cx² − y, cy² − x}, against the published system.

### 8.14 Step 4, as built (decisions 87–96)

**Built** (the dossier's `step4.md` lists every part). Today's triangular route runs first, and the decomposition runs only where it refuses, so its answers are unchanged.
- **`systems/decompose.rs`:**
  - dimension and the maximal strongly independent sets, by DIMREC over the certified grevlex basis's leading monomials;
  - the free targets by the degree rule (decision 93). A better-scoring candidate that grevlex does not show is tested by its own lex basis, at most four times; that is how the twisted cubic gets x.
  - the split: the distinct irreducible factors hᵢ of the lex basis's leading coefficients in ℚ[U], and J = I : h^∞ from the certified basis of I + ⟨1 − t·∏hᵢ⟩.
- **`systems/positive.rs`:** the walk, where each rest I + ⟨hᵢ⟩ and each degenerate system J ∪ {h} is a new system; finite parts by steps 1–3; drops into closed pieces by radical membership; the union.
- **`systems/gated.rs`:** every dependent target through the parameters gate, or the plain solver where its group has no later variable (decision 91). Later values are substituted, a target taking every value becomes its branch's free parameter (decision 92), and constant conditions are decided.
- **`systems/comprehensive.rs`:** Kapur–Sun–Wang's step for a target with several equations (§8.13, decisions 94, 96), from the certified block basis of its group with every later element. Where h ≠ 0, one equation replaces the group; each non-constant h adds the degenerate system J ∪ {h}.
- **`systems/verify_split.rs`:** the split certificate (decisions 88, 95). The verifier replays the solver's walk (`ProofLog::split`, in memory only) on inputs it builds itself:
  - it certifies every elimination, lex and comprehensive basis from its recipe (`cover::certify_recipe`);
  - it requires {1} for unit systems;
  - it proves each drop by radical membership;
  - it requires the answer the certified parts give, and checks rational pieces against the equations identically.

**Measured:**
- **Cyclic-4 over ℝ** (`w2e-cyclic-4`): solved as its two curves, with 2.4·10⁵ work units in milliseconds. It had been refused since the baseline.
- **New unit cases**, each solved and verified:
  - the curve and line of xz = y, y² = z;
  - Kredel–Weispfenning's Example 1.4;
  - the circle at two heights (ℝ and ℂ);
  - x² = y² = ½ with z free;
  - the twisted cubic;
  - the three lines, by a comprehensive step;
  - the twisted cubic with the isolated point (1, 0, 0).
- **Kredel–Weispfenning's Example 2.7** is solved by today's route, unchanged.
- **Thirteen of fourteen planted bugs are caught.** The survivor, the soundness identity, sits behind the answer comparison as defence in depth.
- **Eleven tampered claims, a stray point and a hidden finite part** are refused.

**Known limits:**
- a finite part only partly on a piece keeps all its points (exact, but a point may repeat);
- values are not simplified (z⁻¹·z²: W5);
- radical values and conditions are exact but untidy;
- the parameters gate's own verifier, from Wave 0, specializes at samples (an open question from the second review);
- over ℝ, a gate that cannot decide gives a typed refusal (decision 75).


### 8.15 Step 5, as built (decisions 97, 99–102)

**Measured before it was designed** (the dossier's `step5.md`): the four cases stopped in isolation spent it in three things around Descartes' method:
- Cauchy's root bound, which is 2⁴⁷⁶ for Reimer-5's f where Fujiwara's is 2¹¹;
- the Sturm cross-check, over 1.6·10¹⁰ units alone on Katsura-7 and Bacillus;
- the complex catalog over ℝ.

Once those three were fixed, Descartes' method itself was 0.6–4% of each run, so ANewDsc was dropped (decision 99).

**Built:**
- **`algebraic/real_roots.rs`:**
  - `fujiwara_bound`: Fujiwara's bound, its a₀ term included, rounded up through bit lengths to 2^(k+1) (decision 102);
  - `root_bound`: the smaller of it and Cauchy's (decision 100);
  - the subdivision returns its certificate.
- **`algebraic/certificate.rs`:** the certificate check that replaces the Sturm count (decision 101). Each final interval of the subdivision is recorded with its claimed count, 0 or 1, together with the midpoints found to be roots. The check, computed afresh from the scaled polynomial p on (0, 1):
  - no root lies in [1, ∞): p(1) ≠ 0 and p(x + 1) has no sign change, which every valid root bound guarantees;
  - the intervals tile (0, 1);
  - each interval's count, recomputed by its own transform, is the claimed one. The transform is Sagraloff–Mehlhorn's P_I = Σ pᵢ·uⁱ·v^(n−i), u = a·x + (a + 1), v = 2ᵏ(x + 1), by Horner's scheme; it is not the subdivision's halvings and shifts;
  - p vanishes at an inner endpoint exactly where a root is listed (read from P_I's end coefficients).
- **The root catalog's real roots alone** (`RootCatalog::real_roots`): isolated without the non-real roots, which are added later if anything asks for them. A real root's canonical index is taken among the real roots, which the complete list begins with, so indices are unchanged.
- **The systems route and its verifier over ℝ** (decision 97): f's real roots and the eliminants' real roots only. Each coordinate gᵥ(τ)/g₁(τ) of a real τ is real, so no complex root of any eliminant is isolated.

**Measured** (page limits, three-minute ceiling):
- **Reimer-5:** solved, 24 points, 9.6·10⁹ units, 15.0 s. It had stopped at the baseline and after every step.
- **Katsura-7 (1.3·10¹⁰, 73 s), Chandra-7 (3.4·10⁹, 11 s) and Bacillus (1.9·10⁹, 7.4 s):** verified, but each answer exceeds the 10,000-node document limit (decision 83).
- **The certificate check** costs about twice the subdivision: 1.2–7.5% of these runs.
- **The whole suite:**
  - 26 solved, 8 verified but over the node limit, and 3 stopped (Katsura-8 and Cyclic-7 in the representation; ipp in its rebuild over ℚ);
  - no case does more work for the same outcome than after step 3;
  - Katsura-6 and Chandra-6 fall 10- and 7-fold.
- **The WebAssembly benchmark:** 0 of 278 differ in both builds.
- **Planted bugs:** 13 of 13 caught, after removing a duplicate endpoint check and adding a test for gaps, overlaps and counts above 1.

**Recorded vectors** (decision 102; the dossier's `step5-changed-vectors.md`):
- **Re-recorded:** 72 responses (37 runs), 18 decisions and 78 base vectors. Each was checked to differ only in the interval or disk around the same number.
- **What users see:** the rows on screen are unchanged; the copy LaTeX changes in 19 runs.
- **Work pins:**
  - base layers: 5.99·10⁸ → 1.04·10⁸ units;
  - decisions: 2.35·10⁷ → 2.27·10⁷;
  - responses: 9.1051·10¹⁰ → 9.0991·10¹⁰.

## 9. W2's close-out (decisions 107–109)

### 9.1 What W2 built

| Gate | PR | Engine code added | Decisions |
| --- | --- | --- | --- |
| W2a, the factoring base | #104 | 3.1k lines | 1–10 |
| W2b, number fields | #107 | 2.5k | 11–21 |
| W2c, several variables | #108 | 5.4k | 22–32 |
| W2d, CAD speed | #110 | 3.1k | 33–56 |
| W2e, polynomial systems | #112 | 6.8k | 57–106 |

About 21,000 lines of engine code, from `git diff` of each merge against its first parent in `crates/rezanova-equation/src`. Recorded answers changed twice, each with the user's approval: in W2c, where 18 runs gained closed forms or splits (§6.6), and in W2e's step 5, where intervals narrowed (decision 102).

### 9.2 Checks at the close (on `main` at `bcfafc28`, #112's merge)

- **The weekly lane** (`REZANOVA_BENCHMARK_WEEKLY=1`, `benchmark_grades_hold`): every grade holds, 819 s.
- **L430 over ℂ** (decision 108; `tests/profile.rs`, page limits): it still stops on the work budget, after 49.6 s natively.
  - **Its W2a profile:** factoring 31% and real-root isolation 47%.
  - **Now:** real-root isolation and its certificate are under 1%. Complex-root isolation is 30%, arithmetic with algebraic numbers 21%, and factoring over ℤ 38%. Its degree-400 and degree-380 factorizations finish.
  - It stays parked. Complex roots are W4's (contour-proven roots, MPSolve-style isolation with Pellet counting), and the trig reduction u = tan x is W5's.
- **Main's `ci-linux` on the merge failed in one test:** `src/lib/display/print-hygiene.test.ts`. Its golden recorded an Equation answer whose isolating intervals step 5 narrowed: (−6, 0) and (0, 6) became (−4, 0) and (0, 4) around the same two roots of x² + x − 5. The change is decision 102's. The golden was updated through its own tool (`npm run update:print-hygiene -- --accept --reason …`) in the close-out PR. The W2e checks had missed it: `test:affected` selects tests by import, and this test reaches the engine only at run time.

### 9.3 What W2 leaves, and where it goes

- **F4 with the Gröbner walk:** closed by measurement (decision 109).
- **W2e's three stopped systems, for SLOWRUNS1** (decision 109):
  - Katsura-8 and Cyclic-7 stop in step 2's representation, at D = 256 and 924 points. Their answers would also exceed the 10,000-node document limit.
  - ipp stops in the rebuild over ℚ, after 1.5·10¹¹ units of intermediate coefficient growth.
- **Answers over the 10,000-node document limit:** 8 of W2e's suite (decision 83, a later wave).
- **Describing the regions of W2d's stress cases 1, 3 and 4:** the gate that owns answer presentation (decision 54).
- **Proving that a positive-dimensional piece has no real point:** W3 (decision 75).
- **Virtual substitution, equational constraints at lower levels and a proof-strength CAD verifier:** W3 (decisions 36, 39 and 41, §7.4).
- **L430 over ℂ:** parked for W4 and W5 (decision 108).
- **The parked slow vectors** (`responses-slow.tsv`, 56 runs): recorded before W2. They run in no lane, so W2's approved output changes were never checked against them. SLOWRUNS1 runs them first and brings any interval-only differences to the user, as decision 102 did.

### 9.4 The close-out pull request (decisions 105–107)

- **The spike's output checks are removed:**
  - `crates/rezanova-spike/tests/parity.rs`, `tools/spike1/wasm-parity.mjs` with the runner it alone used (`tools/spike1/page/wasm-runner.mjs`), and `benchmarks/spike1/expected.json`;
  - the two "spike WebAssembly parity" steps of `tools/run-rust-core.mjs`, and their entries in `tools/rust-core-scope.mjs`;
  - `spike-native` now only times, requiring every timed run to repeat its first run's output.
- **The vectors' wording:** "referee" and "TypeScript" leave the vectors' test names, the replay harness and the Equation port tools.
  - The tests are now `*_match_their_record`.
  - The mode the vectors were recorded in is "the recording mode", and its float table is "the recorded values" (`float::with_recorded_values`).
  - One pinned line changes text only (`responses-slow-tally.txt`: "where the record stopped").
- **The print-hygiene golden** (§9.2).
