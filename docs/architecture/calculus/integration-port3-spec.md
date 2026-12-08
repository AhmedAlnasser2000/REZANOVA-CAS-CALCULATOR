# PORT3: the third Rust slice of Integration (the transcendental decision)

Date: 2026-12-04. Owner: Claude (Opus 5.5). Status: **G0, G1, G2, G3 and G4 done; G5a and G5b done, G5c next** (owner decisions of 2026-12-04 and 2026-12-05). One pull request, one commit per gate.

PORT3 is the third port slice in the roadmap's [Changes carried within Phase 1](integration-reconstruction-roadmap.md#changes-carried-within-phase-1). It follows the approved [PORT-DESIGN1](integration-port-design1-spec.md) and builds on [PORT1](integration-port1-spec.md) and [PORT2](integration-port2-spec.md). The crate layout, the parity standard, metering, the boundary and the contract are settled there and are not repeated here.

## 1. Decisions (owner, 2026-12-04)

- **Scope:** the measured scope of G0 (§3), 59 files. The algebraic-number arithmetic that PORT3's path never runs stays deferred to PORT4, where it first runs.
- **Delivery as in PORT2:** each gate in two halves. The first half is committed once verified, without a report. The second half is reported, with its results and gains over TypeScript, before its commit. One pull request at the end.
- **Backend only.** PORT3 has no readability gate. Readable forms for logarithmic and tower answers come with their adoption into the app, as the roadmap plans.
- **The corpus:** the towers and integrands of PORT3's kernel tests and their fixtures, plus structured families and seeded random towers (§4).
- **Done at parity.** PORT3 is complete when Rust matches the TypeScript referee on the corpus, natively and in both WebAssembly builds. The app does not use these classes yet.
- **The slow cases stay out of PORT3.** They are fixed inside PORT4, as the roadmap plans; until then they are ignored, never disabled or removed (owner, 2026-12-04).

## 2. What PORT3 carries

The kernel parts of Phase 1's stage 6 that the transcendental decision runs:
- **factorization over towers:** modular, multivariate and sparse factorization, the recursive polynomial factorizer, and the matrices they use;
- **the one-level logarithmic decision:** the field Q(x)(t) with t = log(a(x)), its Hermite reduction, residues, polynomial part and primitive, with limited integration and the parametric Risch differential equation over Q(x), and the logarithmic relations between constants;
- **towers:** admission of a logarithm or an exponential over a certified tower (the structure-theorem checks), the certified tower, the recursive Risch differential equation (denominator, degree bound, polynomial part, poles, resonance, normalization), recursive limited integration and the logarithmic relations, descent and membership over a tower;
- **the transcendental decision assembly:** Hermite reduction at each level, residues, the polynomial part for a primitive monomial, the Laurent part for a hyperexponential one, the recursion to the parent field, the bridges between levels, conditions and restrictions;
- **the answer lifecycle for tower answers:** independent verification and Rust proof formats for antiderivatives and for the four obstructions (a normal residue, a logarithmic coefficient, an exponential component, a parent decision).

## 3. The gates

Gates are checkpoints inside the one pull request, each verified and recorded in the dossier before the next starts. Each gate is planned before it starts, and the owner's choices are asked at that gate.

### G0: scope by execution (backend)

- **Method:**
  - run PORT3's kernel tests under Node's V8 coverage (Vitest with worker threads);
  - count a file as executed only when one of its own functions ran, not when it was only loaded;
  - port only what the path executes, as in PORT1 and PORT2.
- **Result (2026-12-04, on `1e9cc3c3`):**
  - **The run:** 46 test files, 594 tests, 154 s. `construction-height-transcendental` stays out: construction height is PORT4's, and the file takes about 400 s.
  - **Two files leave the measurement:**
    - `decision-candidate` tests a module that the algebraic decision shares, and runs 76 of PORT4's files;
    - `rational-logarithmic-membership` tests a module that only the algebraic side imports.

    The other 44 run no PORT4 file.
  - **The scope to port: 59 files, 5,328 code lines.** PORT-DESIGN1's import graph gave 47 files and 2,550 lines.

    | From | Files | Code lines |
    | --- | ---: | ---: |
    | PORT1's deferred list | 9 | 909 |
    | PORT2's closure (moved by PORT2 G0) | 34 | 3,376 |
    | PORT3's slice | 16 | 1,043 |

  - **Already in Rust and run again:** 75 files. 24 of them run functions that PORT1's and PORT2's paths never ran, such as logarithm admission, the hyperexponential decision, the multi-level domain and the RDE's resonance branch.
  - **TypeScript's 39 saved-format files run but are not ported;** Rust keeps its own proof format.
  - **Never run, so not ported now:**
    - the 15 algebraic-number files of PORT1's deferred list (`algebraic-field`, the number-field GCDs, resultants and norms), which are only loaded;
    - 4 files of PORT2's closure (`decision-candidate` and three type-only modules).
  - **No TypeScript front end builds towers from written integrals.** The corpus is exported from the fixture towers as data.

  See `.memory/sessions/2026-12/2026-12-04/2026-12-04__port3/g0-scope.md`.

### G1: factorization over towers (backend)

Modular, multivariate and sparse factorization, the recursive polynomial factorizer, the arithmetic matrices and rational reconstruction: PORT1's 9 deferred files that PORT3 runs.

**What G1 measured before planning (2026-12-04).** On PORT3's tests the multivariate factorizer is called 103 times and takes 109 ms in total. 91 of the calls have two variables (at most 9), outer degree at most 3, at most 15 terms, coefficients of at most 4 bits, and at most 2 modular factors. TypeScript passes its factors on in the order its search finds them, and the callers (the RDE's poles, denominators, conditions) do not sort them, so the order reaches the answer.

**Owner decisions (2026-12-04), after reading the literature in full** (17 papers; notes outside git, `.task_tmp/port3-research/literature-notes.md`):
- **Finding the factors:** Lecerf's deterministic lifting and recombination over Q. For two variables, his 2010 algorithm: lift the irreducible factors of the specialized polynomial to precision x^(dx+1), and take the reduced echelon kernel of the logarithmic-derivative linear system as the recombination vectors. For more variables, his 2007 algorithm. This replaces TypeScript's search over every subset of the lifted factors and its re-factoring after each split. The Newton-polygon refinements (Weimann 2009, 2025) are not built now; they are added only if the corpus shows sparse, high-degree denominators. The sparse methods read (Monagan-Tuncer 2020, Huang-Gao 2023, Demin-van der Hoeven 2025) are Monte Carlo and give no irreducibility certificate.
- **TypeScript's order, replayed exactly:** at each split TypeScript keeps the true factor whose subset of its modular factors (at its own shift point and prime) has the smallest number. Rust ports TypeScript's point, prime and modular-factor choice (univariate, cheap) and orders the factors it found by that rule, node by node.
- **Multivariate certificate:** the rank of Lecerf's recombination system equals the number of irreducible factors, so a verifier rebuilds the system from the stored lifted factors and checks its rank and kernel, instead of TypeScript's list of every rejected subset.
- **Univariate certificate, as FLINT does (Hart-van Hoeij-Novocin 2011):** up to 10 modular factors, Zassenhaus with every excluded subset as evidence. Above 10, van Hoeij's knapsack recombination as made polynomial by Belabas-van Hoeij-Klueners-Steel (2009), with an integer-only LLL in Rust. Its certificate is the final 0-1 basis whose products divide the polynomial, plus exact integer Gram-Schmidt norms showing that no true factor was cut (Thiemann et al. 2020).
- **Delivery:** G1a, committed once verified: modular rings, sparse polynomials and sparse square-free decomposition, matrices, rational reconstruction, and TypeScript's point, prime and modular choices. G1b, reported before its commit: Lecerf's recombination, the order replay, the certificates, parity on every PORT3 factorization against TypeScript, and timings.

**G1a (2026-12-04).** Three new modules in `crates/rezanova-integration`:
- **`modular`:** Z/m for any modulus m > 1 with big-integer residues (the ring p-adic lifting works in): inverses of units, division by a polynomial whose leading coefficient is a unit, monic parts, `multiply_mod`; and Wang's rational reconstruction with the exact bound 2B² < m. Frobenius powers and Berlekamp already run over word-size prime fields (`finite`), so TypeScript's big-integer prime field and its `powMod` are not ported; `modularBezout` is `extended_gcd` over `PrimeField`, with the same monic GCD.
- **`sparse`:** division by leading terms with a remainder, partial degrees, the shift of the inner variables and its inverse, specialization at the origin, TypeScript's enumeration of specialization points (shells, lexicographic inside each, on an explicit stack), the square-free decomposition in the outer variable (Musser and Yun with multivariate GCDs; content in the inner variables fails to reconstruct, as in TypeScript), the content in the outer variable (`mv_content`, now public in `multivariate`) and integral normalization.
- **`mv_factor`:** TypeScript's `choose`: the first point where the primitive specialization keeps the degree and is square-free over Q, the first prime that keeps its degree and square-freeness and does not divide the specialization's own leading coefficient, and the modular factors in TypeScript's order (by degree, then by coefficients from the top down).

What moves out of G1, by the same rule as G0 (port what runs, with its first user):
- `arithmetic-matrix`: only its two allocation helpers run on PORT3's path, called by `rational-padic-matrix` (the Dixon inversion that `compact-rational-linear` uses). A Rust matrix is a vector of rows, so nothing is ported here; the Dixon inversion comes with `compact-rational-linear`.
- `recursive-polynomial-factorization` and the two arithmetic-frame files: they convert tower polynomials, so they move to G3 with the tower's run-time stacker. G1 factors over Q[x_0, …, x_n].

**Parity:** `tools/integration-port/vectors-factor-g1.ts` runs the frozen TypeScript kernel and writes 325 vectors (`tests/vectors/factor-g1.tsv`): specialization points for arities 0 to 4; shifts, partial degrees and specializations; divisions; square-free decompositions (with content and error cases); contents and integral normalizations; division, `multiplyMod` and inverses in Z/m for prime-power and composite moduli; reconstructions; and TypeScript's recorded choice at each of 70 factor-tree nodes, 7 of them on hand-made inputs that force later points and primes. Rust reproduces all of them byte for byte, natively and in both WebAssembly builds (vector kind 6).

