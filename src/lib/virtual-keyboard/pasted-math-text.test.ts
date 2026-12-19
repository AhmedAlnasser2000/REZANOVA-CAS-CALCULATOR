// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { withoutMathDelimiters } from './pasted-math-text';

describe('plain clipboard text as maths', () => {
  it('takes off the marks MathLive and other tools put around a formula', () => {
    expect(withoutMathDelimiters('$$ x^2+3x+5= $$')).toBe('x^2+3x+5=');
    expect(withoutMathDelimiters('$x+1$')).toBe('x+1');
    expect(withoutMathDelimiters('\\(x+1\\)')).toBe('x+1');
    expect(withoutMathDelimiters('\\[\\frac{1}{2}\\]')).toBe('\\frac{1}{2}');
    expect(withoutMathDelimiters('  x+1 \n')).toBe('x+1');
  });

  it('leaves text without a matching pair of marks alone', () => {
    expect(withoutMathDelimiters('x+1')).toBe('x+1');
    expect(withoutMathDelimiters('$5 and more')).toBe('$5 and more');
    expect(withoutMathDelimiters('$')).toBe('$');
    expect(withoutMathDelimiters('')).toBe('');
  });

  it('reads marks with nothing between them as nothing to paste', () => {
    expect(withoutMathDelimiters('$$')).toBe('');
    expect(withoutMathDelimiters('$$ $$')).toBe('');
  });
});
