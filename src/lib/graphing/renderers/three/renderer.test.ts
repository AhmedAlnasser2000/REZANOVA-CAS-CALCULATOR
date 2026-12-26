// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';
import { describe, expect, it, vi } from 'vitest';
import type { GraphCameraStateV1, GraphRendererSceneFrame } from '../../contracts';
import { GraphThreeRenderer } from './renderer';

// What the renderer decides without a graphics card: where the light comes from, and what lies under a click.

const camera: GraphCameraStateV1 = {
  version: 1, projection: 'perspective', orientation: 'free', position: { x: 0, y: -10, z: 10 }, target: { x: 0, y: 0, z: 0 },
  up: { x: 0, y: 0, z: 1 }, perspectiveFovDegrees: 45, orthographicScale: 12,
};
const WIDTH = 800; const HEIGHT = 600;

/** z = 1 over [−3, 3] × [−3, 3] in four cells, and the line y = 2.5 on the floor. */
function frame(): GraphRendererSceneFrame {
  const positions: number[] = []; const triangleIndices: number[] = [];
  for (const [x, y] of [[-3, -3], [0, -3], [0, 0], [-3, 0]] as const) {
    const base = positions.length / 3;
    positions.push(x, y, 1, x + 3, y, 1, x + 3, y + 3, 1, x, y + 3, 1);
    triangleIndices.push(base, base + 1, base + 2, base, base + 2, base + 3);
  }
  const mesh = { meshId: 'm', itemId: 'surface', positions: new Float64Array(positions), triangleIndices: new Uint32Array(triangleIndices),
    normals: new Float32Array(positions.length).fill(0), contourCoordinates: new Float64Array([-3, -1, 1.2, 3, -1, 1.2]), contourOffsets: new Uint32Array([0]), truncated: false };
  const path = { pathId: 'p', itemId: 'line', coordinates: new Float64Array([-8, 5, 8, 5]), segmentOffsets: new Uint32Array([0]), strokeRole: 'default' };
  return { version: 3, scene: { surfaceMeshes: [mesh], planarScene: { sceneRevision: 7, paths: [path], regions: [], pointBatches: [
    { pointBatchId: 'b', itemId: 'dot', coordinates: new Float64Array([6, 5.6]), marker: 'filled' }] } } } as unknown as GraphRendererSceneFrame;
}

function opened(state: Partial<GraphCameraStateV1> = {}, verticalExaggeration = 1) {
  const renderer = new GraphThreeRenderer({ onContextLost: vi.fn(), onContextRestored: vi.fn() });
  const inside = renderer as unknown as { canvas: unknown; scene: THREE.Scene; camera: THREE.Camera; applyPresentation: () => void };
  inside.canvas = { dataset: {}, getBoundingClientRect: () => ({ left: 0, top: 0, width: WIDTH, height: HEIGHT }) };
  renderer.resize(WIDTH, HEIGHT, 1); renderer.setScene(frame());
  const look = { version: 1 as const, camera: { ...camera, ...state }, selectedItemId: null, verticalExaggeration, wireframe: false };
  renderer.setCamera(look); inside.scene.updateMatrixWorld(true);
  const screen = (x: number, y: number, z: number) => { const at = new THREE.Vector3(x, y, z).project(inside.camera); return [(at.x + 1) / 2 * WIDTH, (1 - at.y) / 2 * HEIGHT] as const; };
  return { renderer, inside, look, hit: (x: number, y: number, z: number, off = 0) => { const [px, py] = screen(x, y, z); return renderer.hitTest(px, py + off); } };
}

describe('the 3D renderer', () => {
  it('lights the graph from the sky above it', () => {
    const { inside } = opened(); const sky = inside.scene.children.find((entry) => entry instanceof THREE.HemisphereLight)!;
    expect(sky.position.toArray()).toEqual([0, 0, 1]);
  });

  it.each([1, 2, 5])('gives the graph’s own height under a click when Height is %ix', (stretch) => {
    const hit = opened({}, stretch).hit(1, 1, stretch)!;
    expect(hit.itemId).toBe('surface'); expect(hit.world.x).toBeCloseTo(1, 5); expect(hit.world.y).toBeCloseTo(1, 5); expect(hit.world.z).toBeCloseTo(1, 5);
    // The cell of the net that was hit, and how far away.
    expect(hit.cell).toEqual({ xMin: 0, xMax: 3, yMin: 0, yMax: 3 }); expect(hit.depth).toBeCloseTo(Math.hypot(1, 11, 10 - stretch), 4);
  });

  it('reaches what is in front of the camera’s own plane when there is no perspective', () => {
    // The camera stands below the surface it looks at; without perspective the surface is still drawn, and can be clicked.
    const { hit } = opened({ projection: 'orthographic', position: { x: 0, y: -0.1, z: 0.1 } });
    expect(hit(1, 1, 1)?.itemId).toBe('surface');
  });

  it('takes a thin line and a point from a few pixels away, and a contour line never', () => {
    const { hit } = opened();
    expect(hit(-6, 5, 0, 6)?.itemId).toBe('line'); expect(hit(-6, 5, 0, 14)).toBeNull();
    expect(hit(6, 5.6, 0, 4)?.itemId).toBe('dot'); expect(hit(6, 5.6, 0, -14)).toBeNull();
    // The contour drawn 0.2 above the surface is not what is hit.
    expect(hit(1, -1, 1.2)?.world.z).toBeCloseTo(1, 5);
  });

  it('hits nothing that is not shown: the coarse mesh behind a surface the graphics card draws', () => {
    const { hit, inside } = opened(); expect(hit(1, -1, 1)?.itemId).toBe('surface');
    for (const object of (inside as unknown as { itemObjects: Map<string, THREE.Object3D[]> }).itemObjects.get('surface')!) object.visible = false;
    expect(hit(1, -1, 1)).toBeNull();
  });

  it.each([1e-6, 1e7])('cuts nothing away from a graph %d wide', (width) => {
    const { inside } = opened({ position: { x: 0, y: -2 * width, z: 0 } });
    for (const y of [-width, 0, width]) expect(Math.abs(new THREE.Vector3(0, y, 0).project(inside.camera as THREE.PerspectiveCamera).z)).toBeLessThan(1);
  });

  it('restyles the items only when the selection or the wireframe changes', () => {
    const { renderer, inside, look } = opened(); const restyle = vi.spyOn(inside, 'applyPresentation');
    renderer.setCamera({ ...look, camera: { ...look.camera, position: { x: 1, y: -9, z: 9 } } }); expect(restyle).not.toHaveBeenCalled();
    renderer.setCamera({ ...look, selectedItemId: 'surface' }); renderer.setCamera({ ...look, selectedItemId: 'surface', wireframe: true });
    expect(restyle).toHaveBeenCalledTimes(2);
  });
});
