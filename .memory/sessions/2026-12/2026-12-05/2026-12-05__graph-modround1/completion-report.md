# Completion report — GRAPH-MODROUND1: floored mod and round to even in today's Graphing engine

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

## Outcome

One `backend` gate, in today's TypeScript Graphing engine, by user decision of 2026-12-05 (recorded with K1's specification, `docs/architecture/graphing/k1-core-spec.md` §1, on branch `claude/graph-k1-spec`).

- **`mod`** is now the floored remainder a − b·⌊a/b⌋, with the sign of the divisor: `mod(-1, 3) = 2`, `mod(1, -3) = -2`. Before, it was JavaScript's `%` (the sign of the dividend).
- **`round`** now takes halves to the even whole number: `round(2.5) = 2`, `round(3.5) = 4`, `round(-1.5) = -2`. Before, halves went upward.
- **Where:** the point evaluator, the slope evaluator, the interval evaluator, and the GPU program (the GLSL text and its float32 reference). The two rules live once, in `src/lib/graphing/evaluator/remainder.ts`.

## A wrong enclosure found and fixed on the way

The interval `mod` decided "no wrap across this input" from the rounded quotient. The double 0.1 is slightly above 1/10, so 0.5/0.1 is just below 5 but rounds to 5. The old code returned an interval around 0 for `mod(0.5, 0.1)` (measured: [−1.1e−16, 5.6e−17]), while the true value for those doubles is 0.09999999999999998. An enclosure that leaves out the true value can turn into a false proof. The new code takes the floor of the quotient exactly, from the exact remainder (`floorQuotient`), and a test pins this case.

## What the gate did not change (for the user's decision)

- **Typing `mod(x, 3)` does not plot today.** The math field turns the letters into `\bmod`, and the reading then waits for a left operand ("Keep typing to finish the expression"); `\operatorname{mod}(x, 3)` is refused as unsupported. Only the infix form `x mod 3` and `\operatorname{Mod}(x, 3)` reach the operator. This is the input reading, not the engine, and it was left alone.
- **`AGENTS.md`** says nothing new is built for Graphing's kernel in TypeScript. This gate changes two existing rules by the user's decision; the file was not edited.

## Manual verification checklist

- **What is achieved now:** `mod` and `round` follow the rules above everywhere Graphing evaluates them.
- **Manual app steps:** open a new graph; enter `y = x mod 3` (type `x`, a space, `mod`, a space, `3`); then `y = x mod (-3)`; then `y = round(x)`.
- **Expected results:** the first is a sawtooth between 0 and 3 for negative and positive x alike, with the open end of each tooth at the top; the second lies between −3 and 0 with the open end at the bottom; the third is a staircase with steps at the half-integers.

## Durable memory updated

`.memory/journal/2026-12/2026-12-05.md`, `.memory/current-state.md` (the Graphing line), this dossier. The decision itself is in `.memory/decisions.md` on branch `claude/graph-k1-spec`, with K1's specification; it is not repeated here.
