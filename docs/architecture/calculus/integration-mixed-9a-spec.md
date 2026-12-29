# Integration stage 9A: mixed towers

**Status (2026-12-29):** the plan is approved by the owner (2026-12-23). Part 1 is on `main`: C0, G0a, G0b, G1 and G2a–G2c
(#182, merged 2026-12-25). G3 is next. Dossier:
`.memory/sessions/2026-12/2026-12-23/2026-12-23__integration-9a/`. Papers and reading notes (`literature-notes.md`)
stay in the branch's git-ignored `.task_tmp/integration-9a/`.

## 1. What 9A is

Stage 9 decides integrals that mix algebraic functions (√, roots of polynomials) with eˣ and log, such as e^{√x} or
√(1 + eˣ). 9A builds the fields those integrands live in and carries symbolic constants through the existing layers.
9B (e^/log over an algebraic base), the research step, 9C (algebraic over an e^/log base) and 9D (both orders)
integrate in them.

Today Rust has towers of e^/log over Q(x) (PORT2–3) and towers of algebraic levels over Q(x) with complete algebraic
decisions (PORT4). Neither may sit on the other, and every constant is rational or algebraic.

## 2. Owner decisions

2026-12-15:
1. **Transcendental constants (e³ from e^{x+3} beside eˣ, log 2 from log(2x) beside log x): full support in 9A**, as
   named symbols, through every layer (rational, exponential and logarithmic towers, algebraic curves).
2. **Constants of a mixed tower by the algebraic route:** they are the tower's elements algebraic over its constant
   base (Bronstein, *Symbolic Integration I*, Corollary 3.3.1), found by specialization, PORT4's constant field and
   lifting, completeness by equal degrees. The roadmap's route (orders, then the kernel of D by Barkatou's solver) is
   replaced; the roadmap row is reworded.
3. **The builder is in 9A:** integrand expression → certified mixed tower. The page refuses mixed integrals until
   9B/9C.
4. **An outside review of this plan before building**, its points checked against the literature and recorded.

2026-12-16:
5. **Assumed independence blocks only "not elementary".** An antiderivative found over constants assumed independent
   stays correct if they are dependent (Bronstein 1990, p. 171, citing Davenport 1981); it is returned, verified by
   differentiation, with every denominator built from those constants stated as a nonzero condition. "Not elementary"
   needs proved independence, otherwise "undecided" with the constants named.
6. **Branch constants are fixed by a stated region.** log(x²) − 2·log x is 2πi times an unwinding number (Corless,
   Jeffrey, Watt, Bradford, Davenport); the engine's local-branch practice states the region where it is 0 (x > 0) as
   a condition. No π symbol.
7. **Reduced towers** (Cherry 1985, Appendix, Theorem A.1): the builder rewrites fractional powers of logarithms as
   radicals, e^{½·log x + x} → √x·eˣ. This does not bring special functions into 9A. Reduced towers give
   readable answers, one canonical tower per integrand, and keep special functions possible later without rebuilding
   towers.
   **Revised (owner, 2026-12-27):** special functions and definite integrals will be supported, as capabilities and
   never as a workspace. This replaces the rule of 2026-10-12 (a separate future workspace). Definite integration will be
   part of Integration, which is indefinite only for now (owner, 2026-12-29). 9A's scope is unchanged.
   Side effect, stated: an integrand like e^{½·log x + x} becomes mixed (√x below eˣ), so its decision waits for 9B;
   nothing users see changes, since the app does not adopt logarithmic towers yet and 9B–9D come before wiring.
8. **12 gates, three pull requests:** G1–G5 (the towers), G6–G10 (the layers over symbolic constants), G11 (the
   finale).

