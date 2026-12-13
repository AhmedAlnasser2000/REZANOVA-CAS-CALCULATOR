// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, within } from '@testing-library/react';
import { forwardRef } from 'react';
import { afterAll, beforeAll, expect, it, vi } from 'vitest';
import NewEquationPage from './NewEquationPage';
import { blankEquationDraft } from '../runtime/new-equation-drafts';
import type { NewEquationRuntime } from '../runtime/useNewEquationRuntime';
import type { WorkspaceInstance } from '../runtime/workspace-instances';
import type { EquationDraft } from '../../lib/new-equation/types';
import type { RowInput } from '../../lib/input-language/contract';
import { problemReader } from '../../lib/new-equation/problem-reader';
import { localBinding } from '../../lib/new-equation/testing/local-binding';

// The side panel (W0B-1 WIRING1 part 1b; user decisions 2026-12-06). Rows bind on the test thread.
beforeAll(() => problemReader.useLocal(localBinding()));
afterAll(() => problemReader.useLocal(undefined));

vi.mock('../../components/MathEditor', () => ({
  MathEditor: forwardRef<HTMLInputElement, { value: string; onChange: (v: string) => void; dataTestId?: string }>(
    ({ value, onChange, dataTestId }, ref) => <input ref={ref} data-testid={dataTestId} value={value} onChange={e => onChange(e.target.value)} />),
}));

function setup(initial: Partial<EquationDraft>, hidden: string[] = []) {
  let draft: EquationDraft = { ...blankEquationDraft(), ...initial };
  let hiddenRules = hidden;
  const runtime = {
    views: {}, open: vi.fn(), run: vi.fn(), stop: vi.fn(), draftOf: () => draft,
    change: vi.fn((_id: string, next: EquationDraft) => { draft = next; }),
  } as unknown as NewEquationRuntime;
  const instance = { id: 'tab-1' } as WorkspaceInstance;
  const onHiddenRulesChange = vi.fn((next: string[]) => { hiddenRules = next; });
  const page = () => <NewEquationPage instance={instance} runtime={runtime} hiddenRules={hiddenRules} onHiddenRulesChange={onHiddenRulesChange} />;
  const view = render(page());
  return { rerender: () => view.rerender(page()), draft: () => draft, onHiddenRulesChange };
}
const problems = () => screen.getByTestId('new-equation-problems');
const rowsRegion = () => screen.getByRole('region', { name: 'Rows' });

it('groups the names: Solve for, parameters with their move-up, constants and readings', () => {
  const rows: RowInput[] = [
    { keyword: 'constant', main: 'q', meaning: 'elementary-charge' }, { keyword: 'param', main: 'T>0' }, { math: 'qTx=k' }, { math: '\\log(k)>0' },
  ];
  const t = setup({ rows });
  const group = (name: string) => within(screen.getByRole('group', { name }));
  expect(group('Solve for').getByRole('button', { name: 'Stop solving for x' })).toBeTruthy();
  expect(group('Parameters').getByRole('button', { name: 'Solve for k' })).toBeTruthy();
  expect(group('Parameters').getByTitle('Declared with param')).toBeTruthy();
  expect(group('Constants').getByText(/the elementary charge/)).toBeTruthy();
  // Readings show only, until E2: their text, no button.
  expect(group('Readings').getByText(/natural logarithm/)).toBeTruthy();
  expect(group('Readings').queryAllByRole('button')).toHaveLength(0);
  fireEvent.click(group('Parameters').getByRole('button', { name: 'Solve for k' }));
  expect(t.draft().targets).toEqual(['x', 'k']);
});

