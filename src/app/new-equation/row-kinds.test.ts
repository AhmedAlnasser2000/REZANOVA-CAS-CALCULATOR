// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { keywordTyped, kindOf, slashKeyword, UNIT_ANNOTATION, whereTyped, withKind, withUnitSlot } from './row-kinds';

describe('Equation row kinds', () => {
  it('switches kinds keeping the main text, the where field where the kind has one, and a constant\'s meaning slot', () => {
    expect(withKind({ math: 'a>0' }, 'param')).toEqual({ keyword: 'param', main: 'a>0' });
    expect(withKind({ keyword: 'param', main: 'a', where: 'a<b' }, 'var')).toEqual({ keyword: 'var', main: 'a', where: 'a<b' });
    expect(withKind({ keyword: 'param', main: 'a', where: 'a<b' }, 'let')).toEqual({ keyword: 'let', main: 'a' });
    expect(withKind({ keyword: 'param', main: 'q' }, 'constant')).toEqual({ keyword: 'constant', main: 'q', meaning: '' });
    expect(withKind({ keyword: 'constant', main: 'q', meaning: 'boltzmann' }, 'math')).toEqual({ math: 'q' });
    expect(kindOf({ math: '' })).toBe('math');
    expect(kindOf({ keyword: 'index', main: 'n' })).toBe('index');
  });

  it('reads a keyword and a space at the start of an empty row, as MathLive writes them', () => {
    expect(keywordTyped('param\\quad')).toBe('param');
    expect(keywordTyped('constant\\quad\\quad')).toBe('constant');
    expect(keywordTyped('param')).toBeUndefined();
    expect(keywordTyped('x\\quad param\\quad')).toBeUndefined();
    expect(keywordTyped('parameter\\quad')).toBeUndefined();
  });

  it('reads where and a space at the end of a main field', () => {
    expect(whereTyped('a,b>0\\quad where\\quad')).toBe('a,b>0');
    expect(whereTyped('a,b>0where\\quad')).toBe('a,b>0');
    expect(whereTyped('a,b>0 where')).toBeUndefined();
  });

  it("takes a slash command's keyword, or the one keyword a prefix names", () => {
    expect(slashKeyword('param')).toBe('param');
    expect(slashKeyword('pa')).toBe('param');
    expect(slashKeyword('s')).toBe('sequence');
    expect(slashKeyword('')).toBeUndefined();
    expect(slashKeyword('banana')).toBeUndefined();
  });

  it('writes an empty unit annotation after the names, before the first guard', () => {
    expect(withUnitSlot('m>0')).toBe(`m${UNIT_ANNOTATION}>0`);
    expect(withUnitSlot('m, n \\ge 1')).toBe(`m, n${UNIT_ANNOTATION}\\ge 1`);
    expect(withUnitSlot('v')).toBe(`v${UNIT_ANNOTATION}`);
    expect(withUnitSlot('x\\in\\mathbb{R}')).toBe(`x${UNIT_ANNOTATION}\\in\\mathbb{R}`);
    expect(withUnitSlot('v\\left[\\placeholder{}\\right]')).toBe('v\\left[\\placeholder{}\\right]');
  });
});
