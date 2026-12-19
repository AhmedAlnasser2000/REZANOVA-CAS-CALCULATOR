// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// New Equation's rows, read off the main thread by the input binder (W0B-1 WIRING1,
// docs/architecture/equation/w0b1-wiring1-spec.md §3). One worker serves every tab:
// - a tab says which rows it has now (`want`); the latest rows of each tab are read, one problem at a time;
// - readings are cached by their rows (oldest dropped first), so switching back to a tab is immediate;
// - binding is bounded (the binder's MAX_DEPTH), so a wanted read is never abandoned or timed out;
// - if the module cannot start, every read reports it until `retry`.
import type { BoundProblem, MeaningEntry, RowInput } from '../input-language/contract';
import type { LoweredProblem } from './bridge';
import { trustedScriptUrl } from '../security/trusted-types';
// The worker's built address, started through the `rezanova-script-url` policy (TRUSTED-TYPES1 spec §4.1).
import problemWorkerUrl from './problem.worker.ts?worker&url';

export type ProblemReading =
  /** `build`: the identity of the binder module that read it (W0B-2 CONTRACT1), recorded with a stored problem. */
  | { readonly kind: 'ok'; readonly problem: BoundProblem; readonly lowered: LoweredProblem; readonly build: string }
  | { readonly kind: 'failed'; readonly message: string };
export interface ProblemWorkerReply { readonly id: number; readonly reading: ProblemReading; readonly meanings?: readonly MeaningEntry[]; readonly fatal?: true }
/** Binds rows on the calling thread: hosts without workers in tests. */
export type LocalBinding = { readonly read: (rows: readonly RowInput[]) => ProblemReading; readonly meanings: readonly MeaningEntry[] };
export type ProblemWorkerFactory = () => Worker | undefined;

const workerFactory: ProblemWorkerFactory = () =>
  (typeof Worker === 'undefined' ? undefined : new Worker(trustedScriptUrl(problemWorkerUrl), { type: 'module' }));
/** Readings kept (oldest dropped first); a dropped problem is simply read again. */
const CACHE_ENTRIES = 64;
const keyOf = (rows: readonly RowInput[]) => JSON.stringify(rows);

export class ProblemReader {
  private readonly cache = new Map<string, ProblemReading>();
  private readonly wanted = new Map<string, { key: string; rows: readonly RowInput[] }>();
  private readonly listeners = new Set<() => void>();
  private inFlight: { id: number; key: string } | undefined;
  private nextId = 1;
  private worker: Worker | undefined;
  private fatal: string | undefined;
  private meaningList: readonly MeaningEntry[] | undefined;
  private readonly createWorker: ProblemWorkerFactory;
  private local: LocalBinding | undefined;

  constructor(createWorker: ProblemWorkerFactory = workerFactory, local?: LocalBinding) {
    this.createWorker = createWorker;
    this.local = local;
    if (local) this.meaningList = local.meanings;
  }

  /** Test seam: bind on the calling thread (Node tests have no workers). Clears the cache. */
  useLocal(local: LocalBinding | undefined): void {
    this.local = local;
    this.meaningList = local?.meanings;
    this.cache.clear();
    this.notify();
  }

  /** Why the reader cannot read at all (the module did not start), until `retry`. */
  get failure(): string | undefined { return this.fatal; }

  /** The meanings document, once the module has started. */
  get meanings(): readonly MeaningEntry[] | undefined { return this.meaningList; }

  /** The rows' reading when known; undefined while it is being read. */
  peek(rows: readonly RowInput[]): ProblemReading | undefined {
    const key = keyOf(rows);
    const hit = this.cache.get(key);
    if (hit) return hit;
    if (this.local) return this.store(key, this.local.read(rows));
    if (this.fatal) return { kind: 'failed', message: this.fatal };
    return undefined;
  }

  /** The rows `owner` (a tab) has now; reads them when they are not known. */
  want(owner: string, rows: readonly RowInput[]): void {
    this.wanted.set(owner, { key: keyOf(rows), rows });
    this.pump();
  }

  release(owner: string): void {
    this.wanted.delete(owner);
  }

  /** The rows' reading, waiting while it is read (for Solve pressed right after typing). */
  read(owner: string, rows: readonly RowInput[], signal: AbortSignal): Promise<ProblemReading> {
    this.want(owner, rows);
    return new Promise((resolve, reject) => {
      const check = () => {
        if (signal.aborted) { done(); reject(new DOMException('Reading stopped', 'AbortError')); return; }
        const out = this.peek(rows);
        if (out) { done(); resolve(out); }
      };
      const unsubscribe = this.subscribe(check);
      const done = () => { unsubscribe(); signal.removeEventListener('abort', check); };
      signal.addEventListener('abort', check);
      check();
    });
  }

  /** Starts the module again after a failure. */
  retry(): void {
    this.fatal = undefined;
    this.worker?.terminate();
    this.worker = undefined;
    this.inFlight = undefined;
    this.notify();
    this.pump();
  }

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  }

  private notify(): void {
    for (const listener of [...this.listeners]) listener();
  }

  private store(key: string, reading: ProblemReading): ProblemReading {
    this.cache.delete(key);
    this.cache.set(key, reading);
    while (this.cache.size > CACHE_ENTRIES) this.cache.delete(this.cache.keys().next().value as string);
    return reading;
  }

  private pump(): void {
    if (this.local || this.fatal || this.inFlight) return;
    const next = [...this.wanted.values()].find(w => !this.cache.has(w.key));
    if (!next) return;
    if (!this.worker) {
      this.worker = this.createWorker();
      if (!this.worker) { this.fail('The input reader needs Web Workers, which this browser does not offer.'); return; }
      this.attach(this.worker);
    }
    this.inFlight = { id: this.nextId++, key: next.key };
    this.worker.postMessage({ id: this.inFlight.id, rows: next.rows });
  }

  private fail(message: string): void {
    this.fatal = message;
    this.worker?.terminate();
    this.worker = undefined;
    this.inFlight = undefined;
    this.notify();
  }

  private attach(worker: Worker): void {
    worker.onmessage = (event: MessageEvent<ProblemWorkerReply>) => {
      const { id, reading, meanings, fatal } = event.data;
      if (worker !== this.worker || id !== this.inFlight?.id) return;
      if (meanings) this.meaningList = meanings;
      if (fatal) { this.fail(reading.kind === 'failed' ? reading.message : 'The input reader could not start.'); return; }
      this.store(this.inFlight.key, reading);
      this.inFlight = undefined;
      this.pump();
      this.notify();
    };
    worker.onerror = () => {
      if (worker !== this.worker) return;
      this.fail('The input reader could not start.');
    };
  }
}

/** The app's reader: one worker shared by every Equation tab. */
export const problemReader = new ProblemReader();
