// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The engine loader in a real browser (W0C-1 PORT1): `npm run test:equation-engine` builds the modules first.
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 120_000,
  use: { baseURL: 'http://127.0.0.1:4181', trace: 'retain-on-failure' },
  webServer: {
    command: 'npx vite --config tools/equation-port/browser/vite.config.ts',
    cwd: '../../..',
    url: 'http://127.0.0.1:4181/index.html',
    reuseExistingServer: true,
    timeout: 120_000,
  },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
});
