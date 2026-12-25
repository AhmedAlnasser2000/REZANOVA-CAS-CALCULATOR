// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState } from 'react';
import type { GraphViewportV1 } from '../../lib/graphing';
import { carriedGraphViewport, isMeasurableGraphPane, isSquareGraphViewport, squareGraphViewport, type GraphPaneSize } from './graph-equal-axes';

/**
 * Keeps the shared viewport square while "Equal axes" is on (the default). The
 * choice is session-local UI state, not saved with the graph. `reportSize`
 * takes the size of whichever pane is showing; the viewport is left alone until
 * a pane has been measured.
 *
 * A pane of another shape needs a wider view to stay square. So the view that
 * was asked for is kept beside the one that is shown, and every size starts
 * from it: back at the old size, the old view is back.
 */
export function useGraphEqualAxes({ setViewport, viewport }: {
  setViewport: (viewport: GraphViewportV1) => void;
  viewport: GraphViewportV1;
}) {
  const [equalAxes, setEqualAxes] = useState(true);
  const [size, setSize] = useState<GraphPaneSize | null>(null);
  const last = useRef<{ asked: GraphViewportV1; shown: GraphViewportV1; size: GraphPaneSize } | null>(null);
  const reportSize = useCallback((next: GraphPaneSize) => {
    setSize((current) => (current && current.width === next.width && current.height === next.height ? current : next));
  }, []);
  useEffect(() => {
    if (!equalAxes) { last.current = null; return; }
    if (!isMeasurableGraphPane(size)) return;
    const before = last.current; let asked = before?.asked ?? viewport;
    // A square view that is not the one set here comes from moving or zooming; any other one is asked for as it is.
    if (before && viewport !== before.shown) asked = isSquareGraphViewport(viewport, before.size) ? carriedGraphViewport(before.asked, before.shown, viewport) : viewport;
    const resized = before !== null && (before.size.width !== size.width || before.size.height !== size.height);
    const settled = !resized && isSquareGraphViewport(viewport, size);
    const shown = settled || isSquareGraphViewport(asked, size) ? (settled ? viewport : asked) : squareGraphViewport(asked, size);
    last.current = { asked, shown, size };
    if (shown !== viewport) setViewport(shown);
  }, [equalAxes, setViewport, size, viewport]);
  return { equalAxes, reportSize, setEqualAxes };
}
