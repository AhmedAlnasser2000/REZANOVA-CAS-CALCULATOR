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
import { choose } from '../../test-utils/choose';
import { problemReader } from '../../lib/new-equation/problem-reader';
import { localBinding } from '../../lib/new-equation/testing/local-binding';

// Rows bind on the test thread (jsdom has no workers); the app binds in its worker.
beforeAll(() => problemReader.useLocal(localBinding()));
afterAll(() => problemReader.useLocal(undefined));
const math = (...rows: string[]): RowInput[] => rows.map(m => ({ math: m }));

vi.mock('../../components/MathEditor', () => ({
  MathEditor: forwardRef<HTMLInputElement, { value: string; onChange: (v: string) => void; onSubmit?: () => void; dataTestId?: string }>(
    ({ value, onChange, onSubmit, dataTestId }, ref) => <input ref={ref} data-testid={dataTestId} value={value}
      onChange={e => onChange(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && !e.shiftKey) onSubmit?.(); }} />),
}));

function setup(initial: Partial<EquationDraft> = {}) {
  let draft: EquationDraft = { ...blankEquationDraft(), ...initial };
  const runtime = {
    views: {}, open: vi.fn(), run: vi.fn(), stop: vi.fn(), draftOf: () => draft,
    change: vi.fn((_id: string, next: EquationDraft) => { draft = next; }),
  } as unknown as NewEquationRuntime;
  const instance = { id: 'tab-1' } as WorkspaceInstance;
  const view = render(<NewEquationPage instance={instance} runtime={runtime} />);
  const rerender = () => view.rerender(<NewEquationPage instance={instance} runtime={runtime} />);
  return { runtime, rerender, draft: () => draft };
}

it('solves on Enter and adds a row below on Shift+Enter, with the tip shown', () => {
  const t = setup({ rows: math('x^2=1', '') });
  expect(screen.getByText(/^Enter to solve · Shift\+Enter for a new row/)).toBeTruthy();
  fireEvent.keyDown(screen.getByTestId('new-equation-row-1'), { key: 'Enter' });
  expect(t.runtime.run).toHaveBeenCalledWith('tab-1');
  fireEvent.keyDown(screen.getByTestId('new-equation-row-1'), { key: 'Enter', shiftKey: true });
  expect(t.draft().rows).toEqual(math('x^2=1', '', ''));
  expect(t.runtime.run).toHaveBeenCalledTimes(1);
});

it('adds and removes rows, and loads examples with automatic unknowns', () => {
  const t = setup({ rows: math('x=1'), targets: ['y'] });
  fireEvent.click(screen.getByRole('button', { name: '+ Add row' }));
  expect(t.draft().rows).toEqual(math('x=1', ''));
  t.rerender();
  fireEvent.click(screen.getByRole('button', { name: 'Remove row 1' }));
  expect(t.draft().rows).toEqual(math(''));
  fireEvent.click(screen.getByRole('button', { name: /^Example/u }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'System' }));
  expect(t.draft()).toMatchObject({ rows: math('x^2+y^2=5', 'xy=2'), targets: null });
});

it('shows automatic unknowns as chips, edits them, and returns to automatic', () => {
  const t = setup({ rows: math('x^2=a', 'a>0') });
  expect(screen.getByRole('group', { name: 'Solve for' }).textContent).toContain('x');
  expect(screen.getByText('Assumption: cases where it fails are left out of the answer.')).toBeTruthy();
  // Solve for lives in the Names panel (W0B-1 1b): a parameter's chip moves it up.
  fireEvent.click(within(screen.getByRole('group', { name: 'Parameters' })).getByRole('button', { name: 'Solve for a' }));
  expect(t.draft().targets).toEqual(['x', 'a']);
  t.rerender();
  fireEvent.click(screen.getByRole('button', { name: 'Stop solving for a' }));
  expect(t.draft().targets).toEqual(['x']);
  t.rerender();
  fireEvent.click(screen.getByRole('button', { name: 'Automatic' }));
  expect(t.draft().targets).toBeNull();
});

