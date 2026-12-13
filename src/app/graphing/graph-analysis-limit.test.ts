// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { graphAnalysisStoppedAtItsLimit } from './graph-analysis-limit';

describe('graph analysis limit', () => {
  it('recognises a search that stopped at its time limit, for the whole search or for one item', () => {
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [{ code: 'analysis-inconclusive', detailCode: 'time-budget-exceeded' }] })).toBe(true);
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [
      { code: 'unsupported-operator' }, { code: 'analysis-inconclusive', detailCode: 'time-budget-exceeded', path: 'item.2' },
    ] })).toBe(true);
  });

  it('does not take a finished, a cancelled or an otherwise inconclusive search for one that ran out of time', () => {
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [] })).toBe(false);
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [{ code: 'analysis-inconclusive', detailCode: 'cancelled' }] })).toBe(false);
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [{ code: 'analysis-inconclusive' }] })).toBe(false);
    expect(graphAnalysisStoppedAtItsLimit({ stopReasons: [{ code: 'sampling-budget-exceeded', detailCode: 'time-budget-exceeded' }] })).toBe(false);
  });
});
