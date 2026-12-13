#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The module rule of Graphing's kernel crate (K1 specification §5): run by `npm run test:rust-core`.
import { MODULES, checkGraphModules } from './graph-kernel-rules-core.mjs';

const errors = checkGraphModules({ rootDir: process.cwd() });
if (errors.length === 0) {
  console.log(`Graphing's kernel modules import only what the specification allows (${Object.entries(MODULES).map(([name, may]) => `${name}: ${may.join(', ') || 'none'}`).join('; ')}).`);
} else {
  for (const error of errors) console.error(error);
  process.exitCode = 1;
}
