/**
 * Integration tests too slow for ci-linux's unit step (CI-LANES1, user decisions 2026-12-03).
 *
 * Each file took 60 s or more on GitHub's ubuntu-24.04 runner in CI run 47026611254 (main at 63d86e9f); together they
 * used 4,754 of the 6,433 worker-seconds logged before the unit step hit its 30-minute watchdog. They run in their own
 * lane instead: `npm run test:unit:integration-heavy` (vitest.integration-heavy.config.ts), as the parallel
 * `integration-heavy` job on every pull request and push to main, and in the release workflow. The tests themselves are
 * unchanged apart from raised per-test timeouts. The slowness belongs to the TypeScript kernel, which stays frozen as
 * the parity referee while the kernel moves to Rust.
 *
 * Read by vitest.config.ts (excluded there) and vitest.integration-heavy.config.ts (included there); checked by
 * tools/ci-gate-alignment-core.mjs (every entry exists, no duplicates, both configs use the list).
 */
export const INTEGRATION_HEAVY_TESTS = [
  'src/lib/symbolic-engine/integration/core/balanced-torsion.test.ts',
  'src/lib/symbolic-engine/integration/core/construction-height-subsidiary.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-decision-foundations.test.ts',
  'src/lib/symbolic-engine/integration/core/hyperelliptic-torsion-replay.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-geometric-decision.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-torsion-authority.test.ts',
  'src/lib/symbolic-engine/integration/core/genus-one-torsion.test.ts',
  'src/lib/symbolic-engine/integration/core/balanced-integration.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-integration-foundations.test.ts',
  'src/lib/symbolic-engine/integration/core/genus-one-integration.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-lazy-decision.test.ts',
  'src/lib/symbolic-engine/integration/core/nested-arithmetic.test.ts',
  'src/lib/symbolic-engine/integration/core/ramified-torsion.test.ts',
  'src/lib/symbolic-engine/integration/core/recursive-rde-identities.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-reduction-geometry.test.ts',
  'src/lib/symbolic-engine/integration/core/genus-one-torsion-replay.test.ts',
  'src/lib/symbolic-engine/integration/core/transcendental-decision.test.ts',
  'src/lib/symbolic-engine/integration/core/reduced-cantor.test.ts',
  'src/lib/symbolic-engine/integration/core/genus-one-coordinates.test.ts',
  'src/lib/symbolic-engine/integration-lowrisk-unlocks.test.ts',
];
