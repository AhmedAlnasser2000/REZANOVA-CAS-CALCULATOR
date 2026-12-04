# PORT2 G2b: the Laurent part through the Risch equation, and the candidate (results)

Built on 2026-12-04 in `crates/rezanova-integration`, directly after G2a by the owner's two-gate plan. Reported with its gains before the commit, and committed with the owner's OK.

## What G2b contains

- **`rde`:** the rational Risch equation y′ + a·y = b over Q(x) (port of `rational-rde`, `rde-algebra`, `rde-denominator` and `rde-polynomial`), step for step:
  - clearing the denominators and making the triple primitive;
  - the universal denominator from the square-free blocks and the Hasse derivatives;
  - the polynomial equation and the degree bound (forcing degree, nonnegative integer root of the leading terms);
  - the linear system, solved by PORT1's Gauss–Jordan elimination.

  The resonance branch (a simple pole of a) is refused as a bug: G0 proved it unreachable on the exponential path, where a = k·g′.
- **`exp_sum`:** the Laurent part (port of `extractExponentialLaurent` and `exponential-sum-*`):
  - extraction of the terms c_k·t^k, k ≠ 0, with the arguments k·g;
  - grouping equal arguments, a zero argument joining the rational part;
  - the components admitted by G1's `build_exponential` (named `h`) and sorted by exponent;
  - one Risch equation per component, stopping at the first without a rational solution;
  - the rational part through PORT1's `rational_candidate`.
- **`exp_decision`:** the candidate (port of `produceExponentialRationalCandidateWithin`):
  - the residues' logarithms differentiated by the trace of w·D(S)/S in Q(x)(t)[z]/(q);
  - the Laurent remainder, laurent + residual − D(logs);
  - the two obstructions in TypeScript's order (nonconstant residue, then Laurent);
  - the elementary answer: Hermite's field part + the rational part's + Σ y_k·t^k, with the residue terms and then the rational part's terms embedded in Q(x)(t);
  - TypeScript's conditions (construction, outer denominators without the power of t, every coefficient's denominator, log norms), in TypeScript's paths and order.
- **G2a's `log_term`** now takes the weight as an input, since the embedded rational terms carry their own weights.

## Vectors

`vectors-exp-g2.ts` now writes, after G2a's fields (unchanged byte for byte):
- the kind and obstruction;
- the Laurent remainder, its rational part and terms;
- each Risch equation in component order: group, exponent, denominator bound, degree bound, and the solution or `none`;
- the field part and every log term when elementary;
- the conditions.

On the corpus: 51 elementary, 24 nonconstant-residue and 5 Laurent proofs, exactly G0's measured outcomes.

## Results

- **Parity:** all 80 vectors match TypeScript byte for byte, natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly harness builds.
- **Laws on the corpus:**
  - every elementary candidate differentiates back to its integrand;
  - every Risch solution satisfies its equation, and only the last equation of a Laurent proof is unsolved;
  - every remainder equals laurent + residual − D(logs).
- **Unit tests:** known Risch solutions, an equation without a rational solution, the refused resonance branch, budget stops; the sum's grouping branches that the corpus never reaches (equal arguments, a zero argument, a constant argument refused, stopping at the first unsolved component).
- **Stop sweeps:** the candidate (elementary and Laurent) and the Risch equation.
- **Speed (the whole decision, best of three warm runs per case):** TypeScript 7,770 ms, Rust 65 ms on the 80 cases, 119× overall and 56× at the per-case median (14× to 335×):
  - elementary answers (51): 83×;
  - nonconstant-residue proofs (24): 173×;
  - Laurent proofs (5): 90×.

  TypeScript's producer also runs some self-checks inside (the sum's and each Risch equation's verification, PORT1's rational check). Rust adds its checks in G3, so part of this gap is work Rust has not done yet.
