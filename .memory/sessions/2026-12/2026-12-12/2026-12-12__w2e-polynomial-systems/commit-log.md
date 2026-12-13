# W2e commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/w2-next-gate`, restarted from `main` at `8f0ff82e` after W2d's merge)

0. `db5953ce` 0/n: W2d's close-out (#110 merged; the weekly lane's re-run passed); decisions 57–61 and spec §8 (W2e becomes polynomial systems, scoped by Gate 0 on a public stress suite); the probe (`probe.md`).
1. `2840f6c3` 1/n: the suite's tooling. `tools/equation-benchmark/families.mjs` generates the classic families (Katsura, Cyclic, Eco, Noon, Reimer, Chandra) from their definitions. Cases gain a `count` field (validator), and the benchmark harness fails a counted case whose finite answer has another number of points. `crosscheck.py` gains Singular and msolve backends and a `--tools` option.
2. `91b1db61` 2/n: the generator gains a small expression parser and the five application systems listed with counts in PolynomialTestSystems.jl (MIT; boon, heart, ipp, d1, bacillus), each cited to its original paper (decision 58 as the user kept it: equations only from MIT listings or papers the user brings); 19 letters for unknowns; `crosscheck.py` reads msolve's plain fractions (its linear form) as well as dyadic bounds.
3. `8a590930` 3/n: the suite (decisions 58a, 62–64): `benchmarks/equation/w2e-stress.jsonl` (37 cases with reference counts and sources) and its page-read requests (`requests.ts --suite`); the generator's `--suite` mode, reference counts and complex twins; the baseline of every run on today's engine (`baseline.md`, `baseline.jsonl`, `raw/`).
4. `5a7611ea` 4/n: Gate 0's systems sections (feature `profile` only):
   - every step of the zero-dimensional points and of the verifier;
   - a shape record per pass over a quotient;
   - `tests/systems_measure.rs` (ignored), which runs the stress suite's cases and compares work with the baseline instead of re-running it.

   Work is unchanged, and the recorded vectors match the referee.
5. `afddf271` 5/n: Gate 0's report (`gate0.md`, `gate0.jsonl`, `raw/gate0-sections.md`): the 17 stopped cases and the 20 runs that end. Every stop has one of three walls: the Gröbner basis, the quotient's linear algebra over ℚ, or the verifier. Spec §8.3, journal and current state follow.
6. `32c29ba9` 6/n: decisions 65–69, the user's choices after Gate 0:
   - all four builds, in the order verifier, linear algebra, basis, positive dimension;
   - multi-modular arithmetic with an exact check;
   - the handoff's four questions, written only after every source is read.

   The reading list is `sources.md`.
