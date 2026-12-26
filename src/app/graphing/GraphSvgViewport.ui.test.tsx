// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { StrictMode } from 'react';
import { describe, expect, it, vi } from 'vitest';
import type { GraphViewportV1, SampledSceneRuntimeV2 } from '../../lib/graphing';
import { GraphSvgViewport } from './GraphSvgViewport';
import { createGraphWorkspaceSessionState } from './graph-workspace-session';
import { createGraphMotion, GraphMotionContext } from './motion/useGraphLiveLane';

const viewport: GraphViewportV1 = {
  coordinateSystem: 'cartesian',
  xMin: -10,
  xMax: 10,
  yMin: -6,
  yMax: 6,
};

const scene: SampledSceneRuntimeV2 = {
  sceneRevision: 4,
  mathematicsRevision: 2,
  viewportRevision: 1,
  parameterRevision: 0,
  paths: [{
    pathId: 'explicit-x.path',
    itemId: 'explicit-x',
    coordinates: new Float64Array([0, 0, 1, 1, 4, 2]),
    segmentOffsets: new Uint32Array([0]),
    parameterValues: new Float64Array([0, 1, 2]),
    closed: false,
  }],
  regions: [],
  pointBatches: [{
    pointBatchId: 'points.batch',
    itemId: 'points',
    coordinates: new Float64Array([1, 2, 3, 4]),
  }],
  labels: [],
};

