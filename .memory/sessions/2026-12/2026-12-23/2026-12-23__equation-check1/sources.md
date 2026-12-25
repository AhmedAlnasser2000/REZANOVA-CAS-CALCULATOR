# EQUATION-CHECK1: papers

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Checked on 2026-12-23 by opening each address from the session.

## Open here

| Paper | Address | For |
|---|---|---|
| Cruz-Filipe, Heule, Hunt, Kaufmann, Schneider-Kamp, Efficient Certified RAT Verification (LRAT) | [arXiv:1612.02353](https://arxiv.org/abs/1612.02353) | proofs with hints |
| Ábrahám, Davenport, England, Kremer, cylindrical algebraic coverings | [arXiv:2003.05633](https://arxiv.org/abs/2003.05633) | W3 |
| Nalbach, Ábrahám and others, levelwise single cells as a proof system | [arXiv:2212.09309](https://arxiv.org/abs/2212.09309) | W3 |
| McCallum, Parusiński, Paunescu, validity of Lazard's method | [arXiv:1607.00264](https://arxiv.org/abs/1607.00264) | our CAD |
| Košta, Sturm, virtual substitution for bounded degrees | [arXiv:1501.05826](https://arxiv.org/abs/1501.05826) | W3 |
| Magron, Safey El Din, Schweighofer, sums of squares in one variable | [arXiv:1706.03941](https://arxiv.org/abs/1706.03941) | later certificates |
| Le, Safey El Din, parametric systems through Hermite matrices | [arXiv:2011.14136](https://arxiv.org/abs/2011.14136) | W3 |

## Brought by the owner on 2026-12-23

The owner could not get "Certifying algorithms" and brought six papers instead. The PDFs are not in the repository. Read in the parts named here.

| Paper | Read | What it gives |
|---|---|---|
| Dolzmann, Sturm, Simplification of Quantifier-Free Formulae over Ordered Fields, J. Symbolic Comput. 24(2), 1997, 209–231 | all but the last examples | §6.3 suggests our prover's idea: factor every term, then distinguish the signs of the factors. Cheap rules held in reserve for Part 2: the order between p + c and p + d, a one-sign sum that is zero, conditions reduced by the case's equations. Its rules for merging and shortening conditions are for EQUATION-TIDY2 and simplifier tier S2 |
| Lazard, Rouillier, Solving parametric polynomial systems, J. Symbolic Comput. 42(6), 2007, 636–667 | pages 636–645 and 654–657 | Proposition 6: away from the critical values the number of real solutions is constant on each connected piece, and the solutions move without meeting. This is the ground of the one-letter proof (Part 3), and it led to the question behind Part 5. It says nothing about the critical values themselves, so they are tested on their own. W3: the discriminant variety |
| Kapur, Sun, Wang, A new algorithm for computing comprehensive Gröbner systems, ISSAC 2010, 29–36 | all | W3: Theorem 4.3 with Kalkbrener's lemma. The branches are disjoint and complete by construction, so the branch tree can serve as the proof that the cases cover everything. One of its tests uses random values; we would use exact tests only |
| Weispfenning, Quantifier Elimination for Real Algebra: the Cubic Case, ISSAC 1994 | all | W3: for a cubic, the signs of four expressions in the coefficients decide the pattern of its real roots, with no radicals. Not the 1997 quadratic paper we listed; it shows the same idea |
| Eifler, doctoral thesis on exact mixed-integer programming, 2025 | §2.4, §7.1–7.3 | In place of "Certifying algorithms", which it summarizes. W3: a certificate as a flat list of small steps, each with the hint that makes it easy to check; assumptions for a case, and one rule that joins the cases again once they are shown to cover everything; steps without a hint completed by a separate tool, whose failure can only lead to "not verified", never to a wrong claim |
| Reproducibility in Evolutionary Computation (ACM) | the beginning | about repeating experiments with search heuristics; not used |

## Not reachable from here, and not blocking

| Paper | Where | Why it does not open | For |
|---|---|---|---|
| McConnell, Mehlhorn, Näher, Schweitzer, Certifying algorithms, Computer Science Review 5(2), 2011, 119–161 | [doi:10.1016/j.cosrev.2010.09.009](https://doi.org/10.1016/j.cosrev.2010.09.009) | ScienceDirect's protection against automated readers (403) | no longer needed; Eifler's §2.4 covers what W3 needs |
| Weispfenning, Quantifier Elimination for Real Algebra: the Quadratic Case and Beyond, AAECC 8, 1997 | [doi:10.1007/s002000050055](https://doi.org/10.1007/s002000050055) | the session's network does not allow the site | W3, useful but replaceable by [arXiv:1501.05826](https://arxiv.org/abs/1501.05826) |
