// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { configDefaults, defineConfig } from 'vitest/config'
import { INTEGRATION_SLOW_TESTS } from './tools/integration-heavy-tests.mjs'

// The slow cases (SLOW-CASES, CI-LANES4): kernel files that each take longer than a whole shard of the slow lane. They
// run on their own, in the "Integration slow cases" workflow, so no pull request waits for them. Same limits as the
// slow lane (900 s per test; the divisors file sets its own 1,800 s limits).
export default defineConfig({
  test: {
    environment: 'node',
    include: [...INTEGRATION_SLOW_TESTS],
    exclude: [...configDefaults.exclude],
    maxWorkers: 4,
    reporters: ['default'],
    testTimeout: 900000,
  },
})