describe('GraphSvgViewport', () => {
  it('sets apart the digits a long number shares with the one before, and the digits of a power', () => {
    const show = (near: GraphViewportV1) => <GraphSvgViewport itemRoutes={{}} onSizeChange={vi.fn()} onViewportChange={vi.fn()} pending={false}
      presentation={{ version: 1, contentRevision: 1, items: [] }} scene={scene} viewport={near} />;
    const { rerender } = render(show({ ...viewport, xMin: 52460.4121, xMax: 52460.4139 })); const numbers = screen.getByTestId('graph-scene-grid-labels');
    const long = [...numbers.children].find((node) => (node as SVGElement).dataset.written?.startsWith('52\u202f460.4132'))!;
    expect([...long.children].map((part) => [part.textContent, part.classList.contains('graph-axis-number-faint'), part.getAttribute('dx')])).toEqual([
      ['52', true, null], ['460.413', true, '3.6'], ['2', false, null]]);
    rerender(show({ ...viewport, xMin: -8e6, xMax: 8e6 }));
    const power = [...numbers.children].find((node) => (node as SVGElement).dataset.written?.startsWith('4×10⁶'))!;
    expect([...power.children].map((part) => [part.textContent, part.classList.contains('graph-axis-number-raised')])).toEqual([['4×10', false], ['6', true]]);
  });

  it('renders region triangles beneath relation-correct boundary styling', () => {
    const implicitScene: SampledSceneRuntimeV2 = {
      ...scene,
      paths: [{
        ...scene.paths[0]!,
        pathId: 'disk.boundary',
        itemId: 'disk',
        strokeRole: 'strict-boundary',
      }],
      regions: [{
        regionId: 'disk.region',
        itemId: 'disk',
        vertices: new Float64Array([-1, -1, 1, -1, 0, 1]),
        triangleIndices: new Uint32Array([0, 1, 2]),
        boundaryPathIds: ['disk.boundary'],
      }],
      pointBatches: [],
    };
    render(
      <GraphSvgViewport
        itemRoutes={{}}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        presentation={{ version: 1, contentRevision: 1, items: [{
          itemId: 'disk', presentation: { version: 1, colorToken: 'graph-green', stroke: 'solid',
            strokeWidth: 'normal', fillOpacity: 0.22, label: 'auto' },
        }] }}
        scene={implicitScene}
        viewport={viewport}
      />,
    );

    const region = document.querySelector<SVGPathElement>('[data-region-id="disk.region"]');
    const boundary = document.querySelector<SVGPathElement>('[data-path-id="disk.boundary"]');
    expect(region).toHaveAttribute('fill', '#59dd88');
    expect(region).toHaveAttribute('fill-opacity', '0.22');
    expect(boundary).toHaveAttribute('stroke-dasharray', '8 6');
    expect(region?.closest('g')?.nextElementSibling).toHaveClass('graph-svg-paths');
  });

  it('applies V2 presentation without changing sampled scene geometry', () => {
    render(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        presentation={{ version: 2, contentRevision: 4, theme: 'luminous', colorVisionMode: 'standard', items: [{
          itemId: 'explicit-x', presentation: {
            version: 2, color: { kind: 'custom', value: '#ff8a65' }, stroke: 'dotted', strokeWidth: 'strong',
            strokeOpacity: 0.65, regionOpacity: 0.2, halo: 'soft', label: 'always', markers: 'semantic',
          },
        }, {
          itemId: 'points', presentation: {
            version: 2, color: { kind: 'token', token: 'graph-green' }, stroke: 'solid', strokeWidth: 'normal',
            strokeOpacity: 1, regionOpacity: 0.22, halo: 'none', label: 'auto', markers: 'none',
          },
        }] }}
        scene={scene}
        viewport={viewport}
      />,
    );

    const path = document.querySelector<SVGPathElement>('[data-path-id="explicit-x.path"]');
    const point = document.querySelector<SVGCircleElement>('[data-point-batch-id="points.batch"]');
    expect(path).toHaveAttribute('stroke', '#ff8a65');
    expect(path).toHaveAttribute('stroke-width', '3');
    expect(path).toHaveAttribute('stroke-opacity', '0.65');
    expect(path).toHaveAttribute('stroke-dasharray', '2 5');
    expect(path).toHaveAttribute('data-halo', 'soft');
    expect(point).toHaveStyle({ display: 'none' });
  });

  it('keeps pointer movement imperative and commits the viewport only on release', () => {
    const onViewportChange = vi.fn();
    render(
      <GraphSvgViewport
        itemRoutes={{}}
        onSizeChange={vi.fn()}
        onViewportChange={onViewportChange}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );

    const host = screen.getByTestId('graph-viewport');
    const path = document.querySelector('[data-path-id="explicit-x.path"]');
    Object.defineProperty(host, 'setPointerCapture', {
      configurable: true,
      value: vi.fn(),
    });

    fireEvent.pointerDown(host, { button: 0, clientX: 100, clientY: 100, pointerId: 7 });
    for (let index = 1; index <= 20; index += 1) {
      fireEvent.pointerMove(host, {
        clientX: 100 + index * 2,
        clientY: 100 + index,
        pointerId: 7,
      });
    }

    expect(onViewportChange).not.toHaveBeenCalled();
    expect(document.querySelector('[data-path-id="explicit-x.path"]')).toBe(path);

    fireEvent.pointerUp(host, { clientX: 140, clientY: 120, pointerId: 7 });
    expect(onViewportChange).toHaveBeenCalledTimes(1);
    expect(onViewportChange).toHaveBeenCalledWith({
      coordinateSystem: 'cartesian',
      xMin: expect.any(Number),
      xMax: expect.any(Number),
      yMin: expect.any(Number),
      yMax: expect.any(Number),
    });
  });

  it('keeps redrawing the live view during a drag under StrictMode remounts', async () => {
    render(
      <StrictMode>
        <GraphSvgViewport itemRoutes={{}} onSizeChange={vi.fn()} onViewportChange={vi.fn()}
          pending={false} scene={scene} viewport={viewport} />
      </StrictMode>,
    );
    const host = screen.getByTestId('graph-viewport');
    Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
    const geometry = () => document.querySelector('.graph-svg-sampled-geometry')?.getAttribute('transform');
    await act(async () => { await new Promise((resolve) => requestAnimationFrame(resolve)); });
    const before = geometry();
    fireEvent.pointerDown(host, { button: 0, clientX: 100, clientY: 100, pointerId: 3 });
    fireEvent.pointerMove(host, { clientX: 160, clientY: 130, pointerId: 3 });
    // A frame id left set by the StrictMode cleanup used to swallow every live redraw.
    await waitFor(() => expect(geometry()).not.toBe(before));
    fireEvent.pointerUp(host, { clientX: 160, clientY: 130, pointerId: 3 });
  });

  it('ends a wheel zoom after a display frame with no newer step, with no timer (GRAPH-MOTION1)', () => {
    vi.useFakeTimers();
    try {
      const onViewportChange = vi.fn();
      render(
        <GraphSvgViewport
          itemRoutes={{}}
          onSizeChange={vi.fn()}
          onViewportChange={onViewportChange}
          pending={false}
          scene={null}
          viewport={viewport}
        />,
      );
      const host = screen.getByTestId('graph-viewport');
      // Steps that follow each other within a frame are one zoom.
      act(() => {
        for (let index = 0; index < 12; index += 1) {
          fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 });
          vi.advanceTimersByTime(8);
        }
      });
      expect(onViewportChange).not.toHaveBeenCalled();
      expect(host).toHaveAttribute('data-interacting', 'true');
      // Two display frames later, with no newer step, it has ended: the 180 ms pause is gone.
      act(() => vi.advanceTimersByTime(40));
      expect(onViewportChange).toHaveBeenCalledTimes(1);
      expect(host).not.toHaveAttribute('data-interacting');
      // One gesture is no longer held to four times: twelve steps of -24 zoom in by e^(12 * 24 * 0.0015).
      const zoomed = onViewportChange.mock.calls[0]![0] as typeof viewport;
      expect((viewport.xMax - viewport.xMin) / (zoomed.xMax - zoomed.xMin)).toBeCloseTo(Math.exp(12 * 24 * 0.0015), 6);
      // A long turn of the wheel goes as far as it is turned.
      act(() => {
        for (let index = 0; index < 60; index += 1) {
          fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -40 });
          vi.advanceTimersByTime(8);
        }
        vi.advanceTimersByTime(40);
      });
      expect(onViewportChange).toHaveBeenCalledTimes(2);
      const far = onViewportChange.mock.calls[1]![0] as typeof viewport;
      expect((zoomed.xMax - zoomed.xMin) / (far.xMax - far.xMin)).toBeGreaterThan(30);
    } finally {
      vi.useRealTimers();
    }
  });

  it('ends a wheel zoom on a page when its newest view has had its turn in the live lane (GRAPH-MOTION1)', async () => {
    const onViewportChange = vi.fn();
    const motion = createGraphMotion({ now: () => performance.now(), requestFrame: (callback) => { requestAnimationFrame(callback); } });
    const session = createGraphWorkspaceSessionState('graphing.9', 'Wheel');
    motion.setPage({ commit: vi.fn(), document: session.document, size: { width: 400, height: 320 }, viewport,
      workspace: { workspaceInstanceId: 'graphing.9', workspaceInstanceLabel: 'Wheel' } });
    render(
      <GraphMotionContext.Provider value={motion}>
        <GraphSvgViewport
          itemRoutes={{}}
          onSizeChange={vi.fn()}
          onViewportChange={onViewportChange}
          pending={false}
          scene={null}
          viewport={viewport}
        />
      </GraphMotionContext.Provider>,
    );
    const host = screen.getByTestId('graph-viewport');
    fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 });
    fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 });
    // The view is moving in the lane; nothing is saved at the step itself.
    expect(motion.isLive()).toBe(true);
    expect(motion.isSymbolLive()).toBe(false);
    expect(onViewportChange).not.toHaveBeenCalled();
    await waitFor(() => expect(onViewportChange).toHaveBeenCalledTimes(1));
    expect(motion.isLive()).toBe(false);
    expect(host).not.toHaveAttribute('data-interacting');
    // Nothing of the view is held for the sliders afterwards.
    expect(motion.values()).toBeNull();
  });

  it('requires click acquisition and hides tracing while geometry is stale', async () => {
    const { rerender } = render(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );
    const host = screen.getByTestId('graph-viewport');
    Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
    fireEvent.pointerMove(host, { clientX: 528, clientY: 200, pointerId: 4 });
    expect(document.querySelector('.graph-trace-callout')).not.toBeVisible();
    fireEvent.pointerDown(host, { button: 0, clientX: 548, clientY: 200, pointerId: 4 });
    fireEvent.pointerUp(host, { clientX: 548, clientY: 200, pointerId: 4 });
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('(≈ 1, ≈ 2)'));
    expect(screen.getByRole('status')).toHaveAttribute('aria-label', 'Trace point (≈ 1, ≈ 2)');
    rerender(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending
        scene={scene}
        viewport={viewport}
      />,
    );
    expect(document.querySelector('.graph-trace-callout')).not.toBeVisible();
    rerender(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );
    expect(document.querySelector('.graph-trace-callout')).not.toBeVisible();
  });

  it('normalizes scaled client coordinates and acquires the closest point on the visible curve', async () => {
    render(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );
    const host = screen.getByTestId('graph-viewport');
    const canvas = document.querySelector<SVGSVGElement>('.graph-svg-canvas');
    if (!canvas) throw new Error('Expected the SVG reference canvas.');
    Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
    Object.defineProperty(canvas, 'getBoundingClientRect', {
      configurable: true,
      value: () => ({
        bottom: 830, height: 780, left: 100, right: 1_348,
        top: 50, width: 1_248, x: 100, y: 50, toJSON: () => ({}),
      }),
    });

    const closestScreen = { x: 504, y: 275 };
    const segmentLength = Math.hypot(48, -50);
    const normal = { x: 50 / segmentLength, y: 48 / segmentLength };
    const offsetScreen = {
      x: closestScreen.x + normal.x * 12,
      y: closestScreen.y + normal.y * 12,
    };
    const client = {
      x: 100 + offsetScreen.x * 1.3,
      y: 50 + offsetScreen.y * 1.3,
    };
    fireEvent.pointerDown(host, { button: 0, clientX: client.x, clientY: client.y, pointerId: 14 });
    fireEvent.pointerUp(host, { clientX: client.x, clientY: client.y, pointerId: 14 });

    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('(≈ 0.5, ≈ 0.5)'));
    const marker = document.querySelector<HTMLElement>('.graph-trace-marker');
    expect(marker).toHaveAttribute('data-trace-item-id', 'explicit-x');
    expect(marker?.style.transform).toBe('translate3d(498px,269px,0)');
  });

  it('hit-tests points and preserves keyboard stepping across a scene refresh', async () => {
    const onViewportChange = vi.fn();
    const { rerender } = render(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={onViewportChange}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );

    const host = screen.getByTestId('graph-viewport');
    Object.defineProperty(host, 'setPointerCapture', {
      configurable: true,
      value: vi.fn(),
    });
    fireEvent.pointerDown(host, { button: 0, clientX: 528, clientY: 200, pointerId: 9 });
    fireEvent.pointerUp(host, { clientX: 528, clientY: 200, pointerId: 9 });
    expect(screen.getByRole('status')).toHaveTextContent('(≈ 1, ≈ 2)');
    expect(screen.getByRole('status')).toHaveAttribute('aria-label', 'Trace point (≈ 1, ≈ 2)');
    expect(onViewportChange).not.toHaveBeenCalled();

    fireEvent.keyDown(host, { key: 'ArrowRight' });
    expect(screen.getByRole('status')).toHaveTextContent('(≈ 3, ≈ 4)');
    rerender(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={onViewportChange}
        pending={false}
        scene={{ ...scene }}
        viewport={viewport}
      />,
    );
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('(≈ 3, ≈ 4)'));
    fireEvent.keyDown(host, { key: 'Escape' });
    expect(document.querySelector('.graph-trace-callout')).not.toBeVisible();
    fireEvent.keyDown(host, { key: 'Enter' });
    expect(screen.getByRole('status')).toHaveTextContent('(≈ 1, ≈ 2)');
  });

  it('holds the view fixed: a drag and a wheel leave the viewport unchanged, and a tap still traces (GUIDE8)', async () => {
    const onViewportChange = vi.fn();
    render(
      <GraphSvgViewport
        fixedView
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={onViewportChange}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );
    const host = screen.getByTestId('graph-viewport');
    expect(host).toHaveClass('is-fixed-view');
    Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
    const geometry = () => document.querySelector('.graph-svg-sampled-geometry')?.getAttribute('transform');
    await act(async () => { await new Promise((resolve) => requestAnimationFrame(resolve)); });
    const before = geometry();
    // A drag away from every curve pans nothing.
    fireEvent.pointerDown(host, { button: 0, clientX: 100, clientY: 100, pointerId: 21 });
    for (let index = 1; index <= 10; index += 1) {
      fireEvent.pointerMove(host, { clientX: 100 + index * 6, clientY: 100 + index * 3, pointerId: 21 });
    }
    await act(async () => { await new Promise((resolve) => requestAnimationFrame(resolve)); });
    expect(geometry()).toBe(before);
    fireEvent.pointerUp(host, { clientX: 160, clientY: 130, pointerId: 21 });
    // The wheel is left to the page, so the article scrolls over the graph.
    expect(fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 })).toBe(true);
    await act(async () => {
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    });
    expect(onViewportChange).not.toHaveBeenCalled();
    expect(host).not.toHaveAttribute('data-interacting');
    // A tap on a point still traces it.
    fireEvent.pointerDown(host, { button: 0, clientX: 528, clientY: 200, pointerId: 22 });
    fireEvent.pointerUp(host, { clientX: 528, clientY: 200, pointerId: 22 });
    expect(screen.getByRole('status')).toHaveTextContent('(≈ 1, ≈ 2)');
    expect(onViewportChange).not.toHaveBeenCalled();
  });

  it('uses the wider touch target to lock a nearby point without changing drag behavior', () => {
    render(
      <GraphSvgViewport
        itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }}
        onSizeChange={vi.fn()}
        onViewportChange={vi.fn()}
        pending={false}
        scene={scene}
        viewport={viewport}
      />,
    );
    const host = screen.getByTestId('graph-viewport');
    Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
    const touchEvent = (name: 'pointerdown' | 'pointerup') => {
      const event = new MouseEvent(name, { bubbles: true, button: 0, clientX: 553, clientY: 200 });
      Object.defineProperties(event, {
        pointerId: { value: 12 },
        pointerType: { value: 'touch' },
      });
      fireEvent(host, event);
    };
    touchEvent('pointerdown');
    touchEvent('pointerup');
    expect(screen.getByRole('status')).toHaveTextContent('(≈ 1, ≈ 2)');
  });

  describe('clicking a named point (GRAPH-TRUTH1)', () => {
    // The scene's curve starts at (0, 0), where the named point sits.
    const origin = { key: 'root-0', plane: 'real' as const, feature: 'root' as const, itemIds: ['explicit-x'], x: 0, y: 0, level: 'interval-proved' as const, errorBound: 1e-15,
      shown: { x: { value: 0.3472963553338607, status: 'proved' as const, errorBound: 1e-15 }, y: { value: 0, status: 'exact' as const } } };
    const setup = (props: Partial<Parameters<typeof GraphSvgViewport>[0]> = {}) => {
      const onTraceItemChange = vi.fn();
      const element = (more: typeof props = {}) => <GraphSvgViewport itemRoutes={{ 'explicit-x': 'explicit-x', points: 'point-set' }} onSizeChange={vi.fn()}
        onTraceItemChange={onTraceItemChange} onViewportChange={vi.fn()} pending={false} scene={scene} selectedItemId="explicit-x" viewport={viewport} {...props} {...more} />;
      const { rerender } = render(element());
      const host = screen.getByTestId('graph-viewport');
      Object.defineProperty(host, 'setPointerCapture', { configurable: true, value: vi.fn() });
      const press = (x: number, y: number) => fireEvent.pointerDown(host, { button: 0, clientX: x, clientY: y, pointerId: 31 });
      const lift = (x: number, y: number) => fireEvent.pointerUp(host, { clientX: x, clientY: y, pointerId: 31 });
      return { host, label: document.querySelector<HTMLElement>('.graph-trace-callout')!, lift, onTraceItemChange, press, update: (more: typeof props) => rerender(element(more)) };
    };
    const size = { width: 960, height: 600 };
    const at = (x: number, y: number) => ({ x: (x - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width, y: (viewport.yMax - y) / (viewport.yMax - viewport.yMin) * size.height });
    const frames = () => act(async () => { await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))); });

    it('keeps the curve selected while the pointer is pressed, and takes the point with its name', async () => {
      const { host, label, lift, onTraceItemChange, press } = setup({ ptxDots: [origin] });
      const place = at(0, 0);
      press(place.x + 9, place.y);
      expect(onTraceItemChange).not.toHaveBeenCalled();
      lift(place.x + 9, place.y);
      expect(label).toHaveTextContent('Root x = 0.347296…');
      expect(onTraceItemChange).not.toHaveBeenCalledWith(null);
      // The label stays on the point: moving on does not sweep it away.
      fireEvent.pointerMove(host, { clientX: place.x + 90, clientY: place.y - 90, pointerId: 31 });
      await frames();
      expect(label).toBeVisible();
      expect(label).toHaveTextContent('Root x = 0.347296…');
    });

    it('opens on a click of the label or Enter to more digits and one sentence, and closes again', () => {
      const { host, label, lift, press } = setup({ ptxDots: [origin] });
      const place = at(0, 0); press(place.x, place.y); lift(place.x, place.y);
      expect(label).toHaveClass('is-held');
      fireEvent.pointerDown(label, { button: 0, pointerId: 32 }); fireEvent.pointerUp(label, { pointerId: 32 }); fireEvent.click(label);
      expect(label).toHaveTextContent(/^Root x = 0\.3472963553338\d*…Proved: a root is here, and every digit shown is right\.$/u);
      fireEvent.keyDown(host, { key: 'Enter' });
      expect(label.textContent).toBe('Root x = 0.347296…');
      fireEvent.keyDown(host, { key: 'Escape' });
      expect(label).not.toBeVisible();
    });

    it('lets the curve go only on a tap on empty space, not on a drag', () => {
      const { host, lift, onTraceItemChange, press } = setup({ ptxDots: [origin] });
      press(40, 560); fireEvent.pointerMove(host, { clientX: 90, clientY: 520, pointerId: 31 }); lift(90, 520);
      expect(onTraceItemChange).not.toHaveBeenCalled();
      press(40, 560); lift(40, 560);
      expect(onTraceItemChange).toHaveBeenCalledWith(null);
    });

    it('takes the point once it is found, when the first click selected the curve', async () => {
      const { label, lift, press, update } = setup({ selectedItemId: null });
      const place = at(0, 0); press(place.x + 3, place.y); lift(place.x + 3, place.y);
      expect(label).toBeVisible();
      expect(label).not.toHaveTextContent('Root');
      update({ ptxDots: [origin], selectedItemId: 'explicit-x' });
      expect(label).toHaveTextContent('Root x = 0.347296…');
      expect(label).toHaveClass('is-held');
    });

    it('waits for the clicked curve’s own points while the last curve’s are still there', () => {
      // One of the last curve's points lies within reach of the click too.
      const last = { ...origin, key: 'last', itemIds: ['points'], x: 13 / size.width * (viewport.xMax - viewport.xMin), y: 0 };
      const { label, lift, press, update } = setup({ ptxDots: [last], selectedItemId: 'points' });
      const place = at(0, 0); press(place.x + 3, place.y); lift(place.x + 3, place.y);
      update({ ptxDots: [last], selectedItemId: 'explicit-x' });
      expect(label).not.toHaveTextContent('Root');
      expect(label).not.toHaveClass('is-held');
      update({ ptxDots: [origin], selectedItemId: 'explicit-x' });
      expect(label).toHaveTextContent('Root x = 0.347296…');
    });

    it('keeps a click on another curve when the last pointer step still belonged to the first', async () => {
      const { host, label, lift, press } = setup();
      const place = at(0, 0); press(place.x, place.y); lift(place.x, place.y);
      expect(label).toHaveAttribute('data-trace-item-id', 'explicit-x');
      fireEvent.pointerMove(host, { clientX: 528, clientY: 200, pointerId: 31 });
      press(528, 200); lift(528, 200);
      await frames();
      expect(label).toHaveAttribute('data-trace-item-id', 'points');
      expect(label).toHaveTextContent('(≈ 1, ≈ 2)');
    });

    it('leaves the label alone when the points arrive after the pointer has moved on', async () => {
      const { host, label, lift, press, update } = setup({ selectedItemId: null });
      const place = at(0, 0); press(place.x + 3, place.y); lift(place.x + 3, place.y);
      fireEvent.pointerMove(host, { clientX: place.x + 60, clientY: place.y - 60, pointerId: 31 });
      await frames();
      update({ ptxDots: [origin], selectedItemId: 'explicit-x' });
      expect(label).not.toHaveTextContent('Root');
    });
  });
});
