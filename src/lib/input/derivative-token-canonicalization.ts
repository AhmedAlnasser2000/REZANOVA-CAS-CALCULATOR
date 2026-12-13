// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalizationChange } from '../../types/calculator';

const DERIVATIVE_PATTERN = /(^|[^\\A-Za-z])d\s*\/\s*d([xyz])\b/g;
const DISPLAY_DERIVATIVE_PATTERN = /\\frac\{\\mathrm\{d\}\}\{\\mathrm\{d\}([xyz])\}/g;

export function normalizeDerivativeDisplay(source: string) {
  return source.replace(DISPLAY_DERIVATIVE_PATTERN, (_match, variable: string) => `\\frac{d}{d${variable}}`);
}

export function normalizeDerivativeTokens(source: string, changes: CanonicalizationChange[]) {
  return source.replace(DERIVATIVE_PATTERN, (match, prefix: string, variable: string) => {
    const after = `${prefix}\\frac{d}{d${variable}}`;
    changes.push({
      kind: 'derivative-token',
      before: match,
      after,
    });
    return after;
  });
}

