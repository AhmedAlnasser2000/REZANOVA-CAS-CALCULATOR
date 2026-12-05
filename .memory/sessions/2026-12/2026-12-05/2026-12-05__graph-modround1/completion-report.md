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

Two `backend` gates, in today's TypeScript Graphing engine and its reading of typed input, by user decision of 2026-12-05 (recorded with K1's specification, `docs/architecture/graphing/k1-core-spec.md` §1, on branch `claude/graph-k1-spec`).

- **`mod`** is now the floored remainder a − b·⌊a/b⌋, with the sign of the divisor: `mod(-1, 3) = 2`, `mod(1, -3) = -2`. Before, it was JavaScript's `%` (the sign of the dividend).
- **`round`** now takes halves to the even whole number: `round(2.5) = 2`, `round(3.5) = 4`, `round(-1.5) = -2`. Before, halves went upward.
- **Where:** the point evaluator, the slope evaluator, the interval evaluator, and the GPU program (the GLSL text and its float32 reference). The two rules live once, in `src/lib/graphing/evaluator/remainder.ts`.

## A wrong enclosure found and fixed on the way

The interval `mod` decided "no wrap across this input" from the rounded quotient. The double 0.1 is slightly above 1/10, so 0.5/0.1 is just below 5 but rounds to 5. The old code returned an interval around 0 for `mod(0.5, 0.1)` (measured: [−1.1e−16, 5.6e−17]), while the true value for those doubles is 0.09999999999999998. An enclosure that leaves out the true value can turn into a false proof. The new code takes the floor of the quotient exactly, from the exact remainder (`floorQuotient`), and a test pins this case.

## Gate 2: `mod` typed as a function (user decision, 2026-12-05)

Gate 1's visual check showed that typing `mod(x, 3)` plotted nothing: the math field turns the letters into `\bmod`, which Compute Engine reads only between two operands ("Keep typing to finish the expression"), and `\operatorname{mod}(x, 3)` was refused as unsupported. Only the infix `x mod 3` reached the operator. The user chose to add a reading rule now, to be discussed again when the shared input layer is ready.

- **The rule** (`src/lib/graphing/parser/mod-call.ts`, applied to the structural tree right after the LaTeX is read): `\bmod(a, b)` and `\operatorname{mod}(a, b)` become `Mod(a, b)`, also under a power; a factor written directly before, as in `2mod(x, 3)`, multiplies it, like `2sin(x)`.
- **Why the product reading is not a guess:** Compute Engine reads `2\bmod(x, 3)` as "2 mod the pair (x, 3)". A pair cannot be a divisor, so the product is the only meaning.
- **Unchanged:** the infix spelling `a mod b`; `mod` with one or three arguments is refused as before.

## What the gates did not change

- **`AGENTS.md`** says nothing new is built for Graphing's kernel in TypeScript. This gate changes two existing rules by the user's decision; the file was not edited.

## Manual verification checklist

- **What is achieved now:** `mod` and `round` follow the rules above everywhere Graphing evaluates them.
- **Manual app steps:** open a new graph; type `mod(x,3)`; then `mod(x,-3)`; then `2mod(x,3)+1`; then `x mod 3` (with spaces); then `round(x)`.
- **Expected results:** the first is a sawtooth between 0 and 3 for negative and positive x alike, with the open end of each tooth at the top; the second lies between −3 and 0 with the open end at the bottom; the third is a sawtooth between 1 and 7; the fourth equals the first; the last is a staircase with steps at the half-integers.

## Durable memory updated

`.memory/journal/2026-12/2026-12-05.md`, `.memory/current-state.md` (the Graphing line), this dossier. The decision itself is in `.memory/decisions.md` on branch `claude/graph-k1-spec`, with K1's specification; it is not repeated here.
