// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { RowInput } from '../../lib/input-language/contract';
import { checkRows } from '../../lib/new-equation/rows';
import { localBinding } from '../../lib/new-equation/testing/local-binding';
import { rowProblems } from './row-problems';

const binding = localBinding();
function read(rows: RowInput[]) {
  const reading = binding.read(rows);
  if (reading.kind !== 'ok') throw new Error('unreadable');
  return { reading, check: checkRows(reading.lowered.rows, reading.lowered.targets.length ? reading.lowered.targets : ['x'], 'real') };
}

// The constant k clashes with the parameter k: an error on row 2's name field.
const clash: RowInput[] = [{ keyword: 'param', main: 'k>0' }, { keyword: 'constant', main: 'k', meaning: 'boltzmann' }, { math: 'kx=1' }];

describe('rowProblems (PAGE-FIX: notes stay while rows are read, and follow their rows)', () => {
  it('names the field an error points at', () => {
    const { reading, check } = read(clash);
    const problems = rowProblems(clash, reading, clash, check, undefined);
    expect(problems[1]).toMatchObject({ error: expect.stringContaining('declared in rows 1 and 2'), errorField: 'main' });
  });

  it('keeps notes by position while an edited row is read again', () => {
    const { reading, check } = read(clash);
    const edited = [clash[0], clash[1], { math: 'kx=2' }];
    expect(rowProblems(edited, reading, clash, check, undefined)[1].error).toMatch(/declared in rows 1 and 2/);
  });

  it('after an insertion, moves a note with its row and leaves the new row without one', () => {
    const { reading, check } = read(clash);
    const inserted = [clash[0], { math: '' }, clash[1], clash[2]];
    const problems = rowProblems(inserted, reading, clash, check, undefined);
    expect(problems[1]).toEqual({ kind: 'empty' });
    expect(problems[2].error).toMatch(/declared in rows 1 and 2/);
  });

  it('after a removal, drops the removed row\'s note and keeps the others on their rows', () => {
    const { reading, check } = read(clash);
    const removed = [clash[1], clash[2]];
    const problems = rowProblems(removed, reading, clash, check, undefined);
    expect(problems[0].error).toMatch(/declared in rows 1 and 2/);
    expect(problems[1].error).toBeUndefined();
  });

  it('shows no note under an empty declaration row', () => {
    const rows: RowInput[] = [{ keyword: 'var', main: '' }, { math: 'x=1' }];
    const { reading, check } = read(rows);
    expect(reading.problem.diagnostics.some(d => d.level === 'error' && d.at.row === 0)).toBe(true);
    expect(rowProblems(rows, reading, rows, check, undefined)[0].error).toBeUndefined();
  });
});
