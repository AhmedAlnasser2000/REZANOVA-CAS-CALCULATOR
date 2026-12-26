# Review for the Integration and Equation sessions: BIGINT9 part A

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

The bigint session changed the fraction code of both engines, with the owner's permission ("Speed first, in one PR", 2026-12-24). The branch is `claude/zen-keller-ydb5is`; there is no pull request yet. Please review your crate. It is reading only; nothing needs building.

## Why

Most of the engines' fractions are whole numbers, and each sum or product of two of them took about a dozen steps. Now two whole numbers of one word are computed directly. Counted in executed instructions on the core benchmark, against `main`: Integration needs 3.1 times less work on typed problems and 1.9 times less on heavy ones, Equation 1.17 and 1.07 times less. All 617 answers are identical.

## What changed

| | Integration | Equation |
|---|---|---|
| File | `crates/rezanova-integration/src/rational.rs` | `crates/rezanova-equation/src/core/algebra/rational.rs` |
| Short path in | `add`, `sub`, `mul`; `inverse` for 1 and −1 | `r_add`, `r_multiply` |
| New in the context | `charge_sum(work, allocation)` in `execution.rs` | the same in `core/execution.rs` |

- **The budgets stop where they always did.** `charge_sum` takes the sum of what the old steps charge, and only when both budgets cover all of it. Otherwise it charges nothing, and the old steps run one by one.
- **The sums are fixed numbers in the code,** for example 23 and 25 for Integration's `add`. They follow from the steps and the figures in `cost.rs`.
- **The tests** run the old steps beside the new code, without limits and at every possible limit on the work and on the allocation, and compare value, usage and stop.
- **If you change the steps or a cost figure later,** these tests fail until the sum is changed too. That is on purpose.
- **In Equation's `profile` build** the short path is off, so that measurements still see every step.

`rezanova-bigint` itself also takes short cuts for 0, 1 and short numbers now, with identical results.

## Questions

1. Is the change fine with you?
2. Does anything in your crate look at single charges, so that one sum in place of several would be noticed?
3. Does a branch of yours that is not merged yet touch these files?

Please answer with "fine", or with what is wrong or missing.

## Answers

| Session | Answer |
|---|---|
| Numerics | The code of `shl`, `shr_floor` and `is_even` fits; its proofs for them are ready and pass (2026-12-24). One rewording in `shl` |
| Integration | **Fine.** Checked by reading: nothing is charged unless the whole sum is covered, so stopping points and usage cannot change; an `i64` costs one word on both digit sizes. Nothing there watches single charges or reads the usage in the middle of an operation; its frozen data record totals only. Its open branch `claude/integration-9a` touches neither file (brought by the owner) |
| Equation | **Fine, on one condition:** the pull request's rust-core checks must pass, because they replay its recorded answers with their work totals on both digit sizes and in both WebAssembly builds. Checked by reading: the fixed sums match the steps; every number up to 2^64 costs one word on both digit sizes; `charge_sum` uses `tick`'s own stop rule and cannot go below zero; calls inside `capped` stop at the same step. Only `profile` looks at single charges, and the short path is off there. No unmerged branch touches these files (brought by the owner) |
