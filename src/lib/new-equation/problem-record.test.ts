import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { beforeAll, describe, expect, it } from 'vitest';
import type { CanonicalEquationDocument } from '../../types/calculator/canonical-result-current';
import type { CanonicalEquationProblem } from '../../types/calculator/canonical-result-equation';
import type { Binder } from '../input-language/binder';
import { nodeBinder } from '../input-language/binder-node';
import type { BoundProblem, RowInput } from '../input-language/contract';
import { validateCanonicalResultDocument } from '../result-contract/current';
import { equationFixtures } from '../result-contract/current/equation-fixtures.test-support';
import { PROBLEM_NOT_STORED, withStoredProblem } from '../symbolic-engine/equation/result';
import { problemRecord, rebuildProblemRecord, sameProblem, storesRows } from './problem-record';
import { DEFAULT_EQUATION_LIMITS } from './types';

// W0B-2 CONTRACT1's proof (docs/architecture/equation/w0b2-contract1-spec.md §5): a problem stored in an answer's
// document, written out and read back, rebuilds exactly the same record with the same binder.
const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const corpus = (JSON.parse(readFileSync(path.join(root, 'tools/equation-parity/corpus.json'), 'utf8')) as { cases: { id: string; latex: string }[] }).cases;
let binder: Binder;
beforeAll(async () => { binder = await nodeBinder(); });

const answer = () => JSON.parse(JSON.stringify(equationFixtures.finite)) as CanonicalEquationDocument;

/** Stores the record in an answer, writes it out, reads it back through the validator and returns the stored part. */
function storedAndReadBack(record: CanonicalEquationProblem): CanonicalEquationProblem {
  const written = JSON.stringify(withStoredProblem(answer(), record));
  const read = validateCanonicalResultDocument(JSON.parse(written));
  if (!read.ok) throw new Error(`${read.failure.message} at ${read.failure.path}`);
  const primary = read.validated.value.primary;
  if (primary?.kind !== 'equation-outcome' || !primary.problem) throw new Error('the problem was not stored');
  return primary.problem;
}

function roundTrip(rows: RowInput[], solveFor: string[] | null = null): { record: CanonicalEquationProblem; same: boolean } {
  const record = problemRecord(binder.bind(rows), rows, solveFor, DEFAULT_EQUATION_LIMITS, binder.build);
  const stored = storedAndReadBack(record);
  const rebuilt = rebuildProblemRecord(stored, r => binder.bind(r), binder.build);
  return { record, same: sameProblem(stored, record) && sameProblem(rebuilt, record) };
}

