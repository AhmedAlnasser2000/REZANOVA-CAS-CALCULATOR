// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { latexToPlainText } from '../../lib/display/math-notation';
import { splitBinderText } from '../../lib/input-language/text';

/** A binder text as plain words, for titles and screen readers: its maths read out as plain text (W0B-1 1b). */
export function plainBinderText(text: string): string {
  return splitBinderText(text).map(p => (p.kind === 'math' ? latexToPlainText(p.text) : p.text)).join('');
}
