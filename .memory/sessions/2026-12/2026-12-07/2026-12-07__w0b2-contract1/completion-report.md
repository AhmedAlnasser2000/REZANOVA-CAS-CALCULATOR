# Completion report — W0B-2 CONTRACT1

Date: 2026-12-07. Specification: `docs/architecture/equation/w0b2-contract1-spec.md` (§1 decisions, §6 results).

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

Equation's answer records the problem it answered, so the History gate and the Rust port can rebuild it exactly. The user decided (2026-12-07):
- store and prove, History later;
- in the result document;
- rows plus a binding record;
- record the binder's version, and let History decide what replay does after a binder change.

## What was built

- **The binder's build identity:** `fingerprint.rs`, `build.rs`, `ri_build`, `Binder.build`, readings that carry it, and `input-wasm-check`.
- **The contract:** `CanonicalEquationProblem`, `primary.problem` and `checkEquationProblem`. The language contract now owns the row check and gains kind and origin checks; `binderTextProblem` checks the notes' texts.
- **The record:** `problem-record.ts`, `EquationRequest.problem` and its check, the runtime, and `withStoredProblem` in the solver.

## Left for later

- **The History gate:** reading the stored problem, reopening it, and what to do when the binder has changed.
- **W0C-1:** the Rust engine copies the request's record the same way.
- **Nothing on the page changes,** so there is no manual checklist for this gate.
