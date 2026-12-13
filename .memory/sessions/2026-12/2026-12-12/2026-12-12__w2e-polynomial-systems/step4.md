# W2e step 4: positive-dimensional systems (as built)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Spec §8.10–§8.13; decisions 87–96. Commits 37/n–47/n. The design, the two reviews and the readings it rests on:
- Kredel–Weispfenning (batch 11);
- Gianni–Trager–Zacharias (batch 2);
- Kapur–Sun–Wang (batch 12);
- Gemini's second review (`gemini-review-2.md`, `review-2-evaluation.md`).

## What runs, and when

**Today's triangular route runs first.** The decomposition runs only where that route refuses, so every answer today's route gives is unchanged.

## What was built

1. **Certified bases in any order** (4a, `monomial.rs`, `signature.rs`, `cover.rs`).
   - Grevlex, lex and block orders each compare by a key built from the packed word.
   - The signature run, the rebuild over ℚ, the cover check and the reduction take the order.
   - `cover::certify_recipe` rebuilds a basis in any order from a recipe, as the verifier does.
2. **Dimension and the free targets** (4b, `decompose.rs`).
   - **Dimension:** DIMREC over the certified grevlex basis's leading monomials, giving the maximal strongly independent sets.
   - **The free targets (decision 93):** the candidates of size dim I, lowest summed dependent degree first, then the latest targets. A candidate that grevlex does not show strongly is tested by its own lex basis, at most four times. This is how the twisted cubic gets x as its free target.
3. **The split** (4b, `decompose.rs`).
   - **h:** the distinct irreducible factors hᵢ of the lex basis's leading coefficients in ℚ[U], factored by W2c's capped factorizer. Without a factorization, the coefficient itself stands in.
   - **The piece:** J = I : h^∞, the t-free part of the certified basis of I + ⟨1 − t·∏hᵢ⟩ (decision 95), then J's certified lex basis.
4. **The walk** (4c, `positive.rs`).
   - **Each rest I + ⟨hᵢ⟩ is a new system:** unit, finite (steps 1–3), or split again.
   - **Each comprehensive step's degenerate system,** J ∪ {h}, is a new system too.
   - **The walk ends** because each new system strictly contains its parent. It stops at 64 parts.
5. **The gated route** (4c, `gated.rs`; decisions 91, 92).
   - **Each dependent target's group** goes through the parameters gate, with the later targets as parameters. A group with no later variable goes to the plain solver instead.
   - **Values are substituted back** into values and conditions, and both sides of a binary condition are substituted.
   - **A target that takes every value** becomes its branch's free parameter.
   - **Constant conditions are decided:** a true one is dropped, and a false one removes its branch.
6. **Comprehensive steps** (4c, `comprehensive.rs`; §8.13, decisions 94, 96).
   - **The block basis:** a crowded target's group together with every later element gets a certified basis, with the target above the later variables.
   - **G_m,** the element of least degree in the target, replaces the group wherever its leading coefficient h ≠ 0. h ≠ 0 goes to the gate as a condition.
   - **A non-constant h** adds the degenerate system J ∪ {h}, and its piece absorbs no drops.
7. **Drops** (`positive.rs`, decision 92). A part goes when every generator of a closed piece lies in its radical: one certified basis of the part's inputs with 1 − y·g, which must be {1}.
8. **The split certificate** (4d, `verify_split.rs`; decisions 88, 95). The solver's walk travels as `SplitClaim` in `ProofLog::split`, in memory only. The verifier replays it on inputs it builds itself:
   - each elimination basis, J's lex basis and each comprehensive step are certified from their recipes;
   - each rest is I ∪ {hᵢ}, and each degenerate system is J ∪ {h};
   - a unit system's basis must be {1};
   - each dropped part must lie in a kept closed piece;
   - the answer must equal the one the certified parts give;
   - every piece with rational values must satisfy the equations identically.

## Results

**The stress suite:** Cyclic-4 (`w2e-cyclic-4`, over ℝ) is solved, two curves, with 2.4·10⁵ work units in milliseconds. It was refused at the baseline and at every step until now. No other suite case is positive-dimensional.

