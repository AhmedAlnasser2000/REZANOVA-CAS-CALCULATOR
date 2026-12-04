import { describe, expect, it } from 'vitest';
import { matchTrigCall, matchTrigSquare, parseSupportedRatio } from './trig-forms';

describe('trig forms used by the range proofs', () => {
  it('reads exact ratios, plain fractions and signed numbers', () => {
    expect(parseSupportedRatio('\\frac{\\sqrt{3}}{2}')).toBeCloseTo(Math.sqrt(3) / 2, 12);
    expect(parseSupportedRatio('-\\frac{\\sqrt{2}}{2}')).toBeCloseTo(-Math.SQRT1_2, 12);
    expect(parseSupportedRatio('\\left(\\sqrt{3}\\right)')).toBeNull();
    expect(parseSupportedRatio('\\sqrt{3}')).toBeCloseTo(Math.sqrt(3), 12);
    expect(parseSupportedRatio('\\frac{3}{4}')).toBe(0.75);
    expect(parseSupportedRatio('\\frac{1}{0}')).toBeNull();
    expect(parseSupportedRatio('-2.5')).toBe(-2.5);
    expect(parseSupportedRatio('x')).toBeNull();
  });

  it('matches sine, cosine and tangent calls and their squares', () => {
    expect(matchTrigCall(['Sin', 'x'])).toEqual({ kind: 'sin', argument: 'x', argumentLatex: 'x' });
    expect(matchTrigCall(['Tan', ['Multiply', 2, 'x']])?.kind).toBe('tan');
    expect(matchTrigCall(['Sec', 'x'])).toBeNull();
    expect(matchTrigCall(['Sin', 'x', 'y'])).toBeNull();
    expect(matchTrigSquare(['Power', ['Cos', 'x'], 2])).toEqual({ kind: 'cos', argument: 'x', argumentLatex: 'x' });
    expect(matchTrigSquare(['Power', ['Cos', 'x'], 3])).toBeNull();
  });
});
