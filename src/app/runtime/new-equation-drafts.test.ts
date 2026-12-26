// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { EQUATION_DRAFT_KEY, EQUATION_DRAFT_KEY_V1, blankEquationDraft, loadEquationDrafts, readEquationDraft } from './new-equation-drafts';

describe('New Equation drafts', () => {
  it('read rows, unknowns, domain, style and limits only', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null };
    const draft = { rows: [{ math: 'x^2=a' }, { keyword: 'param', main: 'a>0', where: null }], targets: ['x'], domain: 'real' as const, style: 'both' as const, limits: { work: 5, allocation: 7 } };
    store.set(EQUATION_DRAFT_KEY, JSON.stringify([{ title: 'Tab', draft: { ...draft, response: {} } }]));
    expect(loadEquationDrafts(storage)).toEqual([{ title: 'Tab', draft }]);
  });

  it('read version 1 drafts when there are none of version 2, each LaTeX string becoming a math row', () => {
    const v1 = [{ title: 'Old', draft: { rows: ['x^2=a', 'a>0'], targets: null, domain: 'real', style: 'exact', limits: { work: 5, allocation: 7 } } }];
    const store = new Map<string, string>([[EQUATION_DRAFT_KEY_V1, JSON.stringify(v1)]]);
    const storage = { getItem: (k: string) => store.get(k) ?? null };
    const [loaded] = loadEquationDrafts(storage);
    expect(loaded.draft.rows).toEqual([{ math: 'x^2=a' }, { math: 'a>0' }]);
    store.set(EQUATION_DRAFT_KEY, JSON.stringify([{ title: 'New', draft: blankEquationDraft() }]));
    expect(loadEquationDrafts(storage).map(d => d.title)).toEqual(['New']);
  });

  it('refuse malformed drafts and oversized storage', () => {
    expect(readEquationDraft({ ...blankEquationDraft(), rows: [{ keyword: 'banana', main: 'x' }] })).toEqual(blankEquationDraft());
    expect(readEquationDraft({ ...blankEquationDraft(), rows: [{ math: 'x', extra: 1 }] })).toEqual(blankEquationDraft());
    expect(readEquationDraft({ rows: [], targets: null })).toEqual(blankEquationDraft());
    expect(readEquationDraft({ ...blankEquationDraft(), targets: ['1x'] })).toEqual(blankEquationDraft());
    expect(loadEquationDrafts({ getItem: () => 'not json' })).toEqual([]);
    expect(loadEquationDrafts({ getItem: () => JSON.stringify(Array.from({ length: 65 }, () => ({ title: 't', draft: blankEquationDraft() }))) })).toEqual([]);
  });
});
