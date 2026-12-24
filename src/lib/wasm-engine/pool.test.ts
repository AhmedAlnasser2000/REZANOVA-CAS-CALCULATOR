// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { EngineOutcome } from './host';
import { EnginePool, crashMessage, type WorkerLike, type WorkerReply, type WorkerRequest } from './pool';
import { PAGE_BYTES } from './module';

/** A fake worker: loads at once, and answers a call with `reply(name, input)` (or never, for `hang`). */
class FakeWorker implements WorkerLike {
  onmessage: ((event: { data: WorkerReply }) => void) | null = null;
  onerror: ((event: unknown) => void) | null = null;
  terminated = false;
  loaded?: Extract<WorkerRequest, { type: 'load' }>;
  readonly reply: (name: string, input?: string) => EngineOutcome | 'hang';
  constructor(reply: (name: string, input?: string) => EngineOutcome | 'hang') { this.reply = reply; }
  postMessage(m: WorkerRequest): void {
    queueMicrotask(() => {
      if (this.terminated) return;
      if (m.type === 'load') { this.loaded = m; this.onmessage?.({ data: { type: 'ready', build: 'fake build' } }); return; }
      const outcome = this.reply(m.name, m.input);
      if (outcome !== 'hang') this.onmessage?.({ data: { type: 'done', outcome } });
    });
  }
  terminate(): void { this.terminated = true; }
}

function pool(reply: (name: string, input?: string) => EngineOutcome | 'hang') {
  const workers: FakeWorker[] = [];
  const p = new EnginePool({
    engine: async () => ({ module: {} as WebAssembly.Module, initialPages: 18, build: 'plain' }),
    createWorker: () => { const w = new FakeWorker(reply); workers.push(w); return w; },
    maximumBytes: 64 * PAGE_BYTES,
    prefix: 'req',
    callable: ['solve', 'spin', 'memory', 'crash'],
  });
  return { p, workers };
}
const answer = (text: string): EngineOutcome => ({ kind: 'answer', status: 0, text });

describe('the engine pool (W0C-1 PORT1)', () => {
  it("loads a worker with the module's pages and the workspace's maximum, and keeps the next one ready", async () => {
    const { p, workers } = pool((_, input) => answer(`echo ${input}`));
    await expect(p.run('solve', 'x')).resolves.toEqual(answer('echo x'));
    expect(workers[0].loaded).toMatchObject({ initialPages: 18, maximumPages: 64, prefix: 'req', callable: ['solve', 'spin', 'memory', 'crash'] });
    expect(workers[0].terminated).toBe(true);
    expect(workers).toHaveLength(2);
    expect(workers[1].terminated).toBe(false);
    await expect(p.run('solve', 'y')).resolves.toEqual(answer('echo y'));
    expect(workers).toHaveLength(3);
    await p.dispose();
    expect(workers[2].terminated).toBe(true);
  });

  it('Stop terminates the busy worker at once and the ready one takes the next run', async () => {
    const { p, workers } = pool(name => (name === 'spin' ? 'hang' : answer('done')));
    p.warm();
    const stop = new AbortController();
    const running = p.run('spin', 'forever', stop.signal);
    await new Promise(r => setTimeout(r, 5));
    expect(workers).toHaveLength(2);
    stop.abort();
    await expect(running).resolves.toEqual({ kind: 'stopped' });
    expect(workers[0].terminated).toBe(true);
    await expect(p.run('solve', 'x')).resolves.toEqual(answer('done'));
    expect(workers[1].terminated).toBe(true);
    const already = new AbortController();
    already.abort();
    await expect(p.run('solve', 'x', already.signal)).resolves.toEqual({ kind: 'stopped' });
  });

  it('a memory stop or a crash discards the worker; a load failure is a crash', async () => {
    const { p, workers } = pool(name => (name === 'memory' ? { kind: 'memory' } : { kind: 'crash', message: 'unreachable', build: 'b' }));
    await expect(p.run('memory')).resolves.toEqual({ kind: 'memory' });
    expect(workers[0].terminated).toBe(true);
    const crashed = await p.run('crash');
    expect(crashed).toEqual({ kind: 'crash', message: 'unreachable', build: 'b' });
    expect(crashMessage(crashed as { message: string; build: string })).toBe('Internal error, please report: unreachable (b).');
    const broken = new EnginePool({ engine: async () => { throw new Error('no module'); }, createWorker: () => new FakeWorker(() => 'hang'), maximumBytes: PAGE_BYTES, prefix: 'req', callable: ['solve'] });
    await expect(broken.run('solve', 'x')).resolves.toEqual({ kind: 'crash', message: 'no module', build: 'not loaded' });
    expect(() => new EnginePool({ engine: async () => { throw new Error(); }, createWorker: () => new FakeWorker(() => 'hang'), maximumBytes: 1000, prefix: 'req', callable: ['solve'] })).toThrow('whole 64 KiB pages');
  });

  it('hands each preview to the run before its answer, and none after the run settles (PORT2b)', async () => {
    /** A worker that posts `previews`, then the answer (or nothing, for `hang`). */
    class PreviewWorker extends FakeWorker {
      readonly previews: readonly string[];
      readonly then: EngineOutcome | 'hang';
      constructor(previews: readonly string[], then: EngineOutcome | 'hang') { super(() => then); this.previews = previews; this.then = then; }
      override postMessage(m: WorkerRequest): void {
        if (m.type === 'load') { super.postMessage(m); return; }
        queueMicrotask(() => {
          for (const text of this.previews) this.onmessage?.({ data: { type: 'preview', text } });
          if (this.then !== 'hang') this.onmessage?.({ data: { type: 'done', outcome: this.then } });
        });
      }
    }
    const make = (previews: readonly string[], then: EngineOutcome | 'hang') => {
      const workers: PreviewWorker[] = [];
      const p = new EnginePool({
        engine: async () => ({ module: {} as WebAssembly.Module, initialPages: 18, build: 'plain' }),
        createWorker: () => { const w = new PreviewWorker(previews, then); workers.push(w); return w; },
        maximumBytes: 64 * PAGE_BYTES, prefix: 'req', callable: ['solve'],
      });
      return { p, workers };
    };
    const heard: string[] = [];
    const { p } = make(['the preview'], answer('the answer'));
    const outcome = p.run('solve', 'x', undefined, text => heard.push(`preview: ${text}`)).then(o => { heard.push('answer'); return o; });
    await expect(outcome).resolves.toEqual(answer('the answer'));
    expect(heard).toEqual(['preview: the preview', 'answer']);
    // Without a listener a preview is dropped; the answer still arrives.
    await expect(make(['ignored'], answer('fine')).p.run('solve', 'x')).resolves.toEqual(answer('fine'));
    // Stopped first: the worker is gone, and a preview it had queued is never heard.
    const late: string[] = [];
    const stopped = make([], 'hang');
    const stop = new AbortController();
    const running = stopped.p.run('solve', 'x', stop.signal, text => late.push(text));
    await new Promise(r => setTimeout(r, 5));
    stop.abort();
    await expect(running).resolves.toEqual({ kind: 'stopped' });
    stopped.workers[0].onmessage?.({ data: { type: 'preview', text: 'too late' } });
    expect(late).toEqual([]);
  });

  it('refuses a name the workspace does not list, before any worker hears of it', async () => {
    const calls: string[] = [];
    const { p, workers } = pool(name => { calls.push(name); return answer('ran'); });
    await expect(p.run('vectors', 'x')).rejects.toThrow('the engine does not offer vectors');
    await expect(p.run('alloc', '8')).rejects.toThrow('the engine does not offer alloc');
    expect(workers).toHaveLength(0);
    await expect(p.run('solve', 'x')).resolves.toEqual(answer('ran'));
    expect(calls).toEqual(['solve']);
    await p.dispose();
  });
});