it('keeps an empty Solve-for list after the last chip goes: no row errors, a request for an unknown (PAGE-FIX)', () => {
  // The live-testing rows: param k > 0, constant k₁ (Boltzmann), kx = 1, solving for x.
  const rows: RowInput[] = [{ keyword: 'param', main: 'k>0' }, { keyword: 'constant', main: 'k_1', meaning: 'boltzmann' }, { math: 'kx=1' }];
  const t = setup({ rows, targets: ['x'] });
  expect(screen.queryByTestId('new-equation-choose-unknown')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Stop solving for x' }));
  expect(t.draft().targets).toEqual([]);
  t.rerender();
  expect(screen.queryByText(/do(es)? not appear in the other rows/)).toBeNull();
  expect(screen.getByTestId('new-equation-choose-unknown').textContent).toBe('Choose an unknown to solve for.');
  expect((screen.getByRole('button', { name: 'Solve' }) as HTMLButtonElement).disabled).toBe(true);
  expect(screen.getByRole('button', { name: 'Automatic' })).toBeTruthy();
});

it('drops a chosen unknown when its row is deleted, never back to Automatic (PAGE-FIX)', () => {
  const t = setup({ rows: math('x+y=1', 'z=2'), targets: ['x', 'z'] });
  fireEvent.click(screen.getByRole('button', { name: 'Remove row 2' }));
  t.rerender();
  expect(t.draft()).toMatchObject({ rows: math('x+y=1'), targets: ['x'] });
});

it('keeps every chosen unknown that still appears after a row is deleted (PAGE-FIX)', () => {
  const t = setup({ rows: math('x+y=1', 'x=2'), targets: ['x'] });
  fireEvent.click(screen.getByRole('button', { name: 'Remove row 2' }));
  t.rerender();
  expect(t.draft()).toMatchObject({ rows: math('x+y=1'), targets: ['x'] });
});

it('reports no missing unknown after a failed binding: the rows explain it (PAGE-FIX)', () => {
  setup({ rows: [{ keyword: 'let', main: 'u=v+1' }, { keyword: 'let', main: 'v=u-1' }, { math: 'ux=5' }], targets: ['x'] });
  expect(screen.queryByText(/does not appear in an equation row/)).toBeNull();
  expect(screen.getAllByText(/refers to/).length).toBeGreaterThan(0);
});

it('marks inequalities over ℂ, offers Switch to Real and blocks Solve', () => {
  const t = setup({ rows: math('x^2-4\\le0'), domain: 'complex' });
  expect(screen.getAllByText('Inequalities need real numbers.').length).toBeGreaterThan(0);
  expect((screen.getByRole('button', { name: 'Solve' }) as HTMLButtonElement).disabled).toBe(true);
  fireEvent.click(screen.getByRole('button', { name: 'Switch to Real' }));
  expect(t.draft().domain).toBe('real');
});

it('switches a row to a declaration by a keyword and a space, a slash command or its kind list; Backspace returns it', () => {
  const t = setup({ rows: math('') });
  fireEvent.change(screen.getByTestId('new-equation-row-1'), { target: { value: 'param\\quad' } });
  expect(t.draft().rows).toEqual([{ keyword: 'param', main: '' }]);
  t.rerender();
  fireEvent.keyDown(screen.getByTestId('new-equation-row-1'), { key: 'Backspace' });
  expect(t.draft().rows).toEqual(math(''));
  t.rerender();
  const row = screen.getByTestId('new-equation-row-1');
  for (const key of ['/', 'c', 'o']) fireEvent.keyDown(row, { key });
  expect(screen.getByTestId('new-equation-slash-1').textContent).toBe('/co → constant');
  fireEvent.keyDown(row, { key: ' ' });
  expect(t.draft().rows).toEqual([{ keyword: 'constant', main: '', meaning: '' }]);
  t.rerender();
  choose(screen.getByRole('combobox', { name: 'Row 1 kind' }), 'var');
  expect(t.draft().rows).toEqual([{ keyword: 'var', main: '' }]);
});

it('opens where by its button or by typing where, and writes a unit annotation after the names', () => {
  const t = setup({ rows: [{ keyword: 'param', main: 'm>0' }, { math: 'x=m' }] });
  fireEvent.click(screen.getByRole('button', { name: '+ unit' }));
  expect(t.draft().rows[0]).toEqual({ keyword: 'param', main: 'm\\left[\\placeholder{}\\right]>0' });
  t.rerender();
  fireEvent.click(screen.getByRole('button', { name: '+ where' }));
  expect(t.draft().rows[0]).toMatchObject({ where: '' });
  t.rerender();
  fireEvent.change(screen.getByTestId('new-equation-where-1'), { target: { value: 'm<3' } });
  expect(t.draft().rows[0]).toMatchObject({ where: 'm<3' });
  t.rerender();
  fireEvent.click(screen.getByRole('button', { name: 'Remove the where of row 1' }));
  expect(t.draft().rows[0]).not.toHaveProperty('where');
  t.rerender();
  fireEvent.change(screen.getByTestId('new-equation-row-1'), { target: { value: 'a,b>0\\quad where\\quad' } });
  expect(t.draft().rows[0]).toEqual({ keyword: 'param', main: 'a,b>0', where: '' });
});

it("stores a constant row's meaning id from its slot", () => {
  const t = setup({ rows: [{ keyword: 'constant', main: 'q', meaning: '' }, { math: 'V=qR' }] });
  const slot = screen.getByRole('combobox', { name: 'Row 1 meaning' });
  fireEvent.focus(slot);
  fireEvent.change(slot, { target: { value: 'elementary' } });
  expect(screen.getByRole('option', { name: /the elementary charge/ })).toBeTruthy();
  fireEvent.keyDown(slot, { key: 'Enter' });
  expect(t.draft().rows[0]).toEqual({ keyword: 'constant', main: 'q', meaning: 'elementary-charge' });
});

it('renders the picker\'s usual symbols as maths, never as raw LaTeX (PAGE-FIX)', () => {
  setup({ rows: [{ keyword: 'constant', main: 'h', meaning: '' }, { math: 'E=h' }] });
  const slot = screen.getByRole('combobox', { name: 'Row 1 meaning' });
  fireEvent.focus(slot);
  fireEvent.change(slot, { target: { value: 'planck' } });
  const options = screen.getAllByRole('option');
  expect(options.length).toBeGreaterThan(0);
  for (const o of options) expect(o.textContent).not.toMatch(/\\[a-z]+/);
});

it('marks the field an error names: a clashing constant marks its name, not its meaning (PAGE-FIX)', () => {
  setup({ rows: [{ keyword: 'param', main: 'k>0' }, { keyword: 'constant', main: 'k', meaning: 'boltzmann' }, { math: 'kx=1' }] });
  const row = screen.getByTestId('new-equation-row-2').closest('li') as HTMLElement;
  expect(row.dataset.errorField).toBe('main');
  expect(screen.getByRole('combobox', { name: 'Row 2 meaning' }).getAttribute('aria-invalid')).toBeNull();
});

it('shows no note under an empty declaration row; the line beside Solve names it (PAGE-FIX)', () => {
  setup({ rows: [{ keyword: 'var', main: '' }, { math: 'x=1' }] });
  expect(screen.queryByText('The row is empty.')).toBeNull();
  expect(screen.getByTestId('new-equation-empty-row').textContent).toBe('Row 1 is empty.');
});

it("shows the binder's errors and the bridge's refusals under their rows, and Solve waits", () => {
  setup({ rows: [{ keyword: 'function', main: 'f(t)' }, { math: 'x=1' }] });
  // Under its row, and in the Problems panel (W0B-1 1b).
  expect(within(screen.getByRole('region', { name: 'Rows' })).getByText(/ODEs come in a later update/)).toBeTruthy();
  expect(within(screen.getByTestId('new-equation-problems')).getByText(/ODEs come in a later update/)).toBeTruthy();
  expect((screen.getByRole('button', { name: 'Solve' }) as HTMLButtonElement).disabled).toBe(true);
});

it('blocks Solve on a unit until the units wave', () => {
  setup({ rows: [{ keyword: 'var', main: 'v\\left[\\mathrm{km}\\right]' }, { math: 'v=1' }] });
  expect(within(screen.getByRole('region', { name: 'Rows' })).getByText(/Units are read from the units wave/)).toBeTruthy();
  expect((screen.getByRole('button', { name: 'Solve' }) as HTMLButtonElement).disabled).toBe(true);
});

it('adds declaration rows from the + Declaration menu', () => {
  const t = setup({ rows: math('x=1') });
  fireEvent.click(screen.getByRole('button', { name: /Declaration/u }));
  fireEvent.click(screen.getByRole('menuitem', { name: 'constant' }));
  expect(t.draft().rows).toEqual([{ math: 'x=1' }, { keyword: 'constant', main: '', meaning: '' }]);
});
