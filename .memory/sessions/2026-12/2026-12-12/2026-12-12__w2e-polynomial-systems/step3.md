# W2e step 3: the basis modulo primes and its cover certificate (as built)

[agent: claude | model: claude-opus-5-5 | agent_family: opus-5.5 | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: claude | recorded_by_agent_model: claude-opus-5-5 | recorded_by_agent_family: opus-5.5 | attribution_basis: live]

Spec §8.6 step 3 and §8.9; decisions 84–86. Raw data: `raw/step3.jsonl`, all 37 stress cases under the three-minute ceiling (decision 81), with the page's work limit of 2·10¹⁰ units.

## What changed

1. **Monomials in one 128-bit word** (`systems/monomial.rs`).
   - **The packing:** variable v holds bits [v·b, v·b + b) with b = min(16, ⌊128/n⌋), and each field's top bit is a guard.
   - **One word operation each:** a product is a sum of words; a | c when (c | G) − a keeps every guard; c/a is c − a.
   - **Grevlex:** compare the degree, then the word reversed.
   - **Determinism:** a fixed multiply-rotate hasher for monomial maps.
2. **The signature basis modulo a word prime** (`systems/signature.rs`): Gao–Volny–Wang (ePrint 2010/641, Figure 3.1) in their g2 order, which is Schreyer's.
   - **Each element** keeps its signature, v (monic) and lc(u).
   - **Their ratio decides the equal-signature cases:**
     - whether a J-pair exists when both multiples have the same signature;
     - whether a principal syzygy whose two leading terms coincide is kept.
   - **Candidates** (the inputs and the J-pairs) are taken in increasing signature, one per signature.
     - A covered candidate is skipped (Theorem 2.3(c)).
     - Otherwise it is reduced regularly: by smaller signatures, and at the top also by an equal one whose ratio differs.
     - A reduction to zero records a syzygy.
   - **Only minimal syzygy signatures are kept.** Keeping all of them made Cyclic-7 take 7.1 s; keeping the minimal ones, 0.35 s.
   - **One reduction at a time** (decision 84): hashed accumulator, binary heap.
   - **The run's recipe** lists each candidate reduced and what it became.
   - **Faithful to the paper:** Cyclic-7 processes exactly the 974 candidates of Gao–Volny–Wang's Table 3.2 for g2.
3. **The cover certificate over ℚ** (`systems/cover.rs`, `rebuild`).
   - **The recipe is followed with exact integer arithmetic.**
     - Reductions are fraction-free.
     - lc(u) is tracked as a rational, and the common content is divided out every four scalings.
     - A step the recipe calls a syzygy must reduce to zero.
   - **Principal syzygies** come from exact leading data.
   - **Then Theorem 2.3(c) is checked on every J-pair,** with every Eᵢ required to be spanned.
   - **Soundness does not depend on the recipe:** a wrong recipe fails here, or certifies the true basis.
4. **The certified exact basis** (decision 86; `reduced_over_q`, `certified_basis`).
   - **The reduction:** the certified minimal basis has each tail reduced by the elements already reduced, in increasing leading monomial, then made monic.
   - **The result is the ideal's reduced basis,** the one Buchberger's algorithm returns: on the suite, on 2,996 then 20,000 random systems, and in the unit tests.
   - **Retries:** up to three permissible primes, then Buchberger.
5. **Wiring.**
   - **Solver** (`polynomial.rs`): its grevlex bases come from `certified_basis`, with Buchberger only when no prime certifies. The recipe of the system the verifier checks travels in `SystemClaims`, then in `ProofLog::recipe` (in memory only).
   - **Verifier** (`verify_nonlinear.rs`):
     - **With a recipe:** it rebuilds and reduces, in place of the tracked cofactors and Buchberger's criterion.
     - **Without one:** the tracked path, unchanged.
   - **Downstream:** step 2's machinery runs unchanged, eliminants by membership included.

## The route that was built and replaced (decision 86)

Commit 32/n built the design as approved:
- **The solver** used the modular basis only.
- **The count** came from the homogenized check (item 2a; sound for any prime, by rank semicontinuity of the homogenized Macaulay matrices) or from the cover certificate.
- **Eliminants** were proven by substitution reduced modulo f.

**Measured on six targets:**
- Boon and Heart solved, in about 0.1 s each.
- Eco-8, D1 and Cyclic-6 stopped while proving eliminants (77–100% of their work).
- ipp stopped in the route itself.

Without the exact basis there are no exact multiplication matrices. Substituting the representation into a degree-D eliminant then grows the coefficients at every Horner step, at O(δ·D²) products of growing size. The rebuild over ℚ, reduced, turned out nearly free and identical to Buchberger's basis. So the user chose the certified exact basis, and the route, the homogenized check and the substitution were removed (33/n).

