#!/usr/bin/env node
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// GRAPH-KERNEL1 K1: checks Graphing's WebAssembly module (rezanova-graph-wasm) in Node with built-ins only (the
// rust-core CI job installs no npm packages); docs/architecture/graphing/k1-core-spec.md G3 to G5.
// - Harness module (built with the test-only `harness` feature): the rounding replay (G3), the interval replay (G4) and
//   the tape replay (G5) return the digests pinned in crates/rezanova-graph-wasm/tests/ (round-digest.txt,
//   interval-digest.txt, tape-digest.txt), the same
//   ones the native test checks for both digit sizes. So the kernel's rounded bounds, its intervals and their
//   decorations are the same bits natively and in this WebAssembly build.
// - With --product: the module the app will load imports nothing, exports exactly the product functions and holds
//   nothing of the replay.
//
// Usage: node tools/graph-kernel-parity.mjs [--product] <rezanova_graph_wasm.wasm>
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const product = args.includes('--product');
const file = args.find(a => !a.startsWith('--'));
if (!file) throw new Error('usage: graph-kernel-parity.mjs [--product] <module.wasm>');
const fail = message => { console.error(`FAIL ${message}`); process.exit(1); };
const PRODUCT = ['rg_version'];

const module = new WebAssembly.Module(readFileSync(file));
const imports = WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}:${i.kind}`);
if (imports.length !== 0) fail(`the module imports ${imports.join()}; the kernel takes nothing from its host`);
const exported = WebAssembly.Module.exports(module).filter(e => e.kind === 'function').map(e => e.name).sort();

if (product) {
  if (exported.join() !== PRODUCT.join()) fail(`the product module exports ${exported.join()}, not ${PRODUCT.join()}`);
  console.log(`Graphing's product module: no imports; exports ${exported.join(', ')}.`);
} else {
  const exports = new WebAssembly.Instance(module, {}).exports;
  // Each replay with its pinned line: "<rounds> <16 hexadecimal digits>".
  const replays = [['rounding', 'rg_round_digest', 'round-digest.txt'], ['interval', 'rg_interval_digest', 'interval-digest.txt'], ['tape', 'rg_tape_digest', 'tape-digest.txt']];
  for (const [name, entry, pinnedFile] of replays) {
    const [count, pinned, ...rest] = readFileSync(path.join(root, 'crates/rezanova-graph-wasm/tests', pinnedFile), 'utf8').trim().split(/\s+/);
    if (rest.length !== 0 || !/^[1-9]\d*$/.test(count) || !/^[0-9a-f]{16}$/.test(pinned)) fail(`${pinnedFile} is not "<rounds> <16 hexadecimal digits>"`);
    if (typeof exports[entry] !== 'function') fail(`the module has no ${entry}: build it with --features harness`);
    const digest = BigInt.asUintN(64, exports[entry](Number(count))).toString(16).padStart(16, '0');
    if (digest !== pinned) fail(`the ${name} replay of ${count} rounds gives ${digest} in this module and ${pinned} natively`);
    console.log(`Graphing's ${name} replay: ${count} rounds give ${digest}, the digest pinned natively.`);
  }
}
