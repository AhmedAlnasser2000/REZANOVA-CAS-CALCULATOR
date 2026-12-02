#!/usr/bin/env node
// W0A-2 SPIKE1: turns benchmarks/spike1/results-*.json into the report's Markdown tables and the checkpoint verdict.
// Every results file present is included (node, chromium, native, and any browser run saved from the bench page,
// e.g. results-webkit.json). With --suffix NAME it reads the re-measure files results-*-NAME.json instead, and
// with --compare NAME it prints the baseline's and NAME's checkpoints side by side.
// Usage: node tools/spike1/report.mjs [--suffix NAME | --compare NAME] > summary.md
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { checkpoint, speedups } from './page/checkpoint.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const dir = path.join(root, 'benchmarks/spike1');
const { cases } = JSON.parse(readFileSync(path.join(dir, 'cases.json'), 'utf8'));
const argv = process.argv.slice(2);
const option = (flag) => (argv.indexOf(flag) >= 0 ? argv[argv.indexOf(flag) + 1] : undefined);
const suffix = option('--suffix');
const compare = option('--compare');
const KNOWN = ['node', 'chromium', 'native'];
/** Result files of the baseline (no suffix; any browser run) or of one suffix. */
function loadRuns(name) {
  return readdirSync(dir).filter((f) => {
    const m = /^results-(.+)\.json$/.exec(f);
    if (!m || m[1].startsWith('ops')) return false;
    if (name) return m[1].endsWith(`-${name}`);
    return KNOWN.includes(m[1]) || !m[1].includes('-');
  }).sort().map((f) => ({ file: f, ...JSON.parse(readFileSync(path.join(dir, f), 'utf8')) }));
}
const runs = loadRuns(suffix);
const native = runs.find((r) => r.runtime === 'native');
const engines = runs.filter((r) => r.runtime !== 'native');

const ms = (x) => (x === undefined ? '—' : x >= 100 ? x.toFixed(0) : x >= 10 ? x.toFixed(1) : x.toFixed(2));
const size = (b) => (b === undefined || b === null ? '—' : b >= 1048576 ? `${(b / 1048576).toFixed(1)} MiB` : `${Math.max(1, Math.round(b / 1024))} KiB`);
const times = (x) => (x === undefined ? '—' : `${x.toFixed(2)}×`);
const find = (results, id, engine) => results.find((r) => r.id === id && r.engine === engine);
const label = (run) => (run.runtime === 'node' ? `Node ${run.environment.node} (V8 ${run.environment.v8})`
  : run.runtime === 'chromium' ? `${run.environment.browser}` : `${run.runtime}: ${run.environment.userAgent ?? ''}`);

const out = [];
out.push('## Checkpoint (gate 1.5×: per kernel, geometric mean over medium and heavy cases, WebAssembly with crossing)', '');
out.push(`| Kernel | ${engines.map(label).join(' | ')} |`, `|---|${engines.map(() => '---').join('|')}|`);
const verdicts = engines.map((r) => checkpoint(r.results, cases));
for (const [i, kernel] of ['factor', 'cad', 'groebner'].entries()) {
  out.push(`| ${kernel} | ${verdicts.map((v) => {
    const k = v.kernels[i];
    return k.complete ? `${times(k.speedUp)} ${k.pass ? 'pass' : '**below gate**'} (bare ${times(k.speedUpWithoutCrossing)})` : 'incomplete';
  }).join(' | ')} |`);
}
out.push('', `Overall: ${verdicts.map((v, i) => `${label(engines[i])}: ${v.pass ? 'pass' : 'pause before W0C'}`).join('; ')}.`, '');

for (const run of engines) {
  out.push(`## ${label(run)}`, '');
  out.push('| Case | TS median / p95 ms | WASM+crossing median / p95 ms | WASM median / p95 ms | Speed-up (crossing) | Speed-up (bare) | n (TS/WASM) | Memory |');
  out.push('|---|---|---|---|---|---|---|---|');
  for (const s of speedups(run.results, cases)) {
    const ts = find(run.results, s.id, 'ts'), cr = find(run.results, s.id, 'wasm+crossing'), w = find(run.results, s.id, 'wasm');
    const memory = w ? `TS ${size(ts?.rssAboveBaselineBytes)} RSS; WASM heap ${size(w.peakHeapBytes)}, linear ${size(w.memoryBytes)}` : '—';
    out.push(`| ${s.id} | ${ms(ts?.medianMs)} / ${ms(ts?.p95Ms)} | ${ms(cr?.medianMs)} / ${ms(cr?.p95Ms)} | ${ms(w?.medianMs)} / ${ms(w?.p95Ms)} | ${times(s.speedCrossing)} | ${times(s.speedBare)} | ${ts?.n ?? '—'}/${w?.n ?? '—'} | ${memory.replace('TS — RSS; ', '')} |`);
  }
  out.push('');
}

