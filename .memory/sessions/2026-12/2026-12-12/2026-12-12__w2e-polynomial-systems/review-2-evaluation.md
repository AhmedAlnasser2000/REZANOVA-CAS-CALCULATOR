# W2e: evaluation of Gemini's second review (the progress handoff)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-13. The user brought Gemini's review of `docs/architecture/equation/w2e-progress-handoff.md` ("see gemeni reply"). It is kept verbatim as `gemini-review-2.md`.

**How it was checked:**
- **In Singular 4.3.2**, a cross-check tool only: every computable claim. The programs are `raw/review-2-probes.sing` and `raw/review-2-probes-saturation.sing`.
- **Against our code:** `systems/modular_rur.rs`, `systems/zero_dim.rs`, `algebraic/real_roots.rs` and `representation/root_identity.rs`.
- **By reasoning:** the soundness arguments, step by step.
- **Not checked:** claims resting on the unread sources it names. Sagraloff–Mehlhorn 2016, Rouillier–Zimmermann 2004, Arnold 2003, Chen et al. 2013, Kapur–Sun–Wang 2010 and F4SAT (arXiv:2202.13387) are unread. Two of its citations could not be confirmed at all: "arXiv:2506.04436" and Demin–Ovchinnikov–Rouillier "arXiv:2504.17268".

**Overall:**
- **It is right on every computable point.** The handoff had a factual error: the lex basis it gave for xz = y, y² = z was the saturation's. And §6.4's text never said how R is checked.
- **Its two "counterexamples" to §6.2 are real.** One of them is a wording error in the handoff rather than a broken design.
- **Its zero-dimensional points are confirmed in the code,** and one is larger than it says. Over ℝ we isolate every complex root of f, not only of the eliminants.

## Step 4 (Q1–Q5)

### Confirmed, no decision needed

1. **R was never checked against I and h (review Q4).**
   - The handoff's §6.4 lists no check on R. As written, a producer could claim R = ⟨1⟩ (losing solutions) or R = ⟨0⟩ (adding all of ℂⁿ).
   - The working plan had "R = I + ⟨h⟩, rebuilt by the verifier", but neither the spec nor the handoff said it.
   - **Fix:** the verifier builds R's inputs itself (I's generators and h) and certifies R's basis from its recipe. That proves R = I + ⟨h⟩ exactly. It implements decision 88; it does not change it.
2. **The handoff's lex basis for xz = y, y² = z was wrong** (Singular).
   - The basis is {y² − z, xz − y}. The x-axis (x, 0, 0) satisfies both, and xy − 1 = −1 there.
   - {y² − z, xz − y, xy − 1} is the saturation I : z^∞, the curve (1/y, y, y²). The rest I + ⟨z⟩ = ⟨y, z⟩ is the x-axis.
   - Singular's minimal primes agree: ⟨x²z − 1, y − xz⟩ and ⟨y, z⟩.
3. **"Lowest variable" should read "main variable":** the variable highest in lex that the polynomial involves. Our code's `lowest` is the lowest index, which is the same thing, so this is wording only.
4. **Termination and hidden components** (review Q1): the argument holds.
   - U is independent, so I ∩ ℚ[U] = {0}, and no power of a non-constant h ∈ ℚ[U] lies in I. So I ⊊ I + ⟨h⟩, and the recursion is a strictly ascending chain of ideals, which ends.
   - dim R may equal dim I, as Kredel–Weispfenning's Example 2.7 shows, so termination rests on the chain, not on the dimension.
5. **No bound on k and no check on h are needed** (review Q4). I ⊆ J, I ⊆ R ⊆ I + ⟨h⟩ and h^k·J ⊆ I prove V(I) = V(J) ∪ V(R) for any h and k.
6. **A cheaper certificate for J ⊆ I : h^∞** (review Q4, option 2).
   - The verifier builds the inputs I ∪ {1 − t·h} itself and certifies the elimination basis from its recipe. Then its t-free elements generate exactly (I + ⟨1 − th⟩) ∩ ℚ[X] = I : h^∞.
   - So J = I : h^∞ is proven with no h^k·g reductions, and I ⊆ J follows.
   - Its option 1 (r_j = NF_I(h·r_{j−1})) is also correct, if any J is ever computed another way.
   - This changes the mechanism of decision 88 (which named the h^k·g reductions), so it is put to the user.

