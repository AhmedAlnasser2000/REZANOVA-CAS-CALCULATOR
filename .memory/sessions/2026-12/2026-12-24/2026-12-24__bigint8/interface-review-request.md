# Review for the Equation, Graphing and Integration sessions: BIGINT8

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

`AGENTS.md` (**Changing `rezanova-bigint`**) asks the Equation and Graphing sessions to review every change to this crate's interface. Integration is asked too, because its own fraction code changes. The branch is `claude/zen-keller-ydb5is`; there is no pull request yet. The numerics session has reviewed the interface: it fits, and its requests are in.

**Please answer with "fine", or with what is wrong or missing.** It is reading only; nothing needs building.

## What is new in the public interface

1. **`rezanova_bigint::fixed`** (`crates/rezanova-bigint/src/fixed.rs`; short spec: `docs/architecture/bigint/bigint8-spec.md`). `Fixed<D>` holds 1 to 25 words in place, without the heap. It is for long sums of shifted products in the numerics crate and Graphing's X2. It is marked as new, so it can still change.
2. **`rezanova_bigint::cost`** gains the trait `Meter`, the refusal `Stop` (work or memory), and three meters: `Unmetered`, `Counting`, `Budget`. The numerics and primes crates had this trait each for themselves.

## What changes for you without you doing anything

- **No existing signature or cost figure changes,** so work budgets stop at the same points.
- **Very long shifts in the browser.** Shifts by 2^37 bits or more gave wrong answers there. Right shifts are right now. A left shift whose result cannot fit in memory stops the solve. No page is known to reach this.
- **Speed.** Counted in executed instructions, no Equation or Integration problem of the core benchmark needs more than 0.7% more from the changes inside the bigint crate; the best one needs 2.8% fewer.
- **Some small functions are worded differently** (`trim`, `cmp`, `bit_len`, `trailing_zeros`), so that the numerics session can prove them. Same results.

## Equation

1. Could your work budgets use `Meter` one day, as it is? Nothing has to change now.
2. Do you know a place that could shift by 2^37 bits or more?

## Graphing

1. Does `Fixed` fit what X2 needs for Graeffe steps and coefficient tests, together with the numerics crate?
2. Sign and exponent stay outside `Fixed`, in the numerics crate's own number format. Is that right for you?

## Integration

`add`, `mul` and `inverse` in `crates/rezanova-integration/src/rational.rs` skip a gcd that is always 1 (`git diff origin/main...origin/claude/zen-keller-ydb5is -- crates/rezanova-integration`). Values, work counts and stopping points are the same. Heavy problems were 1.20 times faster in the core benchmark, typed ones 1.07 times.

1. Is the change fine with you? It is your crate; the owner allowed this one change.
2. The skipped gcd is still charged to the work budget, so that nothing stops at a new point. Do you want to drop that charge later? It would need a new version of your counts.

## Answers

| Session | Answer | Date |
|---|---|---|
| Numerics | The interface fits. Its proof tool reads everything its gate N1 needs. Asked for: names to 25 words, `add_shl` and `sub_shl`, and a few readable forms | 2026-12-24 |
| Integration | **Fine.** Checked by reading: the results are already reduced, and the charges come in the same order with the same arguments, so values, counts and stopping points cannot differ. **The charge for the skipped gcd stays,** because Integration's frozen data record work counts. If its work figures are ever tuned again, Integration decides about it then | 2026-12-24, brought by the owner |
| Equation | **Fine,** by reading at `9a7f6150`. Its `Ctx` can implement `Meter` as it is. No problem is known to reach a shift by 2^37 bits; memory (1 GiB) would stop it first, and a crash is acceptable there. Asked for: the trait says that a meter may refuse everything after a refusal; the README's "1 to 17 words" corrected to 25; a replay of Equation's recorded answers on this branch. **Its own gap, for the Equation session:** three shifts are not charged to its budget (`certificate.rs:119`, `refine.rs:138–158`, `complex_roots.rs:52`) | 2026-12-24, brought by the owner |
| Graphing | waiting | |
