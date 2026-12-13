// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphAnalysisResultV1 } from '../../lib/graphing';

/**
 * Whether a marker search or an analysis stopped at its time limit before it was done, so that more may
 * exist than it found. The old TypeScript finders end a hard search this way; the page says so on screen
 * instead of showing the result as if it were complete.
 */
export function graphAnalysisStoppedAtItsLimit(result: Pick<GraphAnalysisResultV1, 'stopReasons'>) {
  return result.stopReasons.some((reason) => (
    reason.code === 'analysis-inconclusive' && reason.detailCode === 'time-budget-exceeded'));
}
