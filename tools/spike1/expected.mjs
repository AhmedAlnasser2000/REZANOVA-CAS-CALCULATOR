#!/usr/bin/env node
// W0A-2 SPIKE1: runs every case once on the TypeScript engine and writes benchmarks/spike1/expected.json, the
// canonical outputs the Rust port must reproduce exactly. Needs `node tools/spike1/build.mjs` first.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const { prepareSpikeCase } = await import(pathToFileURL(path.join(root, 'benchmarks/spike1/build/ts-kernels.mjs')).href);
const { cases } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/cases.json'), 'utf8'));
const outputs = {};
for (const c of cases) {
  const t0 = performance.now();
  outputs[c.id] = prepareSpikeCase(c).run();
  console.log(`${c.id}: ${(performance.now() - t0).toFixed(0)} ms`);
}
writeFileSync(path.join(root, 'benchmarks/spike1/expected.json'), `${JSON.stringify({ version: 1, outputs }, null, 1)}\n`);
console.log(`Wrote expected outputs for ${cases.length} cases.`);
