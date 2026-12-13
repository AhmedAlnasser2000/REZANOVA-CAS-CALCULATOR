#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Builds Equation's engine module for the loader's checks (W0C-1 PORT1, spec §7): the product module in both
// WebAssembly builds and the test-only harness module (plain), each into its own target directory
// (tools/wasm-builds.mjs). Cargo does nothing when a module is up to date.
import { spawnSync } from 'node:child_process';
import { buildEnv, crates, harnessEnv, harnessFile, wasmFile } from '../wasm-builds.mjs';

const base = ['build', '--release', '--quiet', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-equation-wasm', '--lib'];
for (const [label, args, env] of [
  ['plain', base, buildEnv('plain')],
  ['SIMD', base, buildEnv('simd')],
  ['harness', [...base, '--features', 'harness'], harnessEnv('plain')],
]) {
  const r = spawnSync('cargo', args, { cwd: crates, env, stdio: 'inherit' });
  if (r.status !== 0) throw new Error(`cargo could not build the ${label} engine module`);
}
export const ENGINE_MODULES = {
  plain: wasmFile('rezanova_equation_wasm', 'plain'),
  simd: wasmFile('rezanova_equation_wasm', 'simd'),
  harness: harnessFile('rezanova_equation_wasm', 'plain'),
};
console.log(JSON.stringify(ENGINE_MODULES));
