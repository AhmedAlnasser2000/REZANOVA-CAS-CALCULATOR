// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { createGraphLiveLane, type GraphLiveQuality, type GraphLiveValues } from './graph-live-lane';

type Job = { values: GraphLiveValues; quality: GraphLiveQuality; resolve: (picture: string | null) => void; open: boolean };

function setup(options: { restWhenStill?: boolean } = {}) {
  const jobs: Job[] = [];
  const frames: Array<() => void> = [];
  const drawn: Array<string | null> = [];
  const commits: GraphLiveValues[] = [];
  const published: Array<GraphLiveValues | null> = [];
  let stops = 0;
  let stills = 0;
  const lane = createGraphLiveLane<string>({
    sample: (values, quality) => new Promise((resolve) => {
      const job: Job = { values, quality, open: true, resolve: (picture) => { job.open = false; resolve(picture); } };
      jobs.push(job);
    }),
    // A stopped refinement resolves with nothing, as the worker's cooperative stop does.
    stopRefinement: () => { stops += 1; jobs.filter((job) => job.open && job.quality !== 'settled').forEach((job) => job.resolve(null)); },
    draw: (picture) => { drawn.push(picture); },
    commit: (values) => { commits.push(values); },
    still: () => { stills += 1; if (options.restWhenStill) lane.rest(); },
    requestFrame: (callback) => { frames.push(callback); },
  });
  lane.subscribe((values) => published.push(values));
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  return {
    lane, jobs, drawn, commits, published, settle,
    stops: () => stops,
    stills: () => stills,
    frame: async () => { frames.splice(0).forEach((callback) => callback()); await settle(); },
    pendingFrames: () => frames.length,
    /** Finishes the open job with a picture named after its quality and value of `a`. */
    finish: async (picture?: string | null) => {
      const job = jobs.find((entry) => entry.open)!;
      job.resolve(picture === undefined ? `${job.quality}:${job.values.a}` : picture);
      await settle();
    },
    open: () => jobs.filter((job) => job.open).map((job) => `${job.quality}:${job.values.a}`),
  };
}

