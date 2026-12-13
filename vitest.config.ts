// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { configDefaults, defineConfig } from 'vitest/config'
import { INTEGRATION_HEAVY_TESTS } from './tools/integration-heavy-tests.mjs'

export default defineConfig({
  test: {
    environment: 'node',
    include: ['src/**/*.test.ts'],
    exclude: [...configDefaults.exclude, ...INTEGRATION_HEAVY_TESTS],
    maxWorkers: 4,
    reporters: ['default'],
    testTimeout: 250000,
  },
})
