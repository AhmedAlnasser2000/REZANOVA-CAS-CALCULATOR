// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { runIntegrationJob, type IntegrationEngine } from './runtime';
import { DEFAULT_INTEGRATION_LIMITS as limits } from './types';
import { nodeIntegrationEngine, solveWithRust } from './engine-node';
import { engineRequest } from './engine';
import type { PoolOutcome } from '../../wasm-engine/pool';
import { clearOoeJobRegistry, listActiveOoeJobs, requestOoeJobCancellation } from '../../ooe/job-launch/active-job-registry';

// Integration PORT4 G1: the page's runtime on W0C-1's shared loader. The engine is Rust's module (through the loader's
// own host in Node), or a controlled stand-in for stops and malformed answers.
const job = {request: {source: '\\int \\frac{1}{x^2+1}\\,dx', limits}};
const workspace = {workspaceInstanceId: 'test.new.1', workspaceInstanceLabel: 'New Integration', compartmentId: 'calculus'};
const eventually = async (f: () => boolean) => {for (let i = 0; i < 100 && !f(); i++) await new Promise(r => setTimeout(r, 1)); expect(f()).toBe(true);};
/** An engine whose run the test settles; a stop settles it as the pool does. */
function held() {
  let settle: (o: PoolOutcome) => void = () => {}, started = false, stopped = false;
  const engine: IntegrationEngine = (_input, signal) => new Promise(resolve => {
    started = true; settle = resolve;
    signal.addEventListener('abort', () => {stopped = true; resolve({kind: 'stopped'});}, {once: true});
  });
  return {engine, settle: (o: PoolOutcome) => settle(o), started: () => started, stopped: () => stopped};
}
const rustAnswer = (): PoolOutcome => solveWithRust(engineRequest(job) as string);
beforeEach(() => clearOoeJobRegistry());

describe('New Integration on the shared loader', () => {
  it('turns an engine that cannot start into a controlled error document', async () => {
    const r = await runIntegrationJob(job, workspace, 1, () => 1, () => true, new AbortController().signal, () => {throw Error('Unavailable');});
    expect(r?.document.outcomeKind).toBe('error'); expect(r?.document.error).toBe('Unavailable');
  });
  it('commits a current answer and drops stale and closed-tab answers', async () => {
    for (const mode of ['success', 'stale', 'closed']) {
      const run = held(); let revision = 1, open = true;
      const promise = runIntegrationJob(job, workspace, 1, () => revision, () => open, new AbortController().signal, run.engine);
      await eventually(run.started);
      if (mode === 'stale') revision = 2; if (mode === 'closed') open = false;
      run.settle(rustAnswer()); const result = await promise;
      expect(result === null).toBe(mode !== 'success');
    }
  });
  it('hard-stops the engine through the AbortSignal and OOE tab cancellation', async () => {
    for (const mode of ['signal', 'ooe']) {
      const run = held(), abort = new AbortController();
      const promise = runIntegrationJob(job, workspace, 1, () => 1, () => true, abort.signal, run.engine);
      const rejected = expect(promise).rejects.toThrow('stopped'); await eventually(run.started);
      if (mode === 'signal') abort.abort(); else requestOoeJobCancellation(listActiveOoeJobs()[0].registryId);
      await rejected; expect(run.stopped()).toBe(true); expect(listActiveOoeJobs()).toHaveLength(0);
    }
  });
  it('rejects malformed engine documents without hanging', async () => {
    const run = held();
    const promise = runIntegrationJob(job, workspace, 1, () => 1, () => true, new AbortController().signal, run.engine);
    const rejected = expect(promise).rejects.toThrow(); await eventually(run.started);
    run.settle({kind: 'answer', status: 0, text: JSON.stringify({document: {version: 5, outcomeKind: 'success'}, request: job.request, usage: {work: 1, allocation: 1}, checks: []})});
    await rejected;
  });
  it('shows a memory stop as a limit and a crash as an internal error to report', async () => {
    for (const [outcome, title, error] of [
      [{kind: 'memory'}, 'Execution limit reached', 'resource-limit: memory'],
      [{kind: 'crash', message: 'unreachable', build: 'rezanova-integration 0.1.0 fnv1a64:0'}, 'Integration could not complete', 'Internal error, please report: unreachable (rezanova-integration 0.1.0 fnv1a64:0).'],
    ] as const) {
      const r = await runIntegrationJob(job, workspace, 1, () => 1, () => true, new AbortController().signal, async () => outcome);
      expect([r?.document.title, r?.document.error]).toEqual([title, error]);
      expect(r?.stop).toBe(outcome.kind === 'memory' ? 'memory' : undefined);
    }
  });
});

it('publishes the early answer, then the checked answer with Rust\'s usage, checks and saved file', async () => {
  const candidate = vi.fn(), verified = vi.fn();
  const result = await runIntegrationJob(job, workspace, 1, () => 1, () => true, new AbortController().signal, nodeIntegrationEngine, {candidate, verified});
  expect(candidate).toHaveBeenCalledOnce(); expect(verified).toHaveBeenCalledOnce();
  expect(candidate.mock.invocationCallOrder[0]).toBeLessThan(verified.mock.invocationCallOrder[0]);
  expect(candidate.mock.calls[0][0].presentation.compact).toContain('C');
  expect(result?.document.title).toBe('Verified antiderivative');
  expect(result?.usage.work).toBeGreaterThan(0); expect(result?.checks).toHaveLength(6);
  expect(JSON.parse(result!.artifact!)).toMatchObject({kind: 'new-integration', version: 4, request: {source: job.request.source, limits}});

  // The saved file opens without solving (its proof is replayed): the same document, no early answer.
  const opened = vi.fn();
  const reopened = await runIntegrationJob({request: {source: '', limits}, artifact: result!.artifact, action: 'open'}, workspace, 1, () => 1, () => true,
    new AbortController().signal, nodeIntegrationEngine, {candidate: opened});
  expect(opened).not.toHaveBeenCalled(); expect(reopened?.document).toEqual(result?.document);
  expect(reopened?.request).toEqual(job.request); expect(reopened?.checks[2]).toBe('Saved Rust proof replayed against this integral');

  // A file saved before the switch to Rust is refused.
  const older = JSON.stringify({kind: 'new-integration', version: 2, request: {source: job.request.source, limits: {...limits, integerBits: 2048, degree: 256}},
    normalization: {}, decision: {}, correspondence: null});
  const refused = await runIntegrationJob({request: job.request, artifact: older, action: 'open'}, workspace, 1, () => 1, () => true,
    new AbortController().signal, nodeIntegrationEngine);
  expect(refused?.document.title).toBe('Saved file not supported');
  expect(refused?.document.error).toContain('older version of New Integration');
});
