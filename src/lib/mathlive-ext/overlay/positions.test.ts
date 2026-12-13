// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The binder-range to MathLive-atom map (W0A-5 part 5b), on element info recorded from MathLive 0.111.4.
import { describe, expect, it } from 'vitest';
import { boxesOfRange, placeAtoms, symbolTokens, tokenize, union, type AtomInfo } from './positions';

/** Element info as recorded from a real field: [depth, latex] per caret offset, offset 0 first. */
const infos = (rows: [number, string][]): AtomInfo[] => rows.map(([depth, latex], k) => ({ depth, latex, bounds: { left: k * 10, top: 0, right: k * 10 + 8, bottom: 20 } }));
const text = (latex: string, a: { start: number; end: number }) => latex.slice(a.start, a.end);

describe('the row LaTeX tokens', () => {
  it('splits commands and characters, and keeps UTF-16 ranges', () => {
    expect(tokenize(String.raw`\frac{a}{😀}`).map(t => [t.text, t.start, t.end])).toEqual([
      ['\\frac', 0, 5], ['{', 5, 6], ['a', 6, 7], ['}', 7, 8], ['{', 8, 9], ['😀', 9, 11], ['}', 11, 12],
    ]);
  });

  it('keeps only symbols, never the attributes of \\htmlData', () => {
    const latex = String.raw`F=k\htmlData{sym=elementary-charge}{e}^{2}+\left(x\right)`;
    expect(symbolTokens(tokenize(latex)).map(t => t.text)).toEqual(['F', '=', 'k', 'e', '2', '+', 'x']);
  });
});

describe('placing atoms', () => {
  it('places leaves and structures as MathLive reports them', () => {
    const latex = String.raw`x^2+\frac{a+b}{c}=\sin\left(x\right)`;
    const info = infos([[0, ''], [0, 'x'], [1, ''], [1, '2'], [0, '^2'], [0, '+'], [1, ''], [1, 'a'], [1, '+'], [1, 'b'], [1, ''], [1, 'c'],
      [0, '\\frac{a+b}{c}'], [0, '='], [0, '\\sin'], [1, ''], [1, 'x'], [0, '\\left(x\\right)']]);
    const placed = placeAtoms(latex, info)!;
    const leaves = placed.filter(p => p.leaf).map(p => text(latex, p));
    expect(leaves).toEqual(['x', '2', '+', 'a', '+', 'b', 'c', '=', '\\sin', 'x']);
    const frac = placed.find(p => p.offset === 12)!;
    expect(text(latex, frac)).toBe('a+b}{c');
    // A range over the fraction's numerator gets a, + and b only.
    const s = latex.indexOf('a+b'), boxes = boxesOfRange(placed, info, s, s + 3);
    expect(boxes.map(b => b.left)).toEqual([70, 80, 90]);
    expect(union(boxes)).toEqual({ left: 70, top: 0, right: 98, bottom: 20 });
  });

  it('places styled letters, meaning tokens and operator names', () => {
    const mass = String.raw`\mathit{mass}\cdot a=F`;
    const p1 = placeAtoms(mass, infos([[0, ''], [0, '\\mathit{m}'], [0, '\\mathit{a}'], [0, '\\mathit{s}'], [0, '\\mathit{s}'], [0, '\\cdot'], [0, 'a'], [0, '='], [0, 'F']]))!;
    expect(p1.map(p => text(mass, p))).toEqual(['m', 'a', 's', 's', '\\cdot', 'a', '=', 'F']);

    const token = String.raw`F=k\htmlData{sym=elementary-charge}{e}^{2}`;
    const p2 = placeAtoms(token, infos([[0, ''], [0, 'F'], [0, '='], [0, 'k'], [1, ''], [1, 'e'], [0, '\\htmlData{sym=elementary-charge}{e}'], [1, ''], [1, '2'], [0, '^2']]))!;
    expect(p2.filter(p => p.leaf).map(p => text(token, p))).toEqual(['F', '=', 'k', 'e', '2']);
    expect(p2.find(p => p.leaf && text(token, p) === 'e')!.start).toBe(token.indexOf('{e}') + 1);

    const re = String.raw`x_{1}+\operatorname{Re}(z)=30^{\circ}`;
    const p3 = placeAtoms(re, infos([[0, ''], [0, 'x'], [1, ''], [1, '1'], [0, '_1'], [0, '+'], [1, ''], [1, '\\mathrm{R}'], [1, '\\mathrm{e}'],
      [0, '\\operatorname{Re}'], [1, ''], [1, 'z'], [0, '(z)'], [0, '='], [0, '3'], [0, '0'], [1, ''], [1, '\\circ'], [0, '^{\\circ}']]))!;
    expect(p3.filter(p => p.leaf).map(p => text(re, p))).toEqual(['x', '1', '+', 'R', 'e', '(', 'z', '=', '3', '0', '\\circ'].filter(s => s !== '('));
  });

  it('refuses atoms that do not match the LaTeX (the self-check)', () => {
    expect(placeAtoms('x+1', infos([[0, ''], [0, 'y'], [0, '+'], [0, '1']]))).toBeUndefined();
  });
});
