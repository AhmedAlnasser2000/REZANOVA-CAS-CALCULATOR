// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Integration PORT4 G1: New Integration's engine in the app, W0C-1's shared loader with Integration's configuration
// (src/lib/wasm-engine/integration.ts). The plain and SIMD modules are built and copied by
// tools/build-integration-wasm.mjs; the loader picks the one the browser can run.
import plainUrl from './generated/rezanova-integration.wasm?url';
import simdUrl from './generated/rezanova-integration-simd.wasm?url';
import { compileEngine } from '../../wasm-engine/module';
import { EnginePool, type WorkerLike } from '../../wasm-engine/pool';
import { INTEGRATION_CALLABLE, INTEGRATION_EXPORT_PREFIX, INTEGRATION_MEMORY_MAXIMUM_BYTES } from '../../wasm-engine/integration';
import type { IntegrationEngine } from './engine';

let pool: EnginePool | undefined;

function integrationPool(): EnginePool {
  if (typeof Worker === 'undefined') throw new Error('Worker execution is unavailable.');
  pool ??= new EnginePool({
    engine: () => compileEngine({plain: plainUrl, simd: simdUrl}),
    createWorker: () => new Worker(new URL('../../wasm-engine/engine.worker.ts', import.meta.url), {type: 'module'}) as unknown as WorkerLike,
    maximumBytes: INTEGRATION_MEMORY_MAXIMUM_BYTES, prefix: INTEGRATION_EXPORT_PREFIX, callable: INTEGRATION_CALLABLE,
  });
  return pool;
}

/** The app's engine: `rint_solve` on the pool's ready worker; Stop terminates it. */
export const appIntegrationEngine: IntegrationEngine = (input, signal, onPreview) => integrationPool().run('solve', input, signal, onPreview);

/** Loads the engine ahead of the first run (when the workspace opens). */
export function warmIntegrationEngine(): void {
  try { integrationPool().warm(); } catch { /* no workers here: the run reports it */ }
}
