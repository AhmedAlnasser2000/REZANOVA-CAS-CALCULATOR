// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GraphDocumentV4, GraphSampleRequestV6, GraphViewportV1 } from '../../../lib/graphing';

// The motion samples through the worker's entry point and reads the page's rows; both are stood in for here.
const { runGraphSampleWithOoe } = vi.hoisted(() => ({
  runGraphSampleWithOoe: vi.fn(async (request: GraphSampleRequestV6) => ({
    payload: { status: 'complete', scene: { planarScene: { paths: [{ pathId: `${request.quality}`, itemId: request.items[0]?.itemId }], regions: [], pointBatches: [] } } },
    ooe: { commitAssessment: { legality: 'commitAllowed' }, releasedBufferBytes: 0 },
  })),
}));
vi.mock('../../../lib/graphing', async (importOriginal) => ({
  ...await importOriginal<typeof import('../../../lib/graphing')>(),
  runGraphSampleWithOoe,
  graphSamplingApplicationHost: { supersedeActive: vi.fn() },
}));
vi.mock('../graph-controller-support', () => ({
  // Two curves: one depends on the slider a, the other on nothing.
  classifiedGraphItems: () => [
    { itemId: 'with-a', visible: true, kind: 'relation', relation: { kind: 'explicit-y' }, symbols: ['a'] },
    { itemId: 'plain', visible: true, kind: 'relation', relation: { kind: 'explicit-y' }, symbols: [] },
  ],
  graphItemFreeSymbols: (item: { symbols: string[] }) => new Set(item.symbols),
  graphParameterEnvironment: () => ({ a: 1 }),
}));

import { createGraphMotion } from './useGraphLiveLane';

const view = (xMin: number): GraphViewportV1 => ({ coordinateSystem: 'cartesian', xMin, xMax: xMin + 20, yMin: -6, yMax: 6 });
const saved = view(-10);

function setup() {
  const frames: Array<() => void> = [];
  const commit = vi.fn();
  const motion = createGraphMotion({ now: () => 0, requestFrame: (callback) => { frames.push(callback); } });
  motion.setPage({ commit, document: { documentId: 'doc', mathematicsRevision: 3 } as GraphDocumentV4,
    size: { width: 400, height: 300 }, viewport: saved, workspace: { workspaceInstanceId: 'w', workspaceInstanceLabel: 'W' } });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  return { motion, commit, frame: async () => { frames.splice(0).forEach((callback) => callback()); await settle(); }, settle };
}

const requests = () => runGraphSampleWithOoe.mock.calls.map(([request]) => request);

