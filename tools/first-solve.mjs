// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// CORE-ALLOC1 (docs/architecture/engine/core-alloc1-spec.md §6): how long does the first solve after opening a page take,
// without and with the engine pool's rehearsal? Each time is taken in a new browser: the module is compiled once, a
// worker gets it ready, and one typed problem is solved for the first time. Rehearsed means that another worker solved
// the practice problem first. The core benchmark cannot see this: it times code the browser has already optimized.
//
//   npm run build:equation-wasm && npm run build:integration-wasm    # the modules the app loads
//   node tools/first-solve.mjs                                       # both engines, 8 problems each
//   node tools/first-solve.mjs --engine equation --practice w2-sys-003    # try another practice problem
//
// It needs a quiet machine and never runs in CI. Set SPIKE_CHROMIUM if Playwright's own Chromium is not installed.
import { execSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { EQUATION_REHEARSAL, INTEGRATION_REHEARSAL } from '../src/lib/wasm-engine/rehearsal.ts';
import { fastest, loadProblems } from './core-bench-core.mjs';
import { requireTimingNode, root } from './wasm-builds.mjs';

const ENGINES = {
  equation: { prefix: 'req', file: 'src/lib/new-equation/generated/rezanova-equation-simd.wasm', rehearsal: EQUATION_REHEARSAL.input },
  integration: { prefix: 'rint', file: 'src/lib/calculus/new-integration/generated/rezanova-integration-simd.wasm', rehearsal: INTEGRATION_REHEARSAL.input },
};
const ISOLATED = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' };
/** One engine instance per worker, as the app's (src/lib/wasm-engine/engine.worker.ts); it posts each solve's time. */
const WORKER = `onmessage = async ({ data: { module, prefix, inputs } }) => {
  const env = {};
  for (const i of WebAssembly.Module.imports(module)) env[i.name] = i.kind === 'memory' ? new WebAssembly.Memory({ initial: 64, maximum: 16384 }) : () => {};
  const x = (await WebAssembly.instantiate(module, { env })).exports;
  postMessage(inputs.map((input) => {
    const bytes = new TextEncoder().encode(input), start = performance.now(), ptr = x[prefix + '_alloc'](bytes.length);
    new Uint8Array(env.memory.buffer, ptr, bytes.length).set(bytes);
    x[prefix + '_solve'](ptr, bytes.length);
    return performance.now() - start;
  }));
};`;

const geometricMean = (v) => Math.exp(v.reduce((a, x) => a + Math.log(x), 0) / v.length);

/** In the page: the time of the first solve of `input`, after `practice` ran in another worker (if any). */
async function firstSolve({ prefix, input, practice }) {
  const module = await WebAssembly.compileStreaming(fetch('/engine.wasm'));
  const solve = (inputs) => new Promise((resolve, reject) => {
    const worker = new Worker('/worker.js');
    worker.onmessage = (e) => { worker.terminate(); resolve(e.data); };
    worker.onerror = reject;
    worker.postMessage({ module, prefix, inputs });
  });
  if (practice) {
    await solve([practice]);
    await new Promise((r) => { setTimeout(r, 300); }); // a moment, as between opening a page and pressing Solve
  }
  return (await solve([input]))[0];
}

async function main() {
  requireTimingNode('first-solve');
  const { values: o } = parseArgs({ options: { engine: { type: 'string' }, practice: { type: 'string' }, rounds: { type: 'string', default: '3' }, problems: { type: 'string', default: '8' } } });
  const require = createRequire(import.meta.url);
  let playwright;
  try { playwright = require('playwright'); } catch { playwright = require(path.join(execSync('npm root -g').toString().trim(), 'playwright')); }
  const { problems } = loadProblems(root);
  for (const [name, engine] of Object.entries(ENGINES).filter(([n]) => !o.engine || n === o.engine)) {
    const module = readFileSync(path.join(root, engine.file));
    const server = createServer((request, response) => {
      const [type, body] = request.url === '/engine.wasm' ? ['application/wasm', module] : request.url === '/worker.js' ? ['text/javascript', WORKER] : ['text/html', '<!doctype html><title>first solve</title>'];
      response.writeHead(200, { 'Content-Type': type, 'Cache-Control': 'no-store', ...ISOLATED });
      response.end(body);
    });
    await new Promise((ready) => { server.listen(0, '127.0.0.1', ready); });
    const typed = problems.filter((p) => p.group === `${name}-typed`), step = Math.floor(typed.length / Number(o.problems));
    const sample = Array.from({ length: Number(o.problems) }, (_, i) => typed[i * step + (step >> 1)]);
    const practice = o.practice ? problems.find((p) => p.id === o.practice).input : engine.rehearsal;
    const times = sample.map(() => [[], []]);
    for (let round = 0; round < Number(o.rounds); round++) {
      for (const [i, p] of sample.entries()) {
        for (const rehearsed of round % 2 ? [1, 0] : [0, 1]) {
          const browser = await playwright.chromium.launch(process.env.SPIKE_CHROMIUM ? { executablePath: process.env.SPIKE_CHROMIUM } : {});
          const page = await browser.newPage();
          await page.goto(`http://127.0.0.1:${server.address().port}/`);
          times[i][rehearsed].push(await page.evaluate(firstSolve, { prefix: engine.prefix, input: p.input, practice: rehearsed ? practice : undefined }));
          await browser.close();
        }
      }
    }
    server.closeAllConnections();
    server.close();
    const best = times.map((t) => t.map((v) => fastest([v])));
    console.log(`${name}: first solve ${geometricMean(best.map((b) => b[0])).toFixed(1)} ms, rehearsed ${geometricMean(best.map((b) => b[1])).toFixed(1)} ms, ${geometricMean(best.map((b) => b[0] / b[1])).toFixed(2)}× (${sample.length} typed problems, best of ${o.rounds}; per problem ${best.map((b) => (b[0] / b[1]).toFixed(1)).join(' ')})`);
  }
}

main().catch((e) => { console.error(e.message); process.exit(1); });
