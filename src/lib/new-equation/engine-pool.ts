// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0C-2 PARITY1: New Equation's engine in the app, W0C-1's shared loader with Equation's configuration
// (src/lib/wasm-engine/equation.ts). The plain and SIMD modules are built and copied by tools/build-equation-wasm.mjs;
// the loader picks the one the browser can run.
import plainUrl from './generated/rezanova-equation.wasm?url';
import simdUrl from './generated/rezanova-equation-simd.wasm?url';
import { compileEngine } from '../wasm-engine/module';
import { EnginePool, type WorkerLike } from '../wasm-engine/pool';
import { EQUATION_CALLABLE, EQUATION_EXPORT_PREFIX, EQUATION_MEMORY_MAXIMUM_BYTES } from '../wasm-engine/equation';
import { EQUATION_REHEARSAL } from '../wasm-engine/rehearsal';
import type { EquationEngine } from './engine';
import { trustedScriptUrl } from '../security/trusted-types';
// The worker's built address, started through the `rezanova-script-url` policy (TRUSTED-TYPES1 spec §4.1).
import engineWorkerUrl from '../wasm-engine/engine.worker.ts?worker&url';

let pool: EnginePool | undefined;

function equationPool(): EnginePool {
  if (typeof Worker === 'undefined') throw new Error('Worker execution is unavailable.');
  pool ??= new EnginePool({
    engine: () => compileEngine({ plain: plainUrl, simd: simdUrl }),
    createWorker: () => new Worker(trustedScriptUrl(engineWorkerUrl), { type: 'module' }) as unknown as WorkerLike,
    maximumBytes: EQUATION_MEMORY_MAXIMUM_BYTES, prefix: EQUATION_EXPORT_PREFIX, callable: EQUATION_CALLABLE, rehearsal: EQUATION_REHEARSAL,
  });
  return pool;
}

/** The app's engine: `req_solve` on the pool's ready worker; Stop terminates it. */
export const appEquationEngine: EquationEngine = (input, signal, onPreview) => equationPool().run('solve', input, signal, onPreview);

/** Loads the engine ahead of the first run (when the workspace opens). */
export function warmEquationEngine(): void {
  try { equationPool().warm(); } catch { /* no workers here: the run reports it */ }
}
