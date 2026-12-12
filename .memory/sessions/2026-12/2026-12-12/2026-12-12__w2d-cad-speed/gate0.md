# W2d Gate 0: where the stress cases' work goes, and what it decides

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Summary

Date: 2026-12-12 (`docs/architecture/equation/w2-spec.md` §7.3, decisions 44 and 45).

**What was measured:**
- **Work, exclusive by section:** each section's work less that of the sections inside it.
- **Every atom sign, by kind**, with the precision it was decided at.
- **The heaviest fibres,** replayed, and W2b's field built for their coordinates.
- **Every order of the verifier's second decomposition** for cases 5–7.
- **Homogeneity,** over every decomposition.

**Where it was measured:** the eight stress cases, and all 23,296 recorded runs and daily benchmark cases. The recorded vectors are unchanged without the feature (all 7 vector tests pass; outputs and work pins as before).

**Raw reports:** `gate0-stress.md` and `gate0-recorded.md`, from `tests/cad_measure.rs`.

**Findings:**
1. **The verifier's order decides cases 5–7.**
   - Each has a legal order other than the solver's that finishes cheaply: y, x, z in all three, at 11.1M, 2.4M and 6.8M units.
   - Today's reversed order costs 11.2·10⁹ and 2.1·10⁹, and in case 7 does not finish.
2. **Known zeros cost 32–55% of cases 1, 2, 4 and 5.**
   - These are signs of a section's own polynomial at the section's sample, each refined to Liouville's bound: 3·10⁷ to 4·10⁷ units each.
   - Carrying the section's polynomials removes them, with no field needed.
3. **Root isolation and factoring of norms take most of cases 3, 4, 6, 7 and 8.**
   - The heaviest fibres in cases 1 and 3 are **linear** in xₖ, over two algebraic coordinates of degrees 8·24 and 10·20. Their norms have degree 192 and 200. One such fibre alone took 18.7·10⁹ units in case 3.
   - In case 8 the fibres have degree 10 over one coordinate of degree 12.
4. **W2b's field cannot be built for the heavy cells** (decision 45).
   - **Where it built cheaply:**
     - one coordinate (degree 12): 15,878 units;
     - two coordinates spanning a small field: degree 6–12, 3.7·10⁵ to 2.1·10⁹ units.
   - **Where it stopped** at 5·10⁹ units: two coordinates spanning a large one (8·24, 8·16, 10·20, 12·12, 6·12, and one 8·8). These are the heaviest cells of six of the eight cases.
   - **The cost is the build itself,** not coefficient swell: where it finished, its numbers have at most 28 bits in the field's polynomial and 79 in the coordinates' images.
5. **No nonzero sign needed more than 32 bits.**
   - This holds for every finished sign in the recorded runs and the stress cases: 15,976 and 104,288 calls.
   - Stopped runs ended inside one sign evaluation, apparently headed for Liouville's bound (2.1·10⁹, 4.5·10⁹ and 5.2·10⁹ units in cases 1, 7 and 8).
   - So the modular nonzero filter (decision 43) would have nothing to do.
6. **The stack sign sweep would save little.** Sector signs and the sweep's section signs cost at most 3.8% each, 6.0% together (case 4). Queries at a constraint-reduced top level cost up to 8.5% (case 2).
7. **Homogeneity** (decision 42):
   - **Quantified homogeneous problems:** none among the daily runs. IMO P3 (weekly) is the only stress case.
   - **Weighted-homogeneous:** none.
   - **Regions homogeneous in two or more free variables:** 54 runs, all parametric scalings that already finish, for example a(x + b)⁴ + c = d in (a, c, d).
8. **The constraint's curtain fallback** happened 30 times in the recorded runs and once each in cases 6 and 7.

## By case

| Case | Outcome | Known zeros | Norms' isolation and factoring | Other | Verifier |
| --- | --- | --- | --- | --- | --- |
| 1 | stopped | 49.1% | 35.0% (linear fibres over 8·24, 8·16) | a stopped sign 10.3% | — |
| 2 | solved, 7.4·10⁹ | 44.9% | 4.4% | nonzero signs 14.5%; top-level queries 8.5% | 3.1·10⁹ |
| 3 | stopped | 0.3% | 98.4% (one linear fibre over 10·20: 18.7·10⁹) | — | — |
| 4 | stopped | 32.0% | 54.2% (quadratic fibres over 6·12) | nonzero signs 12.8% | — |
| 5 | solved, 18.6·10⁹ | 55.3% | 3.8% (norms 33.9%) | — | second decomposition 11.2·10⁹ in z, y, x |
| 6 | stopped in the verifier | 5.7% | 87.0% (mostly the answer's ends at the second decomposition's samples: 17.9·10⁹) | — | second 2.1·10⁹; cells 17.9·10⁹ |
| 7 | stopped in the verifier | 3.8% | 72.2% (cubic fibres over 8·16) | a stopped sign 22.7% | z, y, x does not finish |
| 8 | stopped | 0.0% | 73.4% (degree-10 fibres over one degree-12 coordinate) | a stopped sign 26.2% | — |

## Every order of the second decomposition (own context, page budget, cold caches)

| Order | Case 5 | Case 6 | Case 7 |
| --- | --- | --- | --- |
| x, y, z (the solver's) | 11.1M | 4.0M | 1.4M |
| y, x, z | 11.1M | 2.4M | 6.8M |
| x, z, y | 371M | 9.4M | stopped |
| y, z, x | 371M | 5.3·10⁹ | stopped |
| z, x, y | 11.2·10⁹ | 15.1M | stopped |
| z, y, x (today's) | 11.2·10⁹ | 2.1·10⁹ | stopped |

## What it decides

- **Decision 43:** no nonzero sign needed the filter, so it is not built (to confirm).
- **Decision 42:** no case needs region cones or weighted homogeneity, so both stay deferred (to confirm).
- **Decision 45's trigger is met.** W2b's field cannot be built for the heavy cells with two algebraic coordinates. How to lift over those cells goes back to the user: a tower with dynamic evaluation (Iwane et al. 2009), on the decomposition's own defining polynomials, against keeping norms there.

**The build order the counts suggest:**
1. ranked legal verifier orders;
2. known zeros;
3. fibres over one algebraic coordinate in its field, with square-free blocks and both isolators;
4. sectors first and sectors only, and homogeneity, at bound levels;
5. cells with two or more algebraic coordinates, by the route the user chooses.
