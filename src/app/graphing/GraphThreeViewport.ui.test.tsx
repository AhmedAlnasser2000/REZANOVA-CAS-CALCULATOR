// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { type GraphDocumentV4, type GraphHitResult, type GraphPaneViewStateV1, type GraphSpatialSceneRuntimeV2 } from '../../lib/graphing';
import { DEFAULT_GRAPH_THREE_CONTROLS, withViewFeel } from '../../lib/graphing/three-controls/setting';
import { choose } from '../../test-utils/choose';
import { GraphThreeViewport } from './GraphThreeViewport';
import { GraphThreeControlsContext } from './three-controls/controls-context';

const { createGraphThreeRenderer, renderer } = vi.hoisted(() => {
  const renderer = {
    capabilities: { rendererId: 'three-webgl', interactive: true, hitTesting: true, regionFill: true, polarGrid: false, contextRecovery: true, maximumVertices: 350_000 },
    mount: vi.fn(), resize: vi.fn(), setView: vi.fn(), setScene: vi.fn(), setPresentation: vi.fn(), setCamera: vi.fn(), clear: vi.fn(), dispose: vi.fn(),
    hitTest: vi.fn((): GraphHitResult | null => null), getSurfaceGrid: vi.fn(() => null), handleContextRestored: vi.fn(),
  };
  return { createGraphThreeRenderer: vi.fn(async () => renderer), renderer };
});
vi.mock('../../lib/graphing', async (importOriginal) => ({ ...(await importOriginal<typeof import('../../lib/graphing')>()), createGraphThreeRenderer }));

const view: GraphPaneViewStateV1 = {
  version: 1, dimension: '3d', verticalExaggeration: 1, wireframe: false, flythroughEnabled: false,
  camera3d: { version: 1, projection: 'perspective', orientation: 'isometric', position: { x: 8, y: -10, z: 8 }, target: { x: 0, y: 0, z: 0 },
    up: { x: 0, y: 0, z: 1 }, perspectiveFovDegrees: 45, orthographicScale: 12 },
};
type Props = Parameters<typeof GraphThreeViewport>[0];
/** Four corners of a surface from −3 to 3, with heights from −1 to 4. */
const surfaceScene = { surfaceMeshes: [{ itemId: 'item.1', positions: new Float64Array([-3, -3, -1, 3, -3, 0, 3, 3, 4, -3, 3, 0]), triangleIndices: new Uint32Array([0, 1, 2, 0, 2, 3]) }],
  planarScene: { sceneRevision: 1, paths: [], regions: [], pointBatches: [], labels: [] } } as unknown as GraphSpatialSceneRuntimeV2;

function renderViewport(overrides: Partial<Props> = {}, setting = DEFAULT_GRAPH_THREE_CONTROLS) {
  const onChangeControls = vi.fn();
  const props: Props = {
    fallback: false, grid: { kind: 'cartesian', major: true, minor: true, axisNumbers: true, angleLabels: false, unitCircle: false },
    onFallbackChange: vi.fn(), onSelectItem: vi.fn(), onSizeChange: vi.fn(), onViewChange: vi.fn(),
    presentation: { version: 2, contentRevision: 0, theme: 'technical', colorVisionMode: 'standard', items: [] },
    scene: null, sceneViewport: null, selectedItemId: 'item.1', view, viewport: { coordinateSystem: 'cartesian', xMin: -10, xMax: 10, yMin: -6, yMax: 6 }, ...overrides,
  };
  const page = (more: Partial<Props> = {}, now = setting) => <GraphThreeControlsContext value={{ setting: now, onChangeControls }}><GraphThreeViewport {...props} {...more} /></GraphThreeControlsContext>;
  const rendered = render(page()); return { props, onChangeControls, again: (more: Partial<Props>, now = setting) => rendered.rerender(page(more, now)), ...rendered };
}
const host = () => screen.getByTestId('graph-three-viewport');
const ready = () => waitFor(() => { expect(host()).toHaveAttribute('data-ready', 'true'); expect(host()).toHaveAttribute('data-camera-position'); });
const camera = (props: Props) => vi.mocked(props.onViewChange).mock.calls.flatMap(([values]) => (values.camera3d ? [values.camera3d] : [])).at(-1);
const click = (x = 480, y = 300) => act(async () => { fireEvent.pointerDown(host(), { button: 0, clientX: x, clientY: y, pointerId: 1 }); fireEvent.pointerUp(host(), { button: 0, clientX: x, clientY: y, pointerId: 1 }); });

