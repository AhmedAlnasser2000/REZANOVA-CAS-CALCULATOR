// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import {
  formatMathTextForDisplay,
  getDisplayLatex,
  latexToPlainText,
  latexToVisibleText,
} from '../math-notation';

describe('math notation formatting', () => {
  it('formats common latex commands into readable unicode plain text', () => {
    expect(latexToPlainText('\\tan\\left(\\ln\\left(x+1\\right)\\right)=2\\pi k')).toBe(
      'tan(ln(x+1)) = 2π k',
    );
  });

  it('converts summary-style text without leaking raw latex commands', () => {
    expect(
      formatMathTextForDisplay('\\tan(\\ln(x+1)) ~= -6.283185 and k \\in \\mathbb{Z}', 'rendered'),
    ).toBe('tan(ln(x+1)) ≈ -6.283185 and k ∈ ℤ');
  });

  it('keeps ASCII inequality operators joined in prose readback', () => {
    expect(formatMathTextForDisplay('x <= 2 Trust: proved.', 'rendered')).toBe('x <= 2 Trust: proved.');
    expect(formatMathTextForDisplay('x >= -1 and x != 0', 'rendered')).toBe('x >= -1 and x != 0');
  });

  it('keeps canonical latex when latex mode is selected', () => {
    expect(latexToVisibleText('x^{\\frac{1}{6}}', 'latex')).toBe('x^{\\frac{1}{6}}');
  });

  it('uses the visible display normalization for plain-text copy surfaces', () => {
    expect(
      latexToVisibleText('x^{\\frac{1}{6}}', 'plainText', {
        symbolicDisplayMode: 'roots',
        flattenNestedRootsWhenSafe: true,
      }),
    ).toBe('root(6, x)');
  });

  it('renders canonical absolute-value functions as bars without changing solver input', () => {
    expect(getDisplayLatex('\\operatorname{abs}(x+5)=0'))
      .toBe('\\left|x+5\\right|=0');
    expect(getDisplayLatex('\\operatorname{abs}(x+\\operatorname{abs}(y))'))
      .toBe('\\left|x+\\left|y\\right|\\right|');
  });
});
