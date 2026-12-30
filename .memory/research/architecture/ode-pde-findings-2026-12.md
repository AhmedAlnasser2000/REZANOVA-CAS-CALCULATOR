# ODEs and PDEs: findings for Equation's Phase 3 (December 2026)

Written after the owner's discussion with the Equation session on 2026-12-29 and 2026-12-30. The plan itself is in the [Equation roadmap](../../../docs/architecture/equation/equation-reconstruction-roadmap.md) (DE1 to DE5).

**Provenance.** Abstracts read on arXiv are marked **A**. The rest is known from search excerpts only (**E**) or from general knowledge (**K**). No paper was read in full, and no system was run. Each part's design reads its papers first.

## 1. Methods by part

| Part | Method | What it gives | Source |
| --- | --- | --- | --- |
| DE1 | Kovacic; Singer; van Hoeij, Ragot, Ulmer and Weil | Liouvillian solutions: complete and practical for order 2, a practical method for order 3 and higher; Singer's general procedure is not practical | E |
| DE1 | Hrushovski's algorithm, Feng's version | The differential Galois group of any linear ODE; still very hard to run | A: arXiv 1312.5029 |
| DE1 | Chyzak, Goyer and Mezzarobba, 2022 | Factoring when every singular point is regular (Fuchsian) | A: arXiv 2205.08991 |
| DE1 | Imamoglu and van Hoeij | Hypergeometric solutions of order 2; its author calls the methods heuristic; in Maple since 2020 | E: arXiv 1606.01576 |
| DE1 | Barkatou, ISOLDE | Systems: formal solutions and the exponential part around singular points | E |
| DE2 | Thomas decomposition: Bächler, Gerdt, Lange-Hegermann and Robertz | Splits a system of equations and ≠ rows, ODE or PDE, into separate simple cases that share no solution; correctness and termination proven | A: arXiv 1108.0817 |
| DE2 | Vo, Grasegger and Winkler | Decides whether a first-order algebraic ODE has a rational general solution with a rational constant | E: J. Symbolic Computation, S0747717117300639 |
| DE2 | Cano, Falkensteiner and Sendra | Every Puiseux-series solution of F(y, y′) = 0 converges, and an algorithm describes them all | A: arXiv 1908.09196 |
| DE2 | Chèze and Combot | Rational, Darbouxian, Liouvillian and Riccati first integrals of a planar polynomial field, up to a given degree | A: arXiv 1710.08225 |
| DE2 | Lyakhov, Gerdt and Michels | Decides whether an ODE becomes linear by a change of variables, and gives the equations of that change | A: arXiv 1702.03829 |
| DE2 | Cheb-Terrab and Roche | Classes of Abel equations; integrating factors and symmetries for order 2 | E: arXiv nlin/0404020 |
| DE3 | Interval Taylor steps (VNODE-LP, CAPD), Taylor models (COSY, INTLAB), radii polynomials (Lessard and others) | Proven values for starting-value and boundary problems | E |
| DE3 | Guaranteed eigenvalue bounds | Lower and upper bounds for eigenvalues of differential operators | E: arXiv 2512.23182 |
| DE4 | Platzer and Tan | A complete set of rules for invariants of polynomial ODEs: whether a region is never left is provable or disprovable without solving | A: arXiv 1802.01226; J. ACM 67(1), 2020 |
| DE5 | Ait El Manssour, Härkönen and Sturmfels, on Ehrenpreis and Palamodov | All solutions of a homogeneous linear PDE system with constant coefficients | A: arXiv 2104.10146 |
| DE5 | D-modules (Saito, Sturmfels and Takayama; Macaulay2) | Rational, polynomial and series solutions of holonomic linear PDE systems | E: arXiv 2303.11105 |
| DE5 | Fokas's unified transform | Linear evolution PDEs with boundary conditions, by one procedure | E |

## 2. What cannot be done

- Denef and Lipshitz (1984), through Singer's survey (E): whether a system of polynomial ODEs has formal power-series solutions is decidable; whether it has a **convergent** one is not. For PDEs, even power-series solutions are undecidable.
- Reachability for polynomial ODEs, "does this solution ever arrive there", has no general algorithm (K). So DE4 decides a given region and searches for others.

## 3. Where other systems stand

- **ODE counts by Nasser Abbasi** (E, February 2024, about 12,300 textbook ODEs): Maple 2024 solved 94.7%, Mathematica 14 solved 93.3%. The answers were not checked. A later run, of October 2025, names Maple 2025.1, Mathematica 14.3 and SymPy 1.14; its figures were not seen.
- **Mathematica 15** (E, June 2026) uses a neural network inside `DSolve`.
- **Large polynomial systems:** msolve solved Katsura-14 (8,192 solutions) in about 15 days, where Maple and Magma had not finished after six months (E, arXiv 2104.03572, 2021). Our largest is Katsura-7 (128 solutions, 73 s, `docs/architecture/equation/w2-spec.md`).
- **No percentages were found for PDEs.**

## 4. Why a plan of this size

- Linear ODEs have published methods we can match.
- Nonlinear ones have no single method. Systems win there by the number of families they know, and Phase 2 planned only a few.
- We give complete answers only, so y′ = y^(2/3) needs y = 0 and the joined curves beside y = ((x + C)/3)³.
- Most PDE problems need boundary and eigenvalue problems first, which no plan held.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- attribution_basis: live