### Confirmed, for the user to decide

7. **The choice of U matters a great deal** (review Q1; Singular).
   - The twisted cubic y = x², z = x³ in targets x, y, z, with U = {z} (latest first):
     - lex basis {x² − y, xy − z, xz − y², y³ − z²};
     - h = z, with the redundant point (0, 0, 0) split off;
     - x is a group of three equations, and y = z^(2/3).
   - With U = {x}: {y − x², z − x³}, and nothing to split.
   - **Today's route also refuses the twisted cubic** in that target order: x has three basis elements.
   - **Gemini's rule** prefers the U whose dependents have the smallest degrees in the inputs, ties going to the latest targets. A rule that only chooses the route is allowed (the answer is exact either way), but it changes which targets the answer shows as free.
8. **A dependent target can be free on a degenerate branch** (review Q3, counterexample 1). Example: J = ⟨x − y², zy − w⟩, prime (Singular: J : z^∞ = J).
   - On the branch z = w = 0, the gate says every y works.
   - **This is not a soundness break.** Today's route already makes a free last dependent a free parameter of its branch, so here the branch is {(y², y, 0, 0) : y free}. The composition must allow it for earlier dependents too. The handoff's phrase "in terms of U alone" was wrong.
   - **Gemini's alternative:** solve each piece only where h ≠ 0, the quasi-affine piece V(J) ∖ V(h). The pieces are then disjoint, and R covers h = 0.
     - **It costs answer shape.** Cyclic-4 over ℝ would read as the two curves for d ∉ {0, ±1}, plus four points listed separately. On the closures, the points are dropped by containment.
     - **It prunes degenerate branches early,** so the gate sees fewer cases.
9. **Groups of several equations in one target persist even when h = 1** (review Q3, counterexample 2; Singular).
   - The three lines (z, z, z), (2z, z, z) and (z, 2z, z) have the lex basis {y² − 3yz + 2z², xy − xz − yz + z², x² − 3xz + 2z²}. Every leading coefficient is 1, and x's group has two equations with y and z as parameters.
   - **Today's gate refuses such groups** with several parameters (checked: xy = 0 with xz = 0 for x).
   - **The options:**
     - a parametric gcd in the main variable by subresultant trees, built on the subresultants CAD already has;
     - Kapur–Sun–Wang's comprehensive Gröbner systems, from block-order bases we already certify (paper unread);
     - a typed refusal for now.
10. **Conditions after substitution should be decided algebraically, not on the radical text** (review Q3).
    - An equality is decided by its remainder modulo the defining polynomial. z − y² mod (y² − z) is 0.
    - A ≠ or a sign is decided by a resultant in the main variable, then signs on the cells.
    - Agreed in principle. The canonical form it names (regular semi-algebraic systems, Chen et al. 2013) is unread.
11. **Saturation alternatives** (review Q1): factor h and saturate by each factor in turn, using Bayer's trick when a factor is a variable, or F4SAT (unread). Cyclic-4's saturation by one extra variable took under a millisecond, so this waits for a case that measures slow.

### Over ℝ (review Q5)

- **Its list of what §6 decides without W3 is right:** finite leaves; one free target (the exact cells); and pieces where every group is one polynomial of odd degree whose leading coefficient divides h (by the intermediate value theorem, a real point exists wherever h ≠ 0).
- **A real witness point proves non-emptiness.** Only emptiness needs W3.
- **Its 2026 citation** (Berthomieu–Gillot–Safey El Din, real inequations) is unconfirmed.

## The zero-dimensional walls (Q6–Q7)

12. **Matching real points without isolating eliminants over ℂ (review Q6): confirmed, and exact.**
    - Each eliminant is already proven by membership, so χᵥ(gᵥ(τ)/g₁(τ)) = 0 at every real root τ of f. Descartes' test on the eliminant's factor over the coordinate's refined interval then identifies the root, with no other root isolated.
    - **Today, over ℝ,** `zero_dim_points` and `shape_points` isolate every eliminant over ℂ (`roots_of(…, Complex)`). That is 89% of Bacillus and 51% of Chandra-7.
    - **The points are the same,** so outputs are unchanged.
