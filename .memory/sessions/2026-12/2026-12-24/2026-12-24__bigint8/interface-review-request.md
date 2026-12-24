# Interface review for the Equation and Graphing sessions: BIGINT8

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

`AGENTS.md` (**Changing `rezanova-bigint`**) asks the Equation and Graphing sessions to review every change to this crate's interface. The branch is `claude/zen-keller-ydb5is`. The numerics session has reviewed it already: it fits, and its requests are in.

**Please answer with "fine" or with what is wrong or missing.** Reading takes a few minutes; nothing needs building.

## What is new in the public interface

1. **`rezanova_bigint::fixed`** (`crates/rezanova-bigint/src/fixed.rs`; short spec: `docs/architecture/bigint/bigint8-spec.md`). `Fixed<D>` holds 1 to 25 words in place, without the heap. It is for long sums of shifted products in the numerics crate and Graphing's X2. It is marked as new, so it can still change.
2. **`rezanova_bigint::cost`** gains the trait `Meter`, the refusal `Stop`, and three meters: `Unmetered`, `Counting`, `Budget`. The numerics and primes crates had this trait each for themselves.

## What changes for you without you doing anything

- **No signature, result or cost figure changes.** Work budgets stop at the same points.
- **A shift that cannot fit in memory stops the solve in the browser.** Before, `shl` by 2^37 bits or more gave a wrong number there, and `shr_floor` and `shr_round` by that much could round wrongly. No page is known to reach this.
- **Integration's fractions** skip a gcd whose answer is known. Values and counts are the same.

## Questions for Equation

- Is `Meter` a shape your work budgets could use one day? You do not have to change anything now.
- Do you know a place that could shift by 2^37 bits or more?

## Questions for Graphing

- Does `Fixed` fit what X2 does with Graeffe steps and coefficient tests, together with the numerics crate?
- Is a sign-and-exponent format kept outside `Fixed` right for you?
