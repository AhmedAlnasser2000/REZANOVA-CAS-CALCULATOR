// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { defineConfig, mergeConfig } from 'vitest/config';
import viteConfig from './vite.config';

export default mergeConfig(
  viteConfig,
  defineConfig({
    test: {
      environment: 'jsdom',
      include: ['src/**/*.ui.test.ts', 'src/**/*.ui.test.tsx'],
      maxWorkers: 2,
      setupFiles: ['src/test/setup-ui.ts'],
      reporters: ['default'],
      testTimeout: 30000,
      css: true,
      clearMocks: true,
      restoreMocks: true,
    },
  }),
);
