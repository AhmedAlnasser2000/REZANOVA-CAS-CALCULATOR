#!/usr/bin/env node
// W0A-2 SPIKE1: times every case on TypeScript and WebAssembly in Node (a fresh process per case, engines
// interleaved; TypeScript's memory from a second fresh process) and on the native release build (a fresh process
// per case). Writes benchmarks/spike1/results-node.json and
// results-native.json. Needs `node tools/spike1/build.mjs` first. The WebAssembly build is SIMD where Node supports it
// unless --wasm forces one (W0A-3 part 2c); runs only on package.json's Node version.
// Usage: node tools/spike1/run-node.mjs [--suffix NAME] [--wasm plain|simd] [case-id…]
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { requireTimingNode, takeWasmOption } from '../wasm-builds.mjs';
import { pickBuild } from './page/wasm-runner.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2);
requireTimingNode();
const wasmBuild = pickBuild(takeWasmOption(args));
const suffixAt = args.indexOf('--suffix');
// --suffix NAME writes results-*-NAME.json (a re-measure kept beside the W0A-2 baseline).
const suffix = suffixAt >= 0 ? `-${args.splice(suffixAt, 2)[1]}` : '';
const only = args;
const { cases } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/cases.json'), 'utf8'));
const selected = cases.filter((c) => only.length === 0 || only.includes(c.id));
const native = path.join(root, 'crates/target/release/spike-native');
const environment = {
  date: new Date().toISOString(),
  node: process.version,
  v8: process.versions.v8,
  wasmBuild,
  cpu: os.cpus()[0]?.model ?? 'unknown',
  cores: os.cpus().length,
  platform: `${os.platform()} ${os.release()}`,
  rustc: execFileSync('rustc', ['--version'], { cwd: path.join(root, 'crates') }).toString().trim(),
};
const nodeResults = [];
const nativeResults = [];
const child = (id, mode) => JSON.parse(execFileSync(process.execPath, ['--expose-gc', path.join(root, 'tools/spike1/node-child.mjs'), id, mode, wasmBuild], { maxBuffer: 1 << 26 }).toString().trim().split('\n').pop());
for (const c of selected) {
  const records = child(c.id, 'time');
  const memory = child(c.id, 'ts-memory')[0];
  for (const r of records) {
    if (r.engine === 'ts') r.rssAboveBaselineBytes = memory.rssAboveBaselineBytes;
    nodeResults.push(r);
    console.log(`node   ${c.id.padEnd(18)} ${r.engine.padEnd(14)} median ${r.medianMs.toFixed(2).padStart(9)} ms  p95 ${r.p95Ms.toFixed(2).padStart(9)} ms  n=${r.n}`);
  }
  const line = execFileSync(native, ['--case', c.id], { cwd: path.join(root, 'crates'), maxBuffer: 1 << 26 }).toString().trim();
  const record = { ...JSON.parse(line), kernel: c.kernel, size: c.size };
  delete record.runtime;
  nativeResults.push(record);
  console.log(`native ${c.id.padEnd(18)} ${'native'.padEnd(14)} median ${record.medianMs.toFixed(2).padStart(9)} ms  p95 ${record.p95Ms.toFixed(2).padStart(9)} ms  n=${record.n}`);
}
const write = (file, runtime, results) => writeFileSync(path.join(root, 'benchmarks/spike1', file), `${JSON.stringify({ version: 1, runtime, environment, results }, null, 1)}\n`);
write(`results-node${suffix}.json`, 'node', nodeResults);
write(`results-native${suffix}.json`, 'native', nativeResults);
console.log(`Wrote benchmarks/spike1/results-node${suffix}.json and results-native${suffix}.json`);
