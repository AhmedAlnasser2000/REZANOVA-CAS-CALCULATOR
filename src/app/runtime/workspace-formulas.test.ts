// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { GRAPHING_PAGE_WORKSPACE_KIND, NEW_EQUATION_PAGE_WORKSPACE_KIND, NEW_INTEGRATION_PAGE_WORKSPACE_KIND } from './app-page-workspaces';
import { workspaceFormulas } from './workspace-formulas';

const formulas = (workspaceKind: string, surfaceState: unknown) => workspaceFormulas({ workspaceKind, surfaceState } as Parameters<typeof workspaceFormulas>[0]);

it('reads the formulas each workspace keeps, in their order and without its empty rows', () => {
  expect(formulas(NEW_EQUATION_PAGE_WORKSPACE_KIND, { rows: [{ math: 'x^2=1' }, { math: ' ' }, { keyword: 'param', main: 'k>0' }] })).toEqual(['x^2=1', 'k>0']);
  expect(formulas(NEW_INTEGRATION_PAGE_WORKSPACE_KIND, { source: 'x^2' })).toEqual(['x^2']);
  expect(formulas(GRAPHING_PAGE_WORKSPACE_KIND, { document: { items: [{ source: { sourceLatex: 'y=x' } }, { source: { sourceLatex: '' } }, { kind: 'folder' }, { source: { sourceLatex: 'a=1' } }] } })).toEqual(['y=x', 'a=1']);
});

it('has no card for a page without formulas of its own, and survives a tab that keeps nothing yet', () => {
  expect(formulas('notebook', {})).toBeNull();
  for (const kind of [NEW_EQUATION_PAGE_WORKSPACE_KIND, NEW_INTEGRATION_PAGE_WORKSPACE_KIND, GRAPHING_PAGE_WORKSPACE_KIND]) for (const state of [undefined, null, 'x', { rows: 3, document: null }]) expect(formulas(kind, state)).toEqual([]);
});
