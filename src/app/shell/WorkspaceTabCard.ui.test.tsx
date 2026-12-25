// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import type { WorkspaceInstanceId } from '../runtime/workspace-instances';
import { useRestingTab } from './useRestingTab';
import { WorkspaceTabCard } from './WorkspaceTabCard';

function Tab({ formulas }: { formulas: readonly string[] }) {
  const card = useRestingTab();
  return <><button type="button" {...card.watch('tab-1' as WorkspaceInstanceId)}>Graphing 2</button>{card.resting ? <WorkspaceTabCard element={card.resting.element} formulas={formulas} title="Graphing 2" /> : null}</>;
}
const wait = (ms: number) => act(() => { vi.advanceTimersByTime(ms); });
beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

it('shows the tab’s name and its first formulas once the mouse rests on it', () => {
  render(<Tab formulas={['y=x', 'y=x^2', 'y=x^3', 'y=x^4', 'y=x^5']} />); const tab = screen.getByRole('button');
  fireEvent.pointerEnter(tab); wait(400); expect(screen.queryByTestId('workspace-tab-card')).toBeNull(); wait(200);
  const card = screen.getByTestId('workspace-tab-card'); expect(card).toHaveTextContent('Graphing 2'); expect(card).toHaveTextContent(/2 more/u);
  fireEvent.pointerDown(tab); expect(screen.queryByTestId('workspace-tab-card')).toBeNull();
});

it('goes when the mouse leaves before or after it shows, and says when a tab is empty', () => {
  render(<Tab formulas={[]} />); const tab = screen.getByRole('button'); fireEvent.pointerEnter(tab); wait(200); fireEvent.pointerLeave(tab); wait(900); expect(screen.queryByTestId('workspace-tab-card')).toBeNull();
  fireEvent.pointerEnter(tab); wait(600); expect(screen.getByTestId('workspace-tab-card').querySelector('small')).not.toBeNull(); fireEvent.pointerLeave(tab); expect(screen.queryByTestId('workspace-tab-card')).toBeNull();
});
