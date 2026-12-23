# Verification summary — SHARED-PRIMES-EXCEPTION records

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

## Gate (backend, records only)

- No code changed.
- `npm run test:memory-protocol` with Node 26.15.1 (the version `package.json` requires) passed: the validators' 40 unit tests, `validate-memory-protocol.mjs` and `validate-journal-coverage.mjs`.
- The journal check with `--pending-commit` passed, and `git diff --check` is clean.

## Evidence behind the records

- **The Equation timings** come from the real solver (`execute_equation`) with the app's default limits (work 20,000,000,000; allocation 1,000,000,000,000), natively, in release:
  - x² = N with N a product of two primes took 0.14 s (18 digits), 4.5 s (20 digits) and 22 s (22 digits);
  - 4 of 12 random quadratics with 11-digit coefficients took 3–14 s;
  - every answer came back as a success.
- **The Pollard–Brent prototype** used only `rezanova-bigint`'s public operations and checked each split by multiplication.
- **The bigint measurements** are listed in `bigint-handoff.md` §5. Every prototype asserted exact equality with the crate's results before timing.
