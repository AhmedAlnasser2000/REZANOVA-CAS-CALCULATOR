// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext } from 'react';
import type { GraphSpaceColorsV1, GraphSpaceV1 } from '../../lib/graphing/contracts/types';
import { FIRST_GRAPH_SPACE } from '../../lib/graphing/spaces';

/** The space the person chose last, which a graph first seen in 3D takes; `onChoose` is absent outside the app's own pages. */
export const GraphSpaceContext = createContext<{
  last: GraphSpaceV1; onChoose?: (space: GraphSpaceV1) => void;
  /** Whether every 3D graph shows a light line at its horizon. */
  horizonLine: boolean; onHorizonLine?: (shown: boolean) => void;
}>({ last: FIRST_GRAPH_SPACE, horizonLine: false });

/** The colours of a space, read from the app's theme. */
export function graphSpaceColors(space: GraphSpaceV1, horizonLine = false): GraphSpaceColorsV1 {
  const theme = getComputedStyle(document.documentElement); const read = (part: string) => theme.getPropertyValue(`--paint-graph-space-${space}-${part}`).trim();
  return { zenith: read('zenith'), high: read('high'), horizon: read(horizonLine ? 'horizon-line' : 'horizon'), horizonLine, ground: read('ground'), line: read('line'), axes: [read('axis-x'), read('axis-y'), read('axis-z')],
    skyLight: read('sky-light'), groundLight: read('ground-light'), sun: read('sun'), edge: read('edge') || null };
}
/** What a curve is told apart from: its own dark edge, or the ground where it has none. */
export const graphSpaceBackdrop = (space: GraphSpaceV1) => { const { edge, ground } = graphSpaceColors(space); return edge ?? ground; };
