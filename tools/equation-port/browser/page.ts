// The engine loader in a real browser (W0C-1 PORT1, spec §7): the shared pool with real workers, Equation's product
// module (plain or SIMD, as the platform allows) and the test-only harness module. `window.engineCheck()` returns
// what tools/equation-port/browser/tests/engine.spec.ts asserts.
import plain from '../../../crates/target/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import simd from '../../../crates/target/simd/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import harness from '../../../crates/target/harness/wasm32-unknown-unknown/release/rezanova_equation_wasm.wasm?url';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../../../src/lib/wasm-engine/equation';
import { PAGE_BYTES, chooseBuild, compileEngine } from '../../../src/lib/wasm-engine/module';
import { EnginePool, type WorkerLike } from '../../../src/lib/wasm-engine/pool';

let created = 0;
const withTest = [...EQUATION_CALLABLE, 'test'];
const createWorker = () => {
  created++;
  return new Worker(new URL('../../../src/lib/wasm-engine/engine.worker.ts', import.meta.url), { type: 'module' }) as unknown as WorkerLike;
};
const request = JSON.stringify({ rows: [{ kind: 'relation', json: ['Equal', 'x', 1] }], targets: ['x'], domain: 'real', limits: { work: 20_000_000_000, allocation: 1_000_000_000_000 }, digits: 6 });

async function engineCheck() {
  const build = chooseBuild();
  const product = new EnginePool({ engine: () => compileEngine({ plain, simd }), createWorker, maximumBytes: EQUATION_MEMORY_MAXIMUM_BYTES, prefix: EQUATION_EXPORT_PREFIX, callable: EQUATION_CALLABLE });
  const answer = await product.run('solve', request);
  const error = answer.kind === 'answer' ? (JSON.parse(answer.text) as { document: { error: string } }).document.error : answer.kind;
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
    build, error, memory, crashKind: crash.kind, crashBuild: crash.kind === 'crash' ? crash.build : '', stopped,
    nextKind: next.kind, afterStopMs, workersForStop: created - before,
  };
}

(window as unknown as { engineCheck: typeof engineCheck }).engineCheck = engineCheck;
document.getElementById('status')!.textContent = 'ready';