describe('graph motion: a moving view', () => {
  beforeEach(() => { runGraphSampleWithOoe.mockClear(); });

  it('samples every sampled row for the newest view, at the settled quality, and keeps the view out of the slider values', async () => {
    const t = setup();
    t.motion.moveView(view(-9));
    t.motion.moveView(view(-8));
    await t.frame();
    expect(requests()).toHaveLength(1);
    const [request] = requests();
    expect(request!.viewport).toEqual(view(-8));
    expect(request!.items.map((item) => item.itemId)).toEqual(['with-a', 'plain']);
    expect(request!.quality).toBe('settled');
    expect(request!.parameterEnvironment).toEqual({ a: 1 });
    expect(t.motion.isLive()).toBe(true);
    expect(t.motion.isSymbolLive()).toBe(false);
    expect(t.motion.values()).toBeNull();
    expect(t.motion.getPicture()).toMatchObject({ sourceViewport: view(-8), values: {} });
  });

  it('samples only the rows that depend on a moving slider when the view stands still', async () => {
    const t = setup();
    t.motion.set('a', 2);
    await t.frame();
    const [request] = requests();
    expect(request!.items.map((item) => item.itemId)).toEqual(['with-a']);
    expect(request!.viewport).toBe(saved);
    expect(request!.parameterEnvironment).toEqual({ a: 2 });
    expect(t.motion.isSymbolLive()).toBe(true);
  });

  it('tells those who follow the sliders nothing of a step of the view, and the others of every step', async () => {
    const t = setup();
    const sliders = vi.fn(); const steps = vi.fn();
    t.motion.subscribe(sliders); t.motion.subscribeMotion(steps);
    t.motion.moveView(view(-9)); await t.frame();
    t.motion.moveView(view(-8)); await t.frame();
    t.motion.endView();
    expect(sliders).not.toHaveBeenCalled();
    expect(steps.mock.calls.length).toBeGreaterThanOrEqual(3);
    // A slider that moves is told, with its value alone.
    t.motion.set('a', 2); t.motion.moveView(view(-7)); await t.frame();
    expect(sliders).toHaveBeenLastCalledWith({ a: 2 });
  });

  it('ends a pan at the release without saving anything to the document, and holds nothing afterwards', async () => {
    const t = setup();
    t.motion.moveView(view(-9)); await t.frame();
    t.motion.endView();
    expect(t.motion.isLive()).toBe(false);
    expect(t.commit).not.toHaveBeenCalled();
    expect(t.motion.values()).toBeNull();
    // A second end has nothing to do.
    t.motion.endView();
    expect(t.motion.isLive()).toBe(false);
    // Nothing of the view is left in the lane: a slider that moves next concerns only its own rows.
    runGraphSampleWithOoe.mockClear();
    t.motion.set('a', 2); await t.frame();
    expect(requests()[0]!.items.map((item) => item.itemId)).toEqual(['with-a']);
  });

  it('does not end a pan by itself while the pointer is held still: it is polished and waits for the release', async () => {
    const t = setup();
    t.motion.moveView(view(-9)); await t.frame();
    await t.frame(); await t.frame();
    expect(t.motion.isLive()).toBe(true);
    expect(requests().map((request) => request.quality)).toEqual(['settled', 'polish']);
    expect(t.motion.getPicture()).toMatchObject({ quality: 'polish', sourceViewport: view(-9) });
  });

  it('saves a slider that moved with the view when the view ends', async () => {
    const t = setup();
    t.motion.set('a', 2); t.motion.moveView(view(-9)); await t.frame();
    t.motion.endView();
    expect(t.commit).toHaveBeenCalledTimes(1);
    expect(t.commit).toHaveBeenCalledWith({ a: 2 }, {});
  });

  it('ends a wheel zoom by itself, once, when the wheel is still, and does not polish in the lane', async () => {
    const t = setup();
    const onEnd = vi.fn();
    t.motion.moveView(view(-9), onEnd); await t.frame();
    t.motion.moveView(view(-8), onEnd); await t.frame();
    // The newest view is drawn; a newer step may still come with the next frame.
    expect(onEnd).not.toHaveBeenCalled();
    await t.frame();
    expect(onEnd).toHaveBeenCalledTimes(1);
    expect(onEnd).toHaveBeenCalledWith(view(-8));
    expect(t.motion.isLive()).toBe(false);
    expect(t.commit).not.toHaveBeenCalled();
    await t.frame(); await t.frame();
    expect(onEnd).toHaveBeenCalledTimes(1);
    expect(requests().map((request) => request.quality)).toEqual(['settled', 'settled']);
  });

  it('does not end a wheel zoom while steps keep coming', async () => {
    const t = setup();
    const onEnd = vi.fn();
    for (const x of [-9, -8, -7, -6]) { t.motion.moveView(view(x), onEnd); await t.frame(); }
    expect(onEnd).not.toHaveBeenCalled();
  });

  it('samples the rested view until the page holds it', async () => {
    const t = setup();
    t.motion.moveView(view(-9)); await t.frame();
    t.motion.endView();
    runGraphSampleWithOoe.mockClear();
    // A slider moves before the page has rendered with the new view: it is drawn in the rested view.
    t.motion.set('a', 2); await t.frame();
    expect(requests()[0]!.viewport).toEqual(view(-9));
    t.motion.rest();
    // The page now holds the view; a newer saved view is the one to use.
    t.motion.setPage({ commit: t.commit, document: { documentId: 'doc', mathematicsRevision: 3 } as GraphDocumentV4,
      size: { width: 400, height: 300 }, viewport: view(-9), workspace: { workspaceInstanceId: 'w', workspaceInstanceLabel: 'W' } });
    t.motion.setPage({ commit: t.commit, document: { documentId: 'doc', mathematicsRevision: 3 } as GraphDocumentV4,
      size: { width: 400, height: 300 }, viewport: view(5), workspace: { workspaceInstanceId: 'w', workspaceInstanceLabel: 'W' } });
    runGraphSampleWithOoe.mockClear();
    t.motion.set('a', 3); await t.frame();
    expect(requests()[0]!.viewport).toEqual(view(5));
  });
});
