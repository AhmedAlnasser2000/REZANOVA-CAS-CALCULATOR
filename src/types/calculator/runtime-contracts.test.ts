// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type {
  EquationExecutionBudget,
  NumericSolveInterval,
  RuntimeAdvisories,
} from '../calculator';

describe('calculator runtime contract exports', () => {
  it('keeps the narrowed runtime contracts available through the calculator barrel', () => {
    const interval: NumericSolveInterval = {
      start: '0',
      end: '1',
      subdivisions: 8,
    };
    const advisories: RuntimeAdvisories = {
      stopReason: {
        kind: 'planner-hard-stop',
        source: 'planner',
      },
    };
    const equationBudget: EquationExecutionBudget = {
      maxRecursionDepth: 4,
      maxCompositionInversionDepth: 3,
      maxPeriodicReductionDepth: 3,
      maxRadicalTransformSteps: 2,
      maxRepeatedClearingSteps: 1,
    };

    expect(interval.subdivisions).toBe(8);
    expect(advisories.stopReason?.source).toBe('planner');
    expect(equationBudget.maxRecursionDepth).toBe(4);
  });
});
