#!/usr/bin/env node
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0C-1: how fast the Rust port is against the frozen TypeScript engine, on the parity vectors (docs/architecture/
// equation/w0c1-port-spec.md §10). Not a CI check: timings depend on the machine.
//   npm run bench:equation-port
// For each vector set, the same vectors run in TypeScript (vite-node), native Rust (release) and both WebAssembly
// harness builds (Node), best of 3 timed passes after a warm-up pass each. Both engines narrow roots by bisection,
// the referee's method (Rust's product mode is faster still).
import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { crates, harnessEnv, harnessFile, root } from '../../wasm-builds.mjs';

const SETS = [
  { label: 'the base pipeline (PORT1)', file: 'crates/rezanova-equation/tests/vectors/base.tsv', op: 'poly', unit: 'polynomials' },
  { label: 'whole polynomial decisions, decide and verify (PORT2a)', file: 'crates/rezanova-equation/tests/vectors/polynomial.tsv', op: 'decide', unit: 'runs' },
  // Whole responses, by part (each written to a file of its own below): PORT2b's routes and the request checks,
  // PORT3's closed-form and constants routes, and PORT4's (the other routes, INPUT1's group 8 and the certified square
  // systems). The slow runs (responses-slow.tsv) are not timed again until their gate; their times are in spec §10.
  { label: 'whole responses with their previews (PORT2b): its routes and the request checks', file: '.task_tmp/equation-port/bench/port2b.tsv', op: 'respond', unit: 'requests' },
  { label: 'whole responses on the closed-form and constants routes (PORT3)', file: '.task_tmp/equation-port/bench/port3.tsv', op: 'respond', unit: 'requests' },
  { label: 'whole responses on CAD, parameters, systems, formulas and the real restriction (PORT4)', file: '.task_tmp/equation-port/bench/port4.tsv', op: 'respond', unit: 'requests' },
];
const out = path.join(root, '.task_tmp/equation-port/bench');
mkdirSync(out, { recursive: true });
const PARTS = { port2b: new Set(['polynomial', 'input-refused', 'complex-constraint', 'request']), port3: new Set(['closed-form', 'constants']) };
const lines = readFileSync(path.join(root, 'crates/rezanova-equation/tests/vectors/responses.tsv'), 'utf8').split('\n').filter(Boolean);
const partOf = line => {
  const name = line.split('\t')[0], route = JSON.parse(line.split('\t')[2]).route;
  if (name.startsWith('input1/') || name.startsWith('seeded/')) return 'port4';
  return Object.keys(PARTS).find(k => PARTS[k].has(route)) ?? 'port4';
};
for (const part of ['port2b', 'port3', 'port4']) writeFileSync(path.join(out, `${part}.tsv`), `${lines.filter(l => partOf(l) === part).join('\n')}\n`);

const run = (command, args, options = {}) => {
  const r = spawnSync(command, args, { cwd: root, stdio: ['ignore', 'inherit', 'inherit'], ...options });
  if (r.status !== 0) throw new Error(`${command} ${args.join(' ')} failed`);
};
for (const build of ['plain', 'simd']) {
  run('cargo', ['build', '--release', '--quiet', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-equation-wasm', '--lib', '--features', 'harness'], { cwd: crates, env: harnessEnv(build) });
}
run('cargo', ['build', '--release', '--quiet', '-p', 'rezanova-equation', '--example', 'bench'], { cwd: crates });

const read = file => new Map(readFileSync(file, 'utf8').split('\n').filter(Boolean).map(l => { const [n, t] = l.split('\t'); return [n, Number(t)]; }));
const sum = m => [...m.values()].reduce((a, b) => a + b, 0);
const quantile = (xs, q) => [...xs].sort((a, b) => a - b)[Math.floor(q * (xs.length - 1))];
const viteNode = path.join(root, 'node_modules/vite-node/dist/cli.mjs');
const nativeBench = path.join(crates, 'target/release/examples/bench');

for (const set of SETS) {
  const file = path.join(root, set.file), tag = `${path.basename(set.file, '.tsv')}-${set.op}`;
  const files = { ts: `${out}/${tag}-ts.tsv`, native: `${out}/${tag}-native.tsv`, plain: `${out}/${tag}-plain.tsv`, simd: `${out}/${tag}-simd.tsv` };
  run(process.execPath, [viteNode, '--root', root, 'tools/equation-port/bench/ts.ts', file, set.op, files.ts]);
  run(nativeBench, [file, set.op, files.native]);
  for (const build of ['plain', 'simd']) run(process.execPath, ['tools/equation-port/bench/wasm.mjs', harnessFile('rezanova_equation_wasm', build), file, set.op, files[build]]);
  const ts = read(files.ts), times = { native: read(files.native), plain: read(files.plain), simd: read(files.simd) };
  console.log(`\n${set.label}: ${ts.size} ${set.unit}, best of 3 after a warm-up pass`);
  console.log(`  TypeScript              ${sum(ts).toFixed(0).padStart(8)} ms`);
  for (const [label, key] of [['Rust native', 'native'], ['Rust WebAssembly', 'plain'], ['Rust WebAssembly SIMD', 'simd']]) {
    console.log(`  ${label.padEnd(22)}  ${sum(times[key]).toFixed(0).padStart(8)} ms   ${(sum(ts) / sum(times[key])).toFixed(1)}× faster in all`);
  }
  const ratios = [...ts].map(([n, t]) => t / times.plain.get(n));
  const slowest = [...ts].sort((a, b) => b[1] - a[1])[0];
  console.log(`  each one, TypeScript ÷ WebAssembly: median ${quantile(ratios, 0.5).toFixed(2)}×, top tenth from ${quantile(ratios, 0.9).toFixed(2)}×,`
    + ` lowest ${Math.min(...ratios).toFixed(2)}× (${ratios.filter(r => r < 1).length} of ${ratios.length} slower in Rust)`);
  console.log(`  slowest in TypeScript: ${slowest[0]}, ${slowest[1].toFixed(0)} ms (WebAssembly ${times.plain.get(slowest[0]).toFixed(0)} ms);`
    + ` without it ${(sum(ts) - slowest[1]).toFixed(0)} ms against ${(sum(times.plain) - times.plain.get(slowest[0])).toFixed(0)} ms`);
}
