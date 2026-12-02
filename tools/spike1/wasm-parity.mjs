#!/usr/bin/env node
// W0A-2 SPIKE1: checks the real WebAssembly build of rezanova-spike (32-bit digits) against TypeScript's expected
// outputs on the small and medium cases (all cases with --all). Part of `npm run test:rust-core`.
// Usage: node tools/spike1/wasm-parity.mjs [--all] [path/to/rezanova_spike.wasm]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createWasmRunner } from './page/wasm-runner.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2);
const all = args.includes('--all');
const wasmPath = args.find((a) => a !== '--all') ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_spike.wasm');
const { cases } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/cases.json'), 'utf8'));
const { outputs } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/expected.json'), 'utf8'));
const runner = await createWasmRunner(readFileSync(wasmPath));
let failed = 0;
let checked = 0;
for (const c of cases) {
  if (!all && c.size !== 'small' && c.size !== 'medium') continue;
  runner.load(c);
  runner.run();
  const ok = runner.output() === outputs[c.id];
  checked++;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${c.id}`);
}
if (failed > 0 || checked === 0) {
  console.error(`WebAssembly parity: ${failed} of ${checked} cases differ from TypeScript's output`);
  process.exit(1);
}
console.log(`WebAssembly parity: ${checked} cases match TypeScript's output.`);
