// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './e2e',
  testMatch: '**/*.spec.ts',
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 120_000,
  expect: {
    timeout: 10_000,
  },
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'retain-on-failure',
    // The built app registers its offline service worker (OFFLINE1). A worker answering from its cache would bypass
    // the network mocks other specs use, so only e2e/offline-app.spec.ts allows it.
    serviceWorkers: 'block',
  },
  webServer: {
    command: 'npm run preview:test',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: true,
    timeout: 120_000,
  },
  projects: [
    {
      name: 'chromium',
      use: {
        ...devices['Desktop Chrome'],
      },
    },
    {
      // WebKit proxy for the packaged WebKitGTK webview; runs only @gpu specs.
      name: 'webkit',
      grep: /@gpu/,
      use: {
        ...devices['Desktop Safari'],
      },
    },
  ],
});
