# W3 · sources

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

## In hand from earlier gates

Lazard and Rouillier 2007; Kapur, Sun and Wang 2010 and 2013; Weispfenning 1994 (cubic case); Dolzmann and Sturm 1997; McCallum, Parusiński and Paunescu 2019; Davenport, Nair, Sankaran and Uncu 2023; Rouillier, Roy and Safey El Din 2000; Safey El Din and Schost 2003; Chen and Moreno Maza 2012; Basu's survey 2014; Eifler 2025.

## Opened from arXiv for W3 (abstracts and the parts used in the handoff; to be read fully with their gate)

| Paper | Address | Part |
| --- | --- | --- |
| Corniquel, Solving parametric polynomial systems using Generic Rational Univariate Representation, 2026 | arXiv:2602.06817 | A |
| Le, Safey El Din, Solving parametric systems of polynomial equations over the reals through Hermite matrices, 2022 | arXiv:2011.14136 | A |
| Gaillard, Safey El Din, Solving parameter-dependent semi-algebraic systems, 2024 | arXiv:2402.07782 | A |
| Davenport, Tonks, Uncu, A Poly-algorithmic Approach to Quantifier Elimination, 2023 | arXiv:2302.06814 | C |
| Nalbach, Kremer, Extensions of the Cylindrical Algebraic Covering Method for Quantifiers, 2025 | arXiv:2411.03070 | C |
| Nalbach, Ábrahám, A Variant of Non-uniform CAD for Real Quantifier Elimination, 2025 | arXiv:2508.00505 | C |
| Nalbach and others, Levelwise construction of a single cylindrical algebraic cell | arXiv:2212.09309 | C |
| Košta, Sturm, Better Answers to Real Questions | arXiv:1501.05098 | C |
| Scharager and others, Verified Quadratic Virtual Substitution for Real Arithmetic | arXiv:2105.14183 | C, D |

## Brought by the owner on 2026-12-24, and read

| Paper | Read | What it gives W3 |
| --- | --- | --- |
| Hong, Simple solution formula construction in cylindrical algebraic decomposition based quantifier elimination, ISSAC 1992 | all but the printed long formulas | Conditions as signs of projection polynomials, kept few by three-valued logic minimization. 5 conditions in place of 401 for the quartic problem. Can fail when two different cells have the same signs |
| Brown, Solution Formula Construction for Truth Invariant CAD's, thesis, 1999 | §1.5–1.6, §2.3, §4.1–4.2 and 4.6, §5.2–5.3, §7.2, §7.5.2 | When the signs are not enough: derivatives of the few polynomials in conflict, one at a time (chapter 4). A fast choice by covering, one cell at a time (§5.2). Shared conditions written once (§5.3). Numbered roots as conditions, always possible (chapter 7). The quartic problem is not definable by McCallum's smaller projection |
| Yang, Xia, Real Solution Classification for Parametric Semi-Algebraic Systems, 2005 | all | Border polynomial (Theorem 6), and a larger set whose signs always give the number of solutions away from the boundary (Theorem 9). On the boundary: add it as an equation and repeat. A test problem where the border polynomial alone is not enough |
| Chen, Golubitsky, Lemaire, Moreno Maza, Pan, Comprehensive Triangular Decomposition, 2007 | the talk's slides (the file is the talk, not the paper) | A complete division of the letters, over an algebraically closed field. Making the parts disjoint is the expensive step. Three small test systems |

Their problems were run through today's solver (`measurement.md`), and three published answers were tested with exact arithmetic at 4,000 points each: no difference.

## Not reachable from here; the owner offered to bring them (2026-12-24)

This session's network does not allow these sites, and ScienceDirect refuses automated readers.

| Paper | Where | For |
| --- | --- | --- |
| McCallum, Weispfenning, Deciding polynomial-transcendental problems, J. Symbolic Comput. 47, 2012, 16–31 | ScienceDirect | B, later |
| Weispfenning, Quantifier Elimination for Real Algebra: the Quadratic Case and Beyond, AAECC 8, 1997 | Springer | C, later |
| Košta, New Concepts for Real Quantifier Elimination by Virtual Substitution, thesis | Saarland University | C, later |
| McCallum, On Propagation of Equational Constraints in CAD-Based Quantifier Elimination, ISSAC 2001 | ACM | C, later |
| Nair, Curtains in Cylindrical Algebraic Decomposition, thesis, 2021 | people.bath.ac.uk/masjhd/Nair2021b.pdf | C, later |
| Aubry, Rouillier, Safey El Din, Real solving for positive dimensional systems, J. Symbolic Comput. 34, 2002 | ScienceDirect | D, later |
