// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphComplexDomainTileRuntimeV1 } from '../../lib/graphing';

/**
 * What the bottom line says about the complex map. `unknown` means the branch geometry of some operation was not worked out, so the
 * cuts listed are only those that were: the line never says there are none when one may be (GUIDE7).
 * `holomorphic` describes the formula's operations, so it names the domain rather than the whole plane.
 */
export function complexMapStatus(tile: Pick<GraphComplexDomainTileRuntimeV1, 'analyticity' | 'branchCuts'>): string {
  const count = tile.branchCuts.length;
  if (tile.analyticity === 'unknown') {
    return count === 0
      ? 'The graph could not determine the branch cuts. A cut may still be present.'
      : `The graph could not determine all the branch cuts; ${count} detected in view. A cut may still be present.`;
  }
  const cuts = `${count === 0 ? 'no' : count} branch cut${count === 1 ? '' : 's'} in view`;
  return `${tile.analyticity === 'holomorphic' ? 'Holomorphic on its domain' : 'Not holomorphic'}; ${cuts}`;
}

/** The whole of it, for the tip: the status, then the phase note when a map is shown, ending in one full stop. */
export function complexStatusLine(status: string, phase?: string): string {
  const ended = status.endsWith('.');
  if (!phase) return ended ? status : `${status}.`;
  return ended ? `${status} ${phase.charAt(0).toUpperCase()}${phase.slice(1)}.` : `${status}; ${phase}.`;
}
