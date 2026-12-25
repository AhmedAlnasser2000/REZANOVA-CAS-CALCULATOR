# Completion report — SHARED-PRIMES-EXCEPTION (records only)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## What happened (2026-12-23 to 2026-12-24)

1. **A review of `rezanova-bigint` and of two outside reviews of it.** The two reviews are a Claude handoff, "`rezanova-bigint`: what it has, what it lacks", and Gemini's reply. The session checked every claim against the source, the recorded benchmarks and new live measurements (native, Node 22 and Chromium 159, both WebAssembly builds). Its findings and corrections are in `bigint-handoff.md` §4–§5.
2. **The owner allowed a shared number-theory crate** and asked whether every workspace needs it. The session measured the need (`decisions.md`, 2026-12-24, the number-theory exception):
   - Equation's radical simplification took 22 s on a 22-digit two-prime number with the app's limits.
   - Integration has its own Pollard–Brent factoring and Pratt certificates.
   - Graphing needs nothing from it now.
3. **The owner's decisions:**
   - the crate is created with the full machinery in stages, owned by this session (the primes session);
   - no Number Theory workspace for now;
   - the bigint agent does no number theory.
4. **A handoff for the bigint agent** (not started yet): `bigint-handoff.md`.

## Handoff note

- **2026-12-24:** handoff from the primes session to the bigint agent, which the owner will start.
  - Its scope: `rezanova-bigint`'s speed and standard interface, and the building blocks the numerics and primes crates will ask for in writing.
  - It does no number theory.
  - It asks the owner the questions in `open-questions.md` (2026-12-24) before its first gate.
  - The file is `bigint-handoff.md` in this dossier. The owner also holds it, with the prototypes, as `bigint-agent-handoff.md` and `bigint-prototypes.tar.gz`. The repository copy points at the merged records.

## Durable memory files updated

- `AGENTS.md` (**Sharing**: three shared things; the number-theory exception).
- `.memory/decisions.md` (2026-12-24, the number-theory exception).
- `.memory/open-questions.md` (2026-12-24, bigint and the primes crate).
- `.memory/current-state.md` (shared math between workspaces).
- `.memory/journal/2026-12/2026-12-24.md`.
- This dossier: `completion-report.md`, `verification-summary.md`, `commit-log.md` and `bigint-handoff.md`.

## Local material (not in git)

- The measurement prototypes and the throwaway Equation-solver probes stayed in the session's scratch space. They link GMP or call the solver from outside the workspace, so they never enter the repository.
- The owner holds the prototypes needed to reproduce the bigint numbers as `bigint-prototypes.tar.gz`.
