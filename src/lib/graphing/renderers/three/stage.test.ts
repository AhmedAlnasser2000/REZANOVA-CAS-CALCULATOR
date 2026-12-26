// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GraphThreeStage } from './stage';

// One graphics context serves all 3D graphs, one after the other (GRAPH3D-FIX1).

const page = { name: 'page' } as unknown as Document;
type Pretend = GraphThreeStage & { lose: () => void; calls: string[] };

function pretend(of: Document = page): Pretend {
  let lost = false; const calls: string[] = [];
  const canvas = { width: 800, height: 600, dataset: { gpuSurfaceResolution: '224' }, ownerDocument: of, remove: () => calls.push('removed') };
  const renderer = { getContext: () => ({ isContextLost: () => lost }), forceContextLoss: () => { calls.push('given up'); lost = true; }, dispose: () => calls.push('disposed'),
    clear: () => calls.push('cleared'), renderLists: { dispose: () => undefined }, setDrawingBufferSize: (width: number, height: number) => { canvas.width = width; canvas.height = height; } };
  return { canvas, renderer, calls, lose: () => { lost = true; } } as unknown as Pretend;
}

describe('the context a 3D graph is drawn with', () => {
  let stages: typeof import('./stage');
  beforeEach(async () => { vi.resetModules(); stages = await import('./stage'); });

  it('is used again by the next graph, and holds no picture in between', () => {
    const create = vi.fn(() => pretend()); const first = stages.takeGraphThreeStage(page, create) as Pretend;
    stages.returnGraphThreeStage(first); expect([first.canvas.width, first.canvas.height]).toEqual([1, 1]); expect(first.calls).toEqual(['removed', 'cleared']); expect(first.canvas.dataset).toEqual({});
    for (let turn = 0; turn < 20; turn += 1) { const next = stages.takeGraphThreeStage(page, create); expect(next).toBe(first); stages.returnGraphThreeStage(next); }
    expect(create).toHaveBeenCalledOnce(); expect(first.calls).not.toContain('given up');
  });

  it('is never shared by two graphs, and only one is kept', () => {
    const create = vi.fn(() => pretend()); const one = stages.takeGraphThreeStage(page, create) as Pretend; const two = stages.takeGraphThreeStage(page, create) as Pretend; expect(two).not.toBe(one);
    stages.returnGraphThreeStage(one); stages.returnGraphThreeStage(two); expect(two.calls).toEqual(['removed', 'disposed', 'given up']); expect([two.canvas.width, two.canvas.height]).toEqual([1, 1]);
    expect(stages.takeGraphThreeStage(page, create)).toBe(one); expect(create).toHaveBeenCalledTimes(2);
  });

  it('is made anew after the browser took it away, before or after the graph was closed', () => {
    const create = vi.fn(() => pretend()); const before = stages.takeGraphThreeStage(page, create) as Pretend; before.lose(); stages.returnGraphThreeStage(before); expect(before.calls).toEqual(['removed', 'disposed']);
    const after = stages.takeGraphThreeStage(page, create) as Pretend; expect(after).not.toBe(before); stages.returnGraphThreeStage(after); after.lose();
    expect(stages.takeGraphThreeStage(page, create)).not.toBe(after); expect(after.calls).toContain('disposed'); expect(create).toHaveBeenCalledTimes(3);
  });

  it('stays in its own document', () => {
    const create = vi.fn((of: Document) => pretend(of)); const here = stages.takeGraphThreeStage(page, create) as Pretend; stages.returnGraphThreeStage(here);
    expect(stages.takeGraphThreeStage({ name: 'other' } as unknown as Document, create)).not.toBe(here); expect(here.calls).toContain('given up');
  });
});
