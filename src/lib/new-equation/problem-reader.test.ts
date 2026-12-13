// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { RowInput } from '../input-language/contract';
import { ProblemReader, type ProblemReading } from './problem-reader';
import { localBinding } from './testing/local-binding';

type Posted = { id: number; rows: RowInput[] };
/** A worker the test answers by hand, with the real binder behind it. */
class FakeWorker {
  static all: FakeWorker[] = [];
  onmessage: ((e: MessageEvent) => void) | null = null;
  onerror: ((e: ErrorEvent) => void) | null = null;
  posted: Posted[] = [];
  terminated = false;
  constructor() { FakeWorker.all.push(this); }
  postMessage(m: Posted) { this.posted.push(m); }
  terminate() { this.terminated = true; }
  answer(extra: Record<string, unknown> = {}) {
    const m = this.posted[this.posted.length - 1];
    const reading: ProblemReading = localBinding().read(m.rows);
    this.onmessage?.({ data: { id: m.id, reading, meanings: localBinding().meanings, ...extra } } as MessageEvent);
  }
}
const reader = () => { FakeWorker.all = []; return new ProblemReader(() => new FakeWorker() as unknown as Worker); };
const rows = (...m: string[]): RowInput[] => m.map(math => ({ math }));

describe('the problem reader', () => {
  it('binds off the main thread once per set of rows, and caches the reading', () => {
    const r = reader();
    expect(r.peek(rows('x=1'))).toBeUndefined();
    r.want('tab', rows('x=1'));
    const [w] = FakeWorker.all;
    expect(w.posted.map(p => p.rows)).toEqual([rows('x=1')]);
    w.answer();
    expect(r.peek(rows('x=1'))).toMatchObject({ kind: 'ok', lowered: { candidates: ['x'] } });
    expect(r.meanings?.some(m => m.id === 'pi')).toBe(true);
    r.want('tab', rows('x=1'));
    expect(w.posted).toHaveLength(1);
  });

  it('reads one problem at a time, and then only the latest rows of each tab', () => {
    const r = reader();
    r.want('a', rows('x=1'));
    r.want('a', rows('x=2'));
    r.want('a', rows('x=3'));
    r.want('b', rows('y=1'));
    const [w] = FakeWorker.all;
    expect(w.posted).toHaveLength(1);
    w.answer();
    expect(w.posted.map(p => p.rows)).toEqual([rows('x=1'), rows('x=3')]);
    w.answer();
    expect(w.posted.map(p => p.rows)).toEqual([rows('x=1'), rows('x=3'), rows('y=1')]);
  });

  it('waits for a reading on Solve, and stops waiting on abort', async () => {
    const r = reader();
    const abort = new AbortController();
    const pending = r.read('solve', rows('x^2=4'), abort.signal);
    FakeWorker.all[0].answer();
    await expect(pending).resolves.toMatchObject({ kind: 'ok' });
    const stopped = new AbortController();
    const waiting = r.read('solve', rows('x^2=9'), stopped.signal);
    stopped.abort();
    await expect(waiting).rejects.toThrow('Reading stopped');
  });

  it('reports a module that cannot start, and starts again on retry', () => {
    const r = reader();
    let changes = 0;
    r.subscribe(() => { changes += 1; });
    r.want('tab', rows('x=1'));
    FakeWorker.all[0].answer({ fatal: true, reading: { kind: 'failed', message: 'The input reader could not start (boom).' } });
    expect(r.failure).toBe('The input reader could not start (boom).');
    expect(r.peek(rows('x=1'))).toEqual({ kind: 'failed', message: 'The input reader could not start (boom).' });
    expect(changes).toBeGreaterThan(0);
    r.retry();
    expect(r.failure).toBeUndefined();
    expect(FakeWorker.all).toHaveLength(2);
    FakeWorker.all[1].answer();
    expect(r.peek(rows('x=1'))).toMatchObject({ kind: 'ok' });
  });

  it('says so when the host has no workers', () => {
    const r = new ProblemReader(() => undefined);
    r.want('tab', rows('x=1'));
    expect(r.failure).toMatch(/needs Web Workers/);
  });

  it('ignores a late answer to a superseded worker', () => {
    const r = reader();
    r.want('tab', rows('x=1'));
    const [first] = FakeWorker.all;
    first.answer({ fatal: true, reading: { kind: 'failed', message: 'no' } });
    r.retry();
    first.answer();
    expect(r.peek(rows('x=1'))).toBeUndefined();
  });
});
