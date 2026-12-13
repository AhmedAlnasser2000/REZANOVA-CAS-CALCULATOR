// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The MathLive prototype pages (W0A-5 MATHLIVE1), served on their own; never part of the app's build.
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const here = fileURLToPath(new URL('.', import.meta.url));
const repo = fileURLToPath(new URL('../..', import.meta.url));

export default defineConfig({
  root: here,
  clearScreen: false,
  server: { host: '127.0.0.1', port: 4180, strictPort: true, fs: { allow: [repo] } },
});