describe('GraphThreeViewport', () => {
  beforeEach(() => { vi.clearAllMocks(); createGraphThreeRenderer.mockResolvedValue(renderer); renderer.hitTest.mockReturnValue(null); });

  it('mounts on demand, forwards neutral frames, and disposes deterministically', async () => {
    const { props, unmount } = renderViewport(); await ready();
    expect(renderer.mount).toHaveBeenCalled(); expect(renderer.setCamera).toHaveBeenCalled(); expect(renderer.setView).toHaveBeenCalled();
    expect(renderer.setScene).toHaveBeenCalledWith(null); expect(renderer.setPresentation).toHaveBeenCalledWith(props.presentation);
    unmount(); expect(renderer.dispose).toHaveBeenCalledOnce();
  });

  it('opens a new surface with all of it in view, keeps that view, and never touches a view someone chose', async () => {
    const { props, again } = renderViewport({ scene: surfaceScene, sceneViewport: { coordinateSystem: 'cartesian', xMin: -3, xMax: 3, yMin: -3, yMax: 3 } });
    await waitFor(() => expect(camera(props)).toMatchObject({ target: { x: 0, y: 0, z: 1.5 }, orientation: 'isometric' })); const saved = camera(props)!;
    // Handed back by the page as it was saved, it is not a new view.
    vi.mocked(props.onViewChange).mockClear(); again({ view: { ...view, camera3d: saved } }); await new Promise((done) => setTimeout(done, 60)); expect(props.onViewChange).not.toHaveBeenCalled();
    const chosen = { ...saved, orientation: 'free' as const, position: { x: 1, y: 2, z: 30 } }; again({ view: { ...view, camera3d: chosen } });
    await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'free')); expect(host().dataset.cameraPosition!.split(',').map(Number)).toEqual([expect.closeTo(1, 9), expect.closeTo(2, 9), expect.closeTo(30, 9)]);
  });

  it('goes on with what the person does when views it saved come back late, one after the other', async () => {
    const { props, again } = renderViewport({ scene: surfaceScene, sceneViewport: { coordinateSystem: 'cartesian', xMin: -3, xMax: 3, yMin: -3, yMax: 3 } });
    await waitFor(() => expect(camera(props)).toBeDefined()); const first = camera(props)!; const look = (side: string) => fireEvent.click(screen.getByRole('button', { name: `Look from the ${side}` }));
    look('front'); await waitFor(() => expect(camera(props)).toMatchObject({ orientation: 'front' })); const second = camera(props)!; look('top');
    // Both saved views arrive while the graph turns to the third.
    again({ view: { ...view, camera3d: first } }); again({ view: { ...view, camera3d: second } }); await waitFor(() => expect(camera(props)).toMatchObject({ orientation: 'top' })); expect(host()).toHaveAttribute('data-camera-orientation', 'top');
    // A view from elsewhere still counts, also one that was the graph's before.
    again({ view: { ...view, camera3d: camera(props)! } }); again({ view: { ...view, camera3d: first } }); await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'isometric'));
  });

  it('draws nothing from another view before the opening one, and opens again after an undo to the beginning', async () => {
    // The drawing arrives after the first picture.
    const { props, again } = renderViewport(); await ready(); again({ scene: surfaceScene, sceneViewport: { coordinateSystem: 'cartesian', xMin: -3, xMax: 3, yMin: -3, yMax: 3 } });
    const ways = () => renderer.setCamera.mock.calls.map(([frame]) => { const { position, target } = (frame as { camera: typeof view.camera3d }).camera; return ((position.z - target.z) / Math.hypot(position.x - target.x, position.y - target.y)).toFixed(3); });
    await waitFor(() => expect(camera(props)).toBeDefined()); expect(new Set(ways())).toEqual(new Set(['0.257'])); const first = camera(props)!;
    const drawing = { scene: surfaceScene, sceneViewport: { coordinateSystem: 'cartesian' as const, xMin: -3, xMax: 3, yMin: -3, yMax: 3 } };
    again({ ...drawing, view: { ...view, camera3d: first } }); fireEvent.click(screen.getByRole('button', { name: 'Look from the front' })); await waitFor(() => expect(camera(props)).toMatchObject({ orientation: 'front' })); again({ ...drawing, view: { ...view, camera3d: camera(props)! } });
    renderer.setCamera.mockClear(); again({ ...drawing, view }); await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'isometric')); expect(new Set(ways())).toEqual(new Set(['0.257']));
  });

  it('shows the floor whole without saving a view for it', async () => {
    const { props } = renderViewport(); await ready(); await new Promise((done) => setTimeout(done, 60)); expect(props.onViewChange).not.toHaveBeenCalled();
  });

  it('has the lens, the Height, the wireframe and walking in its bar, and no fixed views', async () => {
    const { props } = renderViewport(); await ready(); const bar = screen.getByRole('toolbar', { name: '3D view controls' }); expect(bar.querySelectorAll('button, select')).toHaveLength(4);
    fireEvent.click(screen.getByRole('button', { name: 'Perspective' })); await waitFor(() => expect(camera(props)).toMatchObject({ projection: 'orthographic' })); expect(screen.getByRole('button', { name: 'Perspective' })).toHaveAttribute('aria-pressed', 'false');
    fireEvent.click(screen.getByRole('button', { name: 'Wireframe' })); expect(props.onViewChange).toHaveBeenCalledWith({ wireframe: true });
    fireEvent.click(screen.getByRole('button', { name: 'Walk' })); await waitFor(() => expect(screen.getByText('Walking: W A S D to go, E and Q to rise and sink, Left drag to look, Shift to go faster, Esc to leave')).toBeInTheDocument());
    fireEvent.click(screen.getByRole('button', { name: 'Walk' })); await waitFor(() => expect(screen.queryByText(/^Walking/u)).toBeNull());
  });

  it('offers no walking on a touch screen, which has no keyboard, and its arrow buttons behind a small one', async () => {
    vi.stubGlobal('matchMedia', (query: string) => ({ matches: query.includes('coarse') || query.includes('hover: none'), addEventListener: () => {}, removeEventListener: () => {} }));
    try {
      renderViewport(); await ready(); expect(screen.queryByRole('button', { name: 'Walk' })).toBeNull(); expect(screen.getByRole('button', { name: 'Perspective' })).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Turn left' })).toBeNull(); fireEvent.click(screen.getByRole('button', { name: 'Arrow buttons' })); expect(screen.getByRole('button', { name: 'Turn left' })).toBeInTheDocument();
    } finally { vi.unstubAllGlobals(); }
  });

  it('keeps the same place of the graph in the middle when Height changes', async () => {
    const camera3d = { ...view.camera3d, orientation: 'free' as const, position: { x: 5, y: -9, z: 9 }, target: { x: 1, y: 1, z: 2 } };
    const { props } = renderViewport({ view: { ...view, camera3d } }); await ready(); choose(screen.getByRole('combobox', { name: 'Vertical exaggeration' }), '5');
    expect(props.onViewChange).toHaveBeenCalledWith({ verticalExaggeration: 5, camera3d: expect.objectContaining({ target: { x: expect.closeTo(1, 9), y: expect.closeTo(1, 9), z: expect.closeTo(10, 9) } }) });
    await waitFor(() => expect(host().dataset.cameraTarget!.split(',').map(Number)[2]).toBeCloseTo(10, 9));
  });

  it('keeps no view for the floor alone when Height changes, so the first surface still opens whole', async () => {
    const { again, props } = renderViewport(); await ready(); choose(screen.getByRole('combobox', { name: 'Vertical exaggeration' }), '2'); expect(props.onViewChange).toHaveBeenCalledExactlyOnceWith({ verticalExaggeration: 2 });
    again({ view: { ...view, verticalExaggeration: 2 }, scene: surfaceScene, sceneViewport: { coordinateSystem: 'cartesian', xMin: -3, xMax: 3, yMin: -3, yMax: 3 } }); await waitFor(() => expect(camera(props)).toMatchObject({ target: { x: 0, y: 0, z: 3 } }));
  });

  it('reads a clicked point from the formula, opens it, follows a changed formula, and lets go of it', async () => {
    const surface = (mathJson: unknown) => ({ items: [{ kind: 'relation', itemId: 'item.1', visible: true, source: { sourceRevision: 1 }, relation: { kind: 'real-surface', z: { mathJson, freeSymbols: ['x', 'y'] } } }] }) as unknown as GraphDocumentV4;
    const document = surface(['Add', ['Power', 'x', 2], 'y']); const seen = { ...view, camera3d: { ...view.camera3d, orientation: 'top' as const, position: { x: 0, y: 0, z: 20 }, up: { x: 0, y: 1, z: 0 } } };
    // The middle of the picture is the origin; the renderer says how far away its net is drawn there.
    renderer.hitTest.mockReturnValue({ itemId: 'item.1', sceneRevision: 1, world: { x: 0, y: 0, z: 0 }, distancePixels: 0, depth: 20, cell: { xMin: -1, xMax: 1, yMin: -1, yMax: 1 } });
    const { props, again } = renderViewport({ document, view: seen, gpuRendering: 'off' }); await ready(); await click(); expect(props.onSelectItem).toHaveBeenLastCalledWith('item.1');
    const label = await screen.findByRole('button', { name: 'Point (0, 0, 0)' }); expect(screen.getByRole('status')).toHaveTextContent('Point (0, 0, 0)');
    fireEvent.click(label); expect(label).toHaveTextContent('(0, 0, 0)Exact values.');
    again({ document: surface(['Add', ['Power', 'x', 2], 'y', ['Sqrt', 2]]) }); expect(screen.getByRole('button', { name: /^Point \(0, 0, 1\.4142135623730\d+…\)$/u })).toHaveTextContent('Proved: every digit shown is right.');
    // A screen reader hears the sentence with the label, and nothing by itself each time a slider moves the point.
    expect(screen.getByRole('button', { name: /^Point/u })).toHaveAccessibleDescription('Proved: every digit shown is right.'); expect(screen.getByRole('status')).toHaveTextContent('Point (0, 0, 0)');
    fireEvent.keyDown(screen.getByRole('button', { name: /^Point/u }), { key: 'Escape', code: 'Escape' }); expect(host()).toHaveFocus(); expect(screen.getByRole('status')).toBeEmptyDOMElement(); await waitFor(() => expect(screen.queryByRole('button', { name: /^Point/u })).toBeNull());
    renderer.hitTest.mockReturnValue(null); await click(); expect(props.onSelectItem).toHaveBeenLastCalledWith(null);
  });

  it('puts the label where no control covers it', async () => {
    const box = (left: number, top: number, right: number, bottom: number) => ({ left, top, right, bottom, x: left, y: top, width: right - left, height: bottom - top, toJSON: () => ({}) });
    vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(180); vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(30);
    // The graph stands at (100, 50) in the page; the bar covers what is right of the middle.
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) { return this === host() ? box(100, 50, 1060, 650) : this.classList.contains('graph-three-controls') ? box(590, 200, 1000, 500) : box(0, 0, 0, 0); });
    try {
      renderer.hitTest.mockReturnValue({ itemId: 'item.1', sceneRevision: 1, world: { x: 0, y: 0, z: 0 }, distancePixels: 0, depth: 20, cell: { xMin: -1, xMax: 1, yMin: -1, yMax: 1 } });
      const document = { items: [{ kind: 'relation', itemId: 'item.1', visible: true, source: { sourceRevision: 1 }, relation: { kind: 'real-surface', z: { mathJson: 'x', freeSymbols: ['x'] } } }] } as unknown as GraphDocumentV4;
      renderViewport({ document, gpuRendering: 'off', view: { ...view, camera3d: { ...view.camera3d, orientation: 'top', position: { x: 0, y: 0, z: 20 }, up: { x: 0, y: 1, z: 0 } } } }); await ready(); await click(580, 350);
      expect((await screen.findByRole('button', { name: 'Point (0, 0, 0)' })).style.transform).toBe('translate3d(286px,260px,0)');
    } finally { vi.restoreAllMocks(); }
  });

  it('says that a wall drawn across a break has no number, until the next click or Esc', async () => {
    // z = 1/x, clicked from above on the net between x = −1 and x = 1, where the surface has no point.
    const document = { items: [{ kind: 'relation', itemId: 'item.1', visible: true, source: { sourceRevision: 1 }, relation: { kind: 'real-surface', z: { mathJson: ['Divide', 1, 'x'], freeSymbols: ['x'] } } }] } as unknown as GraphDocumentV4;
    const wall = { itemId: 'item.1', sceneRevision: 1, world: { x: 0, y: 0, z: 0 }, distancePixels: 0, depth: 20, cell: { xMin: -1, xMax: 1, yMin: -1, yMax: 1 } }; renderer.hitTest.mockReturnValue(wall);
    const { again, props } = renderViewport({ document, gpuRendering: 'off', view: { ...view, camera3d: { ...view.camera3d, orientation: 'top', position: { x: 0, y: 0, z: 20 }, up: { x: 0, y: 1, z: 0 } } } }); await ready();
    const words = 'No number here. The drawing may join two sides of a break.'; await click(); expect(props.onSelectItem).toHaveBeenLastCalledWith('item.1'); expect(screen.getByRole('status')).toHaveTextContent(words); expect(screen.getAllByText(words)).toHaveLength(2); expect(screen.queryByRole('button', { name: /^Point/u })).toBeNull();
    fireEvent.keyDown(host(), { key: 'Escape', code: 'Escape' }); expect(screen.queryByText(words)).toBeNull();
    await click(); expect(screen.getAllByText(words)).toHaveLength(2); renderer.hitTest.mockReturnValue(null); await click(); expect(screen.queryByText(words)).toBeNull();
    // The note belongs to the drawing it was read from: another formula may have a point there.
    renderer.hitTest.mockReturnValue(wall); await click(); expect(screen.getAllByText(words)).toHaveLength(2); again({ document: { ...document } }); expect(screen.queryByText(words, { selector: '.graph-three-trace' })).toBeNull();
  });

  it('follows the person’s settings: the pad, and the way to change them', async () => {
    const { again, onChangeControls, props } = renderViewport(); await ready(); expect(screen.queryByRole('group', { name: 'Turn and zoom' })).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Change controls' })); expect(onChangeControls).toHaveBeenCalledOnce();
    again({}, withViewFeel(DEFAULT_GRAPH_THREE_CONTROLS, 'pad', true)); expect(screen.getByRole('group', { name: 'Turn and zoom' })).toBeInTheDocument();
    // A button held while the pad goes away stops turning the graph.
    const place = () => host().dataset.cameraPosition; const still = place(); fireEvent.pointerDown(screen.getByRole('button', { name: 'Turn left' }), { button: 0, pointerId: 5 }); await waitFor(() => expect(place()).not.toBe(still));
    again({}); await new Promise((done) => setTimeout(done, 60)); const stopped = place(); await new Promise((done) => setTimeout(done, 80)); expect(place()).toBe(stopped); again({}, withViewFeel(DEFAULT_GRAPH_THREE_CONTROLS, 'pad', true));
    // From the keyboard one press is one step.
    fireEvent.click(screen.getByRole('button', { name: 'Zoom in' }), { detail: 0 }); await waitFor(() => expect(camera(props)).toBeDefined());
  });

  it('looks along an axis from its ball, by mouse and by keyboard', async () => {
    renderViewport(); await ready(); fireEvent.click(screen.getByRole('button', { name: 'Look from the top' })); await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'top'));
    // The nearest ball lies over the others, and the one pressed keeps the focus when it comes to the front.
    const nearest = () => [...screen.getByRole('group', { name: 'Look along an axis' }).children].at(-1); expect(nearest()).toBe(screen.getByRole('button', { name: 'Look from the top' }));
    const right = screen.getByRole('button', { name: 'Look from the right' }); right.focus(); fireEvent.keyDown(right, { key: 'Enter' }); await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'right')); expect(nearest()).toBe(right); expect(right).toHaveFocus();
    fireEvent.click(screen.getByRole('button', { name: 'Back to the first view' })); await waitFor(() => expect(host()).toHaveAttribute('data-camera-orientation', 'isometric'));
  });

  it('reports adapter unavailability without mutating document state', async () => {
    createGraphThreeRenderer.mockRejectedValueOnce(new Error('missing WebGL2')); const { props } = renderViewport();
    await waitFor(() => expect(props.onFallbackChange).toHaveBeenCalledWith('unavailable')); expect(props.onViewChange).not.toHaveBeenCalled();
  });
});