## Experiments

| Change | Rebuild work (Katsura-8 in the suite's variable order; Cyclic-7) | Kept |
| --- | --- | --- |
| Full regular reduction, as built | 7.4·10⁹; 4.8·10⁹ | baseline |
| Top-reduction only, tails left | Katsura-8 4.9·10¹⁰ | no |
| Smallest reducer by coefficient size | 7.1·10⁹; 4.2·10⁹ | no (5–10%) |
| Content divided out every 1 / 2 / 4 / 8 / 16 scalings | 3.0 / 2.3 / **2.0** / 2.1 / 2.6 ·10⁹; 1.9 / 1.6 / **1.5** / 1.7 / 2.1 ·10⁹ | every 4 |

The suite lists Katsura's variables in reverse of the usual order. That makes its basis over ℚ about 13 times costlier than the usual order's (Katsura-7: 1.35·10⁸ units against 1.0·10⁷), since the final coefficients double in length.

## Measured (the final code, 35/n)

| Case | Step 2 | Step 3 | What stops it |
| --- | --- | --- | --- |
| katsura-3 | solved, 1.7·10⁶, 0.1 s | solved, 1.6·10⁶, 0.1 s | — |
| katsura-4 | solved, 1.3·10⁷, 0.7 s | solved, 1.0·10⁷, 0.4 s | — |
| katsura-5 | node limit, 2.0·10⁸, 5.2 s | node limit, 1.4·10⁸, 1.2 s | answer size (decision 83) |
| katsura-6 | node limit, 8.6·10⁹, 132.1 s | node limit, 4.7·10⁹, 11.9 s | answer size (decision 83) |
| katsura-7 | stopped (basis 68%) | stopped, 2.0·10¹⁰, 25.7 s | real-root isolation: `zd_roots` 87% |
| katsura-8 | cut at 3 min (basis) | stopped, 2.0·10¹⁰, 161.8 s | step 2's representation at D = 256: `zd_modular` 74%, rebuild 26% |
| cyclic-4 | refused | refused | positive dimension (step 4) |
| cyclic-5 | solved, 1.0·10⁸, 0.8 s | solved, 9.5·10⁷, 0.3 s | — |
| cyclic-6 | stopped (basis) | **solved, 24 points, 8.9·10⁹, 5.0 s** | — (substitution 98%) |
| cyclic-7 | cut at 3 min (basis) | stopped, 2.0·10¹⁰, 136.4 s | step 2's representation at D = 924: `zd_modular` 91% |
| eco-5 | solved, 1.7·10⁶, 0.1 s | solved, 9.9·10⁵, 0.05 s | — |
| eco-6 | solved, 1.0·10⁷, 0.5 s | solved, 4.3·10⁶, 0.2 s | — |
| eco-7 | solved, 2.9·10⁸, 13.8 s | solved, 3.5·10⁷, 0.9 s | — |
| eco-8 | cut at 3 min (cofactors) | **solved, 8 points, 3.2·10⁸, 4.4 s** | — |
| noon-3 | solved, 2.2·10⁶, 0.1 s | solved, 2.1·10⁶, 0.1 s | — |
| noon-4 | solved, 9.6·10⁷, 1.0 s | solved, 8.9·10⁷, 0.6 s | — |
| noon-5 | solved, 9.7·10⁹, 30.5 s | solved, 9.3·10⁹, 10.6 s | — |
| reimer-3 | solved, 2.5·10⁶, 0.1 s | solved, 1.9·10⁶, 0.1 s | — |
| reimer-4 | solved, 1.9·10⁸, 6.2 s | solved, 6.7·10⁷, 0.6 s | — |
| reimer-5 | stopped (isolation) | stopped, 2.0·10¹⁰, 27.7 s | real-root isolation: `zd_roots` 78% |
| chandra-4 | solved, 7.1·10⁶, 0.3 s | solved, 7.0·10⁶, 0.2 s | — |
| chandra-5 | node limit, 2.9·10⁷, 0.4 s | node limit, 2.7·10⁷, 0.3 s | answer size (decision 83) |
| chandra-6 | node limit, 1.1·10⁹, 4.4 s | node limit, 1.0·10⁹, 2.4 s | answer size (decision 83) |
| chandra-7 | stopped (isolation) | stopped, 2.0·10¹⁰, 18.8 s | real-root isolation: eliminant roots 51%, `zd_roots` 45% |
| boon | solved, 8.9·10⁷, 4.0 s | solved, 3.2·10⁶, 0.1 s | — |
| heart | solved, 8.9·10⁸, 11.3 s | solved, 5.0·10⁶, 0.1 s | — |
| ipp | stopped (basis) | stopped, 2.0·10¹⁰, 7.7 s | the rebuild over ℚ: 1.5·10¹¹ needed (measured with the limit raised) |
| d1 | stopped (basis 59%) | **node limit, 1.4·10¹⁰, 15.0 s** | answer size (decision 83) |
| bacillus | stopped (isolation) | stopped, 2.0·10¹⁰, 21.3 s | real-root isolation: eliminant roots 89% |
| the 8 "-c" cases | solved | solved, each faster (heart-c 10.9 s → 0.1 s, boon-c 4.1 s → 0.1 s) | — |

**In all:**
- **24 solved** (was 22): Cyclic-6 and Eco-8 are new.
- **5 verified but over the 10,000-node answer limit** (was 4): D1 joins.
- **4 stopped in real-root isolation** (Katsura-7 joins Reimer-5, Chandra-7 and Bacillus): the new step 5.
- **2 stopped in step 2's representation at large D** (Katsura-8, Cyclic-7). Their answers would also exceed the node limit (84 and 56 real points).
- **1 stopped in the rebuild over ℚ** (ipp): intermediate coefficient swell. The final reduced basis costs only 3·10⁸ to reduce.
- **1 refused** (Cyclic-4, step 4).

**Every solved case's point count is the earlier runs' and the published one.**

## Checks

- `cargo test -p rezanova-equation --lib systems`: 53 passed. New tests:
  - **monomial:** packing, order and divisibility against the vector definitions, overflow refused;
  - **signature basis:** Katsura-3, Cyclic-4, an overdetermined, a redundant and an inconsistent system, each equal to the reduced basis over ℚ modulo two primes, with the run's own cover check; a prime dividing a leading coefficient is refused;
  - **cover certificate:**
    - honest recipes certify the true basis (fractions included);
    - tampered recipes fail or still certify the true basis (a step dropped, an element called a syzygy, an input left out, a missing element, a malformed monomial, shifted multipliers, another system's recipe);
    - the certified basis equals Buchberger's;
    - three random systems where a cancelling principal syzygy would mislead;
  - **wiring:** the verifier follows the solver's recipe and refuses tampered ones; with no recipe, the tracked path still verifies.
- `cargo fmt --check`, and clippy with and without `profile`: clean.
- **Random systems:** 20,000 random systems (2–3 variables, 2–4 equations, degree ≤ 3, coefficients in [−3, 3]) all certified, each basis equal to Buchberger's.
- **Fourteen planted bugs; eleven caught.**
  - **Caught:**
    - M1: the cover test's < as ≤;
    - M3: a cancelling principal syzygy kept (caught after the random systems were added);
    - M6: a syzygy step that does not reduce to zero accepted;
    - M7: inputs' signatures not required;
    - M8: the cover check removed;
    - M9: the reduction over ℚ skipped;
    - M10: divisibility without guards;
    - M11: the verifier ignoring the recipe;
    - M12: non-regular reductions modulo p;
    - M13: non-regular reductions over ℚ;
    - M14: a vanishing leading coefficient modulo p accepted (caught after a two-term test was added).
  - **Survived:**
    - **M4,** the ratio check dropped from equal-signature reductions modulo p: the modular run decides nothing, and a wrong run only fails over ℚ.
    - **M2,** equal-signature J-pairs skipped. They occur (300 over the 20,000 random systems), but a strong basis always covers them, so the check can fail only on an incomplete basis no tested system produced.
    - **M5,** the nonzero lc(u) check dropped from equal-signature reductions over ℚ. That path never fired in the 20,000 random systems.
- **Vectors lane** (`--profile vectors --lib --test vectors --test benchmark -- --ignored --skip slow_`):
  - 12 of 12 under 64-bit digits (vectors 154 s) and under 32-bit digits (163 s);
  - pins byte-identical, so no recorded vector's output or work moved.
- **`npm run test:equation-benchmark`:** 363 cases valid; plain and SIMD WebAssembly 0 of 278 differ from the pinned grades.
- **Playwright** for Cyclic-6 and Eco-8 on the Equation page: due before the pull request.

## Next

**The walls left are:**
- **real-root isolation** (step 5, decision 82: Katsura-7, Reimer-5, Chandra-7, Bacillus);
- **answer size** (decision 83: five cases);
- **positive dimension** (step 4: Cyclic-4);
- **step 2's representation at D in the hundreds** (Katsura-8, Cyclic-7);
- **intermediate swell over ℚ** in ipp's rebuild.

Steps 4 and 5 each begin with reading, and the user decides before either is built.
