# Verification summary — PRIMES-STUDY records

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: five read-only source-study subagents of the same session (claude, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Gate (backend, records only)

- No code changed.
- `npm run test:memory-protocol` steps with Node 26.15.1 (the version `package.json` requires) passed: the validators' 41 unit tests, `validate-memory-protocol.mjs` and `validate-journal-coverage.mjs`.
- The journal check with `--pending-commit` passed, and `git diff --check` is clean.

## Evidence behind the records

- **Live checks by the lead session** (the findings, §8):
  - PARI 2.19.1 `primecertisvalid` returns 1 for `[15,[2,7]]`, `[4,[3]]` and `[341,[2,5,17]]`, and for the one-step ECPP certificate of 7289532433141051380450690887 = 3109 · 2344655012267948337230843;
  - PARI `isprime` on the 100-digit benchmark prime took 0 ms by default and 40 ms with `factor_proven`, because p−1 has an 86-digit cofactor;
  - PARI `sqrtn(Mod(7,p)^3, 3)` returns different roots under different seeds;
  - FLINT `fmpz_is_prime` with AVX-512 IFMA runs Miller's GRH-conditional test (`src/fmpz/is_prime.c`);
  - YAFU's `kmpqs` is GPL (file headers);
  - YAFU's 64-bit micro-ECM figures are scalar code (`docs/micro_tiny_edwards_plan.md` §E3);
  - GMP-ECM 7.0.5 defaults to a batch stage 1 (`parametrizations.c:449-471`; our run at B1 = 10^6).
- **Benchmarks:** the tables in findings §1 come from the raw logs. All 27 completed factoring runs returned both known primes p and q of their input, checked by script against the fixed-seed input file. Primality inputs are PARI `randomprime` outputs, and every test and proof returned 1. The two driver errors are recorded in the completion report.
