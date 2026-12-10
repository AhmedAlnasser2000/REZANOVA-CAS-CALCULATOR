# Completion report — W1a housekeeping

Date: 2026-12-10. Specification: `docs/architecture/equation/w1-spec.md` (§3, §6).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

W1's first part (user decisions 2026-12-10, plan approved): delete the `unconfirmed` answer kind everywhere, schema 7's validator included, and fix the nested-absolute-value bug. Mid-way the user asked what machinery the fix would use ("we didnt discuss that!"); the root cause was diagnosed first (temporary tracing in a scratch copy, nothing committed) and the fix chosen with the user ("Yes" to the two parts proposed).

## What was built

- **The root cause:** not the absolute values. The lazy sign-branching solved |x − |x − 1|| = 1 correctly in about 14,000 work units. The answer is written as [0, 0] and [1, ∞), and the generator verifier sampled strictly inside every interval; between 0 and 0 there is nothing, and `rational_between` refined until the work limit (TypeScript divided by zero instead: the October error).
- **The fix:** the verifier's sampler takes a one-point interval [c, c] at c (equal ids, since ids are interned; no extra work for ordinary intervals), and both `rational_between` functions refuse equal ends at once.
- **Tests with hand-derived answers:** eight nested-absolute-value cases (equations, both-side nesting, inequalities), the service-level answer and its display, the parameter case's typed refusal, equal ends refused, a claimed empty interval rejected.
- **`unconfirmed` deleted** in Rust (solution set, writer, reader, layout) and TypeScript (validator, type, message); both sides refuse a document carrying it.

## Results

Every response vector byte for byte and every pin unchanged with both digit sizes (a first version of the fix added work to every run and was replaced). The parameter case |x − |x − a|| = a is a typed refusal owned by the parametric gate: a "gap" for W1b.

## Left open

- W1b (the new benchmark) and W1c (the olympiad set, from the user).
- Group A and L1192 stop on the work limit for other reasons (certified isolation, Lambert bounds): SLOWRUNS1.
