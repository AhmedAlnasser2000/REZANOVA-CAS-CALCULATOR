// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { validateCanonicalResultDocument } from './index';
import { doc, equationFixtures, iPolynomial, iRoot, interval, m, sqrt2, sqrt2Polynomial } from './equation-fixtures.test-support';

// Equation outcomes' binding and assumption rules, carried over from the retired V6 suite (CANONICAL-RESULT-RETIREMENT1).
const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;
const valid = (d: unknown) => {
  const r = validateCanonicalResultDocument(d);
  expect(r.ok, r.ok ? '' : `${r.failure.message} at ${r.failure.path}`).toBe(true);
};
const rejected = (d: unknown, message: RegExp) => {
  const r = validateCanonicalResultDocument(d);
  expect(r.ok).toBe(false);
  if (!r.ok) expect(r.failure.message).toMatch(message);
};

describe('current contract: Equation outcomes', () => {
  it('rejects custom heads, stale LaTeX, unknown keys and out-of-scope symbols', () => {
    const base = equationFixtures.finite;
    const custom = clone(base);
    custom.primary.outcome = { kind: 'solved', set: { kind: 'finite', variables: ['x'], points: [[{ mathJson: ['RootOf', ['List', -2, 0, 1], 1], canonicalLatex: 'r' }]] } };
    expect(validateCanonicalResultDocument(custom).ok).toBe(false);
    const stale = clone(base);
    (stale.primary.outcome as { set: { points: { canonicalLatex: string }[][] } }).set.points[0][0].canonicalLatex = '2.0';
    rejected(stale, /Canonical LaTeX/);
    expect(validateCanonicalResultDocument({ ...base, primary: { ...base.primary, extra: 1 } }).ok).toBe(false);
    // A target inside a finite value, and an undeclared root symbol.
    rejected(doc({ kind: 'solved', set: { kind: 'finite', variables: ['x'], points: [[m(['Add', 'x', 1])]] } }), /scope/);
    rejected(doc({ kind: 'solved', set: { kind: 'finite', variables: ['x'], points: [[m('r_9')]] } }), /scope/);
  });

  it('refuses the deleted `unconfirmed` set kind (W1a)', () => {
    const set = { kind: 'unconfirmed', variables: ['x'], candidates: [{ point: [m(2)], derivations: ['a candidate'] }] };
    rejected(doc({ kind: 'solved', set } as unknown as Parameters<typeof doc>[0]), /Unknown set kind/);
  });

  it('enforces binding: fresh binders and parameters, case conditions on parameters, free targets', () => {
    rejected(doc({ kind: 'empty' }, { roots: [{ ...sqrt2, symbol: 'x' }] }), /fresh/);
    rejected(doc({ kind: 'empty' }, { polynomials: [sqrt2Polynomial], roots: [sqrt2, { ...iRoot, symbol: 'r_1' }] }), /fresh/);
    rejected(doc({ kind: 'empty' }, { polynomials: [sqrt2Polynomial], roots: [{ ...sqrt2, lo: m(['Sqrt', 2]) }] }), /rational constants/);
    const periodic = clone(equationFixtures.periodic);
    (periodic.primary.outcome as { set: { integerParameters: string[] } }).set.integerParameters = ['x'];
    rejected(periodic, /fresh/);
    const cases = clone(equationFixtures['case-tree']);
    (cases.primary.outcome as { set: { cases: { conditions: unknown[] }[] } }).set.cases[0].conditions = [{ kind: 'nonzero', expr: m('x') }];
    rejected(cases, /scope/);
    const parametric = clone(equationFixtures.parametric);
    (parametric.primary.outcome as { set: { freeParameters: string[] } }).set.freeParameters = ['t'];
    rejected(parametric, /free targets/);
    rejected(doc({ kind: 'solved', set: { kind: 'finite', variables: ['y'], points: [[m(1)]] } }), /targets/);
    rejected({ ...equationFixtures.intervals, primary: { ...equationFixtures.intervals.primary, domain: 'complex' } }, /real only/);
    rejected(doc({ kind: 'solved', set: { kind: 'intervals', variables: ['x'], intervals: [{ ...interval(null, 1), loClosed: true }] } }), /Infinite ends/);
  });

  it('takes one list of polynomials only: each once, in the order of the roots, in plain integers, all of them used (EQUATION-TIDY2)', () => {
    const other = { ...sqrt2, symbol: 'r_3', lo: m(-2), hi: m(-1), form: m(['Negate', ['Sqrt', 2]]) };
    // As JSON, so that a value left out is a key left out.
    const answer = (polynomials: unknown, ...places: unknown[]) => clone(doc({ kind: 'empty' }, {
      polynomials, roots: [sqrt2, iRoot, other].map((r, i) => ({ ...r, polynomial: places[i] })),
    } as never));
    valid(answer([sqrt2Polynomial, iPolynomial], 0, 1, 0));
    valid(answer([sqrt2Polynomial, iPolynomial], 0, 0, 1));
    const next = /not the next of the list/;
    rejected(answer([sqrt2Polynomial, iPolynomial], 1, 0, 0), next);
    for (const place of [2, -1, 0.5, '0', null, undefined, m(['Add', ['Power', 'r_1', 2], -2])]) rejected(answer([sqrt2Polynomial, iPolynomial], 0, place, 1), place === undefined ? /binder keys/ : next);
    rejected(answer(undefined, 0, 0, 0), next);
    rejected(answer([sqrt2Polynomial], 0, 1, 0), next);
    rejected(answer([sqrt2Polynomial, iPolynomial], 0, 0, 0), /belongs to no root/);
    rejected(answer([sqrt2Polynomial, [...sqrt2Polynomial]], 0, 1, 0), /stored twice/);
    for (const list of [[], {}, 'x']) rejected(answer(list, 0, 0, 0), /empty or not a list/);
    for (const p of [['1'], [], ['1', '0'], ['-1', '0', '-1']]) rejected(answer([sqrt2Polynomial, p], 0, 1, 0), /positive degree and a positive last/);
    for (const c of ['+1', '01', '-0', '', ' 1', '1.0', '1e0', 1, null]) rejected(answer([sqrt2Polynomial, [c, '0', '1']], 0, 1, 0), /plain integer/);
    rejected(answer([sqrt2Polynomial, '101'], 0, 1, 0), /plain integer/);
  });

  it('accepts assumptions on parameters only (EQUATION-ADOPTION1), orders over ℝ only', () => {
    const lt = { op: 'lt' as const, lhs: m(0), rhs: m('a') };
    valid(doc({ kind: 'empty' }, { parameters: ['a'], assumptions: [lt] }));
    rejected(doc({ kind: 'empty' }, { parameters: ['a'], assumptions: [] }), /non-empty/);
    rejected(doc({ kind: 'empty' }, { assumptions: [lt] }), /non-empty list on parameters/);
    rejected(doc({ kind: 'empty' }, { parameters: ['a'], assumptions: [{ ...lt, rhs: m('x') }] }), /scope/);
    rejected(doc({ kind: 'empty' }, { parameters: ['a'], polynomials: [sqrt2Polynomial], roots: [sqrt2], assumptions: [{ ...lt, rhs: m('r_1') }] }), /scope/);
    rejected(doc({ kind: 'empty' }, { domain: 'complex', parameters: ['a'], assumptions: [lt] }), /real only/);
    valid(doc({ kind: 'empty' }, { domain: 'complex', parameters: ['a'], assumptions: [{ ...lt, op: 'ne' }] }));
    rejected(doc({ kind: 'empty' }, { parameters: ['a'], assumptions: [{ ...lt, op: 'gt' } as never] }), /Invalid assumption/);
  });

  it('reports oversize documents as bounds failures, never as accepted', () => {
    const big = doc({ kind: 'solved', set: { kind: 'finite', variables: ['x'], points: Array.from({ length: 50 }, (_, i) => [m(i)]) } });
    expect(validateCanonicalResultDocument(big, { maxNodes: 100 }).ok).toBe(false);
  });
});
