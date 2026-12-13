// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The engine loader in a real browser (W0C-1 PORT1, spec §7): the shared pool with real workers, Equation's product
// module (plain or SIMD, as the platform allows) and the test-only harness module. `window.engineCheck()` returns
// what tools/equation-port/browser/tests/engine.spec.ts asserts. PORT2b (spec §12): every response vector runs through
// the pool, a fresh worker each, with its preview posted before the answer; a refusal has no preview.
// PORT3 (spec §13): the ordinary file holds the closed-form and constants runs too (the slow ones run nowhere until their gate).
// PORT4 (spec §14): every route, INPUT1's group 8 and the certified square systems.
import plain from '../../../crates/target/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import simd from '../../../crates/target/simd/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import harness from '../../../crates/target/harness/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../../../src/lib/wasm-engine/equation';
import { PAGE_BYTES, chooseBuild, compileEngine } from '../../../src/lib/wasm-engine/module';
import { EnginePool, type WorkerLike } from '../../../src/lib/wasm-engine/pool';
import { validateCanonicalResultDocument } from '../../../src/lib/result-contract/current';
import vectorsText from '../../../crates/rezanova-equation/tests/vectors/responses.tsv?raw';
import { meaningDiffers, responseVectors } from '../response-meaning';

let created = 0;
const withTest = [...EQUATION_CALLABLE, 'test'];
const createWorker = () => {
  created++;
  return new Worker(new URL('../../../src/lib/wasm-engine/engine.worker.ts', import.meta.url), { type: 'module' }) as unknown as WorkerLike;
};
const solveRequest = (targets: string[]) => JSON.stringify({ rows: [{ kind: 'relation', json: ['Equal', ['Power', 'x', 2], 4], symbols: ['x'], signs: ['eq'], source: 0 }], input: [{ math: 'x^2=4' }], targets, domain: 'real', limits: { work: 20_000_000_000, allocation: 1_000_000_000_000 }, digits: 6 });
const request = solveRequest(['x']);
/** x as a parameter with no target: the parametric route, which refuses it ("several target variables"). */
const parametric = solveRequest([]);

/** Every response vector through the product pool: what differs (the first few), previews, and the preview order. */
async function responses(product: EnginePool) {
  const differ: string[] = [];
  let previews = 0, outOfOrder = 0;
  const vectors = responseVectors(vectorsText);
  for (const v of vectors) {
    const events: string[] = [], heard: string[] = [];
    const outcome = await product.run('solve', JSON.stringify(v.request), undefined, text => { events.push('preview'); heard.push(text); });
    events.push('answer');
    if (events.indexOf('answer') !== events.length - 1) outOfOrder++;
    previews += heard.length;
    if (outcome.kind !== 'answer' || outcome.status !== 0) { differ.push(`${v.name}: ${outcome.kind}`); continue; }
    const document = (JSON.parse(outcome.text) as { document: unknown }).document;
    const checked = validateCanonicalResultDocument(document);
    const why = checked.ok ? meaningDiffers(v, outcome.text, heard) : `the schema-7 validator: ${checked.failure.message}`;
    if (why) differ.push(`${v.name}: ${why}`);
  }
  return { count: vectors.length, differ: differ.slice(0, 5), differing: differ.length, previews, outOfOrder };
}

async function engineCheck() {
  const build = chooseBuild();
  const product = new EnginePool({ engine: () => compileEngine({ plain, simd }), createWorker, maximumBytes: EQUATION_MEMORY_MAXIMUM_BYTES, prefix: EQUATION_EXPORT_PREFIX, callable: EQUATION_CALLABLE });
  const order: string[] = [];
  const answer = await product.run('solve', request, undefined, () => order.push('preview'));
  order.push('answer');
  const outcomeKind = answer.kind === 'answer' ? (JSON.parse(answer.text) as { document: { outcomeKind: string } }).document.outcomeKind : answer.kind;
  let refusalPreviews = 0;
  const other = await product.run('solve', parametric, undefined, () => refusalPreviews++);
  const error = other.kind === 'answer' ? (JSON.parse(other.text) as { document: { error: string } }).document.error : other.kind;
  const started = performance.now();
  const all = await responses(product);
  const responsesMs = performance.now() - started;
  await product.dispose();

  const compiled = await compileEngine({ plain: harness, simd: harness }, 'plain');
  const small = new EnginePool({ engine: async () => compiled, createWorker, maximumBytes: (compiled.initialPages + 16) * PAGE_BYTES, prefix: EQUATION_EXPORT_PREFIX, callable: withTest });
  const memory = (await small.run('test', 'memory')).kind;
  const crash = await small.run('test', 'panic');
  await small.dispose();

  // Stop: a run that never returns is stopped; the ready worker answers the next run at once.
  const pool = new EnginePool({ engine: async () => compiled, createWorker, maximumBytes: EQUATION_MEMORY_MAXIMUM_BYTES, prefix: EQUATION_EXPORT_PREFIX, callable: withTest });
  pool.warm();
  await new Promise(r => setTimeout(r, 300));
  const before = created;
  const stop = new AbortController();
  const spinning = pool.run('test', 'spin', stop.signal);
  await new Promise(r => setTimeout(r, 300));
  const t0 = performance.now();
  stop.abort();
  const stopped = (await spinning).kind;
  const next = await pool.run('solve', request);
  const afterStopMs = performance.now() - t0;
  await pool.dispose();
  return {
    build, outcomeKind, order, error, refusalPreviews, responses: all, responsesMs, memory, crashKind: crash.kind, crashBuild: crash.kind === 'crash' ? crash.build : '', stopped,
    nextKind: next.kind, afterStopMs, workersForStop: created - before,
  };
}

(window as unknown as { engineCheck: typeof engineCheck }).engineCheck = engineCheck;
document.getElementById('status')!.textContent = 'ready';
