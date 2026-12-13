// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalMathValue } from '../types/calculator/canonical-result-common';
import type { CanonicalResultDraft } from '../types/calculator/canonical-result-current';
import type { CurrentCanonicalRuntimeAction, CurrentCanonicalRuntimeResult } from '../types/calculator/canonical-result-runtime';
import type { RuntimeAdvisories, SerializableMathJson } from '../types/calculator';
import { buildCanonicalResultDocument } from '../lib/result-contract/current';
import { createCanonicalRuntimeResult } from '../lib/result-contract/runtime-outcome';

/**
 * Test fixtures in the current result format (schema 7). The contract checks each math value's shape, not that its
 * MathJSON matches its LaTeX: `fixtureMath` carries a value that is not a plain number as `['Latex', …]`, and
 * `mathValue` takes the MathJSON a test means.
 */
export function fixtureMath(canonicalLatex: string): CanonicalMathValue {
  const number = /^-?\d+(\.\d+)?$/.test(canonicalLatex) ? Number(canonicalLatex) : undefined;
  return { canonicalLatex, mathJson: number !== undefined ? number : ['Latex', canonicalLatex] };
}

export function mathValue(canonicalLatex: string, mathJson: SerializableMathJson): CanonicalMathValue {
  return { canonicalLatex, mathJson };
}

export function canonicalDocumentFixture(draft: CanonicalResultDraft) {
  return buildCanonicalResultDocument(draft);
}

export function canonicalRuntimeResultFixture(
  draft: CanonicalResultDraft,
  options: { actions?: readonly CurrentCanonicalRuntimeAction[]; runtimeAdvisories?: RuntimeAdvisories } = {},
): CurrentCanonicalRuntimeResult {
  return createCanonicalRuntimeResult(buildCanonicalResultDocument(draft), options);
}

/** A send action in the current format. */
export function sendAction(target: 'calculate' | 'equation', math: CanonicalMathValue): CurrentCanonicalRuntimeAction {
  return { version: 7, kind: 'send', target, math };
}
