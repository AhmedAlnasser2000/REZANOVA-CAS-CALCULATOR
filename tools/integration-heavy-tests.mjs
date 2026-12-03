/**
 * The slow Integration lane (CI-LANES1, widened by CI-LANES2; user decisions 2026-12-03).
 *
 * Every test of Integration's rebuilt kernel (src/lib/symbolic-engine/integration/core/), the frozen TypeScript referee
 * for the Rust port. They are excluded from ci-linux's unit step and run here instead: `npm run
 * test:unit:integration-heavy` (vitest.integration-heavy.config.ts, 300 s per test), as two parallel shards of the
 * `integration-heavy` CI job on every pull request and push to main, and unsharded in the release workflow.
 *
 * Why the whole kernel: run 47026611254 was killed after 395 of 641 files and run 47034969188 after 531, and each found
 * slow kernel files the other had not reached, so a measured list kept missing files. The kernel is frozen, so its
 * tests only need to keep passing, not to sit in the fast lane.
 *
 * Read by vitest.config.ts (excluded there) and vitest.integration-heavy.config.ts (included there); checked by
 * tools/ci-gate-alignment-core.mjs (each pattern matches test files, and both configs use the list).
 */
export const INTEGRATION_HEAVY_TESTS = [
  'src/lib/symbolic-engine/integration/core/**/*.test.ts',
];