const MULTI_ROW: RowInput[][] = [
  // The page's examples with declarations, the 1b panel fixtures, and one row of every keyword.
  [{ keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { keyword: 'constant', main: 'k', meaning: 'boltzmann' },
    { keyword: 'param', main: 'I_{s},T>0' }, { keyword: 'var', main: 'V' }, { math: 'I=I_{s}\\left(e^{\\frac{qV}{kT}}-1\\right)' }],
  [{ keyword: 'param', main: 'a,b>0', where: 'a<b' }, { math: 'x^2-(a+b)x+ab=0' }],
  [{ keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { keyword: 'param', main: 'T>0' }, { math: 'qTx=k' }, { math: '\\log(k)>0' }],
  [{ keyword: 'sequence', main: 'a_n' }, { math: 'x=1' }],
  [{ keyword: 'let', main: 'r=2a' }, { keyword: 'function', main: 'f(t)' }, { keyword: 'index', main: 'k' }, { math: 'f(x)+r=k' }],
  [{ math: 'x^2=k' }, { math: 'X=1' }],
  [{ math: 'xy=2' }, { math: '\\sin x=\\frac{1}{2}' }, { math: '' }],
];

describe('the stored problem rebuilds exactly (W0B-2 CONTRACT1)', () => {
  it('for every corpus row as a one-row problem', () => {
    const failed: string[] = [];
    let maxBytes = 0, maxSymbols = 0;
    for (const c of corpus) {
      const { record, same } = roundTrip([{ math: c.latex }]);
      if (!same) failed.push(c.id);
      maxBytes = Math.max(maxBytes, JSON.stringify(record).length);
      maxSymbols = Math.max(maxSymbols, record.symbols.length);
    }
    expect(failed).toEqual([]);
    expect(corpus.length).toBe(1540);
    // The largest record is small against the document's 640 KB.
    expect(maxBytes).toBeLessThan(16_000);
    expect(maxSymbols).toBeLessThan(100);
  });

  it('for declarations of every keyword, constants with meanings, readings and empty rows, with either Solve for', () => {
    for (const rows of MULTI_ROW) {
      expect(roundTrip(rows).same, JSON.stringify(rows)).toBe(true);
      expect(roundTrip(rows, ['x']).same, JSON.stringify(rows)).toBe(true);
    }
    const diode = roundTrip(MULTI_ROW[0]).record;
    expect(diode.symbols.find(s => s.display === 'q')).toMatchObject({ key: '#elementary-charge', kind: { k: 'constant', id: 'elementary-charge' }, origin: { k: 'declared', row: 0 } });
    expect(diode.notes.map(n => n.rule)).toContain('declared-meaning');
    expect(roundTrip(MULTI_ROW[2]).record.notes.some(n => n.rule === 'default-meaning' && n.row === 3)).toBe(true);
  });

  it('stores the rows as written: an absent field stays absent, and storesRows matches them', () => {
    const rows: RowInput[] = [{ keyword: 'param', main: 'a', where: null }, { keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { math: 'x=a' }];
    const record = roundTrip(rows).record;
    expect(record.rows).toEqual(rows);
    expect(Object.keys(record.rows[1])).toEqual(['keyword', 'main', 'meaning']);
    expect(storesRows(record, rows)).toBe(true);
    expect(storesRows(record, [...rows, { math: '' }])).toBe(false);
  });

  it('notices a reading that differs from the stored one, and a different binder', () => {
    const rows: RowInput[] = [{ math: '\\log(x)=1' }];
    const record = problemRecord(binder.bind(rows), rows, null, DEFAULT_EQUATION_LIMITS, binder.build);
    const changed = { ...record, notes: record.notes.map(n => ({ ...n, text: `${n.text} ` })) };
    expect(sameProblem(rebuildProblemRecord(changed, r => binder.bind(r), binder.build), changed)).toBe(false);
    const other = { ...record, binder: { ...record.binder, build: 'rezanova-input 0.1.0 fnv1a64:0000000000000000' } };
    expect(sameProblem(rebuildProblemRecord(other, r => binder.bind(r), binder.build), other)).toBe(false);
    const lost = { ...record, symbols: record.symbols.map(s => ({ ...s, origin: { k: 'undeclared' } })) };
    expect(sameProblem(rebuildProblemRecord(lost, r => binder.bind(r), binder.build), lost)).toBe(false);
  });

  it('keeps the answer and says so when the problem does not fit the document', () => {
    const rows: RowInput[] = [{ math: 'x^2=4' }];
    const record = problemRecord(binder.bind(rows), rows, null, DEFAULT_EQUATION_LIMITS, binder.build);
    const kept = withStoredProblem(answer(), record, { maxBytes: JSON.stringify(answer()).length + 64 });
    expect(kept.primary.problem).toBeUndefined();
    expect(kept.warnings).toContain(PROBLEM_NOT_STORED);
    expect(kept.primary.outcome).toEqual(answer().primary.outcome);
    expect(withStoredProblem(answer(), undefined)).toEqual(answer());
    // A malformed record is a bug, never silently dropped.
    expect(() => withStoredProblem(answer(), { ...record, symbols: [{ key: 'x' }] } as unknown as CanonicalEquationProblem)).toThrow(/stored problem is invalid/);
  });

  it('records the binder that read the rows', () => {
    const rows: RowInput[] = [{ math: 'x=1' }];
    const bound: BoundProblem = binder.bind(rows);
    expect(problemRecord(bound, rows, null, DEFAULT_EQUATION_LIMITS, binder.build).binder).toEqual({ contract: 'rezanova-input/bound-problem', version: 2, build: binder.build });
  });
});
