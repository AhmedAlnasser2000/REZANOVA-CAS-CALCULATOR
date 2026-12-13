// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { describe, expect, it } from 'vitest';
import { binderTextProblem, markMath, splitBinderText } from './text';

describe('binder texts (W0B-1 WIRING1 part 1b)', () => {
  it('splits prose and maths at the \\( and \\) tokens', () => {
    expect(splitBinderText('\\(x_n\\) could be a label.')).toEqual([
      { kind: 'math', text: 'x_n' },
      { kind: 'prose', text: ' could be a label.' },
    ]);
    expect(splitBinderText('make \\(e\\) a plain name: the row becomes var \\(e\\)').map(p => p.kind)).toEqual(['prose', 'math', 'prose', 'math']);
    expect(splitBinderText('plain words.')).toEqual([{ kind: 'prose', text: 'plain words.' }]);
  });

  it('reads LaTeX as tokens, so a line break before a bracket is not the end of the maths', () => {
    expect(splitBinderText('\\(a\\\\)\\) b')).toEqual([{ kind: 'math', text: 'a\\\\)' }, { kind: 'prose', text: ' b' }]);
    expect(splitBinderText('\\(\\left(x\\right)\\)')).toEqual([{ kind: 'math', text: '\\left(x\\right)' }]);
  });

  it('keeps a text that leaves its maths open as prose, and drops empty maths', () => {
    expect(splitBinderText('see \\(x')).toEqual([{ kind: 'prose', text: 'see \\(x' }]);
    expect(splitBinderText('a \\( \\) b')).toEqual([{ kind: 'prose', text: 'a ' }, { kind: 'prose', text: ' b' }]);
  });

  it('marks maths as the binder does, neutralising its own delimiters', () => {
    expect(markMath('x_n')).toBe('\\(x_n\\)');
    expect(markMath('a\\(b\\)')).toBe('\\(a(b)\\)');
    expect(markMath('a\\\\)')).toBe('\\(a\\\\)\\)');
    expect(markMath('  ')).toBe('');
    expect(splitBinderText(`${markMath('I_{s}')} cannot be solved for yet.`)[0]).toEqual({ kind: 'math', text: 'I_{s}' });
  });
});

describe('binderTextProblem: the rule every binder text follows (W0B-2 reads stored texts back)', () => {
  it('accepts marked maths and plain prose, and names what is wrong otherwise', () => {
    expect(binderTextProblem('\\(\\log\\) read as \\(\\ln\\)')).toBeUndefined();
    expect(binderTextProblem('plain words only')).toBeUndefined();
    expect(binderTextProblem('x_n in prose')).toBe('has LaTeX in its prose');
    expect(binderTextProblem('\\log in prose')).toBe('has LaTeX in its prose');
    expect(binderTextProblem('\\( \\) empty')).toBe('has empty maths');
    expect(binderTextProblem('\\(a \\(b\\)\\)')).toBe('nests maths');
    expect(binderTextProblem('\\(a')).toBe('leaves maths open');
    expect(binderTextProblem('a\\)')).toBe('closes maths it never opened');
  });
});
