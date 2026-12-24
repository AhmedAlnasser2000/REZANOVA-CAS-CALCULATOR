// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The engine loader's main-thread side (W0C-1 PORT1; spec §7): a pool that always keeps one worker loaded and
 * ready. A run takes the ready worker and starts the next one at once, so Stop (terminating the busy worker) never
 * leaves the page waiting. Every run gets a fresh worker, and a worker is discarded after its run, so a trap never
 * leaves a damaged instance behind.
 *
 * The first run would still wait for the browser to compile the module's functions, each at its first call. So the
 * pool may solve one small practice problem ahead of it, in a third worker: all workers share the compiled module
 * (CORE-ALLOC1; docs/architecture/engine/core-alloc1-spec.md §6).
 */
import type { CompiledEngine } from './module';
import { PAGE_BYTES } from './module';
import type { EngineOutcome } from './host';

export type WorkerRequest =
  | { readonly type: 'load'; readonly module: WebAssembly.Module; readonly initialPages: number; readonly maximumPages: number; readonly prefix: string; readonly callable: readonly string[] }
  | { readonly type: 'call'; readonly name: string; readonly input?: string };
export type WorkerReply =
  | { readonly type: 'ready'; readonly build: string }
  /** Text the module handed over during the call, before its answer (Equation's preview, W0C-1 PORT2b). */
  | { readonly type: 'preview'; readonly text: string }
  | { readonly type: 'done'; readonly outcome: EngineOutcome }
  | { readonly type: 'failed'; readonly message: string };

/** What a run ends with: the engine's outcome, Stop, or the worker failing outside the engine. */
export type PoolOutcome = EngineOutcome | { readonly kind: 'stopped' };

/** The part of a Worker the pool uses (a fake in unit tests). */
export interface WorkerLike {
  postMessage(message: WorkerRequest): void;
  terminate(): void;
  onmessage: ((event: { data: WorkerReply }) => void) | null;
  onerror: ((event: unknown) => void) | null;
}

interface EnginePoolOptions {
  /** The compiled module (compileEngine). */
  readonly engine: () => Promise<CompiledEngine>;
  readonly createWorker: () => WorkerLike;
  /** The workspace's memory maximum, in bytes (a multiple of 64 KiB). */
  readonly maximumBytes: number;
  /** The module's export prefix (`req` for Equation). */
  readonly prefix: string;
  /** The names (without the prefix) the workspace's pages may run, as `solve`; any other is refused. */
  readonly callable: readonly string[];
  /** A small problem that uses much of the engine: solved once after `warm`, its answer dropped. */
  readonly rehearsal?: { readonly name: string; readonly input: string };
}

interface Ready { readonly worker: WorkerLike; readonly build: string }

export class EnginePool {
  readonly #options: EnginePoolOptions;
  #spare: Promise<Ready> | undefined;
  /** The rehearsal: not begun, begun (its worker once there is one), or over for good. */
  #rehearsal: 'due' | 'begun' | WorkerLike | 'over' = 'due';

  constructor(options: EnginePoolOptions) {
    if (options.maximumBytes % PAGE_BYTES !== 0) throw new Error('the memory maximum must be whole 64 KiB pages');
    this.#options = options;
  }

