# W2e step 4: the build plan (working notes)

[agent: claude | model: claude-opus-5-5 | agent_family: opus-5.5 | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: claude | recorded_by_agent_model: claude-opus-5-5 | recorded_by_agent_family: opus-5.5 | attribution_basis: live]

Spec §8.10 (approved, decision 90). This file holds the algorithm in detail, so the build can be resumed.

## Done

- **4a** (38/n–39/n): `TermOrder` (grevlex, lex, block) in `monomial.rs`, and `certified_basis_in` in `cover.rs`. Lex equals Buchberger's on 4,995 random systems, provided Buchberger's lex code gets inputs sorted in lex (it expects that).

## Decision 91 (2026-12-13) amends this plan

- **Each piece is written by the gated triangular route.** From the last dependent target back, that target's group of lex-basis elements goes to the parameters gate, with U and the later targets as parameters, and the values are substituted. Item 6's factoring is not built first.
- **Today's route runs first;** decompose runs only where it refuses.
- **The gate refuses some groups** (xy = 0 with xz = 0 for x, with y and z as parameters). The split usually removes them first (Kredel–Weispfenning's Example 1.4), and otherwise the piece is refused with the gate's reason.
- **The handoff** `docs/architecture/equation/w2e-progress-handoff.md` is out for review. The build continues, and the reply is evaluated before anything changes.

## Next: 4b–4c, `systems/decompose.rs`

`decompose(I)` returns pieces, each one of:
- **a finite leaf:** a zero-dimensional system, answered by steps 1–3's route;
- **a triangular piece:** U (the free targets), a certified lex basis with X∖U first and U last, in which each dependent but the last has one element linear in itself. Its formulas come from today's `triangular` logic over that basis, applied to a permuted target order.

### The algorithm

1. **Basis and dimension.**
   - G = the certified grevlex basis of I. If G = {1}, there are no pieces.
   - DIMREC (Kredel–Weispfenning §3) on G's leading monomials gives dim and the maximal sets.
   - dim 0: a finite leaf.
2. **U:** a maximal set of size dim, preferring the latest targets. Compare candidate sets by their sorted indices, reversed, lexicographically larger first.
3. **The cut.** π orders the variables X∖U (in target order), then U. L = the certified lex basis of π(I). Viewing each element of L in ℚ[U][X∖U], h = the product of the distinct non-constant leading coefficients in ℚ[U], made square-free.
4. **Saturation, J = I : h^∞.**
   - Certified lex basis of I + ⟨1 − t·h⟩ in variables (t, X∖U, U), with t first.
   - J's basis = the elements free of t.
   - If h is constant, J = I.
5. **The rest, R = I + ⟨h⟩:** decompose(R) recursively. It has lower dimension, or the same dimension with hidden components, which Kredel–Weispfenning's Example 2.7 shows can happen.
6. **Pieces of J until triangular** (superseded by decision 91: the gated route, no factoring first).
   - In J's lex basis over ℚ(U), find the first dependent (from the last) whose element is not linear in itself. For the last dependent, the parameters gate takes any degree.
   - Factor that element as a polynomial over ℚ[U] with W2c's factoring: g = c(U)·∏fᵢ.
   - **Split:** J + ⟨fᵢ⟩ for each i, and J + ⟨c⟩ when c is non-constant. Each gets a certified basis and recursion: a J + ⟨fᵢ⟩ of the same dimension goes back to 6, and J + ⟨c⟩ goes to the general decompose.
   - **Cyclic-4:** J's last dependent has z²w² − 1 = (zw − 1)(zw + 1), giving the two curves.
7. **Redundancy.**
   - Drop a piece P₂ when every generator of a piece P₁ of larger dimension reduces to zero by P₂'s basis (so V(P₂) ⊆ V(P₁)).
   - Drop a finite leaf's points when they satisfy P₁'s generators exactly; finite leaves are checked point by point.

### The certificate (decision 88)

**The tree of splits:**
- (I, h, J, R);
- (J, g = c·∏fᵢ, pieces J + ⟨fᵢ⟩, J + ⟨c⟩);
- drops.

**The verifier:**
- certifies every basis from its recipe (decision 85; recipes in all orders);
- **for a saturation split:**
  - I ⊆ J: each input reduces to zero by J's basis;
  - J ⊆ I : h^∞: h^k·gⱼ reduces to zero by I's basis for each generator gⱼ of J, with k recorded;
  - R = I + ⟨h⟩, rebuilt by the verifier;
- **for a factor split:** c·∏fᵢ − g = 0 exactly, with g ∈ J (in its basis); each piece is J + ⟨fᵢ⟩ or J + ⟨c⟩, built by the verifier;
- **for a drop:** the membership reductions;
- **for each triangular piece:** today's triangular formulas re-derived on its certified basis;
- **for finite leaves:** steps 1–3.

## Afterwards

4d (wiring into `polynomial.rs` in place of `triangular`'s refusal path, then the claim and the verifier), and 4e (tests: Cyclic-4, Kredel–Weispfenning's Examples 1.4 and 2.7, a curve with an isolated point, today's triangular unit cases unchanged; mutations; measurement; records).
