// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it } from 'vitest';
import type { PoolOutcome } from '../wasm-engine/pool';
import { equationFailure, runEquationJob, type EquationEngine } from './runtime';
import { MEMORY_STOPPED } from './engine';
import { DEFAULT_EQUATION_LIMITS as limits, type EquationPreview, type EquationRequest } from './types';
import { clearOoeJobRegistry, listActiveOoeJobs, requestOoeJobCancellation } from '../ooe/job-launch/active-job-registry';

const request: EquationRequest = {
  rows: [{ kind: 'relation', json: ['Equal', ['Power', 'x', { num: '2' }], { num: '1' }], symbols: ['x'], signs: ['eq'], source: 0 }],
  input: [{ math: 'x^2=1' }], targets: ['x'], domain: 'real', limits, digits: 6,
};
const workspace = { workspaceInstanceId: 'test.new-equation.1', workspaceInstanceLabel: 'New Equation', compartmentId: 'equation' };
/** Rust's answer text for a response: the response without `elapsedMs`, as `req_solve` gives it. */
const answer = (response = equationFailure(request, 'Test reply')): PoolOutcome =>
  ({ kind: 'answer', status: 0, text: JSON.stringify({ ...response, elapsedMs: undefined }) });

/** A fake engine run: it records its input and the Stop signal, and settles when told to. */
class FakeRun {
  input: string | undefined;
  signal: AbortSignal | undefined;
  #preview: ((text: string) => void) | undefined;
  #settle: ((outcome: PoolOutcome) => void) | undefined;
  readonly engine: EquationEngine = (input, signal, onPreview) => {
    this.input = input; this.signal = signal; this.#preview = onPreview;
    return new Promise(resolve => { this.#settle = resolve; signal.addEventListener('abort', () => resolve({ kind: 'stopped' }), { once: true }); });
  };
  started() { return this.input !== undefined; }
  preview(value: unknown) { this.#preview?.(JSON.stringify(value)); }
  reply(outcome: PoolOutcome = answer()) { this.#settle?.(outcome); }
}
const eventually = async (f: () => boolean) => { for (let i = 0; i < 100 && !f(); i++) await new Promise(r => setTimeout(r, 1)); expect(f()).toBe(true); };
const start = (run: FakeRun, revision: () => number, open: () => boolean, signal = new AbortController().signal, onPreview?: (p: EquationPreview) => void) =>
  runEquationJob(request, workspace, 1, revision, open, signal, run.engine, onPreview);
beforeEach(() => clearOoeJobRegistry());

describe('New Equation on the Rust engine', () => {
  it('requires a worker: an unavailable engine is a controlled error, never a main-thread run', async () => {
    const r = await runEquationJob(request, workspace, 1, () => 1, () => true, new AbortController().signal, () => { throw Error('Worker execution is unavailable.'); });
    expect(r?.document.outcomeKind).toBe('error');
    expect(r?.document.error).toBe('Worker execution is unavailable.');
  });

  it('refuses invalid requests before running the engine', async () => {
    const run = new FakeRun();
    const r = await runEquationJob({ ...request, targets: ['1x'] }, workspace, 1, () => 1, () => true, new AbortController().signal, run.engine);
    expect(run.started()).toBe(false);
    expect(r?.document.outcomeKind).toBe('error');
  });

  it('sends the request, adds the page\'s time, and drops stale and closed-tab replies', async () => {
    for (const mode of ['success', 'stale', 'closed']) {
      const run = new FakeRun();
      let revision = 1, open = true;
      const result = start(run, () => revision, () => open);
      await eventually(() => run.started());
      expect(JSON.parse(run.input!)).toEqual(request);
      if (mode === 'stale') revision = 2;
      if (mode === 'closed') open = false;
      run.reply();
      const r = await result;
      expect(r === null).toBe(mode !== 'success');
      if (r) expect(r.elapsedMs).toBeGreaterThanOrEqual(0);
    }
  });

  it('hard-stops via the Stop button (AbortSignal) and OOE cancellation, aborting the engine run', async () => {
    for (const mode of ['signal', 'ooe']) {
      const run = new FakeRun(), abort = new AbortController();
      const result = start(run, () => 1, () => true, abort.signal);
      const rejected = expect(result).rejects.toThrow('stopped');
      await eventually(() => run.started());
      if (mode === 'signal') abort.abort(); else requestOoeJobCancellation(listActiveOoeJobs()[0].registryId);
      await rejected;
      expect(run.signal?.aborted).toBe(true);
      expect(listActiveOoeJobs()).toHaveLength(0);
    }
  });

  it('types the memory stop and a crash as documents, and refuses a document the validator rejects', async () => {
    for (const [outcome, title, error] of [
      [{ kind: 'memory' }, 'Stopped', MEMORY_STOPPED],
      [{ kind: 'crash', message: 'unreachable executed', build: 'rezanova-equation 0.1.0' }, 'Equation could not be solved', 'Internal error, please report: unreachable executed (rezanova-equation 0.1.0).'],
      [{ kind: 'answer', status: 2, text: 'request: not JSON' }, 'Equation could not be solved', 'request: not JSON'],
    ] as [PoolOutcome, string, string][]) {
      const run = new FakeRun();
      const result = start(run, () => 1, () => true);
      await eventually(() => run.started());
      run.reply(outcome);
      const r = await result;
      expect(r?.document.title).toBe(title);
      expect(r?.document.error).toBe(error);
    }
    const run = new FakeRun();
    const result = start(run, () => 1, () => true);
    const rejected = expect(result).rejects.toThrow();
    await eventually(() => run.started());
    run.reply({ kind: 'answer', status: 0, text: JSON.stringify({ document: { version: 6, outcomeKind: 'success' } }) });
    await rejected;
  });

  it('hands over the unchecked preview while current, then the final response; drops a stale preview', async () => {
    const snapshot = { rows: [], copyLatex: 'x=1', plainText: 'x = 1', fallback: false };
    const preview: EquationPreview = { request, presentations: { exact: snapshot, decimal: snapshot, both: snapshot }, rowNotes: [{ kind: 'relation' }], assumptionsComplete: true };
    for (const mode of ['current', 'stale']) {
      const run = new FakeRun(), seen: EquationPreview[] = [];
      let revision = 1;
      const result = start(run, () => revision, () => true, undefined, p => seen.push(p));
      await eventually(() => run.started());
      if (mode === 'stale') revision = 2;
      run.preview(preview);
      expect(seen).toEqual(mode === 'current' ? [preview] : []);
      run.reply();
      expect((await result) === null).toBe(mode === 'stale');
    }
    const run = new FakeRun();
    const result = start(run, () => 1, () => true, undefined, () => {});
    const rejected = expect(result).rejects.toThrow('Invalid equation engine response.');
    await eventually(() => run.started());
    run.preview({ ...preview, rowNotes: [] });
    await rejected;
  });
});
