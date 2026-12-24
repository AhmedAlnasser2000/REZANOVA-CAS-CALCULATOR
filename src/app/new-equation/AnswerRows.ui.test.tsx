// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import { AnswerRows } from './AnswerRows';
import { NewEquationAnswer } from './NewEquationAnswer';
import { executeEquationWithRust } from '../../lib/new-equation/engine-node';
import { DEFAULT_EQUATION_LIMITS, type EquationNamedPolynomial, type EquationPresentationSnapshot, type EquationPreview } from '../../lib/new-equation/types';
import { equationRows } from '../../lib/new-equation/testing/latex-rows';

const QUINTIC = 'x^5-123456789x^3+987654321x+123456789=0';
const request = (row: string) => ({ ...equationRows([row]), targets: ['x'], domain: 'real' as const, limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });
const scrolled = vi.fn();
beforeEach(() => { scrolled.mockClear(); Element.prototype.scrollIntoView = scrolled; });

const rowsOf = (n: number): EquationPresentationSnapshot => ({
  rows: Array.from({ length: n }, (_, i) => ({ role: 'solution' as const, depth: 0, latex: `x=${i}`, text: `x = ${i}` })), copyLatex: '', plainText: '', fallback: false,
});
const folded: EquationNamedPolynomial = {
  name: 'p_{1}', nameText: 'p₁', head: 'p_{1}(x)', degree: 40, folded: true,
  terms: Array.from({ length: 41 }, (_, k) => [k % 2 ? '-' : '+', '7'.repeat(k + 1), k === 40 ? '' : `x^{${40 - k}}`] as const),
};

it('names a polynomial that rows share, writes it once at the end, and leads to it from a row', async () => {
  const response = executeEquationWithRust(request(QUINTIC));
  const { container } = render(<NewEquationAnswer response={response} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />);
  const polynomial = await screen.findByRole('group', { name: 'Polynomial p₁' });
  // Five real roots.
  const names = screen.getAllByRole('button', { name: 'Go to p₁' });
  expect(names).toHaveLength(5);
  expect(container.querySelectorAll('.ne-polynomial')).toHaveLength(1);
  expect(polynomial.textContent).toContain('−\u00a0123456789');
  // Short enough to stand open: no chip.
  expect(screen.queryByRole('button', { name: 'Show' })).toBeNull();
  fireEvent.click(names[1]);
  expect(document.activeElement).toBe(polynomial);
  expect(scrolled).toHaveBeenCalledTimes(1);
  // The same name again leads there again.
  fireEvent.click(names[2]);
  expect(scrolled).toHaveBeenCalledTimes(2);
});

it('folds a very long polynomial behind Show, says Loading while it is drawn, and shows it only when complete', async () => {
  const { container } = render(<AnswerRows shown={{ ...rowsOf(1), polynomials: [folded] }} />);
  expect(container.textContent).toContain(': a polynomial of degree 40');
  expect(container.querySelector('.ne-terms')).toBeNull();
  const chip = screen.getByRole('button', { name: 'Show' });
  expect(chip.getAttribute('aria-expanded')).toBe('false');
  fireEvent.click(chip);
  expect(chip.textContent).toBe('Loading');
  expect(chip.querySelector('.ne-ring')).toBeTruthy();
  expect(container.querySelector<HTMLElement>('.ne-terms')?.hidden).toBe(true);
  await waitFor(() => expect(chip.textContent).toBe('Hide'));
  expect(chip.getAttribute('aria-expanded')).toBe('true');
  const terms = container.querySelector<HTMLElement>('.ne-terms');
  expect(terms?.hidden).toBe(false);
  expect(terms?.querySelectorAll('.ne-power')).toHaveLength(41);
  fireEvent.click(chip);
  expect(chip.textContent).toBe('Show');
  expect(container.querySelector('.ne-terms')).toBeNull();
});

it('can be folded again while it is still loading', () => {
  const { container } = render(<AnswerRows shown={{ ...rowsOf(1), polynomials: [folded] }} />);
  const chip = screen.getByRole('button', { name: 'Show' });
  fireEvent.click(chip);
  fireEvent.click(chip);
  expect(chip.textContent).toBe('Show');
  expect(container.querySelector('.ne-terms')).toBeNull();
});

it('draws a large answer in steps, says how far it is, and finds a name that is not drawn yet', async () => {
  const shown = { ...rowsOf(300), polynomials: [folded] };
  shown.rows[0] = { role: 'definition', depth: 1, latex: '\\text{a root of }p_{1}', text: 'a root of p₁', name: { polynomial: 0, start: 17, end: 22 } };
  const { container } = render(<AnswerRows shown={shown} />);
  const box = container.querySelector('.ne-rows-out')!;
  expect(container.querySelectorAll('.ne-out')).toHaveLength(8);
  expect(box.getAttribute('aria-busy')).toBe('true');
  expect(screen.getByRole('status').textContent).toBe('Drawing the answer: 8 of 300 rows…');
  fireEvent.click(screen.getByRole('button', { name: 'Go to p₁' }));
  expect(scrolled).not.toHaveBeenCalled();
  await waitFor(() => expect(box.hasAttribute('aria-busy')).toBe(false));
  expect(container.querySelectorAll('.ne-out')).toHaveLength(300);
  expect(screen.queryByRole('status')).toBeNull();
  expect(document.activeElement).toBe(screen.getByRole('group', { name: 'Polynomial p₁' }));
});

it('starts again for another answer', async () => {
  const { container, rerender } = render(<AnswerRows shown={rowsOf(40)} />);
  await waitFor(() => expect(container.querySelectorAll('.ne-out')).toHaveLength(40));
  const other = rowsOf(40);
  other.rows[39] = { ...other.rows[39], latex: 'x=-1' };
  rerender(<AnswerRows shown={other} />);
  expect(container.querySelectorAll('.ne-out')).toHaveLength(8);
  await waitFor(() => expect(container.querySelectorAll('.ne-out')).toHaveLength(40));
});

it('keeps what the preview has drawn when the checked answer reads the same', async () => {
  let preview: EquationPreview | undefined;
  const response = executeEquationWithRust(request(QUINTIC), p => { preview = p; });
  const panel = (props: object) => <NewEquationAnswer {...props} style="exact" outdated={false} onStyle={vi.fn()} onSolve={vi.fn()} />;
  const { container, rerender } = render(panel({ preview }));
  await act(async () => {});
  await waitFor(() => expect(container.querySelector('.ne-polynomial')).toBeTruthy());
  const drawn = [...container.querySelectorAll('.ne-out, .ne-polynomial')];
  rerender(panel({ response }));
  expect(screen.getByTestId('new-equation-verified')).toBeTruthy();
  expect(screen.queryByTestId('new-equation-unchecked')).toBeNull();
  expect([...container.querySelectorAll('.ne-out, .ne-polynomial')]).toEqual(drawn);
  drawn.forEach((node, i) => expect(container.querySelectorAll('.ne-out, .ne-polynomial')[i]).toBe(node));
});
