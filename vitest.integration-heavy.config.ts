import { configDefaults, defineConfig } from 'vitest/config'
import { INTEGRATION_HEAVY_TESTS } from './tools/integration-heavy-tests.mjs'

// The slow Integration lane (CI-LANES1): only the files listed in tools/integration-heavy-tests.mjs.
// The 900 s default (CI-LANES3) is a stopgap: on CI's runners several referee tests take 5-21 minutes. The owner's
// condition is that those slow cases get fixed later (.memory/open-questions.md, "slow referee tests").
export default defineConfig({
  test: {
    environment: 'node',
    include: [...INTEGRATION_HEAVY_TESTS],
    exclude: [...configDefaults.exclude],
    maxWorkers: 4,
    reporters: ['default'],
    testTimeout: 900000,
  },
})
