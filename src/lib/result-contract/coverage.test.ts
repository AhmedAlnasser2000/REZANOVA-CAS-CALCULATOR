// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { CONTRACT_GOLDEN_CASES as goldenCases } from '../__golden__/golden-cases';
import { runGoldenCase, type GoldenExecution } from '../__golden__/golden-execution';
import {
  collectCanonicalRuntimeMathFragments,
  collectTableResponseMathFragments,
  normalizePrintHygieneValue,
} from '../display/print-hygiene';
import { validateCanonicalRuntimeOutcome } from './runtime-outcome';

const REMOVED_RESULT_KEYS = [
  'title',
  'exactLatex',
  'primaryMath',
  'answerRows',
  'branchReadback',
  'systemReadback',
  'periodicFamily',
  'exactSupplementLatex',
  'approxText',
  'detailSections',
  'warnings',
  'answerMode',
  'answerDomain',
  'solutionKind',
  'solveSummaryParts',
] as const;

function stableMathValues(execution: GoldenExecution) {
  return [
    ...collectCanonicalRuntimeMathFragments(execution.outcome),
    ...collectTableResponseMathFragments(execution.tableResponse),
  ]
    .filter((fragment) => fragment.kind !== 'action')
    .map((fragment) => normalizePrintHygieneValue(fragment.value));
}

function assertCanonicalExecution(
  execution: GoldenExecution,
  label: string,
) {
  const validation = validateCanonicalRuntimeOutcome(execution.outcome);
  expect(validation.ok, label).toBe(true);
  if (!validation.ok) throw new Error(`${label}: ${validation.failure.message}`);
  expect(structuredClone(validation.validated.value), `${label} clone parity`)
    .toEqual(validation.validated.value);
  expect(stableMathValues({ ...execution, outcome: validation.validated.value }), `${label} math parity`)
    .toEqual(stableMathValues(execution));

  if (execution.outcome.kind !== 'prompt') {
    const record = execution.outcome as unknown as Record<string, unknown>;
    for (const key of REMOVED_RESULT_KEYS) {
      expect(record, `${label} removed top-level ${key}`).not.toHaveProperty(key);
    }
  }
}

describe('canonical runtime corpus coverage', () => {
  // G1 STRIP1 and OLD-CODE-REMOVAL (2026-12-04) removed the calculator-shell workspaces with their golden cases and
  // History replay fixtures; Graphing's analysis case remains.
  it('carries every contract golden execution without compatibility result fields', async () => {
    expect(goldenCases).toHaveLength(1);
    for (const goldenCase of goldenCases) {
      assertCanonicalExecution(await runGoldenCase(goldenCase), goldenCase.id);
    }
  }, 60_000);
});