describe('graph live lane', () => {
  it('publishes and samples the newest value once per display frame', async () => {
    const t = setup();
    t.lane.set('a', 1); t.lane.set('a', 1.1); t.lane.set('a', 1.2);
    expect(t.pendingFrames()).toBe(1);
    expect(t.published).toEqual([]);
    await t.frame();
    expect(t.published).toEqual([{ a: 1.2 }]);
    expect(t.open()).toEqual(['settled:1.2']);
    expect(t.lane.isLive()).toBe(true);
    expect(t.lane.values()).toEqual({ a: 1.2 });
  });

  it('draws a finished picture although a newer value has arrived, then samples only the newest', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 2); await t.frame();
    t.lane.set('a', 3); await t.frame();
    t.lane.set('a', 4); await t.frame();
    expect(t.open()).toEqual(['settled:1']);
    await t.finish();
    expect(t.drawn).toEqual(['settled:1']);
    // 2 and 3 are skipped; one job at a time.
    expect(t.open()).toEqual(['settled:4']);
    expect(t.commits).toEqual([]);
  });

  it('refines the newest value after a frame with nothing newer, and rests only when told to', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish();
    // Not yet: a newer value may arrive with the next display frame.
    expect(t.open()).toEqual([]);
    await t.frame();
    expect(t.open()).toEqual(['polish:1']);
    await t.finish();
    expect(t.drawn).toEqual(['settled:1', 'polish:1']);
    // A finished picture is not a rest: nothing is saved while the hand may still move.
    expect(t.open()).toEqual([]);
    expect(t.commits).toEqual([]);
    expect(t.lane.isLive()).toBe(true);
    t.lane.rest();
    expect(t.commits).toEqual([{ a: 1 }]);
    expect(t.lane.isLive()).toBe(false);
    // The committed values stay in force until the document holds them.
    expect(t.lane.values()).toEqual({ a: 1 });
    t.lane.release();
    expect(t.lane.values()).toBeNull();
    expect(t.published).toEqual([{ a: 1 }, { a: 1 }, null]);
  });

  it('draws nothing for a refinement that fails', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish();
    await t.frame();
    await t.finish(null);
    expect(t.drawn).toEqual(['settled:1']);
    expect(t.open()).toEqual([]);
  });

  it('does not refine while a new value arrives on every frame', async () => {
    const t = setup();
    for (const value of [1, 2, 3, 4]) {
      t.lane.set('a', value); await t.frame();
      await t.finish();
    }
    expect(t.jobs.map((job) => `${job.quality}:${job.values.a}`)).toEqual(['settled:1', 'settled:2', 'settled:3', 'settled:4']);
    expect(t.drawn).toEqual(['settled:1', 'settled:2', 'settled:3', 'settled:4']);
  });

  it('stops a refinement when a newer value arrives, and does not rest', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish();
    await t.frame();
    expect(t.open()).toEqual(['polish:1']);
    t.lane.set('a', 2);
    expect(t.stops()).toBe(1);
    await t.settle();
    // The stopped refinement drew nothing, and the new value waits for its frame.
    expect(t.drawn).toEqual(['settled:1']);
    expect(t.open()).toEqual([]);
    await t.frame();
    expect(t.open()).toEqual(['settled:2']);
    expect(t.commits).toEqual([]);
  });

  it('does not start a refinement while a newer value waits for its frame', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 2);
    await t.finish();
    expect(t.drawn).toEqual(['settled:1']);
    expect(t.open()).toEqual([]);
    await t.frame();
    expect(t.open()).toEqual(['settled:2']);
  });

  it('commits the newest value at a definite rest and drops the job in flight', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 2);
    t.lane.rest();
    expect(t.commits).toEqual([{ a: 2 }]);
    expect(t.published.at(-1)).toEqual({ a: 2 });
    expect(t.lane.isLive()).toBe(false);
    await t.finish();
    await t.frame();
    expect(t.drawn).toEqual([]);
    expect(t.open()).toEqual([]);
    // A second rest has nothing to commit.
    t.lane.rest();
    expect(t.commits).toHaveLength(1);
  });

  it('keeps a committed value of one symbol when another starts moving before the document has it', async () => {
    const t = setup();
    t.lane.set('a', 1); t.lane.rest();
    t.lane.set('b', 5); await t.frame();
    expect(t.lane.values()).toEqual({ a: 1, b: 5 });
    t.lane.release();
    expect(t.lane.values()).toEqual({ a: 1, b: 5 });
  });

  it('samples nothing while blocked and resumes with the newest value', async () => {
    const t = setup();
    t.lane.setBlocked(true);
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 2); await t.frame();
    expect(t.published).toEqual([{ a: 1 }, { a: 2 }]);
    expect(t.open()).toEqual([]);
    t.lane.setBlocked(false); await t.settle();
    expect(t.open()).toEqual(['settled:2']);
  });

  it('keeps a value that was waiting when the lane was blocked', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 2); await t.frame();
    t.lane.setBlocked(true);
    await t.finish();
    expect(t.drawn).toEqual(['settled:1']);
    expect(t.open()).toEqual([]);
    t.lane.setBlocked(false); await t.settle();
    expect(t.open()).toEqual(['settled:2']);
  });

  it('does not refine or rest on a moving picture that failed', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish(null);
    expect(t.drawn).toEqual([]);
    expect(t.open()).toEqual([]);
    expect(t.commits).toEqual([]);
    t.lane.rest();
    expect(t.commits).toEqual([{ a: 1 }]);
  });

  it('removes the live picture only when it is not live', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.clearPicture();
    expect(t.drawn).toEqual([]);
    t.lane.rest();
    t.lane.clearPicture();
    expect(t.drawn).toEqual([null]);
  });

  it('publishes and samples at once when flushed, and not again on its own frame', async () => {
    const t = setup();
    t.lane.set('a', 1);
    t.lane.flush();
    await t.settle();
    expect(t.published).toEqual([{ a: 1 }]);
    expect(t.open()).toEqual(['settled:1']);
    // The lane's own frame for that value has nothing left to do.
    await t.frame();
    expect(t.published).toEqual([{ a: 1 }]);
    await t.finish();
    expect(t.jobs).toHaveLength(1);
    // A flush with nothing new does nothing.
    t.lane.flush();
    expect(t.published).toEqual([{ a: 1 }]);
  });

  it('refines a flushed value after a frame with nothing newer', async () => {
    const t = setup();
    t.lane.set('a', 1); t.lane.flush(); await t.settle();
    await t.finish();
    expect(t.open()).toEqual([]);
    await t.frame();
    expect(t.open()).toEqual(['polish:1']);
  });

  it('says when the hand is still: the newest value drawn and a frame with nothing newer, before any refinement', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish();
    expect(t.stills()).toBe(0);
    await t.frame();
    expect(t.stills()).toBe(1);
    // Nobody rested the motion there: it is refined as usual.
    expect(t.open()).toEqual(['polish:1']);
    await t.finish();
    expect(t.drawn).toEqual(['settled:1', 'polish:1']);
    expect(t.stills()).toBe(1);
  });

  it('does not refine when the motion is rested at that moment (a wheel zoom ends there)', async () => {
    const t = setup({ restWhenStill: true });
    t.lane.set('a', 1); await t.frame();
    await t.finish();
    await t.frame();
    expect(t.commits).toEqual([{ a: 1 }]);
    expect(t.lane.isLive()).toBe(false);
    expect(t.open()).toEqual([]);
    expect(t.drawn).toEqual(['settled:1']);
  });

  it('does not say so while newer values keep arriving', async () => {
    const t = setup();
    for (const value of [1, 2, 3]) {
      t.lane.set('a', value); await t.frame();
      await t.finish();
    }
    expect(t.stills()).toBe(0);
    // A value that arrives in the waiting frame: still moving.
    t.lane.set('a', 4);
    await t.frame();
    expect(t.stills()).toBe(0);
    expect(t.open()).toEqual(['settled:4']);
  });

  it('also says so when the picture could not be sampled, after its frame', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    await t.finish(null);
    expect(t.stills()).toBe(0);
    await t.frame();
    expect(t.open()).toEqual([]);
    expect(t.stills()).toBe(1);
  });

  it('ignores a value that did not change', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.set('a', 1);
    expect(t.pendingFrames()).toBe(0);
  });

  it('drops the motion without committing when it is reset, and works again afterwards', async () => {
    const t = setup();
    t.lane.set('a', 1); await t.frame();
    t.lane.reset();
    expect(t.lane.values()).toBeNull();
    await t.finish();
    expect(t.drawn).toEqual([]);
    expect(t.commits).toEqual([]);
    t.lane.set('a', 2); await t.frame();
    expect(t.open()).toEqual(['settled:2']);
  });
});
