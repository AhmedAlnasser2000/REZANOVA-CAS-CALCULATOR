# Commit log — PORT3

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

## Commits

- **Base:** `main` at `1e9cc3c3` (TOOLCHAIN1), in the worktree `~/.cache/rezanova-worktrees/port3` on branch `claude/port3`, with its own dependency install.
- **G0, scope by execution:** the spec, the measured scope, the owner's decisions, and the roadmap and records updates.
- **G1a, the base of multivariate factorization:** the `modular`, `sparse` and `mv_factor` modules (Z/m and rational reconstruction; the sparse helpers and square-free decomposition; TypeScript's point, prime and modular choices), `mv_content` made public, the TypeScript exporter `vectors-factor-g1.ts` with its 325 vectors, vector kind 6 in the WebAssembly harness, the owner's G1 decisions, and the records.
- **G1b, finding the factors, TypeScript's order and the certificates (owner's OK, 2026-12-05):** the `series`, `lecerf`, `line`, `univariate` and `lattice` modules; `mv_factor` completed (absent variables dropped, factors found by the univariate, bivariate or line path, TypeScript's order replayed, `verify_factored`); PORT1's lifting helpers shared inside the crate; the captured corpus `corpus-factor.json`, the one-case runner `factor-one.ts` under the 3-minute ceiling, and 453 vectors; the owner's decisions and the records.
- **G2a, the Q(x) building blocks:** the `integer_roots`, `limited`, `param_rde` and `log_relations` modules, the RDE's resonance branch, `factor_rational_ordered`, the captured corpus `corpus-g2a.json`, the exporter `vectors-g2a.ts` with 406 vectors, vector kind 7, the owner's G2 decisions and the records.
- **G2b, the logarithmic field and decision (owner's OK, 2026-12-05):** PORT2's exponential field generalized to a monomial with a rule; the shared first-level modules renamed (`first_hermite`, `first_residue`, `first_primitive`) with the rational embedding shared; the `log_admission`, `log_polynomial` and `log_decision` modules with their checkers; the captured corpus `corpus-g2b.json`, the per-case runner `log-cases.ts` under the 3-minute ceiling, the exporter `vectors-g2b.ts` with 295 vectors, vector kind 8, the timings and the records.
- **G3a, the flat tower (quiet half; owner decisions of 2026-12-05 and 2026-12-07):** the `zmv`, `tower`, `coefficients`, `tower_factor` and `restrictions` modules with their tests; the per-case runner `tower-cases.ts` under the 3-minute ceiling and the exporter `vectors-g3a.ts`, whose 9,005 vectors carry their own inputs; vector kind 9; the tower research, the owner's G3 decisions and the records.
- **G3b1, the recursive building blocks that never call the RDE (owner's OK, 2026-12-07):** the `compact` (Bareiss and Dixon, the prime 2^31 − 1 first), `tower_field`, `tower_poles`, `conditions` and `tower_relations` modules with their tests; `Level::logarithm` and ordered tower elements; the per-case runner `g3b1-cases.ts` under the 3-minute ceiling, re-admitting towers through TypeScript's admission, and the exporter `vectors-g3b1.ts`, whose 757 vectors carry their own inputs; vector kind 10; the owner's re-cut and Dixon decisions and the records.
- **G3b2a, the recursive RDE's reductions (committed once verified, owner's cut of 2026-12-07):** the `tower_rde` module (weak normalization, the universal denominator, the polynomial equation, the family maps) with its tests; the per-case runner `g3b2-cases.ts` under the 3-minute ceiling and the exporter `vectors-g3b2.ts`, whose 356 vectors carry their own inputs; vector kind 11; the owner's G3b2 cut and the records.
- **G3b2b, the recursive RDE and limited integration (owner's OK, 2026-12-07):** the `tower_rde_solve` module (the degree bound, the polynomial solutions, the homogeneous and parametric families, limited integration and their compact variants as one frame machine with per-call reuse) with its tests; the Q(x) conversions shared from `tower_relations`; the runner and exporter extended to G3b2b's operations and generated families, 584 vectors; vector kind 12; the records.
- **G3c, tower admission (owner's decision and OK, 2026-12-07):** the `tower_admission` module (a `CertifiedTower` only admission can build: first level over Q(x), recursive admission, the structure theorem, invariants, conditions, a from-scratch `check`, and the public RDE entry points) with its tests; the runner and exporter extended to admissions and generated ones, 80 vectors; vector kind 13; the owner's decision and the records.
- **G4a, the decision's pieces at one level (committed once verified, owner's plan of 2026-12-08):** `RationalBase` and the generalized `first_residue` and `first_primitive`; `TowerField` as a differential base with `level_field`; the `tower_level`, `tower_conditions` and `hyper_decision` modules with their tests; `restrictions::map` made fallible; the runner `g4-cases.ts` (towers rebuilt by admission route) and the exporter `vectors-g4.ts`, 213 vectors; vector kind 14; the owner's G4 plan and the records.
- **G4b, the decision across levels (owner's OK, 2026-12-08):** the `tower_decision` module (an explicit loop down the tower and back up, levels in a list, TypeScript's conditions at every level, its own derivative checks) with its tests; the runner's decision operation and generated integrals, 89 vectors; vector kind 15; the records.
- **G5a, the layers' evidence and verifiers (committed once verified, owner's plan and decisions of 2026-12-08):** replay mode on the execution context; the `tower_derivative`, `tower_spde` and `tower_rde_check` modules and the `check` submodules of `tower_relations`, `tower_rde` and `tower_admission`; evidence and verifiers in `tower_poles`, `coefficients`, `conditions`, `tower_factor`, `mv_factor`, `log_relations`, `param_rde`, `limited`, `rde`, `tower_rde_solve` and `tower_admission`; the evidence printer `evidence-text.ts` and the exporter `vectors-g5a.ts`, 1,222 vectors; vector kind 16; the owner's G5 plan and G5a decisions and the records.
