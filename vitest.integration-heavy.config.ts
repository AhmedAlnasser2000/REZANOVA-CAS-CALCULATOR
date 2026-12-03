import { configDefaults, defineConfig } from 'vitest/config'
import { INTEGRATION_HEAVY_TESTS } from './tools/integration-heavy-tests.mjs'

// The slow Integration lane (CI-LANES1): only the files listed in tools/integration-heavy-tests.mjs.
export default defineConfig({
  test: {
    environment: 'node',
    include: [...INTEGRATION_HEAVY_TESTS],
    exclude: [...configDefaults.exclude],
    maxWorkers: 4,
    reporters: ['default'],
    testTimeout: 300000,
  },
})