2026-12-23:
9. **The plan is approved.**
10. **The study comes before the review** (the owner's proposal): G0 is split, G0a before the outside review and G0b
    after it, so the handoff states what the repository has and what was measured. It still comes before any building
    (decision 4).
11. **Proved theorems only; Schanuel's conjecture is not assumed.**
    - A claimed proof posted in December 2026 is unreviewed.
    - Independence is certified only by the theorems in §3.
    - Where only Schanuel would give independence, the constants count as assumed under decision 5: an antiderivative is still returned, verified by differentiation; "not elementary" becomes "undecided".
12. **Certified numerics come from the shared certified-numerics crate,** a deliberate exception to the no-shared-math rule, built and owned by its own session (owner, 2026-12-23 and 2026-12-24). Integration is its first user.
    - G1's proofs that a quantity is nonzero, and its logarithms for relation finding, use it.
    - Those numeric parts wait for the crate's ball core and its exp and log.

2026-12-24 (G0b, after the outside review, checked against the literature):
13. **Decision 5's conditions are refined.** An answer over constants only assumed independent states three kinds of nonzero condition:
    - every denominator built from those constants;
    - every logarithm's argument;
    - the leading coefficient and the discriminant behind every formal root sum.

    Example: ∫ (c₂ − 2c₁)/((c₂ − 2c₁)x) dx = log((c₂ − 2c₁)x) has no such denominator, yet gives log 0 at c₂ = 2c₁.
14. **The gate list is reviewed and renumbered in build order (§4):**
    - factoring and GCD over Q(c)(α) move up to G2, because G4 and the builder need them;
    - the constants use Gao's method (G4);
    - finding relations with certified numbers becomes G7, right after the builder, so the first pull request waits for the numerics crate's ball core with exp and log;
    - the old G9 becomes G11a–c;
    - three pull requests: G1–G7, G8–G12, G13.

    This supersedes decision 8's numbering.

2026-12-24 (G1's plan):
15. **"Not elementary" by per-step proofs** (refines decisions 5 and 13).
    - Equalities found in the formal field always hold for the true numbers, since specialization is a homomorphism. Only the nonzero steps a run takes need proof.
    - "Not elementary" is given when every nonzero step the run used is proved by a named theorem or an exact argument. Otherwise the answer is "undecided", naming the unproved steps.
16. **π typed by the user is a symbolic constant.**
    - π alone is proved transcendental; with e^{π√d} it is proved independent (Nesterenko).
    - With other exponentials or logarithms it is assumed, and decision 15's per-step proofs still apply.
    - Decision 6 stands: no π for branch constants.
17. **Logarithms of negative constants: the region rule, no iπ, in 9A's real setting.**
    - log(−2) alone is refused.
    - log(−2x) = log 2 + log(−x) only on a stated region (x < 0).
    - iπ as a complex constant comes with Phase 2's complex domain.

2026-12-24 (G2's plan):
18. **Integration builds its own relative van Hoeij factoring over number fields** (Belabas 2004, read in full) for efactor's number-field step.
    - Equation's version (`relative_van_hoeij.rs`, W2b) rests on Equation's own W2a lattice, cut and recombiner and is tuned for Equation.
    - Integration's version is built natively on Integration's Hensel lifting and LLL. It has replayable certificates and is tuned for Integration's later stages (G10, 9B–9D).
    - Reading Equation's design notes is allowed; its code is not copied (the no-shared-math rule; owner: "out own tuned for integration is best for also later stages").
19. **Factoring over Q(c)(α) by Javadi–Monagan's efactor (2009)** (owner: "efactor + our van Hoeij").
    - The constants are fixed at integers; the image is factored over a number field by decision 18's relative van Hoeij; the factors are Hensel-lifted back.
    - Trager's norm stays as the fallback where it wins (small degree against the field's degree) and as the last-resort certificate.
20. **GCD over Q(c)(α) by Javadi–Monagan's sparse modular GCD (2007), with Javadi's 2011 fixes** (owner: "Sparse modular").
    - It is certified by exact multiplication of the cofactors, plus coprimality witnesses: one per variable, a prime, constant values and tower roots mod p where the leading coefficients survive and the gcd is 1 (reviewed).
21. **G2 is three sub-gates in the first pull request** (owner: "I mean one PR with multiple gates"), about 3,000–4,000 lines in all. Each sub-gate is reported and committed on its own:
    - G2a: the three faults, the square-free step and the sparse modular GCD;
    - G2b: the relative van Hoeij over number fields;
    - G2c: efactor over Q(c)(α) with its certificates.

2026-12-24 (after the outside review of G1 and G2's plan, checked; scratch `g2/review2-check.md`):
22. **Decision 15 is amended: typed obligations** (owner: "Yes, typed obligations"; built first in G2a, "First item of G2a").
    - A Risch run also branches on facts that are not single nonzero tests:
      - a constant that is not an integer or not rational (pole and degree bounds; ratios in the structure theorem);
      - Q-linear independence (the structure theorem, residues);
      - irreducibility over the constants;
      - non-torsion over the symbolic constants, which holds at the true values only if they have no hidden relation.
    - Example, checked exactly: s₁ = log(3 + 2√2) and s₂ = log(17 + 12√2) are both admissible in G1, but s₂ = 2s₁. ∫ e^{(s₂/s₁)·ln x + x} dx = (x² − 2x + 2)eˣ, yet a run would branch on "s₂/s₁ is not a positive integer".
    - The conditions record holds four kinds of obligation:
      - nonzero;
      - not in Z or not in Q;
      - Q-linearly independent;
      - algebraically independent (for irreducibility and torsion by specialization).
    - "Not elementary" is given only when every obligation the run used is proved; otherwise the answer is "undecided", naming it. Verified answers still need only the nonzero conditions (decision 13).

2026-12-24 (G2b's plan):
23. **G2b certifies a factorization over a number field by degree patterns first, otherwise by the lattice-stage certificate** (owner: "Patterns first, lattice proof").
    - Each knapsack stage carries its transformation matrices and exact Gram–Schmidt norms, which a checker verifies by multiplication alone (the approach formally verified by Thiemann et al., J. Automated Reasoning 2020).
    - **Amended after the outside review of G2b's plan** (owner, 2026-12-24: "Yes, drop V"): one matrix U per stage, with F = U·R, proves that the stage's lattice lies inside the reduced one. That inclusion is all a cut and the end condition (BvHKS Lemma 3.4, which needs only L ⊇ W) require. The reverse matrix V and the unimodularity test are dropped. The checker still recomputes the exact Gram–Schmidt norms and requires R of full row rank.
    - The certificate exists whenever the algorithm concludes, including cases degree patterns can never prove (X⁴ + 1 over Q(√3)).
    - Trager's norm stays only as the fallback producer where it is faster (small degree against the field's degree).
24. **G2b builds on the exact path.**
    - The producer is the crate's exact integral LLL with Storjohann's deferred size-reduction (ETH TR 249, §4), keeping U exactly. The checker's Gram–Schmidt data are exact.
    - **Amended after the build** (owner, 2026-12-25: "yes"): the producer is the crate's exact integral LLL without the deferred size-reduction. With U kept exactly, the deferral took S₇ (64 local factors) from 1.2 s to over 300 s and gained nothing on S₆. Without TR 249's modular arithmetic the unreduced entries grow (TR 249, p. 11), and that arithmetic keeps U only modulo M.
    - The approximate L² producer (Nguyen–Stehlé 2009) and interval checks of the Gram–Schmidt norms wait for the shared numerics crate's gate N2 (balls and rounded numbers), which has no date. The numerics session advises the exact path until N2 merges.
    - The certificate (R, U) is the same either way, so the later switch needs no double work.

2026-12-25 (G2c's plan):
25. **efactor serves fields with algebraic levels over the symbolic constants; Q(c) itself keeps its existing route** (owner: "Keep it there"). That route took 0.5–1 ms on every case measured; the slowness is only with algebraic levels (xⁿ − c over Q(c)(c^{1/n}) unfinished at n = 11).
26. **G2c recombines by subsets up to 8 local factors and by linear algebra above** (owner: "Linear algebra above 8"). The linear algebra works on D·f·g′/g, whose θ-coordinates are polynomials in c of degree at most d_max by P1 and the repaired P3. It is a producer behind the same certificate (the exact product and a good point); Trager's norms stay the last fallback.

2026-12-25 (during G2c's build):
27. **The lift takes one symbolic constant at a time; each stage after the first evaluates the earlier constants at points and recovers them by interpolation** (owner: "Lift one at a time", then "Option 1", evaluate and interpolate, after the exact version proved slow).
    - Lifting all constants at once in one multivariate series took x² − c₁c₂c₃ 44 s; Trager's norms take 15.8 s.
    - One constant at a time with exact rational functions in the earlier constants did not finish in 600 s. The run was stopped by its watchdog.
    - So stage s ≥ 1 works over number fields only, in the style of Javadi–Monagan:
      - fix values b for c₀, …, c_{s−1} on a grid that grows;
      - lift the previous stage's factors, evaluated at b, in c_s over L_b = Q[T]/χ(b, a_s, …, T);
      - interpolate every coordinate coefficient over the grid;
      - check the interpolant at one more point;
      - rebuild the factors over the next field;
      - accept them only by the exact product.
    - The producer changes; the certificate (the exact product and a good point) does not.
    - **As built (2026-12-25):**
      - Each stage hands on a table of its factors' coordinates (M·g's θ-coordinates as rational polynomials).
      - The next stage evaluates the table at points over number fields, so only the last stage computes in Q(c), with
        one inverse of M for all factors.
      - The interpolation is recursive, each row with its own good values, and is checked at a fresh point.
      - The groups are the join of the points' partitions: a point's partition only refines the true one. The
        `literature-notes-3.md` counterexample is a test.
      - The precision stops at a proven cap on M·g's coordinate degrees (Euler's dual basis, ultrametric root bounds;
        PO-8 there).
      - x² − c₁c₂c₃ now takes 5.9 s (Trager 15.8 s); 2.8 s of it is the presentation over Q(c).
28. **More than 8 local factors: both linear-algebra systems, with the exact System B** (owner: "Both, exact B", after the third outside review and a prototype on 45 exact fixtures; refines decision 26).
    - System A (Belabas–van Hoeij–Klüners–Steel 2009, §4.3) runs step by step inside the precision doubling. It stops when its kernel has dimension 1 (irreducible) or its 0/1 partition passes the exact product.
    - If A has not stopped by σ_B, the exact System B (Lecerf 2010, transferred: one exact pseudo-remainder in the stage field's E[x]) runs once. The lift never goes past σ_B.
    - B's kernel ⊆ W ⊆ A's kernel at every precision, so equal kernels prove W over the stage field. The certificate is unchanged.
    - A faster System B by evaluation at points mod a prime is added later only if the Rust timings show B is too slow.
29. **Every tower level proves its relation separable by one coprimality image** (owner: "One-image witness"; replaces the symbolic Bézout s·m + t·m′ = 1).
    - The witness is G2a's: a point of the constants and a prime at which m and m′ keep their degrees and their images are coprime. So the resultant is nonzero, checked in under a millisecond.
    - The Bézout cost 0.78 s to build and 2.0 s to check, twice, for K's presented level over Q(c₁, c₂, c₃).
    - The level's Bézout is never written into a certificate, and no code uses its cofactors (checked; the outside review agrees).
    - Characteristic 0 makes a certified irreducible relation separable anyway; the explicit witness also covers a relation that is only square-free.
30. **Certificate (b), degree patterns at places of K, is built and kept** (owner: "Build it in G2c", then "Keep" after the measurement).
    - Places are degree-one places of K′ = Q(c)[T]/χ. A place qualifies when the Jacobian condition holds (χ_T(c₀, r) ≢ 0), ℓ(c₀, r) ≢ 0, the denominators survive, and the image is square-free. These conditions keep every factor's specialization defined with its degree.
    - Places are combined with good points' G2b factorizations.
    - Used before sampling, after sampling, and per factor after lifting. It also replaces the one-point-per-factor proof (a point with an irreducible image is the special case).
    - Measured:
      - no gain on the families;
      - 88 ms → 9 ms on x² − (u − 2)²v over Q(u, v)(√2);
      - at most ~5 ms of cost when it does not conclude.
    - Only degree-one places are used, so the rule for non-square-free norms at higher-degree places is not needed.
31. **efactor reaches the engine through a new entry at its own level, not a hook inside alg_factor** (owner: "New entry in G2c", asked twice).
    - The entry, for towers over Q(c), runs Yun's square-free decomposition with G2a's certificate, then efactor on each part, with Trager's norms for any part it cannot settle.
    - It has its own certificate and wire format.
    - alg_factor, its frozen wire, and the levels' Trager evidence are untouched: a factorization stored as a level's evidence cannot hold an efactor certificate.
32. **The first pull request holds G1–G2** (owner: "commit and push G2 gates and open their PR", 2026-12-25; it was to hold G1–G7). It is #182. The rest follow as G3–G7, G8–G12 and G13.

## 3. The mathematics it rests on (sources read; details in `literature-notes.md`)

- **The structure theorem with algebraic levels.** Bronstein's book, Theorem 9.3.1 (Risch 1979) and Corollary 9.3.1
  with the algorithm on p. 285: in an elementary extension of C(x) (algebraic generators allowed) with constants C, a
  new log a or e^b is a monomial exactly when a rational linear system has no solution; a solution gives the
  dependency and the constant it introduces (Example 5.2.1: log(2x² + 2x) = log 2 + log x + log(x + 1)). Hebisch
  2018 (Lemma 12) states it for any l-closed field: algebraic levels add nothing to the span W. Blake 2026 (Part III,
  p. 6) found 7 false "not elementary" certificates without it. Theorem 9.4.1 is Rothstein–Caviness.
- **Constants.** Corollary 3.3.1 (constants of an algebraic extension = algebraic closure of the old constants) and
  monomials keep constants, so a tower's constants are its elements algebraic over its constant base. Chèze–Lecerf
  2007: the same field is the field of definition of the absolute factors.
- **Regular extensions** (Bronstein 1990, p. 128): for a transcendental level t over k, each algebraic level above it
  needs the algebraic closure of k (the field *below t*) in the extension. y² = x over Q(x)(eˣ) lives over Q(x)(√x), so the
  algebraic level moves below t and the new constants are computed again (wording made exact at G0b); 9B–9D assume it.
- **Blake does not check the constants** (Part II, (T4) "out of scope"): 9A does, with a certificate.
- **Independence that can be proved.** The full table, with pages, is in `literature-notes.md`.
  - **Exponentials:** e^{α₁}, …, e^{αₙ} with algebraic αᵢ that are linearly independent over Q are algebraically independent (Lindemann–Weierstrass). Baker 1975, Thm 1.4 (p. 6), also decides whether Σβᵢe^{αᵢ} = 0.
  - **One logarithm:** every nonzero logarithm of a nonzero algebraic number is transcendental (Hermite–Lindemann), π included.
  - **Gel'fond–Schneider:** α^β is transcendental for algebraic α ≠ 0, 1 and algebraic irrational β (2^{√2}; e^π = (−1)^{−i}). Baker's Thm 2.1 implies it.
  - **Several logarithms:** if log α₁, …, log αₙ are linearly independent **over Q**, then 1, log α₁, …, log αₙ are linearly independent over Q̄ (Baker 1975, Thm 2.1, p. 10). Multiplicative independence of the αᵢ is not the hypothesis. With complex branches the two differ: log 4 − 2·log 2 can be 2πi (corrected at G0b). Also β₀ + Σβᵢ log αᵢ ≠ 0 whenever β₀ ≠ 0 (Thm 2.2, p. 11). So once the multiplicative relations are known (G1), whether a linear form in logarithms is zero is decided exactly.
  - **π with e^{π√d}:** algebraically independent (Nesterenko 1996, Cor. 6, p. 1322; Gramain, ICM 1998, Cor. 5, p. 176).
  - **Gel'fond's α^β, α^{β²} (β cubic):** independent (Baker, Cor. of Thm 12.1, p. 118). These are not met in 9A's integrands.
  - **Open:**
    - two logarithms, algebraically;
    - e^{a} with log b (e with log 2);
    - e with π;
    - log π, even its transcendence (Baker, p. 119).

    Each would follow from Schanuel's conjecture.
  - **Schanuel is not assumed** (owner, 2026-12-23). The December 2026 AI-generated claimed proof is unreviewed. FLINT's development head relies on it; 9A does not.
- **Zero tests (decision 5's split).**
  - Numerics prove only that a quantity is nonzero: a certified ball that excludes 0. The balls come from the shared certified-numerics crate, owned by the numerics session (owner, 2026-12-23/24).
  - Zero comes only from the theorems above or from exact algebra.
- **Relations (G1).**
  - **Rational arguments:** exact by factoring (logarithms of primes; every e^{p/q} a power of one e^{1/L}).
  - **Algebraic arguments:** Ge's complete algorithm, from its only open account (Babai–Beals–Cai–Ivanyos–Luks, DIMACS TR 95-32).
    1. A coprime-base refinement of the ideals (αᵢ), then the integer kernel. No integer factoring.
    2. LLL on the units' logarithms. Each relation found is proved by Voutier's bound (Cor. 2, 2/(log 3d)³). Completeness is certified by the rank (one nonzero ball determinant) and an HNF saturation.
    3. Exact roots of unity.
  - **Exact fast paths come first:** rationals, exponentials, and roots of one polynomial (Zheng 2019).
  - **Then the logarithms' own relations:** L_log = {m ∈ L : (1/2πi) Σ mᵢ log αᵢ = 0}. That quantity is an integer for m ∈ L, so a certified ball of radius < ½ decides it. Baker then decides linear forms on a basis of the logarithms.
- **Constants of a curve over Q(c) (G4):** Gao's method (Gao 2003, Thm 2.3: characteristic 0 and gcd(F, F_y) = 1).
  - The solution space G maps bijectively onto k′ by g ↦ g/F_y (ours; reviewed at G0b), so dim G = [k′ : k].
  - k′ = k is certified by kernel dimension 1 at a specialization mod p, since rank only drops. Otherwise r exact kernel vectors, the generator's minimal polynomial checked in K, and the absolute factor's norm checked against F.
  - The residue-degree divisibility test, [k′ : k] dividing every place's degree, is a sound but incomplete shortcut (y² = −(x² + 1)).
- **Torsion over Q(c) (G12):** in characteristic 0, specialization at a good point is injective on torsion, isotrivial curves included. The decision runs both ways: non-torsion at c⁰ proves non-torsion; order N at c⁰ calls for ℓ(ND) over the exact constant field. Torsion at a specialization alone never proves torsion (Masser–Zannier 2020; at e = 1/8, P₊ on y² = x³ + e becomes a point of order 6, yet P₊ is non-torsion).

## 4. The gates (build order; each reported before its commit)

| Gate | Content | Exit evidence |
| --- | --- | --- |
| C0 (built) | Records: 9A planned (spec, roadmap row reworded, decisions 1–9, journal, current state, dossier); INTEGRATION-TS-REMOVAL (#119) and DEAD-CODE-REMOVAL1 (#142) closed; the 2026-12-20 answer lifecycle in the roadmap. | Memory check green. |
| G0a (done 2026-12-24, §8) | Study, read-only, before the outside review: where each Rust layer assumes constants in Q or a number field and what it needs over Q(c₁, …), with sizes; the fixture corpus checked exactly (scratch); both constants methods over Q(c₁, …) tried on real cases; the independence table drafted; the review handoff refined with these results. | G0a report; the refined handoff. |
| G0b (done 2026-12-24, §9) | The outside review checked against the literature: three papers' worth of leads read in full, each claim adopted, refined or dropped; the constants method and the independence table settled; the gate list changed (decision 14). | The G0 report (§8, §9); the list recorded the same day. |
| G1 (built 2026-12-24, §10) | Symbolic constants, the exact part: Q(c₁, …, c_k)(α) as one exact field type (the Q-coordinate map: a common denominator in Z[c], then monomial coefficients); each symbol's source (e^α, log β) and provenance (proved independent, or assumed), carried through every later result; the nonzero conditions of decision 13 collected; exact relations: rationals, exponentials, roots of one polynomial (e⁶ = (e³)², log 4 = 2·log 2, e^{3/2}); Baker's and Lindemann–Weierstrass's exact zero tests on a known basis. | Field laws, relation normal forms, certificates replayed. |
| G2a (built 2026-12-24, §11) | First, decision 22's typed obligations in G1's conditions record and certifier (not in Z or Q, Q-linear independence, algebraic independence; proofs from the coprime base, Zheng, Baker, Lindemann–Weierstrass and Nesterenko), with the review's fixtures F1, F3 and F4 as tests. Then the three faults in the existing multivariate factoring and proof code (owner, 2026-12-24: fixed here), with rank witnesses as new encodings, old forms still decoded, and no frozen record affected; the flat factorization's square-free step proved by one image; the sparse modular GCD over Q(c₁, …)(α) (Javadi–Monagan 2007 with Javadi's 2011 fixes), certified by cofactors and coprimality witnesses (decision 20). | The faults' regression tests; every factoring certificate over two or more inner variables replayed with producers refused and decoded; GCDs of degree 5 and more over Q(c)(α); factor-g1's certificates unchanged. |
| G2b (built 2026-12-25, §12) | Integration's own relative van Hoeij factoring over number fields (Belabas 2004; decision 18) on its Hensel lifting and LLL, with replayable certificates. | Exact divisions and irreducibility certificates replayed; Φ_n(X+Y) and Swinnerton-Dyer families against Trager. |
| G2c (built 2026-12-25, §13) | efactor over Q(c₁, …)(α) (Javadi–Monagan 2009; decision 19): a good integer point, G2b on the image, Hensel lifting back, recombination; irreducibility by degree patterns, a good point, or Trager's norm; Trager as fallback; wired into `SymbolicConstants` and `AlgebraicField<'_, SymbolicConstants>`. | The measured blow-ups passing (x^n − c beyond n = 5, norms of degree 16 and more, two constants), with times; certificates replayed; frozen vectors unchanged. |
| G3 | The mixed field: levels of any kind in any order over Q(x), coefficients in G1's field; arithmetic, the derivation (implicit for algebraic levels) checked by dual numbers; embeddings; an algebraic level can be inserted below existing transcendental levels; algebraic levels proved irreducible over the algebraic closure of the constants (Capelli) and separable. | Laws, derivation checks, irreducibility certificates. |
| G4 | Constants of a mixed tower and each algebraic level's regular extension, by Gao's method level by level (§3), with the residue-degree test as a shortcut. | G0a's seven curves (2, 2, 1, 3, 1, 1, 4); P4 finds √2; y² = x over Q(x)(eˣ) moves below eˣ; certificates replayed. |
| G5 | Exponential and logarithmic admission by the structure theorem: the differentiated system solved first, its constant offset found in the constant field; W kept along the tower; number-field and symbolic constants; a dependent level's invariant (replacement, refined generator θ = θ′ᵈ, or a new constant symbol); results over assumed constants marked; branch constants fixed by region. | Every admission replayed with producers refused. |
| G6 | The builder: expression → reduced, certified mixed tower, in the reviewed order: constants normalized; exponentials pre-reduced (Cherry; constants into the constant field); logarithm arguments factored; fractional refinement across siblings (Blake's lemmas checked first, preprints); each radical admitted at once (irreducible over the closure of the constants, hidden constants extracted, levels above re-checked after a refinement); then the structure theorem; a well-founded order so it terminates. | Blake's dependent cases, the review's fixtures (F1–F3, P1, P2), canonical towers for reordered inputs. |
| G7 | Relations among constants with certified numerics: Ge's complete algorithm for algebraic arguments, the logarithms' own relation lattice (branch integers by balls), each relation and the rank certified. Uses the shared certified-numerics crate; waits for its ball core and exp/log. | Relations proved, completeness certified, F3 found; second pull request (decision 32). |
| G8 | The rational and exponential layers (PORT1–2) over symbolic constants. | Frozen vectors unchanged; new constant cases. |
| G9 | The logarithmic and exponential towers (PORT3) over symbolic constants: each descent to Q classified (rational unknowns stay over Q, constant unknowns over Q(c₁, …)). | Same. |
| G10 | Splitting and rupture fields over Q(c₁, …)(α) for curve residues (the rest of the old G8). | Same, with exact checks. |
| G11a | Algebraic curves over symbolic constants, I: the curve over C(x), integral bases, places. | Same; `records-alg.jsonl` unchanged. |
| G11b | II: divisors and Riemann–Roch (Hess's L(0) as an assertion). | Same. |
| G11c | III: Hermite reduction, residues, the logarithmic part and the proof; it never says "not elementary" before G12 is wired ("undecided, torsion pending"). | Same. |
| G12 | Torsion and non-torsion over symbolic constants, both ways: a good rational point certified (reduced fibre, no degree drop, δ over every point, covers étale); non-torsion there proves non-torsion; order N there calls for ℓ(ND) over the exact constant field. | Same, with N3 and the e = 1/8 case; third pull request (decision 32). |
| G13 | The finale: the corpus end to end (towers built and certified; integrals the existing layers decide, decided over symbolic constants); proof formats and replay; 9A's frozen vectors and canonical records; both WebAssembly builds. | Fourth pull request (decision 32). |

## 5. Why these gates

- **One certified object per gate.** Each gate ends with something that has its own checker and proof replay: a
  field, a constant field, an admission, a builder, one layer over symbolic constants. Gates are reported before
  their commits, and a reportable unit has to be checkable on its own.
- **Strict dependency order (renumbered at G0b).**
  - **G1 before everything:** every coefficient lives in the constant field, so the mixed field is built on symbolic constants once, not rebuilt later.
  - **G2 next:** G4's constants and G6's irreducibility tests factor over Q(c)(α).
  - **G3 before G4:** the constants are computed in the mixed field.
  - **G4 before G5:** Theorem 9.3.1 assumes the tower's constants are known.
  - **G5 before G6:** the builder composes admissions.
  - **G7 after the builder** (the owner's choice), so relations are complete before the layers.
  - **G8–G12 follow the layers' own dependencies:** only the algebraic layer uses splitting fields (G10 before G11). Torsion comes last because it needs curves and reuses PORT4 at a specialization.
- **G2's sub-gates** (decision 21): the faults and the GCD first, then the number-field factoring, then efactor on top of both.
- **Size.** The layers that must work over symbolic constants hold about 55,000 code lines (rational 2.1k,
  exponential 2.4k, towers 8.8k, number fields 5.0k, algebraic curves 27.2k, finite fields and reduction 6.3k). My
  first list put them in three gates; one gate per slice keeps each review bounded and lets each slice's frozen
  vectors prove nothing changed. G0a's sizing split the curves into G11a–c (about 6,100, 4,400 and 7,200 lines); G0b moved factoring over Q(c)(α) up to G2 and
  put numeric relations right after the builder (G7, decision 14).
- **Not more.** The tower gates are each one object whose parts are only testable together (arithmetic and
  derivation in G2; the system and its invariants in G4).
- **G0 can change the list.** The constants method over Q(c₁, …) and the review's findings are settled there.

## 6. Delivery and verification

- Pull requests (decision 32): part 1, G1–G2, is #182, merged on 2026-12-25. Then G3–G7 (it waits for the certified-numerics crate, G7), G8–G12, and G13. Each gate committed once verified and reported.
- Rust only: the touched modules' tests and their dependents; new vectors from exact computations; every certificate
  replayed with producers refused; the frozen vectors and canonical records unchanged; clippy, fmt, file sizes,
  license headers, the memory check; planted faults and the full check list once on the final code; WebAssembly
  parity where exported.

## 7. The outside review (between G0a and G0b; done, §9)

The outside review: a self-contained handoff (claims M1–M8, seven questions, the gate list, the literature status) is
refined with G0a's results and goes to an outside reviewer through the owner. Each answer is checked against the literature and recorded, with what is
adopted, refined or dropped, in G0b.

## 8. G0a results (2026-12-23 and 2026-12-24)

Read-only study on `main` `33591108d`. Scratch work is in the branch's git-ignored `.task_tmp/integration-9a/`.

- **Size.** 71,904 code lines in 176 modules, test harness left out.
- **Towers (PORT3) are flat:** fractions of polynomials over Z (`tower.rs`, `zmv.rs`).
  - Independent transcendental constants can be extra innermost variables with derivative zero. Z[c, x, t] is still a unique factorization domain, so canonical forms, equality and GCD carry over.
  - The descent to Q (`coefficients.rs`) then gives exactly the rational solutions. Unknowns that are themselves constants need monomials in x and t only, with coefficients in Z[c].
  - Towers have no algebraic constants today.
  - `AlgebraicTower<B>` is generic over its base, so the mixed field can be a finite extension of Q(c)(x, t₁, …).
- **The curve layer over Q(c₁, …),** by a compiler experiment repeated on 2026-12-24.
  - **Method:** its constant-field aliases were pointed at a stand-in field that has only the generic field traits (no reduction mod p, no ordering).
  - **Errors:** 470 in the library (386 in the crate, 84 in the harness), plus 92 in tests only.
  - **The crate's 386 places by class:**
    - 232 change only types;
    - 110 need G8's machinery (factoring, GCD, norms, splitting fields over Q(c)(α)): 52 functions, 2,235 lines, calling into G8;
    - 10 need new code over Q(c);
    - 34 can specialize c at a good rational point: 29 functions, 990 lines, plus 10,182 reused lines. Non-torsion carries over, and in characteristic 0 torsion injects.
  - **What compiles unchanged:** about 7,000 curve lines (Hermite reduction, Riemann–Roch, ideals, valuations, maximality).
  - **The new code:**
    - a Q-coordinate map for Q(c)(α): a common denominator in Z[c], then the numerators' monomial coefficients (about 400 lines);
    - integer row units (47 lines);
    - a Round 2 residue-field seam (63 lines).
  - **All three come from the flat view,** by reusing `mv_factor`'s certified multivariate factoring and `zmv`. New mathematics is needed only in G8 (fast GCD over Q(c)(α)) and in G10 (choosing and certifying a good specialization point).
  - **Limits:** the compiler hides follow-up errors, and code that type-checks is not yet code that works.
- **The constants of a curve over Q(c)** (exact trials on 7 curves).
  - **Fixing c can break the field:** √c splits at c = 4. It can also add constants: √2 appears at c = 2.
  - **Fixing x (and t) and keeping c bounds the constant degree** by the residue degree. The bound held in 21 of 21 trials but was often too high. Closing the gap needs one of:
    - a lifted generator whose degree meets the bound;
    - intersecting residue fields at several points;
    - a place of degree one.
  - **Hess's route** gives the constants directly, but needs integral bases over Q(c)[x], about 2,500 lines of the curve layer, in G3.
  - The certifiable route is a question for the review.
- **Fixtures.** 19 cases pass exact differentiation: the seven earlier review cases, hidden constants (√2, √c), dependent exponentials needing refinement, forced symbolic constants (e³, log 2), the reduced-tower rewrite, and the branch case. The branch case gives −2πi at x = −1 without the stated region.
  - Missing: a case where a wrong constants computation gives a false "not elementary".
- **Literature.** Five batches, read in full with pages recorded. The independence table, zero tests and relation finding are in §3.
- **Proposed gate change** (decided at G0b, decision 14; the old G9 is now G11a–c):
  - **Split G9 in three:**
    - G9a, the curve over C(x) and places: 6,090 lines, 39 places;
    - G9b, divisors and Riemann–Roch: 4,390 lines, 42 places;
    - G9c, Hermite reduction, residues, the logarithmic part and the proof: 7,176 lines, 101 places, holding all the new code.
  - **If G3 takes Hess's route,** the integral-model stack and factoring over Q(c) move into G3.

## 9. G0b results (2026-12-24)

The reviewer's reply was checked point by point. Three helpers read the decisive sources in full. Scratch notes: `.task_tmp/integration-9a/g0b-check.md`, `notes-g0b-gao.md`, `notes-g0b-torsion.md`, `notes-g0b-relations.md`.

- **Adopted, as corrections to this spec:**
  - Baker's hypothesis: the logarithms are Q-linearly independent, not the numbers multiplicatively independent. Branch integers decide the gap.
  - Hermite–Lindemann for nonzero logarithms; the Gel'fond–Schneider row.
  - The exact wording of regular extensions (the closure of the field below t).
  - Decision 5's conditions refined (decision 13).
  - The builder's order (G6).
  - Factoring moved up (G2).
  - G11c's guard.
- **Adopted after reading in full:**
  - **Gao's method for the constants** (Gao's 2001 preprint, pp. 1–28; Chèze–Lecerf 2007, pp. 1–35). Our proof that its solution space is the constant field was reviewed. It agreed with the true degree on all seven G0a curves.
  - **Torsion by specialization, both ways** (Masser–Zannier, Acta Math. 225, 2020, pp. 227–313; open statements for injectivity).
  - **Ge's complete relation algorithm** (Babai–Beals–Cai–Ivanyos–Luks, DIMACS TR 95-32; Zheng and Xia, arXiv 1808.02712; Zheng, arXiv 1912.07202; Kreuzer–Walsh, arXiv 2307.09394; Voutier 1996).
- **Refined:** the reviewer's relation algorithm.
  - Its quoted Voutier bound fails at degree 2; Cor. 2 is used instead.
  - Its completeness argument was missing a step: the rank certificate and HNF saturation.
- **Dropped:**
  - Hess's L(0) in the constants gate (kept as an assertion in G11b);
  - FLATTER and BLASTER (sizes too small to need them).
- **Fixtures added, checked exactly:**
  - F1: a missed hidden √c gives a false "not elementary";
  - F2: a hidden √2;
  - F3: a missed relation, 3 + 2√2 = (1 + √2)²;
  - P1 and P2;
  - N3: non-torsion at e = 3, and the e = 1/8 trap.
- **To bring (optional):**
  - Ge's thesis (1993), his Math. Comp. 1994 and FOCS 1993 papers;
  - Gao's published version;
  - Masser 1988, BLR's *Néron Models*, Katz 1981, Duval 1991, Stichtenoth.

## 10. G1's plan (2026-12-24)

Sources: `.task_tmp/integration-9a/g1/rust-study.md` and `g1/literature-notes.md`, read in full. Pages are recorded there: Bernstein 2005, Bach–Driscoll–Shallit 1990, Zheng 2019, the D5 note of 1985, the Karimov et al. 2025 survey on Schanuel, and Corless–Jeffrey–Stoutemyer 2020.

- **The field Q(c₁, …, c_k): `SymbolicConstants`,** the twin of `RationalFunctions` (Q(x)).
  - Its element is the flat `tower::Element` at arity k, with the constants as innermost variables, so towers embed them by padding.
  - It implements `Ring`, `IntegralDomain`, `Field`, `AlgebraicBase`, `TragerBase`, `ConditionBase`, `DerivationBase` (derivative zero) and `Wire`.
  - It also implements `PresentBase`: reduction mod p substitutes a value mod p for each cᵢ, and only a squarefree image counts as proof.
  - Not `RealField`.
  - Small entry points let `tower`, `tower_factor` and `coefficients` run with no tower levels.
- **Algebraic constants Q(c)(α): `AlgebraicField<'_, SymbolicConstants>`.**
  - Factor first: each new algebraic constant's polynomial is factored over Q(c) by the certified multivariate factoring, and a primitive element is kept.
  - If a zero divisor appears anyway, that level is split in place (D5).
  - Towers of several algebraic constants, and factoring over them, are G2's.
- **Symbols.** A growable table; elements embed by padding when a symbol is added mid-build.
  - Each symbol has a kind: e^α with α algebraic, log β with β > 0 algebraic, or π (typed).
  - Each symbol also has its source expression and a provenance.
- **Exact relations, normalized as symbols are added:**
  - **logarithms of positive rationals:** over a coprime base, with no integer factoring (Bach–Driscoll–Shallit refinement; Bernstein's Thm 6.7: the exponents are unique). Pairwise coprime integers > 1 have Q-independent logarithms, and Baker then gives independence over Q̄ with 1. Example: log 4 = 2·log 2.
  - **exponentials:** Q-linear relations among the exponents in a number-field basis, with rational exponents scaled to one e^{1/L}. Examples: e⁶ = (e³)², e^{3/2} = (e^{1/2})³. Lindemann–Weierstrass proves the basis independent.
  - **roots of one polynomial:** Zheng's exact branch either proves independence or says nothing. What it can't decide waits for G7.
  - **logarithms of negative constants:** decision 17.
- **The per-step certifier (decision 15).** For each nonzero step it tries, in order:
  1. a nonzero element of Q or of a number field;
  2. a monomial in nonzero symbols;
  3. a nonzero polynomial in one proved-transcendental symbol;
  4. a linear form in logarithms on a Q-independent basis (Baker, Thm 2.1);
  5. a polynomial in the exponentials of a Lindemann–Weierstrass group;
  6. a sign certificate (e^{real} > 0; log q > 0 for q > 1);
  7. otherwise "assumed", recorded with the step.

  Decision 13's conditions are collected with their status.
- **Zero test:** canonical form. Formal zero is true zero; formal nonzero goes to the certifier.
- **Q-coordinate map:** a common denominator in Z[c], then the monomial coefficients, by reusing `coefficients::descend_evidence`.
- **Not in G1:**
  - factoring over towers of algebraic constants (G2);
  - the mixed field (G3);
  - relations among logarithms of non-rational algebraic numbers, and certified numerics (G7).
- **Size:** about 2,400 new production lines in 8–10 modules, plus about 60 lines of entry-point edits.
- **Exit evidence:**
  - the replay gap stated: certificates are replayed for one constant, and for several constants wherever no factoring certificate spans two or more of them. The three faults behind the gap are G2's (owner, 2026-12-24);
  - field laws as property tests;
  - relation normal forms (the examples above, F3's base case, coprime-base cases with large integers);
  - every certificate replayed with its producer refused, and the certifier's proofs replayed;
  - the existing frozen vectors and canonical records unchanged;
  - clippy, fmt, file sizes, license headers, the memory check;
  - planted faults on the final code.

  Reported before its commit.

### G1 as built (2026-12-24)

- **Modules**, in `crates/rezanova-integration/src/`, about 2,700 production code lines (plan: about 2,400) and about 2,000 test lines:
  - `symbolic_constants` (291): the field Q(c₁, …, c_k), with all nine base traits but an ordering;
  - `constant_symbols` (711), with `provenance` (90), `substitution` (319) and `signs` (60): the symbol table, its groups, provenance and certificates;
  - `coprime_base` (121);
  - `integer_hnf` (214);
  - `root_relations` (196): Zheng's exact branch;
  - `constant_nonzero` (371), with `algebraic` (163): the per-step certifier;
  - `constant_conditions` (171): the conditions record.

  Entry points: 55 lines in `tower`, `tower_factor`, `coefficients`, `alg_factor` and `proof/alg_wire`, with no behaviour change for existing callers.
- **Design as built:**
  - **Requests and symbols are kept apart.** Every addition recomputes the groups from all requests, so the symbols are canonical in any order:
    - the Hermite basis of the exponents;
    - e^{π√g} classes, with g the gcd of the class's d;
    - the natural coprime base, with perfect powers reduced to their roots so that log 4 = 2·log 2.

    A change of basis returns a substitution, checked exactly on the symbols and as a ring homomorphism.
  - **Wire:** two default reader methods, so a base whose values depend on the instance (Q(c)'s arity k) is read through the instance. Q and Q(x) read exactly as before.
  - **e^{π√d} is its own symbol kind,** so Nesterenko's case can occur.
  - **The root-of-a-rational branch** uses our own exact argument, reviewed: β is a root of a rational exactly when βⁿ/N(β) is a root of unity, checked up to order 2n², since φ(m) ≥ √(m/2).
  - **The certifier's tiers** are certified as planned, with two extensions, both reviewed:
    - π joins Baker's group (π = −i·log(−1); iπ is Q-independent of the real logarithms);
    - Baker's Thm 2.2 decides a linear form in any logarithms of algebraic numbers with a nonzero constant term.
  - **Norms of algebraic constants** (height one) are resultants with the minimal polynomial. The minimal polynomial's leading coefficient and discriminant are certified as conditions.
- **Limits, stated:**
  - **log β for non-rational algebraic β** only when β > 0 in both real embeddings of a real quadratic field (exact signs). Otherwise refused until G7's certified numerics.
  - **Zheng's test** only when the algebraic logarithm arguments are roots of one polynomial.
  - **Relations among logarithms of non-rational algebraic numbers wait for G7.** log(2 + √2) + log(2 − √2) − log 2, a true zero, stays "assumed".
  - **A conditions record must be certified again** after a change of basis (G6's builder does this).
  - **Norms over towers of algebraic constants** wait for G2/G3.
  - **The replay gap** for factoring certificates spanning two or more constants belongs to G2.

## 11. G2's plan (2026-12-24): G2a items 1–3, G2b item 4, G2c items 5–7

Sources: `.task_tmp/integration-9a/g2/rust-study.md`, `g2/literature-notes.md` and `g2/belabas-notes.md`.
- Read in full: van Hoeij–Monagan 2002 and 2004; Javadi–Monagan 2007 and 2009; Ansari–Monagan 2023; Abbott 2020; Belabas 2004 (pp. 641–668).
- Read in part: Javadi's theses; Belabas–van Hoeij–Klüners–Steel 2009.

1. **The three faults** (owner, 2026-12-24), each prototyped in scratch.
   - **Line factoring:** skips a line whose restriction is free of the line's variable, and the checker refuses one.
   - **A rank witness** in the line and multivariate evidence, so they replay with producers refused.
     - New encodings ("line", 6) and ("multivariate", 5); old forms are still decoded.
     - No frozen record holds these kinds: traced by probes over 21 test binaries.
   - **The decoder** reads lifts at the compressed arity, and `verify_factored` checks it.
2. **Square-free step.** The flat factorization's square-free step, a non-modular remainder sequence that fails on norms of degree 16 or more, is proved by one image: a specialization that keeps the degree, with a square-free image. Where Trager has already proved the norm square-free, it is skipped.
3. **The sparse modular GCD over Q(c)(α)** (decision 20):
   - images modulo word primes at points of the constants, with the shape learned from one dense image (Zippel);
   - Javadi's corrected scaling of the images;
   - no trial divisions mod p;
   - a zero-divisor branch that splits a level in place (D5).
4. **Relative van Hoeij over number fields** (decision 18):
   - an unramified prime ideal of degree one where the polynomial stays square-free;
   - Hensel lifting to 𝔭^a;
   - one LLL reduction of 𝔭^a;
   - the knapsack of Newton sums truncated by Belabas's bounds (with the Belabas–van Hoeij–Klüners–Steel coefficients);
   - candidates by rounding, confirmed by exact division.

   All of it is built on Integration's own Hensel lifting and LLL.
5. **efactor over Q(c)(α)** (decision 19):
   - a good integer point for the constants (leading coefficient and square-freeness kept; the tower stays a field);
   - the univariate image factored by item 4;
   - multivariate Hensel lifting back in the constants, then recombination;
   - Trager as fallback and last-resort certificate.
6. **Irreducibility certificates, cheapest first:**
   - degree patterns at several good reductions (Abbott 2020, extended to places of K);
   - one good point with an irreducible image of the same degree;
   - Trager's norm.

   A bad prime or point only costs time.
7. **Wiring.**
   - `SymbolicConstants`' base factoring and `AlgebraicField<'_, SymbolicConstants>`'s factoring and GCD use the new routes.
   - Existing callers over Q and number fields are unchanged in G2, so the frozen vectors stand. Moving them to the new routes is a later decision (the speed revisit).
- **Exit evidence:**
  - the faults' regression tests (y² + c₁ − c₂; certificates over two or more constants replayed with producers refused and decoded);
  - the measured blow-ups now passing (x^n − c beyond n = 5; norms of degree 16 and more; two constants; GCDs of degree 5 and more), with times;
  - Javadi–Monagan's and Belabas's benchmark families where they can be transcribed (Φ_n(X+Y), Swinnerton-Dyer), against Trager;
  - every certificate replayed with producers refused;
  - the frozen vectors unchanged (factor-g1's 128 certificates);
  - both digit sizes;
  - clippy, fmt, file sizes, licence headers, the memory check;
  - planted faults on the final code.

  Each sub-gate is reported before its commit.
- **Expected costs:** measured per stage while building, with a stop-and-look limit. The study's baselines are x² − c in 1.9 ms, x⁵ − c in 268 ms, a degree-3 GCD over Q(c₁, c₂)(α) in about 1 ms, and norm factorizations in 15–400 ms once the square-free step is fixed.

### G2's plan, amended after the outside review (2026-12-24)

Checked point by point (scratch `g2/review2-check.md`; fixtures checked exactly in `g2/fixtures_review2.py`).
- **G2a**
  - Decision 22's typed obligations come first.
  - **Zero divisors mod p** (p splitting a minimal polynomial) are routine: the modulus is split mod p and recombined by CRT. A level over K is never split on that evidence; a D5 split in place is only for a level not certified irreducible.
  - **The GCD certificate's preconditions:**
    - p prime;
    - denominators and the tower's leading coefficients nonzero mod p;
    - the tower relations satisfied by the chosen roots, which need not stay irreducible mod p;
    - the leading coefficients in the witnessed variable preserved;
    - gcd 1.

    The witnesses also evaluate the other variables, so content can't hide (F10).
  - **Square-free factorization over K[x₁, …]** by Yun's algorithm with the modular GCD, each part certified by one coprimality witness. Content is extracted before factoring, with a primitivity certificate.
- **G2b**
  - A primitive-element bridge for towers of several algebraic constants (F12).
  - LLL in exact integer arithmetic.
- **G2c**
  - **Denominators in the constants** for orders that are not integrally closed (F6: x² − (c + 1) over α² = c³ + c² has factors with 1/c), by a defect bound or by rational function reconstruction.
  - **Algebraic leading coefficients** cleared by the conjugate product (F7). Wang's leading-coefficient precomputation for few constants; sparse Hensel lifting (Monagan–Tuncer; Chen–Monagan, ISSAC 2023) to be read in full at G2c for more.
  - **The specialized tower must stay a field** (F12 collapses at c = 2).
  - **Irreducibility at a good point** requires separability (∂m_j/∂α_j ∉ 𝔓), which makes the local ring regular. V₄ cases (x⁴ − 10x² + 1, F8) fall back to Trager's norm with Abbott's certificate.
- **Exit evidence gains** the review's fixtures F1 (adjusted), F3–F12. F2 (residues on an elliptic curve) is for G11.
- **Already handled in G1, now made explicit as tests:**
  - the unit case of Zheng's lattice (log(2 + √3) + log(2 − √3) refused);
  - Zheng's roots kept apart from the coprime base;
  - logarithms of positive reals only;
  - signs used only when equal in every embedding.
- **For G6:** a symbol log β for algebraic β needs a fixed embedding from its source expression.

### G2a as built (2026-12-24)

About 2,600 production code lines and 2,100 test lines, in crates/rezanova-integration/src/.
- **Decision 22's typed obligations** (`constant_obligations`, 472; `constant_conditions` grew to 354):
  - twelve condition kinds, each allowing its obligation types;
  - certifiers for not rational and not an integer (a non-rational number of K; a ratio of a proved Q-independent pair), Q-linear independence (rank on a Baker basis, or inside a proved algebraically independent set), and algebraic independence (one transcendental symbol, a Lindemann–Weierstrass group, π with one e^{π√g});
  - "not elementary" only when every obligation is proved.
  - F1 (adjusted), F3 and F4 stay assumed, as they must.
- **The three faults,** fixed in `line`, `lecerf`, `mv_factor` and `proof/decode` and `proof/encode`:
  - a line free of t is a bad try, and the checker refuses it;
  - rank witnesses in line and multivariate evidence, as new encodings ("line", 6) and ("multivariate", 5); the old forms still decode, and their replay needs a producer;
  - lifts read at the compressed arity, with the arity checked.

  Factoring certificates over two and three constants replay with producers refused and decode.
- **The square-free step** (`sparse`) is proved by one image (`SquareFreeImage`: a point, a prime, the degree kept, gcd 1 over F_p). The exact path is the fallback after three tries. Trager's norms skip the step (`base_factor_square_free`). Q and Q(x) are unchanged.
- **The sparse modular GCD over K = Q(c)(α)** (`sc_image` 459, `sc_gcd` 925, `sc_coprime` 377):
  - primes; the last constant dense with MQRR (no trial division mod p); the others sparse with Javadi's single scaling and transposed Vandermonde systems;
  - zero divisors mod p split and recombined by CRT;
  - the smallest of the GCD and the cofactors rebuilt (Huang–Monagan);
  - the Bézout GCD as the fallback.

  **The certificate** ("coprime", cofactors, witness) checks a monic g, exact products, and one witness with the five preconditions, both leading coefficients surviving. **Yun's decomposition** is certified by the exact product plus one coprimality witness for the product of the parts. Wired into `SymbolicConstants`' Trager base; number fields and Q are unchanged.
- **Measured** (optimized):
  - GCDs of degree 5–8 over Q(c)(α) and Q(c₁, c₂)(α): 0.5–2.2 ms, checked in 0.3–1.5 ms. The Bézout GCD ran out of budget at degree 5.
  - x² − c₁c₂ over Q(c₁, c₂)(√c₁)(√c₂): 2,865 → 43 ms to factor; 9,315 → 25 ms to replay.
  - Formerly failing factorizations: x⁴ − c² over Q(c)(√c)(i) in 1.1 s; x⁶ − c in 0.7 s.
- **Checks, on the final code:**
  - frozen data: 22 binaries and 45 tests pass, including `vectors_factor_g1`'s 128 certificates, `records_alg`, the tower vectors and PORT4's g4 files;
  - G2a's, G1's and the edited modules' tests on 64- and 32-bit digits;
  - clippy, fmt, file sizes, licence headers;
  - seven planted faults: five caught at first, two (the cofactor products; the square-free product) after two exact tamper tests were added. One (repeated rank-witness rows) is redundant: the witness's inverse cannot exist for a singular submatrix.
- **Left, recorded:**
  - GCDs of several variables over K, and fixture F10, go to G3;
  - Yun's decomposition wired into the factoring path goes to G2c;
  - 62-bit primes go to the speed revisit;
  - F9's zero divisor at (p = 5, c₀ = 0) does not arise in Euclid, so a planted case covers the CRT split.

## 12. G2b's plan (2026-12-24)

Sources: `.task_tmp/integration-9a/g2b/rust-study.md` and `g2b/literature-notes.md`.
- Read in full: Belabas 2004; Belabas–van Hoeij–Klüners–Steel 2009 (pp. 15–39); van Hoeij 2002; van Hoeij–Novocin 2010; Hart–van Hoeij–Novocin 2011 and their complexity preprint; Thiemann et al. 2020; Chen–Stehlé–Villard 2018; Baanen et al. 2025.
- Read in part: Novocin's thesis.

- **What exists:**
  - an exact integral LLL with transformation-matrix certificates (`lattice`, Cohen's integral LLL, no floats);
  - the knapsack factoring over Q, whose steps replay (`knapsack`);
  - multi-factor Hensel lifting over Z (`factor`);
  - Trager's norm factoring over number fields, certified (`alg_factor`);
  - Abbott's degree patterns over Q (`irreducible`);
  - exact primitive elements with round trips (`nf_present`).
- **To build** (about 1,700–2,000 lines), univariate factoring over K₀ = Q(γ):
  1. **Input normalization** to Z[γ], with Euler's multiplier h′(γ) for integrality, and the primitive-element bridge for towers.
  2. **Primes of degree one** where the polynomial stays square-free, with Hensel lifting there (residues in F_p and Z_p) and early termination.
  3. **Cheap routes first:** degree patterns over the field. Recombination by exhaustion (Zassenhaus) when there are few local factors.
  4. **The relative knapsack:**
     - columns of coefficients of the logarithmic derivative, one d-block per coefficient from the two ends;
     - bounds over the field without embeddings or numerics (rational root bounds; Belabas–van Hoeij–Klüners–Steel);
     - the lattice of 𝔭^a with its rounding;
     - gradual feeding, top bits first, testing before each LLL call;
     - cuts on exact Gram–Schmidt norms.

     One surviving vector proves irreducibility.
  5. **The certificate** (decision 23): degree patterns when they exist; otherwise the chain of lattice stages (bases, transformation matrices, exact norms). Factors are confirmed by exact division, and the checker calls no producer.
  6. **Dispatch:** Trager's norm where it is faster (small degree against the field's degree).
- **Baselines today (Trager):**
  - Belabas's Φ_n(X + Y), n ≤ 100, finishes only over Q(√2) (35 s); over Q(∛3), Q(ζ₅), Q(5^{1/5}), Q(ζ₇) and Q(ζ₁₁) it stops at n = 91, 66, 44, 40 and 22;
  - x^n − 2 over Q(2^{1/n}): 33 s at n = 12, not finished at n = 16;
  - S₅ over a field of degree 8: 57 s as a tower, not finished as a simple field.

  The norm takes 53–99 % of Trager's time.
- **Exit evidence:**
  - Belabas's families and the baselines above, timed against Trager, with a stop-and-look limit per case;
  - X⁴ + 1 over Q(√3) proved irreducible by the lattice certificate;
  - the study's fixtures (small Swinnerton-Dyer splits, an index-denominator case, a non-monic case);
  - every certificate replayed with producers refused, and tamper tests;
  - both digit sizes;
  - the frozen data unchanged;
  - clippy, fmt, file sizes, licence headers, the memory check;
  - planted faults on the final code.

  Reported before its commit.
- **Not changed in G2b:** existing callers over Q and number fields (the speed revisit decides any switch).
- **For G2c:** present the tower over Q(c) once, generically. Specializing it at a good point then gives a simple field with no bridge per image, and certifies that the tower stays a field (F12).

### G2b's plan, amended after the outside review (2026-12-24)

Each point was checked against the papers, the crate's code and exact computation; the details are in `.task_tmp/integration-9a/g2b/review3-check.md`. Papers added for it: four brought by the owner, and Storjohann's TR 249 from the web archive (read in full: TR 249, Schnorr 2006, Chen–Storjohann 2005; de Weger 1987 §3).

**Adopted:**
- **Certificate B's place checks:**
  - g ∈ Z[γ][X] after scaling;
  - p prime; h(r) ≡ 0 and h′(r) ≢ 0 mod p; r_a ≡ r mod p; h(r_a) ≡ 0 mod p^a;
  - lc(g)(r) ≢ 0 mod p; ḡ square-free.

  Without integrality, ½(X² − 1) at p = 5 would be called irreducible.
- **The knapsack block in M⁻¹ coordinates, with power-of-two moduli:**
  - N = p^a·M⁻¹ is an integer matrix, checked by N·M = p^a·I.
  - Each local factor's original column is rounded as ⌊D_b·N·s/p^a⌉, with modulus block D_b = diag(2^{b_ℓ}), and then multiplied exactly by the kept basis, never rounded after combination.
  - A true factor's entries are then bounded at any precision, early termination included. Over Q this is the known top-bits column.
- **The cut and the end condition:**
  - every stage bound covers all divisors, g itself included (‖v‖² ≤ r);
  - at dimension one the remaining vector must be ±(1, …, 1);
  - the end condition is nonzero 0-1 rows with every column sum 1 (a partition), plus exact divisions, degrees and residues.
- **Between stages:** keep the earlier columns, as the Q knapsack does, so rows stay independent. If left parts are ever projected, carry the next basis and an integer W with π(R) = W·B.
- **Reconstruction:** candidates are rebuilt as h′(γ)·lc(f)·Π f_j and then divided, in the knapsack as in Zassenhaus.
- **Bounds:**
  - The coefficients of h′(γ)α are Tr(α·b_k(γ)) (Euler's dual basis), so no lower bound on |h′(σγ)| is needed; checked exactly on three fields.
  - Fujiwara's root bound replaces Cauchy's, with optional exact Graeffe squarings.
  - The generator is first divided by the largest c with c^k | h_{d−k}.
- **Degree patterns:** square-freeness mod 𝔭 is not required (it stays, harmless), and h′(r) ≢ 0 is.
- **Fixtures, all checked exactly:**
  - Y² − 20 with X² − X − 1, where the place (2, 0) has h′(0) ≡ 0;
  - Dedekind's cubic Y³ − Y² − 2Y − 8 with X³ − 3X² − 10X − 8;
  - 2X² + 2X + 3 over Q(√−5);
  - X³ + X + γ + 1 over Y³ − 3Y − 4, irreducible at a place above 2 | disc;
  - Φ₂₄(X − ∛2), where degree patterns never prove irreducibility;
  - (X² − √2X − 1)((X − √2)⁶ − 3);
  - X³² + 1 over Q(ζ₃₂) at p = 97 and 193.

  They join the exit evidence.
- **G2a's GCD checker** already handles the four points the review raised: level denominators, untrimmed leading coefficients, g = 0, zero inputs.

**Corrected or dropped:**
- **Termination over number fields stays unproved.** The claim that BvHKS 2009 proves it is wrong: BvHKS p. 15 completes the work only for F_q(t) and Q. The watchdog and Trager fallback stay.
- **Exhaustive Zassenhaus at a precision past the reconstruction bound stays a proof**, with that bound checked.
- **Higher-degree places for degree patterns:** not in G2b. By Chebotarev, degree-one places already show every Frobenius class.
- **Also not in G2b:** segment LLL, Rouché boxes, and the review's unmeasured figures. Dispatch thresholds are measured in G2b.

### G2b as built (2026-12-25)

About 1,560 production code lines and 620 test lines, in crates/rezanova-integration/src/: `rel_ring` 203, `rel_bounds` 97, `rel_place` 244, `rel_hensel` 146, `rel_lift` 219, `rel_knapsack` 378, `rel_factor` 269. The Q knapsack's helpers became crate-visible, with their behaviour unchanged.
- **The route** (`rel_factor`):
  - linear inputs;
  - degree patterns at the degree-one places of distinct small primes, sampling stops once they prove irreducibility;
  - the knapsack at the place with the fewest local factors;
  - Trager's norms when 3n < d, and as the fallback after six precision doublings.
- **Towers** go through their primitive presentation. The checker rebuilds K′ (re-checking its evidence) and demands its source levels be K's. It checks E(f′) = f and E(g′ᵢ) = gᵢ.
- **The presentation** (`rel_ring`): θ = λγ with the content scaling (Y² − 5·10⁶ becomes Y² − 5).
- **Bounds** (`rel_bounds`): Fujiwara's root bound, Euler's dual basis (no lower bound on |H′(σθ)|), and per-embedding logarithmic-derivative and Mignotte bounds.
- **Places and patterns** (`rel_place`):
  - H′(r) ≢ 0 is required;
  - degrees come by distinct-degree factorization, which the checker recomputes, so the certificate is the list of places.
- **Lifting** (`rel_hensel`, `rel_lift`):
  - Newton for r_a;
  - quadratic multifactor Hensel lifting by a factor tree (von zur Gathen–Gerhard, Algorithm 15.10);
  - the reconstruction lattice M with N = p^a·M⁻¹, checked by kernel basis = U·M and M·N = p^a·I.
- **The knapsack** (`rel_knapsack`):
  - Columns (k, l) carry the congruences Σ v_j·t_{k,l,j} ≡ T mod p^a in M⁻¹ coordinates. They use the Q knapsack's p-adic windows, each local factor's value rounded before combination.
  - Windows carry r + 2⌈log₂(r + 2)⌉ + 4 bits. The Q width of about r bits carried too little over the rounding noise at few local factors: Φ₂₄(X − ∛2) had not been cut after 270 columns.
  - Candidates are rebuilt with H′(r_a)·lc and dropped when a coordinate exceeds its bound, before any division.
  - The stage certificate is (R, U) with F = U·R, an exact Gram–Schmidt cut, and final rows constant on a partition. Each factor's class is checked at the place through H′(θ)·lc(F)·g.
- **Decision 24's shortcut, measured: not used.** TR 249's deferred size-reduction with U kept exactly took S₇ (64 local factors) from 1.2 s to over 300 s, and gained nothing on S₆ (67 ms against 61 ms). Without TR 249's modular arithmetic the unreduced entries grow, as TR 249 warns (p. 11). The producer keeps the exact integral LLL (decision 24, amended).
- **Measured** (optimized; factoring plus every certificate checked):
  - Belabas's Φ_n(X − γ), all n ≤ 100, with every factor count matching Φ_n's Galois theory:
    - Q(√2) 1.4 s (Trager 35 s);
    - Q(∛3) 0.9 s, Q(ζ₅) 3.2 s, Q(5^{1/5}) 1.4 s, Q(ζ₇) 5.1 s, Q(ζ₁₁) 12.3 s, where Trager stopped at n = 91, 66, 44, 40 and 22.
  - xⁿ − 2 over Q(2^{1/n}): n = 12 in 0.10 s (Trager 33 s); n = 16 in 0.42 s (Trager unfinished).
  - S₅ over the tower Q(√2)(√3)(√5): 0.15 s (Trager 57 s).
  - S₆ and S₇ over Q(√2), with 32 and 64 local factors: 0.07 s and 1.2 s.
- **Tests:**
  - the review's seven fixtures and the study's: X⁴ + 1 over Q(√3) and Φ₂₄(X − ∛2) by the lattice; index and non-monic cases; Dedekind's cubic; a place above 2 | disc; X³² + 1 over Q(ζ₃₂); (X² − √2X − 1)((X − √2)⁶ − 3);
  - agreement with Trager;
  - the full vector's congruence in every column;
  - tampered patterns, windows, lifts, stage matrices, cuts, reconstruction lattices, classes and bridges refused.
- **Checks:**
  - 62 tests (G2b's 14, the knapsack's, the lattice's, factoring's) on 64- and 32-bit digits;
  - factor-g1's frozen certificates replayed;
  - clippy, fmt, file sizes, licence headers, the memory check;
  - ten planted faults, one per check of the certificates, all caught. Five were caught at first. One was planted wrongly and was replanted. Four (the window bound, the stage matrix U, the reconstruction lattice's containment, the Gram–Schmidt cut) were caught after their tamper tests moved to inputs whose certificates have steps.
- **Left, recorded:**
  - Zassenhaus is not built: the knapsack is fast at few local factors.
  - The proof wire format comes with G2c, when these certificates enter proofs.
  - L² and interval checks wait for the numerics crate's N2.
  - The dispatch threshold stays Belabas's 3n < d.

## 13. G2c's plan (2026-12-25)

Sources: `.task_tmp/integration-9a/g2c/rust-study.md` (with a scratch prototype, no certificate) and `g2c/literature-notes.md`.
- **Read in full:**
  - Monagan–Tuncer, CASC 2016, CASC 2018 and JSC 2020;
  - Chen–Monagan, CASC 2020 and ISSAC 2023;
  - Monagan–Paluck, ISSAC 2022;
  - Lecerf 2006 (revised version);
  - Javadi–Monagan 2009 (earlier, G2).
- **Read in part:** Lecerf 2010 and 2007.
- **Not fetched** (bot checks or paywalls, not circumvented): Wang 1978; T. Chen's 2024 thesis; Abbott's 1989 thesis; Weinberger–Rothschild 1976.

**Today** (optimized; Trager's norms over Q(c), the norm factored by the multivariate route over Q):
- xⁿ − c over Q(c)(c^{1/n}): 22.8 ms at n = 4, 0.67 s at n = 6, 20.7 s at n = 9; not finished in 60 s at n = 11 and 12. Factoring the degree-n² norm takes 19.9 s of the 21.8 s at n = 9.
- xⁿ − (c + 1): 40.8 s at n = 10, its replay past 60 s.
- x² − c₁c₂c₃: 15.8 s.
- Over Q(c) itself, with no algebraic level: 0.5–1 ms on every case measured.

**The prototype** (efactor, one constant, accepted only when the exact product over K matches):
- xⁿ − c: 7.6 ms at n = 4, 83 ms at n = 9, 193 ms at n = 11, 1.77 s at n = 16;
- the irreducible family settled at one good point in 1–84 ms;
- F6, F7, F12: 2–13 ms.

**What it found:**
- The defect multiplier is required: without it F6 never reconstructs.
- Unlucky points are common: c₀ = 2 for x⁸ − c, because √2 lies in Q(2^{1/8}).
- F12's collapsing point is refused for 0.1 ms.

**The method** (Javadi–Monagan 2009, Algorithm 3, with the outside reviews' points):
1. **Normal form.** f square-free by Yun's decomposition over K (built in G2a, wired here), content removed; the tower's integral presentation and its conversion denominators.
2. **Good points.** Several integer points, varied rather than along one line, because Hilbert's thin sets are infinite (x² − (c₁² + c₂²) at Pythagorean points). A point is good when:
   - the leading coefficients and conversion denominators survive;
   - the specialized tower is a field (χ(c₀, T) irreducible over Q, which also gives separability);
   - f(c₀) is square-free.

   G2b factors each image; the point with the fewest factors is kept.
3. **Lifting back** in the constants, one at a time (k ≤ 3; sparse Hensel lifting pays only with many variables), by the crate's Hensel lifting over L[[c − c₀]] (`series.rs`), with the tower's roots lifted by Newton.
4. **Denominators.** A proved bound, checked by me: with D the square part of disc(χ) (computed by square-free decomposition, no factoring) and ℓ the leading coefficient, D·ℓ·gᵢ is integral for every monic factor gᵢ. That is the integral-closure index bound at each height-one prime of Q[c], with Gauss's content lemma in each discrete valuation ring of the integral closure; it is sharp (α² = c¹³ gives D = c⁶). Rational function reconstruction with one common denominator is the producer; D·ℓ caps the precision.
5. **Precision and recombination.** Abbott's degree heuristic, doubled on failure up to the cap; recombination by subsets with exact division; a watchdog with Trager's norms as the fallback. Lecerf's linear recombination needs a precision bound no paper proves for this ring, so it is not used.
6. **Certificates** (decision 19), cheapest first:
   - the exact product;
   - irreducibility from one good point, by:
     - (a) the factor count: f(c₀) has exactly as many factors over L as were lifted;
     - (b) degree patterns across good points and degree-one places of K, with the Jacobian condition at a place;
     - (c) one good point per factor with an irreducible image;
     - (d) Trager's norm.

   The good-point theorem, checked by me: if χ(c₀, T) is irreducible over Q and ℓ(c₀) and the conversion denominators are nonzero, the specialization extends to A[1/(D·ℓ)]. Every factorization over K then maps to one over L with the same degrees.
7. **Wire format** for G2b's and G2c's certificates. The Trager factorization's frozen wire inside PORT4 G15's proofs stays exactly as it is (six items when the new field is absent).
8. **Wiring** (decision 25). A per-square-free-part hook in `alg_factor`'s route for fields with algebraic levels over the symbolic constants, and a new route variant; Q(c) itself keeps its route. Fields over Q and Q(x), and the frozen data, are unchanged.

About 1,300–1,450 production lines.

**Next** (owner, 2026-12-25): the owner brings the five sources not fetched; they are read in full; then the outside review's handoff for G2c's plan is written (refined by those papers), and the plan is decided before building.

**Open, to measure in G2c:** presenting the tower over Q(c) once (1.7 ms for one constant, 2.9 s for three) against specializing level by level and presenting at the point over Q.

**Exit evidence:**
- xⁿ − c to n = 16 and the irreducible family xⁿ − (c + 1);
- two and three constants;
- F6–F12 and the study's X1–X9 (denominators c and c⁶, a denominator from ℓ, an unlucky point, Pythagorean bad points, collapsing towers, recombination);
- a V₄ case (x⁴ − 2(2c + 1)x² + 1, to be checked);
- every certificate replayed with producers refused, and tamper tests;
- the frozen data unchanged, both digit sizes, the static checks, and planted faults on the final code.

Reported before its commit.

### G2c's plan, amended after the outside review (2026-12-25)

Each point was checked: the review's counterexample and nine fixtures factor exactly as stated (sympy, `python3 -I`); its proofs were checked against P1–P3. The owner brought five of the six missing sources (Wang 1978; Weinberger–Rothschild 1976; Encarnación 1997; T. Chen's 2024 thesis; Lecerf 2006 as published), all read in full. They confirm P1 (Weinberger–Rothschild's Lemma 7.1, whose route is coarser) and contradict nothing. Abbott's 1989 thesis is not available online. Its degree bound is described in print as poor, and its proof as incomplete; a repaired P3 replaces it.

**Adopted:**
- **P3 repaired.**
  - The coefficient of x^{q−r} of a monic factor has degree ≤ r·B₁′ ≤ q·max(B₁′, 0). The bound with q·B₁′ fails when B₁′ < 0: on α² = c, the factor c⁶x² − c⁴x − c²(c + 1) has degree 6 where it said 3.
  - ‖βᵢ‖ is bounded through N(ℓ) ∈ Q[c], never as ‖aᵢ‖ − ‖ℓ‖.
  - The θ^j coordinate's Cramer term is (n(n − 1)/2 − j)·A, with A ≥ 0 automatically.
  - Bounds per constant and by total degree are both sound for k ≥ 2.

  With P1, this proves the lifting cap.
- **The producer multiplies the lifted monic factors by D·ℓ and truncates** at the P3 cap: precision d_max + 1 instead of 2·d_max + 1 for reconstruction. Rational function reconstruction stays only as an early heuristic; its common denominator divides D·N(ℓ), not D·ℓ.
- **Points:**
  - The possible factor degrees are first intersected over a few places of K (under a millisecond). If only {m} remains, f is irreducible with no lifting.
  - A point whose image factor has a degree outside the set is unlucky and is discarded before lifting.
  - Several points, never along one line.
- **Places of K for degree patterns:**
  - p divides no integer denominator of χ or f;
  - the local Jacobian condition gcd(M_j, ∂χ̄/∂T) = 1;
  - gcd(M_j, ℓ̄) = 1;
  - χ already certified irreducible;
  - for a non-square-free N_j = res_T(M_j, f̄) = Π P_t^{m_t}, the degrees over F_{p^{d_j}} are k_t/gcd(d_j, k_t), with m_t·gcd(d_j, k_t)/d_j copies each.
- **P2's guards:** f(c₀) square-free (or image factors counted with their multiplicity), every lifted factor of positive degree. With f taken into θ-coordinates in A[x] first, P2 needs only χ(c₀, T) irreducible and ℓ(c₀) ≠ 0. That also proves χ irreducible over Q(c), by Gauss's lemma.
- **One primitive element over Q(c),** presented once per tower and kept. P1 needs the joint discriminant: on α₁² = c₁c₂, α₂² = c₂c₃, the factor of x² − c₁c₃ has the denominator c₂, which only disc χ = 4096·c₁²c₂⁶c₃²(c₁ − c₃)² shows. Specializing level by level serves only as a quick filter for points.
- **Fixtures added**, all checked:
  - P3's counterexample;
  - a defect together with an algebraic ℓ;
  - the V₄ case x⁴ − 2(2c + 1)x² + 1 over Q(c)(√(c + 2)), irreducible, unlucky at c₀ = 1, 3, 4 and certified at 5; over Q(c)(√c) it splits;
  - x⁴ − 2(c + 3)x² + (c − 1)² over Q(c)(√c), irreducible, unlucky at 2, 3, 7, certified at 5;
  - a collapsing two-level tower;
  - the Pythagorean thin set;
  - a two-constant defect c₁ + c₂;
  - the three-constant cross-level denominator;
  - the Jacobian trap at p = 2 for α² = 4c + 1;
  - the non-square-free norm.

**Decided (decision 26):** recombination by linear algebra on D·f·g′/g, whose θ-coordinates are polynomials in c of degree ≤ d_max by P1 and P3. It is polynomial instead of exponential, a producer behind the same certificate, with subsets kept for r ≤ 8.

**Not adopted:** normal integral bases (overkill for G2c; for G11 if it builds them); Voloch 2024 and Weimann's work (leads only).

### G2c as built (2026-12-25)

About 3,050 production code lines and 1,000 test lines, in crates/rezanova-integration/src/:
- `ef_point` 171, `ef_series` 235, `ef_recombine` 520, `ef_lift` 861, `ef_patterns` 166, `ef_factor` 381, `ef_route` 140;
- `alg_separable` 197 and `proof/ef_wire` 378.

The plan estimated 1,300–1,450. The difference is what was decided during the build: Systems A and B (decision 28), the separability witness (29), certificate (b) (30), the entry (31), and the wire for G2b's and G2c's certificates.

Small changes elsewhere:
- `algebraic` takes the witness;
- `AlgebraicBase::residue` moves down from `nf_present`;
- `PrimeField::proven`;
- some helpers become crate-visible.
- **The entry** (`ef_route`, decision 31): `factor_over_constants` for towers over Q(c).
  - It runs Yun's square-free decomposition with G2a's certificate, then efactor on each part, with Trager's norms for any part efactor cannot settle.
  - The checker replays Yun's certificate and each part's.
  - alg_factor, its frozen wire and the levels' Trager evidence are untouched.
- **The presentation and good points** (`ef_point`):
  - K presented once over Q(c), as one primitive element and its χ;
  - up to three good points of 24 tries, the one with the fewest image factors kept;
  - G2b factors each image over L.
- **Lifting** (`ef_series`, `ef_lift`, decision 27): one constant at a time.
  - **Stage 0:** Hensel lifting over L[[c₀ − a₀]], with M = χ′(θ)·e·ℓ (Euler's multiplier).
  - **Stage s ≥ 1:**
    - the previous stage's coordinate table is evaluated at points b of the earlier constants and divided by M(b) over L_b; a point is used only if L_b is a field and f′'s image there is square-free;
    - the lift is in c_s;
    - each coordinate is interpolated recursively, each row with its own good values, and checked at a fresh point;
    - the groups are the join of the points' partitions.
  - **The last stage** maps each M·g into K and divides by M in K's own levels.
  - **The exact product** ℓ·Π g = f over K decides.
- **The precision cap:**
  - deg_{c_s} coord_t(M·g) ≤ max_u(deg χ_{u+1} + u·A) + max_k ‖e·a_k‖, by the Gauss norm's multiplicativity at the places over c_s = ∞ and Euler's dual basis (the third outside review's bound, checked; it replaces PO-8);
  - single seeds may be accepted at any σ, groups of several seeds only at the cap;
  - never exceeded on any test, at most 2 above the true degree;
  - on xⁿ − c the cap is 1, so σ = 4.
- **Recombination** (`ef_recombine`, decision 28):
  - subsets up to 8 seeds;
  - above that, System A (BvHKS §4.3) at each σ, and the exact System B (Lecerf 2010, transferred) once at σ_B;
  - Ψᵢ = M·(Π_{j≠i} fⱼ)·fᵢ′ in θ(z)-coordinates, with windows from the upper concave envelope;
  - System B works in A_E = Q[c_s][θ]/χ through δ = χ′·∂ and a pseudo-remainder by f″.
- **Irreducibility:**
  - **count:** one point whose image has as many G2b-certified factors as were found;
  - **patterns** (`ef_patterns`, decision 30): degree-one places of K′ (the Jacobian condition, ℓ ≠ 0, a square-free image) and good points, per factor; one point with an irreducible image is the special case.
- **Separability of every level** (`alg_separable`, decision 29): one place where the relation's and its derivative's images are coprime, replacing the symbolic Bézout identity. `AlgebraicBase::residue` moved down from `PresentBase`, on L1's prime field, by the layer rule.
- **The wire** (`proof/ef_wire`):
  - G2b's five routes, the lattice in full;
  - presented levels, whose source is the reader's own tower, re-checked on reading;
  - efactor's certificate with its points and places;
  - the entry's certificate.
- **Measured** (optimized; factoring plus replay with producers refused):
  - **x² − c₁c₂c₃: 1.2 s** (Trager 15.8 s). On the way:
    - 44 s, all constants lifted at once;
    - over 600 s, exact symbolic stages;
    - 17.7 s, a tensor grid;
    - 5.9 s, coordinate tables;
    - 3.2 s, the separability witness, the replay from 2.0 s to 0.05 s;
    - 1.2 s, M divided in K.
  - **xⁿ − c over Q(c)(c^{1/n}), n = 4–16:** 5 ms to 1.29 s, every factor count matching Trager's (Trager 20.7 s at n = 9, unfinished at 11).
  - **xⁿ − (c + 1):** 0–254 ms, irreducible; two of the thirteen by places alone.
  - **Two constants:** 57 ms. **Twelve local factors by linear algebra:** 0.36 s.
  - **Certificate (b):** no gain on the families; 88 ms → 9 ms on one fixture.
- **Tests:** 20 G2c tests plus G2b's wire test.
  - Fixtures from both reviews and the study:
    - the denominators c and c⁶;
    - P3's counterexample;
    - F6, F7, F12;
    - the V₄ case;
    - the Pythagorean thin set;
    - the unlucky quartic;
    - the two-level collapse;
    - the bivariate defect c₁ + c₂;
    - the three-constant cross-level denominator;
    - the Jacobian trap at p = 2;
    - the join of partitions;
    - images that meet at a grid point;
    - the cap's non-monic case.
  - Systems A and B on x⁶ − c, and twelve local factors.
  - The entry on both paths.
  - Wire round trips for every route.
  - Tampered counts, points, inputs, places, pattern claims, separability witnesses, Yun witnesses and presented levels refused.
- **Checks:**
  - the whole crate (657 tests, every frozen vector) on 64- and 32-bit digits;
  - clippy (64-bit, 32-bit digits, WebAssembly), fmt, file sizes, licence headers, the memory check;
  - ten planted faults, one per check of the new certificates, all caught:
    - seven at first;
    - one was replanted after formatting moved its line;
    - two (the presented input E(f′) = f, and the point field's relation) were caught once a consistent-forgery test was added: another polynomial's valid point certificate, and a point field Q(ζ₈) on which the image has the claimed number of factors.
  - The fault runs also showed the tests' switches leaking between parallel tests; they are now per thread.
- **Found and fixed during the build:**
  - a mixed numbering of the constants (`symbol(i)` counts from the other end);
  - a grouping fault: a multi-seed group accepted below the proven cap, too coarse but passing the exact product; efactor then refused to conclude, claiming nothing false. Fixed by the α² = c¹³ fixture's rule: groups of several seeds only at the cap.
- **Not built, recorded:**
  - places of degree above one (their non-square-free norm rule) are not needed with degree-one places;
  - System B by evaluation modulo a prime, until the Rust timings call for it;
  - word-prime lifts with CRT, and sparse interpolation in the constants, as speed devices;
  - the shared primes crate's Pratt certificates, at its P2 (big numbers), with the owner's approval for the wire.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: claude / claude-opus-5-5 / opus-5.5 (the research and the plan, 2026-12-15 and 2026-12-16)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
