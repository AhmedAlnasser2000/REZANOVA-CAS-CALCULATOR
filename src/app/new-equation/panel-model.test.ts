// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
import { describe, expect, it } from 'vitest';
import type { RowInput } from '../../lib/input-language/contract';
import { automaticTargets } from '../../lib/new-equation/bridge';
import { checkRows, pickOrder } from '../../lib/new-equation/rows';
import { localBinding } from '../../lib/new-equation/testing/local-binding';
import { namesOf, problemCounts, problemsOf } from './panel-model';

const binding = localBinding();
function read(rows: RowInput[], explicit: string[] | null = null, hidden: string[] = []) {
  const reading = binding.read(rows);
  if (reading.kind !== 'ok') throw new Error(reading.message);
  const { problem, lowered } = reading;
  const targets = explicit ?? automaticTargets(lowered);
  const checks = checkRows(lowered.rows, targets, 'real').rows;
  const choosable = pickOrder([...lowered.candidates, ...lowered.targets]);
  return { names: namesOf(problem, targets, choosable, binding.meanings), problems: problemsOf(problem, lowered, checks, hidden) };
}

describe('the Names panel (W0B-1 WIRING1 part 1b)', () => {
  it('groups unknowns, choosable names, parameters, constants and readings', () => {
    const { names } = read([
      { keyword: 'constant', main: 'q', meaning: 'elementary-charge' },
      { keyword: 'param', main: 'T>0' },
      { math: 'x+y=qT' },
      { math: '\\log(x)=e' },
    ]);
    expect(names.solveFor.map(c => c.name)).toEqual(['x', 'y']);
    expect(names.choosable).toEqual([]);
    expect(names.parameters.map(c => c.display)).toEqual(['T']);
    expect(names.constants).toEqual([{ display: 'q', meaning: 'the elementary charge' }]);
    // Readings: the plain log and Euler's e, each once, with their maths marked; the declared constant is not one.
    expect(names.readings.map(r => r.text).sort()).toEqual(['\\(\\log\\) · natural logarithm · default', '\\(e\\) · Euler\'s number · default']);
  });

  it('offers the names not being solved for, with the display the problem writes', () => {
    const { names } = read([{ math: 'I_{s}k=x' }], ['x']);
    expect(names.solveFor).toEqual([{ name: 'x', display: 'x' }]);
    expect(names.choosable.map(c => c.name)).toEqual(['I_s', 'k']);
    expect(names.choosable.find(c => c.name === 'I_s')?.display).toBe('I_{s}');
    // An empty list (user decision, PAGE-FIX) offers every name.
    expect(read([{ math: 'kx=1' }], []).names.choosable.map(c => c.name)).toEqual(['x', 'k']);
  });

  it('counts a reading once per text', () => {
    const { names } = read([{ math: 'ab+ab=1' }]);
    expect(names.readings).toEqual([{ text: '\\(a·b\\) (product)', count: 2, row: 0 }]);
  });
});

describe('the Problems panel (W0B-1 WIRING1 part 1b)', () => {
  it('lists warnings and hints with their hideable rule, and errors without one', () => {
    const { problems } = read([{ keyword: 'param', main: 'k' }, { math: 'x+X=1' }, { math: 'x+' }]);
    const unused = problems.find(p => p.message.includes('declared but not used'));
    expect(unused).toMatchObject({ level: 'warning', row: 0, rule: { id: 'unused', title: 'A declaration used nowhere' }, hidden: false });
    expect(unused?.fixes).toEqual(['remove this row']);
    expect(problems.find(p => p.rule?.id === 'case-only')).toMatchObject({ level: 'warning', row: 1 });
    const dangling = problems.find(p => p.level === 'error');
    expect(dangling).toMatchObject({ row: 2 });
    expect(dangling?.rule).toBeUndefined();
    // A fix that only moves the cursor is not listed.
    expect(dangling?.fixes).toEqual([]);
    // By row, then level.
    expect(problems.map(p => p.row)).toEqual([...problems.map(p => p.row)].sort((a, b) => a - b));
  });

  it('marks hidden rules and leaves them out of the counts', () => {
    const { problems } = read([{ keyword: 'param', main: 'k' }, { math: 'x+X=1' }], null, ['unused', 'unreadable']);
    expect(problems.find(p => p.rule?.id === 'unused')?.hidden).toBe(true);
    expect(problems.find(p => p.rule?.id === 'case-only')?.hidden).toBe(false);
    expect(problemCounts(problems)).toEqual({ error: 0, warning: 1, hint: 0, hidden: 1 });
  });

  it('adds the bridge\'s refusals and the checks\' errors as errors', () => {
    const { problems } = read([{ keyword: 'function', main: 'f(t)' }, { math: 'f(t)=1' }]);
    expect(problems.some(p => p.level === 'error' && p.row === 0 && p.message.includes('function'))).toBe(true);
  });
});
