// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, renderHook } from '@testing-library/react';
import { useState } from 'react';
import { describe, expect, it } from 'vitest';
import type { GraphViewportV1 } from '../../lib/graphing';
import { isSquareGraphViewport } from './graph-equal-axes';
import { useGraphEqualAxes } from './useGraphEqualAxes';

const start: GraphViewportV1 = { coordinateSystem: 'cartesian', xMin: -10, xMax: 10, yMin: -6, yMax: 6 };

function setup() {
  let commits = 0;
  const rendered = renderHook(() => {
    const [viewport, setViewportState] = useState(start);
    const axes = useGraphEqualAxes({ viewport, setViewport: (next) => { commits += 1; setViewportState(next); } });
    return { ...axes, viewport, setView: setViewportState };
  });
  return { rendered, commits: () => commits };
}

describe('useGraphEqualAxes', () => {
  it('leaves the viewport alone until a pane has been measured', () => {
    const { rendered, commits } = setup();
    expect(rendered.result.current.viewport).toEqual(start);
    expect(commits()).toBe(0);
  });

  it('squares once when a pane reports its size, then settles', () => {
    const { rendered, commits } = setup();
    act(() => rendered.result.current.reportSize({ width: 900, height: 500 }));
    expect(isSquareGraphViewport(rendered.result.current.viewport, { width: 900, height: 500 })).toBe(true);
    expect(commits()).toBe(1);
    act(() => rendered.result.current.reportSize({ width: 900, height: 500 }));
    expect(commits()).toBe(1);
  });

  it('is back at the old view when the pane is back at its old size, whatever happened in between', () => {
    const { rendered } = setup(); const now = () => rendered.result.current.viewport; const wide = { width: 900, height: 500 };
    const resize = (width: number, height: number) => act(() => rendered.result.current.reportSize({ width, height }));
    resize(wide.width, wide.height); const first = now();
    for (let turn = 0; turn < 5; turn += 1) { resize(450, 500); expect(now().xMax - now().xMin).toBeGreaterThanOrEqual(start.xMax - start.xMin - 1e-9); resize(300, 700); resize(900, 500); expect(now()).toEqual(first); }
    // A slow drag of the window's edge, there and back.
    for (let width = 900; width >= 400; width -= 7) resize(width, 500);
    for (let width = 400; width <= 900; width += 7) resize(width, 500);
    resize(900, 500); expect(now()).toEqual(first);
    // Moved and zoomed in between: the same scale and place that this leads to at the old size.
    resize(450, 500); const narrow = now(); const scale = (first.xMax - first.xMin) / 900;
    act(() => rendered.result.current.setView({ ...narrow, xMin: 3 + narrow.xMin / 2, xMax: 3 + narrow.xMax / 2, yMin: 1 + narrow.yMin / 2, yMax: 1 + narrow.yMax / 2 }));
    resize(900, 500); expect((now().xMax - now().xMin) / 900).toBeCloseTo(scale / 2, 12); expect((now().xMax + now().xMin) / 2).toBeCloseTo(3, 12); expect((now().yMax + now().yMin) / 2).toBeCloseTo(1, 12);
    // A view of another shape, as from Auto-Fit, is asked for as it is.
    act(() => rendered.result.current.setView({ ...start, xMin: 0, xMax: 100, yMin: 0, yMax: 1 })); const fitted = now(); expect(fitted.xMax - fitted.xMin).toBeCloseTo(100, 9);
    resize(300, 500); resize(900, 500); expect(now()).toEqual(fitted);
  });

  it('re-squares after a resize and stops when Equal axes is switched off', () => {
    const { rendered, commits } = setup();
    act(() => rendered.result.current.reportSize({ width: 900, height: 500 }));
    act(() => rendered.result.current.reportSize({ width: 600, height: 500 }));
    expect(isSquareGraphViewport(rendered.result.current.viewport, { width: 600, height: 500 })).toBe(true);
    expect(commits()).toBe(2);
    act(() => rendered.result.current.setEqualAxes(false));
    act(() => rendered.result.current.reportSize({ width: 1400, height: 500 }));
    expect(commits()).toBe(2);
  });
});
