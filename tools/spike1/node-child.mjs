#!/usr/bin/env node
// W0A-2 SPIKE1: one case in this fresh Node process; prints one JSON line with its result records.
//   time:      TypeScript and both WebAssembly engines, interleaved (protocol.mjs).
//   ts-memory: one checked TypeScript run; peak RSS above the idle baseline taken after loading and preparing.
// Usage: node --expose-gc tools/spike1/node-child.mjs <case-id> <time|ts-memory> [plain|simd]
//   The WebAssembly build is SIMD where Node supports it unless the third argument forces one (W0A-3 part 2c).
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const build = path.join(root, 'benchmarks/spike1/build');
const load = (file) => import(pathToFileURL(path.join(build, file)).href);
const [id, mode, force] = process.argv.slice(2);
const { cases } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/cases.json'), 'utf8'));
const { outputs } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/expected.json'), 'utf8'));
const c = cases.find((x) => x.id === id);
if (!c || !(mode === 'time' || mode === 'ts-memory')) throw new Error(`usage: node-child <case-id> <time|ts-memory> (got ${id} ${mode})`);
const { prepareSpikeCase } = await load('ts-kernels.mjs');
const prepared = prepareSpikeCase(c);

let records;
if (mode === 'time') {
  const { measureInterleaved } = await load('protocol.mjs');
  const { createWasmRunner, measureCase, pickBuild, buildFile } = await load('wasm-runner.mjs');
  const wasmBuild = pickBuild(force);
  const runner = await createWasmRunner(readFileSync(path.join(build, buildFile(wasmBuild))));
  records = measureCase(prepared, runner, c, outputs[id], measureInterleaved).map((r) => ({ ...r, wasmBuild }));
} else {
  globalThis.gc?.();
  const baseline = process.memoryUsage().rss;
  if (prepared.run() !== outputs[id]) throw new Error(`${id}: output differs from TypeScript's expected output`);
  records = [{ engine: 'ts', rssAboveBaselineBytes: Math.max(0, process.resourceUsage().maxRSS * 1024 - baseline) }];
}
console.log(JSON.stringify(records.map((r) => ({ id, kernel: c.kernel, size: c.size, ...r }))));
