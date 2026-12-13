// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { MAX_EQUATION_SOURCE_BYTES } from '../../new-equation/types';
import { validateCanonicalResultDocument } from './index';
import { EQUATION_PROBLEM_MAX_SOURCE_BYTES } from './equation-problem-schema';
import { equationFixtures } from './equation-fixtures.test-support';

// The stored problem of an Equation answer (W0B-2 CONTRACT1, docs/architecture/equation/w0b2-contract1-spec.md §3).
const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;
const problem = () => ({
  contract: 'rezanova-equation/problem',
  version: 1,
  binder: { contract: 'rezanova-input/bound-problem', version: 2, build: 'rezanova-input 0.1.0 fnv1a64:0123456789abcdef' },
  rows: [{ keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { keyword: 'param', main: 'T>0' }, { math: 'qx=\\log(T)' }],
  solveFor: null as string[] | null,
  limits: { work: 20_000_000_000, allocation: 1_000_000_000_000 },
  symbols: [
    { key: 'q', display: 'q', kind: { k: 'constant', id: 'elementary-charge' }, origin: { k: 'declared', row: 0 }, target: false },
    { key: 'T', display: 'T', kind: { k: 'param' }, origin: { k: 'declared', row: 1 }, target: false },
    { key: 'x', display: 'x', kind: { k: 'free' }, origin: { k: 'undeclared' }, target: true },
    { key: '\\log', display: '\\log', kind: { k: 'builtin', id: 'ln' }, origin: { k: 'default', rule: 'default-meaning' }, target: false },
  ],
  notes: [{ rule: 'default-meaning', row: 2, text: '\\(\\log\\) read as the natural logarithm \\(\\ln\\)' }],
});
const withProblem = (p: unknown) => {
  const d = clone(equationFixtures.finite);
  return { ...d, primary: { ...d.primary, problem: p } };
};
const accepted = (p: unknown) => {
  const r = validateCanonicalResultDocument(withProblem(p));
  expect(r.ok, r.ok ? '' : `${r.failure.message} at ${r.failure.path}`).toBe(true);
};
const refused = (p: unknown, where: string) => {
  const r = validateCanonicalResultDocument(withProblem(p));
  expect(r.ok).toBe(false);
  if (!r.ok) expect(r.failure.path).toBe(where);
};
const edit = (f: (p: ReturnType<typeof problem>) => void) => { const p = problem(); f(p); return p; };

describe('current contract: the stored problem of an Equation answer', () => {
  it('accepts a stored problem, automatic or chosen Solve for, and an answer without one', () => {
    accepted(problem());
    accepted(edit(p => { p.solveFor = ['x']; }));
    accepted(edit(p => { p.notes = []; }));
    expect(validateCanonicalResultDocument(clone(equationFixtures.finite)).ok).toBe(true);
    // Every kind and origin the bound-problem contract writes is stored as it is.
    accepted(edit(p => {
      p.symbols.push(
        { key: 'n', display: 'n', kind: { k: 'index', domain: 'N0' } as never, origin: { k: 'inline', row: 2 }, target: false },
        { key: 'f', display: 'f', kind: { k: 'function', arity: 1 } as never, origin: { k: 'inferred', rule: 'function-head' } as never, target: false },
      );
    }));
  });

  it('refuses unknown keys, other contracts and malformed binder identities', () => {
    refused({ ...problem(), extra: 1 }, '$.primary.problem');
    refused(edit(p => { (p as { version: number }).version = 2; }), '$.primary.problem');
    refused(edit(p => { (p as { contract: string }).contract = 'rezanova-input/rows'; }), '$.primary.problem');
    refused(edit(p => { p.binder.build = 'rezanova-input 0.1.0'; }), '$.primary.problem.binder');
    refused(edit(p => { p.binder.version = 3; }), '$.primary.problem.binder');
  });

  it('refuses malformed rows, Solve for and limits', () => {
    refused(edit(p => { p.rows = []; }), '$.primary.problem.rows');
    refused(edit(p => { (p.rows as unknown[]).push({ keyword: 'unknown', main: 'x' }); }), '$.primary.problem.rows[3]');
    refused(edit(p => { (p.rows as unknown[]).push({ math: 'x', where: 'y' }); }), '$.primary.problem.rows[3]');
    refused(edit(p => { p.rows = [{ math: 'x'.repeat(EQUATION_PROBLEM_MAX_SOURCE_BYTES + 1) }]; p.symbols = []; p.notes = []; }), '$.primary.problem.rows');
    refused(edit(p => { p.solveFor = ['x', 'x']; }), '$.primary.problem.solveFor');
    refused(edit(p => { p.solveFor = ['\\alpha']; }), '$.primary.problem.solveFor');
    refused(edit(p => { p.limits = { work: -1, allocation: 1 }; }), '$.primary.problem.limits');
  });

  it('refuses symbols and notes the bound-problem contract would not write', () => {
    refused(edit(p => { p.symbols[0].kind = { k: 'constant' } as never; }), '$.primary.problem.symbols[0]');
    refused(edit(p => { p.symbols[0].origin = { k: 'declared' } as never; }), '$.primary.problem.symbols[0]');
    refused(edit(p => { p.symbols[0].origin = { k: 'declared', row: 9 }; }), '$.primary.problem.symbols[0].origin');
    refused(edit(p => { (p.symbols[0] as { uses?: number }).uses = 1; }), '$.primary.problem.symbols[0]');
    refused(edit(p => { p.notes[0].row = 3; }), '$.primary.problem.notes[0]');
    refused(edit(p => { p.notes[0].text = 'raw \\log in prose'; }), '$.primary.problem.notes[0]');
    refused(edit(p => { p.notes[0].rule = 'Default Meaning'; }), '$.primary.problem.notes[0]');
  });

  it("keeps the page's row cap", () => {
    expect(EQUATION_PROBLEM_MAX_SOURCE_BYTES).toBe(MAX_EQUATION_SOURCE_BYTES);
  });
});