describe('runs that begin while the engine is still loading (CORE-ALLOC1)', () => {
  /** A run's outcome, or 'never answered' after a moment. */
  const soon = (run: Promise<unknown>) => Promise.race([run, new Promise(r => setTimeout(() => r('never answered'), 200))]);
  it('each get a worker of their own, and their own answer', async () => {
    const { p, workers } = pool((_, input) => answer(`echo ${input}`));
    p.warm();
    const both = await Promise.all([soon(p.run('solve', 'a')), soon(p.run('solve', 'b'))]);
    expect(both).toEqual([answer('echo a'), answer('echo b')]);
    expect(workers.filter(w => !w.terminated)).toHaveLength(1);
    await p.dispose();
    expect(workers.every(w => w.terminated)).toBe(true);
  });

  it('pressing Solve many times leaves the last run its answer, and no worker behind', async () => {
    const { p, workers } = pool((_, input) => answer(`echo ${input}`));
    p.warm();
    for (const round of ['while loading', 'once loaded']) {
      const runs: Promise<unknown>[] = [];
      let stop = new AbortController();
      for (let i = 0; i < 10; i++) {
        stop.abort(); // each press stops the run before it
        stop = new AbortController();
        runs.push(soon(p.run('solve', `${round} ${i}`, stop.signal)));
      }
      const outcomes = await Promise.all(runs);
      expect(outcomes.slice(0, 9)).toEqual(Array(9).fill({ kind: 'stopped' }));
      expect(outcomes[9]).toEqual(answer(`echo ${round} 9`));
      expect(workers.filter(w => !w.terminated)).toHaveLength(1);
    }
    await p.dispose();
  });

  it('a run stopped before the engine was ready takes nothing from the next one', async () => {
    const { p, workers } = pool((_, input) => answer(`echo ${input}`));
    p.warm();
    const stop = new AbortController();
    const first = p.run('solve', 'first', stop.signal);
    stop.abort();
    const second = p.run('solve', 'second');
    await expect(first).resolves.toEqual({ kind: 'stopped' });
    await expect(soon(second)).resolves.toEqual(answer('echo second'));
    expect(workers.filter(w => !w.terminated)).toHaveLength(1);
    await p.dispose();
  });
});