13. **Over ℝ we also isolate every complex root of f** (found here; the review did not see it). `roots_counted` factors f, then builds each factor's complete root catalog, complex roots included (`root_identity.rs`: "root catalog is incomplete" unless every root is listed). Only real roots are kept.
    - This is the likely bulk of Katsura-7's 87% and Reimer-5's 78% in `zd_roots`. It is not yet measured separately.
    - Real-only isolation would need the catalog to index real roots without the complex ones. That is shared machinery from Wave 0, so pins elsewhere may move.
14. **The Sturm cross-check is redundant mathematically** (review Q6): for a square-free f, Descartes' 0-or-1 test on a complete partition is already a proof.
    - Ours is defence in depth inherited from the TypeScript engine, used by every isolation, not only systems.
    - Its cost is not measured. Removing it moves work pins outside W2e.
15. **Factoring f before isolating** (review Q6): f's factorization is not needed for matching.
    - Our root catalog requires irreducible polynomials, and each coordinate's answer needs its eliminant's irreducible factor (decision 78).
    - Skipping the factorization of f is possible once matching no longer goes through τ's catalog. Not measured.
16. **ANewDsc with a deterministic admissible-point choice** (review Q6): plausible as step 5's technique. Kobel–Rouillier–Sagraloff (held) is read.
    - Sagraloff–Mehlhorn 2016 and Rouillier–Zimmermann 2004 must be brought.
    - Whether Algorithm 5 of Kobel–Rouillier–Sagraloff samples at random is to be checked in the copy we hold.
17. **A separate Krylov sequence per eliminant: confirmed in `modular_rur.rs`** (review Q7).
    - For each prime, f needs D products with M_t. Each of the `keep` eliminants needs 2D products with its own M_v, which is roughly 2·keep times f's work.
    - **Alternatives:** each eliminant from the representation modulo p, by power projection modulo f, or by a resultant interpolated at D + 1 points.
    - **Low value now:** Katsura-8 and Cyclic-7 would exceed the answer's node limit anyway (decision 83).
18. **Berthomieu–Neiger–Safey El Din (read) and block Wiedemann** (review Q7): both are new machinery (a polynomial-matrix Hermite form; block sequences). Not needed while decision 83 holds those cases.
19. **ipp by a homogenized certificate (Arnold), review Q7: the argument checks out.**
    - **The steps:**
      - homogenize the inputs (grevlex, x₀ last);
      - rebuild the homogeneous reduced basis G by CRT and rational reconstruction;
      - check over ℚ that G is a Gröbner basis (S-pairs) and that every homogenized input reduces to 0;
      - check at one prime that LT(G) = LT(G_p).
    - **Why it proves ⟨Fʰ⟩ = ⟨G⟩:** in each degree, dim⟨G⟩_d = dim⟨G_p⟩_d = dim⟨Fʰ_p⟩_d ≤ dim⟨Fʰ⟩_d ≤ dim⟨G⟩_d. A Macaulay matrix's rank modulo p never exceeds its rank over ℚ.
    - **Dehomogenizing** with x₀ last in grevlex keeps leading terms, so G at x₀ = 1 is a grevlex basis of I. This holds even when Fʰ is not saturated, and with solutions at infinity.
    - **The costs:** an S-pair check over ℚ on the final basis (Buchberger's criterion, which step 3 removed elsewhere), and a homogeneous basis that may be larger. A measurement on ipp comes first. Arnold 2003 is unread.
    - **Its "bonus" for lex and block bases** (check that each certified basis reduces the other to zero, plus a Gröbner check) is sound.

## The parameters gate's verifier (review Q8)

20. **"Specializing each case at a sample is not a proof of the parametric answer":** a fair point about machinery from Wave 0 (`parameters/verify.rs`), not W2e.
    - The gate's cells are invariant by construction, but the verifier does not re-prove that invariance; it re-decides the problem at samples.
    - Decision 91 makes step 4 lean on that verifier for every gated piece. This is recorded as an open question; a rebuilt parameters verifier belongs to a later wave unless the user wants it in W2e.

## Sources it asks for

- **For step 5:** Sagraloff–Mehlhorn 2016 and Rouillier–Zimmermann 2004 (and Becker–Sagraloff–Sharma–Yap 2018 for complex twins).
- **For step 4's groups:** Kapur–Sun–Wang, ISSAC 2010.
- **For ipp:** Arnold 2003.
- **For conditions:** Chen–Davenport–May–Moreno Maza–Xia–Xiao 2013.
- **Optional:** F4SAT (arXiv:2202.13387) for saturation.
