// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Completion's lookup and the word before the caret (W0A-5 part 5b).
import { describe, expect, it } from 'vitest';
import { complete, wordBeforeCaret, type Completion } from './completion';
import type { FieldGeometry } from './layer';

const entries: Completion[] = [
  { label: 'max', latex: '\\max', source: 'function' },
  { label: 'mass', latex: '\\mathit{mass}', source: 'declared' },
  { label: 'massive', latex: '\\mathit{massive}', source: 'declared' },
  { label: 'h', latex: 'h', source: 'unit' },
];
const geometry = (rows: [number, string][]): FieldGeometry => ({ latex: '', infos: rows.map(([depth, latex]) => ({ depth, latex })), placed: [] });

describe('completion', () => {
  it('offers declared names first, after two letters (one after a number)', () => {
    expect(complete('ma', false, entries).map(e => e.label)).toEqual(['mass', 'massive', 'max']);
    expect(complete('m', false, entries)).toEqual([]);
    expect(complete('m', true, entries).map(e => e.label)).toEqual(['mass', 'massive', 'max']);
    expect(complete('mass', false, entries).map(e => e.label)).toEqual(['massive']);
    expect(complete('zz', false, entries)).toEqual([]);
  });

  it('reads the letters just before the caret at its depth', () => {
    // F = m a, caret after a (offset 4): the word is "ma".
    const g = geometry([[0, ''], [0, 'F'], [0, '='], [0, 'm'], [0, 'a']]);
    expect(wordBeforeCaret(g, 4)).toEqual({ word: 'ma', from: 2, to: 4, afterNumber: false });
    // 2.5h: one letter after a number.
    const h = geometry([[0, ''], [0, '2'], [0, '.'], [0, '5'], [0, 'h']]);
    expect(wordBeforeCaret(h, 4)).toEqual({ word: 'h', from: 3, to: 4, afterNumber: true });
    // A letter in a superscript is not part of the word before it.
    const sup = geometry([[0, ''], [0, 'x'], [1, ''], [1, 'm']]);
    expect(wordBeforeCaret(sup, 3)?.word).toBe('m');
    expect(wordBeforeCaret(geometry([[0, ''], [0, '2']]), 1)).toBeUndefined();
  });
});
