// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Line2 } from 'three/addons/lines/Line2.js';
import type { GraphCameraStateV1, GraphRendererFieldFrameV1, GraphRendererSceneFrame, GraphSpaceV1 } from '../../contracts';
import { GRAPH_SPACES } from '../../spaces';
import { compileGraphExpression } from '../../evaluator';
import { translateGraphRealPlan } from '../gpu/real-program';
import { GraphThreeRenderer, surfaceResolution } from './renderer';
import { EDGE_PIXELS } from './space';
import { spaceColors } from './space-colors.test-support';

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
  it('lights the graph from the sky above it, in the colours of its space', () => {
    const { inside, renderer } = opened(); let sky: THREE.HemisphereLight | null = null; inside.scene.traverse((entry) => { if (entry instanceof THREE.HemisphereLight) sky = entry; });
    const light = sky! as THREE.HemisphereLight; expect(light.position.toArray()).toEqual([0, 0, 1]);
    for (const space of ['evening', 'day'] as const) {
      renderer.setPresentation({ version: 2, contentRevision: 1, theme: 'paper', space, spaceColors: spaceColors(space), colorVisionMode: 'standard', items: [] });
      expect(`#${light.color.getHexString()}`).toBe(spaceColors(space).skyLight); expect(`#${light.groundColor.getHexString()}`).toBe(spaceColors(space).groundLight);
    }
  });

  it('gives curves a dark edge where a space asks for one, under every curve and never under a click', () => {
    const { inside, renderer, hit } = opened(); const line = () => (inside as unknown as { itemObjects: Map<string, Array<Line2>> }).itemObjects.get('line')!;
    const show = (space: GraphSpaceV1) => renderer.setPresentation({ version: 2, contentRevision: 1, theme: 'technical', space, spaceColors: spaceColors(space), colorVisionMode: 'standard', items: [] });
    show('day'); const [edge, curve] = line(); expect(edge!.material.visible).toBe(true); expect(edge!.renderOrder).toBeLessThan(curve!.renderOrder);
    expect(`#${edge!.material.color.getHexString()}`).toBe(spaceColors('day').edge); expect(edge!.material.linewidth - curve!.material.linewidth).toBe(2 * EDGE_PIXELS);
    show('dark'); expect(edge!.material.visible).toBe(false); expect(curve!.material.visible).toBe(true); show('day');
    curve!.visible = false; expect(hit(-6, 5, 0)).toBeNull();
  });

  it('draws the ground’s lines that Grid & Axes asks for', () => {
    const { inside, renderer } = opened(); const ground = () => { let found: THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial> | null = null; inside.scene.traverse((entry) => { if (((entry as THREE.Mesh).material as THREE.Material | undefined)?.name === 'graph-ground') found = entry as never; }); return found! as THREE.Mesh<THREE.BufferGeometry, THREE.ShaderMaterial>; };
    const show = (kind: 'cartesian' | 'none', minor: boolean, major: boolean) => {
      renderer.setView({ version: 1, viewport: { coordinateSystem: 'cartesian', xMin: -10, xMax: 10, yMin: -6, yMax: 6 }, grid: { version: 3, kind, strokes: [], numbers: [], lines: { minor, major }, mark: '', zoom: '' },
        policy: { quality: 'settled', reducedMotion: false, maximumVertices: 1, maximumLabels: 1, pixelRatioCap: 1 } });
      const mesh = ground(); return { shown: mesh.visible, strongest: Math.max(...(mesh.material.uniforms.uStrength!.value as THREE.Vector4).toArray()) };
    };
    expect(show('none', true, true).shown).toBe(false); expect(show('cartesian', true, true)).toEqual({ shown: true, strongest: GRAPH_SPACES.dark.major });
    expect(show('cartesian', true, false).strongest).toBe(GRAPH_SPACES.dark.minor); expect(show('cartesian', false, true).strongest).toBe(GRAPH_SPACES.dark.major); expect(show('cartesian', false, false)).toEqual({ shown: true, strongest: 0 });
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

  it('gives a small picture fewer points than a large one, and as fine a surface', () => {
    const phone = surfaceResolution(384, 0, { width: 390, height: 520 }); expect(phone).toBe(224); expect(surfaceResolution(384, 0, { width: 1440, height: 810 })).toBe(384);
    // A small change of size keeps the grid; the coarser steps on a slow device stay in their order.
    expect(surfaceResolution(384, 0, { width: 390, height: 540 })).toBe(phone); expect([0, 1, 2, 3, 4].map((level) => surfaceResolution(384, level, { width: 390, height: 520 }))).toEqual([224, 149, 112, 75, 56]);
    expect(surfaceResolution(384, 0, { width: 120, height: 90 })).toBe(96); expect(surfaceResolution(384, 4, { width: 10, height: 10 })).toBe(32);
  });
});

