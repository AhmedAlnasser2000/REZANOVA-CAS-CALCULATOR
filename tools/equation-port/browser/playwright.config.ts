// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The engine loader in a real browser (W0C-1 PORT1): `npm run test:equation-engine` builds the modules first.
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './tests',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  // Every ordinary response vector runs through the pool (W0C-2 PARITY1: 5,685 of them, about two and a half minutes).
  timeout: 300_000,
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
