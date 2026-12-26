# How long the blocks are in Graphing's real polynomials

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

Date: 2026-12-24. Graphing sent its 18 benchmark polynomials and the prototype's times (`x2-for-numerics.md`; all checksums match). This repeats the count of the N0 dossier's `bigint8-reply.md` §2 on them, with Graphing's own numbers of steps and final precisions. Script: `real-blocks.py.txt`, run outside the repository with python-flint, for notes only.

"Needed" is a product that reaches the window of its sum. A block is a run of coefficients within 3p + 512 bits of each other.

| Polynomial | Degree | Bits p | Products needed | In blocks of 32+ | 64+ | 128+ | Long blocks lead in steps |
|---|---|---|---|---|---|---|---|
| r30-16 | 870 | 512 | 1,279,000 (29%) | 89% | 87% | 81% | 1 to 8 of 23 |
| r30-256 | 870 | 256 | 1,078,000 (25%) | 89% | 86% | 81% | 1 to 8 of 23 |
| r30-2048 | 870 | 256 | 1,089,000 (25%) | 90% | 86% | 83% | 1 to 7 of 23 |
| n512-8192 | 512 | 256 | 720,000 (52%) | 93% | 92% | 85% | 1 to 12 of 21 |
| n512-65536 | 512 | 256 | 704,000 (51%) | 94% | 92% | 90% | 1 to 12 of 21 |
| r20-256 | 380 | 256 | 240,000 (31%) | 87% | 85% | 77% | 1 to 9 of 21 |
| n256-16384 | 256 | 128 | 166,000 (52%) | 93% | 88% | 80% | 1 to 11 of 19 |
| r15-2048 | 210 | 128 | 66,000 (31%) | 83% | 78% | 0% | 1 to 6 of 19 |
| w128, cheb128 | 128 | 512 | 30,000 each (42%) | 75%, 70% | 66%, 60% | 0% | 1 to 5 of 17 |
| r10-16 | 90 | 128 | 14,000 (42%) | 74% | 0% | 0% | none |
| m128-512odd, m64-256, mpos64-128 | 64 to 128 | 64 | 5,000 to 18,000 | 4 to 15% | 0 to 4% | 0% | none |
| the other four | 16 to 24 | 64 to 256 | under 1,000 | 0% | 0% | 0% | none |

**What this settles**
- **The estimate on polynomials we had made ourselves holds:** 86 to 87% of the needed products of the degree-870 polynomials lie in blocks of 64 or more; the estimate was 86%.
- **N3 needs both methods.** The big polynomials spend their work in long blocks, in the first third to half of the steps. The rest, and all small polynomials, need the small-number type.
- **Skipping what lies below the window** leaves 25 to 52% of the products of the polynomials from degree 210 up.

**For N3's target,** Graphing points out that the heaviest cover is r30-16 at 512 bits (10.4 s native, 15.3 s in Chrome), not r30-2048 (7.2 s). It suggests measuring both.

**Not counted:** time. These are numbers of products, for the last precision only; the lower precisions tried before it are left out.
