# Verification summary — W2a the factoring base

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

The workspace-scoped policy (AGENTS.md, #101) decided what ran: Equation's crates and their dependents for Rust, Vitest's impact selection for TypeScript, and never Integration's tests.

## Rust (`npm run test:rust-core`, scoped: `rezanova-equation`, `rezanova-equation-wasm`, `rezanova-spike`)

(In progress: written when the run finishes.)

## Every recorded answer unchanged

- **Each of the 23,018 recorded vectors,** run once on main (`61c226d1`) and once on the branch, gives byte-for-byte the same output (a scratch test, not committed, compared each vector's output digest, work and allocation).
- **The referee checks pass:** the base layers, the routes, the polynomial decisions and the responses.
- **Work fell on 4,112 vectors** and rose by 12–16 units on 53. The three work pins were re-pinned with the user's approval (specification §4.4).

## TypeScript and repository checks

- **`npm run test:affected`** selected 5 unit test files and no UI test files. Integration's `src/lib/calculus/new-integration/runtime.test.ts` was not run (the standing rule). The other 4 pass (15 tests).
- **Memory protocol, file sizes and CI-gate alignment:** pass.
- **The benchmark files:** 347 cases valid; the stored requests equal the page's reading (`requests.ts --check`).

(In progress: written when the run finishes.)

## Visual evidence (Playwright, AGENTS.md's visual-output rule)

(In progress: written when the run finishes.)

## Mutations

(In progress: written when the run finishes.)

## Not run

- Integration's lanes and test files, Notebook, the crusher cases (standing rules).
- The parked slow runs, except L430 over ℂ's approved profile.
- The full suites: they run once, in the pull request's CI.