**G1b (2026-12-05): finding the factors, TypeScript's order, and the certificates.** Six new modules:
- **`series`:** truncated power series in the inner variables, over Q and over word-size prime fields, and multi-factor Hensel lifting one homogeneous degree at a time.
- **`lecerf`:** Lecerf 2010's bivariate recombination (Alg. 1, 3, 4: lifting to z^(d_z+1), the map D_F from D̃(G) and the division of Lemma 3, the reduced echelon kernel basis, recovery and the product check), and Lecerf 2007's (z)^(2d) recombination with the Euler operator (Alg. 1), kept as the last resort for several inner variables. Their verifiers rebuild the system from stored lifts, checked by their product identity (Hensel's uniqueness makes them the analytic factors), and require the kernel to have exactly as many dimensions as factors are claimed.
- **`line`** (owner's choice, 2026-12-05): Lecerf 2007's line reduction (Alg. 2), made deterministic by its certificate, for two or more inner variables.
  - A linear change z_i → z_i + a_i x_0 + b_i reaches (H), so every factor has a constant leading coefficient and there is no leading-coefficient problem.
  - The restriction to a line z = c·t is factored over Q by the bivariate recombination, which groups the image's factors. Factoring over Q, not modulo a prime, keeps inputs such as (x + y + z)^4 + 1 (irreducible over Q, split modulo every prime) from over-splitting.
  - Each factor is recovered from its group's lifts to precision (z)^(deg + 1), not (z)^(2d), computed over word-size primes and combined by the Chinese remainder theorem past 2·|lc|·B, with B = 2^(Σ partial degrees)·‖G‖₁ (multivariate Mahler measure). The exact product is checked.
  - A bad line fails that check and the next direction is tried; after 8 lines the (z)^(2d) recombination runs.
  - Certificate: the line's bivariate certificate (exactly r irreducible factors there) plus the exact product, since every factorization restricts to the line with as many factors. No multivariate lift is stored.
- **`univariate`:** the certified factorization of the image over Q, as FLINT does. Up to 10 modular factors, Zassenhaus with Rabin's test for each modular factor, the lifts' product, and every proper subset of each factor excluded. Above 10, van Hoeij's knapsack recombination in BHKS's polynomial-time form (all logarithmic-derivative coefficients, rounding digits from Lemma 5.1's bounds, precision doubled until the kept projections reduce to a 0-1 partition whose products divide).
- **`lattice`:** Cohen's integral LLL (δ = 3/4) with its transformation V and its inverse U, exact integer Gram–Schmidt, and the check Λ = U·R, R = V·Λ (Thiemann et al., Sec. 7). The knapsack certificate is checked by those two products, the exact Gram–Schmidt norms past the cut (BHKS Lemma 5.3) and the rank of the kept projections. Tested on (x − 1)⋯(x − 11) and on the irreducible Swinnerton-Dyer octic times eight linear factors (12 modular factors).
- **`mv_factor`, completed:**
  - Inner variables that do not occur are dropped (the arity-9 test call is bivariate), and the factors are found by the univariate, bivariate or line path.
  - They are put in TypeScript's order by replaying its rule node by node: choose, compute each factor's mask, take the smallest, divide. The rule holds because TypeScript recovers every true factor from its own subset, a recovered divisor's image modulo the prime is its subset's product (the leading coefficient is a unit there), and a union of disjoint masks is larger than each of them.
  - `verify_factored` checks a factorization and its evidence without searching.

PORT1's lifting helpers in `factor` became visible inside the crate; `factor_rational` is unchanged.

**G1b parity:**
- **The inputs:** every polynomial PORT3's 46 kernel test files pass to TypeScript's multivariate factorizer, captured by a temporary hook (reverted): 97 calls, 19 distinct (`tools/integration-port/corpus-factor.json`). Plus seeded products (one inner variable, then richer ones where every inner variable occurs and leading coefficients depend on them), and stress cases that are irreducible over Q but not absolutely irreducible.
- **TypeScript's run:** each rich and stress case runs in its own process under a 3-minute wall-clock ceiling (owner's rule); a case it does not finish, or stops on, only asks Rust to factor and verify.
- **The result:** `factor-g1.tsv` now holds 453 vectors: the 325 of G1a, 113 factor orders (19 captured, 89 seeded, 5 stress) and 15 products where TypeScript stops. Rust reproduces TypeScript's factors in its order byte for byte, natively and in both WebAssembly builds, and its certificates verify where TypeScript stops.

**G1b timings** (release builds, best of 5, the same machine):

| Inputs | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| PORT3's 97 test calls | 83.2 ms | 4.8 ms | 17× |
| 75 seeded products, one inner variable | 703 ms | 37 ms | 19× (4× to 98× per case) |
| 14 seeded products, three inner variables | 478 ms | 173 ms | 2.8× (1.5× to 6× per case) |
| 5 stress cases, irreducible over Q but not absolutely | 97.5 ms | 13.3 ms | 7.3× ((x + y + z)^4 + 1: 10.1 ms against 0.11 ms) |
| 15 products where TypeScript stops | stops | 359 ms | Rust factors and verifies them |

The (z)^(2d) recombination alone was 3× slower than TypeScript on the three-variable products (466 ms against 31 ms at worst), which led to the owner's choice of the line reduction with modular lifting.

### G2: the one-level logarithmic decision (backend)

The logarithmic field and its decision, limited integration and the parametric RDE over Q(x), integer roots, and the logarithmic relations between constants.

**What G2 measured before planning (2026-12-05).**
- The one-level logarithmic decision reaches the 8 logarithmic files and rational limited integration. Everything else it runs is the first-level machinery shared with exponentials (Hermite reduction in t, residues, log terms, conditions), which Rust has only in PORT2's exponential form.
- The parametric RDE, integer roots and logarithmic relations are Q(x) building blocks that only the tower code (G3, G4) calls. Each is exported, so it can be checked against TypeScript directly.
- Limited integration, the parametric RDE and the logarithmic relations are linear algebra over Q. Their answers (a particular solution and a basis) follow TypeScript's elimination order, which Rust's `linear` already ports exactly.
- The logarithmic relations factor denominators in Q[x] only, so they need PORT1's `factor_rational`, not G3's recursive factorizer.
- Integer roots are the exception: TypeScript bisects [1, Cauchy bound] with Sturm sequences over Q, and the result is canonical (the positive integer roots, ascending).
- New Integration lowers only rational and exponential integrands, so the corpus is the kernel tests' logarithmic fixtures plus structured families and seeded cases, exported as data (§4).

**Owner decisions (2026-12-05):**
- **Blocks first.** G2a, committed once verified: limited integration, the parametric RDE, integer roots (which also open PORT2's RDE resonance branch, refused until now), and the logarithmic relations, each with TypeScript vectors. G2b, reported before its commit: the field Q(x)(t) with t = log a(x), its admission, the shared first-level parts for logarithms, the polynomial part and the logarithmic decision, with decision vectors and timings.
- **Ordered restrictions and restriction classification move to G3 and G4**, with the tower code that uses them.
- **Integer roots: research first.** The literature is searched live (newest work included) and the candidates are read in full, for example p-adic root lifting and roots from G1's certified factorization. A recommendation with its certificate comes back to the owner before anything is built.
- **Integer roots: the method (owner, 2026-12-05, after the research; read in full: Nir 2026, Feng–Nir 2026, Harvey–Hittmeir 2022).** Deterministic p-adic lifting: Loos 1983, as proved by Harvey and Hittmeir (2022, App. A), with exact evaluation for acceptance. It runs on the square-free part TypeScript also uses, and keeps the positive roots in ascending order (TypeScript's output). The certificate, checked without searching:
  - the square-free reduction by exact multiplication (F = c·∏gᵢ^i);
  - the prime p: prime, not dividing the leading coefficient, f_p square-free;
  - the roots mod p: distinct, each a root, complete because their count is deg gcd(f_p, x^p − x);
  - each lift: congruent to its root, f(lift) ≡ 0 mod p^k, with p^k past the root bound B = min(|a₀|, 1 + ⌊max|aᵢ|/|a_d|⌋) (after factors of x are removed), so Hensel's uniqueness makes every positive root its own lift;
  - acceptance by exact evaluation; a lift is rejected if it is 0, above B, or not a root.

  Nir's weighted lifting tree and Feng–Nir's complex route are asymptotic refinements, not needed at PORT3's sizes. The owner weighed a second opinion (Gemini), whose refinements (the explicit square-free and mod-p checks, acceptance by evaluation past B instead of a factor check past Mignotte's bound) are adopted.
- **PORT2's exponential modules are generalized** to either monomial through the `Differential` trait, as TypeScript shares them, so no mathematics is written twice. PORT2's vectors and records must stay byte-identical.

**G2a (2026-12-05): the Q(x) building blocks.** New modules in `crates/rezanova-integration`:
- **`integer_roots`:** the positive integer roots of a polynomial over Q, by the owner's method: deterministic p-adic lifting with exact evaluation (Loos; Harvey and Hittmeir). The certificate holds the square-free decomposition, the prime, the roots mod p, p^k past B and the lifts, and a verifier checks it without searching. It agrees with direct evaluation on 60 seeded polynomials, and tampered evidence is refused.
- **The RDE's resonance branch** (`rde`, refused in PORT2): at a simple pole p of a, the indicial resultant res_x(p, H_{s−1}(B) − m·H_s(A)) in Q[m] is computed, its positive integer roots split p, and each part's power is raised to max(s − 1, m). y′ + (3/x)·y = 3/x now finds 1 + c·x⁻³. PORT2's proofs are unchanged, since the exponential path never resonates; A's Hasse derivatives are computed only when a resonance occurs, so PORT1's and PORT2's full results, metering included, stay byte-identical.
- **`mv_factor::factor_rational_ordered`:** the complete factorization over Q in TypeScript's order (square-free components, then the integer tree's leaves left first). It reuses G1b's certified factors and order replay in one variable, where its prime choice is TypeScript's `selectFinite`. PORT1's `factor_rational` is unchanged.
- **`limited`:** limited integration over Q(x) (Hermite reduction of f and each wⱼ, then the residuals' coefficient system over Q), with a checker that differentiates each member.
- **`param_rde`:** the parametric RDE over Q(x) (lcm clearing, PORT2's denominator bound with resonance, the degree bound of the primitive equation with the largest forcing, one linear system), with a checker.
- **`log_relations`:** the relations Σ cᵢ·vᵢ = Σ e_j·g_j′/g_j over the denominators' factors in TypeScript's order, as radical relations (index and powers), with the independence nullspace and a checker.

Their answers (particular solutions and nullspace bases) follow from the solution spaces and the order of the unknowns, which Rust keeps as TypeScript has them. The row bookkeeping is internal.

**G2a parity:**
- **The inputs:** every input PORT3's 46 kernel test files pass to the six TypeScript functions, captured by temporary hooks (reverted): 911 calls, 246 distinct inputs (`tools/integration-port/corpus-g2a.json`). Plus 160 seeded inputs, including simple poles with integer residues so that resonance runs.
- **The result:** `tools/integration-port/vectors-g2a.ts` writes 406 vectors (`tests/vectors/g2a.tsv`), and Rust reproduces all of them byte for byte, natively and in both WebAssembly builds (vector kind 7). The rational and exponential corpora keep their pinned digests over the full results.

**G2b (2026-12-05, committed with the owner's OK): the logarithmic field and the one-level decision.** As the owner decided, PORT2's exponential code is generalized rather than written again:
- **The monomial (`differential`):** PORT2's `Exponential` becomes `Monomial` with a `Rule`: t′ = a′·t for t = e^a, or t′ = a′/a for t = log a. The total derivative of a polynomial in t follows the rule; the exponential branch performs exactly PORT2's operations.
- **The shared first-level parts,** renamed as TypeScript names them (`first-level-rational-*`):
  - the modules: `exp_hermite` → `first_hermite`, `exp_residue` → `first_residue`, `exp_primitive` → `first_primitive`;
  - the types: `FirstField`, `FirstElement`, `FirstHermite`, `FirstResidue`, `LogTerm`, `FirstPrimitive`, `FirstCondition`, `LogTermCertificate`.

  What depends on the monomial's kind is exactly TypeScript's:
  - the special power of t (exponentials only), in Hermite reduction and in the outer-denominator conditions;
  - the construction conditions: an exponential's argument denominators, a logarithm's argument numerator and denominator.

  The rational embedding moves into `first_primitive`, shared by both decisions. The exponential-only parts (`exp_sum`, `exp_decision`, `exp_verify`, `exp_certificate`, `readable_exp`) keep their names.
- **`log_admission`:** t = log a over Q(x) (`buildLogarithm`). The witness is the first square-free component of a's numerator, or of its denominator when the numerator is constant. Its residue ±m makes a′/a a non-derivative in Q(x), so t is transcendental. A constant argument is refused (`constant-extension`) and zero is invalid input. A checker recomputes every hypothesis.
- **`log_polynomial`:** the polynomial part (`reduceLogarithmicPolynomial`). For each top coefficient p_m, G2a's limited integration finds p_m + c·η = u′, and u·t^m − c/(m+1)·t^{m+1} lowers the degree. A coefficient without a limited integral is the obstruction (`polynomial-coefficient`).
- **`log_decision`:** the candidate (`produceLogarithmicRationalCandidateWithin`): Hermite reduction in t, the residues (a nonconstant one is the obstruction `nonconstant-residue`), the residue logarithms' derivative, the polynomial reduction, PORT1's rational decision on the remainder in Q(x), the assembled answer and TypeScript's conditions. Its checker verifies Hermite's identity, the remainder identity, every reduction step, the conditions, and an elementary answer by exact differentiation. The two obstructions' certificates are G5's.

PORT1's and PORT2's vectors, records and pinned digests (metering included) are unchanged.

**G2b parity:**
- **The inputs:** every input PORT3's 46 kernel test files pass to `buildLogarithm` over Q(x) and to the logarithmic decision, captured by temporary hooks (reverted): 237 calls, 37 distinct (`tools/integration-port/corpus-g2b.json`). Plus structured families over 12 arguments (powers of t, η·t^n, quotients with rational and algebraic residues, li- and dilogarithm-type obstructions, derivatives of quotients, log terms) and 60 seeded cases (seed 20261205).
- **The ceiling:** every case runs in TypeScript in its own process (`log-cases.ts`). A watchdog stops a case after 3 minutes without output and resumes after it (the owner's rule); none reached it.
- **The result:** `tools/integration-port/vectors-g2b.ts` writes 295 vectors (`tests/vectors/g2b.tsv`), and Rust reproduces all of them byte for byte, natively and in both WebAssembly builds (vector kind 8).
  - The admissions: 20, including 2 refusals and 2 invalid inputs.
  - The decisions: 275, of which 209 are elementary, 45 stop at a nonconstant residue and 21 at a polynomial coefficient.
  - Coverage: 38 log terms over algebraic residues, and 95 polynomial reductions, 14 of them with several steps.

**G2b timings** (release builds, best of 5, or one run past 2 s; both sides decide and check; the same machine):

| Inputs | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| PORT3's 29 captured decisions | 5.81 s | 60.5 ms | 96× (9× to 390× per case) |
| 246 structured and seeded decisions | 536 s | 877 ms | 612× (10× to 4,914×, median 136×) |
| by outcome: 209 elementary | 529 s | 881 ms | 601× |
| by outcome: 45 nonconstant residues | 11.9 s | 52.0 ms | 229× |
| by outcome: 21 polynomial coefficients | 832 ms | 4.4 ms | 188× |
| the slowest TypeScript case (seeded, elementary) | 116 s | 23.7 ms | 4,914× |

The gap grows with the size of the fractions in t. TypeScript reduces them with Euclid's algorithm over Q(x), whose coefficients grow; even building the seeded inputs took it seconds each. Rust takes the GCD in Q(x)[t] by the subresultant PRS over Q[x] (PORT2), and its slowest case takes 87 ms. TypeScript was not profiled.

### G3: towers (backend)

Admission over a certified tower, the certified tower, the recursive RDE, recursive limited integration, the logarithmic relations, descent and membership over a tower, and the ordered restrictions (moved from G2, 2026-12-05).

**What G3 holds (measured from G0's table, 2026-12-05):** 29 files, about 3,000 TypeScript code lines, roughly 57% of PORT3:
- the tower itself: 830 lines (admission, certified tower, conditions, constant extraction, coefficient systems, ordered restrictions), plus 352 for tower arithmetic frames, the exact matrix and factorization over towers;
- the recursive RDE: 1,328 lines (denominator, poles, normalization, degree, polynomial part, families, integer roots, hyperexponential resonance, the compact solver and the p-adic linear system);
- recursive limited integration and the logarithmic relations, membership and descent: 506 lines.

TypeScript has no tower height limit. It walks heights with generator frames (`owned-arithmetic-frames` and the arithmetic-frame files) and tests towers up to 32 levels.

**Owner decisions (2026-12-05):**
- **Towers: research, then decide.** Three designs are compared by a live literature search and small measured prototypes:
  - TypeScript's frames, as an explicit continuation stack over nested fractions;
  - flat fractions of sparse polynomials in x, t1…tk, with no per-level recursion and a modern multivariate GCD;
  - nested recursion with a height cap, which would need an exception to PORT-DESIGN1's rule on deep recursion.

  The recommendation and its evidence come back to the owner before anything is built.
- **Three parts:**
  - G3a, the tower (admission, certified tower, arithmetic, conditions, ordered restrictions, coefficient systems, factorization over towers), committed once verified;
  - G3b, the recursive RDE with the p-adic linear solver, reported;
  - G3c, recursive limited integration and the logarithmic relations, membership and descent, reported.

  Each has its own TypeScript vectors and timings.

**The tower design (owner decision after the research, 2026-12-05):**
- **The evidence:**
  - TypeScript's tower work in PORT3's 46 kernel test files (8,426 distinct sums, products and GCDs, captured by reverted hooks) was replayed in Rust two ways: nested (PORT2's `Monomial` stacked), and flat (sparse fractions over Q[x, t1…tk], normalized by `mv_gcd`). All 7,632 comparable answers are identical.
  - Nested is 2.2–2.6× faster on one-level fields. Flat is 4–24× faster on every deeper field and takes 0.04–0.06 ms per operation up to height 15.
  - Frames would run the nested algorithms plus interpretation, so they were not built.
  - TypeScript's cost is fraction normalization (78% of its slowest tower test, 65% in its extended GCD). The GCDs are shallow (97% over Q(x), the deepest over height 7) and tiny (median 5 terms, degree ≤ 13).
  - Read in full: Hu–Monagan (JSC 2021), Huang–Monagan (arXiv 2609.10626, 2026), Huang–Gao (arXiv 2609.08074, 2026).
- **Flat towers:**
  - Tower elements are flat fractions with primitive integer numerator and denominator, coprime, the denominator's leading coefficient positive in a fixed monomial order. Arithmetic and derivation are flat.
  - Algorithms see one level at a time, and TypeScript's nested canonical text is produced only for parity. PORT2's nested field stays for one-level fields.
  - Flat normalization is valid because every layer is a certified transcendental monomial, algebraically independent over Q(x). Algebraic extensions (PORT4) need another treatment.
- **The GCD:** `mv_gcd`'s method, with its recursion rewritten as an explicit work stack, so no native recursion grows with tower height (PORT-DESIGN1, and WebAssembly's stack).
  - It strips monomial contents and first probes one specialization: a coprime image at a point where the leading coefficients do not vanish proves the GCD has degree 0 in that variable.
  - The subresultant and primitive PRS give the same monic GCD; the faster on the captured inputs is kept.
  - A certified sparse GCD (Huang–Monagan's separation) is the path if inputs grow. Its certificate must be exact division plus either the per-variable degree argument from images at points where the leading coefficients do not vanish, or the cofactors' coprimality shown by such a specialization.

**The cut, re-ordered (owner decision, 2026-12-05):** in TypeScript, admitting a tower level needs recursive limited integration and logarithmic membership and the RDE's family module, and constant extraction needs the RDE's pole analysis. The RDE and limited integration need only each level's rule (kind, argument, t′), not its certificate. So:
- **G3a** (committed once verified): the flat tower field built from given levels (arithmetic, derivation, one-level views, nested canonical text, the explicit-stack GCD), coefficient systems, ordered restrictions and factorization over towers;
- **G3b** (reported): the recursive RDE with constant extraction and the p-adic linear solver;
- **G3c** (reported): limited integration and the logarithmic relations, membership and descent, then tower admission and its conditions.

Until G3c, vector inputs use the levels TypeScript admitted.

**The cut, re-ordered again (owner decision, 2026-12-07):** reading G3b's sources showed that the recursive RDE and recursive limited integration call each other (the degree bound of a logarithmic level runs limited integration over the level below, which runs the RDE), that the RDE's exponential cases (the special pole and infinity) need the hyperexponential resonance and so the logarithmic relations, membership and descent, and that every RDE, limited-integration and relations decision carries its conditions. Only admission is separate, and it needs the RDE's parts. So:
- **G3b1** (reported): the parts that never call the RDE: the compact solver (Bareiss and Dixon), recursive integer roots, poles and valuations, constant extraction, conditions, and the logarithmic descent, relations and membership with the hyperexponential resonance;
- **G3b2** (reported): the recursive RDE and recursive limited integration together, with the compact wrappers and the per-call reuse of solved subproblems;
- **G3c** (reported): tower admission (certified towers) alone.

Each half has its own parity vectors and timings.

**G3a (2026-12-07): the flat tower.** New modules in `crates/rezanova-integration`:
- **`zmv`:** sparse polynomials over Z, flat in all their variables, with exact division, contents and pseudo-remainders.
  - Their GCD (`zgcd`) is TypeScript's method, the primitive PRS with recursive contents, run as an explicit frame machine: no native recursion grows with the number of variables.
  - Before the remainder sequence it strips monomial contents and probes one specialization. Modulo 65,521, at a fixed point where both leading coefficients survive, coprime images prove coprime primitive parts.
  - On the captured GCDs it was 5–9× faster than PORT1's `mv_gcd` over Q, and as fast as the subresultant PRS, which was then dropped by the owner's rule.
- **`tower`:** the tower Q(x)(t_1)…(t_k) from given levels (kind, argument, rule).
  - Elements are reduced fractions over Z (x innermost, the top generator outermost), unique because the generators are algebraically independent over Q(x).
  - It provides field arithmetic, embedding, derivation through partial derivatives and the rules, the GCD of polynomials over a tower field, and TypeScript's one-level view (a fraction of polynomials in t_{h−1} over the field below, the denominator monic).
  - The text is the flat canonical form. TypeScript's nested text expands shared constants: 1 at height h prints 2^h times, 983 KB at height 17.
- **`coefficients`:** a linear system over a tower field, descended to Q (`descendCoefficientSystem`): rows cleared by the lcm of reduced denominators, one equation per monomial of the cleared support. TypeScript clears with unreduced products, so the rows differ, but the solution set is the same, and so are the particular solution and the reduced-echelon nullspace the callers use.
- **`tower_factor`:** factorization over a tower field (`factorRecursivePolynomial`). The input is cleared into Q[z, t_{h−1}, …, x], z outermost as TypeScript converts it, and its canonical primitive part goes through G1's square-free decomposition, certified factors and TypeScript's order. The factors are made monic, and the unit is the leading coefficient.
- **`restrictions`:** ordered restrictions (`ordered-restrictions.ts`), a provenance tree with shared subtrees.
  - Expansion is bounded, and every walk uses an explicit stack.
  - Mapping is memoized per shared subtree and state; verification is structural, once per node pair.
  - 2^32 represented occurrences are checked without expansion. The saved format (`ordered-restrictions-wire.ts`) is not ported.

**G3a parity:**
- **The inputs:**
  - captured from PORT3's 46 kernel test files by reverted hooks: every distinct tower sum, product and GCD (8,426), derivative with its tower's rules (266), coefficient system (259) and factorization over a tower field (30), heights 1 to 15;
  - 24 structured towers built in the exporter: chains of logarithms, of exponentials of x^j, and both alternating, up to height 20.
- **The vectors carry their own inputs** (owner, 2026-12-07). `tools/integration-port/vectors-g3a.ts` writes `tests/vectors/g3a.tsv` in the flat canonical form (9,005 vectors, 0.8 MB), and regenerates it from its own lines through TypeScript's inverse conversion; the regenerated file is byte-identical. The 2.3 MB nested capture is kept outside git.
- **The ceiling:** every TypeScript case runs in its own process under the owner's 3-minute ceiling; none reached it.
- **The result:** Rust reproduces all 9,005 vectors byte for byte, natively and in both WebAssembly builds (vector kind 9):
  - 4,013 products, 3,659 sums, 754 GCDs, 290 derivatives;
  - 259 systems' solutions;
  - 30 factorizations in TypeScript's order.

**G3a timings** (release builds, best of 5, or one run past 2 s; the operation only, inputs already built; the same machine):

| Operations | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| 4,013 products | 4,906 ms | 21.8 ms | 225× |
| 3,659 sums | 6,774 ms | 13.0 ms | 521× |
| 754 GCDs over tower fields | 4,301 ms | 7.5 ms | 573× |
| 290 derivatives | 5,900 ms | 1.9 ms | 3,040× |
| 259 coefficient systems, solved | 240 ms | 2.1 ms | 112× |
| 30 factorizations over tower fields | 202 ms | 6.6 ms | 31× |
| All 9,005 | 22.3 s | 53 ms | 422× |

**G3b, the compact linear solver (owner decision, 2026-12-07):** TypeScript's method is ported: fraction-free Bareiss rank selection, then Dixon's p-adic inversion of the rank block with rational reconstruction, checked exactly, reusing G1's modular arithmetic.
- The answers are unique, so an exact reduced-echelon solver would give the same ones.
- PORT3's 106 compact systems are tiny: median 2×2, at most 7 rows, coefficients at most 181 bits.
- The method keeps TypeScript's rank-block evidence (rows, pivots, inverse, inconsistency witness) for G5's certificates.

**G3b2, the cut (owner decision, 2026-12-07):** two halves.
- **G3b2a** (committed once verified, then straight on): the parts of the recursive RDE that do not recurse: weak normalization, the denominator bound, the polynomial equation and the family maps, with their own vectors.
- **G3b2b** (reported): the degree bound, SPDE and the coefficient steps, the parametric RDE and limited integration as one explicit frame machine (no native recursion grows with tower height, PORT-DESIGN1), the compact wrappers and per-call reuse.

**G3b1 (2026-12-07): the recursive building blocks that never call the RDE.** New modules in `crates/rezanova-integration`:
- **`compact`:** the compact solver (`compact-rational-linear.ts`, `rational-padic-matrix.ts`).
  - Bareiss rank selection runs over the rows cleared of denominators; Dixon inverts the rank block modulo 2^31 − 1 first (owner's choice, below), then 2, 3, 5, … as TypeScript, and every reconstruction is checked exactly.
  - The nullspace, the particular solution or the inconsistency witness come from the inverse, and the whole answer is verified before return.
- **`tower_field`:** one level of the flat tower as a PORT1 field (`TowerField`), so that division and the extended Euclidean algorithm run over it unchanged, with TypeScript's one-level fractions (`recursiveFraction`, `recursivePolynomialValue`).
- **`tower_poles`:** exact valuations at a prime, the integer resonance of a simple normal pole (`recursive-rde-poles.ts`), recursive integer roots and constant extraction.
  - The integer roots are those of the GCD over Q of the indicial polynomial's monomial coefficients, signed through G2a's positive roots of p(n) and p(−n) (`recursive-integer-roots.ts`).
  - The constant is the constant term of the polynomial part, level by level (`recursive-constant-extraction.ts`).
- **`conditions`:** the conditions a decision carries (`recursive-conditions.ts`): every denominator of every coefficient at every level, with TypeScript's nested paths, and every logarithm's argument.
  - Equal coefficients share one subtree, computed once per call in postorder with an explicit stack. TypeScript shares them by object identity; the entries are the same.
  - A level now records whether it is a logarithm (`Level::logarithm`), the one fact the conditions need beyond its rule and argument.
- **`tower_relations`:** the logarithmic descent, the recursive logarithmic relations, membership and the hyperexponential resonance.
  - The relations descend one level at a time with an explicit stack down to G2a's relations over Q(x), then lift back.
  - The descent clears with the product of the denominators, as TypeScript; the system it descends has the same solution set either way.
  - The relations are checked before return: each identity Σ cᵢ·vᵢ = Σ e_j·D(f_j)/f_j, each index, and the independence of the projections.

**G3b1 parity:**
- **The inputs:**
  - captured from PORT3's 46 kernel test files by reverted hooks: 928 distinct calls (559 condition sets, 95 constants, 88 relations, 65 compact systems, 63 memberships, 48 resonances, 10 pole resonances), heights 1 to 8;
  - generated in the exporter: 160 seeded rational systems up to 8×8 (entries up to 120 bits, rank deficiency by thin products, a third consistent by construction), and 38 simple poles over Q(x)(log x) and Q(x)(e^x) with integer and non-integer residues.
- **Rebuilding towers:** TypeScript accepts only certified towers, so the exporter re-admits each one by TypeScript's own admission (structured for log and exp levels, recursive for levels given by their integrand), as the kernel tests' fixtures do. The vectors carry each level's tag, argument and rule.
- **The vectors carry their own inputs** (owner, 2026-12-07). `tools/integration-port/vectors-g3b1.ts` writes `tests/vectors/g3b1.tsv` in the flat canonical form (757 vectors, 2.2 MB, of which 1.8 MB are condition lists), and regenerating it from its own lines gives a byte-identical file. One captured call TypeScript refused before its inputs could be rebuilt (a test of a mismatched request) carries no inputs and is left out.
- **The ceiling:** every TypeScript case runs in its own process under the owner's 3-minute ceiling; none reached it.
- **The result:** Rust reproduces all 757 vectors byte for byte, natively and in both WebAssembly builds (vector kind 10):
  - 195 compact systems (2 refused with TypeScript's code);
  - 45 pole resonances and 44 constants;
  - 360 condition lists;
  - 51 relation sets, 33 memberships and 29 resonances.

**G3b1 timings** (release builds, best of 3; the kernel call only, inputs already built, TypeScript's tower certificate checked before the clock starts; the same machine):

| Operations | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| 193 compact systems | 15,295 ms | 174 ms | 88× |
| 45 pole resonances | 259 ms | 4.3 ms | 61× |
| 44 constants | 4.5 ms | 0.37 ms | 12× |
| 360 condition sets | 141 ms | 30 ms | 4.7× |
| 51 relation sets | 381 ms | 7.3 ms | 52× |
| 33 memberships | 89 ms | 4.7 ms | 19× |
| 29 resonances | 5.1 ms | 0.15 ms | 34× |
| All 755 that succeed | 16.2 s | 0.22 s | 73× |

- **Compact systems (owner decision, 2026-12-07):** TypeScript's lifting from the prime 2 takes one bit per step, so the seeded 120-bit systems dominate. Rust tries 2^31 − 1 first and falls back to TypeScript's primes when the block is singular modulo it. The inverse is unique and the prime appears in neither the answer nor its evidence, so the answers are the same; the 193 systems took 614 ms from the prime 2, 174 ms now.
- **Conditions:** these gain least. Their paths are TypeScript's nested ones, which the flat tower rebuilds level by level through views.

**G3b2a (2026-12-07): the recursive RDE's reductions that do not recurse.** A new module, `tower_rde`, for y′ + a·y = Σ c_j·f_j over the field of height h ≥ 2, seen one level at a time:
- **Weak normalization** (`recursive-rde-normalization.ts`): at each normal prime of a's denominator where a has a simple pole resonating at a positive integer n, the gauge g = Π p^n turns the equation into z′ + (a − g′/g)·z = Σ c_j·g·f_j. An exponential level's generator is not a normal prime.
- **The universal denominator** (`recursive-rde-denominator.ts`): at every prime of the denominators, and at t for an exponential level, a solution's pole order is bounded by the valuations, a positive normal resonance, or the special pole's hyperexponential resonance (G3b1); U is the product of the primes to their bounds.
- **The polynomial equation** (`recursive-rde-equation.ts`): y = P/U gives A·P′ + B·P = Σ c_j·C_j. The denominators are cleared by their product, as TypeScript, because A, B and the C_j are compared.
- **The family maps** (`recursive-rde-family.ts`): combinations of constant vectors, elements and polynomials, the constraint that a combination of polynomials vanishes, and the paired identity y′ + a·y = initial + Σ c_j·f_j. These serve G3b2b and are unit-tested here.

**G3b2a parity:**
- **The inputs:** captured from PORT3's 46 kernel test files by reverted hooks, in the same run as G3b2b's: 123 normalizations, 125 denominator bounds and 120 equations, heights 2 to 8. Added in the exporter: 51 generated reductions (simple poles at t and t + 1 over Q(x)(log x) with residues 1, 2, 3, −1 and ½; coefficients over Q(x)(e^x) whose special pole resonates; a height-3 tower).
- **The vectors** (`tools/integration-port/vectors-g3b2.ts`, `tests/vectors/g3b2a.tsv`): 356 (119 normalizations, 121 bounds, 116 equations), carrying their own inputs. Regenerating them from those inputs gives a byte-identical file, and no TypeScript case reached the 3-minute ceiling.
- **The result:** Rust reproduces all 356 byte for byte, natively and in both WebAssembly builds (vector kind 11), including 5 positive normal resonances, 71 special poles and 18 actual special resonances.

**G3b2a timings** (release builds, best of 3; the kernel call only, TypeScript's tower certificate checked before the clock starts):

| Operations | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| 119 weak normalizations | 200 ms | 3.4 ms | 59× |
| 121 universal denominators | 281 ms | 7.9 ms | 36× |
| 116 polynomial equations | 216 ms | 6.8 ms | 32× |
| All 356 | 697 ms | 18 ms | 39× |

**G3b2b (2026-12-07): the recursive RDE and recursive limited integration.** A new module, `tower_rde_solve`:
- **The homogeneous family** of y′ + a·y = Σ c_j·f_j (`recursive-rde.ts`): over Q(x), G2a's parametric RDE; above, G3b2a's reductions, the degree bound and the polynomial solutions, each divided by the gauge and U. Every member's identity is checked, and the family's independence is a system over Q whose nullspace must be empty.
- **The degree bound** (`recursive-rde-degree.ts`): the forcing's degree, raised by the hyperexponential resonance of the leading coefficients (exponential level), or by limited integration one level down for the next coefficient's cancellation (logarithmic level), after a membership test when the degrees are equal.
- **The polynomial solutions** (`recursive-rde-polynomial.ts`): SPDE's steps while A has positive degree, then the coefficients from the top, by a constraint, a direct correction, or the homogeneous family one level down for the coefficient of t^n. Every constraint is a system over Q whose reduced-echelon nullspace remaps the constants, so the family is unique for its solution set.
- **The parametric family** (slice at b's constant 1) and **limited integration** (a = 0, members made constant-free, the directions at the pivots of their constants), with their conditions (`recursive-limited-integration.ts`); the **compact variants** solve the same systems by G3b1's rank-block solver, whose nullspace and particular solution are the reduced-echelon ones (`compact-recursive-rde.ts`, `compact-recursive-limited.ts`).
- **One machine:** the five procedures call each other (a logarithmic level's degree bound runs limited integration below, which runs the RDE below) through an explicit stack of suspended frames, TypeScript's generator frames as data: no native recursion grows with the tower's height (PORT-DESIGN1). Within one call, homogeneous, parametric and limited problems already solved are reused (`recursive-procedure-reuse.ts`).

**G3b2b parity:**
- **The inputs:** captured in G3b2a's run (100 degree bounds, 120 polynomial solutions, 280 homogeneous families, 115 parametric RDEs, 72 limited integrations, 16 + 8 compact ones; heights 1 to 8), and 60 generated families by both solvers: limited integration and parametric RDEs over Q(x)(log x), Q(x)(e^x), Q(x)(log x)(log log x) and Q(x)(log x)(e^x), with and without antiderivatives in the field (∫ log x, ∫ x·e^x, ∫ 1/(x·log x), y′ − y = e^x, and e^x·log x, which is not elementary).
- **The vectors** (`tests/vectors/g3b2b.tsv`): 584 (100 degree bounds, 99 polynomial solutions, 186 homogeneous families, 88 parametric families, 60 limited integrations, 26 + 25 compact ones), carrying their own inputs. Regenerating them gives a byte-identical file, and no TypeScript case reached the 3-minute ceiling.
- **The result:** Rust reproduces all 584 byte for byte, natively and in both WebAssembly builds (vector kind 12), including 58 hyperexponential resonances and 26 limited integrations inside degree bounds.

**G3b2b timings** (release builds, best of 3; the kernel call only, TypeScript's tower certificate checked before the clock starts):

| Operations | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| 100 degree bounds | 470 ms | 7.6 ms | 62× |
| 99 polynomial solutions | 3,770 ms | 38 ms | 100× |
| 186 homogeneous families | 12,214 ms | 61 ms | 199× |
| 88 parametric families | 16,081 ms | 55 ms | 295× |
| 60 limited integrations | 1,870 ms | 33 ms | 56× |
| 26 compact parametric families | 556 ms | 15 ms | 36× |
| 25 compact limited integrations | 600 ms | 17 ms | 35× |
| All 584 | 35.6 s | 0.23 s | 157× |

**G3c, how Rust guarantees a certified tower (owner decision, 2026-12-07):** a `CertifiedTower` that only the admission functions can build, its fields private, keeping each level's full admission evidence for G5's certificates, with an explicit `check` that re-verifies everything from scratch. TypeScript's per-operation re-verification (`ScopedProof`) and immutability walks (`owned-validation`) guard against forged objects, which Rust's types rule out; they are not ported. The public RDE, limited-integration and relation entry points are methods of `CertifiedTower`; the building blocks on plain towers stay inside the crate, where the parity harnesses replay them.

**G3c (2026-12-07): tower admission.** A new module, `tower_admission`:
- **First level** over Q(x) (`CertifiedTowerView.firstLevel`): PORT2's exponential admission or G2b's logarithmic one, re-checked, with the level's rate.
- **Recursive admission** (`recursive-differential-admission.ts`) of a primitive (t′ = η), a hyperexponential (t′/t = η), log a or e^a: a primitive is admitted exactly when η has no antiderivative below (G3b2b's limited integration), a hyperexponential exactly when η is not a radical logarithmic derivative below (G3b1's membership). A dependent construction gets its invariant: t − v constant, or t^n/Π g_j^{e_j} constant at the least index.
- **Structured admission** (`structured-differential-admission.ts`, the structure theorem) of log a or e^a over a tower of logarithms and exponentials (`requireExpLogTower`): one coefficient system over Q against the levels' rates (logarithm), or 1, the exponentials' arguments and the logarithms (exponential), decides dependence, with an additive representative (checked by derivation) or the least radical index.
- **The conditions** of every admission: the tower's, the argument's (nonzero for a logarithm) and the rate's, in the new field.

**G3c parity:**
- **The inputs:** every admission in PORT3's 46 kernel test files (a third capture by reverted hooks: 87 recursive and 9 structured, parent heights 1 to 7), and 35 generated admissions by both routes where they apply, admitted (log x, e^x, log log x, log(x·log x)) and dependent (log(x²), e^(log x), exp(2·log x), ∫ 2x, t′/t = 1/x, log(e^x), exp(x + log x) over e^x).
- **The vectors** (`tests/vectors/g3c.tsv`): 80 (58 recursive, 22 structured; 58 admitted, 21 dependent with every invariant shape, and log 0 refused), carrying their own inputs. Regenerating them gives a byte-identical file, and no TypeScript case reached the 3-minute ceiling.
- **The result:** Rust reproduces all 80 byte for byte, natively and in both WebAssembly builds (vector kind 13). Each vector's parent tower is rebuilt by Rust's own admissions, so every level of those towers agrees too.

**G3c timings** (release builds, best of 3; the admission only, the parent tower already certified): 57 recursive admissions 420 ms in TypeScript against 14.4 ms in Rust (29×); 22 structured admissions 102 ms against 3.5 ms (29×); all 79 that succeed 522 ms against 18 ms (29×).

### G4: the transcendental decision assembly (backend)

The decision over a tower, level by level, with its conditions and restrictions (restriction classification moved here from G2, 2026-12-05), and the hyperexponential decision's remaining branches.

**The plan (owner decisions, 2026-12-08):**
- **The scope** (TypeScript): the decision (`transcendental-decision`), which at each level runs Hermite reduction in t, the residues (a nonconstant residue is non-elementary), the logarithmic part, and the polynomial reduction through limited integration (`transcendental-polynomial`, logarithmic level) or the Laurent reduction through the RDE (`transcendental-laurent`, exponential level), then decides the remainder one level down and embeds its antiderivative (`transcendental-bridge`); the residues and log terms (`transcendental-residue`, `transcendental-primitive`); the conditions (`transcendental-conditions`, `restriction-classification`); and the hyperexponential decision (`hyperexponential-decision`, ∫ b·e^r over Q(x) through the rational RDE), which PORT1's and PORT2's paths never ran, so it was never ported.
- **One implementation for Q(x) and towers:** PORT2/G2b's `first_residue` and `first_primitive` are generalized over the base field, as TypeScript's first-level modules are (`first_hermite` already is). A level is `Monomial<TowerField>`, a one-level view over the flat field below, with `TowerField` a differential field. PORT1's and PORT2's pinned record digests guard the Q(x) path.
- **Two halves:**
  - **G4a** (committed once verified, then straight on): the level pieces, with their own vectors.
  - **G4b** (reported): the decision across levels, an explicit loop down the tower and back up (no native recursion grows with height), with its own checks.
- **Producer here, verifier in G5:** G4 ports the producer with cheap checks of its own (the antiderivative's derivative equals the input; each piece's identity, as G3 did). TypeScript's full independent verifier (`verifyTranscendentalDecision`) and the compact elementary and non-elementary evidence (`transcendental-elementary-evidence`, `transcendental-negative-evidence`) go to G5 with the proof kinds.
- **Inputs:** captured from PORT3's kernel tests by reverted hooks, plus generated integrands with known answers; the vectors carry their own inputs; every TypeScript case runs under the owner's 3-minute ceiling.

**G4a (2026-12-08): the decision's pieces at one level.**
- **One implementation for Q(x) and towers** (the owner's choice): PORT2/G2b's `first_residue` and `first_primitive` take the base field as a parameter, through a small `RationalBase` trait (a constant's rational value, a rational's embedding, the variable names) implemented for Q(x) and for `TowerField`. Q(x)'s implementation makes exactly the calls the code made before, and PORT1's and PORT2's pinned record digests are unchanged. A level of height h is `Monomial<TowerField>` over the flat field of height h − 1 (`tower_field::level_field`; level 1 is Q(x) over Q with x′ = 1), and flat elements convert to and from that view without renormalizing.
- **`tower_level`:** the residues at a level, with each constant coefficient of the monic resultant descended to Q (`transcendental-residue.ts`); a primitive's derivative; the bridge carrying an antiderivative up a level, or PORT1's over Q(x) into level 1 (`transcendental-bridge.ts`); the polynomial reduction at a logarithmic level through G3b2b's limited integration (`transcendental-polynomial.ts`); and the Laurent reduction at an exponential level through G3b2b's RDE (`transcendental-laurent.ts`).
- **`tower_conditions`:** the decision's conditions with TypeScript's four categories read from each path through a finite prefix state (`restriction-classification.ts`), and their sources (`transcendental-conditions.ts`), which depend on each level's admission route: a first-level exponential adds its batch's aliases, and a first-level or recursive logarithm adds its argument's numerator and denominator.
- **`hyper_decision`:** the hyperexponential decision over Q(x) (`hyperexponential-decision.ts`): e^r admitted by PORT2's admission, y′ + r′·y = b by PORT2's rational RDE, and y·e^r or non-elementary.

**G4a parity:**
- **The inputs:** captured from PORT3's 46 kernel test files by reverted hooks, in one run with G4b's decisions (14 residue computations, 35 polynomial and 40 Laurent reductions, 100 condition sets, 45 bridges, 33 hyperexponential decisions; heights 1 to 8), and 18 generated cases (hyperexponential integrals such as ∫ x·e^x and e^x/x, and pieces over first-level towers). The tests build their towers almost entirely by recursive (478 levels) and structured (112) admission, with one first-level logarithm; the vectors record each level's route, and both TypeScript and Rust rebuild every tower by it.
- **The vectors** (`tools/integration-port/vectors-g4.ts`, `tests/vectors/g4a.tsv`): 213 (14 residues, 26 polynomial and 31 Laurent reductions, 78 condition sets, 31 bridges, 33 hyperexponential decisions), carrying their own inputs. Regenerating them gives a byte-identical file, and no TypeScript case reached the 3-minute ceiling. One captured hyperexponential call over another field (a test of a mismatched owner) carries no inputs and is left out.
- **The result:** Rust reproduces all 213 byte for byte, natively and in both WebAssembly builds (vector kind 14): every condition category, residues constant and not, reductions that succeed and fail, and elementary, non-elementary and unsupported hyperexponential integrals.

**G4a timings** (release builds, best of 3; the kernel call only, TypeScript's tower certificate checked before the clock starts):

| Operations | TypeScript | Rust | Gain |
| --- | ---: | ---: | ---: |
| 14 residue computations | 530 ms | 4.6 ms | 115× |
| 26 polynomial reductions | 372 ms | 8.9 ms | 42× |
| 31 Laurent reductions | 98 ms | 3.0 ms | 33× |
| 78 condition sets | 27 ms | 12 ms | 2.3× |
| 31 bridges | 283 ms | 1.3 ms | 219× |
| 26 hyperexponential decisions | 192 ms | 2.7 ms | 71× |
| All 206 decided | 1.50 s | 32 ms | 46× |

The conditions gain least: their paths are TypeScript's nested ones, which the flat tower rebuilds level by level (as in G3b1).

**G4b (2026-12-08): the decision across levels.** A new module, `tower_decision`, the producer of `transcendental-decision.ts` (rule `recursive-exp-log-liouville-v1`), over a certified tower of logarithms and exponentials (a level given by its integrand is unsupported, as TypeScript's `requireExpLogTower`):
- **Down**, at each level h ≥ 2: Hermite reduction in t (PORT2's `first_hermite`, generic over the level), the residues (a nonconstant residue is the normal-residue obstruction), the log terms and what remains, then the polynomial reduction (logarithmic level; the logarithmic-coefficient obstruction) or the Laurent reduction (exponential level; the exponential-component obstruction), leaving an element one level down.
- **At the bottom**, Q(x): PORT1's rational candidate, always elementary, carried into level 1.
- **Up**: a level whose remainder below is not elementary is not elementary either (the parent-decision obstruction); otherwise its antiderivative is its field parts, its log terms and the remainder's antiderivative carried up.
- **No recursion with height:** the levels are a list, top first, built by an explicit loop down and back up; TypeScript nests them through `parent`.
- **Conditions** at every level, in TypeScript's order: its own, then its parent's under `parent.`, its polynomial steps' under `polynomial.i.` and its Laurent steps' under `laurent.i.` (subsidiary conditions classified as coefficient denominators).
- **Its own check:** every elementary level's antiderivative differentiates back to its input. TypeScript's full verifier is G5's.

**G4b parity:**
- **The inputs:** every decision PORT3's 46 kernel test files make (97 captured with G4a's, heights 1 to 8), and 18 generated integrals over first-level, structured and mixed towers: log(x)/x, log x, 1/(x·log x), 1/log x (li), x·e^x, e^x/x (Ei), log(e^x + 1), e^(x²) (erf) and 2x·e^(x²), 1/log x under e^x (a parent obstruction), 1/(x·log x·log log x) and log log x.
- **The vectors** (`tests/vectors/g4b.tsv`): 89, each with the kind, the stage, the obstruction, every level's outcome down the parent chain, the antiderivative and the conditions. They carry their own inputs and regenerate byte for byte; no TypeScript case reached the 3-minute ceiling.
- **The result:** Rust reproduces all 89 byte for byte, natively and in both WebAssembly builds (vector kind 15): 66 elementary (7 rational, 25 logarithmic, 34 exponential) and 23 not, with all four obstructions at both kinds of level.

**G4b timings** (release builds, best of 3; TypeScript's tower certificate checked before the clock starts): TypeScript's producer takes 10.4 s on the 89 decisions and its full decision with the verifier 21.7 s; Rust's decision, with its own checks, takes 67 ms (154× and 322×).

### G5: verification and Rust proof kinds for tower answers (backend)

The independent verifier (exact differentiation in the tower for antiderivatives, certificate checks for the four obstructions), new proof kinds in Rust's format, and replay with producers disabled.

**The plan (owner decisions, 2026-12-08):**
- **The scope** (TypeScript, about 1,270 code lines of verifiers in 37 files):
  - the layers' verifiers:
    - admission evidence: recursive, structured and the certified tower;
    - the recursive RDE: normalization, denominator bound, equation, degree bound, polynomial solutions, the homogeneous reduction, the parametric family, limited integration and the compact wrappers;
    - their helpers: poles and valuations, integer roots, constant extraction, coefficient systems, recursive factorization, conditions, descent, relations, membership and the hyperexponential resonance;
  - the decision's verifiers: `verifyTranscendentalDecision`'s pieces (the residue prefix, the polynomial and Laurent families, the bridge, the primitive, the conditions), with the compact elementary evidence (`recursive-exp-log-primitive-derivative-v2`) and the non-elementary evidence (`compact-obstruction-v2`).
- **The proof design is TypeScript's** (the owner's choice over a leaner design of Rust's own, and over recomputing the bounds during replay):
  - A saved proof holds the intermediate results that TypeScript's verifiers check: bounds, factorizations, linear systems, each level's admission evidence.
  - Rust ports those verifiers. They check identities only: the subresultant chain for residues, Bezout identities for normality, the rank block's inverse and inconsistency witness for linear systems, certificates for factorizations.
  - Where an owner decision gave Rust its own certificate (G1's factorization certificates), Rust keeps it and checks it with its own verifier.
- **The evidence is kept while solving** (the owner's choice over a separate certifier that runs the steps again):
  - The recursive RDE machine, admission and the decision keep what the verifiers read as they run, as TypeScript does.
  - Nothing is computed twice, and the answers and the G3 and G4 vectors stay as they are.
- **Proof kinds** (`RZNI`, version 1, after PORT2's kinds 1–4):
  - **A tower antiderivative:** the tower and its admission evidence, the integrand, the answer with its conditions, and the derivative certificate.
  - **A tower non-elementarity proof:** its chain level by level, naming one of the four obstructions.
  - **G2b's one-level logarithm,** as PORT2's exponential kinds are: an antiderivative; a nonconstant residue (a chain certificate); a polynomial coefficient (a limited-integration certificate).
  - **G4a's hyperexponential decision:** y·e^r with its derivative, or PORT2's RDE certificate when y′ + r′·y = b has no solution in Q(x).
- **Replay:**
  - It takes the problem as data, since no front end builds towers: the tower's construction and the integrand.
  - It decodes within bounds, requires the proof's tower to be the supplied one, and checks the admission evidence and the claim; a decoded proof must re-encode to its own bytes.
  - No producer runs: in replay mode every producer entry refuses, and the tests show it.
- **Three parts:**
  - **G5a** (committed once verified, then straight on): the layers' evidence and verifiers, with their own vectors.
  - **G5b** (committed once verified, then straight on): the decision's verifier, the compact elementary and non-elementary evidence, and the logarithm's and hyperexponential decision's certificates, with their own vectors.
  - **G5c** (reported before its commit): the proof kinds, the canonical encoding, replay with producers disabled, both WebAssembly builds, and timings.
- **Parity:**
  - The vectors carry TypeScript's evidence as canonical text, and Rust's must be byte-identical (Rust's own certificates excepted, as above).
  - Each verifier's verdict on that evidence, and on tampered copies with one piece changed at a time, must match TypeScript's.
  - The inputs are G3's and G4's corpora, every TypeScript case under the owner's 3-minute ceiling.

**G5a decisions (owner, 2026-12-08):**
- **Systems over Q keep Rust's clearing.** TypeScript builds its linear systems over Q from unreduced fractions of its nested elements, cleared by the product of the denominators. Rust's flat towers hold reduced elements and clear by the least common denominator (since G3a), so the rows differ, and with them the rank blocks and inconsistency witnesses; the solutions are the same. Rust keeps the same kinds of evidence on its own clearing, checks them by the ported verifier logic, and compares them with TypeScript by their solutions. The literature is checked only where a certificate method needs it.
- **The tampered-copy comparison moves to G5c.** Comparing verdicts on tampered evidence needs Rust to read TypeScript's evidence back into Rust's types, which G5c's proof decoder does. So G5a compares the evidence and both verifiers' verdicts on it, with Rust's own tamper tests, and G5c runs the tampered-copy comparison through the decoder, so no reader is written twice.

**G5a (2026-12-08): the layers' evidence and verifiers.**
- **Replay mode:** `Ctx::forbid_producers` makes every producer refuse at its entry: the tower's derivation, factoring, linear and rank-block solving, integer-root search, the relations, descent, membership and resonance, the Q(x) RDE, parametric RDE and limited integration, and the tower RDE's entry points. The switch costs nothing, so PORT1's and PORT2's metering and pinned digests are unchanged.
- **The bottom layer:**
  - **Derivatives** (`tower_derivative`): each kept with its element and checked by dual numbers, Horner's rule over every level's view, never by the derivation.
  - **Divisions and Bezout identities** are checked by reconstruction.
  - **Valuations** keep every division; **pole resonances** their derivative, normality and inverse Bezout identities, residue divisions and signed integer roots (with PORT3 G2a's root certificates); **constant extraction** each level's division.
  - **Coefficient systems** keep each row's clearing and support.
  - **Conditions** are rebuilt from their sources.
  - **Factorizations over towers** keep G1's certificate of each square-free component. Reconstruction, irreducible leaves (Gauss's lemma) and distinct factors prove the factorization by unique factorization, so TypeScript's conversion and square-free evidence are not needed.
- **The Q(x) layer** (PORT3 G2a, which kept no completeness evidence):
  - the logarithmic relations keep each denominator's certified factorization, the clearing, the system's elimination and the projection's;
  - the parametric RDE keeps the universal denominator in PORT2's certificate style, with the resonance branch (the indicial resultant is recomputed; its roots carry G2a's certificate), the degree equation and the elimination;
  - limited integration keeps each Hermite split with Bezout cofactors showing the residual's denominator is square-free.
- **Relations** (`tower_relations`) keep every level's evidence, top level first: each descent's factorizations, normal factors with their derivatives and normality, clearing, divisions, comparison and elimination; each level's factors, basis, independence and conditions. Their verifiers walk the levels in a loop.
- **The recursive RDE:**
  - The reductions keep their factorizations, the gauge's and U's derivatives, each normal prime's derivative and Bezout identity, and the clearing divisions.
  - SPDE and the coefficient equations move to `tower_spde`, with TypeScript's step evidence and its replay.
  - The homogeneous family keeps its route (G2a's parametric RDE, or the reductions with the polynomial solutions) and its independence's descent and elimination; the parametric family its slice's solution (exact or rank block); limited integration its constant extractions and projection.
  - `tower_rde_check` verifies an answer and every answer it relies on as separate items of an explicit work list, each answer with its inputs once, so nothing recurses with the tower's height.
- **Admission** keeps the argument's derivative and the structure theorem's descent and elimination. `CertifiedTower::verify` rebuilds a tower from its evidence without admitting anything again; `check`, which re-admits, refuses in replay mode.
- **Rust's own tests:** every verifier passes with producers forbidden on logarithmic, exponential and two- and three-level towers, and refuses tampered evidence, including deep inside the RDE (a degree bound, a basis, the coefficient steps).

**G5a parity:**
- **The inputs:** every input of the G3 vectors: g3b1's poles, constants, relations, memberships and resonances; g3b2a's reductions; g3b2b's degree bounds, polynomial solutions, homogeneous, parametric and limited answers and their compact variants; g3c's admissions.
- **The format:** `tools/integration-port/evidence-text.ts` prints TypeScript's evidence as positional lists in tower terms, leaving out Rust's own certificates on both sides: factorizations, systems over Q, the Q(x) RDE's, and the integer roots'.
- **The result:** `tools/integration-port/vectors-g5a.ts` writes 1,222 vectors (`tests/vectors/g5a.tsv`). Rust's evidence equals TypeScript's byte for byte on all of them, and every piece passes Rust's verifier with producers forbidden, natively and in both WebAssembly builds (vector kind 16; the unknown-kind example moved to 17). Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.

**G5b decision (owner, 2026-12-08):** tower and logarithmic answers do not keep TypeScript's Lazard–Rioboo–Trager selection record (the residue partitions and their analyses), as PORT2 decided for exponentials. An answer is checked by exact differentiation; a nonconstant residue by its subresultant-chain certificate; constant residues by their descent to Q.

**G5b (2026-12-08): the decision's verifier, the compact evidence and the logarithm's and hyperexponential decision's certificates.**
- **The decision's evidence** (`tower_decision_check`): each level keeps its Hermite field part's derivative, a nonconstant residue's Brown chain (generalized from PORT2 over the base field) with the residual's normality and the monic resultant's coefficient derivatives up to the witness, its residue logarithms' derivative, each polynomial or Laurent correction's derivative, and an elementary level's antiderivative derivative. A log term's derivative is PORT2's certificate (inverse, logarithmic derivative, trace) with its argument's coefficient derivatives, checked by dual numbers. By the owner's decision, the selection record of the log terms is not kept; by the same rule, neither is Hermite's internal step record (its identity and shape are checked).
- **The verifier** walks the levels from the top in a loop: Hermite's identity, the residues (the chain, or the descent of constant ones), the remainder's identity, the polynomial or Laurent reduction step by step (each subsidiary family by G5a's verifier, exact or compact), the obstruction's place, an elementary level's assembly and derivative, and the conditions, rebuilt from the pieces.
- **Compact evidence:** an elementary answer's compact proof holds the antiderivative, its conditions and its derivative (`recursive-exp-log-primitive-derivative-v2`); a non-elementary one keeps the decision's levels with each subsidiary family solved again by the rank-block solver from its retained homogeneous family (`compact-obstruction-v2`).
- **The one-level logarithm** (G2b): a nonconstant residue's Brown chain over Q(x), and each polynomial step's limited integration checked by its G5a evidence (`verify_log_candidate`).
- **The hyperexponential decision** (G4a): no antiderivative carries PORT2's Risch-equation certificate; `verify_hyperexponential` checks the admission by PORT2's checker, the integrand, an antiderivative by differentiation, or the certificate.

**G5b parity:**
- **The decisions:** `tools/integration-port/vectors-g5b.ts` writes the evidence of g4b.tsv's 89 decisions (`tests/vectors/g5b.tsv`), every level from the top, with the residue chains, the derivative certificates and every subsidiary family's G5a evidence. Rust's evidence equals TypeScript's byte for byte on all of them, and each decision and its compact proof pass Rust's verifiers with producers forbidden.
- **The certificates:** on every logarithmic decision of g2b.tsv (275) and decided hyperexponential one of g4a.tsv (26), Rust's verifiers accept Rust's certificates with producers forbidden. Their answers are already byte-identical with TypeScript's by G2b's and G4a's vectors.
- **WebAssembly:** both builds replay them, as vector kinds 17 (the decisions) and 18 (the verdicts); the unknown-kind example moved to 19. Every TypeScript case ran in its own process under the owner's 3-minute ceiling; none reached it.

**G5c decisions (owner, 2026-12-08):**
- **One tree format:** every tower, logarithmic and hyperexponential proof is a tree of typed pieces in one canonical byte encoding, repeated pieces stored once. Each evidence type converts itself to and from the tree, so one reader serves proofs and the tampered-copy comparison.
- **Tampered copies:** a seeded sample of up to 16 values per case, over every case.
- **Self-contained tower proofs:** each carries the tower's construction and admission evidence, and replay checks the tower first without admitting anything again.

**G5c (2026-12-08): the proof format, the proof kinds and replay.**
- **The tree** (`proof/tree.rs`): a proof's evidence is a tree of typed pieces: nothing, an integer, a rational, text, a multivariate polynomial over Q, a tower element (its height is its arity), a list, and Rust's own certificates (`Own`, printed `*` where TypeScript holds its own). The bytes are `RZNI`, version 1, the kind, then the distinct subtrees in post-order, each child by the index of an earlier node: a repeated piece is stored once, one tree has one encoding, and the reader checks the bounds (16 MiB, a million distinct nodes, nesting 4096), every atom's canonical form and every index, and that the tree re-encodes to its own bytes.
- **Writers and readers** (`proof/encode*.rs`, `proof/decode*.rs`): each evidence type is the list the parity text prints (the same order), then one `Own` node with Rust's own certificates (factorizations, systems over Q, rank blocks, the Q(x) layer's certificates, integer roots, Hermite's power, PORT1's rational decision). The reader takes every element at the height its position fixes, so a proof cannot hand a verifier an element of another field; it builds values through the normalizing constructors, and a proof's evidence must re-encode to the proof's bytes, which refuses every non-canonical form at once. Shared families, parametric answers, limited integrations and restriction nodes stay shared both ways, so reading is linear in the distinct pieces.
- **Conditions** are written as their ordered restriction structure (`[cat …]`, `[pre prefix child]`, entries `[d|l path value]`), as the verifier compares them, never expanded (shared, they can stand for exponentially many entries). TypeScript's parity text prints the same structure, so the vectors now also show that Rust's restriction structure is TypeScript's, node for node.
- **The kinds** (`proof/tower.rs`): 5 and 6, an integrand in a tower, elementary (the compact proof) or not (the compact negative decision), with the tower as each level's construction and admission evidence; 7 and 8, G2b's one logarithm, with its admission; 9 and 10, ∫ b·e^r, with e^r's admission and the antiderivative or PORT2's Risch-equation certificate.
- **Replay** puts the context in replay mode, reads within the bounds, rebuilds the tower by verifying each admission on the tower below (`CertifiedTower::from_proofs`, which `verify` now uses), binds the proof to the problem supplied apart (the same constructions bottom first and the same integrand; the logarithm's argument and integrand; b and r), checks the evidence, and demands the canonical bytes. Export checks the proof against its problem first.
- **Found and fixed on the way:**
  - **The hyperexponential verifier did not tie an alias to its exponent.** It checked that the first alias was the decision's, not that each alias is t to its admitted exponent; with Rust's own evidence this held by construction, but a proof read from bytes could carry another power of t with a consistent integrand and antiderivative, and so prove another integral. `verify_hyperexponential` now checks every alias (a test proves the refusal).
  - **The hyperexponential decision no longer stores the Risch equation's working record** (`HyperDecision.rde`): no verifier read it, and a proof must hold only checked evidence.
  - **Admission conditions lie in the new level's field**, and some condition paths are empty: the readers take both as they are.

**G5c parity and measurements:**
- **The vectors print the trees.** The G5a and G5b harnesses now print Rust's proof trees (their own certificates as `*`), so G5a's 1,222 and G5b's 89 vectors, regenerated with TypeScript's `*` and condition structure, show the tree layout itself byte-identical with TypeScript's evidence. Every piece is written to bytes and read back, must come back equal, and the copy read is what the verifiers check.
- **The proofs:** g4b.tsv's 89 decisions (66 antiderivatives, 23 non-elementarity proofs), g2b.tsv's 275 logarithmic and g4a.tsv's 26 hyperexponential decisions are exported and replayed against their problems in fresh contexts with every producer refused, and come back equal. Their sizes (median, largest): kind 5, 1,152 and 8,414 bytes; kind 6, 1,599 and 3,531; kind 7, 902 and 2,334; kind 8, 659 and 1,286; kind 9, 168 and 283; kind 10, 197 and 256. Replay takes a median of 0.15 to 1.3 ms, 12.8 ms at most.
- **Damaged proofs** (`proof/tower/tests.rs`): every byte of a tower proof changed three ways, truncations, extra bytes, another kind's header, another integrand, another tower and another logarithm's or exponential's problem are refused without a panic; replay leaves its context refusing producers.
- **The tampered-copy comparison** (`tools/integration-port/tamper-g5c.ts`, `tests/vectors/g5c.tsv`, `harness/g5c.rs`): 14,965 tampers over all 1,310 evidence cases of g5a.tsv and g5b.tsv, at most 16 per case by a seeded order over the values the parity text shows (6 more changed the printed shape, a count that shapes a list, and are left out). TypeScript refused all of them, and Rust (reading its tree with the same atoms changed, its own certificates unchanged) refused exactly the same ones: no verdict differs. Every Rust refusal came from a verifier, after the reader accepted the changed value.
- **Timings** (read and verify every evidence case, producers refused, against TypeScript's verifiers in an operation of their own, since an operation remembers what its producers verified): Rust 0.67 s, TypeScript 35.9 s over the 1,310 cases (54 times faster); by operation from 6 times (constant extraction) to 127 times (the parametric RDE) and 481 times (the hyperexponential resonance); the transcendental decisions 0.11 s against 9.1 s (86 times).
- **WebAssembly:** both builds run the round trips and the proof replays inside kinds 16 to 18, and the comparison as kind 19; the unknown-kind example moved to 20. Every TypeScript case ran under the owner's 3-minute ceiling; none reached it.

### G6: the canonical records and the parity report (backend)

The canonical answer record (PORT-DESIGN1 §5) widened to tower answers, the exporter of fixture towers and integrands, and parity natively and in both WebAssembly builds. Budgets and timings are re-measured; the rational and exponential corpora keep running as regressions.

**Owner decisions (2026-12-09):**
- **Tower problems stay in the tests.** The canonical answer record for tower integrals is defined and compared in the tests and both WebAssembly test builds; the shipped module keeps taking written integrals, and towers reach it through PORT4's lowering, so no input format is built that PORT4 might replace.
- **The corpus adds 100 seeded random towers** (seed 20261204): half built with a known antiderivative, half random.
- **One part,** reported before its commit; then the single pull request, asked before pushing.
- **TypeScript's failing cases are kept** (2026-12-09), with no time spent on retries: each case gets one TypeScript run under the app's own limits, and a stop is recorded with its time and budget beside Rust's on the same case, as an authentic record of TypeScript's limits; the 3-minute ceiling only guards against a hang, and the cases reaching it are counted. Known-answer integrands are stored as the derivative of their element, which each engine forms during its run.

**G6 (2026-12-09): the canonical records and the parity report.**
- **The record** (`rezanova-integration/tower-result`, version 1): the verdict (`elementary`, `non-elementary`, `refused` with the refused level's height, or `error` with the kernel's code), then for a decision the integrand, the stage, the obstruction, each level's kind and obstruction from the top, the antiderivative (field part and log terms: modulus, weight, argument coefficients, norm, all exact) and the conditions with their categories and paths. TypeScript's referee (`tools/integration-port/records-tower.ts`) forms the integrand, decides it and verifies the decision in one operation under the app's own limits; Rust (`harness/g6.rs`) does the same under its product limits, and also exports every answer as a proof and replays it.
- **The corpus** (`tools/integration-port/corpus-tower.json`, built by `corpus-tower.ts` in 6 s and regenerating byte for byte): 209 cases. G4b's 89 decisions (the kernel tests' and G4's generated integrals); 20 families (nested logarithms three deep, a logarithm over an exponential, an exponential over an exponential and over a logarithm, the recursive routes, a primitive level, and six towers admission must refuse: exp(log x), log(e^x), log((log x)²), log(2·log x), e², and ∫ 1/x over log x); 100 seeded towers (seed 20261204; heights 2 to 4 by every admission route; 50 integrands formed as the derivative of an element, 25 of them with a logarithm added, and 50 random). 19 towers are refused (the six families and 13 seeded).
- **Parity** (`tests/records_tower.rs`, `tests/vectors/records-tower.tsv`): 203 records are byte-identical (123 elementary, 60 not, 19 refused, one error); in 6 cases TypeScript stopped and Rust answered; Rust never stops where TypeScript answered. Natively at both digit sizes and in both WebAssembly builds (vector kind 20; unknown kind 21).
- **Found and fixed:** a tower with a primitive or hyperexponential level is refused by the decision with TypeScript's code, `domain-mismatch` (Rust had `unsupported`); no earlier vector reached that branch.
- **TypeScript's limits** (owner decisions, 2026-12-09: one run per case under the app's limits, no retries): three kernel-test decisions over towers of height 7 and 8 (`g4b:29`, `g4b:62`, `g4b:63`) did not finish TypeScript's decision and verification within the 3-minute ceiling; Rust decides, verifies and proves them in 27, 8.8 and 6.2 ms with 0.013% of its work budget at most. Three seeded integrands (`seed:059`, `seed:079`, `seed:083`) stop TypeScript at the app's integer-size limit (2,048-bit products) after 2.4, 0.6 and 12.6 s, having used at most 2.2% of its work budget; Rust answers them in 10 to 16 ms. Forming seed 79's integrand alone costs TypeScript's meter over 10¹² allocation units (8.3 s with a 10¹⁵ budget).
- **Budgets:** Rust's largest case uses 0.013% of its work budget and 0.030% of its allocation budget (`contract::DEFAULT_LIMITS`, calibrated against TypeScript's in PORT1): no budget change is needed.
- **Timings** (forming, deciding and verifying; release builds): on the 183 cases both kernels decide, TypeScript takes 309.7 s and Rust 0.52 s (600×; median per case 29×); TypeScript's whole run took 871 s, 540 of them at the ceiling. The 189 proofs: median 1,558 bytes, largest 8,414; replay median 1.0 ms, largest 12.2 ms.

## 4. The corpus

- **The kernel tests' cases:** the towers and integrands that PORT3's 44 test files and their fixtures build (`transcendental-support`, the compact and negative fixtures, the logarithmic fixtures, the replay support).
- **Structured families:** one logarithm, one exponential, nested logarithms, mixed towers in both orders, each of the four obstructions, and towers that admission must refuse.
- **Seeded random towers** (seed 20261204).
- **Export:** as data (the tower's levels with their arguments, and the integrand), since TypeScript has no text front end for towers.

## 5. Crate and tooling

- **Unchanged from PORT1 and PORT2:**
  - the crate `crates/rezanova-integration`;
  - the boundary `crates/rezanova-integration-wasm`;
  - the contract;
  - the rules: no outside crates, `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, ordered maps only, deep recursion by explicit stacks, depth tests against `MAX_DEPTH`, and the file-size rule.
- **The `Differential` trait** (PORT2 G1) gains the logarithm and a run-time stacker for towers, as PORT2 planned.
- **New TypeScript code** is limited to the exporters in `tools/integration-port/` and the records adapter. The TypeScript kernel stays frozen.

## 6. Exit criteria

1. G0's scope list is recorded, and the roadmap's PORT3 row follows it.
2. Every G1–G5 module passes its laws, edge cases and resource stops, at both digit sizes and in WebAssembly.
3. **Parity:** every corpus case gives a byte-identical canonical record from Rust natively and in both WebAssembly builds, or a better one where TypeScript stops. Stops are never worse. The rational and exponential corpora stay at parity.
4. Budgets are re-measured and the timings recorded.
5. The memory records are complete; then one pull request.

## 7. Risks

- **Coverage measures the tests, not the theory.** A branch no corpus case reaches is not ported. The structured families and seeded towers are where such a gap would show; it is then ported, never worked around.
- **The import cycle.** About 34 of the 59 files form one import cycle (the recursive RDE, admission, limited integration and the decision call each other through the parent field). Rust allows this inside one crate; the gates follow the algorithm's layers, and each gate's tests drive its layer through the earlier ones.
- **Byte-identical answers depend on faithful normalization and term order;** a difference is fixed, never accepted.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