**Unit cases** (`positive_tests.rs`, `decompose_tests.rs`), each solved and verified:

| System | Answer |
| --- | --- |
| Cyclic-4, over ℝ and ℂ | two curves |
| xz = y, y² = z | the x-axis ∪ (1/y, y, y²) with y ≠ 0 |
| Kredel–Weispfenning's Example 1.4, xy = xz = 0 | the plane x = 0 ∪ the line y = z = 0 |
| The circle at two heights, over ℝ and ℂ | four pieces |
| x² = y² = ½, z free | four lines |
| The twisted cubic | (x, x², x³) |
| xy = 0 with x ≠ 1 | the exclusion on each piece |
| The three lines | (z, 2z, z) with z ≠ 0, (2z, z, z), (z, z, z) |
| The twisted cubic with the isolated point (1, 0, 0) | {(1, 0, 0), (1, 1, 1)} ∪ (x, x², x³) |

Kredel–Weispfenning's Example 2.7 is solved by today's route, unchanged.

**Refused by the verifier:** eleven tampered claims, a stray point, and a finite part hidden from the claim and the answer together (claimed dropped, or claimed inconsistent).
- a factor left out;
- the elimination or lex recipe dropped;
- a finite rest claimed inconsistent;
- a node missing, or one extra;
- an order that is not a permutation;
- a drop outside every piece, or of a part that does not exist;
- a comprehensive recipe dropped, or a step claimed for another target.

## Checks

- **`cargo test --lib systems`:** 70 passed. The 13 new ones are 5 in `decompose_tests.rs` and 8 in `positive_tests.rs`.
- **`cargo fmt --check`**, and clippy with and without `profile`: clean.
- **Vectors lane** (`--profile vectors --lib --test vectors --test benchmark -- --ignored --skip slow_`): 12 of 12 under 64-bit digits (vectors 147 s) and under 32-bit digits (`--features limb32`, 154 s). The pins are byte-identical.
- **`npm run test:equation-benchmark`:** 363 cases valid; plain and SIMD WebAssembly each 0 of 278 differ from the pinned grades.

## Planted bugs

Fourteen were planted (`raw/step4-mutations.txt`), and thirteen were caught.

**Caught:**
- **M1, any drop accepted,** and **M2, the unit check skipped.** At first both survived: every tampered claim also left the answer inconsistent, so the final comparison caught it anyway. They were caught once a test hid a finite part from the claim and the answer together.
- **M3:** the answer comparison skipped.
- **M4:** drops into pieces with holes.
- **M5:** the comprehensive step taking the largest degree.
- **M6:** the gate not told h ≠ 0.
- **M7:** ties going to the earliest targets.
- **M8:** only grevlex-strong sets considered.
- **M9:** radical membership always true.
- **M10:** false constant conditions kept.
- **M12:** a factor left out of h.
- **M13:** the verifier pushing rests in another order.
- **M14:** the elimination basis without the t-free filter.

**Survived:** M11, the soundness identity skipped. It sits behind the answer comparison: it can only catch a wrong piece the verifier's own re-run of the gated route also produced. It stays as defence in depth.

## Known limits

- **A finite part only partly on a piece keeps all its points,** such as (1, 1, 1) on the twisted cubic beside (1, 0, 0). The union is exact but repeats them. Dropping single points needs exact evaluation at algebraic points, or one more exclusion system per piece.
- **Values are not simplified:** z⁻¹·z² stays as it is. This is for W5's simplifier (SIMPLIFY-DESIGN1).
- **Radical values and conditions are exact but untidy,** for example ½·√(−4(y² − 1)) with −1 ≤ y ≤ 1.
- **The parameters gate's verifier** specializes each case at samples, which is Wave 0 machinery. Gemini's second review (Q8) asks for a stronger proof there; it is recorded as an open question.
- **Over ℝ, a gate that cannot decide** gives a typed refusal (decision 75).
