# G9 results — exact on the cell

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## What exists now

A value that the evaluation has decided on a cell stays what it is for the operations after it.

| Piece | What it does | Example |
| --- | --- | --- |
| Identity (`base/cell.rs`) | every single value carries what it is on the cell: a number, a line of an earlier value, a constant, or plain | on a cell left of 6.8, `max(6.8, x)` is the number 6.8, not two doubles |
| A decided minimum, maximum, absolute value | is its winning side, as what that side is | `1 / max(y, 0.001 − y)` left of zero divides by the line `0.001 − y` and is rounded once |
| A one-valued step, a remainder on one tooth | the whole number, also beyond 2^53; the line less `k·c` | `floor(x + 10^23) − 10^23` on [0.25, 0.75] is exactly 0 |
| Two lines of one value | add, subtract and are compared exactly | `min(x, 2x)` on [1, 2] is `x`, with the slope, though the enclosures touch at 2 |
| Lists | typed numbers and range elements are exact, element by element | `mod(x, [0.1, 0.25])` knows each tooth's edge |
| One code for numbers alone | the per-call preparation and the walk on a cell call the same functions | a shortened tape and the full tape cannot disagree on an exact part |
| Shortening | G5's claim caps stay and let an identity pass; G8's extra cap is gone | the shortened ring has 9 instructions (10 after G8) |

## Results

- **On the corpus's true reading no decision is lost anywhere** (G8: 2, at one point; G7a: 78).
- **Wider although TypeScript encloses the exact result:** 23 answers of 7 formulas (G8: 39 of 9): 21 are π, e and φ (K2), 2 are a variable at a single point (X3a). The 16 answers of G8's lead are gone. Tighter 15,900, the same 5,054.
- **TypeScript's reading:** the strict bar holds; tighter 15,988, the same 5,118, wider 6 where TypeScript is wrong. Kernel-only decisions 1,628 exclusions, 2,126 usable, 2,616 with the slope (G8: 1,615, 2,110, 2,262). About 338 of the 354 new slope proofs come from comparing two lines of one value exactly (measured by switching the rule off).
- **150,000 generated tapes,** both digit sizes: containment against the exact referee; values at nine points; the deciding instructions' claims at those points, from the definitions (new); a shortened tape gives the full tape's bits and claim on its cell, the same bits and a claim never stronger inside.
- **Planted faults:** 36 of 36 caught on an assertion on the final code (27 in the identities and their operations, 7 in the walk, 2 in the exact helpers). The first run caught 33; the three survivors showed gaps in the new tests, closed (a number born on the cell less a line; a difference of two lines born on the cell with addends; a list whose element was decided, where my first case happened to round the same either way).
- **Identical bytes:** tape replay `ca6bf7881aa3bd28` and corpus `dd1a3fa1ba122682` (3,987 calls), new and pinned, natively for both digit sizes and in both WebAssembly builds; rounding `6011a73f6869dad0`, intervals `eb28b4ed2db3de90` and the session's 37 answers unchanged. The product module: 14 exports; plain 340,506 bytes, SIMD 338,725 (corrected in G10: first recorded the other way round).

## What was found on the way

- **The ordinary run passed at the first attempt; the large generated sets then found four rules the plan did not have,** each a case where a shortened tape knew more than the full tape: a constant whose enclosure is one number is that number (`sign(√5.125/√5.125)`); a one-valued step is its number also where the exact ends cannot say so (a form without a bound); a minimum among numbers is decided before the "numbers alone" shortcut; a value known to be a constant has the constant's claim wherever it is kept. Each has a named case now.
- **The review's first correction was about my handoff, not about the code:** the claim caps are G5's and were never going away; I had written "shortening without caps". What goes is only G8's extra cap. I had told the user the shortened ring would be "about 8" instructions; it is 9.
- **A test expectation of mine was wrong:** `π − π` is exactly 0 (any value less itself), not "the few doubles around 0".

## Decisions of the user in this gate (2026-12-10)

- Scope "numbers and lines"; lists too; the plans of G9 and G10 reviewed by another model in one handoff; lines in two variables in K3.
- Gate numbers follow the order of work: this gate is G9, the benchmark is G10 (named G7b before).

## Reading (in full, notes in `.task_tmp/graph-research/literature-notes.md`, sections G9-a, G9-b, G10-a to G10-c)

Pion and Fabri 2006/2011 (23 pp.); Miné 2006 (15 pp.); for G10: Möller and Granlund 2011 (authors' draft, 10 pp.), Boldo and Melquiond 2008 (9 pp.), Brönnimann, Burnikel and Pion 2001 (23 pp., supplied by the user).

## Not done here

- Speed: G10. The walk keeps an identity per value and clones a fraction where it reads one; the boundary's tape replay takes about 6.5 s where it took 3.9 s.
- Lines in two variables (K3); a variable at a single point (X3a); π and e (K2).
