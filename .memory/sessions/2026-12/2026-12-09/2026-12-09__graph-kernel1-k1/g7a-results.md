# G7a results — the corpus and parity with today's evaluator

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

The kernel is compared with today's TypeScript evaluator on the repository's own formulas, with the exact referee deciding every difference.

| Piece | What it does | Example |
| --- | --- | --- |
| The tape writer (`tools/graph-kernel/tape-writer.ts`) | writes each formula as the kernel's tape, in two readings | `0.1·x`: on TypeScript's reading 0.1 is the double 0.1000000000000000055…, on the true reading it is one tenth |
| The corpus (`k1-corpus.json`, by `tools/graph-kernel/corpus.ts`) | 623 formulas, fixed boxes, TypeScript's recorded answers | the gallery's `x³+y³=3xy` on the standard view, a panned view, cells and points |
| The comparison (`tests/corpus.rs`) | kernel, TypeScript and the exact referee on every box | π − 3: TypeScript [0.1415926535897931, 0.14159265358979314] misses the value; the kernel's enclosure holds it |
| The independent check (`tools/graph-kernel/exact-point.ts`) | the formula's exact value at points, from the MathJSON itself | the tape of `x^(−2)` at x = 3 gives exactly 1/9 |
| The constant rule (evaluator) | one number on a whole cell is a constant there | `floor(√x)` on [0, 0.5] is 0: continuous and differentiable on that cell |

## Results

- **Corpus:** 623 formulas (gallery 47, baseline documents 33, Graphing's tests 249, generated 328, named 32); 521 evaluated on 21,112 boxes; 102 refused rightly (77 need K2, 25 need K4).
- **Containment:** on every box and every instruction, both readings, the kernel contains the exact referee and claims no more.
- **The tape is its formula:** 3,696 exact point values (TypeScript's reading) and 3,039 (true reading) reproduced.
- **TypeScript's reading:** tighter 15,937, same 5,169, wider 6. In those 6 (one generated formula) TypeScript answers "no value on this cell" where a value exists. Never wider where TypeScript is right; no decision lost. The kernel decides more: 1,574 exclusions, 2,036 "usable in a proof", 2,189 "usable with the slope". TypeScript alone decides in 30 answers, wrongly each time (the 6 above; 24 claims of smoothness for a square root on a cell touching 0).
- **True reading:** tighter 15,688, same 5,161. TypeScript's answer does not enclose the exact result in 135 answers. The kernel is wider though TypeScript encloses it in 128 answers of 30 formulas, nearly all by one last digit, and loses a decision in 7 formulas (1 exclusion, 37 usable, 40 with slope). Every loss is in a formula with a typed number that is not a double.
- **Identical bytes:** the corpus through the boundary, 3,987 calls, one digest natively (both digit sizes) and in both WebAssembly builds.
- **Planted faults:** 31 of 31 caught (9 in the rule, 19 in the tape writer, 3 in the corpus tool). The first run caught 26: two patterns did not apply after formatting, and three faults survived. Each survivor showed a gap that is now closed: the list case of the rule's test did not need the rule; no corpus formula had a negated or a non-whole exponent (named cases added, and the independent check now knows every exponent that TypeScript treats as whole); a formula the writer could not write was set aside quietly (the tool now stops).

## What was corrected on the way

- **An example given to the user was wrong.** For the constant rule I said that `floor(a)·x` with the slider at 1 lost its slope proof. It does not: G4's steps already claim that case. What the rule changes is a square root at exactly 0 inside a constant part (`√a·x` at a = 0), a step that swallows an input that is not smooth (`floor(√x)` on a cell starting at 0), and `0·floor(x)` across a jump. The measured effect was right (102 lost decisions become 0). The user is told with the gate's report and asked to confirm the rule again.
- **The first counts given to the user were of an earlier corpus** (617 formulas; true reading 105 / 121 / 1, 13, 18). One edge number of the generator was not the typed whole number beyond 2^53 it was meant to be; corrected, the counts are 135 / 128 / 1, 37, 40.
- **A restore by `git checkout` of a file with uncommitted work was refused by the harness before it ran.** Restores in the fault scripts are from a copy held in memory.

## Decisions of the user in this gate (2026-12-10)

- Parity in both readings; speed on Node, Chromium and WebKit; small powers inside G7; two gates; Barrett's method unchanged; no system change on his machine.
- "Add the rule in G7a": the constant rule.
- "Plan it now, inside K1": exact typed numbers inside operations, as a gate of its own after G7a and before G7b.

## Reading (in full, notes in `.task_tmp/graph-research/literature-notes.md`, sections G7-a to G7-f)

Tang et al. 2021 (interval library benchmark, 11 pp.); Kalibera and Jones 2013 (12 pp.); Beseda et al. 2025 (13 pp.) and 2026 (21 pp.), both set aside; Barrett et al. 2017 (40 pp.); Traini et al. 2023 (66 pp.).

## Not done here

- The benchmark, the small powers, the limits' figures and the results report (G7b).
- The gate for exact typed numbers (planning round first).