it('lists warnings in the Problems panel, never under the rows', () => {
  setup({ rows: [{ keyword: 'param', main: 'k' }, { math: 'x=1' }] });
  expect(within(problems()).getByText(/declared but not used/)).toBeTruthy();
  expect(within(rowsRegion()).queryByText(/declared but not used/)).toBeNull();
  expect(screen.getByTestId('new-equation-problem-counts').textContent).toBe('no errors, 1 warning, no hints');
  // Fixes are listed, not applied (until E2).
  expect(within(problems()).getByText(/^Fix:/)).toBeTruthy();
  expect(within(problems()).queryByRole('button', { name: /remove this row/ })).toBeNull();
});

it('hides a rule with Undo, shows it under the hidden filter, and shows it again', () => {
  const t = setup({ rows: [{ keyword: 'param', main: 'k' }, { math: 'x=1' }] });
  fireEvent.click(within(problems()).getByRole('button', { name: 'Hide this rule' }));
  expect(t.onHiddenRulesChange).toHaveBeenLastCalledWith(['unused']);
  t.rerender();
  expect(within(problems()).queryByText(/declared but not used/)).toBeNull();
  expect(screen.getByRole('status', { name: '' }).textContent).toContain('“A declaration used nowhere” is hidden.');
  fireEvent.click(within(problems()).getByRole('button', { name: 'Undo' }));
  expect(t.onHiddenRulesChange).toHaveBeenLastCalledWith([]);
  t.rerender();
  expect(within(problems()).getByText(/declared but not used/)).toBeTruthy();
  // Hidden from Settings: the filter shows the line again, dimmed, with "Show this rule".
  fireEvent.click(within(problems()).getByRole('button', { name: 'Hide this rule' }));
  t.rerender();
  const filter = within(problems()).getByRole('button', { name: '1 hidden' });
  expect(filter.getAttribute('aria-pressed')).toBe('false');
  fireEvent.click(filter);
  expect(within(problems()).getByText(/declared but not used/).closest('li')?.dataset.hidden).toBe('true');
  fireEvent.click(within(problems()).getByRole('button', { name: 'Show this rule' }));
  expect(t.onHiddenRulesChange).toHaveBeenLastCalledWith([]);
});

it('never offers to hide an error, and goes to the row a problem names', () => {
  setup({ rows: [{ math: 'x=1' }, { math: 'x+' }] });
  const line = within(problems()).getByText(/term is missing/).closest('li') as HTMLElement;
  expect(within(line).queryByRole('button', { name: 'Hide this rule' })).toBeNull();
  fireEvent.click(within(line).getByRole('button', { name: 'Row 2' }));
  expect(document.activeElement).toBe(screen.getByTestId('new-equation-row-2'));
});

it('reaches the Problems panel with Ctrl+Shift+M', () => {
  setup({ rows: [{ math: 'x=1' }] });
  fireEvent.keyDown(screen.getByTestId('new-equation-row-1'), { key: 'M', ctrlKey: true, shiftKey: true });
  expect(document.activeElement).toBe(within(problems()).getByRole('heading', { name: 'Problems' }));
});

it('renders binder maths in the panel and the row notes, never raw LaTeX', () => {
  setup({ rows: [{ keyword: 'sequence', main: 'a_n' }, { math: 'x=1' }] });
  for (const where of [rowsRegion(), problems()]) {
    const note = within(where).getByText(/is declared with its index in parentheses/);
    expect(note.textContent).not.toMatch(/\\\(|\\\)/);
  }
});

it('reports no hint for the spaces the editor types', () => {
  // The page's editor writes \quad for a typed space (user decision 2026-12-06, W0B-1 1c).
  setup({ rows: [{ math: 'x\\quad+\\quad 1=2' }] });
  expect(screen.getByTestId('new-equation-problem-counts').textContent).toBe('no errors, no warnings, no hints');
});

it('names a pasted display command in words', () => {
  setup({ rows: [{ math: '\\displaystyle x=1' }] });
  expect(screen.getByTestId('new-equation-problem-counts').textContent).toBe('no errors, no warnings, 1 hint');
  expect(within(problems()).getByText(/Display formatting, ignored when reading: display style\./)).toBeTruthy();
});
