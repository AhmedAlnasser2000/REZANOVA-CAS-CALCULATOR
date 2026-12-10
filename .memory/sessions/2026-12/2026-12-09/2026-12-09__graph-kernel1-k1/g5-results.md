# G5 results — the tape, the evaluator, lists and shortening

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

In `crates/rezanova-graph/src/base/`: Graphing's own JSON reader; the tape (contract `rezanova-graph/tape` version 1, register form) with its loader; the interval interface; one evaluator and one shortening, each written for any interval type. In `kernel/interval/`: the binary64 side of the interface.

| Capability | Example |
| --- | --- |
| A formula as a tape, repeated parts computed once | a ring written as a tree has 17 instructions and loads as 11, with one square root |
| Numbers enclosed once | `0.1` is the two doubles around one tenth; a slider's value is its exact double |
| A formula decided on a cell | the ring on the cell [2, 3] × [2, 3]: positive, common |
| A tape shortened on a cell | there the ring's tape falls from 11 instructions to 8, and gives the same result |
| Lists | a range 0, 0.1, …, 1 has exactly 11 elements; 2 · [1, 2, 3] = [2, 4, 6]; lists of unequal length go to the shorter |
| A bad position | `L[2.5]` and `L[4]` of a 3-element list have no value, each with its own note |
| Refusals with reasons | `sin` is refused as "K2"; an unknown member, a forward reference, a list inside a list, 10,001 elements |

## Decided with the user (2026-12-10)

- The tape is in register form (it does not change what a user types).
- The kernel merges repeated parts when it loads a tape.
- A position that is not a whole number has no value; the message is shown only when the slider is released (the user's proposal). The kernel returns the note; showing it at rest is the app's, at K6.

## Chosen by the agent, reported with the gate

- **Shortening needs more than the published method in a proof kernel:** a side is dropped only where it is defined on the whole cell, and the kept value carries the dropped side's decoration and flag as a cap. Without the first, min(x, 10 + √(x − 3)) on [2, 4] would become x and claim a value where there is none.
- **The remainder is not shortened** (it would be one place wider), nor are lists.
- **Shortening lives in `base`,** written once for any interval type, not in `kernel`.
- **The referee type lives in the tests,** not in the crate.
- Limits: 512 instructions (today's), 64 symbols, 10,000 list elements, 16 levels of JSON.
- A range whose end lies the other way is empty; a zero step is refused.

## Evidence

- **Generated tapes against the exact referee:** 150,000 tapes, 600,000 evaluations, every instruction: binary64 contains the exact enclosure and claims no more. 1,800,000 evaluations of shortened tapes on cells inside: same enclosure, never a stronger claim.
- **Against the meaning at points,** by code that shares nothing with the evaluator: every enclosure holds the value at nine points of each box.
- **Shortening:** 413,863 of the 600,000 evaluations of generated tapes give a shorter tape (about seven in ten).
- **Planted faults:** 47, each caught. One more candidate changes no result and was not planted.
- **Identical bits:** the tape replay of 20,000 rounds gives `d1bbe9d1bba1fbaa` natively with 64-bit and 32-bit digits and in both WebAssembly builds; the digests of G3 and G4 are unchanged.

## What the planted faults found

- **A blind spot of the referee.** Both interval evaluations run through the same evaluator, so an operator exchanged there (ceiling computed as floor) deceived both and no test failed. Closed by a point evaluator in the test that shares nothing with the evaluator, and by a test of every operator by name.
- **Five more gaps,** each closed by a named case: a single number before a list; the list limit at exactly one element more; the second side of a minimum dropped where the first is partly defined; a step decided where it is not defined everywhere; a list operation's kind.

## Not done

- **The corpus from the repository's own formulas** (specification §4). They are LaTeX that only the app's parser reads; their tapes need the TypeScript tape writer of G7's harness. Moved to G7 by the user (2026-12-10: "Yes for all").
- **Speed** was not measured in G5.

## Gains over TypeScript

- A repeated part of a formula is computed once per cell.
- Exact literals: `0.1` is one tenth.
- A tape shortened per cell (today's engine has none), with proofs kept.
- Lists (today's engine has none).
- The app shows none of this before K6.