7. `fcb58ea6` 7/n: decision 70, the handoff's fifth question (positive-dimensional systems that are not triangular), and its sources, 25–34.
8. `a71e3b03` 8/n: notes on batch 1 (`literature-notes.md`): Decker–Greuel–Pfister, Lecerf, Rouillier–Roy–Safey El Din, Safey El Din–Schost, and Bernasconi et al.
9. `62062f78` 9/n: sources 8, 9, 13, 20 and 21, fetched from arXiv. Source 1 still has to be brought, since HAL's files are served from a blocked host.
10. `0ab2d271` 10/n: notes on batch 2 (triangular decompositions): Lazard 1991, Gianni–Trager–Zacharias, Chen–Moreno Maza 2012, Li–Moreno Maza–Schost, and the Thomas decomposition.
11. `3775a9f2` 11/n: the commit log through 10/n.
12. `83aa6804` 12/n: notes on batch 3 (Gröbner bases with signatures): the Eder–Faugère survey, Roune–Stillman, Faugère's F5 report, Dönch, and Kim et al.
13. `2a011d98` 13/n: notes on batch 4 (modular methods and their checks): Idrees–Pfister–Steidel (source 17), Hofstadler–Levandovskyy, Moreno Maza's abstract, Suzuki, and Ma. Theorem 2.4 and the signature cover criterion become the two candidate certificates for the second question.
14. `35012011` 14/n: notes on sources 8, 9 and 13, fetched from arXiv: Faugère–Mou (Sparse FGLM), Dumas–Pernet–Wan (characteristic polynomials), and Berthomieu–Neiger–Safey El Din (the Hermite form of a polynomial matrix). These give three published replacements for the quotient's O(D⁴) determinants.
15. `e53177ff` 15/n: notes on batch 5 (rational reconstruction and good primes): Wang–Guy–Davenport (11), Monagan (10), Pauer 2007, and Abbott–Bigatti–Robbiano. Sources 35 (Gao–Volny–Wang) and 36 (Böhm–Decker–Fieker–Pfister) are added at the user's request.
16. `3b6ecb1e` 16/n: notes on batch 6 (coefficient sizes and duality): Dahan–Schost (6), Bostan–Salvy–Schost (5), and parametric FGLM.
17. `382eaeb1` 17/n: notes on batch 7, the last (Rouillier's RR-3426, Parisse 2021, Cox 2020, Basu's survey); the reading closed (decision 71); the handoff `docs/architecture/equation/w2e-polynomial-systems-handoff.md`; spec §8.4.
18. `b409d838` 18/n: Gemini's review (`gemini-review.md`) and its evaluation (`review-evaluation.md`, probes in `raw/review-probes.md`): the handoff's certificate is unsound (Theorem 2.4 fails for inhomogeneous input); the homogenized check covers only Katsura; the literature notes corrected.
19. `cf8f13b0` 19/n: decisions 72–75 after the review (spec §8.5): the cover criterion for systems with solutions at infinity, a signature algorithm modulo each prime, F4, Traverso and Gao–Volny–Wang read first, real emptiness deferred to W3.
20. `7a217679` 20/n: notes on batch 8 (F4, Noro's lecture notes, Hashemi–Kapur, Bodrato–Zanoni); source 19 read, 18 and 4 read second-hand in Noro's notes; 35 still to bring.
21. `2e0565f4` 21/n: batch 9, arXiv:2202.05742v3 (Verron): not Gao–Volny–Wang; 35 still to bring.
22. `eb6e482c` 22/n: batch 10, Gao–Volny–Wang (ePrint 2010/641, the cover criterion) and Lu–Wang–Xiao–Zheng 2025; spec §8.6, the design draft.
23. `caab9ccf` 23/n: the journal, current state and open questions for 22/n.
24. `c3dfeecb` 24/n (checkpoint, step 1 in progress): decisions 76–77; the verifier keeps the RUR in its rational form (substitution and the separating check multiplied through by powers of g₁, no inverse), and matches claimed points by the roots of each coordinate's eliminant, whose factor must be the claimed coordinate's polynomial. Two new tests; seven mutations caught. Not yet done: the second measurement, the vectors lane, and re-pinning the work pins (with the user's approval).
25. `60fc486e` 25/n: step 1 complete (`step1.md`, `raw/step1.jsonl`, `raw/step1-resultants.jsonl`; spec §8.7). Decision 78 (matching through the eliminants' factors) amends §8.6 item 4. The second measurement: all six verifier stops of Gate 0 end. The vectors lane passed under both digit sizes with byte-identical pins, so nothing is re-pinned.
26. `1cce2ff5` 26/n (checkpoint, step 2 in progress): decisions 79–80. The modular route:
   - **Rebuilt from primes:** the representation and the eliminants (`systems/modular_rur.rs`: sparse multiplication matrices modulo word primes, traces, Newton's identities, Berlekamp–Massey, and rational reconstruction with one more prime agreeing).
   - **Proven exactly** in the solver and again in the verifier (`systems/rur_check.rs`).
   - **The claim** travels in the proof log's in-memory slot.

   Matching refines each root once per width, in fixed point. The substitution check runs in integers with one exact division per equation. Eight new tests. Not yet done: the measurement of the step-2 targets, the vectors lane and its work pins (with the user's approval), mutations, and the records.
27. `93f4c6f4` 27/n (checkpoint, step 2 in progress):
   - **Decision 81:** each slow stress case gets a three-minute ceiling, in measurements and tests only, never in the app (`profile::set_deadline`, read only by the `profile` feature; `GATE0_SECONDS` in `tests/systems_measure.rs`, whose lines are now written as each case ends).
   - **Matching** evaluates at twice the width's bits in fixed point; Katsura-5's matching is back below its exact-disk cost.
   - **Two tests:** a claim refused only by gcd(f, g₁) = 1, and distinct eliminants for x² = 2, y = x + 1. All eleven step-2 mutations are now caught.
   - **Vectors lane** under both digit sizes: all pass with byte-identical pins, so nothing is re-pinned.
28. `7cb24a02` 28/n (checkpoint, step 2 in progress): decisions 82–83, after the stress suite ran under the three-minute ceiling:
   - **Decision 82:** a new W2e step for fast exact real-root isolation, after step 3, for Reimer-5, Chandra-7 and Bacillus.
   - **Decision 83:** answers over the answer document's 10,000-node limit are deferred to a later wave.

   The substitution check now evaluates each equation by a multivariate Horner scheme with every monomial computed once. Noon-5 is solved: 11 real points (published: 11), 30.7 s, 9.7·10⁹ units. Twelve step-2 mutations, all caught. The commit message says thirteen; twelve were run, M1–M12, as `step2.md` lists.
29. `cdd4d0ce` 29/n: step 2 complete (`step2.md`, `raw/step2.jsonl`, spec §8.8). The whole stress suite under the three-minute ceiling: 22 of 37 solved, 4 over the node limit (decision 83), 7 stopped in the basis (step 3), 3 in real-root isolation (decision 82), Cyclic-4 for step 4. Spec §8.6's build gains step 5, fast exact real-root isolation.
30. `6a24b2a6` 30/n: the vectors lane on the final step-2 code, under 64-bit and 32-bit digits (12 of 12 each, pins unchanged), and the WebAssembly benchmark check (plain and SIMD, 0 of 278 differ), recorded in `step2.md`.
31. 31/n: decisions 84 (step 3's modular reductions one at a time first) and 85 (the verifier rebuilds over ℚ from the solver's trace); spec §8.6 step 3 amended.
32. `460c29a2` 32/n (checkpoint, step 3 in progress): the signature basis modulo p (`monomial.rs`, `signature.rs`), the cover certificate over ℚ and the homogenized bound (`cover.rs`), the route with no basis over ℚ (`signature_route.rs`), the claim's count certificate, eliminants by reduced substitution, and the verifier's counted-claim check. Unit tests pass; the vectors lane and the suite measurement were still running.
33. `99ccdcdd` 33/n (checkpoint): decision 86. The route with no exact basis, the homogenized bound and the eliminant substitution are removed. The certified basis (signature run, rebuild over ℚ with the cover check, reduction) replaces Buchberger's grevlex basis in the solver, which falls back to Buchberger. The verifier follows the recipe (`ProofLog::recipe`) in place of the tracked cofactors. Unit tests pass (52) and clippy is clean; the vectors lane and the full suite were still running.
34. `ce359a3e` 34/n (checkpoint): the rebuild divides out its common content every four fraction-free scalings (Katsura-8 in the suite's variable order 7.4·10⁹ → 2.0·10⁹; Cyclic-7 4.8·10⁹ → 1.5·10⁹). The suite measured on 33/n: 24 of 37 solved; the vectors lane unchanged.
35. `ec51d315` 35/n: two tests from the planted-bug run. Three random systems (of 20,000) where a cancelling principal syzygy would certify a wrong basis, and a two-term input whose leading coefficient vanishes modulo p. Fourteen planted bugs: eleven caught, three survive with reasons (`step3.md`).
36. `e3c8a674` 36/n: step 3 complete (`step3.md`, `raw/step3.jsonl`, spec §8.9). All 37 stress cases on the final code: 24 solved, 5 over the node limit, 4 in real-root isolation, 2 in step 2's representation at large D, ipp in its rebuild over ℚ, Cyclic-4 for step 4. The vectors lane passes 12 of 12 under both digit sizes with pins unchanged; the WebAssembly benchmark check finds 0 of 278 differing.
37. `9a97bdfd` 37/n: Kredel–Weispfenning read (batch 11); decisions 87–89; spec §8.10, step 4's design.
38. `1e9dd43e` 38/n (checkpoint, step 4a in progress): decision 90 (§8.10 approved). Term orders in the certified machinery: `TermOrder` (grevlex, lex, block) in the packing, with sort keys, and every comparison of the signature run, the rebuild and the reduction routed through it. The grevlex results are unchanged (54 systems tests pass); the lex and block tests were still running.
39. 39/n: step 4a complete. The lex and block order tests pass: certified lex bases equal Buchberger's on the unit systems and on 4,995 random systems, and block (x₀…x_{n−2}) ≫ x_{n−1} gives the lex eliminant. Buchberger's lex code expects its inputs sorted in lex, which the first test run did not do.
40. 40/n: decision 91 (every dependent target through the parameters gate; a progress handoff for outside review). Spec §8.10 is amended (items 4 and 6, the checks run before the build), and §8.11 is new. The handoff is `docs/architecture/equation/w2e-progress-handoff.md`. The step-4 working plan is `step4-plan.md`.
41. 41/n: Gemini's second review (`gemini-review-2.md`) and its evaluation (`review-2-evaluation.md`, Singular programs in `raw/review-2-probes*.sing`). Decisions 92–95; spec §8.10 amended, and §8.12 added.
42. 42/n: Kapur–Sun–Wang read (batch 12, both papers the user brought); decision 96; spec §8.13, the design for targets with several equations.
43. 43/n (checkpoint, step 4b in progress): `systems/decompose.rs`. Maximal strongly independent sets from the certified grevlex basis's leading monomials (Kredel–Weispfenning's DIMREC) and the dimension. The free targets by decision 93's degree rule: a better-scoring candidate that grevlex does not show is tested by its own lex basis, at most four times. Then one split: the distinct irreducible factors hᵢ of the lex basis's leading coefficients in ℚ[U] (W2c's factoring, capped), and the piece J = I : h^∞ from the certified basis of I + ⟨1 − t·h⟩ (decision 95). Five tests: Kredel–Weispfenning's Examples 1.4 and 2.7, Cyclic-4 (J = ⟨a + c, b + d, c²d² − 1⟩, factors d, d ± 1, d² + 1), and the twisted cubic (x free, nothing to split).
44. 44/n (checkpoint, step 4c in progress): `systems/gated.rs` (every dependent target through the parameters gate, or the plain solver when its group has no other variable; later values substituted into values and conditions; a target taking every value becomes a free parameter of its branch) and `systems/positive.rs` (the walk with each rest as a new system, finite parts by steps 1–3 with exclusions as extra unknowns, drops by radical membership, the union). Wired into `polynomial.rs` only where today's triangular route refuses. Probed end to end: Cyclic-4 (over ℝ and ℂ: its two curves, about 4.5·10⁵ units), the circle at two heights, x² = y² = ½ with z free, and the twisted cubic all solve and verify. xz = y, y² = z and Kredel–Weispfenning's Example 1.4 solve correctly, but today's sampler refuses unions whose pieces share no free target; that awaits step 4d's split certificate. A target with several equations is refused until §8.13 is built. Systems unit tests 60 of 60; the vectors lane 7 of 7, with the benchmark grades unchanged.
45. 45/n (checkpoint, step 4d): the split certificate (decisions 88, 95). The solver records the walk (`positive::SplitClaim`: unit, finite and split nodes with their factors and recipes, and the dropped parts), carried in `ProofLog::split` in memory. `systems/verify_split.rs` replays the walk with inputs it builds itself: each elimination basis of I + ⟨1 − t·∏hᵢ⟩ and J's lex basis are certified from their recipes (`cover::certify_recipe`, any order), each rest is I ∪ {hᵢ}, unit systems must have the basis {1}, and every dropped part must lie in a kept piece by radical membership. The answer must be the one the certified parts give, and every rational piece must satisfy the equations identically. Constant exclusions are decided (a true one dropped, a false one removing its branch). Tests (`positive_tests.rs`): Cyclic-4 over ℝ and ℂ, a curve and a line with different free targets, Example 1.4, the circle at two heights over ℝ and ℂ, x² = y² = ½, the twisted cubic, exclusions, the three lines refused until §8.13, nine tampered claims and a stray point refused. Systems tests 68 of 68.
46. 46/n (checkpoint, step 4c complete): `systems/comprehensive.rs`, Kapur–Sun–Wang's step for a target with several equations (§8.13; decisions 94, 96). The target's elements and every later one get a certified block basis (target ≫ later variables). G_m, the element of least degree in the target, replaces the group where its leading coefficient h ≠ 0, a condition passed to the gate. Each non-constant h makes J ∪ {h} a new system of the walk; it grows strictly, since G is reduced modulo G_r = J ∩ ℚ[later]. A piece with such a hole absorbs no drops. The claim carries each step's recipe; the verifier requires exactly the crowded targets and certifies each step. The three lines solve and verify: (z, 2z, z) for z ≠ 0, (2z, z, z) and (z, z, z); the first value shows as z⁻¹·z², for the W5 simplifier. Two more tampered claims refused. Systems tests 68 of 68.
47. 47/n: step 4 complete (spec §8.14, dossier `step4.md`). New test: the twisted cubic with the isolated point (1, 0, 0), plus a finite part hidden from the claim and the answer together (dropped, or claimed inconsistent). With it, 13 of 14 planted bugs are caught (`raw/step4-mutations.txt`); the soundness identity survives as defence in depth. Cyclic-4 in the suite: solved, 2.4·10⁵ units. Systems tests 70 of 70; the vectors lane 12 of 12 under both digit sizes, pins unchanged; WebAssembly benchmark 0 of 278 differ in both builds.
48. 48/n: decisions 97 (step 5 in full, with ANewDsc) and 98 (one pull request after step 5); sources for step 5.
49. 49/n: step 5's reading and measurements before design. Batch 13 notes (Rouillier–Zimmermann, Sagraloff–Mehlhorn; Kobel–Rouillier–Sagraloff's Algorithm 5 confirmed random). Dossier `step5.md`: the four stopped cases spend their isolation in the Sturm cross-check, the complex catalog and VCA from Cauchy's root bound (2⁴⁷⁶ for Reimer-5's f, against Fujiwara's 2¹¹). Throwaway switches show Reimer-5 solved (9.5·10⁹ units, 14.6 s) once the three are removed, with VCA at 0.6% of it. No engine code changes in this commit.
50. 50/n (checkpoint, step 5): decisions 99–101 and the build.
    - **Decisions:** ANewDsc dropped from W2e; the root bound is the smaller of Cauchy's and Fujiwara's (a power of two); the Sturm cross-check is replaced by a recheck of the Descartes certificate.
    - **`algebraic/certificate.rs`:** the subdivision's final intervals and exact roots. They are checked independently, each interval's count recomputed by its own transform (Sagraloff–Mehlhorn's P_I by Horner); the check also covers the tiling, the bound and the endpoint roots.
    - **`real_roots.rs`:** `fujiwara_bound`, `root_bound` and the certificate wiring.
    - **The catalog's real roots alone** (`RootCatalog::real_roots`, completed later if asked), and a real root's canonical index from them.
    - **The systems route and its verifier** isolate only real roots over ℝ, the eliminants included.
    - **Tests:** five new (`certificate_tests.rs`: the bounds, 240 seeded polynomials against the Sturm count, eleven tampered certificates, the catalog). Library tests pass.
    - **Measured:** Reimer-5 solved (24 points, 9.6·10⁹ units, 15 s). Katsura-7, Chandra-7 and Bacillus verify, but their answers exceed the node limit.
    - **Not yet done:** the recorded vectors are re-recorded in the next commit.
