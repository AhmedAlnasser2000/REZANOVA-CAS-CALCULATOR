// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import { NewEquationAnswer } from './NewEquationAnswer';
import { executeEquationWithRust as executeEquation } from '../../lib/new-equation/engine-node';
import { DEFAULT_EQUATION_LIMITS, type EquationPreview } from '../../lib/new-equation/types';
import { writeTextClipboard } from '../../lib/clipboard/system-clipboard';
import { equationError } from '../../lib/new-equation/error';
import { equationRows } from '../../lib/new-equation/testing/latex-rows';

vi.mock('../../lib/clipboard/system-clipboard', () => ({ writeTextClipboard: vi.fn(async () => true) }));
const solve = (rows: string[], targets = ['x']) => executeEquation({ ...equationRows(rows), targets, domain: 'real', limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });

it('shows the answer, the verified line, the assumption, the style toggle and exact copies', async () => {
  const onStyle = vi.fn();
  render(<NewEquationAnswer response={solve(['x^2=a', 'a>0'])} style="exact" outdated={false} onStyle={onStyle} onSolve={vi.fn()} />);
  expect(screen.getByRole('heading', { name: 'Answer' })).toBeTruthy();
  expect(screen.getByTestId('new-equation-verified').textContent).toContain('Verified exactly');
  fireEvent.click(screen.getByRole('button', { name: 'Decimal' }));
  expect(onStyle).toHaveBeenCalledWith('decimal');
  fireEvent.click(screen.getByRole('button', { name: 'Copy text' }));
  await waitFor(() => expect(writeTextClipboard).toHaveBeenCalledWith('Assuming a > 0\nx = √a\nx = -√a'));
  fireEvent.click(screen.getByRole('button', { name: 'Copy LaTeX' }));
  await waitFor(() => expect(vi.mocked(writeTextClipboard).mock.calls[1][0]).toContain('\\text{Assuming }'));
});

it('marks an outdated answer and offers Solve again', () => {
  const onSolve = vi.fn();
  render(<NewEquationAnswer response={solve(['x^2=4'])} style="both" outdated onStyle={vi.fn()} onSolve={onSolve} />);
  expect(screen.getByTestId('new-equation-answer').getAttribute('data-outdated')).toBe('true');
  fireEvent.click(screen.getByRole('button', { name: 'Solve again' }));
  expect(onSolve).toHaveBeenCalled();
});

it('words an unsolved problem plainly, with no verified line and no copy', () => {
  render(<NewEquationAnswer response={solve(['e^x+\\sin x=0'])} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByRole('heading', { name: 'No answer' })).toBeTruthy();
  expect(screen.getByText(/^Not solved yet:/)).toBeTruthy();
  expect(screen.queryByTestId('new-equation-verified')).toBeNull();
  expect(screen.queryByRole('button', { name: 'Copy LaTeX' })).toBeNull();
});

it('shows row errors from the input as a message', () => {
  render(<NewEquationAnswer response={solve(['x^2=a', 'a>1', 'a<0'])} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByRole('alert').textContent).toBe('These assumptions cannot all hold.');
});

it('shows a decided answer at once as not checked yet, and warns when it is copied', async () => {
  let preview: EquationPreview | undefined;
  executeEquation({ ...equationRows(['x^2=4']), targets: ['x'], domain: 'real', limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 }, p => { preview = p; });
  const view = render(<NewEquationAnswer preview={preview} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByTestId('new-equation-unchecked').textContent).toBe('Not checked yet');
  expect(screen.getByText('Checking the answer exactly…')).toBeTruthy();
  expect(screen.queryByTestId('new-equation-verified')).toBeNull();
  expect(screen.getByTestId('new-equation-answer').getAttribute('data-checked')).toBe('no');
  fireEvent.click(screen.getByRole('button', { name: 'Copy text' }));
  await waitFor(() => expect(screen.getByText('Text copied — this answer is not checked yet.')).toBeTruthy());
  expect(vi.mocked(writeTextClipboard)).toHaveBeenLastCalledWith('x = -2\nx = 2');
  // Stop (or a limit) while checking: the answer stays, marked not checked.
  view.rerender(<NewEquationAnswer preview={preview} unchecked="cancelled" style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByTestId('new-equation-unchecked').textContent).toBe('Not checked');
  expect(screen.getByText('Not checked: verification was stopped.')).toBeTruthy();
});

it('keeps the solver rows beside an explicit refutation', () => {
  let preview: EquationPreview | undefined;
  executeEquation({ ...equationRows(['x^2=4']), targets: ['x'], domain: 'real', limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 }, p => { preview = p; });
  render(<NewEquationAnswer preview={preview} unchecked={{kind:'failed', reason:'Substitution failed.'}} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByRole('alert').textContent).toContain('Verification failed — Substitution failed.');
  expect(screen.queryByTestId('new-equation-verified')).toBeNull();
  expect(screen.getByRole('button', { name: 'Copy text' })).toBeTruthy();
  expect(screen.getByTestId('new-equation-answer').getAttribute('data-checked')).toBe('failed');
});

it('says "Tested, not proven" for an answer whose check has no proof, and when it is copied', async () => {
  render(<NewEquationAnswer response={solve(['\\ln(x-1)+\\frac{1}{x-2}=3'])} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByRole('heading', { name: 'Answer' })).toBeTruthy();
  expect(screen.getByTestId('new-equation-answer').getAttribute('data-checked')).toBe('tested');
  const line = screen.getByTestId('new-equation-verified');
  expect(line.getAttribute('data-status')).toBe('tested');
  expect(line.querySelector('summary')?.textContent).toBe('Tested, not proven');
  expect(line.textContent).toContain('no proof');
  expect(line.textContent).not.toContain('✓');
  fireEvent.click(screen.getByRole('button', { name: 'Copy text' }));
  await waitFor(() => expect(screen.getByText('Text copied — tested, not proven.')).toBeTruthy());
});

it('gives the reason when a decided answer could not be laid out and its check failed', () => {
  const failure = { ...solve(['x^2=4']), document: equationError('verification-failed: raw') };
  render(<NewEquationAnswer response={{ ...failure, check: { status: 'failed', reason: 'a solution does not satisfy the rows', at: 'x = 3' } }} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  expect(screen.getByRole('alert').textContent).toContain('Verification failed — At x = 3: a solution does not satisfy the rows.');
});
