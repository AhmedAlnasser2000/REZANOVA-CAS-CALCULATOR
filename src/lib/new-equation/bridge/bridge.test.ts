// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { RowInput } from '../../input-language/contract';
import { nodeBinder } from '../../input-language/binder-node';
import { isAssumption } from '../rows';
import { lowerProblem, POSITIVE_CONSTANTS, symbolName } from '.';

const lower = async (rows: RowInput[]) => lowerProblem((await nodeBinder()).bind(rows));
const n = (text: string) => ({ num: text });

describe('the bridge: math rows', () => {
  it('turns a math row into a relation row with its names and signs', async () => {
    const l = await lower([{ math: 'x^2=2' }]);
    expect(l.refusals).toEqual([]);
    expect(l.rows).toEqual([{ kind: 'relation', json: ['Equal', ['Power', 'x', n('2')], n('2')], symbols: ['x'], signs: ['eq'], source: 0 }]);
    expect(l.candidates).toEqual(['x']);
    expect(l.targets).toEqual([]);
  });

  it('gives π, e and i the core\'s constants and no names', async () => {
    const l = await lower([{ math: 'x=\\pi+e+i' }]);
    expect(l.rows[0].json).toEqual(['Equal', 'x', ['Add', 'Pi', 'ExponentialE', 'ImaginaryUnit']]);
    expect(l.rows[0].symbols).toEqual(['x']);
  });

  it('reads ∀ and ∃ rows as logic formulas with their bound names', async () => {
    const l = await lower([{ math: '\\forall y: y^2\\ge 0' }]);
    expect(l.rows[0]).toMatchObject({ logic: true, bound: ['y'], symbols: [], signs: ['order'] });
  });

  it('refuses a row without a relation sign, at the row', async () => {
    const l = await lower([{ math: 'x+1' }]);
    expect(l.refusals).toEqual([{ at: { row: 0, field: 'main', start: 0, end: 3 }, message: 'Add a relation sign: =, ≠, <, ≤, > or ≥.' }]);
  });

  it('refuses Re, Im and conj at the symbol, in plain words', async () => {
    const l = await lower([{ math: 'x=1' }, { math: '\\operatorname{Re}(z)=1' }]);
    expect(l.refusals).toEqual([{ at: { row: 1, field: 'main', start: 0, end: 20 }, message: 'Re (the real part) is not solved yet.' }]);
  });
});

describe('the bridge: declarations', () => {
  it('makes declared var names the unknowns, never offering declared names automatically', async () => {
    const l = await lower([{ keyword: 'var', main: 'x' }, { keyword: 'param', main: 'a' }, { math: 'x^2=a+b' }]);
    expect(l.targets).toEqual(['x']);
    expect(l.candidates).toEqual(['b']);
  });

  it('writes param guards and where conditions as assumption rows', async () => {
    const l = await lower([{ keyword: 'param', main: 'a,b>0', where: 'a<b' }, { math: 'x^2=a\\cdot b' }]);
    expect(l.refusals).toEqual([]);
    const declared = l.rows.filter(r => r.declared);
    expect(declared.map(r => r.json)).toEqual([['Greater', 'a', n('0')], ['Greater', 'b', n('0')], ['Less', 'a', 'b']]);
    expect(declared.every(r => r.source === 0 && isAssumption(r, ['x']))).toBe(true);
  });

  it('keeps var guards and where conditions as conditions of the problem', async () => {
    const l = await lower([{ keyword: 'var', main: 'x>0', where: 'x<3' }, { math: 'x^2=4' }]);
    const declared = l.rows.filter(r => r.declared);
    expect(declared.map(r => r.json)).toEqual([['Greater', 'x', n('0')], ['Less', 'x', n('3')]]);
    expect(declared.some(r => isAssumption(r, l.targets))).toBe(false);
  });

  it('drops the rows of a declaration no math row uses (the binder warns instead)', async () => {
    const l = await lower([{ keyword: 'param', main: 'c>0' }, { math: 'x=1' }]);
    expect(l.rows.filter(r => r.declared)).toEqual([]);
  });

  it('refuses a set other than ℝ', async () => {
    const l = await lower([{ keyword: 'param', main: 'n\\in\\mathbb{Z}' }, { math: 'x^2=n' }]);
    expect(l.refusals.map(r => r.message)).toEqual(['\\(n \\in \\mathbb{Z}\\): only real names (ℝ) can be solved yet.']);
    expect(l.refusals[0].at.row).toBe(0);
  });

  it('keeps a physical constant as its name, assumed positive, pointing at its constant row', async () => {
    const l = await lower([{ math: 'V=q\\cdot R' }, { keyword: 'constant', main: 'q', meaning: 'elementary-charge' }]);
    expect(l.refusals).toEqual([]);
    expect(l.rows[0].symbols).toEqual(['R', 'V', 'q']);
    expect(l.rows.find(r => r.declared)).toEqual({ kind: 'relation', json: ['Greater', 'q', 0], symbols: ['q'], signs: ['order'], source: 1, declared: true });
    expect(l.candidates).toEqual(['R', 'V']);
  });

  it('writes a let out where it is used, its parameters in the head\'s order', async () => {
    const l = await lower([{ keyword: 'let', main: 'g(u,v)=u-2v' }, { keyword: 'let', main: 'k=3' }, { math: 'g(x,k)=0' }]);
    expect(l.refusals).toEqual([]);
    expect(l.rows).toHaveLength(1);
    expect(l.rows[0].json).toEqual(['Equal', ['Add', 'x', ['Negate', ['Multiply', n('2'), n('3')]]], n('0')]);
    expect(l.rows[0].symbols).toEqual(['x']);
    expect(l.rows[0].source).toBe(2);
  });

  it('writes nested lets out, and a let\'s free names join the row', async () => {
    const l = await lower([{ keyword: 'let', main: 'f(x)=x^2+a' }, { keyword: 'let', main: 'h=f(2)' }, { math: 'y=h' }]);
    expect(l.rows[0].json).toEqual(['Equal', 'y', ['Add', ['Power', n('2'), n('2')], 'a']]);
    expect(l.rows[0].symbols).toEqual(['a', 'y']);
  });

  it('refuses function, sequence and index rows, naming the phase that brings them', async () => {
    const l = await lower([{ keyword: 'function', main: 'f(t)' }, { keyword: 'sequence', main: 'u(n)' }, { keyword: 'index', main: 'k' }, { math: 'x=1' }]);
    expect(l.refusals.map(r => [r.at.row, r.message])).toEqual([
      [0, '`function` rows are not solved yet: ODEs come in a later update.'],
      [1, '`sequence` rows are not solved yet: recurrences come in a later update.'],
      [2, '`index` rows are not solved yet: sums come with recurrences, in a later update.'],
    ]);
  });
});

describe('the bridge: names and constants', () => {
  it('spells names as the old reader did', () => {
    expect(['x', 'x_{1}', '\\alpha', '\\theta_{0}', 'k_{\\mathrm{B}}', 'm a s s', 'N_A'].map(symbolName)).toEqual(['x', 'x_1', 'alpha', 'theta_0', 'k_B', 'mass', 'N_A']);
    expect(() => symbolName("x'")).toThrow();
  });

  it('classifies every physical constant of the registry (all positive)', async () => {
    const physical = (await nodeBinder()).meanings.filter(m => m.kind === 'exact-constant' || m.kind === 'measured-constant').map(m => m.id).sort();
    expect([...POSITIVE_CONSTANTS].sort()).toEqual(physical);
  });
});