  /** Starts the ready worker now, so the first run does not wait for it, and then rehearses once. */
  warm(): void {
    this.#spare ??= this.#start();
    if (this.#options.rehearsal && this.#rehearsal === 'due') void this.#rehearse(this.#spare, this.#options.rehearsal);
  }

  /** Solves the practice problem once the ready worker is there. Whatever happens to it, no run hears of it. */
  async #rehearse(spare: Promise<Ready>, { name, input }: { readonly name: string; readonly input: string }): Promise<void> {
    this.#rehearsal = 'begun';
    try {
      await spare;
      if (this.#rehearsal !== 'begun') return;
      const { worker } = await this.#start();
      if (this.#rehearsal !== 'begun') { worker.terminate(); return; }
      this.#rehearsal = worker;
      worker.onmessage = event => { if (event.data.type !== 'preview') this.#endRehearsal(); };
      worker.onerror = () => this.#endRehearsal();
      worker.postMessage({ type: 'call', name, input });
    } catch { this.#rehearsal = 'over'; }
  }

  /** Ends the rehearsal, or keeps it from beginning. What it has compiled so far stays compiled. */
  #endRehearsal(): void {
    if (typeof this.#rehearsal === 'object') this.#rehearsal.terminate();
    this.#rehearsal = 'over';
  }

  #start(): Promise<Ready> {
    const { engine, createWorker, maximumBytes, prefix, callable } = this.#options;
    const ready = (async () => {
      const { module, initialPages } = await engine();
      const worker = createWorker();
      return new Promise<Ready>((resolve, reject) => {
        worker.onmessage = event => {
          const reply = event.data;
          if (reply.type === 'ready') resolve({ worker, build: reply.build });
          else { worker.terminate(); reject(new Error(reply.type === 'failed' ? reply.message : 'the engine worker did not load')); }
        };
        worker.onerror = () => { worker.terminate(); reject(new Error('the engine worker failed to start')); };
        worker.postMessage({ type: 'load', module, initialPages, maximumPages: maximumBytes / PAGE_BYTES, prefix, callable: [...callable] });
      });
    })();
    ready.catch(() => { if (this.#spare === ready) this.#spare = undefined; });
    return ready;
  }

  /**
   * Runs `<prefix>_<name>(input)` on the ready worker; `signal` is Stop. A name the workspace does not list is refused.
   * `onPreview` hears each preview the run hands over before its answer; none arrives after the run settles.
   */
  async run(name: string, input?: string, signal?: AbortSignal, onPreview?: (text: string) => void): Promise<PoolOutcome> {
    if (!this.#options.callable.includes(name)) throw new Error(`the engine does not offer ${name}`);
    this.#endRehearsal();
    // Taken before the wait: another run that begins while the engine loads must not get the same worker.
    const taken = this.#spare ?? this.#start();
    this.#spare = undefined;
    let ready: Ready;
    try {
      ready = await taken;
    } catch (e) {
      return { kind: 'crash', message: e instanceof Error ? e.message : String(e), build: 'not loaded' };
    }
    this.warm();
    const { worker, build } = ready;
    return new Promise<PoolOutcome>(resolve => {
      let settled = false;
      const finish = (outcome: PoolOutcome) => {
        if (settled) return;
        settled = true;
        signal?.removeEventListener('abort', stop);
        worker.onmessage = null;
        worker.onerror = null;
        worker.terminate();
        resolve(outcome);
      };
      const stop = () => finish({ kind: 'stopped' });
      if (signal?.aborted) { stop(); return; }
      signal?.addEventListener('abort', stop, { once: true });
      worker.onmessage = event => {
        const reply = event.data;
        if (reply.type === 'preview') { if (!settled) onPreview?.(reply.text); }
        else if (reply.type === 'done') finish(reply.outcome);
        else finish({ kind: 'crash', message: reply.type === 'failed' ? reply.message : 'an unexpected reply', build });
      };
      worker.onerror = () => finish({ kind: 'crash', message: 'the engine worker failed', build });
      worker.postMessage(input === undefined ? { type: 'call', name } : { type: 'call', name, input });
    });
  }

  /** Terminates the ready worker and the rehearsal (when the workspace closes). */
  async dispose(): Promise<void> {
    this.#endRehearsal();
    const spare = this.#spare;
    this.#spare = undefined;
    try { (await spare)?.worker.terminate(); } catch { /* it never loaded */ }
  }
}

/** The message a crash shows, with what a report needs. */
export function crashMessage(outcome: { readonly message: string; readonly build: string }): string {
  return `Internal error, please report: ${outcome.message} (${outcome.build}).`;
}
