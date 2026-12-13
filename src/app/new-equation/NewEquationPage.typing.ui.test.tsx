// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen } from '@testing-library/react';
import { forwardRef } from 'react';
import { afterAll, beforeAll, expect, it, vi } from 'vitest';
import { blankEquationDraft } from '../runtime/new-equation-drafts';
import type { NewEquationRuntime } from '../runtime/useNewEquationRuntime';
import type { WorkspaceInstance } from '../runtime/workspace-instances';
import type { EquationDraft } from '../../lib/new-equation/types';
import type { RowInput } from '../../lib/input-language/contract';
import { PROBLEM_READ_DEBOUNCE_MS } from './useBoundProblem';
import NewEquationPage from './NewEquationPage';

// Typing stays smooth (NEW-EQUATION-RESPONSIVE1, W0B-1 WIRING1): rows are bound in the reader's worker after a pause in
// typing, never on the main thread, and only a tab's latest rows are read.
vi.mock('../../components/MathEditor', () => ({
  MathEditor: forwardRef<HTMLInputElement, { value: string; onChange: (v: string) => void; dataTestId?: string }>(
    ({ value, onChange, dataTestId }, ref) => <input ref={ref} data-testid={dataTestId} value={value} onChange={e => onChange(e.target.value)} />),
}));

type Posted = { id: number; rows: RowInput[] };
const workers: { posted: Posted[]; onmessage: ((e: MessageEvent) => void) | null }[] = [];
beforeAll(() => {
  vi.useFakeTimers();
  vi.stubGlobal('Worker', class {
    posted: Posted[] = [];
    onmessage: ((e: MessageEvent) => void) | null = null;
    onerror = null;
    constructor() { workers.push(this); }
    postMessage(message: Posted) { this.posted.push(message); }
    terminate() {}
  });
});
afterAll(() => { vi.unstubAllGlobals(); vi.useRealTimers(); });

it('binds in the worker after a pause in typing, and only the latest rows', () => {
  let draft: EquationDraft = { ...blankEquationDraft(), rows: [{ math: '' }] };
  const runtime = { views: {}, open: vi.fn(), run: vi.fn(), stop: vi.fn(), draftOf: () => draft,
    change: vi.fn((_id: string, next: EquationDraft) => { draft = next; }) } as unknown as NewEquationRuntime;
  const instance = { id: 'tab-1' } as WorkspaceInstance;
  const view = render(<NewEquationPage instance={instance} runtime={runtime} />);
  const type = (latex: string) => {
    fireEvent.change(screen.getByTestId('new-equation-row-1'), { target: { value: latex } });
    view.rerender(<NewEquationPage instance={instance} runtime={runtime} />);
  };
  const posted = () => workers.flatMap(w => w.posted.map(p => p.rows.map(r => ('math' in r ? r.math : r.main)).join('|')));
  const nest = '\\left(\\left(\\left(x+';
  for (let i = 1; i <= nest.length; i += 4) type(nest.slice(0, i));
  type(nest);
  expect(posted()).toEqual([]);
  act(() => { vi.advanceTimersByTime(PROBLEM_READ_DEBOUNCE_MS); });
  expect(posted()).toEqual([nest]);
  // Edits while a read is in flight wait for it; then only the latest rows are read.
  type(`${nest}1`);
  act(() => { vi.advanceTimersByTime(PROBLEM_READ_DEBOUNCE_MS); });
  type(`${nest}1)`);
  act(() => { vi.advanceTimersByTime(PROBLEM_READ_DEBOUNCE_MS); });
  expect(posted()).toEqual([nest]);
  const [worker] = workers;
  act(() => { worker.onmessage?.({ data: { id: worker.posted[0].id, reading: { kind: 'failed', message: 'not read in this test' } } } as MessageEvent); });
  expect(posted()).toEqual([nest, `${nest}1)`]);
  expect(workers).toHaveLength(1);
});
