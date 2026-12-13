// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// What a switch or fix does to the prototype's rows (W0A-5 part 5b): the binder's own fixes, applied at UTF-16
// positions, read back by the binder (WebAssembly in the test process).
import { expect, test } from '@playwright/test';
import type { Fix } from '../../../src/lib/input-language/contract';
import { applyFix, reach, rowInputs, type Row } from '../model';
import { bindRows } from './bind';

const fix = (part: Partial<Fix>): Fix => ({ title: 't', edits: [], addRows: [], removeRows: [], jump: null, ...part });

test('edits apply at UTF-16 positions, from the end of each field', () => {
  const rows: Row[] = [{ kind: 'math', main: 'é+😀x=1' }, { kind: 'param', main: 'a', where: 'a>0' }];
  // é is one unit, 😀 two: x is at 4..5.
  const next = applyFix(rows, fix({ edits: [
    { at: { row: 0, field: 'main', start: 4, end: 5 }, text: 'y' },
    { at: { row: 0, field: 'main', start: 0, end: 1 }, text: '\\alpha' },
    { at: { row: 1, field: 'where', start: 2, end: 3 }, text: '1' },
  ] }));
  expect(next).toEqual([{ kind: 'math', main: '\\alpha+😀y=1' }, { kind: 'param', main: 'a', where: 'a>1' }]);
  expect(rows[0].main).toBe('é+😀x=1'); // the old rows stay as they were (undo)
});

test('rows are removed, then added first; the reach is stated', () => {
  const rows: Row[] = [{ kind: 'math', main: 'x=1' }, { kind: 'math', main: 'x=1' }];
  const f = fix({ removeRows: [1], addRows: [{ keyword: 'var', main: 'xy' }], edits: [{ at: { row: 0, field: 'main', start: 2, end: 3 }, text: '2' }] });
  expect(applyFix(rows, f)).toEqual([{ kind: 'var', main: 'xy' }, { kind: 'math', main: 'x=2' }]);
  expect(reach(f)).toBe('adds `var xy`; changes row 1; removes row 2');
});

test('a constant row carries its meaning: edits in the meaning field, and the reach of a row it adds', () => {
  const rows: Row[] = [{ kind: 'constant', main: 'e', meaning: 'elemntary-charge' }];
  expect(rowInputs(rows)).toEqual([{ keyword: 'constant', main: 'e', meaning: 'elemntary-charge' }]);
  const next = applyFix(rows, fix({ edits: [{ at: { row: 0, field: 'meaning', start: 0, end: 16 }, text: 'elementary-charge' }] }));
  expect(next).toEqual([{ kind: 'constant', main: 'e', meaning: 'elementary-charge' }]);
  const add = fix({ addRows: [{ keyword: 'constant', main: 'e', where: null, meaning: 'elementary-charge' }] });
  expect(applyFix([{ kind: 'math', main: 'F=eE' }], add)[0]).toEqual({ kind: 'constant', main: 'e', meaning: 'elementary-charge' });
  expect(reach(add)).toBe('adds `constant e: elementary-charge`');
});

test("the binder's own fixes apply and clear their problems", async () => {
  // The typo catch: param mass with mas·a = F offers "make it mass".
  const rows: Row[] = [{ kind: 'param', main: 'mass' }, { kind: 'math', main: String.raw`mas\cdot a=F` }];
  const before = await bindRows(rowInputs(rows));
  const unused = before.diagnostics.find(d => d.rule === 'unused')!;
  const make = unused.fixes.find(f => f.title.startsWith('make it \\(mass\\)'))!;
  const after = await bindRows(rowInputs(applyFix(rows, make)));
  expect(after.diagnostics.filter(d => d.rule === 'unused')).toEqual([]);
  // A plain log's switch to log base 10 leaves no default reading.
  const log: Row[] = [{ kind: 'math', main: String.raw`\log x=2` }];
  const p = await bindRows(rowInputs(log));
  const sw = p.readings.find(r => r.rule === 'default-meaning')!.switches[0];
  const q = await bindRows(rowInputs(applyFix(log, sw)));
  expect(q.readings.filter(r => r.rule === 'default-meaning')).toEqual([]);
});
