// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The engine loader's browser check page (W0C-1 PORT1, spec §7), served on its own; never part of the app's build.
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const here = fileURLToPath(new URL('.', import.meta.url));
const repo = fileURLToPath(new URL('../../..', import.meta.url));

export default defineConfig({
  root: here,
  clearScreen: false,
  server: { host: '127.0.0.1', port: 4181, strictPort: true, fs: { allow: [repo] } },
});
