// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The slow Integration lane (CI-LANES1, widened by CI-LANES2, split by CI-LANES4; user decisions 2026-12-03).
 *
 * Every test of Integration's rebuilt kernel (src/lib/symbolic-engine/integration/core/), the frozen TypeScript referee
 * for the Rust port. They are excluded from ci-linux's unit step and run here instead: `npm run
 * test:unit:integration-heavy` (vitest.integration-heavy.config.ts, 900 s per test), as four time-balanced parallel
 * shards of the `integration-heavy` CI job on every pull request and push to main (tools/integration-heavy-shards.mjs),
 * and unsharded in the release workflow.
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

/**
 * The slow cases (SLOW-CASES, CI-LANES4; user decisions 2026-12-03): kernel files that each take longer on CI than a
 * whole balanced shard (39.6, 19.4 and 17.7 minutes in run 47163805335). They leave the slow lane, so no pull request
 * waits for them, and run on their own: `npm run test:unit:integration-slow` (vitest.integration-slow.config.ts) in the
 * "Integration slow cases" workflow, by hand or when a pull request changes them or their lane. Whether they pass does
 * not hold anything up until SLOW-CASES fixes them; how often they run is decided after their results. Releases leave
 * them out too.
 *
 * Excluded by vitest.integration-heavy.config.ts and included by vitest.integration-slow.config.ts; checked by
 * tools/ci-gate-alignment-core.mjs (each file exists inside the lane, and both configs use the list).
 */
export const INTEGRATION_SLOW_TESTS = [
  'src/lib/symbolic-engine/integration/core/algebraic-decision-divisors.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-decision-order29.test.ts',
  'src/lib/symbolic-engine/integration/core/algebraic-torsion-order29.test.ts',
];
