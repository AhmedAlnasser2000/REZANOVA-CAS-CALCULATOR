// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { solveWithRust as solveEquation } from '../new-equation/engine-node';
import { solveWithRust as solveIntegration } from '../calculus/new-integration/engine-node';
import { EQUATION_CALLABLE } from './equation';
import { INTEGRATION_CALLABLE } from './integration';
import { EQUATION_REHEARSAL, INTEGRATION_REHEARSAL } from './rehearsal';
import type { EngineOutcome } from './host';

// A practice problem the engine refuses would prepare nothing, and nobody would notice (CORE-ALLOC1).
it.each([
  ['Equation', EQUATION_REHEARSAL, EQUATION_CALLABLE, solveEquation],
  ['Integration', INTEGRATION_REHEARSAL, INTEGRATION_CALLABLE, solveIntegration],
] as const)("%s's engine really solves its practice problem", (_, rehearsal, callable, solve) => {
  expect(callable).toContain(rehearsal.name);
  const outcome: EngineOutcome = solve(rehearsal.input);
  if (outcome.kind !== 'answer') throw new Error(JSON.stringify(outcome));
  expect(JSON.parse(outcome.text).document.outcomeKind).toBe('success');
});
