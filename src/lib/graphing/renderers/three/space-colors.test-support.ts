// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import type { GraphSpaceColorsV1, GraphSpaceV1 } from '../../contracts';

/** The colours of a space, as the app's theme says them. */
const theme = readFileSync('src/styles/themes/instrument.css', 'utf8');
export const spaceColors = (space: GraphSpaceV1, horizonLine = false): GraphSpaceColorsV1 => {
  const read = (part: string) => new RegExp(`--paint-graph-space-${space}-${part}: (#[0-9a-f]{6});`, 'u').exec(theme)?.[1] ?? '';
  return { zenith: read('zenith'), high: read('high'), horizon: read(horizonLine ? 'horizon-line' : 'horizon'), horizonLine, ground: read('ground'), line: read('line'), axes: [read('axis-x'), read('axis-y'), read('axis-z')],
    skyLight: read('sky-light'), groundLight: read('ground-light'), sun: read('sun'), edge: read('edge') || null };
};
