// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, describe, expect, it } from 'vitest';
import type { GraphSceneRegionRuntimeV2 } from '../../contracts';
import { GraphSvgReferenceRenderer } from './renderer';

const viewport = { coordinateSystem: 'cartesian' as const, xMin: -10, xMax: 10, yMin: -10, yMax: 10 };
/** Two triangles that share a side; `reads` counts how often the corners are looked at. */
function square(itemId: string, side: number) {
  let reads = 0;
  const vertices = new Proxy(new Float64Array([0, 0, side, 0, side, side, 0, side]), {
    get: (target, key) => { if (typeof key === 'string' && /^\d+$/u.test(key)) reads += 1; return Reflect.get(target, key, target); },
  });
  const region: GraphSceneRegionRuntimeV2 = { regionId: `${itemId}.region`, itemId, vertices, triangleIndices: new Uint32Array([0, 1, 2, 0, 2, 3]), boundaryPathIds: [] };
  return { region, reads: () => reads };
}

let host: HTMLDivElement;
function mounted() {
  host = document.body.appendChild(document.createElement('div'));
  const renderer = new GraphSvgReferenceRenderer(); renderer.mount(host); renderer.resize(200, 200, 1);
  return renderer;
}
afterEach(() => host.remove());
const outline = (group: string) => host.querySelector(`.${group} [data-region-id="a.region"]`)?.getAttribute('d') ?? null;

describe('regions in the SVG renderer', () => {
  it('writes the outline of a region that the GPU draws only when it is shown', () => {
    const renderer = mounted(); renderer.setSuppressedItems(new Set(['a']));
    const { region, reads } = square('a', 5);
    const frame = { paths: [], regions: [region], sourceViewport: viewport, itemIds: ['a'] };
    renderer.setGestureScene(frame);
    const group = [...host.querySelectorAll('[data-region-id="a.region"]')][0]!.parentElement!.classList[0]!;
    expect(outline(group)).toBeNull(); expect(reads()).toBe(0);
    renderer.setSuppressedItems(new Set());
    expect(outline(group)).toBe('M100.00 100.00L150.00 100.00L150.00 50.00ZM100.00 100.00L150.00 50.00L100.00 50.00Z');
    // Each corner is read once, though the triangles share two.
    expect(reads()).toBe(8);
  });

  it('shows the newest outline when a region was hidden while it changed', () => {
    const renderer = mounted();
    const show = (side: number) => renderer.setGestureScene({ paths: [], regions: [square('a', side).region], sourceViewport: viewport, itemIds: ['a'] });
    show(5); const group = [...host.querySelectorAll('[data-region-id="a.region"]')][0]!.parentElement!.classList[0]!; const first = outline(group);
    renderer.setSuppressedItems(new Set(['a'])); show(2); expect(outline(group)).toBe(first);
    renderer.setSuppressedItems(new Set()); expect(outline(group)).toContain('L120.00 100.00');
  });
});
