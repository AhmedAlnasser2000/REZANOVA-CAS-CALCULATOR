// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { renderHook } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { GraphDocumentV4, GraphHitResult, GraphSpatialSceneRuntimeV2, GraphViewportV1, InteractiveGraph3dRenderer } from '../../../lib/graphing';
import { useSurfacePicking } from './useSurfacePicking';
import { fit, project, type Vec, type View } from './view-camera';

// Which of the drawn things a click means, and what is read there.

const size = { width: 800, height: 600 }; const viewport: GraphViewportV1 = { coordinateSystem: 'cartesian', xMin: -3, xMax: 3, yMin: -3, yMax: 3 };
const above = fit([[-3, 3], [-3, 3], [-1, 3]], -Math.PI / 2, Math.PI / 2, size, { flat: true, tan: Math.tan(Math.PI / 8) });
const slanted: View = { ...above, az: -1, el: 0.6 };
const expression = (mathJson: unknown, ...freeSymbols: string[]) => ({ mathJson, freeSymbols });
const surface = (itemId: string, z: unknown) => ({ kind: 'relation', itemId, visible: true, source: { sourceRevision: 1 }, relation: { kind: 'real-surface', z } });
const curve = (itemId: string, value: unknown) => ({ kind: 'relation', itemId, visible: true, source: { sourceRevision: 1 }, relation: { kind: 'explicit-y', rhs: value } });
/** y = x² on the floor. */
const line = { sceneRevision: 1, regions: [], pointBatches: [], labels: [],
  paths: [{ pathId: 'floor', itemId: 'floor', coordinates: new Float64Array(Array.from({ length: 121 }, (_, index) => -3 + index / 20).flatMap((x) => [x, x * x])), segmentOffsets: new Uint32Array([0]), strokeRole: 'default' }] };

function picker(items: unknown[], { parameters = {}, grids = [] as string[], hit = null as Partial<GraphHitResult> | null, stretch = 1 } = {}) {
  const host = document.createElement('div'); host.getBoundingClientRect = () => ({ left: 0, top: 0, ...size }) as DOMRect;
  const renderer = { hitTest: vi.fn(() => hit), getSurfaceGrid: (itemId: string) => (grids.includes(itemId) ? { domain: viewport, resolution: 128 } : null) } as unknown as InteractiveGraph3dRenderer;
  const { result } = renderHook(() => useSurfacePicking({ document: { items } as unknown as GraphDocumentV4, parameters, piecewiseConditions: undefined, scene: { surfaceMeshes: [], planarScene: line } as unknown as GraphSpatialSceneRuntimeV2, sceneViewport: viewport, stretch, viewport }));
  const picking = result.current;
  return { picking, click(view: View, place: Vec) { const { x, y } = project(view, place, size); const met = picking.meet(renderer, host, view, size, x, y); return { met, read: met && picking.read(view, size, met, x, y) }; } };
}

describe('what a click in 3D means', () => {
  it('follows the net the graphics card draws, for every surface, and takes the nearest', () => {
    const items = [surface('low', expression(0)), surface('high', expression(['Multiply', 'x', 'y'], 'x', 'y'))];
    const { click, picking } = picker(items, { grids: ['low', 'high'] });
    const up = click(above, [1.5, 1, 1.5]); expect(up.read).toMatchObject({ itemId: 'high', x: 1.5, y: 1 }); expect(picking.show(up.read!)!.text()).toBe('(1.5, 1, 1.5)');
    // Where x·y is below the floor, the floor plane is seen.
    expect(click(above, [1.5, -1, 0]).read).toMatchObject({ itemId: 'low', x: 1.5, y: -1 });
    // The renderer answers only for what it draws itself, by how far away that is.
    const near = { itemId: 'dot', depth: 1, sceneRevision: 1 }; const far = { ...near, depth: 1e9 };
    expect(picker(items, { grids: ['low', 'high'], hit: near }).click(above, [1.5, 1, 1.5]).met!.itemId).toBe('dot'); expect(picker(items, { grids: ['low', 'high'], hit: far }).click(above, [1.5, 1, 1.5]).met!.itemId).toBe('high');
    expect(picker(items).click(above, [1.5, 1, 1.5]).met).toBeNull();
  });

  it('reads with the sliders as they are, and follows them', () => {
    const items = [surface('wave', expression(['Multiply', 'a', 'x'], 'a', 'x'))]; const { click } = picker(items, { grids: ['wave'], parameters: { a: 2 } });
    const { read } = click(slanted, [0.5, 0.5, 1]); expect(read!.x).toBeCloseTo(0.5, 2); expect(picker(items, { parameters: { a: 2 } }).picking.show({ ...read!, x: 0.5, y: 0.5 })!.text()).toBe('(0.5, 0.5, 1)');
    const later = picker(items, { parameters: { a: -4 }, stretch: 5 }).picking.show({ ...read!, x: 0.5, y: 0.5 })!; expect(later.text()).toBe('(0.5, 0.5, −2)'); expect(later.place).toEqual([0.5, 0.5, -10]);
    // Gone with its graph, and outside the part that is drawn.
    expect(picker([]).picking.show(read!)).toBeNull(); expect(picker(items, { parameters: { a: 2 } }).picking.show({ ...read!, x: 4 })).toBeNull();
  });

  it('reads a curve on the floor as a 2D graph does', () => {
    const { click, picking } = picker([curve('floor', expression(['Power', 'x', 2], 'x'))], { hit: { itemId: 'floor', depth: above.dist, sceneRevision: 1 } });
    const { read } = click(above, [1.5, 2.25, 0]); expect(read).toMatchObject({ itemId: 'floor', x: 1.5, y: 2.25 }); const shown = picking.show(read!)!; expect(shown.text()).toBe('(1.5, 2.25)'); expect(shown.place).toEqual([1.5, 2.25, 0]); expect(shown.sentence).toBe('Exact values.');
    // Beside the curve there is nothing to read.
    expect(click(above, [-0.5, 2.5, 0]).read).toBeNull();
  });

  it('knows when a surface stands before the point', () => {
    const { picking } = picker([surface('hill', expression(['Multiply', 3, ['Exp', ['Negate', ['Add', ['Power', 'x', 2], ['Power', 'y', 2]]]]], 'x', 'y'))]); const low: View = { ...above, flat: true, az: -Math.PI / 2, el: 0.15, target: [0, 0, 1] };
    const hidden = (place: Vec) => picking.hidden(low, size, place, project(low, place, size));
    expect(hidden([0, 2.5, 3 * Math.exp(-6.25)])).toBe(true); expect(hidden([0, -1, 3 * Math.exp(-1)])).toBe(false);
  });
});