describe('the rehearsal (CORE-ALLOC1)', () => {
  const settled = () => new Promise(r => setTimeout(r, 5));
  /** A pool that rehearses `practice`, and every call its workers heard. */
  function rehearsing(reply: (name: string, input?: string) => EngineOutcome | 'hang', engine?: () => Promise<never>) {
    const calls: string[] = [], workers: FakeWorker[] = [];
    const p = new EnginePool({
      engine: engine ?? (async () => ({ module: {} as WebAssembly.Module, initialPages: 18, build: 'plain' })),
      createWorker: () => { const w = new FakeWorker((name, input) => { calls.push(`${name} ${input}`); return reply(name, input); }); workers.push(w); return w; },
      maximumBytes: 64 * PAGE_BYTES, prefix: 'req', callable: ['solve'],
      rehearsal: { name: 'solve', input: 'practice' },
    });
    return { p, workers, calls };
  }

  it('solves the practice problem once, in a worker of its own, and leaves the ready worker untouched', async () => {
    const { p, workers, calls } = rehearsing(() => answer('fine'));
    p.warm();
    await settled();
    expect(calls).toEqual(['solve practice']);
    expect(workers.map(w => w.terminated)).toEqual([false, true]);
    p.warm();
    await expect(p.run('solve', 'x')).resolves.toEqual(answer('fine'));
    await settled();
    expect(calls).toEqual(['solve practice', 'solve x']);
    expect(workers).toHaveLength(3);
    await p.dispose();
  });

  it('gives way to a real run: it is stopped, or never starts', async () => {
    const busy = rehearsing((_, input) => (input === 'practice' ? 'hang' : answer('real')));
    busy.p.warm();
    await settled();
    expect(busy.calls).toEqual(['solve practice']);
    const run = busy.p.run('solve', 'x');
    expect(busy.workers[1].terminated).toBe(true);
    await expect(run).resolves.toEqual(answer('real'));
    const early = rehearsing(() => answer('real'));
    early.p.warm();
    await expect(early.p.run('solve', 'x')).resolves.toEqual(answer('real'));
    await settled();
    expect(early.calls).toEqual(['solve x']);
    const unwarmed = rehearsing(() => answer('real'));
    await expect(unwarmed.p.run('solve', 'x')).resolves.toEqual(answer('real'));
    await settled();
    expect(unwarmed.calls).toEqual(['solve x']);
  });

  it('gives way even while its own worker is still loading', async () => {
    const calls: string[] = [], waiting: (() => void)[] = [];
    /** Loads only when it is told to. */
    class SlowWorker extends FakeWorker {
      override postMessage(m: WorkerRequest): void {
        if (m.type === 'load') waiting.push(() => super.postMessage(m)); else super.postMessage(m);
      }
    }
    const workers: SlowWorker[] = [];
    const p = new EnginePool({
      engine: async () => ({ module: {} as WebAssembly.Module, initialPages: 18, build: 'plain' }),
      createWorker: () => { const w = new SlowWorker((_, input) => { calls.push(String(input)); return answer('fine'); }); workers.push(w); return w; },
      maximumBytes: 64 * PAGE_BYTES, prefix: 'req', callable: ['solve'], rehearsal: { name: 'solve', input: 'practice' },
    });
    p.warm();
    await settled();
    waiting[0]();
    await settled();
    expect(workers).toHaveLength(2); // the ready one, and the rehearsal's, still loading
    await expect(p.run('solve', 'x')).resolves.toEqual(answer('fine'));
    waiting[1]();
    await settled();
    expect(calls).toEqual(['x']);
    expect(workers[1].terminated).toBe(true);
  });

  it('keeps its own failures to itself', async () => {
    const crash = rehearsing((_, input) => (input === 'practice' ? { kind: 'crash', message: 'unreachable', build: 'b' } : answer('real')));
    crash.p.warm();
    await settled();
    expect(crash.workers[1].terminated).toBe(true);
    await expect(crash.p.run('solve', 'x')).resolves.toEqual(answer('real'));
    const broken = rehearsing(() => 'hang');
    broken.p.warm();
    await settled();
    broken.workers[1].onerror?.({});
    expect(broken.workers[1].terminated).toBe(true);
    const missing = rehearsing(() => answer('never'), async () => { throw new Error('no module'); });
    missing.p.warm();
    await settled();
    await expect(missing.p.run('solve', 'x')).resolves.toEqual({ kind: 'crash', message: 'no module', build: 'not loaded' });
  });

  it('ends with the pool', async () => {
    const { p, workers } = rehearsing(() => 'hang');
    p.warm();
    await settled();
    await p.dispose();
    expect(workers.map(w => w.terminated)).toEqual([true, true]);
    const early = rehearsing(() => 'hang');
    early.p.warm();
    await early.p.dispose();
    await settled();
    expect(early.calls).toEqual([]);
    expect(early.workers.every(w => w.terminated)).toBe(true);
  });
});
