// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { NotebookMathFieldProvider } from '../math-field';
import { NotebookViewportMathField } from './NotebookViewportMathField';

describe('NotebookViewportMathField', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('defers MathLive hydration until the authored math nears the viewport', () => {
    let reveal: () => void = () => {};
    class MockIntersectionObserver {
      constructor(callback: IntersectionObserverCallback) {
        reveal = () => callback(
          [{ isIntersecting: true } as IntersectionObserverEntry],
          this as unknown as IntersectionObserver,
        );
      }

      disconnect() {}

      observe() {}
    }
    vi.stubGlobal('IntersectionObserver', MockIntersectionObserver);

    render(
      <NotebookMathFieldProvider>
        <NotebookViewportMathField
          dataTestId="deferred-notebook-math"
          nodeId="math.deferred"
          onChange={vi.fn()}
          role="inline"
          selected={false}
          value="x^2"
          workspaceTarget="calculate"
        />
      </NotebookMathFieldProvider>,
    );

    expect(screen.queryByTestId('deferred-notebook-math')).not.toBeInTheDocument();
    expect(document.querySelector('[data-notebook-deferred-math="true"]')).not.toBeNull();
    act(() => reveal());
    expect(screen.getByTestId('deferred-notebook-math')).toBeInTheDocument();
  });

  // A new formula is drawn because it is selected, and its first key takes the selection away.
  it('keeps the field it has drawn when the formula is no longer selected', () => {
    vi.stubGlobal('IntersectionObserver', class { observe() {} disconnect() {} });
    const formula = (selected: boolean, value: string) => (
      <NotebookMathFieldProvider>
        <NotebookViewportMathField
          dataTestId="new-notebook-math"
          nodeId="math.new"
          onChange={vi.fn()}
          role="inline"
          selected={selected}
          value={value}
          workspaceTarget="calculate"
        />
      </NotebookMathFieldProvider>
    );
    const { rerender } = render(formula(true, ''));
    const field = screen.getByTestId('new-notebook-math');
    rerender(formula(false, 'x'));
    expect(screen.queryByTestId('new-notebook-math')).toBe(field);
  });
});