if (native) {
  const node = engines.find((r) => r.runtime === 'node');
  out.push(`## Native (${native.environment.rustc})`, '');
  out.push('| Case | Native median / p95 ms | n | Peak heap | Peak RSS | vs TS on Node | vs WASM on Node |', '|---|---|---|---|---|---|---|');
  for (const c of cases) {
    const r = find(native.results, c.id, 'native');
    const ts = node && find(node.results, c.id, 'ts'), w = node && find(node.results, c.id, 'wasm');
    out.push(`| ${c.id} | ${ms(r?.medianMs)} / ${ms(r?.p95Ms)} | ${r?.n ?? '—'} | ${size(r?.peakHeapBytes)} | ${size(r?.peakRssBytes)} | ${times(ts && r ? ts.medianMs / r.medianMs : undefined)} | ${times(w && r ? w.medianMs / r.medianMs : undefined)} |`);
  }
  out.push('');
}
let ops;
try { ops = JSON.parse(readFileSync(path.join(dir, `results-ops${suffix ? `-${suffix}` : ''}.json`), 'utf8')); } catch { ops = undefined; }
if (ops) {
  out.push(`## Big-integer operations by size (V8 ${ops.v8} BigInt vs rezanova-bigint; ns per operation)`, '');
  out.push('| Operation | Bits | V8 BigInt | WASM (32-bit digits) | Native (64-bit digits) | WASM vs V8 | Native vs V8 |', '|---|---|---|---|---|---|---|');
  for (const r of ops.rows) {
    out.push(`| ${r.op} | ${r.bits} | ${r.v8NsPerOp.toFixed(0)} | ${r.wasmNsPerOp.toFixed(0)} | ${r.nativeNsPerOp.toFixed(0)} | ${times(r.v8NsPerOp / r.wasmNsPerOp)} | ${times(r.v8NsPerOp / r.nativeNsPerOp)} |`);
  }
  out.push('');
}
if (compare) {
  const before = loadRuns(undefined).filter((r) => r.runtime !== 'native');
  const after = loadRuns(compare).filter((r) => r.runtime !== 'native');
  const verdict = (list, runtime) => { const r = list.find((x) => x.runtime === runtime); return r && checkpoint(r.results, cases); };
  out.length = 0;
  out.push(`## Checkpoint: W0A-2 baseline against ${compare}`, '');
  out.push('| Kernel | Node (baseline) | Node (' + compare + ') | Chromium (baseline) | Chromium (' + compare + ') |', '|---|---|---|---|---|');
  for (const [i, kernel] of ['factor', 'cad', 'groebner'].entries()) {
    const cell = (v) => { const k = v?.kernels[i]; return k?.complete ? `${times(k.speedUp)} ${k.pass ? 'pass' : '**below gate**'}` : '—'; };
    out.push(`| ${kernel} | ${cell(verdict(before, 'node'))} | ${cell(verdict(after, 'node'))} | ${cell(verdict(before, 'chromium'))} | ${cell(verdict(after, 'chromium'))} |`);
  }
  out.push('', '| Case | Node TS/WASM+crossing (baseline) | Node (' + compare + ') | Chromium (baseline) | Chromium (' + compare + ') |', '|---|---|---|---|---|');
  const row = (list, runtime, id) => {
    const r = list.find((x) => x.runtime === runtime);
    const s = r && speedups(r.results, cases).find((x) => x.id === id);
    return s?.speedCrossing ? `${ms(s.ts)} / ${ms(s.crossing)} = ${times(s.speedCrossing)}` : '—';
  };
  for (const c of cases) out.push(`| ${c.id} | ${row(before, 'node', c.id)} | ${row(after, 'node', c.id)} | ${row(before, 'chromium', c.id)} | ${row(after, 'chromium', c.id)} |`);
}
console.log(out.join('\n'));