describe('a surface whose program the graphics card is still making', () => {
  const frames: Array<() => void> = []; const next = () => frames.splice(0).forEach((run) => run());
  beforeEach(() => { frames.length = 0; vi.stubGlobal('requestAnimationFrame', (run: () => void) => frames.push(run)); vi.stubGlobal('cancelAnimationFrame', () => { frames.length = 0; }); vi.stubGlobal('window', { devicePixelRatio: 1 }); });
  afterEach(() => vi.unstubAllGlobals());

  function field(sourceRevision: number, factor: number) {
    const compiled = compileGraphExpression({ planId: 'surface', sourceRevision, expression: { mathJson: ['Multiply', factor, 'x', 'y'], freeSymbols: ['x', 'y'] } }); if (!compiled.ok) throw new Error('no plan');
    const program = translateGraphRealPlan(compiled.plan); if (!('kind' in program)) throw new Error(program.reason);
    return { version: 1, items: [{ itemId: 'surface', route: 'real-surface', program, surface: { domain: { xMin: -3, xMax: 3, yMin: -3, yMax: 3 }, resolution: 96 } }], parameters: {} } as unknown as GraphRendererFieldFrameV1;
  }
  function onCard() {
    const onFieldsReady = vi.fn(); const renderer = new GraphThreeRenderer({ onContextLost: vi.fn(), onContextRestored: vi.fn(), onFieldsReady }); const made = new Set<unknown>(); let lost = false;
    const inside = renderer as unknown as { renderer: unknown; canvas: unknown; gpuSurfaceRoot: THREE.Group; itemObjects: Map<string, THREE.Object3D[]> };
    inside.canvas = { dataset: {}, width: 0, height: 0 };
    inside.renderer = { compile: vi.fn(), render: vi.fn(), resetState: vi.fn(), getPixelRatio: () => 1, setDrawingBufferSize: vi.fn(), setClearColor: vi.fn(), getContext: () => ({ isContextLost: () => lost }),
      properties: { get: (material: unknown) => ({ currentProgram: { isReady: () => made.has(material) } }) } };
    renderer.resize(WIDTH, HEIGHT, 1); renderer.setScene(frame());
    const surfaces = () => inside.gpuSurfaceRoot.children as THREE.Mesh[]; const cpu = () => inside.itemObjects.get('surface')![0]!.visible;
    return { renderer, onFieldsReady, surfaces, cpu, finish: () => surfaces().forEach((mesh) => made.add(mesh.material)), lose: (gone: boolean) => { lost = gone; } };
  }

  it('leaves the drawing before it in place until it is ready, then takes over once', () => {
    const { renderer, onFieldsReady, surfaces, cpu, finish } = onCard(); renderer.setFieldFrame(field(1, 1)); next();
    expect(surfaces().map((mesh) => mesh.visible)).toEqual([false]); expect(cpu()).toBe(true); expect(renderer.getFieldStatus().drawnItemIds).toEqual([]);
    finish(); next(); expect(surfaces().map((mesh) => mesh.visible)).toEqual([true]); expect(cpu()).toBe(false); expect(renderer.getFieldStatus().drawnItemIds).toEqual(['surface']); expect(onFieldsReady).toHaveBeenCalledOnce(); expect(frames).toHaveLength(0);
    // The next formula: its own coarse mesh is there first, so the old formula's surface goes with the old mesh.
    const [old] = surfaces(); renderer.setFieldFrame(field(2, 2)); expect(old!.visible).toBe(true); expect(surfaces()).toHaveLength(2);
    renderer.setScene(frame()); expect(surfaces()).not.toContain(old); expect(cpu()).toBe(true); finish(); next(); expect(surfaces().map((mesh) => mesh.visible)).toEqual([true]); expect(cpu()).toBe(false);
  });

  it('forgets a formula that was typed over, and one that came back needs no waiting', () => {
    const { renderer, surfaces, finish } = onCard(); renderer.setFieldFrame(field(1, 1)); finish(); next(); const [first] = surfaces();
    for (const revision of [2, 3, 4]) renderer.setFieldFrame(field(revision, revision)); expect(surfaces()).toHaveLength(2);
    renderer.setFieldFrame(field(1, 1)); expect(surfaces()).toEqual([first]); expect(first!.visible).toBe(true); next(); expect(frames).toHaveLength(0);
    renderer.setFieldFrame(field(5, 5)); renderer.setFieldFrame(null); expect(surfaces()).toEqual([]); next(); expect(frames).toHaveLength(0);
  });

  it('is still awaited after the browser took the context away and gave it back', () => {
    const { renderer, surfaces, finish, lose } = onCard(); renderer.setFieldFrame(field(1, 1)); lose(true); next(); expect(frames).toHaveLength(0);
    lose(false); renderer.handleContextRestored(); finish(); next(); expect(surfaces().map((mesh) => mesh.visible)).toEqual([true]);
  });
});
