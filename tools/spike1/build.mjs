#!/usr/bin/env node
// W0A-2 SPIKE1: builds everything the runners and the bench page load into benchmarks/spike1/build/ (not committed):
// the TypeScript kernels bundle (esbuild, one bundle for Node and browsers), the WebAssembly harness (release) in both
// builds, plain and SIMD (W0A-3 part 2c), the native harness binary, and the bench page with its worker.
// Usage: node tools/spike1/build.mjs [--no-native]
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { buildEnv, wasmFile } from '../wasm-builds.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const build = path.join(root, 'benchmarks/spike1/build');
const crates = path.join(root, 'crates');
mkdirSync(build, { recursive: true });

function run(command, args, cwd, env = process.env) {
  const result = spawnSync(command, args, { cwd, stdio: 'inherit', env });
  if (result.status !== 0) throw new Error(`${command} ${args.join(' ')} failed`);
}

run(path.join(root, 'node_modules/.bin/esbuild'), [
  'src/lib/symbolic-engine/equation/core/bench/spike1-kernels.ts',
  '--bundle', '--format=esm', '--platform=neutral', `--outfile=${path.join(build, 'ts-kernels.mjs')}`,
], root);
for (const [wasmBuild, file] of [['plain', 'rezanova_spike.wasm'], ['simd', 'rezanova_spike.simd.wasm']]) {
  run('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-spike', '--lib'], crates, buildEnv(wasmBuild));
  copyFileSync(wasmFile('rezanova_spike', wasmBuild), path.join(build, file));
}
if (!process.argv.includes('--no-native')) {
  run('cargo', ['build', '--release', '-p', 'rezanova-spike', '--bin', 'spike-native'], crates);
}
for (const file of ['index.html', 'worker.mjs', 'wasm-runner.mjs', 'protocol.mjs', 'checkpoint.mjs']) {
  copyFileSync(path.join(root, 'tools/spike1/page', file), path.join(build, file));
}
// The page reads the cases and expected outputs next to itself.
for (const file of ['cases.json', 'expected.json']) {
  try { writeFileSync(path.join(build, file), readFileSync(path.join(root, 'benchmarks/spike1', file))); } catch { /* expected.json may not exist yet */ }
}
console.log(`Built ${path.relative(root, build)}`);
