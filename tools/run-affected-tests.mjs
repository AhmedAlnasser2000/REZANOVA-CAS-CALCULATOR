#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Runs only the unit and UI tests a change affects (owner, 2026-12-10, PORT4 G6; AGENTS.md "Resource-Safe
// Verification Policy"): Vitest's own impact selection follows the import graph from the files changed since the merge
// base with origin/main (committed, staged, modified and untracked), so a shared module pulls in every test that imports
// it and an isolated workspace only its own. `--list` prints the selected test files without running them;
// `--base <ref>` compares with that ref. The full unit and UI suites run once, in the pull request's CI.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
let base = 'origin/main';
let list = false;
for (let i = 0; i < args.length; i += 1) {
  if (args[i] === '--list') list = true;
  else if (args[i] === '--base' && args[i + 1]) base = args[(i += 1)];
  else {
    console.error(`unknown option ${args[i]} (use --list or --base <ref>)`);
    process.exit(2);
  }
}

function run(command, commandArgs) {
  console.log(`\n== ${command} ${commandArgs.join(' ')}`);
  const result = spawnSync(command, commandArgs, { cwd: root, stdio: 'inherit' });
  if (result.status !== 0) process.exit(result.status ?? 1);
}

// The WebAssembly modules the tests load, as `test:unit` builds them (each one incremental).
const builds = ['tools/build-input-wasm.mjs', 'tools/build-integration-wasm.mjs', 'tools/build-equation-wasm.mjs'];
const vitest = path.join(root, 'node_modules', 'vitest', 'vitest.mjs');
const configs = [
  ['unit', [], '4'],
  ['UI', ['--config', 'vitest.ui.config.ts'], '2'],
];

console.log(`Tests affected by the change since ${base} (owner, 2026-12-10; the full suites run in the pull request's CI).`);
if (list) {
  for (const [, config] of configs) run(process.execPath, [vitest, 'list', ...config, '--changed', base, '--filesOnly']);
} else {
  for (const build of builds) if (existsSync(path.join(root, build))) run(process.execPath, [build]);
  for (const [, config, workers] of configs) run(process.execPath, [vitest, 'run', ...config, '--changed', base, '--passWithNoTests', `--maxWorkers=${workers}`]);
}
