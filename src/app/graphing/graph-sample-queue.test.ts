// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { enqueueGraphSample, graphSampleInputKeys, type GraphQueuedSample } from './graph-sample-queue';

const sample = (quality: GraphQueuedSample<string>['quality'], mathematics: number, viewport = 1, parameter = 1, width = 800): GraphQueuedSample<string> => ({
  quality, snapshot: `${quality}@${mathematics}.${viewport}.${parameter}`, ...graphSampleInputKeys({ mathematics, viewport, parameter }, width, 600),
});

describe('graph sample queue', () => {
  it('runs the newest input\'s first picture before its polish instead of letting the polish replace it', () => {
    const inFlight = sample('polish', 1);
    const first = enqueueGraphSample([], inFlight, sample('settled', 2));
    const second = enqueueGraphSample(first.queue, inFlight, sample('polish', 2));
    expect(second.queue.map((entry) => entry.snapshot)).toEqual(['settled@2.1.1', 'polish@2.1.1']);
    expect(first.supersede && second.supersede).toBe(true);
    // Asked for in the other order, the first picture still runs first.
    const reversed = enqueueGraphSample(enqueueGraphSample([], inFlight, sample('polish', 2)).queue, inFlight, sample('settled', 2));
    expect(reversed.queue.map((entry) => entry.quality)).toEqual(['settled', 'polish']);
  });

  it('drops waiting work for older inputs and duplicates of the same quality', () => {
    const inFlight = sample('settled', 1);
    let { queue } = enqueueGraphSample([], inFlight, sample('polish', 2));
    ({ queue } = enqueueGraphSample(queue, inFlight, sample('settled', 3)));
    ({ queue } = enqueueGraphSample(queue, inFlight, sample('settled', 3)));
    expect(queue.map((entry) => entry.snapshot)).toEqual(['settled@3.1.1']);
  });

  it('drops a request the run in flight already covers at the same or a better quality', () => {
    expect(enqueueGraphSample([], sample('polish', 4), sample('polish', 4)).queue).toEqual([]);
    expect(enqueueGraphSample([], sample('polish', 4), sample('settled', 4)).queue).toEqual([]);
    expect(enqueueGraphSample([], sample('settled', 4), sample('polish', 4)).queue.map((entry) => entry.quality)).toEqual(['polish']);
    // A resize is a new input even at the same revisions.
    expect(enqueueGraphSample([], sample('polish', 4), sample('polish', 4, 1, 1, 900)).queue).toHaveLength(1);
  });

  it('stops a stale polish and a first picture of an older document, but lets first pictures of older views and values finish', () => {
    expect(enqueueGraphSample([], sample('polish', 1), sample('settled', 1, 2)).supersede).toBe(true);
    expect(enqueueGraphSample([], sample('polish', 1), sample('settled', 1, 1, 2)).supersede).toBe(true);
    expect(enqueueGraphSample([], sample('settled', 1), sample('settled', 2)).supersede).toBe(true);
    expect(enqueueGraphSample([], sample('settled', 1), sample('settled', 1, 2)).supersede).toBe(false);
    expect(enqueueGraphSample([], sample('settled', 1), sample('settled', 1, 1, 2)).supersede).toBe(false);
    // The same input is never stopped by its own later passes.
    expect(enqueueGraphSample([], sample('settled', 1), sample('polish', 1)).supersede).toBe(false);
    expect(enqueueGraphSample([], sample('polish', 1), sample('polish', 1)).supersede).toBe(false);
    // The quick preview, where something still asks for it, counts as a first picture too.
    expect(enqueueGraphSample([], sample('preview', 1), sample('settled', 1, 2)).supersede).toBe(false);
  });
});
